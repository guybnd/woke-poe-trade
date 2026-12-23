//! The bulk exchange's table: the currency sides, the price ladder, what a buy
//! costs, and a verdict.

use super::insight::{Confidence, WINDOW, median};
use crate::js;
use crate::prices::units::Rates;
use crate::trade::bulk::Offer;
use serde::Serialize;
use std::collections::{HashMap, HashSet};

/// The currency a side's offers ask in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub enum Side {
    #[serde(rename = "xchgChaos")]
    Chaos,
    #[serde(rename = "xchgStable")]
    Divine,
    #[serde(rename = "xchgExalt")]
    Exalt,
}

impl Side {
    /// The segments in the order they show; the first shows until the offers
    /// say which is cheaper.
    pub fn all(poe2: bool) -> &'static [Side] {
        if poe2 { &[Side::Exalt, Side::Divine, Side::Chaos] } else { &[Side::Chaos, Side::Divine] }
    }

    /// What the first search asks for: every side but the item's own currency.
    /// PoE 1 asks divines first; the first one is never held back.
    pub fn first_search(item: &str, poe2: bool) -> Vec<Side> {
        let order: &[Side] = if poe2 { Side::all(true) } else { &[Side::Divine, Side::Chaos] };
        order.iter().copied().filter(|s| s.item() != item).collect()
    }

    /// The trade site's id for `BulkQuery::have`.
    pub fn tag(self) -> &'static str {
        match self {
            Side::Chaos => "chaos",
            Side::Divine => "divine",
            Side::Exalt => "exalted",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Side::Chaos => "Chaos",
            Side::Divine => "Divine",
            Side::Exalt => "Exalted",
        }
    }
    /// "Offers asking …".
    pub fn what(self) -> &'static str {
        match self {
            Side::Chaos => "chaos",
            Side::Divine => "divines",
            Side::Exalt => "exalts",
        }
    }
    fn item(self) -> &'static str {
        match self {
            Side::Chaos => "Chaos Orb",
            Side::Divine => "Divine Orb",
            Side::Exalt => "Exalted Orb",
        }
    }
    /// "12c", "3 div", "40 ex".
    pub fn text(self, value: f64) -> String {
        let unit = match self {
            Side::Chaos => "c",
            Side::Divine => " div",
            Side::Exalt => " ex",
        };
        format!("{}{unit}", amount(value))
    }
    /// One of this currency in chaos.
    pub fn in_chaos(self, rates: &Rates) -> Option<f64> {
        match self {
            Side::Chaos => Some(1.0),
            Side::Divine => rates.divine,
            Side::Exalt => rates.exalt,
        }
        .filter(|r| *r != 0.0)
    }
}

/// A readable per-item amount: bulk prices are often well under one.
pub fn amount(value: f64) -> String {
    js::num(match value {
        _ if value >= 100.0 => js::round(value),
        _ if value >= 10.0 => js::fixed(value, 1),
        _ => js::precision(value, 2),
    })
}

/// poe.ninja's place on a side's ladder, as (currency, items): whole units for
/// one item, or a round 10 or 20 of the currency for that many items.
pub fn ninja_ratio(each: f64, side: Side) -> (f64, f64) {
    let price = match side {
        Side::Divine if each > 0.94 => return (each, 1.0),
        Side::Divine if each > 0.2 => 2.0,
        Side::Divine => 1.0,
        _ if each > 4.0 => return (each, 1.0),
        _ if each > 1.0 => 20.0,
        _ => 10.0,
    };
    (price, price / each)
}

fn unit(o: &Offer) -> f64 {
    o.exchange_amount / o.item_amount
}

/// Someone else's offer that can fill at least one of its lots.
pub fn buyable(o: &Offer) -> bool {
    !o.is_mine && o.item_amount > 0.0 && o.exchange_amount > 0.0 && o.stock >= o.item_amount
}

/// Offers over this many times poe.ninja's price are stray notes nobody fills.
pub const JUNK_OVER_NINJA: f64 = 20.0;

/// The offers without the junk, and how many went. Nothing goes without a poe.ninja price.
pub fn drop_junk(offers: &[Offer], ninja_each: Option<f64>) -> (Vec<Offer>, usize) {
    let cap = ninja_each.filter(|n| *n > 0.0).map_or(f64::INFINITY, |n| n * JUNK_OVER_NINJA);
    let kept: Vec<Offer> = offers.iter().filter(|o| !(o.item_amount > 0.0 && unit(o) > cap)).cloned().collect();
    let dropped = offers.len() - kept.len();
    (kept, dropped)
}

