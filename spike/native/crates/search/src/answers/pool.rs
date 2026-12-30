//! The mods each kind of gear can roll and what the files say of each base, in
//! both games: what the gear lists, "where to get" and the named affixes read.
use super::*;
use crate::world::Ordered;
use serde::Deserialize;
use std::borrow::Cow;
use std::collections::HashMap;
use woke_core::data::BaseType;
use woke_net::js::fixed;
use woke_net::related::locale_cmp;

/// A mod as the file has it: side, family, level, text and what follows.
type Raw = Vec<i64>;
#[derive(Default, Deserialize)]
pub struct Mods { pub texts: Vec<String>, pub words: Vec<String>, classes: Ordered<Kind> }
#[derive(Default, Deserialize)]
#[serde(default)]
struct Kind { cls: String, tag: String, mods: Vec<Raw>, essence: Vec<Raw>, desecrated: Vec<Raw>, otherworldly: Vec<Raw>, pools: Vec<Raw>, alloy: Vec<Raw> }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Side { Prefix, Suffix }
impl Side {
    fn of(n: i64) -> Side { if n == 1 { Side::Prefix } else { Side::Suffix } }
    pub fn title(self) -> &'static str { if self == Side::Prefix { "Prefix" } else { "Suffix" } }
    pub fn plural(self) -> &'static str { if self == Side::Prefix { "Prefixes" } else { "Suffixes" } }
}
#[derive(Clone, Debug)]
pub struct Mod<'a> {
    pub name: &'a str,
    pub side: Side,
    pub family: &'a str,
    pub level: i64,
    /// "+(30-39) to maximum Life"; its lines each on their own.
    pub text: &'a str,
    /// How common; 0 when nobody knows.
    pub weight: i64,
    /// 1 is the best.
    pub tier: i64,
    pub tiers: i64,
    /// What unlocks it, for a rune's: "Soul".
    pub pool: Option<&'a str>,
    /// Its weight is the next tier's: nobody knows its own.
    pub guessed: bool,
}
/// What an essence or an alloy adds.
#[derive(Clone, Debug)]
pub struct Essence<'a> { pub name: &'a str, pub sides: Vec<Side>, pub text: &'a str, pub alloy: bool }

impl Mods {
    pub fn of(w: &World) -> std::sync::Arc<Mods> { w.kept(|w| w.json(if w.poe2 { "poe2/mod-tiers.json" } else { "craft-mods.json" })) }
    fn word(&self, i: Option<&i64>) -> &str { i.and_then(|i| self.words.get(*i as usize)).map_or("", |s| s) }
    fn text(&self, i: Option<&i64>) -> &str { i.and_then(|i| self.texts.get(*i as usize)).map_or("", |s| s) }
    fn list<'a>(&'a self, rows: &'a [Raw], read: impl Fn(&Raw, &mut Mod<'a>) + 'a) -> impl Iterator<Item = Mod<'a>> {
        rows.iter().map(move |r| {
            let mut m = Mod { name: self.word(r.get(4)), side: Side::of(r[0]), family: self.word(r.get(1)), level: r[2], text: self.text(r.get(3)), weight: 0, tier: 0, tiers: 0, pool: None, guessed: false };
            read(r, &mut m);
            m
        })
    }
    pub fn kinds(&self) -> impl Iterator<Item = &str> { self.classes.iter().map(|c| &*c.0) }
    /// The item class a kind of gear is of.
    pub fn class(&self, kind: &str) -> &str { self.kind(kind).map_or("", |k| &k.cls) }
    fn kind(&self, kind: &str) -> Option<&Kind> { self.classes.get(kind) }
    pub fn rolls<'a>(&'a self, kind: &str) -> Vec<Mod<'a>> { self.kind(kind).map(|k| self.list(&k.mods, |r, m| { (m.weight, m.tier, m.tiers) = (r[5], r[6], r[7]); m.guessed = r.get(8) == Some(&1) }).collect()).unwrap_or_default() }
    pub fn desecrated<'a>(&'a self, kind: &str) -> Vec<Mod<'a>> { self.kind(kind).map(|k| self.list(&k.desecrated, |r, m| (m.tier, m.tiers) = (r[5], r[6])).collect()).unwrap_or_default() }
    /// The desecrated mods only an Altered Collarbone brings.
    pub fn otherworldly<'a>(&'a self, kind: &str) -> Vec<Mod<'a>> { self.kind(kind).map(|k| self.list(&k.otherworldly, |r, m| (m.tier, m.tiers) = (r[5], r[6])).collect()).unwrap_or_default() }
    /// What a rune unlocks.
    pub fn unlocked<'a>(&'a self, kind: &str) -> Vec<Mod<'a>> {
        self.kind(kind).map(|k| self.list(&k.pools, |r, m| (m.weight, m.tier, m.tiers, m.pool) = (1, r[5], r[6], Some(self.word(r.get(7))))).collect()).unwrap_or_default()
    }
    /// Essences, and PoE 2's alloys; one that adds its mod on either side once.
    pub fn essences<'a>(&'a self, kind: &str) -> Vec<Essence<'a>> {
        let Some(k) = self.kind(kind) else { return vec![] };
        let mut out: Vec<Essence> = vec![];
        for (r, alloy) in k.essence.iter().map(|r| (r, false)).chain(k.alloy.iter().map(|r| (r, true))) {
            let e = Essence { name: self.word(r.get(4)), sides: vec![Side::of(r[0])], text: self.text(r.get(3)), alloy };
            match out.iter_mut().find(|o| (o.name, o.text, o.alloy) == (e.name, e.text, e.alloy) && !o.sides.contains(&e.sides[0])) {
                Some(had) => had.sides.push(e.sides[0]),
                None => out.push(e),
            }
        }
        out
    }
}

