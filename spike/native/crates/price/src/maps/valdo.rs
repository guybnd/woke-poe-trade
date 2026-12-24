//! Valdo maps: the Void mod and the reward go into the search; every other
//! mod's Has and Not filter the listings already loaded (TypeScript's valdo/).
use super::settings::{MapMods, Profile, Rating};
use super::strip::state_of;
use super::State;
use crate::filters::types::*;
use regex::Regex;
use std::collections::HashSet;
use std::sync::LazyLock;
use woke_core::parser::item::ParsedItem;
use woke_core::parser::modifiers::ModifierType;
use woke_core::{BaseType, GameData};

pub const VOID: &str = "Players who Die in area are sent to the Void";
/// A list of misread lines never grows for ever: the oldest go first.
const SEEN_CAP: usize = 300;

fn hashed(text: &str) -> String {
    static NUMBER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[+-]?\d+(?:\.\d+)?").unwrap());
    let line = text.split('\n').next().unwrap_or("");
    let line = line.strip_suffix(" \u{2014} Unscalable Value").unwrap_or(line);
    NUMBER.replace_all(line, "#").into_owned()
}
/// A mod's first line as a key: numbers "#", lower case.
pub fn key(text: &str) -> String { hashed(text).split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase() }
/// The same line to show.
pub fn label(text: &str) -> String {
    let t = hashed(text);
    let mut c = t.trim().chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

struct Skip { key: String, label: String, auto: bool }
/// What the profile hides: its Bad mods, then those set Not by hand.
fn skips(p: &Profile) -> Vec<Skip> {
    let void = key(VOID);
    let mut out: Vec<Skip> = Vec::new();
    for (m, _) in p.ratings.iter().filter(|(_, r)| *r == Rating::Deadly) {
        let k = key(m);
        if k == void || p.valdo_keep.contains(&k) || out.iter().any(|s| s.key == k) { continue }
        out.push(Skip { key: k, label: label(m), auto: true });
    }
    for m in &p.valdo_skip {
        let k = key(m);
        if k == void || out.iter().any(|s| s.key == k) { continue }
        out.push(Skip { key: k, label: label(m), auto: false });
    }
    out
}
fn is_skipped(p: &Profile, m: &str) -> bool { let k = key(m); skips(p).iter().any(|s| s.key == k) }
fn set_skipped(p: &mut Profile, m: &str, on: bool) {
    let k = key(m);
    if k == key(VOID) { return }
    let auto = p.ratings.iter().any(|(t, r)| r == Rating::Deadly && key(t) == k);
    p.valdo_skip.retain(|t| key(t) != k);
    p.valdo_keep.retain(|t| *t != k);
    match (on, auto) {
        (true, false) => p.valdo_skip.push(label(m)),
        (false, true) => p.valdo_keep.push(k),
        _ => {}
    }
}
fn rating_key<'a>(p: &'a Profile, m: &str) -> Option<(&'a str, Rating)> { let k = key(m); p.ratings.iter().find(|(t, _)| key(t) == k) }

/// Adds the mods met to the list "Add a mod" searches. True: it changed.
pub fn remember(set: &mut MapMods, texts: impl IntoIterator<Item = String>) -> bool {
    let mut keys: HashSet<String> = set.valdo_seen.iter().map(|t| key(t)).collect();
    keys.insert(key(VOID));
    let before = set.valdo_seen.len();
    for t in texts { let k = key(&t); if !k.is_empty() && keys.insert(k) { set.valdo_seen.push(label(&t)) } }
    let changed = set.valdo_seen.len() != before;
    let over = set.valdo_seen.len().saturating_sub(SEEN_CAP);
    set.valdo_seen.drain(..over);
    changed
}

// ------------------------------------------------------------ the listings

fn explicit(listed: &serde_json::Value) -> impl Iterator<Item = &str> {
    listed.get("explicitMods").and_then(|m| m.as_array()).into_iter().flatten()
        .map(|m| m.as_str().or_else(|| m.get("description")?.as_str()).unwrap_or(""))
}
/// Each mod's first line; a minions line belongs to the player mod over it.
pub fn listing_lines(listed: &serde_json::Value) -> Vec<String> {
    explicit(listed).filter_map(|m| m.split('\n').next()).filter(|l| !l.trim().is_empty() && !l.starts_with("Players' Minions ")).map(str::to_owned).collect()
}
/// What hides a listing: the keys to skip and those it must have.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Hides { skip: HashSet<String>, need: HashSet<String> }
impl Hides {
    pub fn hides(&self, listed: &serde_json::Value) -> bool {
        if self.skip.is_empty() && self.need.is_empty() { return false }
        let keys: HashSet<String> = explicit(listed).flat_map(|m| m.split('\n')).filter(|l| !l.trim().is_empty()).map(key).collect();
        // Has, for this check, wins over the same mod's saved Not.
        keys.iter().any(|k| self.skip.contains(k) && !self.need.contains(k)) || self.need.iter().any(|k| !keys.contains(k))
    }
}
/// The listing's mods the profile rates, the worst first.
pub fn marks(listed: &serde_json::Value, p: &Profile) -> Vec<(String, Rating)> {
    let rated: Vec<(String, Rating)> = p.ratings.iter().map(|(m, r)| (key(m), r)).collect();
    let mut seen = HashSet::new();
    let mut out: Vec<(String, Rating)> = listing_lines(listed).iter().filter_map(|l| {
        let k = key(l);
        let (_, r) = rated.iter().rev().find(|(m, _)| *m == k)?;
        seen.insert(k).then(|| (label(l), *r))
    }).collect();
    out.sort_by_key(|m| m.1);
    out
}

// ------------------------------------------------------------ the strip

#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    /// The whole mod; the row shows its first line.
    pub text: String,
    pub is_void: bool,
    pub rating: Rating,
    pub state: State,
    /// "other maps", or the Void mod's "not on this map".
    pub tag: Option<(&'static str, &'static str)>,
    pub can_cycle: bool,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Reward { pub text: String, pub on: bool, pub is_own: bool }
#[derive(Debug, Clone, PartialEq)]
pub struct Facts { pub not: usize, pub has: usize, pub reward: Option<Reward>, pub rows: Vec<Row> }

/// What the strip remembers while a check is open.
#[derive(Default)]
pub struct Strip { need: HashSet<String>, added: Vec<String> }

fn void_row(stats: &[FilterOrGroup]) -> Option<&StatFilter> {
    stats.iter().find_map(|s| match s { FilterOrGroup::Row(f) if f.valdo_void => Some(f), _ => None })
}
/// The search finds maps with the Void mod and without.
pub fn any_void(s: &mut FilterOrGroup) { if let FilterOrGroup::Row(f) = s && f.valdo_void { (f.disabled, f.not) = (true, false) } }
/// The map's own mods, the Void mod first.
pub fn map_mods(data: &GameData, item: &ParsedItem, stats: &[FilterOrGroup]) -> Vec<String> {
    let known = item.stats_by_type.iter().filter(|c| c.kind == ModifierType::Explicit)
        .map(|c| c.sources.first().map_or(&c.stat.ref_, |s| &s.stat.translation.string).as_str());
    let end = data.strings.unscalable_value;
    let unknown = item.unknown_modifiers.iter().filter(|m| m.kind == ModifierType::Explicit).map(|m| m.text.strip_suffix(end).unwrap_or(&m.text));
    let mut all: Vec<String> = Vec::new();
    for line in known.chain(unknown) {
        match all.last_mut() {
            Some(last) if line.starts_with("Players' Minions ") && last.starts_with("Players ") => { last.push('\n'); last.push_str(line) }
            _ => all.push(line.to_owned()),
        }
    }
    if void_row(stats).is_some() && !all.iter().any(|m| m == VOID) { all.push(VOID.into()) }
    all.sort_by_key(|m| m != VOID);
    all
}

impl Strip {
    pub fn hides(&self, set: &MapMods) -> Hides {
        Hides { skip: skips(set.profile()).into_iter().map(|s| s.key).collect(), need: self.need.clone() }
    }
    fn touch(&mut self, own: &[String], m: &str) {
        let k = key(m);
        if !own.iter().any(|o| key(o) == k) && !self.added.iter().any(|a| a == m) { self.added.push(m.to_owned()) }
    }
    /// True: the profile's list changed.
    pub fn set_state(&mut self, own: &[String], stats: &mut [FilterOrGroup], set: &mut MapMods, m: &str, state: State) -> bool {
        if m == VOID {
            for s in stats { if let FilterOrGroup::Row(f) = s && f.valdo_void { (f.disabled, f.not) = (state == State::Any, state == State::Not) } }
            return false;
        }
        if state == State::Has { self.need.insert(key(m)); } else { self.need.remove(&key(m)); }
        self.touch(own, m);
        let p = set.profile_mut();
        let not = state == State::Not;
        if state == State::Has || is_skipped(p, m) == not { return false }
        set_skipped(p, m, not);
        true
    }
    pub fn rate(&mut self, own: &[String], set: &mut MapMods, m: &str, r: Rating) {
        let p = set.profile_mut();
        let k = rating_key(p, m).map_or_else(|| label(m), |(k, _)| k.to_owned());
        p.ratings.rate(&[&k], r);
        // A Bad mod is hidden even if it was set Any before.
        if r == Rating::Deadly && !is_skipped(p, m) { set_skipped(p, m, true) }
        self.touch(own, m);
    }
    pub fn add(&mut self, facts: &Facts, m: &str) {
        let k = key(m);
        if !facts.rows.iter().any(|r| key(&r.text) == k) { self.added.push(m.to_owned()) }
    }
    /// The mods met that have the text and aren't listed.
    pub fn matches(set: &MapMods, facts: &Facts, query: &str) -> Vec<String> {
        let q = query.trim().to_lowercase();
        if q.is_empty() { return vec![] }
        let listed: HashSet<String> = facts.rows.iter().map(|r| key(&r.text)).collect();
        set.valdo_seen.iter().filter(|m| !listed.contains(&key(m)) && m.to_lowercase().contains(&q)).take(8).cloned().collect()
    }
    pub fn facts(&self, own: &[String], item: &ParsedItem, preset: &FilterPreset, set: &MapMods) -> Facts {
        let p = set.profile();
        let skips = skips(p);
        let void = void_row(&preset.stats);
        let has_void = item.stats_by_type.iter().any(|c| c.stat.ref_ == VOID);
        let seen: HashSet<String> = set.valdo_seen.iter().map(|m| key(m)).collect();
        let mut keys: HashSet<String> = own.iter().map(|m| key(m)).collect();
        let on_map = keys.clone();
        let mut all = own.to_vec();
        // A Bad normal-map mod no Valdo map has shown stays quiet.
        let extra = self.added.iter().chain(skips.iter().filter(|s| !s.auto || seen.contains(&s.key)).map(|s| &s.label));
        for m in extra { if keys.insert(key(m)) { all.push(m.clone()) } }
        let rows: Vec<Row> = all.into_iter().map(|text| {
            let k = key(&text);
            let is_void = text == VOID;
            let state = if is_void { void.map_or(State::Any, state_of) } else if self.need.contains(&k) { State::Has }
                else if skips.iter().any(|s| s.key == k) { State::Not } else { State::Any };
            let tag = if is_void { (!has_void).then_some(("not on this map", "This map doesn't send you to the Void; the search looks for maps without it until you change it")) }
                else { (!on_map.contains(&k)).then_some(("other maps", "Not on this map: it still filters the listings")) };
            Row { rating: rating_key(p, &text).map_or(Rating::Ok, |(_, r)| r), can_cycle: if is_void { void.is_some() } else { set.on }, text, is_void, state, tag }
        }).collect();
        let n = |s: State| rows.iter().filter(|r| !r.is_void && r.state == s).count();
        let reward = preset.filters.map_completion_reward.as_ref().map(|r| Reward {
            text: if r.disabled { "Any reward".into() } else { format!("Foil {}", r.name) },
            on: !r.disabled, is_own: !r.disabled && item.map_completion_reward.as_ref().is_some_and(|o| o.name == r.name),
        });
        Facts { not: n(State::Not), has: n(State::Has), reward, rows }
    }
}

pub fn state_title(is_void: bool, s: State) -> &'static str {
    match (is_void, s) {
        (true, State::Any) => "Trade search finds Valdo maps with or without the Void mod",
        (true, State::Has) => "Trade search finds only Valdo maps that send you to the Void",
        (true, State::Not) => "Trade search finds only Valdo maps without the Void mod",
        (false, State::Any) => "Show listings with or without this mod",
        (false, State::Has) => "Show only the loaded listings with this mod (this price check only)",
        (false, State::Not) => "Hide the loaded listings with this mod. Remembered on your Map mods profile",
    }
}

