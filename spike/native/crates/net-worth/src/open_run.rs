//! All the Runs tab says of one run, worked out in one go. Ported from
//! RunsView.vue's sums.
use crate::ledger::Point;
use crate::outside::{self, Outside, of_tally};

use crate::feature::Shown;
use crate::runs::{Run, Tally, Totals, is_map_cost, rated_ms};
use crate::sale::{Rates, Sale};
use crate::summary::{Came, Summary, summarize};
use crate::value::Worth;
use std::sync::Arc;
use woke_sessions::rates::{MIN_RUN, RateTime, per_hour};

#[derive(Clone, Debug)]
pub struct OpenRun {
    pub run: Run,
    /// Its maps and time, once read.
    pub shown: Option<Arc<Shown>>,
    pub outside: Outside,
    pub totals: Totals,
    /// Over the time the setting counts.
    pub per_hour: Option<f64>,
    pub time: RateTime,
    /// The stash's rows that are what a map takes, beside those the run marked.
    pub also: Vec<Arc<str>>,
}
/// What a run is worked out from.
pub struct From<'a> { pub points: &'a [Point], pub sales: &'a [Sale], pub rates: &'a Rates, pub worth: Option<&'a Worth>, pub shown: Option<Arc<Shown>>, pub time: RateTime, pub now: i64 }

impl OpenRun {
    pub fn of(run: Run, f: From) -> OpenRun {
        let shown = f.shown.filter(|s| s.id == run.id);
        let last = f.points.last().map(|p| p.at);
        let outside = outside::of(&run, f.sales, f.rates);
        let also: Vec<Arc<str>> = f.worth.iter().flat_map(|w| &w.lines).filter(|l| is_map_cost(&l.name, Some(l.category))).map(|l| l.key.clone()).collect();
        // The map log's count and the game log's own, the larger.
        let spent = shown.as_ref().and_then(|s| s.spent);
        let (maps, fights) = run.counts(shown.as_ref().map(|s| ((s.maps.len() as f64).max(spent.map_or(0., |s| s.maps)), spent.map_or(0., |s| s.fights))));
        let totals = run.totals(f.points, maps, fights, f.now.max(last.unwrap_or(0)), &refs(&also), outside.sums());
        let clock = (run.stopped_at.or(last).unwrap_or(run.start_at) - run.start_at).max(0) as f64;
        let per_hour = per_hour(totals.profit, rated_ms(spent.map(|s| s.time), clock, f.time, run.craft()), MIN_RUN);
        OpenRun { shown, outside, totals, per_hour, time: f.time, also, run }
    }
    pub fn summary(&self, done: &[Run], money: &dyn Fn(f64) -> String) -> Summary {
        let (t, spent) = (&self.totals, self.shown.as_ref().and_then(|s| s.spent));
        let came = Came { profit: t.profit, per_map: t.per_map, per_hour: self.per_hour, cost_per_map: t.cost_per_map, runs: t.runs(), time: spent.map(|s| s.time).or(self.run.done.as_ref().and_then(|d| d.time)) };
        summarize(&self.run, done, self.shown.as_ref().map_or(vec![], |s| s.maps.clone()), &came, self.time, &refs(&self.also), money)
    }
}
fn refs(l: &[Arc<str>]) -> Vec<&str> { l.iter().map(|k| &**k).collect() }

