//! The filter's prices from a poe.ninja download (market/parse.ts, prices.ts).

use crate::Str;
use crate::clusters::{self, ClusterPrice, NinjaLine};
use crate::compose::Snapshot;
use crate::economy::{Price, Prices2, with_day1};
use serde::Deserialize;
use std::collections::HashMap;
use woke_net::prices::book::PriceBook;

/// poe.ninja's cluster jewel page.
pub fn cluster_page(json: &str) -> serde_json::Result<Vec<ClusterPrice>> {
    #[derive(Deserialize)]
    struct Page {
        #[serde(default)]
        lines: Vec<NinjaLine>,
    }
    Ok(clusters::read(&serde_json::from_str::<Page>(json)?.lines))
}

/// PoE 1. `day1`: last league's first prices, for what has none yet (empty: leave them out).
pub fn snapshot(book: &PriceBook, clusters: Vec<ClusterPrice>, day1: &[Price]) -> Snapshot {
    let mut items = vec![];
    for (r, chaos) in book.list().counted() {
        items.push(Price {
            kind: Str::from(&*r.kind),
            name: Str::from(&*r.name),
            variant: Str::from(&*r.variant),
            chaos,
            d1: r.d1,
            d7: r.d7,
            gaps: Some(r.gaps as f64),
            day1: false,
        });
    }
    let divine = items.iter().find(|i| i.kind == "Currency" && i.name == "Divine Orb" && i.variant.is_empty()).map(|i| i.chaos).filter(|c| *c >= 1.0);
    if !day1.is_empty() {
        items = with_day1(&items, day1);
    }
    items.shrink_to_fit();
    Snapshot { league: Some(Str::from(book.league.as_str())), divine, items, clusters, ..Snapshot::default() }
}

/// PoE 2: every price, and apart from them those the safety net trusts (no
/// stand-ins of a league's first days; a relic's when there is no other).
pub fn snapshot2(book: &PriceBook) -> Snapshot {
    let (two, all) = read2(book, false);
    let net2 = if all { None } else { Some(read2(book, true).0) };
    Snapshot { league: Some(Str::from(book.league.as_str())), divine: book.divine, two, net2, ..Snapshot::default() }
}
/// The prices, and whether the net trusts every one.
fn read2(book: &PriceBook, net: bool) -> (Prices2, bool) {
    let mut item: HashMap<Str, f64> = HashMap::new();
    let mut unique: HashMap<Str, Vec<(Str, f64)>> = HashMap::new();
    let mut all = true;
    for b in book.blocks.iter().filter(|b| b.ns == "ITEM" || b.ns == "UNIQUE") {
        for r in book.rows(b) {
            all &= r.est.is_none() && r.variant.as_deref() != Some("Relic");
            // The first row found answers, so a stand-in found first hides a live one.
            let chaos = if net && r.est.is_some() { 0.0 } else { r.chaos };
            let name = Str::from(r.name.as_str());
            if b.ns == "UNIQUE" {
                let list = unique.entry(name).or_default();
                let base = r.variant.as_deref().map(Str::from).unwrap_or_default();
                if !list.iter().any(|x| x.0 == base) {
                    list.push((base, chaos));
                }
            } else if r.variant.is_none() {
                item.entry(name).or_insert(chaos);
            }
        }
    }
    if net {
        for list in unique.values_mut().filter(|l| !l.iter().any(|x| x.0.is_empty())) {
            if let Some(c) = list.iter().find(|x| x.0 == "Relic").map(|x| x.1) {
                list.push((Str::new(), c));
            }
        }
    }
    (Prices2 { item, unique }, all)
}
