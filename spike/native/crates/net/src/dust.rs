//! Disenchanting uniques for Thaumaturgic Dust at Kingsmarch (PoE 1): which
//! give any, how much, and what buying one costs in gold (disenchant/calc.ts, data.ts).
use crate::js;
use serde::Deserialize;
use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;

/// Kingsmarch won't take these, and the legacy ones cost what collectors pay.
const NOT_TAKEN: [&str; 7] = ["Curio of Consumption", "Curio of Absorption", "Curio of Potential", "Curio of Decay", "Deshret's Vise", "Titucus Span", "Hellbringer"];
/// Mirrored or always corrupted: no quality can be added.
const NO_QUALITY: [&str; 17] = [
    "Kalandra's Touch", "Skin of the Lords", "String of Servitude", "Blood of Corruption", "Night's Hold", "Ixchel's Temptation", "Blightwell", "Rigwald's Curse", "Star of Wraeclast", "Angler's Plait", "The Utmost",
    "Natural Hierarchy", "Eyes of the Greatwolf", "Glimpse of Chaos", "Leadership's Price", "Malachai's Vision", "Shadowstitch",
];

/// The dust number of a unique, when Kingsmarch takes it.
pub fn taken(name: &str, value: Option<f64>) -> Option<f64> {
    let piece = ["First", "Second", "Third", "Fourth"].iter().any(|k| name.strip_prefix(k).is_some_and(|r| r.starts_with(" Piece of ")));
    value.filter(|d| *d > 0. && !piece && !NOT_TAKEN.contains(&name))
}
/// The dust of one by its number, at an item level and a quality.
pub fn dust(number: f64, level: f64, quality: f64) -> f64 {
    let level = level.clamp(46., 84.);
    let to68 = level.min(68.) - 46.;
    let sum = 50. + 2. * to68 + (3. * to68 / 11.).floor() + 25. * (level.max(68.) - 68.);
    (number * 5. * sum * ((100. + quality * 2.) / 100.)).floor()
}
/// Gold the trade site takes for one, at no quality as most are listed.
pub fn gold(number: f64) -> f64 { (2000. * (js::round((number.powf(0.45) + f64::EPSILON) * 100.) / 100.)).floor() }

#[derive(Clone, Debug, PartialEq)]
pub struct Unique {
    pub name: Arc<str>,
    pub base: Arc<str>,
    pub number: f64,
    pub jewellery: bool,
    pub no_quality: bool,
    /// How much room it takes.
    pub cells: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Raw<'a> {
    #[serde(borrow)]
    ref_name: Cow<'a, str>,
    #[serde(borrow, default)]
    namespace: Cow<'a, str>,
    #[serde(borrow, default)]
    unique: Option<Of<'a>>,
    #[serde(borrow, default)]
    craftable: Option<Craft<'a>>,
    w: Option<u32>,
    h: Option<u32>,
    #[serde(default)]
    gone: bool,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Of<'a> { #[serde(borrow, default)] base: Cow<'a, str>, disenchant_value: Option<f64> }
#[derive(Deserialize)]
struct Craft<'a> { #[serde(borrow, default)] category: Option<Cow<'a, str>> }

/// Every unique that gives dust, in the item data's order. `public`: as `GameData::load` takes it.
pub fn uniques(public: &Path) -> std::io::Result<Vec<Unique>> {
    let text = std::fs::read_to_string(public.join("data/en/items.ndjson"))?;
    let read = |l| serde_json::from_str::<Raw>(l);
    let mut found = vec![];
    for l in text.lines().filter(|l| l.contains(r#""disenchantValue""#)) {
        let Ok(r) = read(l) else { continue };
        if r.namespace != "UNIQUE" || r.gone { continue }
        let Some(u) = r.unique else { continue };
        if let Some(d) = taken(&r.ref_name, u.disenchant_value) { found.push((r.ref_name, u.base, d)) }
    }
    let wanted: HashSet<&str> = found.iter().map(|u| &*u.1).collect();
    // The first of its name is the one.
    let mut bases: HashMap<&str, (bool, bool, u32)> = HashMap::new();
    for l in text.lines().filter(|l| l.contains(r#""namespace":"ITEM""#)) {
        let Ok(r) = read(l) else { continue };
        let Some(name) = wanted.get(&*r.ref_name) else { continue };
        let kind = r.craftable.and_then(|c| c.category);
        let kind = kind.as_deref().unwrap_or("");
        bases.entry(name).or_insert((matches!(kind, "Amulet" | "Ring" | "Belt"), kind == "Quiver", (r.w.unwrap_or(1) * r.h.unwrap_or(1)).max(1)));
    }
    Ok(found.iter().map(|(name, base, number)| {
        let (jewellery, quiver, cells) = bases.get(&**base).copied().unwrap_or((false, false, 1));
        Unique { name: (&**name).into(), base: (&**base).into(), number: *number, jewellery, no_quality: quiver || NO_QUALITY.contains(&&**name), cells }
    }).collect())
}
