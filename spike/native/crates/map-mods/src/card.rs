//! The card of a copied map, waystone or tablet: `woke_price`'s verdict, with
//! what only the card says (TypeScript's check.ts and poe2/check.ts).
use crate::entry::Entry;
use crate::search::Number;
use crate::token::Min;
use regex::Regex;
use std::sync::LazyLock;
use woke_core::GameData;
use woke_core::parser::item::{ItemRarity, ParsedItem};
use woke_core::parser::meta::ItemCategory;
use woke_price::maps::check::{MapCheck, check};
use woke_price::maps::poe2::{Family, Read, Side, Tab, WaystoneMods, read};
use woke_price::maps::settings::{Mode, Rating};
use woke_price::maps::{count, num};

/// A minimum the player set, against this map.
#[derive(Debug, Clone, PartialEq)]
pub struct Goal { pub label: &'static str, pub need: f64, pub value: f64 }
impl Goal { pub fn met(&self) -> bool { self.value >= self.need } }

#[derive(Debug, Clone, PartialEq)]
pub struct MapCard {
    pub name: String,
    /// "T16 · Rare · Corrupted · 8 mods".
    pub sub: String,
    pub check: MapCheck,
    /// Maps only: nothing else has these numbers.
    pub goals: Option<Vec<Goal>>,
    /// One met is enough.
    pub any: bool,
}
pub fn map(data: &GameData, item: &ParsedItem, own: &Entry) -> MapCard {
    let check = check(data, item, &own.set);
    let blighted = item.info.area.as_ref().is_some_and(|a| a.blighted.is_some());
    let name = item.map_area.as_ref().filter(|_| !blighted).map_or(&item.info.name, |a| &a.name).clone();
    let mut sub: Vec<String> = item.map_tier.filter(|t| *t != 0.).map(|t| format!("T{}", num(t))).into_iter().collect();
    match item.rarity { Some(ItemRarity::Rare) => sub.push("Rare".into()), Some(ItemRarity::Magic) => sub.push("Magic".into()), _ => {} }
    if item.is_corrupted { sub.push("Corrupted".into()) }
    sub.push(format!("{} mods", check.mods.len()));
    let o = own.options(Mode::Maps);
    let value = |m| match m {
        Min::Quantity => item.area_atlas_drops.or(item.area_item_quantity), Min::Rarity => item.area_item_rarity, Min::PackSize => item.area_pack_size, Min::Quality => item.quality,
        Min::Currency => item.map_more_currency, Min::Scarabs => item.map_more_threads, Min::Maps => item.map_more_maps, Min::DivCards => item.map_more_div_cards,
    }.unwrap_or(0.);
    let goals = (check.mode == Mode::Maps && item.category == Some(ItemCategory::Map)).then(|| o.mins.iter().map(|&(m, need)| Goal { label: m.label(), need, value: value(m) }).collect());
    MapCard { name, sub: sub.join(" · "), check, goals, any: o.any }
}
impl MapCard {
    pub fn headline(&self) -> String {
        let c = &self.check;
        if c.unidentified { return "Not identified, so its mods aren't shown yet".into() }
        if c.rated(Rating::Deadly) > 0 { return count(c.rated(Rating::Deadly), "mod your build can't run", "mods your build can't run") }
        if c.rated(Rating::Warn) > 0 { return format!("{} to be careful with", count(c.rated(Rating::Warn), "mod", "mods")) }
        if !c.unknown.is_empty() { return format!("{}, so check before you run it", count(c.unknown.len(), "mod I couldn't read", "mods I couldn't read")) }
        "Nothing your build can't run".into()
    }
    pub fn met(&self) -> usize { self.goals.iter().flatten().filter(|g| g.met()).count() }
    pub fn all_met(&self) -> bool { if self.any { self.met() > 0 } else { self.met() == self.goals.iter().flatten().count() } }
}
/// The juice score in a word.
pub fn juice_word(score: f64) -> &'static str { if score >= 80. { "Great" } else if score >= 60. { "Good" } else if score >= 35. { "OK" } else { "Low" } }

/// One line of a waystone's or tablet's card.
#[derive(Debug, Clone, PartialEq)]
pub struct Line { pub text: String, /** What it is; none: not a mod the list knows. */ pub family: Option<Family>, pub rating: Rating }
#[derive(Debug, Clone, PartialEq)]
pub struct WaystoneCard {
    pub tab: Tab,
    pub name: String,
    /// Its base when it has a name of its own, and a tablet's uses left.
    pub facts: String,
    pub verdict: woke_price::maps::check::Verdict,
    pub headline: String,
    pub lines: Vec<Line>,
    /// A waystone's own.
    pub numbers: Option<[f64; 4]>,
    pub mins: Vec<(Number, f64)>,
}
pub fn waystone(text: &str, data: &WaystoneMods, own: &Entry) -> Option<WaystoneCard> {
    let Read { tab, mods, verdict, headline, side, .. } = read(text, data, &own.set.poe2)?;
    let clean = text.replace('\r', "");
    let head: Vec<&str> = clean.split("\n--------\n").next()?.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with("Item Class:") && !l.starts_with("Rarity:")).collect();
    let (name, base) = match head[..] { [] => ("", ""), [one] => (one, one), [name, base, ..] => (name, base) };
    let uses = if let Side::Uses(n) = side { Some(format!("{} left", count(n as usize, "use", "uses"))) } else { None };
    Some(WaystoneCard {
        tab, facts: Some(base.to_owned()).filter(|b| b != name).into_iter().chain(uses).filter(|f| !f.is_empty()).collect::<Vec<_>>().join(" · "), name: name.into(), verdict, headline,
        lines: mods.into_iter().map(|(text, m, rating)| Line { text, family: m.cloned(), rating }).collect(),
        // They count for waystones to run only, as in the stash search.
        mins: if tab == Tab::Waystone && !own.bad("waystone") { own.numbers() } else { vec![] },
        numbers: if let Side::Numbers(n) = side { Some(n) } else { None },
    })
}
impl WaystoneCard {
    pub fn value(&self, n: Number) -> f64 { self.numbers.map_or(0., |all| all[n as usize]) }
    /// Whether a number meets its minimum; none is set: nothing.
    pub fn meets(&self, n: Number) -> Option<bool> { self.mins.iter().find(|m| m.0 == n).map(|m| self.value(n) >= m.1) }
    pub fn met(&self) -> usize { self.mins.iter().filter(|m| self.value(m.0) >= m.1).count() }
}

/// A mod in a few words: its preset's, or the start of it left off.
pub fn short_label(matcher: &str) -> String {
    if let Some(p) = crate::texts::PRESETS.iter().find(|p| p.mods.contains(&matcher)) { return p.label.into() }
    static WHO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^(Monsters|Players|Area|Rare Monsters|Unique Boss)( have| are| has| deal| gain)?\s*").unwrap());
    static NUMBER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"#%?\s*").unwrap());
    let s = WHO.replace(matcher, "");
    let s = NUMBER.replace_all(&s, "");
    let s = s.trim();
    if s.chars().count() > 28 { format!("{}…", s.chars().take(27).collect::<String>()) } else { s.into() }
}
