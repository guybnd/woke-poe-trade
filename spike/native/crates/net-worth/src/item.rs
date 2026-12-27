//! An item of your stash: what it goes by, so that the same thing in any tab
//! counts as one row, and what it's called. Ported from net-worth/valuation.ts.
use crate::kinds;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use woke_core::data::Namespace;
use woke_core::{GameData, js::truthy};
use woke_net::js::num;
use woke_net::prices::variable::is_variable;

/// As the stash reader saves it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Item {
    pub name: String,
    pub type_line: String,
    pub base_type: String,
    /// The game's own number for its kind: 0 normal, 1 magic, 2 rare, 3 unique,
    /// 4 gem, 5 currency, 6 card, 9 relic, 10 a supporter's foil.
    pub frame: i64,
    pub stack: f64,
    pub icon: String,
    pub ilvl: Option<f64>,
    pub gem_level: Option<f64>,
    pub quality: Option<f64>,
    pub map_tier: Option<f64>,
    pub links: Option<f64>,
    pub corrupted: bool,
    /// Of gear. A map's Elder guardian or conqueror is only there.
    pub mods: Vec<String>,
}

/// Priced and named as uniques: relics and foils too.
pub fn is_unique(frame: i64) -> bool { matches!(frame, 3 | 9 | 10) }

impl Item {
    pub fn is_unique(&self) -> bool { is_unique(self.frame) }
    pub fn lines(&self) -> Vec<&str> { self.mods.iter().map(String::as_str).collect() }
    pub fn unique_name(&self) -> &str { if self.name.is_empty() { &self.type_line } else { &self.name } }
    fn five_links(&self) -> Option<f64> { self.links.filter(|l| *l >= 5.) }
    fn tier(&self) -> Option<f64> { truthy(self.map_tier) }

    /// A magic or rare map: priced and counted by its base. PoE 1's are "Map
    /// (Tier 16)", sent with no tier of their own.
    pub fn is_rolled_map(&self) -> bool { matches!(self.frame, 1 | 2) && (self.tier().is_some() || names_map(&self.base_type)) }

    /// That base, as poe.ninja names it: "Blighted Strand Map", and a guardian's
    /// or conqueror's map by its boss ("Drox Map (Tier 16)").
    pub fn map_base(&self) -> String {
        let base = &self.base_type;
        if let Some(b) = ["Blight-ravaged", "Blighted"].into_iter().filter_map(|b| Some((word(&self.type_line, b)?, b))).min().map(|x| x.1) {
            return if base.starts_with(b) { base.clone() } else { format!("{b} {base}") };
        }
        match self.mods.iter().find_map(|m| map_boss(m)) { Some(b) if !base.starts_with(b) => format!("{b} {base}"), _ => base.clone() }
    }

    /// What it goes by, in the saved files too.
    pub fn key(&self, poe2: bool) -> String {
        let rolled = self.is_rolled_map();
        let mut key = String::from(match self.frame { 1 => "M:", 2 => "R:", _ => "" });
        if rolled { key += &self.map_base() }
        else {
            if (self.is_unique() || self.frame == 2) && !self.name.is_empty() { key += &self.name; key.push(' ') }
            key += &self.type_line;
        }
        let mut put = |part: &str| if !part.is_empty() { if !key.is_empty() { key.push('|') } key += part };
        if self.frame == 4 {
            put(&format!("L{}", num(self.gem_level.unwrap_or(1.))));
            put(&format!("Q{}", num(self.quality.unwrap_or(0.))));
            if self.corrupted { put("C") }
        }
        if let Some(t) = self.tier() { put(&format!("T{}", num(t))) }
        if let Some(l) = self.five_links().filter(|_| self.is_unique()) { put(&format!("{}L", num(l))) }
        if let Some(k) = kinds::of(self, poe2) { put(&k) }
        key
    }

    /// What its row says.
    pub fn label(&self, poe2: bool) -> String {
        let base = self.known_as();
        if self.is_rolled_map() { return format!("{base} ({}{})", self.tier().map_or(String::new(), |t| format!("T{}, ", num(t))), if self.frame == 2 { "rare" } else { "magic" }) }
        if self.frame == 2 && !self.name.is_empty() { return format!("{}, {}", self.name, self.type_line) }
        if self.frame == 4 { return format!("{base} {}/{}{}", num(self.gem_level.unwrap_or(1.)), num(self.quality.unwrap_or(0.)), if self.corrupted { " corrupted" } else { "" }) }
        if let Some(t) = self.tier().filter(|_| !self.is_unique()) { return format!("{base} (T{})", num(t)) }
        if let Some(l) = self.five_links().filter(|_| self.is_unique()) { return format!("{base} {}L", num(l)) }
        match kinds::of(self, poe2) { Some(k) => format!("{base} ({k})"), None => base }
    }

    /// The name the game, poe.ninja and the app's saved prices know it by.
    pub fn known_as(&self) -> String {
        if self.is_unique() && !self.name.is_empty() { self.name.clone() } else if self.is_rolled_map() { self.map_base() } else { self.type_line.clone() }
    }

