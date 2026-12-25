//! A weapon's damage block, before and after a press. The copy shows the weapon's
//! numbers with its mods already in, so the base is worked back out of them (base =
//! shown / (1 + increased) - added), and any set of mod lines goes back on it. The
//! same in both games.
use crate::item::lines_of;
use crate::text::{clean, n, re};
use woke_base::num::round;
use woke_net::js::num;

fn number(s: &str) -> f64 { n(&s.replace(',', "")) }
/// The sum of what a pattern's first number is, over the lines it fits; "reduced" counts down.
fn sum<'a>(lines: impl Iterator<Item = &'a str>, re: &regex::Regex) -> f64 {
    lines.filter_map(|l| re.captures(l)).fold(0., |sum, c| sum + n(&c[1]) * if c.get(2).is_some_and(|w| w.as_str() == "reduced") { -1. } else { 1. })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Damage { Physical, Fire, Cold, Lightning, Chaos }
impl Damage {
    pub const ALL: [Damage; 5] = [Damage::Physical, Damage::Fire, Damage::Cold, Damage::Lightning, Damage::Chaos];
    pub fn name(self) -> &'static str { ["Physical", "Fire", "Cold", "Lightning", "Chaos"][self as usize] }
    fn of(name: &str) -> Option<Damage> { Damage::ALL.into_iter().find(|d| d.name() == name) }
}

#[derive(Clone, Debug, PartialEq)]
pub struct WeaponStats {
    /// Lowest and highest hit, by `Damage`.
    pub damage: [Option<(f64, f64)>; 5],
    pub crit: f64,
    pub aps: f64,
    pub pdps: f64,
    pub edps: f64,
    pub cdps: f64,
    pub dps: f64,
    /// Changed by the item's mods or quality: the game shows those in blue. Physical damage, crit and attack speed.
    pub changed: [bool; 3],
}

/// A base weapon: physical damage, milliseconds an attack, crit chance in hundredths of a percent.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bare { pub hit: (f64, f64), pub attack: f64, pub crit: f64 }

/// The damage block of a base with these local mods (clean lines).
pub fn weapon_stats<'a>(base: &Bare, mods: impl Iterator<Item = &'a str>, quality: i32) -> Option<WeaponStats> {
    if base.attack == 0. { return None }
    let mut added: [Option<(f64, f64)>; 5] = [None; 5];
    let (mut phys, mut speed, mut inc_crit, mut flat_crit, mut none) = (0., 0., 0., 0., false);
    for l in mods {
        // Local on a weapon: no "to Attacks", no "to Spells".
        if let Some(c) = re!(r"^Adds ([0-9]+(?:\.[0-9]+)?) to ([0-9]+(?:\.[0-9]+)?) (Physical|Fire|Cold|Lightning|Chaos) Damage$").captures(l) {
            let was = added[Damage::of(&c[3]).expect("one of them") as usize].get_or_insert((0., 0.));
            *was = (was.0 + n(&c[1]), was.1 + n(&c[2]));
        } else if let Some(c) = re!(r"^([0-9]+(?:\.[0-9]+)?)% (increased|reduced) (Physical Damage|Attack Speed|Critical (?:Strike|Hit) Chance)$").captures(l) {
            let v = n(&c[1]) * if &c[2] == "reduced" { -1. } else { 1. };
            *match &c[3] { "Physical Damage" => &mut phys, "Attack Speed" => &mut speed, _ => &mut inc_crit } += v;
        } else if let Some(c) = re!(r"^\+([0-9]+(?:\.[0-9]+)?)% to Critical (?:Strike|Hit) Chance$").captures(l) { flat_crit += n(&c[1]) }
        else if l == "No Physical Damage" { none = true }
    }
    // Quality is its own multiplier: a live Q20 Starforge (62-129 base, 482%) shows 433-901 = base x 5.82 x 1.2.
    let more = (1. + phys / 100.) * (1. + quality as f64 / 100.);
    let plus = added[0].unwrap_or((0., 0.));
    let mut damage = added;
    damage[0] = (!none).then(|| (round((base.hit.0 + plus.0) * more), round((base.hit.1 + plus.1) * more)));
    // The base rate to 2 decimals first, as PoB and the game hold it (the data keeps whole milliseconds: 1.45 is 690).
    let rate = round(100000. / base.attack) / 100.;
    let aps = round(rate * (1. + speed / 100.) * 100.) / 100.;
    let crit = round((base.crit / 100. + flat_crit) * (1. + inc_crit / 100.) * 100.) / 100.;
    let avg = |d: Damage| damage[d as usize].map_or(0., |h| (h.0 + h.1) / 2.);
    let (p, e, c) = (avg(Damage::Physical) * aps, (avg(Damage::Fire) + avg(Damage::Cold) + avg(Damage::Lightning)) * aps, avg(Damage::Chaos) * aps);
    let r1 = |v: f64| round(v * 10.) / 10.;
    Some(WeaponStats { damage, crit, aps, pdps: r1(p), edps: r1(e), cdps: r1(c), dps: r1(p + e + c), changed: [added[0].is_some() || phys != 0. || quality > 0, inc_crit != 0. || flat_crit != 0., speed != 0.] })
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
pub fn implicit_lines(text: &str, corrupted: bool) -> Vec<String> {
    let mut out = vec![];
    let mut on = false;
    for line in lines_of(text) {
        let Some(line) = line else { on = false; continue };
        if line.starts_with('{') { on = if corrupted { re!(r"^\{ Corruption Implicit Modifier\b") } else { re!(r"^\{ Implicit Modifier\b") }.is_match(line) } else if on && !line.starts_with('(') { out.push(clean(line)) }
    }
    out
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
