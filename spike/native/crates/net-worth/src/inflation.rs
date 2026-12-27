//! What moving prices did to what you held, apart from what came and went: per
//! hour and "today" leave it out unless you count it. Ported from net-worth/inflation.ts.
use crate::ledger::{Point, unglitched};
use std::collections::HashMap;
use woke_core::js::truthy;

/// The switch is every tool's (`woke.inflation`).
pub fn counts(settings: &serde_json::Value) -> bool { settings["woke"]["inflation"] == true }
pub const TIP: &str = "Inflation: price moves on what you held, against divines";

/// 1 when either isn't known, or it at least doubled or halved: a bad price, no move.
pub fn ratio(before: Option<f64>, now: Option<f64>) -> f64 {
    let (Some(b), Some(n)) = (before.filter(|b| *b > 0.), now.filter(|n| *n > 0.)) else { return 1. };
    Some(n / b).filter(|r| *r > 0.5 && *r < 2.).unwrap_or(1.)
}
/// Each read's, by its time. In divines, given in chaos at the newest rate, so
/// that a divine going up and back adds to nothing.
pub fn by_read(points: &[Point]) -> HashMap<i64, f64> {
    let clean = unglitched(points);
    let newest = clean.iter().rev().find_map(|p| p.divine.filter(|d| *d > 0.));
    clean.windows(2).filter_map(|w| {
        let r = ratio(w[0].divine, w[1].divine);
        let moved = w[1].chaos - w[0].chaos * r - w[1].net_chaos?;
        Some((w[1].at, match (newest, w[1].divine) { (Some(n), Some(d)) if r != 1. => moved * n / d, _ => moved }))
    }).collect()
}
/// Only as much of each as the share of its time that counts, or what moved
/// overnight lands on the first minutes of play.
pub fn shared(moves: &HashMap<i64, f64>, times: &[i64], share: impl Fn(i64, i64) -> f64) -> HashMap<i64, f64> {
    times.windows(2).filter_map(|w| Some((w[1], moves.get(&w[1])? * share(w[0], w[1]).clamp(0., 1.)))).collect()
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Split { pub loot: f64, pub inflation: f64 }
/// In chaos, of the reads after `from`. None when they aren't all kept.
fn since(points: &[Point], from: i64, to: i64) -> Option<Split> {
    if points.first()?.at > from { return None }
    let moves = by_read(points);
    let mut s = Split::default();
    for p in points.iter().filter(|p| p.at > from && p.at <= to) {
        let Some(g) = p.gain() else { continue };
        s.loot += g;
        s.inflation += moves.get(&p.at).copied().unwrap_or(0.);
    }
    Some(s)
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Today { pub div: Option<f64>, /** In divines. None: the reads don't reach back, and `div` is all of the change. */ pub split: Option<Split> }
pub fn today(whole: Option<f64>, points: &[Point], from: Option<i64>, at: i64, divine: Option<f64>, with: bool) -> Today {
    let split = whole.and(from).zip(truthy(divine)).and_then(|(from, d)| since(points, from, at).map(|s| Split { loot: s.loot / d, inflation: s.inflation / d }));
    Today { div: split.map(|s| if with { s.loot + s.inflation } else { s.loot }).or(whole), split }
}
