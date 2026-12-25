//! What the Prices tab says of a price that wants to move an item
//! (price-review.ts): how far, how sure, and its week.

use crate::js;
use crate::rows::Row as LootRow;
use crate::step_hold::{PriceReview, big_jump};
use std::cmp::Ordering;
use woke_net::prices::book::{PriceBook, Query, Row};
use woke_net::prices::past::{WEEK, past};
use woke_net::prices::trust::{self, Doubt, category_of_ns, graph_chaos};

const DAY_MS: f64 = 86_400_000.0;
/// Fewer listings than this (PoE 2 uniques) and the price is doubtful.
const SURE_LISTINGS: f64 = 5.0;

pub fn move_pct(was: f64, live: f64) -> f64 {
    if was > 0.0 { js::round((live / was - 1.0) * 100.0) } else { 0.0 }
}
/// "+40%", "−12%", "×3.5".
pub fn change_text(was: f64, live: f64) -> String {
    if !(was > 0.0) {
        return String::new();
    }
    let r = live / was;
    if r >= 3.0 {
        let r = if r < 10.0 { js::fixed(r, 1) } else if r < 100.0 { js::round(r) } else { js::precision(r, 2) };
        return format!("×{}", woke_net::js::locale(r));
    }
    let p = move_pct(was, live);
    if p > 0.0 { format!("+{}%", js::num(p)) } else if p < 0.0 { format!("\u{2212}{}%", js::num(-p)) } else { "0%".to_string() }
}
/// Dearest first.
pub fn by_worth(a: &PriceReview, b: &PriceReview) -> Ordering {
    b.live.total_cmp(&a.live).then_with(|| js::locale_cmp(&a.name, &b.name))
}
/// The most steps jumped first.
pub fn by_jump(a: &PriceReview, b: &PriceReview) -> Ordering {
    b.to.abs_diff(b.from).cmp(&a.to.abs_diff(a.from)).then_with(|| by_worth(a, b))
}

