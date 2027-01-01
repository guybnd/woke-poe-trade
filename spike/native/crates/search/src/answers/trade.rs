//! "trade ring 70 life 30 fire res": a search on the trade site from words. And
//! a base with an affix by its name: "dictator longsword".
use super::*;
use super::classes::{Class, asked};
use super::pool::{Mods, Side, kind_of_base, kinds_of, same_category};
use crate::text::{letters, one_line, plain};
use serde_json::{Map, Value, json};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use woke_core::data::{Namespace, StatOrGroup};
use woke_core::parser::meta::ItemCategory;
use woke_net::js::num;
use woke_price::actions::runes::Pools;
use woke_price::add::{Index, explicit_on};
use woke_price::suggest::key;
use woke_search_rows::{Field, Row, Tip};

// ---- numbers that aren't a stat's ----

fn tidy(s: &str) -> String { re!(",+").replace_all(&one_line(s).replace(" ,", ","), ",").trim_end_matches(',').trim().into() }
/// "max level 30", anywhere in it: what's left, and the number. "item level 82"
/// is another thing, and so is most likely a bare "lvl 84": past 70 it takes a word.
fn take_level(text: &str) -> (String, Option<f64>) {
    const BARE: f64 = 70.;
    let words = std::iter::once((0, 0)).chain(text.match_indices(' ').map(|(i, _)| (i, i + 1)));
    for (at, from) in words {
        if from > 0 && re!(r"(?i)\b(?:item|gem|area|map|monster)$").is_match(&text[..at]) { continue }
        let Some(m) = re!(r"(?i)^((?:(?:max(?:imum)?|up to|under|for) )?(?:req(?:uired)? )?)(?:level|lvl|lv) ?([0-9]{1,3})(?: |,|$)").captures(&text[from..]) else { continue };
        let n: f64 = m[2].parse().unwrap_or(0.);
        if n < 1. || n > if m[1].is_empty() { BARE } else { 100. } { break }
        return (tidy(&format!("{} {}", &text[..at], &text[from + m.get(2).map_or(0, |d| d.end())..])), Some(n));
    }
    (text.into(), None)
}
/// "10 uses": of a tablet.
fn take_uses(text: &str) -> (String, Option<f64>) {
    let Some(m) = re!(r"(?i)(^| )(?:([0-9]{1,2})\+? ?uses?(?: (?:left|remaining))?|uses?(?: left| remaining)? ?([0-9]{1,2})\+?)( |,|$)").captures(text) else { return (text.into(), None) };
    let (all, end) = (m.get(0).map_or(0..0, |m| m.range()), m.get(4).map_or(0, |m| m.start()));
    (tidy(&format!("{} {}", &text[..all.start], &text[end..])), m.get(2).or(m.get(3)).and_then(|n| n.as_str().parse().ok()))
}
fn level_field(typed: &str) -> Section { let (rest, value) = take_level(typed); Section::field(Field { label: "Max Level".into(), value, max: 100, with: format!("{rest} max level {{n}}"), without: rest }) }
fn uses_field(typed: &str) -> Section { let (rest, value) = take_uses(typed); Section::field(Field { label: "Uses Left".into(), value, max: 20, with: format!("{rest} {{n}} uses"), without: rest }) }

// ---- the site's search ----

