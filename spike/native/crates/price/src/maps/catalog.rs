//! Every mod a map (PoE 1) or waystone (PoE 2, desecrated ones too) can have,
//! as the map search lists them.
use super::check::{rating_of, tagged};
use super::num;
use super::poe2::{Family, WaystoneMods};
use super::settings::{MapMods, Rating, Ratings};
use super::waystones::trade_id;
use std::collections::HashSet;
use woke_core::GameData;
use woke_core::data::Stat;

#[derive(Debug, Clone, PartialEq)]
pub struct MapMod {
    /// What its rating is saved under.
    pub key: String,
    /// With the rolls of its best tier in it.
    pub text: String,
    /// What a waystone's mod gives.
    pub gives: String,
    /// The same as numbers, by their tile.
    pub adds: Vec<(&'static str, f64)>,
    pub stat_ref: String,
    pub trade_id: Vec<String>,
    /// PoE 2's prefix or suffix; PoE 1's data doesn't say.
    pub prefix: Option<bool>,
    pub desecrated: bool,
    /// Its other wordings: a rating of one counts.
    wordings: Vec<String>,
    hay: String,
}

impl MapMod {
    /// How much it adds to a number: 0 for none.
    pub fn added(&self, label: &str) -> f64 { self.adds.iter().find(|a| a.0 == label).map_or(0., |a| a.1) }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tab { #[default] All, Prefix, Suffix, Desecrated, Unwanted, Wanted }
impl Tab {
    pub fn of(poe2: bool) -> &'static [Tab] {
        if poe2 { &[Tab::All, Tab::Prefix, Tab::Suffix, Tab::Desecrated, Tab::Unwanted, Tab::Wanted] } else { &[Tab::All, Tab::Unwanted, Tab::Wanted] }
    }
    pub fn label(self) -> &'static str {
        match self { Tab::All => "All", Tab::Prefix => "Prefix", Tab::Suffix => "Suffix", Tab::Desecrated => "Desecrated", Tab::Unwanted => "Rated bad", Tab::Wanted => "Rated good" }
    }
    pub fn title(self) -> &'static str {
        match self {
            Tab::All => "Every mod it can have", Tab::Prefix => "Prefixes only", Tab::Suffix => "Suffixes only", Tab::Desecrated => "Mods that only desecrating gives",
            Tab::Unwanted => "The mods you rated Bad", Tab::Wanted => "The mods you rated Good",
        }
    }
}

/// What the list goes by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sort { Adds(&'static str), Name, Rating }
impl Sort {
    /// PoE 1's data doesn't say what a mod gives.
    pub fn of(poe2: bool) -> &'static [Sort] {
        if poe2 { &[Sort::Adds("Rarity"), Sort::Adds("Pack"), Sort::Adds("Waystones"), Sort::Adds("Mon. rarity"), Sort::Adds("Effect")] } else { &[Sort::Name, Sort::Rating] }
    }
    /// The number searched for first, in PoE 2.
    pub fn first(poe2: bool, on: impl IntoIterator<Item = &'static str>) -> Sort {
        let all = Sort::of(poe2);
        on.into_iter().map(Sort::Adds).find(|s| all.contains(s)).unwrap_or(all[0])
    }
}

/// Map suffixes the data has from the trade site, not marked as map mods.
pub const NEW: [&str; 7] = [
    "Area contains the Viridian Wildwood", "Area contains a buried Apex Sentinel", "Area contains a buried Stalker Sentinel", "Area contains a buried Pandemonium Sentinel",
    "Area contains an Evocator of Ghorr", "Area contains an Evocator of Beidat", "Area contains an Evocator of K'Tash",
];
/// Vaal side areas are out of maps.
pub const GONE: [&str; 2] = ["+#% Chance to contain a Vaal Side Area", "Map has a Vaal Side Area"];

#[derive(Debug, Default)]
pub struct Catalog { pub mods: Vec<MapMod>, poe2: bool }

fn of_stat(s: &Stat) -> Option<MapMod> {
    let ids = s.trade.ids.get("explicit").filter(|i| !i.is_empty())?.to_vec();
    let plain = || s.matchers.iter().filter(|m| m.negate != Some(true));
    let text = plain().find(|m| m.string == s.ref_).or_else(|| plain().next()).map_or(&s.ref_, |m| &m.string).clone();
    let wordings: Vec<String> = s.matchers.iter().map(|m| m.string.clone()).collect();
    let hay = std::iter::once(&s.ref_).chain(&wordings).cloned().collect::<Vec<_>>().join("\n").to_lowercase();
    Some(MapMod { key: text.clone(), text, gives: String::new(), adds: vec![], stat_ref: s.ref_.clone(), trade_id: ids, prefix: None, desecrated: false, wordings, hay })
}

