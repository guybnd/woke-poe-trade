//! The loaded listings as asks: what others want for one, to suggest a price from.

use super::insight::DropReason;
use crate::prices::units::Rates;
use crate::trade::listing::Listing;
use serde::Serialize;
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Cheapest {
    /// As its seller listed it.
    pub amount: f64,
    pub currency: String,
    pub stack: f64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Asks {
    /// Chaos each, cheapest first, without your own.
    pub chaos: Vec<f64>,
    /// Your own listings among those loaded.
    pub mine: usize,
    pub loaded: usize,
    pub cheapest: Option<Cheapest>,
}

/// Leaves out what the verdict set aside as not a real price: a suggestion
/// must never undercut bait.
pub fn asks(listings: &[Listing], dropped: &HashMap<String, DropReason>, rates: &Rates) -> Asks {
    let mut out = Asks { loaded: listings.len(), mine: listings.iter().filter(|l| l.is_mine).count(), ..Default::default() };
    let mut lowest = f64::INFINITY;
    for l in listings {
        let fake = dropped.get(&l.id).is_some_and(|why| !matches!(why, DropReason::Currency | DropReason::Mine));
        if l.is_mine || !(l.price_amount > 0.0) || fake {
            continue;
        }
        let rate = match l.price_currency.as_str() {
            "chaos" => Some(1.0),
            "divine" => rates.divine,
            "exalted" => rates.exalt,
            _ => None,
        };
        let Some(rate) = rate.filter(|r| *r > 0.0) else { continue };
        let stack = l.stack_size.unwrap_or(1.0).max(1.0);
        let each = l.price_amount * rate / stack;
        out.chaos.push(each);
        if each < lowest {
            lowest = each;
            out.cheapest = Some(Cheapest { amount: l.price_amount, currency: l.price_currency.clone(), stack });
        }
    }
    out.chaos.sort_by(f64::total_cmp);
    out
}
