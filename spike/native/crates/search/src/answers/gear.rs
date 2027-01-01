//! "crossbow bases", "ring mods", "crit bonus": a class's bases, every mod its
//! slot can get, and what gear has a stat people hunt for.
use super::*;
use super::classes::{Asked, asked};
use super::pool::{Bases, Essence, Mod, Mods, Side, kind_label, kinds_of, once, one_row, template};
use crate::text::plain;
use std::collections::{HashMap, HashSet};
use woke_net::js::num;
use woke_net::related::locale_cmp;
use woke_search_rows::{Cell, CellItem, SortBy, Table, TableRow};

pub fn look_up(w: &World, typed: &str, ask: &Ask) -> Vec<Card> {
    let q = plain(typed);
    bases(w, &q).into_iter().chain(slot_mods(w, &q)).chain(sources(w, &q, ask)).collect()
}

fn bases(w: &World, q: &str) -> Option<Card> {
    const MOST: usize = 40;
    let m = re!(r"^(?:(.+?) bases?|bases? (?:for |of )?(.+))$").captures(q)?;
    let class = asked(m.get(1).or(m.get(2))?.as_str(), w.poe2).class?;
    let all = Bases::of(w);
    let mine = all.of_class(class);
    if mine.is_empty() { return None }
    let mut on: HashMap<&str, Vec<CellItem>> = HashMap::new();
    let uniques = super::uniques::Uniques::of(w);
    for u in &uniques.0 { on.entry(&u.base).or_default().push(CellItem { name: u.name.clone(), label: u.name.clone() }) }
    let shown = &mine[..mine.len().min(MOST)];
    let rows = shown.iter().map(|b| TableRow::new(vec![
        Cell::item(&b.name), if b.level > 0. { num(b.level) } else { String::new() }.into(), b.line().into(), b.implicits.join("; ").into(), Cell::items(on.remove(&*b.name).unwrap_or_default()),
    ])).collect();
    let head = ["Base", "Level", if shown.iter().any(|b| b.weapon.is_some()) { "Damage" } else { "Defences" }, "Implicit", "Uniques"];
    let icon = shown.iter().find(|b| is_web(&b.icon)).map_or("fas fa-shield-halved", |b| &b.icon);
    Some(Card::new(format!("bases:{}", class.label), "Bases", format!("Bases: {}", class.label.to_lowercase()), format!("{} · highest level first", mine.len()), icon)
        .section(Section::table(Table::new(&head, rows)))
        .sections((mine.len() > MOST).then(|| Section::line(format!("And {} more.", mine.len() - MOST))))
        .section(Section::line(format!("Every mod they roll: \"{} mods\".", class.first()))))
}
pub fn is_web(icon: &str) -> bool { icon.starts_with("https://") || icon.starts_with("http://") }

// ---- the mods of a slot ----

/// How a mod gets on: rolled, or by one of these.
#[derive(Clone, Copy, PartialEq)]
enum Way { Rolls, Essence, Alloys, Desecrated, Otherworldly, Runes, Genesis }
const WAYS: [(Way, &str); 7] = [(Way::Rolls, "Rolls"), (Way::Essence, "Essence"), (Way::Alloys, "Alloys"), (Way::Desecrated, "Desecrated"), (Way::Otherworldly, "Otherworldly"), (Way::Runes, "Runes"), (Way::Genesis, "Genesis Tree")];
fn way(word: &str) -> Option<Way> {
    Some(match word {
        "essence" | "essences" => Way::Essence,
        "alloy" | "alloys" => Way::Alloys,
        "desecrated" | "desecration" | "abyss" | "abyssal" => Way::Desecrated,
        "otherworldly" | "altered" => Way::Otherworldly,
        "rune" | "runes" | "unlocked" => Way::Runes,
        "genesis" | "birthed" | "wombgift" | "wombgifts" => Way::Genesis,
        _ => return None,
    })
}
/// How a chip writes it.
fn way_key(way: Way) -> &'static str { match way { Way::Rolls => "rolls", Way::Essence => "essence", Way::Alloys => "alloys", Way::Desecrated => "desecrated", Way::Otherworldly => "otherworldly", Way::Runes => "runes", Way::Genesis => "genesis" } }

