//! The listings as table rows: one per seller and price, since a row is one
//! place to travel to.

use super::insight::DropReason;
use crate::js;
use crate::trade::listing::{AccountStatus, Grouped, Listing};
use serde::Serialize;
use std::collections::{HashMap, HashSet};

/// How stale a row reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AgeBand {
    Fresh,
    Aging,
    Stale,
}

/// The listed time's colour: under an hour, a day, a week, or older.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AgeTone {
    New,
    Day,
    Week,
    Old,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Row {
    /// Places in the list given; the first one's price and stats are the row's.
    pub members: Vec<usize>,
    /// Listings in the row, a seller's repeated ones counted.
    pub count: u32,
    pub sellers: usize,
    pub status: AccountStatus,
    /// By its freshest listing: one live listing is enough to buy.
    pub band: AgeBand,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tone: Option<AgeTone>,
    /// "2h" or "2h–25d".
    pub age_text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dropped: Option<DropReason>,
}

const HOUR: f64 = 3_600_000.0;
const DAY: f64 = 24.0 * HOUR;

pub fn age_band(age: Option<f64>) -> AgeBand {
    match age {
        Some(a) if a > 7.0 * DAY => AgeBand::Stale,
        Some(a) if a > DAY => AgeBand::Aging,
        _ => AgeBand::Fresh,
    }
}

/// The colour changes where the label does: "59m" is new, "1h" isn't.
pub fn age_tone(age: Option<f64>) -> Option<AgeTone> {
    Some(match age? {
        a if a < HOUR => AgeTone::New,
        a if a < DAY => AgeTone::Day,
        a if a <= 7.0 * DAY => AgeTone::Week,
        _ => AgeTone::Old,
    })
}

pub fn short_age(age: f64) -> String {
    let of = |unit: f64| (age / unit).floor();
    match age {
        _ if age < 60_000.0 => "now".into(),
        _ if age < HOUR => format!("{}m", of(60_000.0)),
        _ if age < DAY => format!("{}h", of(HOUR)),
        _ if age < 30.0 * DAY => format!("{}d", of(DAY)),
        _ => format!("{}mo", of(30.0 * DAY)),
    }
}

/// `detail`: whatever else a row shows
/// (item level, quality, columns); listings only share a row when it matches.
pub fn group(
    listings: &[Grouped],
    now: f64,
    dropped: &HashMap<String, DropReason>,
    detail: impl Fn(&Grouped) -> String,
) -> Vec<Row> {
    let mut groups: Vec<Vec<usize>> = vec![];
    let mut at = HashMap::new();
    for (i, g) in listings.iter().enumerate() {
        let l = &g.listing;
        let key = (
            (&l.account_name, l.price_amount.to_bits(), &l.price_currency),
            (l.has_fee, l.has_note, l.is_mine, dropped.get(&l.id), detail(g)),
        );
        let n = *at.entry(key).or_insert(groups.len());
        match groups.get_mut(n) {
            Some(members) => members.push(i),
            None => groups.push(vec![i]),
        }
    }
    groups.into_iter().map(|members| build(listings, members, now, dropped)).collect()
}

fn build(listings: &[Grouped], members: Vec<usize>, now: f64, dropped: &HashMap<String, DropReason>) -> Row {
    let rows = || members.iter().map(|i| &listings[*i]);
    let ages: Vec<f64> =
        rows().filter_map(|g| js::date_parse(g.listing.indexed_at.as_deref()?)).map(|t| (now - t).max(0.0)).collect();
    let youngest = ages.iter().copied().reduce(f64::min);
    let low = youngest.map(short_age).unwrap_or_default();
    let high = ages.iter().copied().reduce(f64::max).map(short_age).unwrap_or_default();
    Row {
        count: rows().map(|g| g.listed_times).sum(),
        sellers: rows().map(|g| &g.listing.account_name).collect::<HashSet<_>>().len(),
        status: rows().map(|g| g.listing.account_status).max().unwrap_or_default(),
        band: age_band(youngest),
        tone: age_tone(youngest),
        age_text: if low == high { low } else { format!("{low}–{high}") },
        dropped: dropped.get(&listings[members[0]].listing.id).copied(),
        members,
    }
}