    /// poe.ninja's word for a gem: "1", "20", "21/20c". `exact`: by its own
    /// level, as those are listed that top out below 20.
    pub fn gem_variant(&self, exact: bool) -> String {
        let level = self.gem_level.unwrap_or(1.);
        let mut v = if exact || level >= 20. { num(level) } else { "1".into() };
        if let Some(q) = truthy(self.quality) { v += &format!("/{}", num(if (16. ..=20.).contains(&q) { 20. } else { q })) }
        if self.corrupted { v.push('c') }
        v
    }
}

/// Where it stands as a word of its own, with a space behind it.
fn word(text: &str, w: &str) -> Option<usize> {
    text.match_indices(w).map(|m| m.0).find(|at| !text[..*at].ends_with(is_word) && text[at + w.len()..].starts_with(' '))
}
pub(crate) fn is_word(c: char) -> bool { c.is_ascii_alphanumeric() || c == '_' }
/// "Strand Map", "Map (Tier 16)".
pub(crate) fn names_map(base: &str) -> bool {
    let plain = base.strip_suffix(')').and_then(|b| b.rsplit_once(" (Tier ")).filter(|(_, n)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())).map_or(base, |x| x.0);
    [base, plain].iter().any(|b| b.strip_suffix("Map").is_some_and(|r| !r.ends_with(is_word)))
}
/// Its name as the line has it, whatever the case.
fn map_boss(line: &str) -> Option<&str> {
    let line = woke_base::text::trim(line);
    let within = |start: &str, end: &str| {
        let (head, rest) = line.split_at_checked(start.len())?;
        let (name, tail) = rest.split_at_checked(rest.len().checked_sub(end.len())?)?;
        (head.eq_ignore_ascii_case(start) && tail.eq_ignore_ascii_case(end)).then_some(name)
    };
    let one = |name: Option<&'_ str>, of: &[&str]| name.filter(|n| of.iter().any(|o| o.eq_ignore_ascii_case(n))).map(str::len);
    let guardian = one(within("Map is occupied by ", ""), &["The Enslaver", "The Eradicator", "The Constrictor", "The Purifier"]).map(|n| ("Map is occupied by ".len(), n));
    let lord = || one(within("Map contains ", "'s Citadel"), &["Al-Hezmin", "Baran", "Drox", "Veritania"]).map(|n| ("Map contains ".len(), n));
    guardian.or_else(lord).map(|(at, n)| &line[at..at + n])
}

/// Which unique an unidentified one is: the stash names it by its base only,
/// but its picture is its own. From shared/unid-art.ts.
#[derive(Default)]
pub struct Uniques { on: HashMap<String, Vec<(String, String)>>, poe2: bool }
fn art_file(icon: &str) -> String { icon.split('?').next().unwrap_or("").rsplit('/').next().unwrap_or("").to_lowercase() }
impl Uniques {
    pub fn read(data: &GameData) -> Uniques {
        let mut art: HashMap<String, String> = HashMap::new();
        let mut on: HashMap<String, Vec<(String, String)>> = HashMap::new();
        for u in data.items("\"unique\":{\"base\"", &[]).filter(|u| u.namespace == Namespace::Unique) {
            let Some(unique) = &u.unique else { continue };
            // One on several bases goes by the picture of its first.
            let file = art.entry(u.ref_name.clone()).or_insert_with(|| data.items_by_ref(Namespace::Unique, &u.ref_name).and_then(|l| l.first().map(|b| art_file(&b.icon))).unwrap_or_default());
            let here = on.entry(unique.base.clone()).or_default();
            if !here.iter().any(|h| h.0 == u.ref_name) { here.push((u.ref_name.clone(), file.clone())) }
        }
        Uniques { on, poe2: data.is_poe2() }
    }
    /// None when two on the base share the picture: a Replica and its original.
    pub fn by_art(&self, i: &Item) -> Option<&str> {
        let file = art_file(&i.icon);
        if file.is_empty() || !i.is_unique() || !i.name.is_empty() { return None }
        let mut found = self.on.get(if i.base_type.is_empty() { &i.type_line } else { &i.base_type })?.iter().filter(|u| u.1 == file);
        found.next().filter(|_| found.next().is_none()).map(|u| u.0.as_str())
    }
    /// Counted as the identified one, so that identifying it isn't profit. Not a
    /// rolled one (Watcher's Eye): what it sells for unidentified is its own price.
    pub fn identify(&self, i: &Item) -> Option<&str> { self.by_art(i).filter(|u| !is_variable(u, self.poe2)) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn maps() {
        for (base, is) in [("Strand Map", true), ("Map (Tier 16)", true), ("Map", true), ("Nightmap", false), ("Map (Tier )", false), ("Map (Tier 16) x", false), ("Mapped", false)] { assert_eq!(names_map(base), is, "{base}") }
        for (line, is) in [("Map is occupied by The Purifier", Some("The Purifier")), (" map contains drox's citadel ", Some("drox")), ("Map contains Drox", None), ("Map is occupied by é", None), ("", None)] { assert_eq!(map_boss(line), is, "{line}") }
        let m = |type_line: &str, base: &str| Item { type_line: type_line.into(), base_type: base.into(), ..Item::default() }.map_base();
        assert_eq!((m("Superior Blighted Strand Map", "Strand Map"), m("Blight-ravaged Strand Map", "Strand Map"), m("Unblighted x", "Strand Map")), ("Blighted Strand Map".into(), "Blight-ravaged Strand Map".into(), "Strand Map".into()));
    }
}