/// One price on the ladder.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Step {
    /// Per item, of the step's cheapest offer.
    pub unit: f64,
    /// The price as shown, which is what makes offers one step.
    pub key: String,
    /// Places in the list given, cheapest first.
    pub offers: Vec<usize>,
    /// What can be bought at this price.
    pub stock: f64,
    pub sellers: usize,
}

fn cheapest_first(offers: &[Offer], keep: impl Fn(&Offer) -> bool) -> Vec<usize> {
    let mut order: Vec<usize> = (0..offers.len()).filter(|i| keep(&offers[*i])).collect();
    order.sort_by(|a, b| unit(&offers[*a]).total_cmp(&unit(&offers[*b])));
    order
}

pub fn ladder(offers: &[Offer]) -> Vec<Step> {
    let mut steps: Vec<Step> = vec![];
    for i in cheapest_first(offers, |o| o.item_amount > 0.0) {
        let each = unit(&offers[i]);
        let key = amount(each);
        match steps.last_mut().filter(|s| s.key == key) {
            Some(step) => step.offers.push(i),
            None => steps.push(Step { unit: each, key, offers: vec![i], stock: 0.0, sellers: 0 }),
        }
    }
    for s in &mut steps {
        let real: Vec<&Offer> = s.offers.iter().map(|i| &offers[*i]).filter(|o| buyable(o)).collect();
        s.stock = real.iter().map(|o| o.stock).sum();
        s.sellers = real.iter().map(|o| &o.account_name).collect::<HashSet<_>>().len();
    }
    steps
}

/// Where poe.ninja's row goes among the steps.
pub fn ninja_place(steps: &[Step], unit: f64) -> usize {
    steps.iter().position(|s| s.unit >= unit).unwrap_or(steps.len())
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Pick {
    /// Its place in the list given.
    pub offer: usize,
    /// Trades of the seller's own lot size.
    pub lots: f64,
    pub items: f64,
    pub cost: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Plan {
    pub picks: Vec<Pick>,
    /// Under what was asked when the market runs out, over it when lots round up.
    pub items: f64,
    pub cost: f64,
    /// Fewer than asked are on offer.
    pub short: bool,
}

/// Buying `want` from the cheapest offers up, in whole lots. What's left is
/// finished by the offer that does it for least, so a buy of 1 isn't one big
/// cheap lot when a single costs less.
pub fn plan(offers: &[Offer], want: f64) -> Plan {
    let sorted = cheapest_first(offers, buyable);
    let mut lots_of: HashMap<usize, f64> = HashMap::new();
    let mut left = want.floor().max(1.0);
    let room = |i: usize, lots_of: &HashMap<usize, f64>| {
        (offers[i].stock / offers[i].item_amount).floor() - lots_of.get(&i).copied().unwrap_or(0.0)
    };
    for &i in &sorted {
        if left <= 0.0 {
            break;
        }
        let lots = (left / offers[i].item_amount).floor().min(room(i, &lots_of));
        if lots > 0.0 {
            lots_of.insert(i, lots);
            left -= lots * offers[i].item_amount;
        }
    }
    while left > 0.0 {
        // One that covers it all beats one that doesn't; then the cheaper.
        let mut best: Option<(usize, f64, f64)> = None;
        for &i in &sorted {
            let o = &offers[i];
            let lots = (left / o.item_amount).ceil().min(room(i, &lots_of));
            if lots <= 0.0 {
                continue;
            }
            let covers = lots * o.item_amount >= left;
            let cost = lots * o.exchange_amount;
            let better = best.is_none_or(|(b, b_lots, b_cost)| {
                let b_covers = b_lots * offers[b].item_amount >= left;
                (covers && !b_covers) || (covers == b_covers && cost < b_cost)
            });
            if better {
                best = Some((i, lots, cost));
            }
        }
        let Some((i, lots, _)) = best else { break };
        *lots_of.entry(i).or_default() += lots;
        left -= lots * offers[i].item_amount;
    }
    let picks: Vec<Pick> = sorted
        .into_iter()
        .filter_map(|i| {
            let lots = *lots_of.get(&i)?;
            Some(Pick { offer: i, lots, items: lots * offers[i].item_amount, cost: lots * offers[i].exchange_amount })
        })
        .collect();
    Plan { items: picks.iter().map(|p| p.items).sum(), cost: picks.iter().map(|p| p.cost).sum(), picks, short: left > 0.0 }
}

/// A typed amount snapped to the seller's lot size and stock.
pub fn snap_amount(o: &Offer, typed: f64) -> f64 {
    let most = (o.stock / o.item_amount).floor() * o.item_amount;
    ((typed / o.item_amount).ceil() * o.item_amount).min(most)
}

/// The lots to whisper for `items`: at least one, never past their stock.
pub fn lots_for(o: &Offer, items: f64) -> f64 {
    (items / o.item_amount).ceil().min((o.stock / o.item_amount).floor()).max(1.0)
}

/// What sellers ask, each seller's best offer once.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Spread {
    pub low: f64,
    /// Without the priciest tenth: one silly ask would swamp it.
    pub high: f64,
    /// The price the most sellers ask; None under 4 sellers or when none repeats.
    pub most: Option<f64>,
}

/// A side's verdict, in its own currency per item.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BulkInsight {
    pub low: f64,
    pub fair: f64,
    pub high: f64,
    /// Where the market starts, past offers far under the rest.
    pub floor: f64,
    pub confidence: Confidence,
    /// Offers left out as the seller holds fewer than asked about.
    pub low_stock: usize,
    /// Too few sellers hold that many, so smaller offers count after all.
    pub few_with_stock: bool,
    pub sellers: usize,
    pub spread: Spread,
}