/// A line without its numbers: "+(76-95) to Armour" is "# to Armour".
pub fn template(text: &str) -> Cow<'_, str> { re!(r"\+?\(-?[0-9.]+--?[0-9.]+\)|[+-]?[0-9]+(?:\.[0-9]+)?").replace_all(text, "#") }
pub fn one_row(text: &str) -> String { text.replace('\n', " · ") }
/// "Body_Armours_str_dex" is "Body Armours".
pub fn kind_label(kind: &str) -> String { re!(r"(_(str|dex|int))+$").replace(kind, "").replace('_', " ") }
/// PoE 2's data says "Two Hand Axe" where PoE 1's says "Two-Handed Axe".
pub fn same_category(c: &str) -> Cow<'_, str> { re!(r"^(One|Two) Hand ").replace(c, "${1}-Handed ") }

/// "Item Class:" of a copy, for the data's category.
fn item_class(poe2: bool, category: &str) -> String {
    match (poe2, category) {
        (_, "Boots" | "Gloves") => category.into(),
        (_, "Staff") => "Staves".into(),
        (false, "Warstaff") => "Warstaves".into(),
        (true, "Warstaff") => "Quarterstaves".into(),
        (true, "Focus") => "Foci".into(),
        (true, "TrapTool") => "Traps".into(),
        (false, c) => format!("{}s", re!(r"^(One|Two)-Handed ").replace(c, "$1 Hand ")),
        (true, c) => format!("{c}s"),
    }
}
/// A class's kinds of gear, each with its lists of mods: "Boots" has six.
pub fn kinds_of(poe2: bool, class: &classes::Class, mods: &Mods) -> Vec<(String, Vec<String>)> {
    class.classes.iter().map(|c| {
        let name = item_class(poe2, &if poe2 { re!(r"^(One|Two)-Handed ").replace(c, "$1 Hand ") } else { (*c).into() });
        let k = name.replace(' ', "_");
        // PoE 2's jewels are named after their base ("Ruby").
        let jewel = poe2 && *c == "Jewel";
        let own = mods.classes.iter().filter(|(kind, m)| if jewel { m.cls == "Jewel" } else { is_kind(kind, &k) }).map(|m| m.0.clone()).collect();
        (name, own)
    }).filter(|g: &(String, Vec<String>)| !g.1.is_empty()).collect()
}
fn is_kind(kind: &str, class: &str) -> bool { kind.strip_prefix(class).is_some_and(|r| r.is_empty() || r.starts_with('_')) }
/// The list of mods a base has: "Helmets_str"; none when the data has no list for it.
pub fn kind_of_base(w: &World, mods: &Mods, b: &BaseType) -> Option<String> {
    let category = b.craftable.as_ref()?.category.as_str();
    if !w.poe2 {
        let a = b.armour.as_ref();
        let has = |v: fn(&woke_core::data::ArmourInfo) -> bool| a.is_some_and(v);
        return woke_price::actions::tiers::gear_kind(category, &b.ref_name, [has(|a| a.ar.is_some()), has(|a| a.ev.is_some()), has(|a| a.es.is_some()), has(|a| a.ward.is_some())]).filter(|k| mods.kind(k).is_some());
    }
    let name = &b.ref_name;
    let cls = match category {
        "Jewel" => return Some(name.replace(' ', "_")).filter(|k| mods.kind(k).is_some()),
        "Charm" => "UtilityFlask",
        "Flask" if name.ends_with("Mana Flask") => "ManaFlask",
        "Flask" => "LifeFlask",
        c => c,
    };
    let tags = b.tags.as_deref().unwrap_or_default();
    let own = || mods.classes.iter().filter(|c| c.1.cls == cls);
    own().find(|c| !c.1.tag.is_empty() && c.1.tag.split(',').all(|t| tags.iter().any(|x| x == t))).or_else(|| own().find(|c| c.1.tag.is_empty())).map(|c| c.0.clone())
}

