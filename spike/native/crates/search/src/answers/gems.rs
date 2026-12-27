//! Where a gem comes from, "vaal arc", and the Pantheon's gods.
use super::*;
use crate::text::{Typed, letters_of, norm, rank, small};
use crate::world::Ordered;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::Arc;
use woke_core::data::Namespace;
use woke_net::js::{fixed, num};
use woke_net::prices::gems::{Kind as Version, list, percent, signed, vaal_ev};
use woke_net::related::tips::GEM_SOURCES;
use woke_search_rows::{Cell, Row, Table, TableRow, Tip};

/// `s`: act, quest, who sells it, "q" or "v" (given or sold), and a "1" for each class that can.
#[derive(Deserialize)]
struct Gem { l: u32, a: Option<String>, #[serde(default)] s: Vec<(u32, String, Option<String>, String, String)> }
#[derive(Deserialize)]
struct Drop { sub: String, text: Vec<String>, #[serde(default)] voidstone: bool }
/// `names`: those in the game, by their search text. The table has removed and test gems too.
struct Gems { table: HashMap<String, Gem>, drops: HashMap<String, Drop>, names: Vec<(String, String)> }
impl Gems {
    fn read(w: &World) -> Gems {
        let table: HashMap<String, Gem> = serde_json::from_str(GEM_SOURCES).unwrap_or_default();
        let names = w.data.items("\"namespace\":\"GEM\"", &[]).filter(|b| b.namespace == Namespace::Gem && (table.contains_key(&b.ref_name) || (b.gem.as_ref().is_some_and(|g| g.transfigured == Some(true)) && plain_of(&table, &b.ref_name).is_some())))
            .map(|b| (norm(&b.ref_name), b.ref_name)).collect();
        Gems { names, table, drops: super::table(false, "gemDrops") }
    }
}
/// "Ice Nova of Frostbolts" is Ice Nova.
fn plain_of<'a>(table: &HashMap<String, Gem>, name: &'a str) -> Option<&'a str> { name.rsplit_once(" of ").map(|n| n.0).filter(|n| !n.is_empty() && !table.contains_key(name) && table.contains_key(*n)) }
const CLASSES: [&str; 7] = ["Duelist", "Marauder", "Ranger", "Scion", "Shadow", "Templar", "Witch"];
fn classes(mask: &str) -> String {
    let of = |on: bool| CLASSES.iter().zip(mask.bytes().chain(std::iter::repeat(b'0'))).filter(|(_, m)| (*m == b'1') == on).map(|c| *c.0).collect::<Vec<_>>();
    match of(true).len() { 7 => "Every class".into(), 5.. => format!("Every class but {}", of(false).join(" and ")), _ => of(true).join(", ") }
}
/// Where one the campaign never gives comes from: its line under the name, and the side's.
fn drop_of(all: &Gems, name: &str) -> Option<(String, Vec<String>)> {
    if let Some(d) = all.drops.get(name) {
        return Some((d.sub.clone(), d.text.iter().cloned().chain(d.voidstone.then(|| "Exceptional gems only drop once the Originator Voidstone is socketed in your Atlas.".into())).collect()));
    }
    let old = name.strip_prefix("Awakened ")?;
    let mut text = vec!["Awakened supports no longer drop anywhere since 3.28: only old copies remain, traded in Standard. The Exceptional gems replaced them.".into()];
    let now = if name == "Awakened Blasphemy Support" { "Eldritch Blasphemy Support".into() } else { format!("Greater {old}") };
    if let Some(d) = all.drops.get(&now).filter(|_| all.table.contains_key(&now)) { text.push(format!("Its replacement, {now}: {}.", small(&d.sub))) }
    Some(("No longer drops: Standard trade only".into(), text))
}
fn card(all: &Gems, name: &str) -> Option<Card> {
    let from = plain_of(&all.table, name);
    let gem = all.table.get(from.unwrap_or(name))?;
    let mut rows = vec![Row::new("Needs level").value(gem.l.to_string())];
    if let Some(a) = gem.a.as_deref().filter(|a| !a.is_empty()) { rows.push(Row::new("Colour").value(match a { "r" => "Strength (red)", "g" => "Dexterity (green)", "b" => "Intelligence (blue)", "w" => "White", a => a })) }
    let mut parts = vec![Section::rows(rows)];
    let sub;
    if let Some(base) = from {
        parts.push(Section::line(format!("A transfigured {base}. No quest or vendor gives it: use the Divine Font in the Labyrinth on {base}, find one, or buy one.")));
        sub = "Transfigured gem".into();
    } else {
        let of = |how: &str| { let mut s: Vec<_> = gem.s.iter().filter(|s| s.3 == how).collect(); s.sort_by_key(|s| s.0); s };
        let (given, sold) = (of("q"), of("v"));
        let who = |s: &(u32, String, Option<String>, String, String)| s.2.clone().unwrap_or("null".into());
        if !given.is_empty() { parts.push(Section::rows(given.iter().map(|s| Row::new(format!("Act {} · {}", s.0, s.1)).value(classes(&s.4))).collect()).label("Quest reward (free)")) }
        if !sold.is_empty() { parts.push(Section::rows(sold.iter().map(|s| Row::new(format!("Act {} · {}, after {}", s.0, who(s), s.1)).value(classes(&s.4))).collect()).label("Sold by")) }
        sub = match (given.first(), sold.first()) {
            (Some(s), _) => format!("Reward, Act {}", s.0),
            (_, Some(s)) => format!("Sold by {}, Act {}", who(s), s.0),
            _ => match drop_of(all, name) {
                Some((sub, text)) => { parts.push(Section::text(text).label("Where it drops")); sub }
                None => {
                    parts.push(Section::line(match name.strip_prefix("Vaal ").filter(|n| all.table.contains_key(*n)) {
                        Some(n) => format!("No quest or vendor gives it: corrupt a {n} with a Vaal Orb (it may turn into this), find one, or buy one."),
                        None => "No quest or vendor gives it in the campaign: it drops, or comes from a league mechanic. Buy one.".into(),
                    }));
                    "Not in the campaign".into()
                }
            },
        };
    }
    Some(Card::new(format!("gem:{name}"), "Where to get gems", format!("Where to get {name}"), sub, "fas fa-gem").title(name).tip(Tip::of(name).kind("SkillGem")).sections(parts).action(Action::url("poedb", db_page(false, name))))
}
pub fn sources(w: &World, typed: &str, _: &Ask) -> Vec<Card> {
    const MOST: usize = 3;
    let n = letters_of(typed);
    if n < 3 { return vec![] }
    let (all, q) = (w.kept(Gems::read), Typed::new(typed));
    // Three letters only for a whole name: "arc".
    let mut hits: Vec<(u8, &String)> = all.names.iter().filter(|g| n > 3 || g.1.to_lowercase() == typed.trim().to_lowercase()).filter_map(|g| Some((q.rank(&g.0).filter(|r| *r < 2)?, &g.1))).collect();
    hits.sort_by_key(|h| (h.0, h.1.encode_utf16().count()));
    hits.into_iter().take(MOST).filter_map(|h| card(&all, h.1)).collect()
}

/// "vaal ice nova": what an orb on its best clean version gives.
pub fn vaal(_: &World, typed: &str, ask: &Ask) -> Vec<Card> {
    const MOST: usize = 3;
    let Some(m) = re!(r"(?i)^(?:vaal(?:ing)?|corrupt)\s+(.{3,})$").captures(typed.trim()) else { return vec![] };
    let q = m[1].trim();
    if ["it", "orb", "orbs", "gem", "gems"].contains(&&*q.to_lowercase()) { return vec![] }
    let mut seen = std::collections::HashSet::new();
    let max = |v: &str| v.split_once('/').is_some_and(|(l, q)| q == "20" && l.parse::<u32>().is_ok_and(|n| n >= 2) && !l.starts_with('0'));
    let mut hits: Vec<(u8, &str)> = ask.cx.prices.list.items.iter().filter(|i| &*i.kind == "SkillGem" && !i.name.starts_with("Vaal ") && max(&i.variant) && seen.insert(&*i.name))
        .filter_map(|i| Some((rank(&i.name, q).filter(|r| *r < 2)?, &*i.name))).collect();
    // "vaal arc": Arc itself, not Arcane Cloak too.
    if hits.iter().any(|h| h.0 == 0) { hits.retain(|h| h.0 == 0) }
    hits.sort_by_key(|h| (h.0, h.1.encode_utf16().count()));
    hits.into_iter().take(MOST).filter_map(|h| vaal_card(h.1, &ask.cx)).collect()
}
fn vaal_card(name: &str, cx: &Cx) -> Option<Card> {
    use woke_net::prices::book::Row as Price;
    let priced = |keep: &dyn Fn(&str) -> bool| -> Vec<Price> { cx.prices.list.items.iter().filter(|i| &*i.kind == "SkillGem" && keep(&i.name)).map(|i| Price { name: i.name.to_string(), variant: Some(i.variant.to_string()).filter(|v| !v.is_empty()), chaos: i.chaos, ..Price::default() }).collect() };
    // A transfigured gem's Vaal form is "Vaal Ice Nova (Ice Nova of Frostbolts)".
    let (own, of) = (format!("Vaal {name}"), format!(" ({name})"));
    let vaal = priced(&|n| n == own || (n.starts_with("Vaal ") && n.ends_with(&of)));
    let r = vaal_ev(&list(&priced(&|n| n == name), &vaal, Version { vaal: false, level: 0, quality: 0, corrupted: false }), cx.price("Vaal Orb"), !vaal.is_empty())?;
    let start = format!("{}/{}", r.start.0, r.start.1);
    let profit = signed(r.profit, |n| cx.rates.price(n));
    let title = format!("{name} {start}: Vaal it?");
    let outcomes = r.outcomes.iter().map(|o| TableRow { chaos: o.chaos, ..TableRow::new(vec![Cell::sub(&o.label, o.est.clone()), format!("{}%", num(fixed(o.chance * 100., 1))).into()]) }).collect();
    Some(Card::new(format!("vaal-gem:{name}"), "Vaal it?", &title, format!("{profit}{} on average · {} gain, {} lose", if r.unpriced != 0. { "?" } else { "" }, percent(r.gain), percent(r.lose)), "fas fa-dice").title(&title).tip(Tip::of(name).kind("SkillGem"))
        .section(Section::rows(vec![Row::new(format!("Clean {start} sells for")).chaos(r.now), Row::new("Average after a Vaal Orb").chaos(r.ev), Row::new("Expected profit").value(&profit)]))
        .section(Section::table(Table { price_at: Some(2), ..Table::new(&["Outcome", "Chance", "Price"], outcomes) }).label("Outcomes"))
        .sections((r.unpriced != 0.).then(|| Section::line(format!("{} of outcomes have no poe.ninja price and count as 0.", percent(r.unpriced)))))
        .section(Section::line(format!("Assumes a clean {start} gem. A lost level counts as a corrupted level 1.")))
        .section(Section::line("Community odds, 25% each: no change, Vaal form, level ±1, quality ±1 to 10 (max 23). poe.ninja prices."))
        .action(Action::copy("Copy name", name)))
}

/// A god's own soul, then those that upgrade it.
#[derive(Default, Deserialize)]
#[serde(default)]
struct God { id: String, name: String, major: bool, souls: Vec<Soul> }
#[derive(Default, Deserialize)]
#[serde(default)]
struct Soul { name: String, lines: Vec<String>, map: Option<String> }
/// `killed`: who the campaign's route kills for it, and where.
#[derive(Default, Deserialize)]
#[serde(default)]
struct Gods { gods: Vec<God>, #[serde(skip)] killed: HashMap<String, Vec<(String, String)>> }
fn god(g: &God, all: &Gods) -> Card {
    let ups = g.souls.get(1..).unwrap_or_default();
    let killed = all.killed.get(&g.id).into_iter().flatten().map(|(boss, at)| Row::new("Unlocked by").value(format!("{boss} · {at}"))).collect();
    let rank = if g.major { "Major" } else { "Minor" };
    Card::new(format!("god:{}", g.id), "Pantheon", &g.name, format!("{rank} god · {}", crate::text::count(ups.len(), "upgrade")), if g.major { "fas fa-sun" } else { "fas fa-moon" })
        .section(Section { rows: killed, ..Section::text(g.souls.first().map(|s| s.lines.clone()).unwrap_or_default()).label(format!("Base power · {rank} god")) })
        .sections(ups.iter().enumerate().map(|(i, s)| Section {
            rows: vec![s.map.as_ref().map_or_else(|| Row::new("Soul from").value("Map not in the game's data").dim(), |m| Row::new("Soul from").value(format!("{m} Map boss")))],
            ..Section::text(s.lines.clone()).label(format!("Upgrade {} · {}", i + 1, s.name))
        }))
        .sections((!ups.is_empty()).then(|| Section::line("Put a Divine Vessel in the map device and kill the map boss; the filled vessel waits in the device. Give the Captured Soul to Sin or right-click it.")))
        .action(Action::url("poedb", "https://poedb.tw/us/Pantheon")).action(Action::url("Wiki", "https://www.poewiki.net/wiki/The_Pantheon"))
}
/// "pantheon", a god, "soul of ...".
pub fn pantheon(w: &World, typed: &str, _: &Ask) -> Vec<Card> {
    const MOST: usize = 4;
    let q = typed.trim();
    if letters_of(q) < 4 { return vec![] }
    let all: Arc<Gods> = w.kept(|w| Gods { killed: super::table::<Ordered<_>>(false, "godKills").0.into_iter().collect(), ..w.json("pantheon-data.json") });
    if rank("pantheon", q) == Some(0) {
        let mut gods: Vec<&God> = all.gods.iter().collect();
        gods.sort_by_key(|g| !g.major);
        return gods.into_iter().map(|g| god(g, &all)).collect();
    }
    // Without them, "soul" alone isn't every god. After "soul of " a short start will do.
    let bare = re!(r"(?i)^(?:captured\s+)?(?:soul of\s+)?").replace(q, "");
    if letters_of(&bare) < if bare == q { 4 } else { 2 } { return vec![] }
    let mut hits: Vec<(u8, &God)> = all.gods.iter().filter_map(|g| Some((std::iter::once(&g.name).chain(g.souls.iter().skip(1).map(|s| &s.name)).filter_map(|n| rank(n, &bare)).min().filter(|r| *r < 2)?, g))).collect();
    hits.sort_by_key(|h| h.0);
    hits.into_iter().take(MOST).map(|h| god(h.1, &all)).collect()
}
