//! Any item of the game by name, as the filter would see it on the ground, and
//! the page its rule is on (item-search.ts, loot-focus.ts, loot-place.ts).
use crate::nav::{Focus, Loot, Tab};
use std::collections::HashMap;
use woke_loot::cats::{Cat, Kind};
use woke_loot::currency::TYPE;
use woke_loot::doc::{Block, Cond, Doc};
use woke_loot::items::{Items, Ns};
use woke_loot::matcher::{Facts, eval};
use woke_loot::rows::Row;
use woke_loot::tuning::Game;
use woke_loot::{GameTables, Str, own_base};

/// In the order a tie goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Sort { Currency, Unique, Card, Base, Map, Gem, Item }
#[derive(Debug, Clone, PartialEq)]
pub struct Found {
    pub name: Str,
    lower: String,
    pub sort: Sort,
    pub base: Str,
    pub class: Option<Str>,
    /// Rolls a rarity: gear and maps.
    pub gear: bool,
    pub size: (f64, f64),
    transfigured: bool,
    filter_base: Option<Str>,
}
/// Most items an area drops are asked about in maps.
pub const AREA: f64 = 83.;

const NO_RARITY: [&str; 21] = [
    "Heist Contract", "Heist Blueprint", "Expedition Logbook", "Sanctum Relic", "Unique Fragment", "Invitation", "Viscera",
    "Currency", "SoulCore", "Omen", "UncutSkillGem", "QuestItem", "VaultKey", "PinnacleKey", "MapFragment", "MiscMapItem", "BrequelFruit", "Incubator", "ExpeditionLogbook", "Breachstone", "AssassinCoin",
];
const CLASSES: [(&str, &str); 23] = [
    ("Warstaff", "Warstaves"), ("Staff", "Staves"), ("Fishing Rod", "Fishing Rods"), ("Jewel", "Jewels"), ("Cluster Jewel", "Jewels"), ("Abyss Jewel", "Abyss Jewels"), ("Heist Tool", "Heist Tools"), ("Heist Cloak", "Heist Cloaks"),
    ("Heist Brooch", "Heist Brooches"), ("Heist Gear", "Heist Gear"), ("Heist Contract", "Contracts"), ("Heist Blueprint", "Blueprints"), ("Sanctum Relic", "Relics"), ("Trinket", "Trinkets"),
    ("Expedition Logbook", "Expedition Logbooks"), ("ExpeditionLogbook", "Expedition Logbook"), ("Idol", "Idols"), ("Unique Fragment", "Pieces"), ("Chart", "Chart"), ("Viscera", "Viscera"), ("Invitation", "Misc Map Items"), ("Tincture", "Tinctures"), ("Shield", "Shields"),
];
fn class_of(category: Option<&str>, class: Option<&Str>, name: &str, size: (f64, f64), game: Game) -> Option<Str> {
    let cat = category?;
    if cat == "Flask" { return Some(["Life Flask", "Mana Flask", "Hybrid Flask"].iter().find(|f| name.ends_with(**f)).map_or("Utility Flasks".into(), |f| format!("{f}s").into())) }
    // The data files rapiers with swords; only they are one wide and four tall.
    if game == Game::Poe1 && cat == "One-Handed Sword" && size == (1., 4.) { return Some("Thrusting One Hand Swords".into()) }
    if game == Game::Poe1 && let Some(c) = CLASSES.iter().find(|c| c.0 == cat) { return Some(c.1.into()) }
    class.cloned().or_else(|| CLASSES.iter().find(|c| c.0 == cat).map(|c| c.1.into()))
}
/// Rows the trade site lists but the game never drops.
fn placeholder(name: &str) -> bool { name == "INCOMPLETE" || name.starts_with("[DNT]") }