/// A mod at all its tiers, told by its best. `on`: whose it is; empty when every kind has it.
#[derive(Clone)]
struct Family { key: String, side: Side, text: String, tiers: usize, level: i64, weight: i64, on: String }
fn families(mods: &[Mod]) -> Vec<Family> {
    let (mut at, mut out) = (HashMap::<String, usize>::new(), Vec::<Family>::new());
    for m in mods {
        let key = format!("{:?}|{}|{}", m.side, m.family, template(m.text));
        let i = *at.entry(key.clone()).or_insert_with(|| { out.push(Family { key, side: m.side, text: m.text.into(), tiers: 0, level: m.level, weight: 0, on: String::new() }); out.len() - 1 });
        let f = &mut out[i];
        f.tiers += 1;
        f.weight += m.weight;
        // The best tier is the highest level's.
        if m.level > f.level { (f.level, f.text) = (m.level, m.text.into()) }
    }
    out
}
/// Each kind's; a row once where the kinds agree on it, the most common first.
fn families_of(kinds: &[(String, Vec<Mod>)]) -> Vec<Family> {
    let (mut at, mut rows) = (HashMap::<_, usize>::new(), Vec::<(Family, Vec<&str>)>::new());
    for (name, mods) in kinds {
        for f in families(mods) {
            let i = *at.entry((f.key.clone(), f.text.clone(), f.tiers, f.level, f.weight)).or_insert_with(|| { rows.push((f, vec![])); rows.len() - 1 });
            rows[i].1.push(name);
        }
    }
    let mut out: Vec<Family> = rows.into_iter().map(|(f, names)| Family { on: if names.len() == kinds.len() { String::new() } else if names.len() > 4 { format!("{} and {} more", names[..3].join(", "), names.len() - 3) } else { names.join(", ") }, ..f }).collect();
    out.sort_by(|a, b| b.weight.cmp(&a.weight).then(b.level.cmp(&a.level)).then_with(|| locale_cmp(&a.text, &b.text)).then_with(|| locale_cmp(&a.on, &b.on)));
    out
}
fn by_side(all: &[Family], weighted: bool) -> Vec<Section> {
    let apart = all.iter().any(|f| !f.on.is_empty());
    let mut head = vec!["Best Tier", "Tiers", "At ilvl"];
    if weighted { head.push("Weight") }
    if apart { head.push("On") }
    [Side::Prefix, Side::Suffix].into_iter().filter_map(|side| {
        let mine: Vec<&Family> = all.iter().filter(|f| f.side == side).collect();
        let rows: Vec<TableRow> = mine.iter().map(|f| {
            let mut cells: Vec<Cell> = vec![one_row(&f.text).into(), f.tiers.to_string().into(), f.level.to_string().into()];
            if weighted { cells.push(if f.weight != 0 { f.weight.to_string() } else { "?".into() }.into()) }
            if apart { cells.push(f.on.clone().into()) }
            TableRow::new(cells)
        }).collect();
        let count = mine.iter().map(|f| &f.key).collect::<HashSet<_>>().len();
        (!rows.is_empty()).then(|| Section::table(Table::new(&head, rows)).label(format!("{} · {count}", side.plural())))
    }).collect()
}
fn genesis(m: &Mod) -> bool { m.pool.is_some_and(|p| p.starts_with("Genesis ")) }

type Pick = for<'a> fn(&'a Mods, &str) -> Vec<Mod<'a>>;
/// Some kinds' mods, each once.
fn unlike<'a, 'k>(kinds: impl IntoIterator<Item = &'k String>, mods: &'a Mods, pick: Pick) -> Vec<Mod<'a>> {
    once(kinds.into_iter().flat_map(|k| pick(mods, k)), |m| (m.name.to_string(), m.tier, m.text.to_string(), m.pool.map(String::from)))
}

