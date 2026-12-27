//! What each map mod adds to a map: Atlas Drops, rarity, pack size and, on
//! tier 17 mods, a "more Currency" and its like (TypeScript's bonuses.ts, the
//! game's own numbers in map-bonuses.json). One line can come from several mods.
use crate::lists::Lists;
use serde::Deserialize;
use std::collections::HashMap;
use woke_price::maps::num;

/// What a list can be sorted by, as the file and the settings name it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Bonus { Drops, Rarity, Pack, Currency, Maps, Threads, DivCards, Scarabs }
impl Bonus {
    pub const ALL: [Bonus; 8] = [Bonus::Drops, Bonus::Rarity, Bonus::Pack, Bonus::Currency, Bonus::Maps, Bonus::Threads, Bonus::DivCards, Bonus::Scarabs];
    pub fn key(self) -> &'static str { ["d", "r", "p", "currency", "maps", "threads", "divCards", "scarabs"][self as usize] }
    pub fn of(key: &str) -> Option<Bonus> { Bonus::ALL.into_iter().find(|b| b.key() == key) }
    pub fn label(self) -> &'static str { ["Atlas Drops", "Rarity", "Pack size", "More currency", "More maps", "More threads", "More div cards", "More scarabs"][self as usize] }
    /// "50% more Currency".
    pub fn thing(self) -> &'static str { ["Atlas Drops", "Rarity", "Pack size", "Currency", "Maps", "Threads", "Div Cards", "Scarabs"][self as usize] }
    pub fn is_more(self) -> bool { self as usize > 2 }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Mod {
    /// The game's name for it: "Fecund", "of Venom".
    #[serde(rename = "n")] pub name: String,
    /// 1 prefix, 2 suffix.
    #[serde(rename = "g")] kind: u8,
    /// "low", "mid", "top", "t17".
    #[serde(rename = "t")] pub tiers: Vec<String>,
    pub lines: Vec<String>,
    /// The stats those lines are.
    pub refs: Vec<String>,
    d: f64,
    r: f64,
    p: f64,
    #[serde(default)] m: serde_json::Map<String, serde_json::Value>,
}
impl Mod {
    pub fn prefix(&self) -> bool { self.kind == 1 }
    pub fn t17(&self) -> bool { self.tiers.iter().any(|t| t == "t17") }
    pub fn of(&self, b: Bonus) -> f64 {
        match b { Bonus::Drops => self.d, Bonus::Rarity => self.r, Bonus::Pack => self.p, more => self.m.get(more.key()).and_then(|v| v.as_f64()).unwrap_or(0.) }
    }
    /// In the file's order.
    pub fn more(&self) -> impl Iterator<Item = (Bonus, f64)> { self.m.iter().filter_map(|(k, v)| Some((Bonus::of(k)?, v.as_f64()?))) }
    pub fn words(&self) -> String {
        let first = [format!("{}% Atlas Drops", num(self.d)), format!("{}% rarity", num(self.r)), format!("{}% pack size", num(self.p))];
        first.into_iter().chain(self.more().map(|(b, pct)| format!("{}% more {}", num(pct), b.thing()))).collect::<Vec<_>>().join(" · ")
    }
    pub fn tier_words(&self) -> String { self.tiers.iter().map(|t| match t.as_str() { "low" => "low tier", "mid" => "mid tier", "top" => "top tier", _ => "T17" }).collect::<Vec<_>>().join(", ") }
}

#[derive(Deserialize)]
struct File { #[serde(default)] built: String, mods: Vec<Mod> }
pub struct Bonuses { pub built: String, pub mods: Vec<Mod>, by_ref: HashMap<String, Vec<usize>> }
impl Bonuses {
    pub fn read(json: &[u8]) -> Result<Bonuses, serde_json::Error> {
        let f: File = serde_json::from_slice(json)?;
        let mut by_ref: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, m) in f.mods.iter().enumerate() { for r in &m.refs { by_ref.entry(r.clone()).or_default().push(i) } }
        Ok(Bonuses { built: f.built, mods: f.mods, by_ref })
    }
    /// The mods a line of the list comes from, without tier 17's when the list hides those.
    pub fn of_line(&self, lists: &Lists, wording: &str, with_t17: bool) -> Vec<&Mod> {
        self.by_ref.get(lists.stat_of(wording)).into_iter().flatten().map(|i| &self.mods[*i]).filter(|m| with_t17 || !m.t17()).collect()
    }
}
pub fn best(mods: &[&Mod], b: Bonus) -> f64 { mods.iter().map(|m| m.of(b)).fold(0., f64::max) }

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct More { pub what: Bonus, pub pct: f64, /** Of the tier 17 mod only, while others have the line too. */ pub t17: bool }
/// The numbers a row shows: its best mod below tier 17, or the tier 17 one where there's no other, and every "more" it can give.
#[derive(Debug, Clone, PartialEq)]
pub struct RowBonus { pub drops: f64, pub rarity: f64, pub pack: f64, pub more: Vec<More> }
impl RowBonus {
    pub fn new(mods: &[&Mod]) -> Option<RowBonus> {
        let plain: Vec<&&Mod> = mods.iter().filter(|m| !m.t17()).collect();
        let sum = |m: &Mod| m.d + m.r + m.p;
        let from = if plain.is_empty() { mods.iter().collect() } else { plain.clone() };
        let shown = from.into_iter().reduce(|a, b| if sum(b) > sum(a) { b } else { a })?;
        let mut more: Vec<More> = vec![];
        for m in mods {
            for (what, pct) in m.more() {
                let one = More { what, pct, t17: m.t17() && !plain.is_empty() };
                match more.iter_mut().find(|h| h.what == what) { Some(h) => if pct > h.pct { *h = one }, None => more.push(one) }
            }
        }
        Some(RowBonus { drops: shown.d, rarity: shown.r, pack: shown.p, more })
    }
    /// The one "more" there's room for: what the list is sorted by, else the first.
    pub fn shown(&self, by: Option<Bonus>) -> Option<&More> { self.more.iter().find(|m| Some(m.what) == by).or(self.more.first()) }
    pub fn more_words(&self, by: Option<Bonus>) -> String {
        let Some(first) = self.shown(by) else { return "No more-X bonus".into() };
        [first].into_iter().chain(self.more.iter().filter(|m| *m != first)).map(|m| format!("{}+{}% more {}", if m.t17 { "T17 mod: " } else { "" }, num(m.pct), m.what.thing())).collect::<Vec<_>>().join("\n")
    }
}
/// What a row is sorted by.
pub fn sort_value(mods: &[&Mod], by: Bonus) -> f64 {
    let row = || RowBonus::new(mods);
    match by { Bonus::Drops => row().map_or(0., |r| r.drops), Bonus::Rarity => row().map_or(0., |r| r.rarity), Bonus::Pack => row().map_or(0., |r| r.pack), more => best(mods, more) }
}
/// Whether "Want all" may take a line: only one tier 17 mods alone have, or the search would light up maps that give nothing.
pub fn wants(mods: &[&Mod], by: Bonus) -> bool { by.is_more() && mods.iter().any(|m| m.of(by) > 0.) && mods.iter().all(|m| m.t17()) }
/// A row's tooltip: each mod its line comes from.
pub fn tip(mods: &[&Mod], built: &str) -> String {
    let from = format!("Bonuses from the game files{}", if built.is_empty() { String::new() } else { format!(", {built}") });
    mods.iter().map(|m| format!("{} ({})\n{}\n{}", m.name, m.tier_words(), m.lines.join("\n"), m.words())).chain([from]).collect::<Vec<_>>().join("\n\n")
}