const MIN_WITH_STOCK: usize = 3;
const FAR_UNDER: f64 = 0.5;
const MAX_BELOW_FLOOR: usize = 2;

fn seller_count(offers: &[&Offer]) -> usize {
    offers.iter().map(|o| o.account_name.as_str()).collect::<HashSet<_>>().len()
}

/// `need`: how many the player holds.
pub fn insight(offers: &[Offer], need: f64) -> Option<BulkInsight> {
    let real: Vec<&Offer> = offers.iter().filter(|o| buyable(o)).collect();
    let stocked: Vec<&Offer> = real.iter().copied().filter(|o| o.stock >= need).collect();
    let few_with_stock = seller_count(&stocked) < MIN_WITH_STOCK;
    let low_stock = if few_with_stock { 0 } else { real.len() - stocked.len() };
    let used = if few_with_stock { real } else { stocked };

    let mut best: HashMap<&str, f64> = HashMap::new();
    for o in used {
        let each = unit(o);
        best.entry(&o.account_name).and_modify(|b| *b = b.min(each)).or_insert(each);
    }
    let mut units: Vec<f64> = best.into_values().collect();
    units.sort_by(f64::total_cmp);

    let next = |from: usize| &units[from.min(units.len())..(from + WINDOW).min(units.len())];
    let mut at = 0;
    while at < MAX_BELOW_FLOOR.min(units.len() / 3) && units[at] < median(next(at + 1)) * FAR_UNDER {
        at += 1;
    }
    let window = next(at);
    let (floor, high) = (*window.first()?, *window.last()?);
    Some(BulkInsight {
        low: units[0],
        fair: median(window),
        high,
        floor,
        confidence: match (units.len(), high / floor) {
            (5.., s) if s <= 1.5 => Confidence::High,
            (3.., s) if s <= 3.0 => Confidence::Medium,
            _ => Confidence::Low,
        },
        low_stock,
        few_with_stock,
        sellers: units.len(),
        spread: spread(&units),
    })
}

/// `units`: one price a seller, cheapest first, at least one.
fn spread(units: &[f64]) -> Spread {
    let n = units.len();
    let top = ((n as f64 * 0.9).ceil() as usize).max(1) - 1;
    let mut most = None;
    if n >= 4 {
        // Counted as shown, so 9.96 and 10 are one price.
        let mut counts: Vec<(String, f64, usize)> = vec![];
        for u in units {
            let shown = amount(*u);
            match counts.iter_mut().find(|c| c.0 == shown) {
                Some(c) => c.2 += 1,
                None => counts.push((shown, *u, 1)),
            }
        }
        // The cheapest of those asked by the most.
        let top = counts.iter().map(|c| c.2).max().unwrap_or(0);
        most = counts.iter().find(|c| c.2 == top && top >= 2).map(|c| c.1);
    }
    Spread { low: units[0], high: units[top], most }
}

impl BulkInsight {
    /// "Sellers ask 1 to 15c, most ask 10c".
    pub fn spread_text(&self, side: Side) -> Option<String> {
        let s = &self.spread;
        if self.sellers < 2 {
            return None;
        }
        if amount(s.low) == amount(s.high) {
            return Some(format!("Sellers ask {}", side.text(s.low)));
        }
        let range = format!("Sellers ask {} to {}", amount(s.low), side.text(s.high));
        Some(match s.most {
            Some(m) => format!("{range}, most ask {}", side.text(m)),
            None => range,
        })
    }

    /// The price to sell fast at: just under the floor. Under 10 a cut of 3%
    /// isn't a price anyone types.
    pub fn fast(&self) -> f64 {
        if self.floor >= 10.0 { self.floor * 0.97 } else { self.floor }
    }

