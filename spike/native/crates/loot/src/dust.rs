//! Uniques worth disenchanting, by base (disenchant/calc.ts, disenchant/data.ts).
//! Read only when that preset is on.

use crate::economy::Price;
use crate::presets::DUST_ILVL;
use crate::{Str, js};
use indexmap::IndexMap;
use serde::Deserialize;
use std::borrow::Cow;
use std::collections::HashMap;
use std::path::Path;

pub struct Table {
    /// Name, base, the game's dust number.
    uniques: Vec<(Str, Str, f64)>,
    /// Bases with a unique that gives no dust.
    without: Vec<Str>,
}
const GONE: [&str; 7] = ["Curio of Consumption", "Curio of Absorption", "Curio of Potential", "Curio of Decay", "Deshret's Vise", "Titucus Span", "Hellbringer"];

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Raw<'a> {
    #[serde(borrow)]
    ref_name: Cow<'a, str>,
    #[serde(borrow)]
    unique: Option<Unique<'a>>,
    #[serde(default)]
    gone: bool,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Unique<'a> {
    #[serde(borrow, default)]
    base: Cow<'a, str>,
    disenchant_value: Option<f64>,
}
impl Table {
    /// `public`: the app's public folder.
    pub fn load(public: &Path) -> std::io::Result<Table> {
        let text = std::fs::read_to_string(public.join("data/en/items.ndjson"))?;
        let mut t = Table { uniques: vec![], without: vec![] };
        for line in text.lines().filter(|l| l.contains(r#""namespace":"UNIQUE""#)) {
            let r: Raw = serde_json::from_str(line).map_err(std::io::Error::other)?;
            let Some(u) = r.unique.filter(|_| !r.gone) else { continue };
            let n = &*r.ref_name;
            let piece = ["First", "Second", "Third", "Fourth"].iter().any(|k| n.strip_prefix(k).is_some_and(|r| r.starts_with(" Piece of ")));
            match u.disenchant_value.filter(|d| *d > 0.0 && !piece && !GONE.contains(&n)) {
                Some(d) => t.uniques.push((Str::from(n), Str::from(&*u.base), d)),
                None if !n.starts_with("Replica ") => t.without.push(Str::from(&*u.base)),
                None => {}
            }
        }
        Ok(t)
    }
    /// Bases where every unique gives `line` dust or more for each chaos.
    pub fn bases(&self, items: &[Price], line: f64) -> Vec<Str> {
        let mut cheapest: HashMap<Str, &Price> = HashMap::new();
        for p in items.iter().filter(|p| !p.day1 && priced(p)) {
            let at = cheapest.entry(p.name.clone()).or_insert(p);
            if p.chaos < at.chaos {
                *at = p;
            }
        }
        let mut by_base: IndexMap<&Str, bool> = self.without.iter().map(|b| (b, false)).collect();
        for (name, base, dust) in &self.uniques {
            let ok = cheapest.get(name).is_some_and(|p| !p.thin() && dust_at(*dust, DUST_ILVL as f64) / p.chaos >= line);
            *by_base.entry(base).or_insert(true) &= ok;
        }
        let mut out: Vec<Str> = by_base.into_iter().filter(|x| x.1).map(|x| x.0.clone()).collect();
        js::sort_locale(&mut out);
        out
    }
}
/// A unique's dust at an item level, with no quality or influence.
pub fn dust_at(base: f64, ilvl: f64) -> f64 {
    let ilvl = ilvl.clamp(46.0, 84.0);
    let to68 = ilvl.min(68.0) - 46.0;
    let sum = 50.0 + 2.0 * to68 + (3.0 * to68 / 11.0).floor() + 25.0 * (ilvl.max(68.0) - 68.0);
    (base * 5.0 * sum).floor()
}
/// A plain unique's price: no 5- or 6-link, relic or Foulborn copy.
fn priced(p: &Price) -> bool {
    let linked = ["5L", "6L"].iter().any(|k| p.variant.strip_suffix(k).is_some_and(|r| r.is_empty() || r.ends_with(", ")));
    matches!(p.kind.as_str(), "UniqueWeapon" | "UniqueArmour" | "UniqueAccessory") && !linked && p.variant != "Relic" && p.chaos > 0.0 && !p.name.starts_with("Foulborn ")
}