fn slot_mods(w: &World, q: &str) -> Option<Card> {
    let m = re!(r"^(?:(.+?) (?:mods?|modifiers?|affix(?:es)?|mod pool)|(?:mods?|modifiers?|affix(?:es)?) (?:for |on |of )?(.+))$").captures(q)?;
    // "genesis tree" is one word for where it's from.
    let said = re!(r"\bgenesis tree\b").replace(m.get(1).or(m.get(2))?.as_str(), "genesis").into_owned();
    let mut words: Vec<&str> = said.split(' ').collect();
    let at = words.iter().position(|w| way(w).is_some());
    let from = at.map_or(Way::Rolls, |i| way(words.remove(i)).unwrap_or(Way::Rolls));
    // A map's mods are Map mods' own answer.
    let Asked { class: Some(class), .. } = asked(&words.join(" "), w.poe2) else { return None };
    let mods = Mods::of(w);
    let kinds = kinds_of(w.poe2, class, &mods);
    if kinds.is_empty() { return None }
    // Each kind's own: maces of one and two hands have their own tiers.
    let each = |pick: Pick| -> Vec<(String, Vec<Mod>)> { kinds.iter().map(|(n, k)| (n.clone(), unlike(k, &mods, pick))).collect() };
    let every = |pick: Pick| unlike(kinds.iter().flat_map(|k| &k.1), &mods, pick);
    let essences: Vec<Essence> = once(kinds.iter().flat_map(|k| &k.1).flat_map(|k| mods.essences(k)), |e| (e.name.to_string(), e.text.to_string()));
    let (rolls, desecrated, otherworldly) = (every(Mods::rolls), every(Mods::desecrated), every(Mods::otherworldly));
    let (grown, runes): (Vec<Mod>, Vec<Mod>) = every(Mods::unlocked).into_iter().partition(genesis);
    let has = |way: Way| match way { Way::Rolls => rolls.len(), Way::Essence => essences.iter().filter(|e| !e.alloy).count(), Way::Alloys => essences.iter().filter(|e| e.alloy).count(), Way::Desecrated => desecrated.len(), Way::Otherworldly => otherworldly.len(), Way::Runes => runes.len(), Way::Genesis => grown.len() };
    if has(from) == 0 { return None }
    let word = class.first();
    let mut chips: Vec<SortBy> = WAYS.iter().filter(|w| has(w.0) > 0).map(|(way, label)| SortBy::new(*label, if *way == Way::Rolls { format!("{word} mods") } else { format!("{word} {} mods", way_key(*way)) }, *way == from)).collect();
    // What a Vaal Orb adds is an answer of its own.
    if w.poe2 { chips.push(SortBy::new("Vaal", format!("vaal {word}"), false)) }
    let mut parts = match from {
        Way::Rolls => by_side(&families_of(&each(Mods::rolls)), rolls.iter().any(|r| r.weight > 0)),
        Way::Desecrated => by_side(&families_of(&each(Mods::desecrated)), false),
        Way::Otherworldly => by_side(&families_of(&each(Mods::otherworldly)), false),
        Way::Runes | Way::Genesis => {
            let list = if from == Way::Runes { &runes } else { &grown };
            let mut each = each(Mods::unlocked);
            each.iter_mut().for_each(|k| k.1.retain(|m| genesis(m) == (from == Way::Genesis)));
            let all = families_of(&each);
            let apart = all.iter().any(|f| !f.on.is_empty());
            let mut head = vec![if from == Way::Runes { "Rune Pool" } else { "Genesis Pool" }, "Mod", "At ilvl"];
            if apart { head.push("On") }
            vec![Section::table(Table::new(&head, all.iter().map(|f| {
                let pool = list.iter().find(|m| m.text == f.text).and_then(|m| m.pool).unwrap_or("");
                let mut cells: Vec<Cell> = vec![pool.strip_prefix("Genesis ").unwrap_or(pool).into(), one_row(&f.text).into(), f.level.to_string().into()];
                if apart { cells.push(f.on.clone().into()) }
                TableRow::new(cells)
            }).collect()))]
        }
        Way::Essence | Way::Alloys => [Side::Prefix, Side::Suffix].into_iter().filter_map(|side| {
            let mut mine: Vec<&Essence> = essences.iter().filter(|e| e.alloy == (from == Way::Alloys) && e.sides.contains(&side)).collect();
            mine.sort_by(|a, b| locale_cmp(a.name, b.name));
            let rows: Vec<TableRow> = mine.iter().map(|e| TableRow::new(vec![Cell::item(e.name), one_row(e.text).into()])).collect();
            (!rows.is_empty()).then(|| Section::table(Table::new(&[if from == Way::Alloys { "Alloy" } else { "Essence" }, "Mod"], rows)).label(side.plural()))
        }).collect(),
    };
    let total = match from { Way::Essence | Way::Alloys => has(from), Way::Rolls => families(&rolls).len(), Way::Desecrated => families(&desecrated).len(), Way::Otherworldly => families(&otherworldly).len(), Way::Runes => families(&runes).len(), Way::Genesis => families(&grown).len() };
    if let Some(p) = parts.first_mut() { *p = std::mem::take(p).sort(chips) }
    let label = class.label.to_lowercase();
    let name = if from == Way::Rolls { format!("Mods: {label}") } else { format!("{} mods: {label}", WAYS.iter().find(|w| w.0 == from).map_or("", |w| w.1)) };
    Some(Card::new(format!("slot-mods:{}:{}", class.label, way_key(from)), "Mods", name, format!("{total} · prefixes and suffixes"), "fas fa-list-ul").sections(parts))
}

// ---- where to get a stat ----

