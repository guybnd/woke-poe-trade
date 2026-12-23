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
    shaken(&[1.0])
}
/// `shake`: what each price is multiplied by, over and over, in the list's order.
pub fn shaken(shake: &[f64]) -> Set {
    let c: Corpus = serde_json::from_str(&std::fs::read_to_string(native().join("../../testing/fixtures/drops/poe1-prices.json")).unwrap()).unwrap();
    let items = c.items.into_iter().enumerate().map(|(i, (kind, name, variant, chaos, gaps))| Price { kind, name, variant, chaos: chaos * shake[i % shake.len()], gaps: Some(gaps), ..Price::default() }).collect();
    Set { items, clusters: woke_loot::clusters::read(&c.clusters), two: day1_2(shake) }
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
/// A league's first hours: a few live prices, last league's for the rest.
pub fn day1() -> Set {
    #[derive(Deserialize)]
    struct Table {
        items: Vec<(Str, Str, Str, f64)>,
    }
    let t: Table = woke_loot::ranks::json(&renderer().join("src/web/woke/loot-filter/day1-prices.json")).unwrap();
    let table: Vec<Price> = t.items.into_iter().map(|(kind, name, variant, chaos)| Price { kind, name, variant, chaos, ..Price::default() }).collect();
    let some: Vec<Price> = live().items.into_iter().enumerate().filter(|(i, p)| p.kind == "Currency" && i % 3 == 0).map(|x| x.1).collect();
    Set { items: woke_loot::economy::with_day1(&some, &table), clusters: vec![], two: Prices2::default() }
}
fn day1_2(shake: &[f64]) -> Prices2 {
    let d: Day1 = woke_loot::ranks::json(&renderer().join("public/data/poe2/day1-prices.json")).unwrap();
    let item: HashMap<Str, f64> = d.items.iter().filter(|r| r.2.is_empty()).enumerate().map(|(i, r)| (r.1.clone(), r.3 * shake[i % shake.len()] * d.divine_chaos)).collect();
    let unique = item.iter().map(|(k, v)| (k.clone(), vec![(Str::new(), *v)])).collect();
    Prices2 { item, unique }
}
/// A divine's price in chaos in PoE 2's table.
pub fn divine2() -> f64 {
    woke_loot::ranks::json::<Day1>(&renderer().join("public/data/poe2/day1-prices.json")).unwrap().divine_chaos
}
