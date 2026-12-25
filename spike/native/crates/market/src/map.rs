//! The Map tab: the market as tiles, each as big as what is traded of it in a
//! day, or as what is listed of a unique, coloured by its move of 24 hours.
use crate::browse::{Known, day_change, label};
use crate::pages::{Reply, plain_unique, special_copy};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;
use woke_net::prices::book::PriceBook;
use woke_net::prices::overview::Of;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum View { /** What trades on the exchange. */ #[default] Traded, /** poe.ninja has no trades of uniques: what is listed. */ Uniques }
impl View {
    pub fn id(self) -> &'static str { match self { View::Traded => "traded", View::Uniques => "uniques" } }
    pub fn of(id: &str) -> View { if id == "uniques" { View::Uniques } else { View::Traded } }
    pub fn page(self) -> Of { match self { View::Traded => Of::Exchange, View::Uniques => Of::Stash } }
    fn takes(self, kind: &str) -> bool { kind.starts_with("Unique") == (self == View::Uniques) }
    /// PoE 1's categories to ask for. A league since 3.30 has no scarabs.
    fn kinds(self, league: &str) -> Vec<&'static str> {
        match self {
            View::Uniques => vec!["UniqueWeapon", "UniqueArmour", "UniqueAccessory", "UniqueFlask", "UniqueJewel", "UniqueMap", "UniqueTincture"],
            View::Traded => {
                let mut l = vec!["Currency", "Fragment", "Thread", "Astrolabe", "Essence", "Fossil", "Resonator", "Oil", "DeliriumOrb", "Omen", "DivinationCard", "Tattoo", "Runegraft", "AllflameEmber", "Artifact"];
                if matches!(league, "Standard" | "Hardcore") { l.push("Scarab") }
                l
            }
        }
    }
}

// ---- PoE 1's sizes ----

const FULL_MS: f64 = 20. * 60_000.;
const AGAIN_MS: f64 = 2. * 60_000.;
/// A category that failed so often isn't asked for until Retry.
const FAILS: u32 = 2;