/// Every item once, by name.
pub fn catalog(t: &GameTables) -> Vec<Found> {
    let items: &Items = &t.items;
    let mut seen = std::collections::HashSet::new();
    items.iter().filter(|i| matches!(i.ns, Ns::Item | Ns::Unique | Ns::Gem | Ns::Card) && !placeholder(&i.name)).filter(|i| seen.insert((i.ns as u8, i.name.clone()))).map(|i| {
        let known = |n: &str, or: (u8, u8)| t.facts.get(n).map_or((or.0 as f64, or.1 as f64), |f| (f.1 as f64, f.2 as f64));
        let found = |sort, base: Str, class, gear, size| Found { lower: i.name.to_lowercase(), name: i.name.clone(), sort, base, class, gear, size, transfigured: false, filter_base: None };
        match i.ns {
            Ns::Unique => {
                let base = i.base.as_ref().and_then(|b| items.get(Ns::Item, b));
                let size = base.map_or((1., 1.), |b| known(&b.name, (b.w, b.h)));
                found(Sort::Unique, i.base.clone().unwrap_or_else(|| i.name.clone()), base.and_then(|b| class_of(b.category.as_deref(), b.class.as_ref(), &b.name, size, t.game)), false, size)
            }
            Ns::Gem => {
                let support = i.category.as_deref().map_or_else(|| i.name.ends_with(" Support"), |c| c == "Support Skill Gem");
                let g = i.gem.clone().unwrap_or_default();
                Found { transfigured: g.transfigured, filter_base: g.normal.filter(|_| g.transfigured), ..found(Sort::Gem, i.name.clone(), Some(if support { "Support Gems" } else { "Skill Gems" }.into()), false, (1., 1.)) }
            }
            Ns::Card => found(Sort::Card, i.name.clone(), Some("Divination Cards".into()), false, (1., 1.)),
            _ => {
                let cat = i.category.as_deref();
                let size = known(&i.name, (i.w, i.h));
                let map = cat == Some("Map") || i.name.ends_with(" Map");
                let sort = if map { Sort::Map } else if cat.is_some() { Sort::Base } else if i.exchanged { Sort::Currency } else { Sort::Item };
                found(sort, i.name.clone(), class_of(cat, i.class.as_ref(), &i.name, size, t.game).or(map.then(|| if t.game == Game::Poe2 { "Waystones".into() } else { "Maps".into() })), map || cat.is_some_and(|c| !NO_RARITY.contains(&c)), size)
            }
        }
    }).collect()
}

/// Best first: the whole name, its start, a word's start, anywhere.
pub fn search<'a>(list: &'a [Found], typed: &str) -> Vec<&'a Found> {
    let q = typed.trim().to_lowercase();
    if q.chars().count() < 2 { return vec![] }
    let mut ranked: Vec<(u8, &Found)> = list.iter().filter_map(|f| {
        let at = f.lower.find(&q)?;
        Some((if f.lower == q { 0 } else if at == 0 { 1 } else if f.lower[..at].ends_with([' ', '\'', '-']) { 2 } else { 3 }, f))
    }).collect();
    ranked.sort_by(|(a, x), (b, y)| a.cmp(b).then(x.sort.cmp(&y.sort)).then(x.name.chars().count().cmp(&y.name.chars().count())).then_with(|| x.lower.cmp(&y.lower)));
    // A rare's random name is in no data, but the base inside it is.
    let mut out = if ranked.first().is_some_and(|r| r.0 <= 1) { vec![] } else { inside(list, &q) };
    for (_, f) in ranked { if !out.iter().any(|o| std::ptr::eq(*o, f)) { out.push(f) } if out.len() >= 12 { break } }
    out.truncate(12);
    out
}
/// Items whose whole name is in the text as words, longest first.
fn inside<'a>(list: &'a [Found], q: &str) -> Vec<&'a Found> {
    if !q.contains([' ', ',']) { return vec![] }
    let edge = |c: Option<char>| c.is_none_or(|c| c.is_whitespace() || c == ',');
    let mut hits: Vec<&Found> = list.iter().filter(|f| f.lower.chars().count() >= 5 && f.lower.len() < q.len() && q.match_indices(&f.lower).any(|(at, n)| edge(q[..at].chars().next_back()) && edge(q[at + n.len()..].chars().next()))).collect();
    hits.sort_by(|a, b| b.name.chars().count().cmp(&a.name.chars().count()).then_with(|| a.lower.cmp(&b.lower)));
    let all = hits.clone();
    hits.retain(|h| !all.iter().any(|o| o.lower.len() > h.lower.len() && o.lower.contains(&h.lower)));
    hits
}

