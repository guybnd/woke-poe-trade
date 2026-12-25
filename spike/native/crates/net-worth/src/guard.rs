//! One item's price with yours on top, and the guards against fake ones: a
//! single listing can set a thin item's price on poe.ninja. Ported from
//! net-worth/valuation.ts; the steps themselves are woke_net's (prices/trust).
use crate::baseline::{Baseline, Was};
use crate::item::Item;
use crate::prefs::Prefs;
use crate::price::{Category, Days, Prices, Priced};
use serde::{Deserialize, Serialize};
use woke_net::prices::trust::{HOLD_MIN_JUMP, HOLD_RATIO, ONE_DAY_MIN, Step, enough_saved, price_step};

/// A held jump counts after this long.
pub const HOLD_MS: i64 = 6 * 3_600_000;

/// Why poe.ninja's price doesn't count. As it's saved.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Why {
    /// A thin price jumped: the last read's stands for up to 6 hours.
    Jump,
    /// Only one day has a price: none until a second.
    OneDay,
    /// 5 times its own usual price or more: that one stands until it has lasted.
    Spike,
    /// A card worth more than it can be for how often it drops.
    DropRate,
}
/// What counts instead, and since when.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hold { pub chaos: f64, pub since: i64, pub why: Why }

fn above(x: Option<f64>) -> Option<f64> { x.filter(|x| *x > 0.) }
fn step(ninja: f64, p: &Priced) -> (Option<Step>, bool) {
    let (of, saved) = (p.category.trusted_as(), p.saved.as_deref().unwrap_or(&[]));
    (price_step(ninja, p.judged.as_deref().unwrap_or(&[]), saved, of), enough_saved(saved, of))
}

/// The hold on it, if any. Gear is left out of the one-day rule: much of it
/// trades so seldom that its line is mostly empty, and those were real prices.
pub fn hold(ninja: f64, p: &Priced, was: Option<&Was>, now: i64) -> Option<Hold> {
    let gear = p.category == Category::Gear;
    let since = |why: Why| match was {
        Some(w) if w.held_since.is_some() && w.held_kind.unwrap_or(Why::Jump) == why => w.held_since.unwrap_or(now),
        // One whose hold ran out keeps its start, so it isn't held again.
        Some(w) if why == Why::Spike => let_go(ninja, w).unwrap_or(now),
        _ => now,
    };
    // Only a solid price vouches for a one-day one: the last read's may be a fake too.
    let solid = above(was.and_then(|w| w.solid));
    if p.one_day && !gear && ninja >= ONE_DAY_MIN && solid.is_none_or(|s| ninja >= s * HOLD_RATIO) { return Some(Hold { chaos: solid.unwrap_or(0.), since: since(Why::OneDay), why: Why::OneDay }) }
    match step(ninja, p) {
        (Some(Step::From(chaos)), saved) => {
            let since = since(Why::Spike);
            // Gear by poe.ninja's line alone, which has few days: 6 hours, as a jump.
            return (saved || !gear || now - since < HOLD_MS).then_some(Hold { chaos, since, why: Why::Spike });
        }
        (Some(Step::Confirmed), _) => return None,
        _ => {}
    }
    let was = was.filter(|w| p.thin && !w.mine && w.held_kind != Some(Why::Spike))?;
    let base = above(Some(solid.unwrap_or(was.unit_chaos)))?;
    if ninja < base * HOLD_RATIO || ninja - base < HOLD_MIN_JUMP { return None }
    let since = since(Why::Jump);
    (now - since < HOLD_MS).then_some(Hold { chaos: base, since, why: Why::Jump })
}
/// When the hold that ran out began, while it's still that price: a new jump
/// over what counted last is another.
fn let_go(ninja: f64, w: &Was) -> Option<i64> { w.released.filter(|_| !(w.unit_chaos > 0. && ninja >= w.unit_chaos * HOLD_RATIO)) }
/// A gear spike whose 6 hours are over: when its hold began, for the next read.
fn released(ninja: f64, p: &Priced, was: Option<&Was>, now: i64) -> Option<i64> {
    if p.category != Category::Gear || !matches!(step(ninja, p), (Some(Step::From(_)), false)) { return None }
    let w = was?;
    let since = w.held_since.filter(|_| w.held_kind == Some(Why::Spike)).or_else(|| let_go(ninja, w))?;
    (now - since >= HOLD_MS).then_some(since)
}
/// A card over what its drop rate allows. The other guards' price stands when
/// that's under it (it can be an earlier fake), else the last solid one, else none.
fn capped(ninja: f64, p: &Priced, held: Option<Hold>, was: Option<&Was>, now: i64) -> Option<Hold> {
    let Some(cap) = p.cap.filter(|c| ninja > *c) else { return held };
    if held.is_some_and(|h| h.chaos <= cap) { return held }
    let chaos = above(was.and_then(|w| w.solid)).filter(|s| *s <= cap).unwrap_or(0.);
    Some(Hold { chaos, since: was.filter(|w| w.held_kind == Some(Why::DropRate)).and_then(|w| w.held_since).unwrap_or(now), why: Why::DropRate })
}
/// No price at all: a card poe.ninja has over what its drop rate allows.
pub fn over_cap(p: &Priced) -> bool { p.cap.is_some_and(|c| p.chaos > c) }

/// The read before, to hold against.
#[derive(Clone, Copy)]
pub struct Guard<'a> { pub before: Option<&'a Baseline>, pub now: i64 }

#[derive(Clone, Debug, PartialEq)]
pub struct Counted {
    pub chaos: f64,
    pub category: Category,
    pub graph: Option<Days>,
    pub variant: Option<String>,
    pub ninja: Option<f64>,
    /// Your own price.
    pub mine: bool,
    pub held: Option<(i64, Why)>,
    /// poe.ninja's, and to be trusted from now on.
    pub solid: bool,
    pub released: Option<i64>,
}
/// `ignored`: it counts for nothing, so it's never held nor trusted.
pub fn count(i: &Item, key: &str, prices: &mut Prices, prefs: &Prefs, guard: Guard, ignored: bool) -> Option<Counted> {
    let p = prices.of(i);
    let ninja = p.as_ref().map(|p| p.chaos).filter(|c| *c > 0.);
    if let Some(own) = prefs.prices.get(key).filter(|c| c.is_finite() && **c >= 0.) {
        let (category, graph, variant) = p.map_or_else(|| (Category::of_frame(i.frame), None, None), |p| (p.category, p.graph.clone(), p.variant.clone()));
        return Some(Counted { chaos: *own, category, graph, variant, ninja, mine: true, held: None, solid: false, released: None });
    }
    let (p, ninja) = p.zip(ninja)?;
    let was = guard.before.and_then(|b| b.0.get(key));
    let held = if ignored { None } else { capped(ninja, &p, hold(ninja, &p, was, guard.now), was, guard.now) };
    Some(Counted {
        chaos: held.map_or(ninja, |h| h.chaos), category: p.category, graph: p.graph.clone(), variant: p.variant.clone(), ninja: Some(ninja), mine: false,
        held: held.map(|h| (h.since, h.why)),
        solid: held.is_none() && !ignored && !p.one_day,
        released: if held.is_none() && !ignored { released(ninja, &p, was, guard.now) } else { None },
    })
}