    /// poe.ninja's price next to the live one: "poe.ninja 12c each · live is 8% over it".
    pub fn ninja_note(&self, side: Side, ninja_each: Option<f64>) -> Option<String> {
        let ninja = js::truthy(ninja_each)?;
        let fair = js::truthy(Some(self.fair))?;
        let pct = js::round((fair / ninja - 1.0) * 100.0);
        let gap = if pct == 0.0 {
            "the same as live".into()
        } else {
            format!("live is {}% {} it", js::num(pct.abs()), if pct < 0.0 { "under" } else { "over" })
        };
        Some(format!("poe.ninja {} each · {gap}", side.text(ninja)))
    }
}

/// Another side as the verdict compares it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Other {
    Failed,
    /// The first search held it back: it costs a search, so it waits for a click.
    Unsearched,
    Loaded { fair: f64, sellers: usize },
}

/// "Divine offers ask 1.1 div each (≈ 220c), 10% more", against `fair` on `side`.
pub fn other_line(side: Side, fair: f64, other_side: Side, other: Other, rates: &Rates) -> String {
    let name = other_side.label();
    let (o_fair, sellers) = match other {
        Other::Failed => {
            return format!("{name} offers didn't load, so this may not be the cheaper side. Click its button above to try again.");
        }
        Other::Unsearched => {
            return format!("{name} offers weren't searched yet, so this may not be the cheaper side. Click its button above to load them.");
        }
        Other::Loaded { fair, sellers } => (fair, sellers),
    };
    let price = other_side.text(o_fair);
    let (Some(_), Some(o_rate), Some(rate)) = (js::truthy(rates.divine), other_side.in_chaos(rates), side.in_chaos(rates)) else {
        return format!("{name} offers ask {price} each");
    };
    let conv = side.text(o_fair * o_rate / rate);
    let ratio = (o_fair * o_rate) / (fair * rate);
    let whole = |v: f64| js::num(js::round(v));
    let gap = match ratio {
        _ if ratio >= 3.0 => format!("{}× as much", whole(ratio)),
        _ if ratio >= 1.15 => format!("{}% more", whole((ratio - 1.0) * 100.0)),
        _ if ratio > 0.87 => "about the same".into(),
        _ if sellers < 3 => format!("cheaper, but only {sellers} {}", if sellers == 1 { "seller" } else { "sellers" }),
        _ if ratio <= 1.0 / 3.0 => format!("1/{} of the price", whole(1.0 / ratio)),
        _ => format!("{}% cheaper", whole((1.0 - ratio) * 100.0)),
    };
    format!("{name} offers ask {price} each (≈ {conv}), {gap}")
}

/// A side that is loaded, or not yet: no total then.
#[derive(Clone, Debug)]
pub struct Market {
    pub side: Side,
    pub insight: Option<BulkInsight>,
    /// Offers the trade site counts.
    pub total: Option<f64>,
}

const MIN_MARKET_SELLERS: usize = 3;
/// Past this price gap the cheaper side wins however thin.
const MAX_THIN_GAP: f64 = 3.0;

/// The side to lead with: the cheaper one. Sellers on the divine side often ask
/// "1 div" for items worth a few chaos, so more offers doesn't make it the
/// price. A side with a seller or two loses to a busier one close in price.
/// Without rates or offers, the side with more offers wins. `markets` is not empty.
pub fn cheapest_side(markets: &[Market], rates: &Rates) -> Option<Side> {
    let priced: Vec<(Side, f64, usize)> = markets
        .iter()
        .filter_map(|m| m.insight.as_ref().map(|i| (m.side, i.fair * m.side.in_chaos(rates).unwrap_or(f64::NAN), i.sellers)))
        .collect();
    if let [only] = priced.as_slice() {
        return Some(only.0);
    }
    if priced.is_empty() || priced.iter().any(|p| p.1.is_nan()) {
        let mut best = markets.first()?;
        for m in markets {
            if m.total.is_some_and(|t| best.total.is_none_or(|b| t > b)) {
                best = m;
            }
        }
        return Some(best.side);
    }
    let lowest = |list: &mut dyn Iterator<Item = (Side, f64, usize)>| list.reduce(|a, b| if b.1 < a.1 { b } else { a });
    let cheapest = lowest(&mut priced.iter().copied())?;
    if cheapest.2 >= MIN_MARKET_SELLERS {
        return Some(cheapest.0);
    }
    let busy = lowest(&mut priced.iter().copied().filter(|p| p.2 >= MIN_MARKET_SELLERS && p.1 / cheapest.1 < MAX_THIN_GAP));
    Some(busy.unwrap_or(cheapest).0)
}
