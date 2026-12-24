//! PoE 2 has no stash reads: what you sold on the trade site during a session
//! stands in for its loot. Ported from analytics/poe2/sales-income.ts.
use crate::history::{Income, left_between};
use crate::maps::MapRun;
use crate::night::{GAP, Night};
use std::collections::BTreeMap;

/// A sale, and what it was worth; none without a price for its currency.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sold { pub at: i64, pub chaos: Option<f64> }

/// From its start until it's over or the next one starts. The one going on
/// counts to its last line, as its per hour does.
pub fn window(n: &Night, next: Option<i64>, live: bool) -> (i64, i64) {
    let to = n.ended_at + if live { 1 } else { GAP };
    (n.started_at, next.map_or(to, |x| to.min(x)))
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Profit { pub chaos: f64, pub sales: usize, /** Not counted. */ pub unpriced: usize }
impl Profit {
    pub fn words(&self) -> String {
        let many = if self.sales == 1 { "sale" } else { "sales" };
        let left = if self.unpriced > 0 { format!(", {} without a price left out", self.unpriced) } else { String::new() };
        format!("From your sales on the trade site: {} {many} during this session{left}.\nPoE 2 has no stash reads, so what you sold stands in for your loot.", self.sales)
    }
}
pub fn profit(sold: &[Sold], (from, to): (i64, i64)) -> Option<Profit> {
    let mut p = Profit { chaos: 0., sales: 0, unpriced: 0 };
    for s in sold.iter().filter(|s| s.at >= from && s.at < to) {
        match s.chaos { Some(c) => { p.chaos += c; p.sales += 1 } None => p.unpriced += 1 }
    }
    (p.sales + p.unpriced > 0).then_some(p)
}

/// The sales between two maps as one row. No per hour: when it sold isn't when
/// you played for it. Those before the first map listed are other maps'.
pub fn rows(sold: &[Sold], maps: &[&MapRun]) -> Vec<Income> {
    let mut entered: Vec<i64> = maps.iter().map(|m| m.entered_at).collect();
    entered.sort_unstable();
    let Some(first) = entered.first().copied() else { return vec![] };
    let mut groups: BTreeMap<usize, Income> = BTreeMap::new();
    for s in sold.iter().filter(|s| s.at >= first) {
        let g = groups.entry(entered.partition_point(|e| *e <= s.at)).or_insert_with(|| Income { at: s.at, sales: Some((0, 0)), ..Income::default() });
        g.at = g.at.max(s.at);
        g.chaos += s.chaos.unwrap_or(0.);
        if let Some((all, unpriced)) = &mut g.sales { *all += 1; *unpriced += usize::from(s.chaos.is_none()) }
    }
    let mut since = None;
    let mut out: Vec<Income> = groups.into_values().map(|mut g| {
        (g.since, g.maps) = (since, left_between(maps, since, g.at));
        since = Some(g.at);
        g
    }).collect();
    out.reverse();
    out
}
/// The maps that count with one league's sales: its own, and those from before
/// leagues were noted.
pub fn of_league<'a>(maps: &[&'a MapRun], league: Option<&str>) -> Vec<&'a MapRun> {
    maps.iter().copied().filter(|m| m.league.as_deref().is_none_or(|l| l.is_empty() || Some(l) == league)).collect()
}
