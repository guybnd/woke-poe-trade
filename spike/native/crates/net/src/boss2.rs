//! PoE 2's bosses: where each is fought, what it takes and what it drops, with the chances players
//! counted (data/poe2-bosses.json, from poe2wiki), and where every lineage gem comes from. Boss runs,
//! the price check, the search and a gem's own tooltip all read it here, so they say the same.
use crate::js;
use crate::prices::book::{PriceBook, Query, Row, is_runic_base};
use crate::prices::variable::is_variable;
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap};
use std::sync::LazyLock;

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Part { pub name: String, pub qty: f64 }

/// How often a kill gives something.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(from = "Written")]
pub enum Chance {
    /// In percent, and how many at once.
    Counted { percent: f64, qty: f64 },
    /// Under one percent: no one has a number for it.
    Rare,
    /// Every kill gives one, as the wiki says: no count.
    Always,
    /// It drops, nobody has counted how often.
    Unknown,
}
#[derive(Deserialize)]
#[serde(untagged)]
enum Written { Percent(f64), Several(f64, f64), Word(String), Nothing(()) }
impl std::convert::From<Written> for Chance {
    fn from(w: Written) -> Chance {
        match w { Written::Percent(percent) => Chance::Counted { percent, qty: 1. }, Written::Several(percent, qty) => Chance::Counted { percent, qty }, Written::Word(w) if w == "always" => Chance::Always, Written::Word(_) => Chance::Rare, Written::Nothing(()) => Chance::Unknown }
    }
}
impl Chance {
    /// Of one kill, 0 to 1.
    pub fn share(self) -> Option<f64> { match self { Chance::Counted { percent, .. } => Some(percent / 100.), Chance::Always => Some(1.), _ => None } }
    pub fn qty(self) -> f64 { match self { Chance::Counted { qty, .. } => qty, _ => 1. } }
    /// "3%", "<1%", "?". `about`: a rounded one, "~2%".
    pub fn text(self, about: bool) -> String { match self { Chance::Counted { percent, .. } => format!("{}{}%", if about { "~" } else { "" }, js::num(percent)), Chance::Rare => "<1%".into(), Chance::Always => "100%".into(), Chance::Unknown => "?".into() } }
    /// The same inside a sentence.
    pub fn words(self, about: bool) -> String {
        match self { Chance::Counted { percent, .. } => format!("{}{}% of kills", if about { "about " } else { "" }, js::num(percent)), Chance::Rare => "under 1% of kills".into(), Chance::Always => "every kill".into(), Chance::Unknown => "chance not known".into() }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Fight {
    pub id: String,
    pub name: String,
    /// The group it stands in: "Breach".
    pub place: String,
    /// What opens it, or the map it's in: "Breachlord Sac", "The Jade Isles".
    pub via: String,
    /// Its arenas, by the ids the log has.
    pub areas: Vec<String>,
    /// Those arenas' names, as the Atlas has them: "Sprawling Jungle".
    #[serde(default)]
    pub maps: Vec<String>,
    /// What the Atlas calls them until they're revealed, an arena the log has no kills from, and the place the fight is opened at: "Eye of the Storm", "Monastery of the Keepers".
    #[serde(default)]
    also: Vec<String>,
    /// Empty: found on the Atlas. None: not known.
    pub entry: Option<Vec<Part>>,
    pub run_seconds: f64,
    /// The arena is an area of the campaign or a league too, below this level.
    pub min_level: Option<u32>,
    #[serde(default)]
    pub pinnacle: bool,
    /// Every kill gives one of its lineage gems.
    #[serde(default)]
    pub each: bool,
    /// The chances are rounded, with no count behind them.
    #[serde(default)]
    pub about: bool,
    /// The patch the chances were counted in, and whether that was before 0.5.
    pub since: Option<String>,
    #[serde(default)]
    pub old: bool,
    pub note: Option<String>,
    /// The game data's names for it, and its page on the wiki, where they aren't its name.
    #[serde(default)]
    pub lists: Vec<String>,
    page: Option<String>,
    #[serde(default)]
    pub drops: BTreeMap<String, Chance>,
    #[serde(default)]
    pub gems: BTreeMap<String, Chance>,
    /// What else a drop needs, or which of a place's bosses has it: "Only with The Last Flame."
    #[serde(default)]
    how: BTreeMap<String, String>,
}
/// One fight a name in the table.
impl PartialEq for Fight { fn eq(&self, other: &Fight) -> bool { self.id == other.id } }
impl Fight {
    pub fn all_drops(&self) -> impl Iterator<Item = (&str, Chance)> { self.drops.iter().chain(&self.gems).map(|(n, c)| (n.as_str(), *c)) }
    /// A drop's chance as it's written, "~2%" or "<1%". None when nobody knows it.
    pub fn said(&self, name: &str) -> Option<String> { self.drops.get(name).or(self.gems.get(name)).filter(|c| **c != Chance::Unknown).map(|c| c.text(self.about)) }
    /// A drop's hover: what else it needs, then where the chances are from.
    pub fn drop_basis(&self, name: &str) -> String {
        if self.always(name) { return self.how.get(name).cloned().unwrap_or("Every kill gives one.".into()) }
        self.how.get(name).map_or_else(|| self.basis(), |h| if self.is_counted() { h.clone() } else { format!("{h} {}", self.basis()) })
    }
    /// Every kill gives one.
    pub fn always(&self, name: &str) -> bool { self.drops.get(name) == Some(&Chance::Always) }
    pub fn is_counted(&self) -> bool { self.all_drops().any(|(_, c)| matches!(c, Chance::Counted { .. })) }
    pub fn is_listed_as(&self, name: &str) -> bool { if self.lists.is_empty() { self.name == name } else { self.lists.iter().any(|l| l == name) } }
    pub fn url(&self) -> String { format!("{}{}", FILE.wiki, js::encode_uri_component(&self.page.as_ref().unwrap_or(&self.name).replace(' ', "_"))) }
    /// Under its name in a list: "Sacred Reservoir, always a lineage gem".
    pub fn about_it(&self) -> String {
        match self.gems.len() {
            _ if self.each => format!("{}, always a lineage gem", self.via),
            n if n > 0 && !self.is_counted() => format!("{}, {n} lineage {}", self.via, if n == 1 { "gem" } else { "gems" }),
            _ => self.via.clone(),
        }
    }
    /// Where its chances are from: "Counted by players in 0.5.5, from poe2wiki. Counted in the Uber fight."
    pub fn basis(&self) -> String {
        let since = self.since.as_ref().map_or(String::new(), |s| if s.starts_with("before") { format!(" {s}") } else { format!(" in patch {s}") });
        let counted = if !self.is_counted() { if self.drops.values().any(|c| *c == Chance::Always) { "Nobody has counted its other drops." } else { "Nobody has counted how often it drops these." }.into() } else if self.about { "Chances as players rounded them, from poe2wiki.".into() } else { format!("Chances counted by players{since}, from poe2wiki.") };
        self.note.iter().fold(counted, |all, n| format!("{all} {n}"))
    }
    /// What its counted drops add up to, by one price each, and those it leaves out.
    pub fn loot(&self, price: impl Fn(&str) -> Option<f64>) -> Loot {
        let mut out = Loot::default();
        for (name, c) in self.all_drops() {
            match (c.share(), price(name)) { (None, _) => out.uncounted.push(name.into()), (_, None) => out.unpriced.push(name.into()), (Some(s), Some(p)) => out.chaos += s * c.qty() * p }
        }
        out
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Loot { pub chaos: f64, pub uncounted: Vec<String>, pub unpriced: Vec<String> }

/// How an average of a kill came about, for the hover beside it. `basis`: where its chances are from.
/// `unid`: some of them fall unidentified and are priced so.
pub fn estimate(basis: &str, unid: bool, uncounted: &[String], unpriced: &[String]) -> String {
    let mut out = format!("An estimate: each drop's chance times its price, added up.\n\n- {basis}\n- Prices are poe.ninja's{}.", if unid { ", or from trade for unidentified uniques" } else { "" });
    for (why, names) in [("chance not known", uncounted), ("no price", unpriced)] {
        if names.is_empty() { continue }
        let more = names.len().saturating_sub(4);
        out += &format!("\n- Left out, {why}: {}{}.", names[..names.len().min(4)].join(", "), if more > 0 { format!(" and {more} more") } else { String::new() });
    }
    out
}

/// What raises the chance of a lineage gem, in the game's words.
#[derive(Debug, Deserialize)]
pub struct Modifier {
    pub name: String,
    pub text: String,
    /// What it's for: one boss, a place, every pinnacle boss, gems found in any map, or all but the Anomaly maps' and pinnacle bosses'.
    boss: Option<String>,
    place: Option<String>,
    #[serde(default)]
    pinnacle: bool,
    #[serde(default)]
    anywhere: bool,
    #[serde(default)]
    found: bool,
}
pub const RAISES: &str = "Relevant Atlas Modifiers";

#[derive(Debug, Deserialize)]
struct Elsewhere { place: String, from: String, gems: Vec<String> }
#[derive(Debug, Deserialize)]
struct File { wiki: String, bosses: Vec<Fight>, elsewhere: Vec<Elsewhere>, anywhere: Vec<String>, modifiers: Vec<Modifier> }
static FILE: LazyLock<File> = LazyLock::new(|| serde_json::from_str(include_str!("../data/poe2-bosses.json")).expect("PoE 2's bosses"));

pub fn fights() -> &'static [Fight] { &FILE.bosses }
pub fn fight(id: &str) -> Option<&'static Fight> { fights().iter().find(|f| f.id == id) }
/// Every arena's name, with who is fought there.
pub fn arenas() -> impl Iterator<Item = (&'static str, &'static Fight)> { fights().iter().flat_map(|f| f.maps.iter().chain(&f.also).map(move |m| (m.as_str(), f))) }
/// The bosses this item opens.
pub fn opened_by(name: &str) -> impl Iterator<Item = &'static Fight> { fights().iter().filter(move |f| f.entry.iter().flatten().any(|e| e.name == name)) }

/// Much else drops these too: no boss is where they come from.
pub fn is_common(item: &str) -> bool { ["Expedition Logbook", "Verisium", "Exceptional Verisium"].contains(&item) }
/// The bosses that drop this unique.
pub fn dropped_by(unique: &str) -> impl Iterator<Item = &'static Fight> { fights().iter().filter(move |f| f.drops.contains_key(unique)) }

/// One place a lineage gem comes from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Origin { Boss(&'static Fight, Chance), /** What gives it, and its place. */ Else(&'static str, &'static str), AnyMap }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind { #[default] All, Pinnacle, Anomaly, League, AnyMap }
const ANOMALY: &str = "Anomaly Maps";
impl Origin {
    pub fn kind(&self) -> Kind { match self { Origin::Boss(f, _) if f.pinnacle => Kind::Pinnacle, Origin::Boss(f, _) if f.place == ANOMALY => Kind::Anomaly, Origin::AnyMap => Kind::AnyMap, _ => Kind::League } }
    /// "Xesht, We That Are One".
    pub fn name(&self) -> &'static str { match self { Origin::Boss(f, _) => &f.name, Origin::Else(from, _) => from, Origin::AnyMap => "any map" } }
    /// With its place: "Manoki, the Chosen (The Jade Isles)".
    pub fn full(&self) -> String { match self { Origin::Boss(f, _) => format!("{} ({})", f.name, if f.place == ANOMALY { &f.via } else { &f.place }), f => f.name().into() } }
    pub fn chance(&self) -> Chance { match self { Origin::Boss(_, c) => *c, _ => Chance::Unknown } }
    pub fn text(&self) -> String { self.chance().text(matches!(self, Origin::Boss(f, _) if f.about)) }
    pub fn words(&self) -> String { self.chance().words(matches!(self, Origin::Boss(f, _) if f.about)) }
    /// Said of an old count: " (counted in 0.3.0)".
    fn counted_in(&self) -> String { match self { Origin::Boss(f, _) if self.is_old() => f.since.as_ref().map_or(String::new(), |s| format!(" (counted {}{s})", if s.starts_with("before") { "" } else { "in " })), _ => String::new() } }
    /// Counted before 0.5.
    pub fn is_old(&self) -> bool { matches!(self, Origin::Boss(f, c) if f.old && c.share().is_some()) }
    /// Its hover: "Rakiata's Flow, about 2% of kills", where that is from, and the passives that raise it with their words.
    pub fn hover(&self, gem: &str) -> (String, String, Vec<(String, String)>) {
        let basis = match self { Origin::Boss(f, _) => f.basis(), Origin::AnyMap => "It can drop in any map.".into(), Origin::Else(from, _) => format!("From {from}.") };
        (format!("{gem}, {}", self.words()), basis, self.raises().into_iter().map(|m| (m.name.clone(), m.text.clone())).collect())
    }
    /// The passives that raise it.
    pub fn raises(&self) -> Vec<&'static Modifier> {
        let (boss, place) = match self { Origin::Boss(f, _) => (&*f.id, &*f.place), Origin::Else(_, place) => ("", *place), Origin::AnyMap => ("", "") };
        let kind = self.kind();
        FILE.modifiers.iter().filter(|m| m.boss.as_deref().is_some_and(|b| b == boss) || m.place.as_deref().is_some_and(|p| p == place)
            || m.pinnacle && kind == Kind::Pinnacle || m.anywhere && kind == Kind::AnyMap || m.found && matches!(kind, Kind::League | Kind::AnyMap)).collect()
    }
}
#[derive(Debug)]
pub struct Gem { pub name: &'static str, /** The likeliest first. */ pub from: Vec<Origin> }
impl Gem {
    /// "Drops from Xesht, We That Are One (Breach), 3% of kills", a line for each place.
    pub fn lines(&self) -> Vec<String> { self.from.iter().map(|f| match f { Origin::AnyMap => "Can drop in any map, chance not known".into(), f => format!("Drops from {}, {}{}", f.full(), f.words(), f.counted_in()) }).collect() }
}
static GEMS: LazyLock<(Vec<Gem>, HashMap<&'static str, usize>)> = LazyLock::new(|| {
    let bosses = FILE.bosses.iter().flat_map(|f| f.gems.iter().map(move |(n, c)| (n.as_str(), Origin::Boss(f, *c))));
    let others = FILE.elsewhere.iter().flat_map(|e| e.gems.iter().map(move |n| (n.as_str(), Origin::Else(&e.from, &e.place))));
    let mut all: BTreeMap<&'static str, Vec<Origin>> = BTreeMap::new();
    for (n, f) in bosses.chain(others).chain(FILE.anywhere.iter().map(|n| (n.as_str(), Origin::AnyMap))) { all.entry(n).or_default().push(f) }
    let gems: Vec<Gem> = all.into_iter().map(|(name, mut from)| { from.sort_by(|a, b| b.chance().share().unwrap_or(-1.).total_cmp(&a.chance().share().unwrap_or(-1.))); Gem { name, from } }).collect();
    let at = gems.iter().enumerate().map(|(i, g)| (g.name, i)).collect();
    (gems, at)
});
/// Every lineage gem that drops, by name.
pub fn gems() -> &'static [Gem] { &GEMS.0 }
pub fn gem(name: &str) -> Option<&'static Gem> { GEMS.1.get(name).map(|i| &GEMS.0[*i]) }

/// What a drop costs, by its name alone: an item's row, a lineage gem's, else a unique's cheapest on a base of its own.
pub fn price(book: &PriceBook, name: &str) -> Option<f64> {
    if name == "Chaos Orb" { return Some(1.) }
    if gem(name).is_some() { return book.find(&Query::new("GEM", name, None)).map(|f| f.row.chaos) }
    if let Some(f) = book.find(&Query::item(name)) { return Some(f.row.chaos) }
    let rows = book.variants("UNIQUE", name);
    let runic = |r: &Row| r.variant.as_deref().is_some_and(is_runic_base);
    let only_runic = rows.iter().all(runic);
    rows.iter().filter(|r| (only_runic || !runic(r)) && r.chaos > 0.).map(|r| r.chaos).reduce(f64::min)
        .or_else(|| book.find(&Query::new("UNIQUE", name, None)).map(|f| f.row.chaos))
}

/// The same of a drop: one whose roll sets its worth falls unidentified, so only what such copies sell for counts.
pub fn drop_price(book: &PriceBook, name: &str, unid: impl Fn(&str) -> Option<f64>) -> Option<f64> { if is_variable(name, true) { unid(name) } else { price(book, name) } }

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;
    use woke_core::{Game, GameData, data::Namespace};

    /// A name the game doesn't have would show with no picture, tooltip or price.
    #[test]
    fn every_name_is_the_games_own() {
        let public = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public");
        let data = GameData::load(&public, Game::Poe2).unwrap();
        let known = |n: &str, all: &[Namespace]| all.iter().any(|ns| data.items_by_ref(*ns, n).is_some_and(|l| !l.is_empty()));
        let things = fights().iter().flat_map(|f| f.drops.keys().chain(f.entry.iter().flatten().map(|e| &e.name)));
        let odd: Vec<&str> = things.map(String::as_str).filter(|n| !known(n, &[Namespace::Item, Namespace::Unique])).chain(gems().iter().map(|g| g.name).filter(|n| !known(n, &[Namespace::Gem]))).collect();
        assert!(odd.is_empty(), "{odd:?}");
        assert_eq!((fights().len(), gems().len()), (35, 88));
    }
    /// Each fight's arenas are called as in the game's files, and no name stands for two fights.
    #[test]
    fn arenas_have_the_games_own_names() {
        let file = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public/data/poe2/areas.json")).unwrap();
        let areas = serde_json::from_slice::<serde_json::Value>(&file).unwrap()["areas"].take();
        for f in fights() {
            let mut names: Vec<&str> = f.areas.iter().filter(|a| !a.starts_with('G')).map(|a| areas[a]["name"].as_str().unwrap_or_else(|| panic!("no area {a}"))).collect();
            names.dedup();
            assert_eq!(f.maps, names, "{}", f.name);
        }
        let mut all: Vec<&str> = arenas().map(|a| a.0).collect();
        let many = all.len();
        all.sort();
        all.dedup();
        assert_eq!(all.len(), many);
    }
    #[test]
    fn where_a_lineage_gem_drops_and_what_raises_it() {
        let g = |n: &str| gem(n).unwrap();
        let raises = |n: &str| g(n).from[0].raises().iter().map(|m| m.name.as_str()).collect::<Vec<_>>();
        assert_eq!(g("Uul-Netol's Embrace").lines(), ["Drops from Xesht, We That Are One (Breach), 3% of kills"]);
        assert_eq!(raises("Uul-Netol's Embrace"), ["Untold Histories (Jado)"]);
        assert_eq!((g("Rakiata's Flow").lines(), g("Rakiata's Flow").from[0].text()), (vec!["Drops from Manoki, the Chosen (The Jade Isles), about 2% of kills".into()], "~2%".into()));
        assert_eq!(raises("Rakiata's Flow"), ["Memories of the Karui", "Divine Power"]);
        assert_eq!(g("Dialla's Desire").lines(), ["Can drop in any map, chance not known"]);
        // The one with a chance first.
        assert_eq!(g("Varashta's Blessing").from.iter().map(|f| f.text()).collect::<Vec<_>>(), ["~60%", "?"]);
        assert!(g("Uhtred's Exodus").from[0].is_old());
    }
}
