//! A weapon's damage block, before and after a press. The copy shows the weapon's
//! numbers with its mods already in, so the base is worked back out of them (base =
//! shown / (1 + increased) - added), and any set of mod lines goes back on it. The
//! same in both games.
use crate::item::lines_of;
use crate::text::{clean, n, re};
pub use woke_core::weapon::{Bare, Damage, WeaponStats, weapon_stats};
use woke_net::js::num;

fn number(s: &str) -> f64 { n(&s.replace(',', "")) }
/// The sum of what a pattern's first number is, over the lines it fits; "reduced" counts down.
fn sum<'a>(lines: impl Iterator<Item = &'a str>, re: &regex::Regex) -> f64 {
    lines.filter_map(|l| re.captures(l)).fold(0., |sum, c| sum + n(&c[1]) * if c.get(2).is_some_and(|w| w.as_str() == "reduced") { -1. } else { 1. })
}

#[derive(Clone, Debug, PartialEq)]
pub struct WeaponBase {
    pub base: Bare,
    pub quality: i32,
    /// Lines that stay whatever is crafted: implicits, an enchant.
    pub fixed: Vec<String>,
    /// The base's own fire, cold, lightning or chaos damage (44 PoE 2 bases have some), as added damage lines.
    pub own: Vec<String>,
}
impl WeaponBase {
    /// Its damage block with these mod lines (clean).
    pub fn with(&self, lines: &[String]) -> Option<WeaponStats> { weapon_stats(&self.base, self.fixed.iter().chain(&self.own).chain(lines).map(String::as_str), self.quality) }
}

/// The implicit lines of an advanced copy; `corrupted`: those a Vaal Orb gave it instead (PoE 1).
pub fn implicit_lines(text: &str, corrupted: bool) -> Vec<String> { implicits_in(text, corrupted).map(clean).collect() }
/// Its own implicits as the copy has them, with their ranges.
pub fn implicit_ranges(text: &str) -> Vec<String> { implicits_in(text, false).map(str::to_owned).collect() }
fn implicits_in(text: &str, corrupted: bool) -> impl Iterator<Item = &str> {
    let mut out = vec![];
    let mut on = false;
    for line in lines_of(text) {
        let Some(line) = line else { on = false; continue };
        if line.starts_with('{') { on = if corrupted { re!(r"^\{ Corruption Implicit Modifier\b") } else { re!(r"^\{ Implicit Modifier\b") }.is_match(line) } else if on && !line.starts_with('(') { out.push(line) }
    }
    out.into_iter()
}

/// PoE 2's damage past physical: "Lightning Damage: 16-246 (lightning)", or on one line
/// "Elemental Damage: 27-36 (fire), 9-13 (cold)". PoE 1's names no type, and none of its bases has any.
fn other_damage(text: &str) -> Vec<(Damage, f64, f64)> {
    re!(r"(?m)^(?:Fire|Cold|Lightning|Chaos|Elemental) Damage: .+$").find_iter(text)
        .flat_map(|l| re!(r"([0-9][0-9,]*(?:\.[0-9]+)?)-([0-9][0-9,]*(?:\.[0-9]+)?) \((fire|cold|lightning|chaos)\)").captures_iter(l.as_str()))
        .filter_map(|c| Some((Damage::of(&woke_base::text::capital(&c[3]))?, number(&c[1]), number(&c[2])))).collect()
}

/// The weapon's base worked out of its copy and the mod lines it has now (`lines`: its
/// prefixes, suffixes and runes, clean). None for anything without a damage block.
pub fn weapon_base(text: &str, lines: &[String]) -> Option<WeaponBase> {
    let aps = number(&re!(r"(?m)^Attacks per Second: ([0-9][0-9,]*(?:\.[0-9]+)?)").captures(text)?[1]);
    let fixed: Vec<String> = [implicit_lines(text, false), implicit_lines(text, true)].concat();
    let all = || fixed.iter().chain(lines).map(String::as_str);
    let quality = quality_of(text);
    let inc = sum(all(), re!(r"^([0-9]+(?:\.[0-9]+)?)% (increased|reduced) Physical Damage$"));
    let speed = sum(all(), re!(r"^([0-9]+(?:\.[0-9]+)?)% (increased|reduced) Attack Speed$"));
    let inc_crit = sum(all(), re!(r"^([0-9]+(?:\.[0-9]+)?)% (increased|reduced) Critical (?:Hit|Strike) Chance$"));
    let flat_crit = sum(all(), re!(r"^\+([0-9]+(?:\.[0-9]+)?)% to Critical (?:Hit|Strike) Chance$"));
    let added = |d: Damage| all().filter_map(|l| re!(r"^(?i-u:Adds) ([0-9]+) (?i-u:to) ([0-9]+) ([0-9A-Za-z_]+) (?i-u:Damage)$").captures(l)).filter(|c| &c[3] == d.name()).fold((0., 0.), |s, c| (s.0 + n(&c[1]), s.1 + n(&c[2])));
    let more = (1. + inc / 100.) * (1. + quality as f64 / 100.);
    let plus = added(Damage::Physical);
    let hit = re!(r"(?m)^Physical Damage: ([0-9][0-9,]*(?:\.[0-9]+)?)-([0-9][0-9,]*(?:\.[0-9]+)?)").captures(text).map_or((0., 0.), |c| ((number(&c[1]) / more - plus.0).max(0.), (number(&c[2]) / more - plus.1).max(0.)));
    let own = other_damage(text).into_iter().filter_map(|(d, lo, hi)| {
        let plus = added(d);
        let (a, b) = ((lo - plus.0).max(0.), (hi - plus.1).max(0.));
        (b > 0.).then(|| format!("Adds {} to {} {} Damage", num(a), num(b), d.name()))
    }).collect();
    let rate = aps / (1. + speed / 100.);
    let crit = re!(r"(?m)^Critical (?:Hit|Strike) Chance: ([0-9][0-9,]*(?:\.[0-9]+)?)%").captures(text).map_or(0., |c| (number(&c[1]) / (1. + inc_crit / 100.) - flat_crit) * 100.);
    Some(WeaponBase { base: Bare { hit, attack: 1000. / rate, crit: crit.max(0.) }, quality, fixed, own })
}
/// A copy's "Quality: +20%".
pub(crate) fn quality_of(text: &str) -> i32 { re!(r"(?m)^Quality: \+([0-9]+)%").captures(text).map_or(0, |c| n(&c[1]) as i32) }
