//! Stash reads and what each adds to profit. Buying an item for 50 divines
//! takes them out of the stash while the item goes on your character, so a read
//! would say you lost them: a purchase counts at most 0. A gain of about its
//! size soon after cancels it. Ported from shared/spend.ts and stash-gain.ts.
use crate::saved::{More, num, num_or, soft, whole, whole_or};
use serde::{Deserialize, Serialize};

pub const LEAST_DIV: f64 = 10.;
/// Chaos per divine when it isn't known.
const DIVINE: f64 = 150.;
/// Currency's share of the drop for it to be a purchase.
const CASH: f64 = 0.75;
pub const RETURN_WITHIN: i64 = 2 * 3_600_000;
const RETURN: std::ops::RangeInclusive<f64> = 0.5..=1.15;
/// Smaller purchases are never cancelled: loot would match them.
const RETURN_FLOOR_DIV: f64 = 5.;

/// One read's change, as Net worth saves it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Gain {
    #[serde(deserialize_with = "whole")]
    pub at: i64,
    /// The read before: it came between the two.
    #[serde(deserialize_with = "whole_or")]
    pub since: Option<i64>,
    #[serde(deserialize_with = "soft", serialize_with = "num")]
    pub net_chaos: f64,
    #[serde(deserialize_with = "soft", serialize_with = "num_or")]
    pub net_divine: Option<f64>,
    #[serde(deserialize_with = "soft", serialize_with = "num")]
    pub added: f64,
    #[serde(deserialize_with = "soft", serialize_with = "num")]
    pub removed: f64,
    /// Its currency part; older ones lack it and what follows.
    #[serde(deserialize_with = "soft", serialize_with = "num_or", skip_serializing_if = "Option::is_none")]
    pub cash_chaos: Option<f64>,
    /// "spend": taken for a purchase.
    #[serde(deserialize_with = "soft", skip_serializing_if = "Option::is_none")]
    pub auto: Option<String>,
    /// Your own word: "spend" or "counted".
    #[serde(deserialize_with = "soft", skip_serializing_if = "Option::is_none")]
    pub mark: Option<String>,
    /// How much you said you spent.
    #[serde(deserialize_with = "soft", serialize_with = "num_or", skip_serializing_if = "Option::is_none")]
    pub mark_chaos: Option<f64>,
    /// Its biggest new item.
    #[serde(deserialize_with = "soft", serialize_with = "num_or", skip_serializing_if = "Option::is_none")]
    pub top_add_chaos: Option<f64>,
    #[serde(flatten)]
    pub more: More,
}
/// What a read adds to profit, what was left out as spent, and what cancelled
/// an earlier purchase.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Share { pub counted: f64, pub spent: f64, pub back: f64 }

impl Gain {
    pub fn is_purchase(&self) -> bool { self.mark.as_deref() == Some("spend") || self.auto.as_deref() == Some("spend") && self.mark.as_deref() != Some("counted") }
    fn purchase_counts(&self) -> f64 {
        let net = self.net_chaos;
        if net >= 0. { return net }
        if self.mark.as_deref() == Some("spend") && let Some(m) = self.mark_chaos.filter(|m| *m >= 0.) { return (net + m).min(0.) }
        self.cash_chaos.filter(|c| *c < 0.).map_or(0., |c| (net - c).min(0.))
    }
    fn rate(&self) -> f64 { self.net_divine.filter(|d| *d != 0. && self.net_chaos != 0.).map_or(DIVINE, |d| self.net_chaos / d) }
    /// Mostly currency (a trade that fell through), or one item worth most of it.
    fn looks_back(&self) -> bool { self.cash_chaos.is_some_and(|c| c >= CASH * self.net_chaos) || self.top_add_chaos.is_some_and(|t| t >= 0.5 * self.net_chaos) }
}
/// Whether a new read is taken for a purchase. `divine`: chaos for one, now.
pub fn is_spend(net: f64, cash: Option<f64>, divine: Option<f64>) -> bool {
    cash.is_some_and(|c| net <= -(LEAST_DIV * divine.filter(|d| *d > 0.).unwrap_or(DIVINE)) && c <= CASH * net)
}

/// Each read's share, in the order given. Over all of them: a purchase can be
/// cancelled by a later one.
pub fn shares(gains: &[Gain]) -> Vec<Share> {
    let mut order: Vec<usize> = (0..gains.len()).collect();
    order.sort_by_key(|i| gains[*i].at);
    let mut out = vec![Share::default(); gains.len()];
    let mut open: Vec<(i64, f64)> = vec![];
    for i in order {
        let g = &gains[i];
        if g.is_purchase() {
            let counted = g.purchase_counts();
            let spent = (counted - g.net_chaos).max(0.);
            if spent >= RETURN_FLOOR_DIV * g.rate() { open.push((g.at, spent)) }
            out[i] = Share { counted, spent, back: 0. };
            continue
        }
        let mut back = 0.;
        if g.net_chaos > 0. && g.mark.as_deref() != Some("counted") && g.looks_back() {
            let one = open.iter_mut().find(|(at, left)| *left > 0. && *at >= g.at - RETURN_WITHIN && *at < g.at && g.net_chaos >= RETURN.start() * *left && g.net_chaos <= RETURN.end() * *left);
            if let Some((_, left)) = one { back = g.net_chaos.min(std::mem::take(left)) }
        }
        out[i] = Share { counted: g.net_chaos - back, spent: 0., back };
    }
    out
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sum { pub chaos: f64, /** Each at its own read's rate. */ pub divine: Option<f64>, pub spent: f64, pub reads: usize }
/// The reads between two times.
pub fn between(gains: &[Gain], from: i64, to: i64) -> Sum {
    let mut sum = Sum { divine: Some(0.), ..Sum::default() };
    for (g, s) in gains.iter().zip(shares(gains)).filter(|(g, _)| g.at >= from && g.at <= to) {
        sum.reads += 1;
        sum.chaos += s.counted;
        sum.spent += s.spent;
        let div = |d: f64| if s.counted == g.net_chaos { d } else if g.net_chaos != 0. { d * s.counted / g.net_chaos } else { 0. };
        sum.divine = sum.divine.zip(g.net_divine).map(|(n, d)| n + div(d));
    }
    sum
}
