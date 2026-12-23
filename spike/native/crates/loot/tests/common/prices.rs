//! The price sets goldens are taken with (goldens/loot/prices.ts).
use super::*;
use std::collections::HashMap;
use woke_loot::Str;
use woke_loot::clusters::{ClusterPrice, NinjaLine};
use woke_loot::economy::{Price, Prices2};

#[derive(Deserialize)]
struct Corpus {
    items: Vec<(Str, Str, Str, f64, f64)>,
    clusters: Vec<NinjaLine>,
}
pub struct Set {
    pub items: Vec<Price>,
    pub clusters: Vec<ClusterPrice>,
    pub two: Prices2,
}
pub fn live() -> Set {
    let c: Corpus = serde_json::from_str(&std::fs::read_to_string(native().join("../../testing/fixtures/drops/poe1-prices.json")).unwrap()).unwrap();
    let items = c.items.into_iter().map(|(kind, name, variant, chaos, gaps)| Price { kind, name, variant, chaos, gaps: Some(gaps), ..Price::default() }).collect();
    Set { items, clusters: woke_loot::clusters::read(&c.clusters), two: day1_2() }
}
pub fn none() -> Set {
    Set { items: vec![], clusters: vec![], two: Prices2::default() }
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Day1 {
    divine_chaos: f64,
    items: Vec<(Str, Str, Str, f64, f64)>,
}
fn day1_2() -> Prices2 {
    let d: Day1 = woke_loot::ranks::json(&renderer().join("public/data/poe2/day1-prices.json")).unwrap();
    let item: HashMap<Str, f64> = d.items.iter().filter(|r| r.2.is_empty()).map(|r| (r.1.clone(), r.3 * d.divine_chaos)).collect();
    let unique = item.iter().map(|(k, v)| (k.clone(), vec![(Str::new(), *v)])).collect();
    Prices2 { item, unique }
}