/// poe.ninja's own row for an item, and the namespace it's in.
fn ninja_row(name: &str, item: Option<&LootRow>, book: &PriceBook) -> Option<(Row, &'static str)> {
    if let Some(it) = item {
        if let (Some(level), Some(gift)) = (&it.level, &it.bt) {
            return book.find(&Query::new("ITEM", gift, Some(level))).map(|f| (f.row, "ITEM"));
        }
        if it.bt.is_some() || it.pool.is_some() {
            return None;
        }
        if let Some(top) = &it.top {
            return book.by_name("UNIQUE", top).map(|r| (r, "UNIQUE"));
        }
    }
    ["ITEM", "DIVINATION_CARD", "UNIQUE"].into_iter().find_map(|ns| Some((book.by_name(ns, name)?, ns)))
}
fn doubt(row: &(Row, &'static str), book: &PriceBook) -> Option<Doubt> {
    trust::doubt(&row.0, book.feed_days(), &[], category_of_ns(row.1), book.poe2)
}
fn why(row: &(Row, &'static str), doubt: Option<&Doubt>) -> Option<String> {
    if let Some(n) = row.0.list.filter(|n| *n < SURE_LISTINGS) {
        return Some(format!("{} listing{}", js::num(n), if n == 1.0 { "" } else { "s" }));
    }
    // Gaps in a PoE 1 week are common: they hold no move back.
    doubt.filter(|d| !matches!(d, Doubt::Thin(t) if t.vol.is_none())).map(|d| doubt_label(d).to_string())
}
/// Whether an item's price is one to ask about, for `HoldInput::doubt`.
pub fn doubtful(row: &LootRow, book: &PriceBook) -> bool {
    ninja_row(&row.name, Some(row), book).is_some_and(|r| why(&r, doubt(&r, book).as_ref()).is_some())
}
pub fn doubt_label(d: &Doubt) -> &'static str {
    match d {
        Doubt::Thin(_) => "thin market",
        Doubt::Spike { .. } => "sudden spike",
        Doubt::OneDay { .. } => "one day only",
        Doubt::Estimate { .. } => "estimate",
        Doubt::DropRate => "doubtful",
    }
}

/// How far to trust a move.
#[derive(Debug, Clone, PartialEq)]
pub struct MoveTrust {
    /// Its last days' prices, today last; empty when there are too few.
    pub week: Vec<f64>,
    /// How many days those go back, at most a week (7).
    pub days: usize,
    /// The unique the week is of, for a base that has several.
    pub week_of: Option<String>,
    pub doubt: Option<Doubt>,
    /// Why to doubt it, in a few words.
    pub why: Option<String>,
}
pub fn move_trust(m: &PriceReview, item: Option<&LootRow>, book: &PriceBook) -> MoveTrust {
    let row = ninja_row(&m.name, item, book);
    let (mut at, mut of) = (m.live, None);
    let graph = match &row {
        Some(r) => r.0.graph.clone(),
        None => {
            // A base with several uniques: the week of the dearest that counts.
            let us = item.and_then(|i| i.pool.as_ref()).map_or(&[][..], |p| &p.uniques);
            let any = us.iter().any(|u| u.counted && !u.out);
            let mut top: Option<&crate::economy::DropUnique> = None;
            for u in us.iter().filter(|u| !any || (u.counted && !u.out)) {
                if top.is_none_or(|t| u.chaos > t.chaos) {
                    top = Some(u);
                }
            }
            match top.filter(|t| t.chaos > 0.0).and_then(|t| Some((t, book.by_name("UNIQUE", &t.name)?))) {
                Some((t, r)) => {
                    at = t.chaos;
                    of = Some(t.name.to_string());
                    r.graph
                }
                None => vec![],
            }
        }
    };
    let mut week: Vec<f64> = graph_chaos(at, &graph).into_iter().flatten().filter(|v| *v > 0.0).collect();
    let days = match past(at, &graph, WEEK, book.poe2).covers() { WEEK => 7, n => n };
    if week.len() < 2 {
        week.clear();
        of = None;
    }
    let doubt = row.as_ref().and_then(|r| doubt(r, book));
    let why = row.as_ref().and_then(|r| why(r, doubt.as_ref()));
    MoveTrust { week, days, week_of: of, doubt, why }
}
/// The week went the other way than the move says.
pub fn week_against(week: &[f64], was: f64, live: f64) -> bool {
    match week {
        [first, .., last] if live != was => (last >= first) != (live > was),
        _ => false,
    }
}
/// Whether a move starts ticked in the list.
pub fn starts_ticked(m: &PriceReview, doubtful: bool) -> bool {
    !doubtful && m.to > 0
}
/// How far a price you kept has drifted from the market, once it's worth saying.
pub fn kept_drift(m: &PriceReview, now: f64) -> Option<f64> {
    if !(m.was > 0.0 && m.live > 0.0) || m.kept_at.is_none_or(|at| now - at < DAY_MS) {
        return None;
    }
    Some(m.was / m.live).filter(|r| *r >= 2.0 || *r <= 0.5)
}
pub fn drift_text(ratio: f64) -> String {
    if ratio >= 1.0 { format!("{}x the market", js::num(js::precision(ratio, 2))) } else { format!("{}% of the market", js::num(js::round(ratio * 100.0))) }
}
pub fn days_ago(at: f64, now: f64) -> String {
    match ((now - at) / DAY_MS).floor() {
        d if d < 1.0 => "today".to_string(),
        d if d == 1.0 => "yesterday".to_string(),
        d => format!("{} days ago", js::num(d)),
    }
}
/// Why a move needs a second look: its price's own doubt, else the rise.
pub fn doubt_why(m: &PriceReview, trust: &MoveTrust) -> String {
    if let Some(w) = &trust.why {
        return w.clone();
    }
    if big_jump(m.was, m.live) {
        return format!("{} jump", change_text(m.was, m.live));
    }
    trust.doubt.as_ref().map_or("price moved", doubt_label).to_string()
}