/// "20-24", "-10 to -8", "3".
fn roll((low, high): (f64, f64)) -> String {
    if low == high { num(low) } else if low < 0. || high < 0. { format!("{} to {}", num(low), num(high)) } else { format!("{}-{}", num(low), num(high)) }
}
pub(super) fn filled(m: &Family) -> String {
    let rolls = m.tiers.last().map_or(&[][..], Vec::as_slice);
    let all = m.lines.join("\n");
    let mut parts = all.split('#');
    let mut out = parts.next().unwrap_or("").to_owned();
    for (i, p) in parts.enumerate() {
        match rolls.get(i) { Some(r) => out += &roll(*r), None => out.push('#') }
        out += p;
    }
    out
}
fn adds(m: &Family) -> Vec<(&'static str, f64)> {
    let word = |k: &str| match k { "rarity" => "Rarity", "pack" => "Pack", "magicRare" => "Mon. rarity", "effect" => "Effect", _ => "Waystones" };
    m.rewards.iter().filter_map(|(k, v)| Some((word(k), v.as_f64()?))).collect()
}

impl Catalog {
    pub fn poe1(data: &GameData) -> Catalog {
        let area = data.stats("AreaMods", &[]).filter(|s| tagged(s).is_some_and(|k| k != "heist_exclusive") && !GONE.contains(&s.ref_.as_str()));
        let new = data.stats("Area contains", &[]).filter(|s| NEW.contains(&s.ref_.as_str()));
        let mut seen = HashSet::new();
        let mut mods: Vec<MapMod> = area.chain(new).filter_map(|s| of_stat(&s)).filter(|m| seen.insert(m.trade_id.clone())).collect();
        mods.sort_by_cached_key(|m| m.text.trim_start_matches(|c: char| !c.is_alphabetic()).to_lowercase());
        Catalog { mods, poe2: false }
    }
    pub fn poe2(data: &GameData, all: &WaystoneMods) -> Catalog {
        let mut seen = HashSet::new();
        let mods = all.waystone.mods.iter().filter_map(|f| {
            let id = trade_id(data, f)?;
            // The stat by its id: a line's own words may be another stat's as well.
            let stat_ref = [f.lines.join("\n"), f.key().to_owned()].iter().find_map(|t| Some(data.stat_by_match(t)?.0.ref_.clone())).unwrap_or_else(|| f.key().to_owned());
            let (text, adds) = (filled(f), adds(f));
            let gives = adds.iter().map(|(l, v)| format!("{}% {l}", num(*v))).collect::<Vec<_>>().join(", ");
            let hay = format!("{text}\n{}\n{gives}", f.lines.join("\n")).to_lowercase();
            Some(MapMod { key: f.key().into(), text, gives, adds, stat_ref, trade_id: vec![id], prefix: Some(f.prefix()), desecrated: f.desecrated(), wordings: vec![], hay })
        }).filter(|m| seen.insert(m.trade_id.clone())).collect();
        Catalog { mods, poe2: true }
    }
    pub fn is_poe2(&self) -> bool { self.poe2 }
    pub fn ratings<'a>(&self, set: &'a MapMods) -> &'a Ratings { if self.poe2 { &set.poe2.waystone.ratings } else { &set.profile().ratings } }
    pub fn rating(&self, m: &MapMod, set: &MapMods) -> Rating { rating_of(self.ratings(set), &m.key, &m.wordings) }
    /// A mod by one of its trade ids, else by its stat.
    pub fn find(&self, ids: &[String], stat_ref: &str) -> Option<&MapMod> {
        self.mods.iter().find(|m| m.trade_id.iter().any(|id| ids.contains(id))).or_else(|| self.mods.iter().find(|m| m.stat_ref == stat_ref))
    }
    /// Puts places of `list` in order. Equal ones stay as they were.
    pub fn sort(&self, hits: &mut [usize], by: Sort, set: &MapMods) {
        match by {
            Sort::Name => {}
            Sort::Adds(l) => hits.sort_by(|a, b| self.mods[*b].added(l).total_cmp(&self.mods[*a].added(l))),
            // What you want on top, what you can't run last.
            Sort::Rating => hits.sort_by_key(|i| match self.rating(&self.mods[*i], set) { Rating::Good => 0, Rating::Ok => 1, Rating::Warn => 2, Rating::Deadly => 3 }),
        }
    }
    /// The places of the mods on a tab that have every typed word in them.
    pub fn list(&self, typed: &str, tab: Tab, set: &MapMods) -> Vec<usize> {
        let typed = typed.to_lowercase();
        let words: Vec<&str> = typed.split_whitespace().collect();
        let on = |m: &MapMod| match tab {
            Tab::All => true,
            Tab::Prefix => m.prefix == Some(true),
            Tab::Suffix => m.prefix == Some(false),
            Tab::Desecrated => m.desecrated,
            Tab::Unwanted => self.rating(m, set) == Rating::Deadly,
            Tab::Wanted => self.rating(m, set) == Rating::Good,
        };
        self.mods.iter().enumerate().filter(|(_, m)| on(m) && words.iter().all(|w| m.hay.contains(w))).map(|(i, _)| i).collect()
    }
}
