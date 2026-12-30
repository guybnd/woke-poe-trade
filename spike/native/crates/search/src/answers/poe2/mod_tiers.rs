//! "maximum life", "ring cold res": a mod's tiers on a kind of gear.
use super::*;
use crate::answers::pool::{Mod, Mods, Side, kind_label, template};
use crate::text::{all_start, count, mod_words, norm, words};
use woke_net::js::{encode_uri_component, round, to_fixed};
use woke_search_rows::{Cell, Table, TableRow};

/// The chance is for an item of this level: one that rolls every tier.
const LEVEL: i64 = 82;
/// The gear a word means. "armour" isn't here: it's a mod's word too.
fn slot(word: &str) -> Option<&'static [&'static str]> {
    let one = |w: &str| -> Option<&'static [&'static str]> {
        Some(match w {
            "ring" => &["Ring"], "amulet" => &["Amulet"], "belt" => &["Belt"], "helmet" | "helm" => &["Helmet"], "gloves" => &["Gloves"], "boots" => &["Boots"],
            "body" | "chest" => &["Body Armour"], "shield" | "targe" | "crest" | "tower" => &["Shield"], "buckler" => &["Buckler"], "focus" => &["Focus"], "quiver" => &["Quiver"],
            "bow" => &["Bow"], "crossbow" | "cannon" => &["Crossbow"], "trap" => &["TrapTool"], "wand" => &["Wand"], "staff" => &["Staff"], "quarterstaff" => &["Warstaff"],
            "sceptre" => &["Sceptre"], "spear" => &["Spear"], "mace" => &["One Hand Mace", "Two Hand Mace"], "sword" => &["One Hand Sword", "Two Hand Sword"], "axe" => &["One Hand Axe", "Two Hand Axe"],
            "dagger" => &["Dagger"], "claw" => &["Claw"], "flail" => &["Flail"], "talisman" => &["Talisman"], "jewel" => &["Jewel"], "charm" => &["UtilityFlask"], "flask" => &["LifeFlask", "ManaFlask"],
            _ => return None,
        })
    };
    one(word).or_else(|| one(word.strip_suffix('s')?))
}

/// One wording's tiers on one kind of gear: where they are in its list.
struct Group { kind: String, side: Side, line: String, words: Vec<String>, tiers: Vec<usize> }
fn read(w: &World) -> Vec<Group> {
    let mods = Mods::of(w);
    let mut out: Vec<Group> = vec![];
    for kind in mods.kinds() {
        let list = mods.rolls(kind);
        let mut at = HashMap::<(Side, &str, String), usize>::new();
        let first = out.len();
        for (i, m) in list.iter().enumerate() {
            let line = template(m.text).into_owned();
            let n = *at.entry((m.side, m.family, line.clone())).or_insert_with(|| {
                out.push(Group { kind: kind.into(), side: m.side, words: words(&norm(&line.replace('#', " "))).map(String::from).collect(), line, tiers: vec![] });
                out.len() - 1
            });
            out[n].tiers.push(i);
        }
        for g in &mut out[first..] { g.tiers.sort_by_key(|i| (list[*i].tier, -list[*i].level)) }
    }
    out
}
/// "Body Armours (str)".
fn kind_name(kind: &str) -> String {
    let label = kind_label(kind);
    if label.len() == kind.len() { label } else { format!("{label} ({})", kind[label.len() + 1..].replace('_', "/")) }
}
/// A line's numbers, as the copy shows them: "+(30-39)".
fn roll(text: &str) -> String {
    let one = |l| re!(r"[+-]?\(-?[0-9.]+--?[0-9.]+\)%?|[+-]?[0-9]+(?:\.[0-9]+)?%?").find_iter(l).map(|m| m.as_str()).collect::<Vec<_>>().join(", ");
    text.split('\n').map(one).collect::<Vec<_>>().join(" / ")
}
/// Its share of what can roll there; none when its own weight isn't known.
fn chance(m: &Mod, all: &[Mod]) -> Option<f64> {
    if m.weight <= 0 { return None }
    if m.level > LEVEL { return Some(0.) }
    let of: i64 = all.iter().filter(|x| x.side == m.side && x.level <= LEVEL).map(|x| x.weight).sum();
    Some(m.weight as f64 / of as f64)
}
fn percent(p: f64) -> String { if p >= 0.1 { format!("{}%", round(p * 100.)) } else if p >= 0.001 { format!("{}%", to_fixed(p * 100., 1)) } else { "<0.1%".into() } }