/// The class the filter itself names for a base: from a rule of one class first.
pub fn classes(doc: &Doc) -> HashMap<Str, Str> {
    let (mut one, mut several) = (HashMap::new(), HashMap::new());
    for b in doc.blocks() {
        let Some(class) = b.conditions.iter().find(|c| c.key == "Class" && c.op == "==" && !c.values.is_empty()) else { continue };
        let into = if class.values.len() == 1 { &mut one } else { &mut several };
        for v in b.conditions.iter().filter(|c| c.key == "BaseType" && c.op == "==").flat_map(|c| &c.values) { into.entry(v.clone()).or_insert_with(|| class.values[0].clone()); }
    }
    for (k, v) in several { one.entry(k).or_insert(v); }
    one
}
fn guess(f: &Found) -> Option<Str> {
    let n = f.name.as_str();
    if n.contains("Scarab") { Some("Map Fragments".into()) } else if n.ends_with(" Wombgift") { Some("Wombgifts".into()) } else if n == "Forbidden Tome" { Some("Sanctum Research".into()) }
    else if f.sort == Sort::Currency { Some("Stackable Currency".into()) } else { None }
}
/// The item as a fresh drop in an area of this level.
pub fn facts(f: &Found, t: &GameTables, rarity: &str, classes: &HashMap<Str, Str>, area: f64) -> Facts {
    let (no, zero) = (Some(false), Some(0.));
    let class = f.class.clone().or_else(|| classes.get(&f.base).cloned()).or_else(|| guess(f));
    let is = |c: &str| class.as_deref() == Some(c);
    let mut out = Facts {
        name: f.name.clone(), base_type: Some(f.base.clone()), rarity: Some(if f.sort == Sort::Unique { "Unique" } else if f.gear { rarity } else { "Normal" }.into()), item_level: Some(area),
        drop_level: t.facts.get(&f.base).map(|k| k.0 as f64), width: Some(f.size.0), height: Some(f.size.1), quality: zero, memory_strands: zero, identified: no, corrupted: no, mirrored: no, fractured: no, synthesised: no,
        replica: Some(f.sort == Sort::Unique && f.name.starts_with("Replica ")), foulborn: no, vestigial: no, transfigured: Some(f.transfigured), filter_base: f.filter_base.clone(), imbued: no, zana_memory: no, exceptional: no,
        crucible_tree: no, blighted_map: no, uber_blighted_map: no, any_enchantment: no, exarch_tier: zero, eater_tier: zero, corrupted_mods: zero, enchantments: Some(vec![]), area_level: Some(area),
        stack_size: (matches!(f.sort, Sort::Currency | Sort::Card) || is("Stackable Currency")).then_some(1.), gem_level: (f.sort == Sort::Gem).then_some(1.), ..Facts::default()
    };
    if is("Waystones") {
        out.waystone_tier = f.base.rsplit_once("(Tier ").and_then(|(_, n)| n.strip_suffix(')')?.parse().ok());
    } else if f.sort == Sort::Map || is("Maps") {
        // A map's tier follows the area it drops in.
        let tier = (area - 67.).clamp(1., 16.);
        (out.map_tier, out.drop_level) = (Some(tier), Some(67. + tier));
        if let Some(kind) = f.base.strip_suffix("Map").filter(|k| matches!(*k, "" | "Blighted " | "Blight-ravaged ")) {
            (out.blighted_map, out.uber_blighted_map) = (Some(kind == "Blighted "), Some(kind == "Blight-ravaged "));
            out.base_type = Some(format!("Map (Tier {tier})").into());
        }
    }
    out.item_class = class;
    out
}

/// A copied item: its title for the box, the base found in it, and what its own
/// lines say, its mods aside (`item_facts` reads those).
pub fn copied(text: &str, list: &[Found], t: &GameTables, classes: &HashMap<Str, Str>, area: f64) -> Option<(String, Found, Facts)> {
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let after = |k: &str| lines.iter().find_map(|l| l.strip_prefix(k)).map(str::trim);
    let number = |k: &str| after(k).and_then(|v| v.trim_start_matches('+').split(|c: char| !c.is_ascii_digit()).next()?.parse::<f64>().ok());
    let (class, rarity) = (after("Item Class:")?, after("Rarity:")?);
    let from = lines.iter().position(|l| l.starts_with("Rarity:"))? + 1;
    let names: Vec<&str> = lines[from..].iter().copied().take_while(|l| !l.starts_with("---") && !l.is_empty()).collect();
    let last = *names.last()?;
    let of = |n: &str| list.iter().find(|f| f.sort != Sort::Unique && f.lower == n.to_lowercase());
    // A magic item's title is its affixes around the base.
    let plain = last.strip_prefix("Superior ").unwrap_or(last);
    let f = of(plain).or_else(|| inside(list, &format!("{} ", plain.to_lowercase())).into_iter().find(|f| f.sort != Sort::Unique))?.clone();
    let is = |l: &str| lines.contains(&l);
    let mut out = facts(&f, t, rarity, classes, area);
    (out.item_class, out.rarity) = (Some(class.into()), Some(rarity.into()));
    out.item_level = number("Item Level:").or(out.item_level);
    out.quality = number("Quality:").or(out.quality);
    out.stack_size = number("Stack Size:").or(out.stack_size);
    out.map_tier = number("Map Tier:").or(out.map_tier);
    if f.sort == Sort::Gem { out.gem_level = number("Level:").or(out.gem_level) }
    (out.identified, out.corrupted, out.mirrored) = (Some(!is("Unidentified")), Some(is("Corrupted")), Some(is("Mirrored")));
    (out.fractured, out.synthesised) = (Some(is("Fractured Item")), Some(is("Synthesised Item")));
    out.influences = ["Shaper", "Elder", "Crusader", "Redeemer", "Hunter", "Warlord"].iter().filter(|i| is(&format!("{i} Item"))).map(|i| Str::from(*i)).collect();
    let title = match names[..] { [own, base] => format!("{own}, {base}"), _ => last.to_string() };
    Some((title, f, out))
}

