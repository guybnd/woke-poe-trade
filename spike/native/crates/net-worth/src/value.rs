//! What a stash is worth: one row for the same thing in any tab, and what each
//! tab holds. Both in one go; today's app counts it twice. Ported from
//! net-worth/valuation.ts (valueStash) and ledger.ts (valueByTab).
use crate::away::{Away, Weigh};
use crate::guard::{Guard, Why, count};
use crate::item::Item;
use crate::prefs::{Prefs, named};
use crate::price::{Category, Days, Prices};
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::sync::Arc;
use woke_net::related::locale_cmp;

/// A tab as the stash reader saves it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Tab {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub colour: Option<String>,
    /// None: never read.
    pub read_at: Option<i64>,
    pub items: Vec<Item>,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Stash { pub league: String, pub account: String, /** Tabs the reader can't read. */ pub skipped: Option<f64>, pub tabs: Away<Tab> }
impl Weigh for Tab { fn weigh(&self) -> usize { self.items.len() } }
impl Weigh for Line {}
impl Stash { pub fn items(&self) -> Vec<&Item> { self.tabs.iter().flat_map(|t| &t.items).collect() } }

/// Shown dimmed, outside every sum.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Off { Unpriced, Ignored }

/// One thing you hold.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub key: Arc<str>,
    pub name: Arc<str>,
    pub icon: Arc<str>,
    pub category: Category,
    pub count: f64,
    pub unit: f64,
    pub chaos: f64,
    /// Where it is: places in the stash's list of tabs.
    pub tabs: Vec<u32>,
    pub frame: i64,
    /// The name its tooltip and menu go by.
    pub tip: Arc<str>,
    pub variant: Option<String>,
    pub graph: Option<Days>,
    /// At your own price; `ninja` has poe.ninja's.
    pub mine: bool,
    pub ninja: Option<f64>,
    pub off: Option<Off>,
    /// `unit` isn't poe.ninja's price, since when and why.
    pub held: Option<(i64, Why)>,
    /// poe.ninja's last price that could be trusted.
    pub solid: Option<f64>,
    /// When a hold that ran out began.
    pub released: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Moved { pub from: String, pub to: String, pub count: f64 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Worth {
    pub chaos: f64,
    pub by_category: [f64; 5],
    /// Dearest first.
    pub lines: Away<Line>,
    /// How many items have none (rares, what poe.ninja doesn't list).
    pub unpriced: usize,
    pub unpriced_lines: Away<Line>,
    pub ignored_lines: Away<Line>,
    /// Unidentified uniques, from the key older reads had them by.
    pub moved: Vec<Moved>,
    /// What each tab holds, in the stash's order.
    pub tabs: Vec<f64>,
}

pub fn worth(stash: &Stash, prices: &mut Prices, prefs: &Prefs, guard: Guard, poe2: bool) -> Worth {
    let mut by: [IndexMap<Arc<str>, Line>; 3] = Default::default();
    let mut moved: IndexMap<(String, String), f64> = IndexMap::new();
    let mut out = Worth { tabs: vec![0.; stash.tabs.len()], ..Worth::default() };
    for (at, tab) in stash.tabs.iter().enumerate() {
        for raw in &tab.items {
            let own = named(raw, prices.uniques);
            let i = own.as_ref().unwrap_or(raw);
            let key = i.key(poe2);
            if own.is_some() { *moved.entry((raw.key(poe2), key.clone())).or_default() += raw.stack }
            let ignored = prefs.ignored.contains(&key);
            let p = count(i, &key, prices, prefs, guard, ignored);
            if p.is_none() && !ignored { out.unpriced += 1 }
            let chaos = p.as_ref().map_or(0., |p| p.chaos);
            if !ignored && chaos > 0. { out.tabs[at] += chaos * i.stack }
            let into = &mut by[if ignored { 2 } else if p.is_some() { 0 } else { 1 }];
            let line = match into.get_mut(key.as_str()) {
                Some(l) => l,
                None => {
                    let key: Arc<str> = key.into();
                    let solid = if p.as_ref().is_some_and(|p| p.solid) { Some(chaos) } else { guard.before.and_then(|b| b.0.get(&*key)).and_then(|w| w.solid) };
                    let v = p.as_ref().and_then(|p| p.variant.clone());
                    let l = Line {
                        key: key.clone(), name: i.label(poe2).into(), icon: i.icon.as_str().into(), category: p.as_ref().map_or(Category::of_frame(i.frame), |p| p.category), count: 0., unit: chaos, chaos: 0., tabs: vec![],
                        frame: i.frame, tip: i.known_as().into(), variant: if i.frame == 4 { v.or_else(|| Some(i.gem_variant(false))) } else { v }, graph: p.as_ref().and_then(|p| p.graph.clone()),
                        mine: p.as_ref().is_some_and(|p| p.mine), ninja: p.as_ref().and_then(|p| p.ninja), off: if ignored { Some(Off::Ignored) } else if p.is_some() { None } else { Some(Off::Unpriced) },
                        held: p.as_ref().and_then(|p| p.held), solid: solid.filter(|s| *s > 0.), released: p.as_ref().and_then(|p| p.released),
                    };
                    into.entry(key).or_insert(l)
                }
            };
            if line.tabs.last() != Some(&(at as u32)) { line.tabs.push(at as u32) }
            line.count += i.stack;
            line.chaos += chaos * i.stack;
        }
    }
    for l in by[0].values() {
        out.by_category[l.category as usize] += l.chaos;
        out.chaos += l.chaos;
    }
    let [lines, unpriced, ignored] = by.map(|m| { let mut l: Vec<Line> = m.into_values().collect(); l.sort_by(dearest); l });
    (out.lines, out.unpriced_lines, out.ignored_lines) = (lines.into(), unpriced.into(), ignored.into());
    out.moved = moved.into_iter().map(|((from, to), count)| Moved { from, to, count }).collect();
    out
}
/// Dearest first, then by name.
pub fn dearest(a: &Line, b: &Line) -> Ordering { b.chaos.partial_cmp(&a.chaos).unwrap_or(Ordering::Equal).then_with(|| locale_cmp(&a.name, &b.name)) }