/// In chaos, by category and name.
type Amounts = Vec<(&'static str, Vec<(String, f64)>)>;
/// A reading of poe.ninja's pages, one category after the other. PoE 2's prices have the sizes with them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sizes {
    view: View,
    amounts: Amounts,
    /// Still to be asked for in this reading.
    left: Vec<&'static str>,
    /// Didn't load, and are asked for again.
    pub failed: Vec<&'static str>,
    /// Failed too often.
    pub dropped: Vec<&'static str>,
    fails: HashMap<&'static str, u32>,
    /// poe.ninja asked to slow down.
    pub limited: bool,
    /// When all of it was read, in ms.
    at: f64,
    /// From when asking again is worth it.
    pub again: f64,
}
impl Sizes {
    pub fn begin(view: View, league: &str, now: f64) -> Sizes {
        let mut left = view.kinds(league);
        left.reverse();
        Sizes { view, left, at: now, ..Sizes::default() }
    }
    pub fn view(&self) -> View { self.view }
    /// The reading that is due after this one, if any. `retry`: the player's click, never inside a pause.
    pub fn next(&self, league: &str, now: f64, retry: bool) -> Option<Sizes> {
        if now < self.again && (self.limited || !retry) { return None }
        if retry || self.failed.is_empty() || now - self.at >= FULL_MS { return Some(Sizes::begin(self.view, league, now)) }
        let mut gaps = self.clone();
        gaps.left = std::mem::take(&mut gaps.failed);
        gaps.left.reverse();
        gaps.limited = false;
        Some(gaps)
    }
    /// What is asked for now. None: it's done.
    pub fn asks(&self) -> Option<&'static str> { self.left.last().copied() }
    /// The answer for that one.
    pub fn answer(&mut self, reply: Reply, now: f64) {
        let Some(kind) = self.left.pop() else { return };
        let read = match reply {
            Reply::Wait(ms) => {
                self.limited = true;
                self.failed.push(kind);
                self.failed.extend(self.left.drain(..).rev());
                self.again = now + ms;
                return;
            }
            Reply::Nothing => Some(vec![]),
            Reply::Page(p) => if self.view == View::Traded { traded(&p) } else { listed(&p) },
            Reply::Failed(_) => None,
        };
        match read {
            Some(l) => { self.fails.remove(kind); self.amounts.retain(|a| a.0 != kind); if !l.is_empty() { self.amounts.push((kind, l)) } }
            None => { let n = self.fails.entry(kind).or_default(); *n += 1; if *n >= FAILS { self.dropped.push(kind) } else { self.failed.push(kind) } }
        }
        if self.left.is_empty() { self.again = if self.failed.is_empty() { self.at + FULL_MS } else { now + AGAIN_MS } }
    }
    /// Not one category could be read.
    pub fn nothing(&self) -> bool { self.amounts.is_empty() && !(self.failed.is_empty() && self.dropped.is_empty()) }
    /// Those that aren't on the map, by name.
    pub fn missing(&self) -> Option<String> {
        let l: Vec<String> = self.failed.iter().chain(&self.dropped).map(|k| label(k, None)).collect();
        (!l.is_empty()).then(|| l.join(", "))
    }
}
/// Each name once, where it was first.
fn sum(l: impl Iterator<Item = (String, f64)>, add: bool) -> Vec<(String, f64)> {
    let (mut out, mut at): (Vec<(String, f64)>, HashMap<String, usize>) = Default::default();
    for (name, v) in l {
        match at.get(&name) { Some(i) => if add { out[*i].1 += v } else { out[*i].1 = v }, None => { at.insert(name.clone(), out.len()); out.push((name, v)) } }
    }
    out
}
/// An exchange page: chaos traded in a day. None: it isn't in chaos, or no such page.
fn traded(p: &Value) -> Option<Vec<(String, f64)>> {
    if p["core"]["primary"] != "chaos" { return None }
    let names: HashMap<&str, &str> = p["items"].as_array()?.iter().filter_map(|i| Some((i["id"].as_str()?, i["name"].as_str()?))).collect();
    Some(sum(p["lines"].as_array()?.iter().filter_map(|l| Some((names.get(l["id"].as_str()?)?.to_string(), l["volumePrimaryValue"].as_f64().filter(|v| *v > 0.)?))), false))
}
/// A page of uniques: how many are listed at their price, the plain ones with the Foulborn.
fn listed(p: &Value) -> Option<Vec<(String, f64)>> {
    Some(sum(p["lines"].as_array()?.iter().filter(|l| !special_copy(l) && l["links"].as_f64().is_none_or(|n| n <= 0.)).filter_map(|l| {
        let (n, chaos) = (l["listingCount"].as_f64()?, l["chaosValue"].as_f64()?);
        (n > 0. && chaos > 0.).then_some((plain_unique(l["name"].as_str()?).to_string(), n * chaos))
    }), true))
}

// ---- items ----

#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub kind: Arc<str>,
    pub name: Arc<str>,
    pub variant: Arc<str>,
    pub chaos: f64,
    /// Its size, in chaos.
    pub worth: f64,
    /// Since yesterday, in %.
    pub change: Option<f64>,
    /// poe.ninja's line over 7 days.
    pub graph: Vec<Option<f64>>,
}
/// `sizes`: PoE 1's.
pub fn items(book: &PriceBook, view: View, sizes: Option<&Sizes>) -> Vec<Item> {
    let mut rows: Vec<(Item, Option<f64>, Option<f64>)> = vec![];
    let mut seen = std::collections::HashSet::new();
    for b in book.listed().filter(|b| view.takes(&b.kind)) {
        let kind: Arc<str> = b.kind.as_str().into();
        for r in book.lines_of(b).filter(|r| r.chaos > 0.) {
            let (name, variant): (Arc<str>, Arc<str>) = ((&*r.name).into(), r.variant.as_deref().unwrap_or_default().into());
            if !seen.insert((kind.clone(), name.clone(), variant.clone())) { continue }
            let graph = r.graph.unwrap_or_default();
            rows.push((Item { kind: kind.clone(), name, variant, chaos: r.chaos, worth: 0., change: day_change(&graph), graph }, r.vol, r.list));
        }
    }
    // Its own row, however little a divine is worth.
    let divine = rows.iter().find(|r| *r.0.kind == *"Currency" && *r.0.name == *"Divine Orb" && r.0.variant.is_empty()).map(|r| r.0.chaos);
    if book.poe2 { if view == View::Traded { poe2_traded(rows, divine) } else { poe2_uniques(rows) } } else { sizes.map_or(vec![], |s| poe1(rows.into_iter().map(|r| r.0).collect(), s)) }
}
fn poe2_traded(rows: Vec<(Item, Option<f64>, Option<f64>)>, divine: Option<f64>) -> Vec<Item> {
    let Some(divine) = divine else { return vec![] };
    rows.into_iter().filter_map(|(i, vol, _)| Some(Item { worth: vol.filter(|v| *v > 0.)? * divine, ..i })).collect()
}
/// A Foulborn copy counts with its unique, whose own row names the tile.
fn poe2_uniques(rows: Vec<(Item, Option<f64>, Option<f64>)>) -> Vec<Item> {
    let (mut out, mut at): (Vec<Item>, HashMap<(Arc<str>, String), usize>) = Default::default();
    for (i, _, list) in rows {
        let Some(n) = list.filter(|n| *n > 0.) else { continue };
        let plain = plain_unique(&i.name).to_string();
        let worth = n * i.chaos;
        match at.get(&(i.kind.clone(), plain.clone())) {
            None => { at.insert((i.kind.clone(), plain), out.len()); out.push(Item { worth, ..i }) }
            Some(k) => { let had = &mut out[*k]; let worth = had.worth + worth; if *i.name == *plain && *had.name != *plain { *had = i } had.worth = worth }
        }
    }
    out
}
fn poe1(rows: Vec<Item>, sizes: &Sizes) -> Vec<Item> {
    // Of several rows the plain one.
    let mut by: HashMap<(&str, &str), &Item> = HashMap::new();
    for r in &rows { let had = by.entry((&r.kind, &r.name)).or_insert(r); if !had.variant.is_empty() && r.variant.is_empty() { *had = r } }
    sizes.amounts.iter().flat_map(|(kind, l)| l.iter().map(move |(name, v)| (*kind, name, *v))).filter_map(|(kind, name, worth)| Some(Item { worth, ..(*by.get(&(kind, name.as_str()))?).clone() })).collect()
}