// ---- where a rule is ----

#[derive(Debug, Clone, PartialEq)]
pub enum Place { Loot(Loot, Option<Focus>), Tab(Tab), /** An item with no row of its own (a gem's level nobody sells): its page, searched for its name. */ Search(Kind, Str) }

/// The page of an item that a rule for many items caught and that has no row: searched where every item has a name of its own.
fn no_row(f: &Facts, game: Game) -> Option<Place> {
    let kind = kind_of(f, game);
    (matches!(kind, Kind::Gems | Kind::Cards | Kind::Uniques) && !f.name.is_empty()).then(|| Place::Search(kind, f.name.clone()))
}
/// The page a rule is on; None when it has none.
pub fn place(kind: &str, tier: &str, conds: &[Cond], facts: Option<&Facts>, rows: &[Row], game: Game) -> Option<Place> {
    let priced = |k: Kind, at: Option<Focus>| Some(if k == Kind::Special { Place::Tab(Tab::Gear) } else { Place::Loot(Loot::Priced(k), at) });
    match kind {
        "woke->levelling" | "woke->build" => return Some(Place::Loot(Loot::Levelling, None)),
        "woke->rule" => return Some(Place::Loot(Loot::OwnRules, None)),
        "woke->look" => return Some(Place::Tab(Tab::Style)),
        "woke->gear" | "woke->weights" => return Some(Place::Tab(Tab::Gear)),
        // The filter's plain rules, for what no other rule caught: the item's row, as the Alt+F card.
        own_base::REST => return match tier {
            "rares" | "plaingear" => Some(Place::Tab(Tab::Gear)),
            t if t.starts_with("maps") => place(TYPE, "mapfloor", conds, facts, rows, game),
            _ => {
                let f = facts?;
                if let Some(r) = row(rows, f, conds, game) { return priced(r.cat.kind(), Some(Focus::Item(r.name.clone()))) }
                // Right after the start: a gem's rows come with the prices.
                (tier == "gems" && !rows.iter().any(|r| r.cat.kind() == Kind::Gems)).then(|| no_row(f, game)).flatten()
            }
        },
        TYPE => {}
        _ => return None,
    }
    if tier.len() == 2 && tier.starts_with('s') && let Some(f) = facts {
        if let Some(r) = row(rows, f, conds, game) { return priced(r.cat.kind(), Some(Focus::Item(r.name.clone()))) }
        if let Some(p) = no_row(f, game) { return Some(p) }
    }
    if let Some((cat, name)) = tier.strip_prefix("cat:").and_then(|t| t.split_once(':')) {
        let cat = Cat::parse(cat)?;
        return priced(cat.kind(), Some(if name.is_empty() { Focus::Section(cat) } else { Focus::Item(name.into()) }));
    }
    match tier {
        "mapfloor" if game == Game::Poe2 => Some(Place::Loot(Loot::Waystones, None)),
        "mapfloor" => priced(Kind::Maps, None),
        "recipes" => Some(Place::Loot(Loot::Recipes, None)),
        "levelling" => Some(Place::Loot(Loot::Levelling, None)),
        "chancing" => Some(Place::Loot(Loot::Chancing, None)),
        t if t.starts_with("u-") => priced(Kind::Uniques, None),
        t => match Cat::parse(t).filter(|c| c.kind() == Kind::League) { Some(c) => priced(Kind::League, Some(Focus::Section(c))), None => priced(facts.map_or(Kind::Currency, |f| kind_of(f, game)), None) },
    }
}
/// The page of an item with no row of its own, as before the first prices: by the class the game gives it.
fn kind_of(f: &Facts, game: Game) -> Kind {
    let class = f.item_class.as_deref().unwrap_or("");
    let unique = f.rarity.as_deref() == Some("Unique");
    match class {
        c if c.ends_with(" Gems") => Kind::Gems,
        "Divination Cards" => Kind::Cards,
        "Map Fragments" | "Misc Map Items" | "Pinnacle Keys" => Kind::Fragments,
        "Vault Keys" => if game == Game::Poe2 { Kind::Fragments } else { Kind::League },
        "Relics" | "Expedition Logbook" | "Expedition Logbooks" => Kind::League,
        "Maps" => Kind::Maps,
        "Jewels" | "Abyss Jewels" if !unique => Kind::Jewels,
        _ if unique => Kind::Uniques,
        _ => Kind::Currency,
    }
}
fn same(a: &Cond, b: &Cond) -> bool {
    let op = |c: &Cond| if c.op == "=" || c.op == "==" { Str::default() } else { c.op.clone() };
    a.key == b.key && op(a) == op(b) && a.values == b.values
}
/// The row an item belongs to: the one whose own conditions the rule that
/// caught it has, else the plain one of its name, else the dearest that fits.
pub fn row<'a>(rows: &'a [Row], f: &Facts, rule: &[Cond], game: Game) -> Option<&'a Row> {
    let name = f.base_type.as_ref().unwrap_or(&f.name).as_str();
    fn conds(r: &Row) -> &[Cond] { r.conds.as_deref().unwrap_or(&[]) }
    // A unique's row is never a magic, rare or white item's.
    let its = |r: &&Row| r.cat.kind() != Kind::Uniques || f.rarity.as_deref().is_none_or(|x| x == "Unique");
    let gem = f.item_class.as_deref().is_some_and(|c| c.ends_with(" Gems"));
    if gem && game == Game::Poe1 {
        let band = |c: &[Cond]| -> Vec<Cond> { c.iter().filter(|c| matches!(c.key.as_str(), "GemLevel" | "Quality" | "Corrupted")).cloned().collect() };
        let mine: Vec<&Row> = rows.iter().filter(|r| r.cat.kind() == Kind::Gems && r.bt.as_deref() == Some(name)).collect();
        if rule.iter().any(|c| c.key == "GemLevel") {
            let want = band(rule);
            let hit = mine.iter().copied().find(|r| { let b = band(conds(r)); !b.is_empty() && b.len() == want.len() && b.iter().zip(&want).all(|(a, b)| same(a, b)) });
            if let Some(r) = hit { return Some(r) }
        }
        let fits = |r: &&Row| crate::names::gem_variant(&r.name).is_some_and(|(l, q, c)| f.gem_level.unwrap_or(1.) >= l as f64 && f.quality.unwrap_or(0.) >= q as f64 && (!c || f.corrupted == Some(true)));
        return mine.into_iter().filter(fits).max_by(|a, b| a.chaos.total_cmp(&b.chaos));
    }
    let own = |r: &Row| r.bt.as_deref().unwrap_or(&r.name) == name;
    let named = |r: &Row| own(r) || r.bts.as_ref().is_some_and(|b| b.iter().any(|b| b == name));
    let mut fits: Vec<&Row> = rows.iter().filter(|r| named(r) && !conds(r).is_empty() && conds(r).iter().all(|c| rule.iter().any(|x| same(x, c)))).collect();
    fits.sort_by_key(|r| std::cmp::Reverse((conds(r).len(), own(r))));
    let hit = fits.first().copied().or_else(|| rows.iter().find(|r| r.name == name && conds(r).is_empty())).filter(its);
    hit.or_else(|| {
        let covers = |r: &&Row| match &r.bts { Some(b) if b.is_empty() => Some(&r.cls) == f.item_class.as_ref(), Some(b) => b.iter().any(|b| b == name), None => own(r) };
        rows.iter().filter(its).filter(covers).filter(|r| conds(r).iter().all(|c| eval(game, c, f) != Some(false))).max_by(|a, b| a.chaos.total_cmp(&b.chaos))
    })
}
/// The rule an item's own rule was made from, else the rule itself.
pub fn origin<'a>(b: &'a Block, edits: &'a [woke_loot::edits::Edit]) -> (&'a str, &'a str) {
    let made = b.edit_id.filter(|_| b.kind == "woke->own").and_then(|id| edits.iter().find(|e| e.id == id)).and_then(|e| match &e.what { woke_loot::edits::What::Item { tier, .. } => Some((e.rule.as_str(), tier.as_str())), _ => None });
    made.unwrap_or((b.kind.as_str(), b.tier.as_str()))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn item(name: &str, sort: Sort) -> Found { Found { name: name.into(), lower: name.to_lowercase(), sort, base: name.into(), class: None, gear: sort == Sort::Base, size: (1., 1.), transfigured: false, filter_base: None } }
    fn names<'a>(list: &'a [Found], q: &str) -> Vec<&'a str> { search(list, q).into_iter().map(|f| f.name.as_str()).collect() }
    #[test]
    fn best_first() {
        let list = [item("Vaal Grace", Sort::Gem), item("Grace", Sort::Gem), item("Disgrace", Sort::Unique), item("Graceful Orb", Sort::Currency), item("Grace of Ice", Sort::Unique)];
        assert_eq!(names(&list, "grace"), ["Grace", "Graceful Orb", "Grace of Ice", "Vaal Grace", "Disgrace"]);
        assert_eq!(names(&list, " g"), Vec::<&str>::new());
        assert_eq!(names(&list, "vaal grace"), ["Vaal Grace"]);
    }
    #[test]
    fn a_rares_title_finds_its_base() {
        let list = [item("Arrow Quiver", Sort::Base), item("Spike-Point Arrow Quiver", Sort::Base), item("Nails", Sort::Item)];
        assert_eq!(names(&list, "Doom Nails, Spike-Point Arrow Quiver"), ["Spike-Point Arrow Quiver", "Nails"]);
    }
    #[test]
    fn rules_and_their_pages() {
        let at = |kind: &str, tier: &str, game| place(kind, tier, &[], None, &[], game);
        assert_eq!(at("woke->currency", "mapfloor", Game::Poe1), Some(Place::Loot(Loot::Priced(Kind::Maps), None)));
        assert_eq!(at("woke->currency", "mapfloor", Game::Poe2), Some(Place::Loot(Loot::Waystones, None)));
        assert_eq!(at("woke->currency", "cat:orbs:Chaos Orb", Game::Poe1), Some(Place::Loot(Loot::Priced(Kind::Currency), Some(Focus::Item("Chaos Orb".into())))));
        assert_eq!(at("woke->currency", "lgheist", Game::Poe1), Some(Place::Loot(Loot::Priced(Kind::League), Some(Focus::Section(Cat::Lgheist)))));
        assert_eq!(at("woke->currency", "u-t1", Game::Poe1), Some(Place::Loot(Loot::Priced(Kind::Uniques), None)));
        assert_eq!(at("woke->look", "x", Game::Poe1), Some(Place::Tab(Tab::Style)));
        // With no prices yet there are no rows: an item still opens its own page.
        for g in [Game::Poe1, Game::Poe2] {
            for (class, kind) in [("Skill Gems", Kind::Gems), ("Support Gems", Kind::Gems), ("Divination Cards", Kind::Cards), ("Stackable Currency", Kind::Currency)] {
                let f = Facts { item_class: Some(class.into()), ..Facts::default() };
                assert_eq!(place("woke->currency", "s3", &[], Some(&f), &[], g), Some(Place::Loot(Loot::Priced(kind), None)), "{class}");
            }
        }
        assert_eq!(at("maps->blighted", "x", Game::Poe1), None);
        // The plain rules for what no other rule caught.
        for g in [Game::Poe1, Game::Poe2] {
            for t in ["rares", "plaingear"] { assert_eq!(at("woke->rest", t, g), Some(Place::Tab(Tab::Gear)), "{t}") }
            for t in ["unknown", "currency"] { assert_eq!(at("woke->rest", t, g), None, "{t}") }
            // A unique jewel is a unique first, and the page is searched for an item that has a name.
            let f = Facts { name: "Voices".into(), item_class: Some("Jewels".into()), rarity: Some("Unique".into()), ..Facts::default() };
            assert_eq!(place("woke->currency", "s3", &[], Some(&f), &[], g), Some(Place::Search(Kind::Uniques, "Voices".into())));
        }
        assert_eq!(at("woke->rest", "maps-t16", Game::Poe1), Some(Place::Loot(Loot::Priced(Kind::Maps), None)));
        assert_eq!(at("woke->rest", "maps-t16", Game::Poe2), Some(Place::Loot(Loot::Waystones, None)));
    }
}
