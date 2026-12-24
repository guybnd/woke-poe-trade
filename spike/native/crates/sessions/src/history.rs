//! Map history as listed: a heading for each day with its totals, a line for
//! the character when it changes, then maps, stash reads and deaths outside
//! maps. Ported from session-story/history-days.ts and income.ts.
use crate::deaths::Death;
use crate::maps::{MapRun, QUICK};
use crate::rates;
use crate::spend::{Gain, shares};
use std::collections::{HashMap, HashSet};
use woke_play::areas::Rules;
use woke_play::clock::day_start;

/// What came in since the read before, and which maps that covers: reads are
/// too far apart to pin one on a map.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Income {
    pub at: i64,
    pub since: Option<i64>,
    /// What it adds to profit: a purchase 0 or less.
    pub chaos: f64,
    /// Chaos per divine at that read.
    pub rate: Option<f64>,
    pub spent: f64,
    pub purchase: bool,
    /// Those you came out of in between.
    pub maps: usize,
    pub per_hour: Option<f64>,
    /// PoE 2: your sales, not a stash read. How many, and how many without a price.
    pub sales: Option<(usize, usize)>,
}
pub(crate) fn left_between(maps: &[&MapRun], from: Option<i64>, to: i64) -> usize { from.map_or(0, |f| maps.iter().filter(|m| m.left_at > f && m.left_at <= to).count()) }
/// Newest first.
pub fn income(gains: &[Gain], maps: &[&MapRun]) -> Vec<Income> {
    let mut out: Vec<Income> = gains.iter().zip(shares(gains)).map(|(g, s)| Income {
        at: g.at, since: g.since, chaos: s.counted, spent: s.spent, purchase: g.is_purchase(),
        rate: g.net_divine.filter(|d| *d != 0.).map(|d| g.net_chaos / d),
        maps: left_between(maps, g.since, g.at),
        per_hour: rates::per_hour(s.counted, g.since.map_or(0, |s| g.at - s) as f64, rates::MIN_READ), sales: None,
    }).collect();
    out.sort_by_key(|i| std::cmp::Reverse(i.at));
    out
}

#[derive(Clone, Debug, PartialEq)]
pub enum Item<'a> { Map(&'a MapRun), Read(&'a Income), /** Outside the listed maps. */ Death(&'a Death) }
impl Item<'_> {
    /// Maps go by when you entered.
    pub fn at(&self) -> i64 { match self { Item::Map(m) => m.entered_at, Item::Read(r) => r.at, Item::Death(d) => d.at } }
}
/// Newest first.
pub fn interleave<'a>(maps: &[&'a MapRun], reads: &'a [Income], deaths: &[&'a Death]) -> Vec<Item<'a>> {
    let mut out: Vec<Item> = maps.iter().map(|m| Item::Map(m)).chain(reads.iter().map(Item::Read)).chain(deaths.iter().map(|d| Item::Death(d))).collect();
    out.sort_by_key(|i| std::cmp::Reverse(i.at()));
    out
}

#[derive(Clone, Debug, PartialEq)]
pub struct Day {
    /// Its local midnight.
    pub at: i64,
    /// Without vaults.
    pub maps: usize,
    pub avg_ms: Option<f64>,
    pub chaos: f64,
    pub reads: usize,
    /// Chaos per divine from the newest read that has one.
    pub rate: Option<f64>,
    /// Each read at its own rate; none when one has no rate.
    pub div: Option<f64>,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Line<'a> { Day(Day), /** At which map it changed. */ Char { at: i64, name: &'a str, class: Option<&'a str>, level: Option<i64> }, Item(Item<'a>) }

/// `shown`: how many items of open days are drawn. `totals`: what the headings
/// add up, the list before a filter. Also how many items come after the end.
pub fn with_days<'a>(r: &Rules, items: &[Item<'a>], shown: usize, folded: &HashSet<i64>, totals: &[Item]) -> (Vec<Line<'a>>, usize) {
    let mut days: HashMap<i64, (Day, i64, usize)> = HashMap::new();
    let mut starts: HashMap<i64, i64> = HashMap::new();
    // Neighbours share an hour, and a day begins on a quarter of one at least.
    let mut start_of = |at: i64| *starts.entry(at.div_euclid(900_000)).or_insert_with(|| day_start(at));
    let new = |at: i64| (Day { at, maps: 0, avg_ms: None, chaos: 0., reads: 0, rate: None, div: Some(0.) }, 0, 0);
    for it in totals {
        let at = start_of(it.at());
        let (day, ms, timed) = days.entry(at).or_insert_with(|| new(at));
        match it {
            Item::Read(i) => {
                let rate = i.rate.filter(|r| *r != 0.);
                day.chaos += i.chaos;
                day.reads += 1;
                if day.rate.is_none() { day.rate = rate }
                day.div = day.div.zip(rate).map(|(d, r)| d + i.chaos / r);
            }
            Item::Map(m) if !r.is_skipped(&m.name) => {
                day.maps += 1;
                if m.map_ms > QUICK { *ms += m.map_ms; *timed += 1 }
            }
            _ => {}
        }
    }
    for (day, ms, n) in days.values_mut() { if *n > 0 { day.avg_ms = Some(*ms as f64 / *n as f64) } }

    let (mut lines, mut drawn, mut more, mut cut) = (vec![], 0, 0, false);
    let (mut today, mut last): (Option<i64>, Option<&str>) = (None, None);
    for it in items {
        let at = start_of(it.at());
        let open = !folded.contains(&at);
        // Past the end nothing is drawn, folded days after it neither.
        if cut || open && drawn >= shown {
            (cut, more) = (true, more + 1);
            continue
        }
        if today != Some(at) {
            // One with only listed vaults still has its heading.
            lines.push(Line::Day(days.entry(at).or_insert_with(|| new(at)).0.clone()));
            (today, last) = (Some(at), None);
        }
        if !open { continue }
        if let Item::Map(m) = it && let Some(name) = m.char.as_deref().filter(|c| !c.is_empty() && Some(*c) != last) {
            last = Some(name);
            lines.push(Line::Char { at: it.at(), name, class: m.class_name.as_deref(), level: m.char_level.map(|l| l + m.levels_gained) });
        }
        lines.push(Line::Item(it.clone()));
        drawn += 1;
    }
    (lines, more)
}
/// Where one falls among the drawn items of open days, to page to it.
pub fn open_index(items: &[Item], folded: &HashSet<i64>, is: impl Fn(&Item) -> bool) -> Option<usize> { items.iter().filter(|i| !folded.contains(&day_start(i.at()))).position(is) }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone { Fast, Slow, /** Within 5% of the usual. */ Even }
/// A map against your usual time for it. The bar's place is in % of its track,
/// with the usual in the middle and half of it on each side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pace { pub usual_ms: f64, /** Below 0 is faster. */ pub diff_ms: f64, pub tone: Tone, pub left: f64, pub width: f64 }
pub fn pace(map_ms: i64, usual_ms: Option<f64>) -> Option<Pace> {
    let usual_ms = usual_ms.filter(|u| *u > 0. && map_ms > QUICK)?;
    let diff_ms = map_ms as f64 - usual_ms;
    let share = diff_ms / usual_ms;
    let width = (share.abs() * 100.).min(50.);
    let (tone, left, width) = if share.abs() < 0.05 { (Tone::Even, 49., 2.) } else if share < 0. { (Tone::Fast, 50. - width, width) } else { (Tone::Slow, 50., width) };
    Some(Pace { usual_ms, diff_ms, tone, left, width })
}
