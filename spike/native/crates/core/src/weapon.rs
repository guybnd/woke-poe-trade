//! A weapon's damage block, worked out from its base and its local mods, for items that
//! come without the game's own numbers (a build's, your character's, a crafted one).
//! The same in both games.
use serde::Deserialize;
use serde::de::DeserializeOwned;
use std::collections::HashMap;
use std::path::Path;
use woke_base::num::round;

macro_rules! re { ($text:expr) => {{ static R: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new($text).expect("a pattern")); &*R }} }
fn n(s: &str) -> f64 { s.parse().unwrap_or(f64::NAN) }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Damage { Physical, Fire, Cold, Lightning, Chaos }
impl Damage {
    pub const ALL: [Damage; 5] = [Damage::Physical, Damage::Fire, Damage::Cold, Damage::Lightning, Damage::Chaos];
    pub fn name(self) -> &'static str { ["Physical", "Fire", "Cold", "Lightning", "Chaos"][self as usize] }
    pub fn of(name: &str) -> Option<Damage> { Damage::ALL.into_iter().find(|d| d.name() == name) }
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
        if let Some(c) = re!(r"^Adds ([0-9]+(?:\.[0-9]+)?) to ([0-9]+(?:\.[0-9]+)?) (Physical|Fire|Cold|Lightning|Chaos) [Dd]amage$").captures(l) {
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

/// Every weapon base of a game: its numbers, and what it adds of its own past physical (44 of PoE 2's do).
#[derive(Default)]
pub struct Weapons { all: HashMap<String, (Bare, Vec<String>)>, /** Of every base, the longest first: a Saintly Chainmail is no Sai. */ names: Vec<String> }
impl Weapons {
    /// A small file, but not for a window's thread.
    pub fn load(data_root: &Path, poe2: bool) -> Result<Weapons, String> {
        fn read<T: DeserializeOwned>(root: &Path, file: &str) -> Result<T, String> {
            let path = root.join("data").join(file);
            std::fs::read(&path).map_err(|e| e.to_string()).and_then(|b| serde_json::from_slice(&b).map_err(|e| e.to_string())).map_err(|e| format!("{}: {e}", path.display()))
        }
        #[derive(Deserialize)]
        struct One { ph: Option<(f64, f64)>, #[serde(default)] at: f64, #[serde(default)] cr: f64 }
        #[derive(Deserialize)]
        struct Two { weapons: HashMap<String, Weapon>, drops: HashMap<String, serde::de::IgnoredAny> }
        #[derive(Default, Deserialize)]
        #[serde(default)]
        struct Weapon(f64, f64, f64, f64, HashMap<String, (f64, f64)>);
        let (all, mut names): (HashMap<_, _>, Vec<String>) = if poe2 {
            let file = read::<Two>(data_root, "poe2/base-drops.json")?;
            (file.weapons.into_iter().map(|(name, Weapon(lo, hi, attack, crit, own))| {
                let own = Damage::ALL.iter().filter_map(|d| own.get(&d.name().to_lowercase()).map(|(a, b)| format!("Adds {a} to {b} {} Damage", d.name()))).collect();
                (name, (Bare { hit: (lo, hi), attack, crit }, own))
            }).collect(), file.drops.into_keys().collect())
        } else {
            let file = read::<HashMap<String, One>>(data_root, "tips/bases.json")?;
            let names = file.keys().cloned().collect();
            (file.into_iter().filter_map(|(name, b)| Some((name, (Bare { hit: b.ph?, attack: b.at, crit: b.cr }, vec![])))).collect(), names)
        };
        names.sort_by(|a, b| b.len().cmp(&a.len()).then_with(|| a.cmp(b)));
        Ok(Weapons { all, names })
    }
    /// `base`: "" for a magic or "Superior" item, which has it inside its name. None for anything else than a weapon.
    pub fn stats<'a>(&'a self, name: &str, base: &str, mods: impl Iterator<Item = &'a str>, quality: i32) -> Option<WeaponStats> {
        let base = if base.is_empty() { self.names.iter().find(|n| name.contains(n.as_str()))? } else { base };
        let (bare, own) = self.all.get(base)?;
        // One that does no physical damage has no line for it.
        weapon_stats(bare, own.iter().map(String::as_str).chain(mods), quality).map(|mut s| { if bare.hit.1 == 0. && s.damage[0] == Some((0., 0.)) { s.damage[0] = None } s })
    }
}
