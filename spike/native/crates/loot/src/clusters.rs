//! Cluster jewel prices by enchantment (cluster-prices.ts, jewel-classes.ts).

use crate::doc::Cond;
use crate::tables::{ClusterRow, conds, get};
use crate::{Str, cond, js, tables_gen as t};
use serde::Deserialize;

/// One line of poe.ninja's cluster jewel page.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", default)]
#[derive(Default)]
pub struct NinjaLine {
    pub name: String,
    pub base_type: String,
    pub variant: Option<String>,
    pub level_required: Option<f64>,
    pub chaos_value: Option<f64>,
    pub listing_count: Option<f64>,
}
#[derive(Debug, Clone)]
pub struct ClusterPrice {
    pub size: Str,
    pub passives: f64,
    pub ilvl: f64,
    pub node: Str,
    pub chaos: f64,
    pub listings: f64,
}

pub fn read(lines: &[NinjaLine]) -> Vec<ClusterPrice> {
    lines
        .iter()
        .filter_map(|l| {
            let size = l.base_type.strip_suffix(" Cluster Jewel").filter(|s| matches!(*s, "Small" | "Medium" | "Large"))?;
            let v = l.variant.as_deref()?;
            let passives = v.strip_suffix(" passives").or_else(|| v.strip_suffix(" passive")).filter(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())).map(js::number).filter(|n| *n > 0.0)?;
            let (chaos, ilvl) = (l.chaos_value?, l.level_required?);
            let node = get(t::NODE_OF_TEXT, &format!("{size}|{}", l.name))?.clone();
            Some(ClusterPrice { size: Str::from(size), passives, ilvl, node, chaos, listings: l.listing_count.unwrap_or(0.0) })
        })
        .collect()
}

fn within(row: &ClusterRow, l: &ClusterPrice) -> bool {
    l.size == row.size && l.listings >= 5.0 && l.chaos > 0.0 && l.passives >= row.passives.0 && l.passives <= row.passives.1 && l.ilvl >= row.ilvl.0 && l.ilvl <= row.ilvl.1
}
/// What the cheapest jewel of a band sells for.
pub fn floor(row: &ClusterRow, lines: &[ClusterPrice]) -> Option<f64> {
    lines.iter().filter(|l| within(row, l)).map(|l| l.chaos).reduce(|a, b| if b < a { b } else { a })
}

pub struct EnchantRow {
    pub row: &'static ClusterRow,
    pub name: Str,
    pub chaos: f64,
    pub conds: Vec<Cond>,
}
/// Enchantments worth well over their band's floor, dearest first.
pub fn enchant_rows(lines: &[ClusterPrice]) -> Vec<EnchantRow> {
    let best = |row: &ClusterRow| {
        let mut m: Vec<(&Str, f64)> = vec![];
        for l in lines.iter().filter(|l| within(row, l)) {
            match m.iter_mut().find(|x| x.0 == &l.node) {
                Some(x) => x.1 = x.1.max(l.chaos),
                None => m.push((&l.node, l.chaos)),
            }
        }
        m
    };
    let mut out = vec![];
    for row in t::CLUSTER_ROWS {
        let Some(floor) = floor(row, lines) else { continue };
        let low = row.ilvl.0 < 84.0;
        let twins = t::CLUSTER_ROWS.iter().filter(|x| low && x.size == row.size && x.ilvl.0 >= 84.0 && x.passives.0 <= row.passives.1 && x.passives.1 >= row.passives.0);
        let top: Vec<_> = twins.map(best).collect();
        for (node, raw) in best(row) {
            let mut chaos = raw;
            if low {
                // A low jewel never sells for more than the same one at 84.
                let cap = top.iter().filter_map(|m| m.iter().find(|x| x.0 == node)).map(|x| x.1).reduce(f64::max);
                let Some(cap) = cap else { continue };
                chaos = raw.min(cap);
            }
            if chaos < (floor * 3.0).max(5.0) {
                continue;
            }
            // `Large Cluster Jewel, 12 passives...` with the enchantment after the size.
            let (base, rest) = row.name.split_once(", ").unwrap();
            let mut c = conds(row.conds);
            c.push(cond!("EnchantmentPassiveNode", "==", node));
            out.push(EnchantRow { row, name: Str::from(format!("{base}, {node}, {rest}")), chaos, conds: c });
        }
    }
    out.sort_by(|a, b| b.chaos.total_cmp(&a.chaos).then_with(|| js::locale_cmp(&a.name, &b.name)));
    out
}
