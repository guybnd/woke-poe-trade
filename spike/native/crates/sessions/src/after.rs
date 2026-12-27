//! What is said of a map you just left: its time against the same map's in
//! the hour before it, else against your last maps. Ported from
//! session-story/chip.ts, as it was before that pop-up went.
use crate::maps::{self, MapRun, QUICK};
use woke_play::areas::Rules;

const HOUR: i64 = 3_600_000;
/// Its bars: this one, and so many of the same map before it.
const BARS: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Usual { /** The same map's runs in the hour before, and how many. */ Hour(f64, usize), /** Your last maps, whichever. */ Maps(f64) }
impl Usual { pub fn ms(self) -> f64 { match self { Usual::Hour(ms, _) | Usual::Maps(ms) => ms } } }

#[derive(Clone, Debug, PartialEq)]
pub struct After {
    pub run: MapRun,
    /// When you left it, by this PC's clock.
    pub at: i64,
    pub usual: Option<Usual>,
    /// The map before it: its name and its time.
    pub last: Option<(String, i64)>,
    /// The same map's times in the hour before, oldest first, and this one's.
    pub runs: Vec<i64>,
    /// The fastest in that hour, this one too.
    pub best: i64,
}
/// `recent`: the saved ones, newest first.
pub fn after(r: &Rules, run: MapRun, recent: &[MapRun], at: i64) -> After {
    let others: Vec<&MapRun> = recent.iter().filter(|m| m.key != run.key && m.map_ms > QUICK && m.entered_at < run.entered_at && !r.is_skipped(&m.name)).collect();
    let same: Vec<i64> = others.iter().filter(|m| m.name == run.name && run.entered_at - m.entered_at <= HOUR).map(|m| m.map_ms).collect();
    let usual = if same.is_empty() { maps::usual(r, others.iter().copied()).map(Usual::Maps) } else { Some(Usual::Hour(same.iter().sum::<i64>() as f64 / same.len() as f64, same.len())) };
    After {
        at, usual, last: others.first().map(|m| (m.name.clone(), m.map_ms)), best: same.iter().copied().fold(run.map_ms, i64::min),
        runs: same.iter().take(BARS).rev().copied().chain([run.map_ms]).collect(), run,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const T: i64 = 1_798_000_000_000;
    fn map(key: &str, name: &str, mins_ago: i64, secs: i64) -> MapRun { MapRun { key: key.into(), name: name.into(), entered_at: T - mins_ago * 60_000, map_ms: secs * 1000, ..MapRun::default() } }
    #[test]
    fn against_the_hour_or_your_last_maps() {
        for r in [Rules::poe1(), Rules::poe2(None)] {
            let run = map("a:9", "Strand", 0, 100);
            let hour = [map("b:1", "Dunes", 5, 50), map("a:8", "Strand", 10, 120), map("a:7", "Strand", 20, 80), map("a:6", "Strand", 25, 10), map("a:5", "Strand", 90, 60)];
            let a = after(&r, run.clone(), &hour, T);
            // Neither the quick look nor the one from before that hour.
            assert_eq!((a.usual, a.runs, a.best, a.last), (Some(Usual::Hour(100_000., 2)), vec![80_000, 120_000, 100_000], 80_000, Some(("Dunes".into(), 50_000))));
            let others = [map("a:9", "Strand", 0, 5), map("b:1", "Dunes", 5, 50), map("c:1", "Mesa", 10, 100), map("d:1", "Mesa", 20, 150)];
            let a = after(&r, run.clone(), &others, T);
            assert_eq!((a.usual, a.runs, a.best), (Some(Usual::Maps(100_000.)), vec![100_000], 100_000));
            // Too few to say what is usual.
            let a = after(&r, run.clone(), &others[..3], T);
            assert_eq!((a.usual, a.last), (None, Some(("Dunes".into(), 50_000))));
            assert_eq!(after(&r, run, &[], T).last, None);
        }
    }
    #[test]
    fn no_more_bars_than_there_is_room_for() {
        let many: Vec<MapRun> = (1..12).map(|i| map(&format!("a:{i}"), "Strand", i * 5, 100 + i)).collect();
        let a = after(&Rules::poe1(), map("a:0", "Strand", 0, 90), &many, T);
        assert_eq!(a.runs, [105_000, 104_000, 103_000, 102_000, 101_000, 90_000]);
        assert_eq!(a.usual.map(|u| match u { Usual::Hour(_, n) => n, Usual::Maps(_) => 0 }), Some(11));
    }
}