struct Hunted { label: &'static str, words: &'static str, line: fn(&str) -> bool, poe2_only: bool }
/// Only what people hunt for by itself: "life boots" stays with the answers that own it.
const HUNTED: [Hunted; 9] = [
    Hunted { label: "Spirit", words: "spirit", line: |l| re!(r"\b(to|increased) Spirit$").is_match(l), poe2_only: true },
    Hunted { label: "Critical Hit Chance", words: "crit|crit chance|critical chance|critical hit chance|critical strike chance", line: |l| re!("Critical (Hit|Strike) Chance").is_match(l), poe2_only: false },
    Hunted { label: "Critical Damage Bonus", words: "crit bonus|crit damage|crit multi|critical damage bonus|critical strike multiplier", line: |l| re!("Critical (Damage Bonus|Strike Multiplier)").is_match(l), poe2_only: false },
    Hunted { label: "Movement Speed", words: "movement speed|move speed|movespeed", line: |l| l.ends_with("increased Movement Speed"), poe2_only: false },
    Hunted { label: "Skill Levels", words: "skill levels|+skills|plus skills|gem levels|+1 skills|skill level", line: |l| re!("Level of all .*(Skill|Gem)s?").is_match(l), poe2_only: false },
    Hunted { label: "Attack Speed", words: "attack speed", line: |l| l.ends_with("increased Attack Speed"), poe2_only: false },
    Hunted { label: "Cast Speed", words: "cast speed", line: |l| l.ends_with("increased Cast Speed"), poe2_only: false },
    Hunted { label: "Resistances", words: "resistances|all res|all resistances|res", line: |l| re!("Resistances?$").is_match(l), poe2_only: false },
    Hunted { label: "Maximum Life", words: "life|maximum life|max life", line: |l| re!("(to|increased) maximum Life$").is_match(l), poe2_only: false },
];
fn sources(w: &World, q: &str, _: &Ask) -> Option<Card> {
    let m = re!(r"^(?:where (?:to get|do i get) |how to get |sources? of )?(.+?)(?: sources?| where)?$").captures(q)?;
    let word = m[1].replacen("+ ", "+", if m[1].starts_with("+ ") { 1 } else { 0 });
    let stat = HUNTED.iter().find(|s| (w.poe2 || !s.poe2_only) && s.words.split('|').any(|w| w == word))?;
    let mods = Mods::of(w);
    // Each kind's best tier of a mod with it.
    let mut best: Vec<(String, String, Mod)> = vec![];
    for kind in mods.kinds() {
        let label = kind_label(kind);
        for m in mods.rolls(kind) {
            if !m.text.split('\n').any(stat.line) { continue }
            match best.iter_mut().find(|b| b.0 == label && b.1 == m.family) { None => best.push((label.clone(), m.family.into(), m)), Some(b) => if m.level > b.2.level { b.2 = m } }
        }
    }
    let mut best: Vec<(String, (String, String, Mod))> = best.into_iter().map(|b| (format!("{}|{}", b.0, b.1), b)).collect();
    best.sort_by(|a, b| locale_cmp(&a.0, &b.0));
    let gear: Vec<TableRow> = best.iter().map(|(_, (label, _, m))| TableRow::new(vec![label.clone().into(), one_row(m.text).into(), m.side.title().into(), m.level.to_string().into()])).collect();
    let all = Bases::of(w);
    let mut with: Vec<_> = all.list.iter().filter(|b| b.implicits.iter().any(|l| (stat.line)(l))).collect();
    with.sort_by(|a, b| locale_cmp(&a.category, &b.category).then(b.level.total_cmp(&a.level)));
    if gear.is_empty() && with.is_empty() { return None }
    let kinds = best.iter().map(|b| &b.1.0).collect::<HashSet<_>>().len();
    let count = if with.is_empty() { String::new() } else { format!(" · {} bases", with.len()) };
    let bases = with.iter().take(20).map(|b| TableRow::new(vec![Cell::item(&b.name), b.implicits.iter().filter(|l| (stat.line)(l)).cloned().collect::<Vec<_>>().join("; ").into()])).collect::<Vec<_>>();
    Some(Card::new(format!("stat-sources:{}", stat.label), "Answer", format!("Where to get {}", stat.label.to_lowercase()), format!("{kinds} kinds of gear{count}"), "fas fa-magnifying-glass-chart")
        .sections((!gear.is_empty()).then(|| Section::table(Table::new(&["Gear", "Best Tier", "Affix", "At ilvl"], gear)).label("Gear Mods (Best Tier)")))
        .sections((!bases.is_empty()).then(|| Section::table(Table::new(&["Base", "Implicit"], bases)).label("Bases with It"))))
}
