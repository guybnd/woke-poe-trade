//! After a search, a tighter range can be checked against the listings already
//! loaded. Anything the old search couldn't have returned needs a new one.

use super::columns::{Column, ListedStats, StatRow, stat_column};
use serde_json::Value;

/// One live row's range and tick, to build a request with in place of its own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Change {
    /// The row's place in the list.
    pub row: usize,
    pub disabled: bool,
    pub min: Option<f64>,
    pub max: Option<f64>,
}

/// A row that filters here.
#[derive(Clone, Debug)]
pub struct Check {
    pub row: usize,
    pub column: Column,
    pub min: Option<f64>,
    pub max: Option<f64>,
    /// Newly ticked: the trade site would only return listings that have it.
    pub required: bool,
}

#[derive(Clone, Debug)]
pub enum Results {
    /// The filters search for exactly what's on screen.
    Current,
    /// Only tighter ranges.
    Narrowed(Vec<Check>),
    /// Search again.
    Stale,
}

/// Listing numbers are read from text; a filter's can carry float noise.
const EPS: f64 = 1e-6;

fn change(row: usize, r: &StatRow) -> Change {
    Change { row, disabled: r.disabled, min: r.roll.and_then(|r| r.min), max: r.roll.and_then(|r| r.max) }
}

/// How the live filters relate to the search on screen. `searched_query`: the
/// request it sent; `searched`: its rows then. `query` builds the request of
/// the live filters with these changes, or None when it can't.
pub fn compare(searched_query: Option<&str>, searched: &[StatRow], live: &[StatRow], query: impl Fn(&[Change]) -> Option<String>) -> Results {
    let (Some(now), Some(before)) = (query(&[]), searched_query) else { return Results::Stale };
    if now == before {
        return Results::Current;
    }
    if live.len() != searched.len() {
        return Results::Stale;
    }
    let changed: Vec<Change> = live
        .iter()
        .zip(searched)
        .enumerate()
        .filter(|(i, (row, old))| {
            !row.is_group && !old.is_group && row.stat_ref == old.stat_ref && row.trade_id == old.trade_id && change(*i, row) != change(*i, old)
        })
        .map(|(i, (_, old))| change(i, old))
        .collect();
    // Anything else that differs (another filter, a group, a swap pick) needs a search.
    if changed.is_empty() || query(&changed).as_deref() != Some(before) {
        return Results::Stale;
    }

    let mut checks = vec![];
    for old in changed {
        let row = &live[old.row];
        if row.disabled {
            if !old.disabled {
                return Results::Stale; // unticked: listings without it were never loaded
            }
            continue;
        }
        let Some(roll) = row.roll.filter(|_| !row.not && !row.has_option) else { return Results::Stale };
        if !old.disabled {
            let wider_low = old.min.is_some_and(|o| roll.min.is_none_or(|n| n < o - EPS));
            let wider_high = old.max.is_some_and(|o| roll.max.is_none_or(|n| n > o + EPS));
            if wider_low || wider_high {
                return Results::Stale;
            }
        }
        // A number the search doesn't send can't be checked either way.
        if query(&[old]).as_deref() == Some(&now) {
            continue;
        }
        let Some(column) = stat_column(0, row).filter(|c| c.can_filter(row.trade_id.len())) else { return Results::Stale };
        // Newly ticked with a number the search ignores: only having the stat counts.
        let sent = !old.disabled || query(&[Change { min: None, max: None, ..change(old.row, row) }]).as_deref() != Some(&now);
        checks.push(Check {
            row: old.row,
            column,
            min: roll.min.filter(|_| sent),
            max: roll.max.filter(|_| sent),
            required: old.disabled,
        });
    }
    // Only numbers the search ignores changed: it would return the same listings.
    if checks.is_empty() { Results::Current } else { Results::Narrowed(checks) }
}

/// Whether a loaded listing would still come back with the tighter ranges.
pub fn fits(checks: &[Check], item: &Value, stats: &ListedStats, poe2: bool) -> bool {
    checks.iter().all(|c| match c.column.value(item, stats, poe2) {
        // The old search already asked for it, so an unreadable number isn't a miss.
        None => !c.required,
        Some(v) => c.min.is_none_or(|m| v >= m - EPS) && c.max.is_none_or(|m| v <= m + EPS),
    })
}
