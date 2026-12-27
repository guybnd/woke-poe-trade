//! The seeds' trade search, cheapest first, and which seed each listing is (timeless/query.ts).
use super::engine::Jewel;
use crate::megalo::price_filter;
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

/// A search takes about 35 filters, and each seed needs one for each conqueror.
pub fn per_search(conquerors: usize) -> usize { (30 / conquerors.max(1)).max(1) }
/// `conquerors`: their trade ids, one, or all three when any will do.
pub fn query(jewel: Jewel, conquerors: &[String], seeds: &[u32], max_div: Option<f64>) -> Value {
    let filters: Vec<Value> = seeds.iter().flat_map(|s| conquerors.iter().map(move |c| json!({ "id": format!("explicit.pseudo_timeless_jewel_{c}"), "value": { "min": s, "max": s }, "disabled": false }))).collect();
    let mut q = json!({ "name": jewel.rule().item, "type": jewel.rule().base, "stats": [{ "type": "count", "value": { "min": 1 }, "filters": filters }] });
    if let Some(p) = price_filter(max_div) { q["filters"] = json!({ "trade_filters": p }) }
    q
}
/// The number in a jewel's first line ("Commanded leadership over 15191 warriors under Kaom").
pub fn read_seed<S: AsRef<str>>(lines: &[S], jewel: Jewel) -> Option<u32> {
    static LINK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[(?:[^\]|]*\|)?([^\]]*)\]").expect("a fixed pattern"));
    static NUMBER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?-u:\b)([0-9]{3,6})(?-u:\b)").expect("a fixed pattern"));
    let r = jewel.rule();
    lines.iter().filter_map(|l| NUMBER.captures(&LINK.replace_all(l.as_ref(), "$1"))?[1].parse::<u32>().ok()).find(|n| (r.min..=r.max).contains(n) && n % r.step == 0)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Listed { pub amount: f64, pub currency: String }
#[derive(Clone, Debug, PartialEq)]
pub enum Price { Busy, None, /** For sale, but dearer than every listing read, the dearest of which this is. */ Dear(Option<Listed>), Listed(Listed), Failed(String) }
/// `all`: there were no more listings than these.
pub fn prices(seeds: &[u32], read: &[(Option<u32>, Listed)], all: bool) -> Vec<(u32, Price)> {
    seeds.iter().map(|s| (*s, match read.iter().find(|r| r.0 == Some(*s)) { Some(r) => Price::Listed(r.1.clone()), None if all => Price::None, None => Price::Dear(read.last().map(|r| r.1.clone())) })).collect()
}
