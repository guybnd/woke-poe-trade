//! The bulk exchange's list: the currency sides, which one to show, and the
//! offers cheapest first.

use super::insight::{WINDOW, median};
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

/// poe.ninja's place in a side's list, as (currency, items): whole units for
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

/// Someone else's offer that can fill at least one of its lots.
pub fn buyable(o: &Offer) -> bool {
    !o.is_mine && o.item_amount > 0.0 && o.exchange_amount > 0.0 && o.stock >= o.item_amount
}

/// Asks over this many times poe.ninja's price are stray notes nobody fills.
const JUNK_OVER_NINJA: f64 = 20.0;

/// An offer that isn't a stray note. Every offer is one without a poe.ninja price.
pub fn real_ask(o: &Offer, ninja_each: Option<f64>) -> bool {
    let cap = ninja_each.filter(|n| *n > 0.0).map_or(f64::INFINITY, |n| n * JUNK_OVER_NINJA);
    !(o.item_amount > 0.0 && unit(o) > cap)
}

/// The rows: places in the list given, by the price of one item, without the stray notes.
pub fn cheapest_first(offers: &[Offer], ninja_each: Option<f64>) -> Vec<usize> {
    let mut order: Vec<usize> = (0..offers.len()).filter(|i| offers[*i].item_amount > 0.0 && real_ask(&offers[*i], ninja_each)).collect();
    order.sort_by(|a, b| unit(&offers[*a]).total_cmp(&unit(&offers[*b])));
    order
}

/// One item's price in an offer.
pub fn unit(o: &Offer) -> f64 {
    o.exchange_amount / o.item_amount
}

/// All a seller's whole lots.
pub fn most(o: &Offer) -> f64 {
    (o.stock / o.item_amount).floor() * o.item_amount
}

/// A typed amount snapped to the seller's lot size and stock.
pub fn snap_amount(o: &Offer, typed: f64) -> f64 {
    ((typed / o.item_amount).ceil() * o.item_amount).min(most(o))
}

/// The lots to whisper for `items`: at least one, never past their stock.
pub fn lots_for(o: &Offer, items: f64) -> f64 {
    (items / o.item_amount).ceil().min((o.stock / o.item_amount).floor()).max(1.0)
}

/// A currency's offers, as the first search found them.
#[derive(Clone, Debug)]
pub struct Market {
    pub side: Side,
    /// None: not loaded.
    pub offers: Option<Vec<Offer>>,
    /// Offers the trade site counts.
    pub total: Option<f64>,
}

const MAX_BAIT: usize = 2;
const BAIT_UNDER: f64 = 0.5;
/// Fewer sellers than this only win when they're far cheaper.
const FEW_SELLERS: usize = 3;
const FAR_CHEAPER: f64 = 3.0;

/// What sellers ask for one item, each seller's best offer once: those who hold
/// `need`, when enough do. The sellers, and the middle of the cheapest few.
fn side_price(offers: &[Offer], need: f64) -> Option<(usize, f64)> {
    let real = || offers.iter().filter(|o| buyable(o));
    let holding = real().filter(|o| o.stock >= need).map(|o| &o.account_name).collect::<HashSet<_>>().len();
    let need = if holding >= FEW_SELLERS { need } else { f64::NEG_INFINITY };
    let mut best: HashMap<&str, f64> = HashMap::new();
    for o in real().filter(|o| o.stock >= need) {
        best.entry(&o.account_name).and_modify(|b| *b = b.min(unit(o))).or_insert(unit(o));
    }
    let mut asks: Vec<f64> = best.into_values().collect();
    asks.sort_by(f64::total_cmp);
    let next = |from: usize| &asks[from.min(asks.len())..(from + WINDOW).min(asks.len())];
    let mut from = 0;
    while from < MAX_BAIT.min(asks.len() / 3) && asks[from] < median(next(from + 1)) * BAIT_UNDER {
        from += 1;
    }
    (!asks.is_empty()).then(|| (asks.len(), median(next(from))))
}

/// The currency to show first: the cheaper, compared in chaos. Sellers asking
/// divines often want "1 div" for items worth a few chaos, so more offers don't
/// make it the price. Without a rate or offers, the side with more offers.
/// `need`: how many you hold, so a handful doesn't set the price of a stack.
pub fn cheapest_side(markets: &[Market], need: f64, rates: &Rates) -> Option<Side> {
    let priced: Vec<(Side, usize, Option<f64>)> = markets
        .iter()
        .filter_map(|m| {
            let (sellers, each) = side_price(m.offers.as_deref()?, need)?;
            Some((m.side, sellers, m.side.in_chaos(rates).map(|c| each * c)))
        })
        .collect();
    if let [only] = priced.as_slice() {
        return Some(only.0);
    }
    let known: Vec<(Side, usize, f64)> = priced.iter().filter_map(|p| Some((p.0, p.1, p.2?))).collect();
    if known.is_empty() || known.len() < priced.len() {
        // The first of those with the most.
        return markets.iter().reduce(|a, b| if b.total.unwrap_or(-1.0) > a.total.unwrap_or(-1.0) { b } else { a }).map(|m| m.side);
    }
    let least = |list: &mut dyn Iterator<Item = (Side, usize, f64)>| list.reduce(|a, b| if b.2 < a.2 { b } else { a });
    let cheapest = least(&mut known.iter().copied())?;
    if cheapest.1 >= FEW_SELLERS {
        return Some(cheapest.0);
    }
    let busy = least(&mut known.iter().copied().filter(|p| p.1 >= FEW_SELLERS && p.2 < cheapest.2 * FAR_CHEAPER));
    Some(busy.unwrap_or(cheapest).0)
}