// ---- tiles ----

#[derive(Clone, Debug, PartialEq)]
pub enum What { Item(Arc<Item>), /** The smaller ones of a category. */ Rest(Arc<str>, String, usize), /** Those of the smallest categories. */ Other(usize) }
#[derive(Clone, Debug, PartialEq)]
pub struct Tile { pub what: What, pub worth: f64, pub change: Option<f64> }
impl Tile {
    pub fn name(&self) -> String { match &self.what { What::Item(i) => i.name.to_string(), What::Rest(_, label, n) => format!("{n} more {label}"), What::Other(_) => "Other".into() } }
    /// Its tooltip, when it's no item.
    pub fn hint(&self) -> Option<String> {
        let change = change_text(self.change);
        match &self.what { What::Item(_) => None, What::Rest(_, _, n) => Some(format!("{n} smaller {} together, {change}.", if *n == 1 { "item" } else { "items" })), What::Other(n) => Some(format!("{n} items from the smallest categories together, {change}.")) }
    }
}
const MOST: usize = 36;
const LEAST_ITEM: f64 = 0.006;
const LEAST_KIND: f64 = 0.002;

fn total<'a>(l: impl IntoIterator<Item = &'a Item>) -> f64 { l.into_iter().fold(0., |n, i| n + i.worth) }
/// Together: each one's move by how much of it there is.
fn weighed(l: &[Item]) -> Option<f64> {
    let (sum, weight) = l.iter().filter_map(|i| Some((i.change.filter(|c| c.is_finite())?, i.worth))).fold((0., 0.), |(s, w), (c, v)| (s + c * v, w + v));
    (weight > 0.).then(|| sum / weight)
}
/// Biggest first.
pub fn tiles(mut items: Vec<Item>, known: Option<&Known>) -> Vec<Tile> {
    items.retain(|i| i.worth > 0. && i.worth.is_finite());
    items.sort_by(|a, b| b.worth.total_cmp(&a.worth));
    let all = total(&items);
    if all == 0. { return vec![] }
    let mut out = vec![];
    let mut rest: Vec<(Arc<str>, Vec<Item>)> = vec![];
    for i in items {
        if out.len() < MOST && i.worth >= all * LEAST_ITEM { out.push(Tile { worth: i.worth, change: i.change, what: What::Item(Arc::new(i)) }); continue }
        match rest.iter_mut().find(|r| r.0 == i.kind) { Some(r) => r.1.push(i), None => rest.push((i.kind.clone(), vec![i])) }
    }
    let kind = |(kind, l): (Arc<str>, Vec<Item>)| Tile { worth: total(&l), change: weighed(&l), what: What::Rest(kind.clone(), label(&kind, known), l.len()) };
    let (mut small, big): (Vec<_>, Vec<_>) = rest.into_iter().partition(|r| total(&r.1) < all * LEAST_KIND);
    out.extend(big.into_iter().map(kind));
    if small.len() == 1 { out.extend(small.pop().map(kind)) }
    let small: Vec<Item> = small.into_iter().flat_map(|s| s.1).collect();
    if !small.is_empty() { out.push(Tile { worth: total(&small), change: weighed(&small), what: What::Other(small.len()) }) }
    out.sort_by(|a, b| b.worth.total_cmp(&a.worth));
    out
}