/// Uniques with the text in their name, those that start with it first.
pub fn rewards(data: &GameData, query: &str) -> Vec<BaseType> {
    let q = query.trim().to_lowercase();
    if q.is_empty() { return vec![] }
    let mut seen = HashSet::new();
    let mut out: Vec<BaseType> = data.items("\"namespace\":\"UNIQUE\"", &[])
        .filter(|u| !u.name.starts_with("Replica ") && u.name.to_lowercase().contains(&q) && seen.insert(u.name.clone())).collect();
    out.sort_by_cached_key(|u| { let n = u.name.to_lowercase(); (!n.starts_with(&q), n) });
    out.truncate(8);
    out
}
/// Searches Valdo maps with this reward; `None`: any.
pub fn set_reward(filters: &mut ItemFilters, to: Option<&BaseType>) {
    let Some(r) = &mut filters.map_completion_reward else { return };
    match to {
        Some(u) => { r.name = u.name.clone(); r.name_trade = u.name.clone(); r.disabled = false }
        None => r.disabled = true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_line_reads_the_same_whatever_its_numbers() {
        assert_eq!(key("Players deal 10% less Damage per  Equipped Item\nPlayers' Minions deal"), "players deal #% less damage per equipped item");
        assert_eq!(key("+5% to X \u{2014} Unscalable Value"), "#% to x");
        assert_eq!(label("players take 12.5% more"), "Players take #% more");
    }

    #[test]
    fn a_bad_mod_hides_until_told_not_to() {
        let mut set = MapMods::default();
        let own = vec!["Players take 10% more".to_owned()];
        let mut s = Strip::default();
        s.rate(&own, &mut set, &own[0], Rating::Deadly);
        let has = json!({ "explicitMods": ["Players take 20% more"] });
        let not = json!({ "explicitMods": [{ "description": "Other" }] });
        assert!(s.hides(&set).hides(&has) && !s.hides(&set).hides(&not));
        assert_eq!(marks(&has, set.profile()), [("Players take #% more".to_owned(), Rating::Deadly)]);
        // Has wins over the saved Not, and asks for the mod.
        assert!(!s.set_state(&own, &mut [], &mut set, &own[0], State::Has));
        assert!(!s.hides(&set).hides(&has) && s.hides(&set).hides(&not));
        assert!(s.set_state(&own, &mut [], &mut set, &own[0], State::Any));
        assert_eq!(set.profile().valdo_keep, [key(&own[0])]);
        assert_eq!(s.hides(&set), Hides::default());
        assert!(s.set_state(&own, &mut [], &mut set, "Other", State::Not));
        assert_eq!(set.profile().valdo_skip, ["Other"]);
    }

    #[test]
    fn the_met_list_keeps_each_mod_once() {
        let mut set = MapMods::default();
        assert!(remember(&mut set, ["A 1".to_owned(), "a 2".to_owned(), VOID.to_owned()]));
        assert_eq!(set.valdo_seen, ["A #"]);
        assert!(!remember(&mut set, ["A 9".to_owned()]));
        remember(&mut set, (0..400).map(|i| format!("mod {}", (0..=i).map(|_| 'x').collect::<String>())));
        assert_eq!(set.valdo_seen.len(), 300);
    }
}
