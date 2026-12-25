//! An armour piece's Armour, Evasion and Energy Shield, before and after a press.
//! Like weapon.rs: the copy shows them with the item's local mods already in, so the
//! base is worked back out (base = shown / (1 + increased) / (1 + quality) - added).
//! Quality is its own multiplier in both games (live listings, 20 Dec 2026).
use crate::text::{n, re};
use crate::weapon::quality_of;
use woke_base::num::round;

/// Armour, Evasion Rating, Energy Shield: by their place.
pub type Defences = [f64; 3];
pub const NAMES: [&str; 3] = ["Armour", "Evasion Rating", "Energy Shield"];

#[derive(Clone, Debug, PartialEq)]
pub struct DefenceBase {
    pub base: Defences,
    pub quality: i32,
    /// Which the item has at all (a pure evasion piece never gains Armour from a hybrid line).
    pub has: [bool; 3],
    pub fixed: Vec<String>,
}

struct Sums { flat: Defences, inc: Defences }
fn sums<'a>(lines: impl Iterator<Item = &'a String>) -> Sums {
    let mut s = Sums { flat: [0.; 3], inc: [0.; 3] };
    for l in lines {
        if let Some(c) = re!(r"^\+([0-9]+) to (Armour|Evasion Rating|maximum Energy Shield)$").captures(l) { s.flat[match &c[2] { "Armour" => 0, "Evasion Rating" => 1, _ => 2 }] += n(&c[1]) }
        else if let Some(c) = re!(r"^([0-9]+)% increased (.+)$").captures(l) {
            let on: &[usize] = match &c[2] {
                "Armour, Evasion and Energy Shield" => &[0, 1, 2],
                "Armour and Evasion" | "Armour and Evasion Rating" => &[0, 1],
                "Armour and Energy Shield" => &[0, 2],
                "Evasion and Energy Shield" | "Evasion Rating and Energy Shield" => &[1, 2],
                "Armour" => &[0], "Evasion Rating" => &[1], "Energy Shield" => &[2],
                _ => &[],
            };
            for &k in on { s.inc[k] += n(&c[1]) }
        }
    }
    s
}

/// The piece's base defences from its copy and the mod lines it has now (clean). None without any.
pub fn defence_base(text: &str, lines: &[String], fixed: Vec<String>) -> Option<DefenceBase> {
    let shown = [re!(r"(?m)^Armour: ([0-9][0-9,]*)"), re!(r"(?m)^Evasion Rating: ([0-9][0-9,]*)"), re!(r"(?m)^Energy Shield: ([0-9][0-9,]*)")].map(|r| r.captures(text).map(|c| n(&c[1].replace(',', ""))));
    if shown.iter().all(Option::is_none) { return None }
    let quality = quality_of(text);
    let s = sums(fixed.iter().chain(lines));
    let base = [0, 1, 2].map(|k| shown[k].map_or(0., |v| (v / ((1. + s.inc[k] / 100.) * (1. + quality as f64 / 100.)) - s.flat[k]).max(0.)));
    Some(DefenceBase { base, quality, has: shown.map(|v| v.is_some()), fixed })
}
impl DefenceBase {
    /// Its defences with these mod lines (clean).
    pub fn with(&self, lines: &[String]) -> Defences {
        let s = sums(self.fixed.iter().chain(lines));
        [0, 1, 2].map(|k| if self.has[k] { round((self.base[k] + s.flat[k]) * (1. + s.inc[k] / 100.) * (1. + self.quality as f64 / 100.)) } else { 0. })
    }
}