/// An item that came in, was made or was used up, as its row shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct Moved {
    /// The tally's.
    pub key: String,
    pub name: String,
    pub icon: String,
    pub count: f64,
    /// None: made, and you haven't priced it.
    pub chaos: Option<f64>,
    /// How many, and their sum, came of sales from before the run. What came in
    /// is shown without them; what was used up is shown whole, and they go on top.
    pub before: Option<(f64, f64)>,
    pub out: bool,
    pub edited: bool,
}
/// A run's two columns: in less out is its profit.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Flow {
    pub came: Vec<Moved>,
    pub used: Vec<Moved>,
    pub made: Vec<Moved>,
    pub in_sum: f64,
    pub out_sum: f64,
    /// Taken off the profit with no row of its own. 0 when it's next to nothing.
    pub other: f64,
}
fn hundredths(n: f64) -> f64 { woke_net::js::round(n * 100.) / 100. }
impl Flow {
    pub fn of(o: &OpenRun, divine: Option<f64>) -> Flow {
        let (run, t, rows, before) = (&o.run, &o.totals, o.run.rows(), o.outside.before_by_key());
        let row = |k: &str, l: &Tally| {
            let e = run.edits.get(&of_tally(k)).copied().unwrap_or_default();
            // One left out keeps its number as it was read.
            let chaos = if e.out { l.chaos() } else { l.worth(Some(&e)) };
            Moved { key: k.into(), name: l.name.clone(), icon: l.icon.clone(), count: e.count.unwrap_or(l.net().abs()), chaos: Some(chaos.abs()), before: before.get(k).copied().filter(|_| !e.out), out: e.out, edited: e.priced() }
        };
        let came: Vec<Moved> = rows.came.iter().map(|(k, l)| {
            let r = row(k, l);
            let Some((n, sum)) = r.before else { return r };
            // They can't take more than there is.
            let all = r.chaos.unwrap_or(0.);
            let took = all.min(sum);
            let n = hundredths(if sum > 0. { n * took / sum } else { n });
            Moved { count: hundredths(r.count - n).max(0.), chaos: Some(all - took), before: Some((n, took)), ..r }
        }).collect();
        // One whose price of yours made a loss a gain is no use of it.
        let mut out_sum = t.cost + t.once;
        let used: Vec<Moved> = rows.used.iter().map(|(k, l)| {
            let r = row(k, l);
            if !r.out { out_sum += (-l.worth(run.edits.get(&of_tally(k)))).max(0.) + r.before.map_or(0., |b| b.1) }
            Moved { before: r.before.map(|b| (hundredths(b.0), b.1)), ..r }
        }).collect();
        let made: Vec<Moved> = rows.made.iter().filter(|_| run.craft()).map(|(k, l)| { let r = row(k, l); Moved { chaos: r.chaos.filter(|_| r.edited && !r.out), ..r } }).collect();
        let by_hand = |is_in: bool| run.manual.iter().filter(|m| m.is_in() == is_in).map(crate::runs::Manual::worth).sum::<f64>();
        out_sum += by_hand(false);
        let in_sum = came.iter().chain(&made).filter(|r| !r.out).filter_map(|r| r.chaos).sum::<f64>() + by_hand(true);
        let rest = in_sum - out_sum - t.profit;
        let other = if !run.craft() && rest.abs() >= (0.1 * divine.unwrap_or(0.)).max(1.) { rest } else { 0. };
        Flow { came, used, made, in_sum, out_sum: out_sum + other, other }
    }
    pub fn changed(&self) -> usize { self.came.iter().chain(&self.used).chain(&self.made).filter(|r| r.out || r.edited).count() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::outside::Edit;
    use crate::sale::Price;

    fn tally(name: &str, added: f64, removed: f64, each: f64) -> (String, Tally) { (name.into(), Tally { name: name.into(), added, removed, added_chaos: added * each, removed_chaos: removed * each, ..Tally::default() }) }
    #[test]
    fn in_less_out_is_the_profit() {
        let mut run = Run { tally: [tally("Divine Orb", 5., 0., 200.), tally("Chaos Orb", 10., 110., 1.), tally("Ambush Scarab", 0., 20., 5.), tally("The Doctor", 1., 0., 1500.), tally("Maven's Orb", 1., 0., 90.)].into(), ..Run::new("r".into(), "L", "Maps", 1000) };
        run.edits.insert(of_tally("The Doctor"), Edit { out: true, ..Edit::default() });
        run.edits.insert(of_tally("Maven's Orb"), Edit { each: Some(100.), ..Edit::default() });
        // Two divines and 40 chaos of them were from before it.
        let sale = |id: &str, amount: f64, currency: &str| Sale { id: id.into(), at: 1500, price: Price { amount, currency: currency.into() }, stack: 1., ..Sale::default() };
        run.start_listings = vec!["a".into(), "b".into()];
        for (c, n) in [("divine", 5.), ("chaos", 40.)] { run.arrivals.push(crate::outside::Arrival { at: 2000, c: c.into(), n }) }
        let sales = [sale("a", 2., "divine"), sale("b", 40., "chaos")];
        let rates = Rates { of: [("divine".to_string(), 200.), ("chaos".into(), 1.)].into(), ..Rates::default() };
        let points = [1000, 2000].map(|at| Point { at, net_chaos: (at > 1000).then_some(1000. - 100. - 100. + 1500. + 90.), ..Point::default() });
        let o = OpenRun::of(run, From { points: &points, sales: &sales, rates: &rates, worth: None, shown: None, time: RateTime::All, now: 3000 });
        let f = Flow::of(&o, Some(200.));
        assert_eq!(o.totals.profit, 460.);
        assert_eq!((f.in_sum, f.out_sum, f.other), (700., 240., 0.));
        let divines = f.came.iter().find(|r| r.key == "Divine Orb").unwrap();
        assert_eq!((divines.count, divines.chaos, divines.before), (3., Some(600.), Some((2., 400.))));
        let chaos = f.used.iter().find(|r| r.key == "Chaos Orb").unwrap();
        assert_eq!((chaos.count, chaos.chaos, chaos.before), (100., Some(100.), Some((40., 40.))), "a hundred less, though 40 came");
        assert_eq!(f.came.iter().find(|r| r.key == "The Doctor").unwrap().chaos, Some(1500.), "left out, it still says what it was");
        assert_eq!(f.changed(), 2);
    }
}