/// Kinds of one odd base: the class's own kind comes before these.
fn odd(kind: &str) -> bool { matches!(kind, "Cannons" | "Bucklers_str_dex") }
fn card(mods: &Mods, g: &Group, others: &[String]) -> Card {
    let all = mods.rolls(&g.kind);
    let tiers: Vec<&Mod> = g.tiers.iter().map(|i| &all[*i]).collect();
    let weighted = tiers.iter().any(|m| m.weight > 0);
    let unknown = all.iter().filter(|m| m.side == g.side && m.weight <= 0).count();
    let rows = tiers.iter().map(|m| {
        let mut cells: Vec<Cell> = vec![format!("T{}", m.tier).into(), roll(m.text).into(), m.level.to_string().into(), m.name.into()];
        if weighted { cells.push(chance(m, &all).map_or("not known".into(), |p| format!("{}{}", if m.guessed { "~" } else { "" }, percent(p))).into()) }
        TableRow::new(cells)
    }).collect();
    let (side, small) = (g.side.title(), g.side.title().to_lowercase());
    let at = format!("Chance at {LEVEL}");
    let head = ["Tier", "Roll", "Item level", "Name", &at];
    let place = kind_name(&g.kind);
    let also = if others.is_empty() { String::new() } else { format!(" · also {}{}", others.iter().take(3).cloned().collect::<Vec<_>>().join(", "), if others.len() > 3 { format!(" +{}", others.len() - 3) } else { String::new() }) };
    let text = tiers[0].text;
    let line = re!(r"\(-?[0-9.]+--?[0-9.]+\)|[0-9]+(?:\.[0-9]+)?").replace_all(text, "#").replace('\n', " / ");
    let page = match &*g.kind { "Cannons" => "Crossbows", "Bucklers_str_dex" => "Shields_str_dex", k => k.strip_suffix("_str_int_dex").unwrap_or(k) };
    let mut c = Card::new(format!("poe2-mod-tiers|{}|{small}|{}", g.kind, g.line), "Mod tiers", line, format!("{side} · {} · {place}{also}", count(tiers.len(), "tier")), "fas fa-layer-group")
        .title(text.replace('\n', " / ")).section(Section::table(Table::new(&head[..4 + weighted as usize], rows)).label(format!("{side} tiers on {place}")));
    if weighted { c = c.section(Section::line(format!("Chance: how often a new {small} on an item level {LEVEL} {place} is this tier, by poe2db's weights. ~ uses the next tier's weight, as this one's isn't known."))) }
    if unknown > 0 { c = c.section(Section::line(if weighted { format!("Weights not known for 1.0 yet for {unknown} {small}es here: these chances read high.") } else { "Chance: weights not known for 1.0 yet.".into() })) }
    c.action(Action::url("Open on poe2db", format!("https://poe2db.tw/us/{}#ModifiersCalc", encode_uri_component(page))))
}

pub fn look_up(w: &World, typed: &str, _: &Ask) -> Vec<Card> {
    const CARDS: usize = 6;
    let typed = norm(typed);
    let all: Vec<&str> = words(&typed).filter(|w| !w.bytes().all(|b| b.is_ascii_digit())).collect();
    let (slots, rest): (Vec<&str>, Vec<&str>) = all.iter().partition(|w| slot(w).is_some());
    let classes: Vec<&str> = slots.iter().filter_map(|w| slot(w)).flatten().copied().collect();
    // A slot's word can be a mod's too ("energy shield", "with bows"): when every
    // word is in a line as it is, it's that.
    let whole = if classes.is_empty() { vec![] } else { mod_words(&all.join(" ")) };
    let parts = mod_words(&rest.join(" "));
    if whole.is_empty() && parts.is_empty() { return vec![] }
    let (mods, groups) = (Mods::of(w), w.kept(read));
    let mut hits: Vec<&Group> = if whole.is_empty() { vec![] } else { groups.iter().filter(|g| all_start(&g.words, &whole)).collect() };
    if hits.is_empty() && !parts.is_empty() { hits = groups.iter().filter(|g| (classes.is_empty() || classes.contains(&mods.class(&g.kind))) && all_start(&g.words, &parts)).collect() }
    // A card for a line: the kind with the most tiers of it, the rest named.
    let (mut at, mut lines) = (HashMap::<(Side, &str), usize>::new(), Vec::<Vec<&Group>>::new());
    for g in hits { let n = *at.entry((g.side, &g.line)).or_insert_with(|| { lines.push(vec![]); lines.len() - 1 }); lines[n].push(g) }
    // On more kinds of gear first, then the shorter.
    lines.sort_by_key(|l| (std::cmp::Reverse(l.len()), l[0].line.encode_utf16().count()));
    lines.into_iter().take(CARDS).filter_map(|l| {
        let best = l.iter().copied().min_by(|a, b| b.tiers.len().cmp(&a.tiers.len()).then(odd(&a.kind).cmp(&odd(&b.kind))).then_with(|| locale_cmp(&a.kind, &b.kind)))?;
        let own = kind_label(&best.kind);
        let others = pool::once(l.iter().map(|g| kind_label(&g.kind)).filter(|k| *k != own), |k| k.clone());
        Some(card(&mods, best, &others))
    }).collect()
}