#[derive(Clone, Default)]
struct Item { name: Option<String>, base: Option<String>, category: Option<&'static str>, plain: bool, /** The item classes it can be. */ classes: Vec<String>, label: String }
/// `ids`: any of which will do.
struct Stat { ids: Vec<String>, min: f64, /** Its number is of the "reduced" wording: 30 is -30 to the site. */ reversed: bool, label: String }
struct Prop { group: &'static str, key: &'static str, min: f64, label: &'static str }
#[derive(Default)]
struct Wanted { item: Option<Item>, stats: Vec<Stat>, props: Vec<Prop>, level: Option<f64>, uses: Option<f64>, unknown: Vec<String> }

/// The number as the site's own links have it: 70, not 70.0.
fn n(x: f64) -> Value { if x.fract() == 0. { json!(x as i64) } else { json!(x) } }
/// None without a league.
fn link(w: &Wanted, cx: &Cx) -> Option<String> {
    if cx.league.is_empty() { return None }
    let (mut query, mut groups) = (Map::new(), Map::new());
    query.insert("status".into(), json!({ "option": "online" }));
    let mut put = |group: &str, key: &str, value: Value| { groups.entry(group).or_insert_with(|| json!({ "filters": {} }))["filters"][key] = value };
    if let Some(i) = &w.item {
        if let Some(name) = &i.name { query.insert("name".into(), json!(name)); }
        if let Some(base) = &i.base { query.insert("type".into(), json!(base)); }
        if let Some(c) = i.category { put("type_filters", "category", json!({ "option": c })) }
        if i.plain { put("type_filters", "rarity", json!({ "option": "nonunique" })) }
    }
    for p in &w.props { put(p.group, p.key, json!({ "min": n(p.min) })) }
    if let Some(l) = w.level { put("req_filters", "lvl", json!({ "max": n(l) })) }
    if !groups.is_empty() { query.insert("filters".into(), groups.into()); }
    let one = |id: &str, min: f64| json!({ "id": id, "value": { "min": n(min) } });
    let of = |id: &str, s: &Stat| if s.reversed { json!({ "id": id, "value": { "max": n(-s.min) } }) } else { one(id, s.min) };
    let mut all: Vec<Value> = w.stats.iter().filter(|s| s.ids.len() == 1).map(|s| of(&s.ids[0], s)).collect();
    all.extend(w.uses.map(|u| one("pseudo.pseudo_number_of_uses_remaining", u)));
    // Any of a stat's versions, as the price check asks it.
    let any = w.stats.iter().filter(|s| s.ids.len() > 1).map(|s| json!({ "type": "count", "value": { "min": 1 }, "filters": s.ids.iter().map(|id| of(id, s)).collect::<Vec<_>>() }));
    query.insert("stats".into(), std::iter::once(json!({ "type": "and", "filters": all })).chain(any).collect());
    let body = woke_net::trade::poe2::for_game(&json!({ "query": query, "sort": { "price": "asc" } }), cx.poe2);
    Some(woke_net::trade::poe2::search_url("www.pathofexile.com", cx.league, &body, cx.poe2))
}
fn with_link(card: Card, url: Option<String>) -> Card { match url { Some(u) => card.action(Action::url("Open in Trade", u)), None => card.section(Section::line("Pick a league in the settings first.")) } }

/// The site's name for a class; it has axes, maces and swords by hand only: a search each.
fn on_site(class: &Class) -> Vec<Item> {
    let hands = |one, two| [("One", one), ("Two", two)].into_iter().zip(class.classes).map(|((hand, category), c)| Item { category: Some(category), classes: vec![(*c).into()], label: format!("{hand}-handed {}", class.label.to_lowercase()), ..Item::default() }).collect();
    let category = match class.label {
        "Axes" => return hands("weapon.oneaxe", "weapon.twoaxe"), "Maces" => return hands("weapon.onemace", "weapon.twomace"), "Swords" => return hands("weapon.onesword", "weapon.twosword"),
        "Helmets" => "armour.helmet", "Body Armours" => "armour.chest", "Boots" => "armour.boots", "Gloves" => "armour.gloves", "Shields" => "armour.shield", "Bucklers" => "armour.buckler", "Foci" => "armour.focus", "Quivers" => "armour.quiver",
        "Amulets" => "accessory.amulet", "Rings" => "accessory.ring", "Belts" => "accessory.belt", "Flasks" => "flask", "Charms" => "azmeri.charm", "Jewels" => "jewel", "Tinctures" => "tincture",
        "Bows" => "weapon.bow", "Crossbows" => "weapon.crossbow", "Spears" => "weapon.spear", "Flails" => "weapon.flail", "Talismans" => "weapon.talisman", "Traps" => "weapon.trap", "Claws" => "weapon.claw", "Daggers" => "weapon.dagger",
        "Wands" => "weapon.wand", "Sceptres" => "weapon.sceptre", "Staves" => "weapon.staff", "Quarterstaves" => "weapon.warstaff", "Weapons" => "weapon", _ => return vec![],
    };
    vec![Item { category: Some(category), classes: class.classes.iter().map(|c| (*c).into()).collect(), label: class.label.into(), ..Item::default() }]
}

// ---- a stat's ids ----

struct Rolls(Option<Pools>);
/// PoE 2's stats hold their local and global ids together: those the classes roll,
/// or all of them when that's none.
fn rolled(w: &World, ids: Vec<String>, classes: &[String]) -> Vec<String> {
    if !w.poe2 || ids.len() < 2 || classes.is_empty() { return ids }
    let all = w.kept(|w| Rolls(Pools::load(&w.root.join("data"))));
    let Some(pools) = &all.0 else { return ids };
    let rolls: HashSet<u32> = classes.iter().flat_map(|c| pools.of_class(&re!("^(One|Two)-Handed ").replace(c, "$1 Hand "))).collect();
    let own: Vec<String> = ids.iter().filter(|id| id.rsplit('_').next().and_then(|n| n.parse().ok()).is_some_and(|n: u32| rolls.contains(&n))).cloned().collect();
    if own.is_empty() { ids } else { own }
}
fn once(ids: impl IntoIterator<Item = String>) -> Vec<String> { let mut out = vec![]; for id in ids { if !out.contains(&id) { out.push(id) } } out }
fn explicit(s: &woke_core::data::Stat) -> &[String] { s.trade.ids.get("explicit").unwrap_or(&[]) }

/// What players type for a stat, and the lines it can mean: the first the game has.
struct Word { words: &'static str, refs: &'static [&'static str], /** A weapon's line instead. */ weapon: Option<&'static str>, label: &'static str, /** The site's own total. */ total: bool }
const fn s(words: &'static str, refs: &'static [&'static str], label: &'static str) -> Word { Word { words, refs, weapon: None, label, total: false } }
const WORDS: [Word; 24] = [
    s("life|hp|max life", &["+# to maximum Life"], "maximum Life"), s("mana|max mana", &["+# to maximum Mana"], "maximum Mana"), s("es|energy shield", &["+# to maximum Energy Shield"], "maximum Energy Shield"),
    s("fire res|fire resistance|fire", &["+#% to Fire Resistance"], "Fire Resistance"), s("cold res|cold resistance|cold", &["+#% to Cold Resistance"], "Cold Resistance"),
    s("lightning res|light res|lightning resistance|lightning|light", &["+#% to Lightning Resistance"], "Lightning Resistance"), s("chaos res|chaos resistance|chaos", &["+#% to Chaos Resistance"], "Chaos Resistance"),
    s("all res|ele res|all ele res|all elemental resistances", &["+#% to all Elemental Resistances"], "all Elemental Resistances"), s("ms|movement speed|move speed|movespeed", &["#% increased Movement Speed"], "Movement Speed"),
    s("str|strength", &["+# to Strength"], "Strength"), s("dex|dexterity", &["+# to Dexterity"], "Dexterity"), s("int|intelligence", &["+# to Intelligence"], "Intelligence"),
    s("all attributes|attributes|attr", &["+# to all Attributes"], "all Attributes"), s("spirit", &["+# to Spirit"], "Spirit"), s("attack speed|as", &["#% increased Attack Speed"], "Attack Speed"), s("cast speed|cs", &["#% increased Cast Speed"], "Cast Speed"),
    Word { weapon: Some("#% increased Critical Strike Chance"), ..s("crit|crit chance", &["#% increased Critical Hit Chance", "#% increased Global Critical Strike Chance"], "Critical Chance") },
    s("rarity|item rarity|iir", &["#% increased Rarity of Items found"], "Rarity of Items found"), s("phys|physical damage|inc phys", &["#% increased Physical Damage"], "increased Physical Damage"), s("spell damage|spell dmg", &["#% increased Spell Damage"], "increased Spell Damage"),
    s("armour|armor", &["+# to Armour"], "Armour"), s("evasion|eva", &["+# to Evasion Rating"], "Evasion Rating"),
    Word { total: true, ..s("total res|total ele res|total elemental resistance", &["+#% total Elemental Resistance"], "total Elemental Resistance") }, Word { total: true, ..s("total life", &["+# total maximum Life"], "total maximum Life") },
];
fn ids_of(w: &World, word: &Word, item: Option<&Item>) -> Vec<String> {
    // PoE 2's data words them without the "+".
    let find = |r: &str| w.data.stat_by_ref(r).or_else(|| w.data.stat_by_ref(r.strip_prefix('+')?));
    if word.total { return find(word.refs[0]).and_then(|g| g.stats().iter().find_map(|s| s.trade.ids.get("pseudo")?.first().cloned())).into_iter().collect() }
    let classes = item.map_or(&[][..], |i| &i.classes);
    let own = word.weapon.as_slice();
    if classes.is_empty() { return once(word.refs.iter().chain(own).filter_map(|r| find(r)).flat_map(|g| g.stats().iter().flat_map(|s| explicit(s).to_vec()).collect::<Vec<_>>())) }
    let ids = once(classes.iter().flat_map(|c| {
        let c = ItemCategory::from(c.as_str());
        let mut refs = if c.is_weapon() { own.iter().chain(word.refs) } else { word.refs.iter().chain(own) };
        let Some(group) = refs.find_map(|r| find(r)) else { return vec![] };
        let index = Index::of(group.stats().iter().cloned(), false);
        index.first().filter(|e| !e.explicit().is_empty()).map(|e| explicit_on(Some(&group), e, &c)).unwrap_or_default()
    }));
    // A named item takes any of them.
    if item.is_some_and(|i| i.category.is_some()) { rolled(w, ids, classes) } else { ids }
}
/// A mod line's, on these classes; on anything, any version.
fn ids_of_line(w: &World, line: &str, classes: &[String]) -> (Vec<String>, bool) {
    // Only the stats with its longest run of words are read, not the whole file.
    let run = line.split(|c: char| !c.is_alphabetic() && !" ',%".contains(c)).fold("", |a, b| if b.chars().count() > a.chars().count() { b } else { a }).trim();
    if run.is_empty() { return (vec![], false) }
    let index = Index::of(w.data.stats(run, &[]), false);
    let Some(entry) = index.of_line(line).or_else(|| index.of_reduced_line(line)) else { return (vec![], false) };
    let group = w.data.stat_by_ref(&entry.stat_ref);
    let own = group.as_ref().and_then(|g| g.stats().iter().find(|s| s.ref_ == entry.stat_ref));
    let reversed = own.is_some_and(|s| s.matchers.iter().find(|m| key(&m.string) == key(line)).is_some_and(|m| m.negates() != (s.trade.inverted == Some(true))));
    if classes.is_empty() {
        let all = group.as_ref().map_or(&[][..], StatOrGroup::stats);
        return (once(entry.explicit().iter().cloned().chain(all.iter().filter(|s| s.ref_ == entry.stat_ref).flat_map(|s| explicit(s).to_vec()))), reversed);
    }
    (once(classes.iter().flat_map(|c| rolled(w, explicit_on(group.as_ref(), entry, &ItemCategory::from(c.as_str())), std::slice::from_ref(c)))), reversed)
}

// ---- "trade ..." ----

/// A unique or a base by its name in small letters, with its class.
struct Names(HashMap<String, (String, bool, Option<String>)>);
fn names(w: &World) -> Names {
    let (mut out, mut classes) = (HashMap::<String, (String, bool, String)>::new(), HashMap::new());
    for i in w.data.items("\"namespace\":\"", &[]) {
        let unique = i.namespace == Namespace::Unique;
        if !unique && (i.namespace != Namespace::Item || i.craftable.is_none()) { continue }
        if let Some(c) = &i.craftable { classes.insert(i.ref_name.clone(), same_category(c.category.as_str()).into_owned()); }
        let k = i.ref_name.to_lowercase();
        if !unique && out.contains_key(&k) { continue }
        let base = i.unique.map_or_else(|| i.ref_name.clone(), |u| u.base);
        out.insert(k, (i.ref_name, unique, base));
    }
    Names(out.into_iter().map(|(k, (name, unique, base))| (k, (name, unique, classes.get(&base).cloned()))).collect())
}
const TABLETS: &str = "TowerAugment";
/// The searches the words mean: one, or one a hand ("mace").
fn read(w: &World, said: &str) -> Vec<Wanted> {
    // "1,000" is one number.
    let joined = re!(r"([0-9]),([0-9]{3})\b").replace_all(said, "$1$2");
    let (rest, level) = take_level(&joined);
    let tablet = |s: &str| w.poe2 && re!(r"\btablets?\b").is_match(s);
    let (q, uses) = if tablet(&rest) { take_uses(&rest) } else { (rest, None) };
    let first = re!(r"(^| )\+?[0-9]").find(&q).map(|m| m.start());
    let head = q[..first.unwrap_or(q.len())].trim();
    let head = head.strip_suffix(',').unwrap_or(head);
    let tail = first.map_or(String::new(), |f| commas_out(&q[f..]));
    let mut items = vec![];
    if !head.is_empty() {
        if let Some(c) = asked(head, w.poe2).class { items = on_site(c) }
        if tablet(head) && re!(r"^(?:any )?(?:precursor )?tablets?$").is_match(head) { items = vec![Item { category: Some("map.tablet"), classes: vec![TABLETS.into()], label: "Any Tablet".into(), ..Item::default() }] }
        if items.is_empty() {
            let name = if tablet(head) { let h = head.replacen("precursor ", "", 1); h.strip_suffix("tablets").map_or(h.clone(), |h| format!("{h}tablet")) } else { head.into() };
            if let Some((name, unique, class)) = w.kept(names).0.get(&name).cloned() {
                items.push(Item { name: unique.then(|| name.clone()), base: (!unique).then(|| name.clone()), classes: class.into_iter().collect(), label: name, ..Item::default() });
            }
        }
    }
    let unknown = if items.is_empty() && !head.is_empty() { vec![head.to_string()] } else { vec![] };
    let items: Vec<Option<Item>> = if items.is_empty() { vec![None] } else { items.into_iter().map(Some).collect() };
    items.into_iter().map(|item| {
        let mut out = Wanted { level, unknown: unknown.clone(), ..Wanted::default() };
        for m in re!(r"\+?([0-9]+(?:\.[0-9]+)?)%? ?([^0-9+]+)").captures_iter(&tail) {
            let min: f64 = m[1].parse().unwrap_or(0.);
            let words = m[2].trim();
            let words = ["to ", "of ", "increased ", "inc "].iter().find_map(|p| words.strip_prefix(p)).unwrap_or(words);
            let words = words.strip_suffix(" and").unwrap_or(words);
            let prop = match words {
                "dps" => Some(("weapon_filters", "dps", "DPS")), "pdps" | "phys dps" | "physical dps" => Some(("weapon_filters", "pdps", "Physical DPS")), "edps" | "ele dps" | "elemental dps" => Some(("weapon_filters", "edps", "Elemental DPS")),
                "link" | "links" | "l" | "linked" if !w.poe2 => Some(("socket_filters", "links", "Links")), _ => None,
            };
            if let Some((group, key, label)) = prop { out.props.push(Prop { group, key, min, label }); continue }
            let known = WORDS.iter().find(|s| s.words.split('|').any(|w| w == words)).map(|s| (s, ids_of(w, s, item.as_ref()))).filter(|k| !k.1.is_empty());
            match known { Some((s, ids)) => out.stats.push(Stat { ids, min, reversed: false, label: s.label.into() }), None => out.unknown.push(format!("{} {words}", &m[1])) }
        }
        if item.as_ref().is_some_and(is_tablet) { out.uses = uses }
        out.item = item;
        out
    }).collect()
}
fn is_tablet(i: &Item) -> bool { i.classes.iter().any(|c| c == TABLETS) }
/// Commas between words go, those in a number stay.
fn commas_out(s: &str) -> String {
    let b = s.as_bytes();
    let digit = |i: Option<usize>| i.and_then(|i| b.get(i)).is_some_and(u8::is_ascii_digit);
    one_line(&s.char_indices().map(|(i, c)| if c == ',' && !(digit(i.checked_sub(1)) && digit(Some(i + 1))) { ' ' } else { c }).collect::<String>())
}

pub fn words(w: &World, typed: &str, ask: &Ask) -> Vec<Card> {
    let (q, typed) = (plain(typed), typed.trim());
    let asks = ["trade ", "wtb ", "buy "].iter().find_map(|p| q.strip_prefix(p));
    // PoE 2's tablets need no "trade" in front.
    let bare = asks.is_none() && w.poe2 && re!(r"\btablets?\b").is_match(&q);
    let said = asks.unwrap_or(if bare { &q } else { "" });
    if said.encode_utf16().count() < 3 { return vec![] }
    let all = read(w, said).into_iter().filter(|w| if bare { w.item.as_ref().is_some_and(is_tablet) && w.unknown.is_empty() } else { w.item.is_some() || !w.stats.is_empty() || !w.props.is_empty() });
    all.enumerate().map(|(i, r)| {
        let row = |label: &str, min: f64| Row::new(label).value(format!("{} or more", num(min)));
        let rows: Vec<Row> = r.props.iter().map(|p| row(p.label, p.min)).chain(r.stats.iter().map(|s| row(&s.label, s.min))).collect();
        let tablet = r.item.as_ref().is_some_and(is_tablet);
        let mut sub = if tablet { r.uses.map_or("any uses left".into(), |u| format!("{}+ Uses Left", num(u))) } else if rows.is_empty() { "no stat filters".into() } else { crate::text::count(rows.len(), "stat filter") };
        if let Some(l) = r.level { sub += &format!(" · up to level {}", num(l)) }
        // Not its numbers: the card stays picked while its boxes change them.
        let id = format!("trade-words:{}{}", take_uses(&take_level(said).0).0, if i > 0 { format!(":{i}") } else { String::new() });
        let url = link(&r, &ask.cx);
        let (label, name, base) = r.item.map_or(("Any Item".into(), None, None), |i| (i.label, i.name, i.base));
        let mut card = Card::new(id, "Trade", format!("Search Trade: {label}"), sub, "fas fa-scale-balanced");
        card.tip = name.clone().or(base).map(Tip::of);
        with_link(card.section(if tablet { uses_field(typed) } else { level_field(typed) }).sections(name.map(|n| Section::rows(vec![Row::new(&n).item(&n)])))
            .sections((!rows.is_empty()).then(|| Section::rows(rows).label("Stats")))
            .sections((!r.unknown.is_empty()).then(|| Section::line(format!("Not understood, left out: {}.", r.unknown.join(", "))))), url)
    }).collect()
}

// ---- affixes by their names ----

/// "of the Titan" and "titan" are one name.
fn bare(name: &str) -> String { letters(re!("(?i)^of (?:the )?").replace(name, "").as_ref()) }
/// A name's mod, with its tier on each list that has it.
struct Affix { name: String, side: Side, text: String, kinds: Vec<(String, i64, i64)> }
struct Known { name: String, category: String, kind: String }
struct Affixes { all: Vec<Affix>, /** Their places by name, in the file's order. */ names: Vec<(String, Vec<usize>)>, at: HashMap<String, usize>, bases: Vec<(String, Known)>, things: HashSet<String> }
impl Affixes {
    fn read(w: &World) -> Affixes {
        let mods = Mods::of(w);
        let (mut all, mut names, mut at) = (Vec::<Affix>::new(), Vec::<(String, Vec<usize>)>::new(), HashMap::new());
        let mut seen: HashMap<(Side, &str, &str), usize> = HashMap::new();
        for kind in mods.kinds() {
            for m in mods.rolls(kind).into_iter().filter(|m| !m.name.is_empty()) {
                let i = *seen.entry((m.side, m.name, m.text)).or_insert_with(|| {
                    all.push(Affix { name: m.name.into(), side: m.side, text: m.text.into(), kinds: vec![] });
                    let key = bare(m.name);
                    let n = *at.entry(key.clone()).or_insert_with(|| { names.push((key, vec![])); names.len() - 1 });
                    names[n].1.push(all.len() - 1);
                    all.len() - 1
                });
                match all[i].kinds.iter_mut().find(|k| k.0 == *kind) { Some(k) => (k.1, k.2) = (m.tier, m.tiers), None => all[i].kinds.push((kind.to_string(), m.tier, m.tiers)) }
            }
        }
        let mut bases: Vec<(String, Known)> = vec![];
        let mut had = HashSet::new();
        for b in w.data.items("\"namespace\":\"ITEM\"", &["\"craftable\""]) {
            let Some(c) = b.craftable.as_ref().filter(|c| b.namespace == Namespace::Item && c.unique_only != Some(true)) else { continue };
            if had.contains(&b.ref_name) { continue }
            let Some(kind) = kind_of_base(w, &mods, &b) else { continue };
            had.insert(b.ref_name.clone());
            bases.push((letters(&b.ref_name), Known { category: same_category(c.category.as_str()).into_owned(), kind, name: b.ref_name }));
        }
        let things = w.things().all.iter().flat_map(|t| [letters(&t.name), letters(&t.ref_name)]).collect();
        Affixes { all, names, at, bases, things }
    }
    /// That name, else one it starts all but the last two letters of, else one a letter off.
    fn named(&self, typed: &str, typos: bool) -> Vec<usize> {
        let q = bare(typed);
        let n = q.chars().count();
        if n < 4 { return vec![] }
        if let Some(i) = self.at.get(&q) { return self.names[*i].1.clone() }
        let of = |keep: &dyn Fn(&str) -> bool| -> Vec<usize> { self.names.iter().filter(|k| keep(&k.0)).flat_map(|k| k.1.iter().copied()).collect() };
        let starts = of(&|k| k.starts_with(&q) && k.chars().count() - n <= 2);
        if !starts.is_empty() || !typos { return starts }
        of(&|k| one_off(k, &q) || k.strip_suffix('s').is_some_and(|k| one_off(k, &q)))
    }
}
/// One letter wrong or two swapped, from six letters.
fn one_off(a: &str, b: &str) -> bool {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    if a.len().min(b.len()) < 6 || a.len().abs_diff(b.len()) > 1 { return false }
    let i = a.iter().zip(&b).take_while(|(a, b)| a == b).count();
    let (x, y) = (&a[i..], &b[i..]);
    let cut = |s: &'_ [char], n: usize| s[n.min(s.len())..].to_vec();
    cut(x, 1) == cut(y, 1) || cut(x, 1) == y || x == cut(y, 1) || (x.len() > 1 && y.len() > 1 && x[0] == y[1] && x[1] == y[0] && x[2..] == y[2..])
}

struct Target { items: Vec<Item>, kinds: HashSet<String>, base: Option<String> }
fn target(w: &World, all: &Affixes, text: &str, fuzzy: bool) -> Option<Target> {
    let key = letters(text);
    // "ring of" light is a ring "of light", not a name to guess at.
    if key.chars().count() < 3 || re!(r"(?i)(?:^| )(?:of|the)$").is_match(text) { return None }
    // The class first: both games have a base that's just "Ring".
    let said = asked(text, w.poe2);
    if let Some(c) = said.class.filter(|_| !said.unique) {
        return Some(Target { items: on_site(c).into_iter().map(|i| Item { plain: true, ..i }).collect(), kinds: kinds_of(w.poe2, c, &Mods::of(w)).into_iter().flat_map(|k| k.1).collect(), base: None });
    }
    let b = &all.bases.iter().rfind(|b| b.0 == key).or_else(|| all.bases.iter().find(|b| fuzzy && one_off(&b.0, &key)))?.1;
    Some(Target { items: vec![Item { base: Some(b.name.clone()), plain: true, classes: vec![b.category.clone()], label: b.name.clone(), ..Item::default() }], kinds: [b.kind.clone()].into(), base: Some(b.name.clone()) })
}
type Hit = (Option<std::rc::Rc<Target>>, Vec<usize>);
/// What the words mean: an item with the affixes named around it, most of them as the item first.
fn split(w: &World, all: &Affixes, said: &[&str]) -> Vec<Hit> {
    for fuzzy in [false, true] {
        for n in (1..said.len()).rev() {
            for i in 0..=said.len() - n {
                let around: Vec<String> = [&said[..i], &said[i + n..]].into_iter().filter(|a| !a.is_empty()).map(|a| a.join(" ")).collect();
                // The names first: they're a lookup, a misspelt base is a walk over every base.
                let named: Vec<Vec<usize>> = around.iter().map(|a| all.named(a, true)).collect();
                if named.iter().any(Vec::is_empty) { continue }
                let Some(t) = target(w, all, &said[i..i + n].join(" "), fuzzy) else { continue };
                let fit: Vec<Vec<usize>> = named.into_iter().map(|l| l.into_iter().filter(|m| all.all[*m].kinds.iter().any(|k| t.kinds.contains(&k.0))).collect()).collect();
                if fit.iter().any(Vec::is_empty) { continue }
                let t = std::rc::Rc::new(t);
                if let [one] = &fit[..] { return one.iter().map(|m| (Some(t.clone()), vec![*m])).collect() }
                let pairs: Vec<Hit> = fit[0].iter().flat_map(|a| fit[1].iter().filter(|b| all.all[**b].side != all.all[*a].side).map(|b| (Some(t.clone()), vec![*a, *b]))).collect();
                if !pairs.is_empty() { return pairs }
            }
        }
    }
    // A name alone: that mod on anything.
    all.named(&said.join(" "), false).into_iter().map(|m| (None, vec![m])).collect()
}
/// The least a line's tier rolls, as the site counts it: "Adds # to #" by its average.
fn low_roll(line: &str) -> Option<f64> {
    if re!(r"-\(|\(-|(?:^|\s)-[0-9]").is_match(line) { return None }
    let lows: Vec<f64> = re!(r"\(([0-9]+(?:\.[0-9]+)?)-[0-9]+(?:\.[0-9]+)?\)|[0-9]+(?:\.[0-9]+)?").captures_iter(line).filter_map(|m| m.get(1).or(m.get(0))?.as_str().parse().ok()).collect();
    if lows.len() > 1 && key(line).contains("# to #") { return Some((lows.iter().sum::<f64>() / lows.len() as f64 * 10.).floor() / 10.) }
    lows.first().map(|l| if lows.len() > 1 { *l } else { (l * 10.).floor() / 10. })
}

pub fn affixes(w: &World, typed: &str, ask: &Ask) -> Vec<Card> {
    const MOST: usize = 3;
    let typed = typed.trim();
    let said = re!("(?i)^(?:trade|wtb|buy) ").replace(typed, "");
    let (rest, level) = take_level(&said);
    let whole = letters(&rest);
    let low = crate::text::fold_accents(&rest.to_lowercase());
    let words: Vec<&str> = low.split_whitespace().collect();
    if whole.encode_utf16().count() < 5 || words.len() > 10 { return vec![] }
    let all: Arc<Affixes> = w.kept(Affixes::read);
    let hits = split(w, &all, &words);
    // "Sapphire Ring", "Precision", "Gadiator Helmet": that thing, not an affix with its name.
    if hits.is_empty() || all.things.contains(&whole) || all.bases.iter().any(|b| one_off(&b.0, &whole)) { return vec![] }
    let mut out: Vec<Card> = vec![];
    for (target, mods) in &hits {
        let items = target.as_ref().map_or(vec![None], |t| t.items.iter().cloned().map(Some).collect());
        for item in items {
            if out.len() == MOST { return out }
            let mods: Vec<&Affix> = mods.iter().map(|m| &all.all[*m]).collect();
            if let Some(c) = affix_card(w, &mods, target.as_deref(), item, typed, level, &ask.cx).filter(|c| out.iter().all(|o| o.id != c.id)) { out.push(c) }
        }
    }
    out
}
fn affix_card(w: &World, mods: &[&Affix], target: Option<&Target>, item: Option<Item>, typed: &str, level: Option<f64>, cx: &Cx) -> Option<Card> {
    let lines: Vec<&str> = mods.iter().flat_map(|m| m.text.split('\n')).collect();
    let classes = item.as_ref().map_or(&[][..], |i| &i.classes);
    let stats: Vec<Stat> = lines.iter().filter_map(|l| { let (ids, reversed) = ids_of_line(w, l, classes); if ids.is_empty() { return None } Some(Stat { ids, reversed, min: low_roll(l)?, label: l.to_string() }) }).collect();
    if stats.is_empty() { return None }
    let base = target.and_then(|t| t.base.as_ref());
    let label = match (&item, base) { (None, _) => "gear".into(), (_, Some(b)) => b.clone(), (Some(i), _) => i.label.to_lowercase() };
    let of = |side: Side| mods.iter().filter(move |m| m.side == side).map(|m| m.name.as_str());
    let mut sub = lines.join(" · ");
    if let Some(l) = level { sub += &format!(" · up to level {}", num(l)) }
    let id = mods.iter().map(|m| format!("{}:{}:{}", m.side.title().to_lowercase(), m.name, m.text)).collect::<Vec<_>>().join("|");
    let mut card = Card::new(format!("affix:{label}:{id}"), "Trade", of(Side::Prefix).chain([&*label]).chain(of(Side::Suffix)).collect::<Vec<_>>().join(" "), sub, "fas fa-scale-balanced").section(level_field(typed));
    match base { Some(b) => { card = card.tip(Tip::of(b)).section(Section::rows(vec![Row::new(b).item(b)])) } None => card.not_item = Some("an affix on a kind of gear, not one item".into()) }
    for m in mods {
        // The tier on the lists it's for; none when they number it differently.
        let mut tiers: Vec<(i64, i64)> = m.kinds.iter().filter(|k| target.is_none_or(|t| t.kinds.contains(&k.0))).map(|k| (k.1, k.2)).collect();
        tiers.sort();
        tiers.dedup();
        let tier = match tiers[..] { [(t, of)] => format!(", tier {t} of {of}"), _ => String::new() };
        card = card.section(Section::rows(m.text.split('\n').map(|l| match stats.iter().find(|s| s.label == l) { Some(s) => Row::new(l).value(format!("{} or more", num(s.min))), None => Row::new(l).value("not searched").dim() }).collect()).label(format!("{} \"{}\"{tier}", m.side.title(), m.name)));
    }
    let url = link(&Wanted { item, stats, level, ..Wanted::default() }, cx);
    Some(with_link(card, url))
}
