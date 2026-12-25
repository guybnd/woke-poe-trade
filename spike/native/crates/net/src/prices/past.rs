//! What a price did over the last days, by the days there really is a price
//! for. A day without one is left out, never drawn as if nothing had moved.

use super::book::GRAPH_DAYS;
use super::trust::graph_chaos;

/// A price that many days ago.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Day {
    pub ago: usize,
    pub chaos: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Past {
    /// Oldest first, today last. Fewer than two: nothing to draw.
    pub days: Vec<Day>,
    /// From the first of them to today, in %.
    pub change: Option<f64>,
    /// How many days the change is over: fewer than asked for when the prices don't go back that far.
    covers: usize,
}

impl Past {
    pub fn covers(&self) -> usize { self.covers }
    pub fn line(&self) -> Vec<f64> { self.days.iter().map(|d| d.chaos).collect() }
    /// "7d", or "2d" when that is all there is.
    pub fn short(&self) -> String { format!("{}d", self.covers()) }
}

/// "3 days", "1 day".
pub fn days_text(n: usize) -> String { if n == 1 { "1 day".into() } else { format!("{n} days") } }

/// poe.ninja's 7 prices are 6 days apart and called a week, so a week starts at the first of them.
pub const WEEK: usize = GRAPH_DAYS - 1;

/// The last `span` days of a row's line. PoE 1's all zeros is poe.ninja's
/// "not enough data"; in PoE 2 the line is the app's own record, and zeros are a price that held.
pub fn past(chaos: f64, graph: &[Option<f64>], span: usize, poe2: bool) -> Past {
    let tail = &graph[graph.len().saturating_sub(span + 1)..];
    let last = tail.len().saturating_sub(1);
    let days: Vec<Day> = graph_chaos(chaos, tail).into_iter().enumerate().filter_map(|(i, c)| Some(Day { ago: last - i, chaos: c? })).collect();
    let told = poe2 || graph.iter().flatten().any(|v| *v != 0.);
    // A line that starts above or below 0 is in % from a price older than any
    // it shows (poe.ninja only): its last value is still the week's change.
    if !poe2 && span >= WEEK && let Some(v) = tail.iter().flatten().next().filter(|_| !days.is_empty()) && *v != 0. {
        return Past { days, change: tail[last], covers: WEEK };
    }
    let since = days.first().filter(|d| told && d.ago > 0 && d.chaos > 0.);
    // A whole line says its own change: it's in % since its first price.
    let own = graph.last().copied().flatten().filter(|_| span >= WEEK);
    let change = since.map(|d| own.unwrap_or_else(|| {
        let part = |i: usize| 1. + tail[i].unwrap_or(0.) / 100.;
        (part(last) / part(last - d.ago) - 1.) * 100.
    }));
    let covers = days.first().map_or(0, |d| d.ago);
    Past { days, change, covers }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_days_with_a_price_count() {
        let two = [None, None, None, None, None, Some(0.), Some(10.)];
        let p = past(110., &two, WEEK, true);
        assert_eq!((p.days.len(), p.covers(), p.short()), (2, 1, "1d".into()));
        assert!((p.days[0].chaos - 100.).abs() < 1e-9 && (p.change.unwrap() - 10.).abs() < 1e-9);
        // Yesterday has none: a day's change can't be told.
        let gap = [Some(0.), None, None, Some(5.), None, None, Some(10.)];
        assert_eq!(past(110., &gap, 1, true).change, None);
        assert_eq!((past(110., &gap, 3, true).covers(), past(110., &gap, WEEK, true).covers()), (3, 6));
        // poe.ninja's week starts at a price it doesn't show: still its week's change.
        let one = [None, None, None, None, None, None, Some(18.)];
        assert_eq!((past(118., &one, WEEK, false).change, past(118., &one, WEEK, false).covers()), (Some(18.), WEEK));
        assert_eq!((past(118., &one, 3, false).change, past(118., &one, WEEK, true).change), (None, None));
        assert_eq!(past(1., &[], WEEK, true), Past::default());
        assert_eq!(past(1., &[Some(0.); 7], WEEK, true).change, Some(0.));
        assert_eq!(past(1., &[Some(0.); 7], WEEK, false).change, None);
    }
}