impl Row {
    /// The row's hover.
    pub fn title(&self, lead: &Grouped) -> Option<String> {
        let mut lines = vec![];
        if let Some(why) = self.dropped {
            lines.push(format!("Ignored by the verdict: {}", why.label()));
        }
        if self.count > 1 {
            lines.push(format!("{} listings from {} {}", self.count, self.sellers, if self.sellers == 1 { "seller" } else { "sellers" }));
        }
        if self.band == AgeBand::Stale {
            lines.push(
                if lead.listing.has_fee {
                    "Instant buyout, unsold for over a week"
                } else {
                    "Every listing here is over a week old, so it may be gone"
                }
                .into(),
            );
        }
        (!lines.is_empty()).then(|| lines.join("\n"))
    }
}

/// Cheapest first by value: the trade site sorts by its own rates, so 150c can
/// come after 1 div. What can't be valued goes last, in the site's order.
/// Only for when the divine rate is known.
pub fn sort_by_value<T>(items: &mut [T], chaos_of: impl Fn(&T) -> Option<f64>) {
    items.sort_by(|a, b| {
        let v = |x: &T| chaos_of(x).unwrap_or(f64::INFINITY);
        v(a).total_cmp(&v(b))
    });
}

/// Each seller's cheapest, by place: what prices are worked out from, so one with many listings is still one opinion.
/// `chaos_of`: what it asks. Without a name, each is a seller of its own.
pub fn cheapest_of_each(listings: &[Listing], chaos_of: impl Fn(&Listing) -> Option<f64>) -> Vec<usize> {
    let mut best: HashMap<&str, (usize, f64)> = HashMap::new();
    let mut out = vec![];
    for (i, l) in listings.iter().enumerate() {
        let asks = chaos_of(l).unwrap_or(f64::INFINITY);
        match l.account_name.as_str() {
            "" => out.push(i),
            who => {
                let had = best.entry(who).or_insert((i, asks));
                if asks < had.1 { *had = (i, asks) }
            }
        }
    }
    out.extend(best.into_values().map(|b| b.0));
    out.sort_unstable();
    out
}

/// Rows the bulk toggle aims for before it stops loading pages.
pub const BULK_ENOUGH: usize = 10;

/// The bulk toggle: sellers with two or more copies at one price, a stack
/// counting as more than one. `kind`: what else copies must share.
pub fn bulk_only<'a>(listings: &'a [Grouped], kind: impl Fn(&Grouped) -> String) -> Vec<&'a Grouped> {
    bulk_keyed(listings, kind).into_iter().map(|(g, _)| g).collect()
}

type BulkKey<'a> = (&'a str, u64, &'a str, String);

fn bulk_keyed<'a>(listings: &'a [Grouped], kind: impl Fn(&Grouped) -> String) -> Vec<(&'a Grouped, BulkKey<'a>)> {
    let keyed: Vec<(&Grouped, BulkKey)> = listings
        .iter()
        .map(|g| (g, (g.listing.account_name.as_str(), g.listing.price_amount.to_bits(), g.listing.price_currency.as_str(), kind(g))))
        .collect();
    let mut copies: HashMap<&BulkKey, u32> = HashMap::new();
    for (g, k) in &keyed {
        *copies.entry(k).or_default() += g.listed_times;
    }
    let keep: Vec<bool> = keyed.iter().map(|(g, k)| g.listing.stack_size.unwrap_or(0.0) > 1.0 || copies[k] > 1).collect();
    keyed.into_iter().zip(keep).filter(|(_, k)| *k).map(|(g, _)| g).collect()
}

/// Sellers the toggle keeps: one per account, price and kind.
pub fn bulk_seller_count(listings: &[Grouped], kind: impl Fn(&Grouped) -> String) -> usize {
    bulk_keyed(listings, kind).into_iter().map(|(_, k)| k).collect::<HashSet<_>>().len()
}