/// Physical: least, most, ms an attack, crit in hundredths; then other damage by its kind.
type Weapon = (f64, f64, f64, f64, Option<HashMap<String, (f64, f64)>>);
#[derive(Default, Deserialize)]
#[serde(default)]
struct Facts1 { ph: Option<(f64, f64)>, at: Option<f64>, cr: Option<f64>, l: Option<f64> }
#[derive(Default, Deserialize)]
#[serde(default)]
struct Extra1 { im: Vec<String> }
struct Weapons(HashMap<String, Weapon>);
/// PoE 2's of every base: the item level it drops from, and its implicits.
#[derive(Default, Deserialize)]
#[serde(default)]
pub struct Facts { pub drops: HashMap<String, f64>, pub implicits: HashMap<String, Vec<String>> }
impl Facts {
    pub fn of(w: &World) -> std::sync::Arc<Facts> {
        w.kept(|w| {
            let mut all: Facts = w.json("poe2/base-drops.json");
            super::poe2::skills(w).give_bases(&mut all.implicits);
            all
        })
    }
}
#[derive(Default, Deserialize)]
#[serde(default)]
struct Facts2 { drops: HashMap<String, f64>, reqs: HashMap<String, Vec<f64>>, implicits: HashMap<String, Vec<String>>, #[serde(deserialize_with = "weapons")] weapons: Weapons }
impl Default for Weapons { fn default() -> Self { Weapons(HashMap::new()) } }
fn weapons<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Weapons, D::Error> {
    let all = HashMap::<String, Vec<serde_json::Value>>::deserialize(d)?;
    let n = |v: &[serde_json::Value], i: usize| v.get(i).and_then(|v| v.as_f64()).unwrap_or(0.);
    Ok(Weapons(all.into_iter().map(|(k, v)| (k, (n(&v, 0), n(&v, 1), n(&v, 2), n(&v, 3), v.get(4).and_then(|e| serde_json::from_value(e.clone()).ok())))).collect()))
}

pub struct Damage { pub physical: f64, pub other: f64, pub attacks: f64, pub crit: f64 }
/// A base with a list of mods.
pub struct Base { pub name: String, pub category: String, pub icon: String, /** The level it drops at; 0 when nobody knows. */ pub level: f64, pub weapon: Option<Damage>, pub implicits: Vec<String>, /** "AR 188 · EV 171". */ pub defences: String, rank: f64 }
/// By type, then by name.
pub struct Bases { pub list: Vec<Base>, worn_at: HashMap<String, f64> }
impl Bases {
    pub fn of(w: &World) -> std::sync::Arc<Bases> { w.kept(Bases::read) }
    fn read(w: &World) -> Bases {
        let mods = Mods::of(w);
        let (mut one, mut extra, mut two) = (HashMap::<String, Facts1>::new(), HashMap::<String, Extra1>::new(), Facts2::default());
        if w.poe2 { two = w.json("poe2/base-drops.json"); super::poe2::skills(w).give_bases(&mut two.implicits) } else { (one, extra) = (w.json("tips/bases.json"), w.json("tips/base-extras.json")) }
        let mut seen = std::collections::HashSet::new();
        let mut list = vec![];
        for b in w.data.items("\"craftable\"", &[]) {
            let Some(c) = b.craftable.as_ref().filter(|c| c.unique_only != Some(true) && b.namespace == woke_core::data::Namespace::Item) else { continue };
            // Those of PoE 2's runes only come as uniques.
            if seen.contains(&b.ref_name) || (w.poe2 && re!(r"^Rune(?:forged|mastered) ").is_match(&b.ref_name)) { continue }
            let category = c.category.as_str();
            // Jewels have a list per base; Timeless and the like have none.
            let known = if category.ends_with("Jewel") { let k = if w.poe2 { Some(b.ref_name.replace(' ', "_")) } else { woke_price::actions::tiers::gear_kind(category, &b.ref_name, [false; 4]) }; k.is_some_and(|k| mods.kind(&k).is_some()) }
                else { let k = item_class(w.poe2, category).replace(' ', "_"); mods.kinds().any(|x| is_kind(x, &k)) };
            if !known { continue }
            seen.insert(b.ref_name.clone());
            let (level, weapon, implicits) = if w.poe2 { (two.drops.get(&b.ref_name).copied(), two.weapons.0.remove(&b.ref_name), two.implicits.remove(&b.ref_name)) }
                else {
                    let f = one.get(&b.ref_name);
                    (f.and_then(|f| f.l), f.and_then(|f| { let p = f.ph.unwrap_or_default(); Some((p.0, p.1, f.at.filter(|a| *a != 0.)?, f.cr.unwrap_or(0.), None)) }), extra.remove(&b.ref_name).map(|e| e.im))
                };
            let round = |x: f64, by: f64| (x * by + 0.5).floor() / by;
            let weapon = weapon.filter(|w| w.2 > 0.).map(|(lo, hi, ms, crit, other)| {
                let attacks = (100000. / ms + 0.5).floor() / 100.;
                let dps = |lo: f64, hi: f64| round((lo + hi) / 2. * attacks, 10.);
                Damage { physical: dps(lo, hi), other: round(other.iter().flatten().map(|e| dps(e.1.0, e.1.1)).sum(), 10.), attacks, crit: crit / 100. }
            });
            let a = b.armour.clone().unwrap_or_default();
            let defences: Vec<(&str, f64)> = [("AR", a.ar), ("EV", a.ev), ("ES", a.es), ("Ward", a.ward)].into_iter().filter_map(|(n, v)| Some((n, v?[1]))).collect();
            list.push(Base {
                rank: weapon.as_ref().map_or_else(|| defences.iter().map(|d| d.1).sum(), |w| w.physical),
                defences: defences.iter().map(|(n, v)| format!("{n} {}", woke_net::js::num(*v))).collect::<Vec<_>>().join(" · "),
                name: b.ref_name, category: category.into(), icon: b.icon, level: level.unwrap_or(0.), weapon, implicits: implicits.unwrap_or_default(),
            });
        }
        list.sort_by(|a, b| locale_cmp(&a.category, &b.category).then_with(|| locale_cmp(&a.name, &b.name)));
        // PoE 2's lists say what a character needs to wear it.
        let worn_at = if w.poe2 { two.reqs.into_iter().filter_map(|(n, r)| Some((n, *r.first()?))).collect() } else { one.into_iter().filter_map(|(n, f)| Some((n, f.l?))).collect() };
        Bases { list, worn_at }
    }
    /// The level a base can be worn at.
    pub fn worn_at(&self, name: &str) -> Option<f64> { self.worn_at.get(name).copied() }
    /// A class's, the highest level first.
    pub fn of_class(&self, class: &classes::Class) -> Vec<&Base> {
        let mut out: Vec<&Base> = self.list.iter().filter(|b| class.has(&same_category(&b.category))).collect();
        out.sort_by(|a, b| b.level.total_cmp(&a.level).then_with(|| b.rank.total_cmp(&a.rank)).then_with(|| locale_cmp(&a.name, &b.name)));
        out
    }
}
impl Base {
    /// "107 dps · 1.55 aps · 5.00% crit", or its defences.
    pub fn line(&self) -> String {
        use woke_net::js::{num, to_fixed};
        self.weapon.as_ref().map_or_else(|| self.defences.clone(), |w| {
            let other = if w.other != 0. { format!(" + {} ele", num(fixed(w.other, 1))) } else { String::new() };
            format!("{} dps{other} · {} aps · {}% crit", num(w.physical), to_fixed(w.attacks, 2), to_fixed(w.crit, 2))
        })
    }
}

/// The first of a key keeps its place, the last its words.
pub fn once<T, K: std::hash::Hash + Eq>(list: impl IntoIterator<Item = T>, key: impl Fn(&T) -> K) -> Vec<T> {
    let (mut at, mut out) = (HashMap::new(), vec![]);
    for x in list {
        match at.entry(key(&x)) {
            std::collections::hash_map::Entry::Occupied(o) => out[*o.get()] = x,
            std::collections::hash_map::Entry::Vacant(v) => { v.insert(out.len()); out.push(x) }
        }
    }
    out
}