/// "+12%", "−3.4%".
pub fn change_text(change: Option<f64>) -> String {
    let Some(c) = change else { return "no 24h price".into() };
    let r = if c.abs() >= 10. { woke_net::js::round(c) } else { woke_net::js::round(c * 10.) / 10. };
    format!("{}{}%", if r > 0. { "+" } else if r < 0. { "−" } else { "" }, woke_net::js::num(r.abs()))
}
/// From here on either way a tile has its full colour, in %.
pub const FULL_COLOUR: f64 = 20.;
/// How much of the up or down colour is mixed into a tile's ground, up to 0.55.
pub fn colour(change: Option<f64>) -> (bool, f32) {
    let c = change.filter(|c| c.is_finite()).unwrap_or(0.);
    (c > 0., (woke_net::js::round((c.abs() / FULL_COLOUR).min(1.) * 55.) / 100.) as f32)
}

// ---- layout ----

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect { pub x: f64, pub y: f64, pub w: f64, pub h: f64 }
/// Each its share of the box, in rows along the short side, as near to squares as
/// they come (Bruls, Huizing and van Wijk). `worth`: biggest first.
pub fn squares(worth: &[f64], area: Rect) -> Vec<Rect> {
    let all: f64 = worth.iter().sum();
    if all <= 0. || area.w <= 0. || area.h <= 0. { return vec![] }
    let scale = area.w * area.h / all;
    let areas: Vec<f64> = worth.iter().map(|v| v * scale).collect();
    let worst = |row: &[f64], sum: f64, side: f64| {
        let (most, least) = row.iter().fold((0f64, f64::INFINITY), |(a, b), v| (a.max(*v), b.min(*v)));
        (side * side * most / (sum * sum)).max(sum * sum / (side * side * least))
    };
    let Rect { mut x, mut y, mut w, mut h } = area;
    let (mut out, mut i) = (Vec::with_capacity(areas.len()), 0);
    while i < areas.len() {
        let side = w.min(h);
        let (mut end, mut sum) = (i + 1, areas[i]);
        while end < areas.len() && worst(&areas[i..=end], sum + areas[end], side) <= worst(&areas[i..end], sum, side) { sum += areas[end]; end += 1 }
        // The last row takes what is left: rounding leaves no gap.
        let last = end == areas.len();
        if w >= h {
            let cw = if last { w } else { sum / h };
            let mut cy = y;
            for (k, a) in areas.iter().enumerate().take(end).skip(i) { let ch = if k == end - 1 { y + h - cy } else { a / cw }; out.push(Rect { x, y: cy, w: cw, h: ch }); cy += ch }
            x += cw;
            w -= cw;
        } else {
            let rh = if last { h } else { sum / w };
            let mut cx = x;
            for (k, a) in areas.iter().enumerate().take(end).skip(i) { let cw = if k == end - 1 { x + w - cx } else { a / rh }; out.push(Rect { x: cx, y, w: cw, h: rh }); cx += cw }
            y += rh;
            h -= rh;
        }
        i = end;
    }
    out
}

/// What fits on a tile of this size: text at all, the move under it, two lines of name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fits { pub text: bool, pub change: bool, pub two: bool, /** Its picture's size; 0: none. */ pub art: u32 }
pub fn fits(r: Rect) -> Fits {
    let (change, two) = (r.h >= 36., r.h >= 52.);
    let room = (r.w - 8.).min(r.h - if two { 56. } else if change { 40. } else { 24. });
    let art = if room < 20. { 0. } else { woke_net::js::round(r.w.min(r.h) / 3.).clamp(20., 48.).min(room) };
    Fits { text: r.w >= 44. && r.h >= 18., change, two, art: art as u32 }
}
