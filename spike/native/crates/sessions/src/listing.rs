//! Map history as the window lists it: which maps are in the range, what the
//! filter leaves, the four totals over them, and the rows with their pace and
//! deaths. Ported from session-story/MapHistory.vue.
use crate::deaths::{Death, Deaths};
use crate::history::{self, Day, Income, Item, Line, Pace};
use crate::maps::{MapRun, QUICK, usual_for};
use crate::sales::{self, Sold};
use crate::spend::Gain;
use crate::totals::Range;
use std::collections::{HashMap, HashSet};
use woke_clock::day_start;
use woke_play::areas::Rules;

/// Rows of open days drawn at first, and so many more a click.
pub const PAGE: usize = 100;
/// Your usual time for a map is looked for in so many before it.
const LOOKBACK: usize = 120;
const WEEK: i64 = 7 * 86_400_000;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Filter { #[default] All, /** A mechanic met in it. */ Met(String), Death }
/// What the player chose in the window.
#[derive(Clone, Debug, PartialEq)]
pub struct Pick {
    pub range: Range,
    /// Vaults and other areas that count for nothing are listed too.
    pub vaults: bool,
    pub filter: Filter,
    /// Days opened or folded by hand: the newest starts open, the others folded.
    pub flipped: HashSet<i64>,
    pub rows: usize,
}
impl Default for Pick { fn default() -> Pick { Pick { range: Range::League, vaults: false, filter: Filter::All, flipped: HashSet::new(), rows: PAGE } } }
/// What there is to list.
#[derive(Clone, Copy)]
pub struct Kept<'a> {
    pub rules: &'a Rules,
    pub league: &'a str,
    /// Every saved one, newest first.
    pub maps: &'a [MapRun],
    pub deaths: &'a Deaths,
    pub gains: &'a [Gain],
    /// PoE 2's sales, in place of stash reads.
    pub sold: Option<&'a [Sold]>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Row {
    Day { day: Day, open: bool },
    Char { name: String, class: Option<String>, level: Option<i64> },
    Read(Income),
    /// Outside the listed maps.
    Death(Death),
    Map { map: MapRun, /** Not counted. */ vault: bool, pace: Option<Pace>, /** Oldest first. */ deaths: Vec<Death> },
}
impl Row {
    /// What unfolds goes by: a map's instance, or a death.
    pub fn key(&self) -> Option<&str> { match self { Row::Map { map, .. } => Some(&map.key), Row::Death(d) => Some(&d.id), _ => None } }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Listing {
    /// Of all in the range, whatever the filter leaves.
    pub maps: usize,
    pub avg_ms: Option<f64>,
    pub deaths: i64,
    /// How many maps those were in.
    pub died_in: usize,
    pub vaults: usize,
    /// Mechanics met most, with in how many maps.
    pub met: Vec<(String, usize)>,
    /// The filter still in force: one that nothing is left of lets go.
    pub filter: Filter,
    pub rows: Vec<Row>,
    /// Older ones that aren't in `rows`.
    pub more: usize,
    /// Nothing at all in the range.
    pub empty: bool,
}
pub fn in_range(at: i64, range: Range, now: i64) -> bool { range != Range::Week || at >= now - WEEK }
/// Where a death is listed. A logbook or a vault is a row, but no map to the death log.
fn row_key(d: &Death) -> &str { d.row_key.as_deref().or(d.run_key.as_deref()).unwrap_or(&d.key) }

struct Found<'a> { shown: Vec<&'a MapRun>, reads: Vec<Income>, loose: Vec<&'a Death>, counted: Vec<&'a MapRun>, filter: Filter, met: Vec<(String, usize)> }
impl<'a> Found<'a> {
    fn new(k: Kept<'a>, p: &Pick, now: i64) -> Found<'a> {
        // Saved before leagues were noted, one counts as this one's.
        let mine = |m: &MapRun| (p.range == Range::All || m.league.as_deref().is_none_or(|l| l.is_empty() || l == k.league)) && in_range(m.entered_at, p.range, now);
        let inside: Vec<&MapRun> = k.maps.iter().filter(|m| mine(m)).collect();
        let counted: Vec<&MapRun> = inside.iter().copied().filter(|m| !k.rules.is_skipped(&m.name)).collect();
        let mut met: Vec<(String, usize)> = vec![];
        for m in &counted {
            for (i, n) in m.npcs.iter().enumerate() {
                if m.npcs[..i].contains(n) { continue }
                match met.iter_mut().find(|x| x.0 == *n) { Some(x) => x.1 += 1, None => met.push((n.clone(), 1)) }
            }
        }
        met.sort_by_key(|m| std::cmp::Reverse(m.1));
        met.truncate(6);
        let filter = match &p.filter {
            Filter::Met(n) if !met.iter().any(|m| m.0 == *n) => Filter::All,
            Filter::Death if !counted.iter().any(|m| m.deaths > 0) => Filter::All,
            f => f.clone(),
        };
        let shown = if p.vaults { inside.clone() } else { counted.clone() }.into_iter().filter(|m| match &filter { Filter::All => true, Filter::Met(n) => m.npcs.contains(n), Filter::Death => m.deaths > 0 }).collect();
        let mut reads = match k.sold { Some(s) => sales::rows(s, &sales::of_league(&counted, Some(k.league))), None => history::income(k.gains, &counted) };
        reads.retain(|r| in_range(r.at, p.range, now));
        // A death in a map of another league or range stays out with its map. Deaths
        // don't say their league: this one's are those since the last map of another.
        let known: HashSet<&str> = k.maps.iter().map(|m| m.key.as_str()).collect();
        let vaults: HashSet<&str> = inside.iter().filter(|m| k.rules.is_skipped(&m.name)).map(|m| m.key.as_str()).collect();
        let since = if p.range == Range::All { 0 } else { k.maps.iter().filter(|m| !mine(m)).map(|m| m.entered_at).fold(0, i64::max) };
        // A mechanic's filter is about maps.
        let loose = if matches!(filter, Filter::Met(_)) { vec![] } else {
            k.deaths.deaths.iter().filter(|d| d.at > since && in_range(d.at, p.range, now) && (!known.contains(row_key(d)) || !p.vaults && vaults.contains(row_key(d)))).collect()
        };
        Found { shown, reads, loose, counted, filter, met }
    }
}
fn folded(items: &[Item], flipped: &HashSet<i64>) -> HashSet<i64> {
    let newest = items.first().map(|i| day_start(i.at()));
    let days: HashSet<i64> = items.iter().map(|i| day_start(i.at())).collect();
    days.into_iter().filter(|d| (Some(*d) != newest) != flipped.contains(d)).collect()
}
pub fn list(k: Kept, p: &Pick, now: i64) -> Listing {
    let f = Found::new(k, p, now);
    let items = history::interleave(&f.shown, &f.reads, &f.loose);
    // The headings add up the whole day, whatever the filter.
    let totals = history::interleave(&f.counted, &f.reads, &[]);
    let folded = folded(&items, &p.flipped);
    let (lines, more) = history::with_days(k.rules, &items, p.rows, &folded, &totals);
    let mut deaths: HashMap<&str, Vec<Death>> = HashMap::new();
    for d in k.deaths.deaths.iter().rev() { deaths.entry(row_key(d)).or_default().push(d.clone()) }
    let at: HashMap<&str, usize> = k.maps.iter().enumerate().map(|(i, m)| (m.key.as_str(), i)).collect();
    let rows = lines.into_iter().map(|l| match l {
        Line::Day(day) => Row::Day { open: !folded.contains(&day.at), day },
        Line::Char { name, class, level, .. } => Row::Char { name: name.into(), class: class.map(Into::into), level },
        Line::Item(Item::Read(r)) => Row::Read(r.clone()),
        Line::Item(Item::Death(d)) => Row::Death(d.clone()),
        Line::Item(Item::Map(m)) => {
            let vault = k.rules.is_skipped(&m.name);
            let older = k.maps.get(at[m.key.as_str()] + 1..).unwrap_or(&[]);
            let pace = if vault { None } else { history::pace(m.map_ms, usual_for(k.rules, m, &older[..older.len().min(LOOKBACK)])) };
            Row::Map { map: m.clone(), vault, pace, deaths: deaths.get(m.key.as_str()).cloned().unwrap_or_default() }
        }
    }).collect();
    let timed: Vec<i64> = f.counted.iter().map(|m| m.map_ms).filter(|ms| *ms > QUICK).collect();
    let inside = k.maps.iter().filter(|m| (p.range == Range::All || m.league.as_deref().is_none_or(|l| l.is_empty() || l == k.league)) && in_range(m.entered_at, p.range, now)).count();
    Listing {
        maps: f.counted.len(), avg_ms: (!timed.is_empty()).then(|| timed.iter().sum::<i64>() as f64 / timed.len() as f64),
        deaths: f.counted.iter().map(|m| m.deaths).sum(), died_in: f.counted.iter().filter(|m| m.deaths > 0).count(), vaults: inside - f.counted.len(),
        empty: inside == 0 && f.loose.is_empty() && f.filter == Filter::All, met: f.met, filter: f.filter, rows, more,
    }
}

/// Why a picked map has no row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Away { /** Outside the range or the league. */ Range, /** It's saved when the next one starts. */ Later }
/// Makes room for the map entered then: its filter lets go, its day opens and
/// the page reaches it. Its key, or why it isn't there.
pub fn reveal(k: Kept, p: &mut Pick, entered: i64, now: i64) -> Result<String, Away> {
    let is = |i: &Item| matches!(i, Item::Map(m) if m.entered_at == entered);
    let mut f = Found::new(k, p, now);
    if !f.shown.iter().any(|m| m.entered_at == entered) && p.filter != Filter::All {
        let was = std::mem::take(&mut p.filter);
        f = Found::new(k, p, now);
        // It's no use without it either.
        if !f.shown.iter().any(|m| m.entered_at == entered) { p.filter = was }
    }
    let items = history::interleave(&f.shown, &f.reads, &f.loose);
    let Some(Item::Map(m)) = items.iter().find(|i| is(i)) else {
        return Err(if k.maps.iter().any(|m| m.entered_at == entered) || !in_range(entered, p.range, now) { Away::Range } else { Away::Later })
    };
    let day = day_start(entered);
    if folded(&items, &p.flipped).contains(&day) && !p.flipped.remove(&day) { p.flipped.insert(day); }
    if let Some(i) = history::open_index(&items, &folded(&items, &p.flipped), is) && i >= p.rows { p.rows = i + PAGE }
    Ok(m.key.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    const NOW: i64 = 1_798_000_000_000;
    const HOUR: i64 = 3_600_000;
    fn map(key: &str, name: &str, ago: i64, league: Option<&str>) -> MapRun {
        let at = NOW - ago * HOUR;
        MapRun { key: key.into(), name: name.into(), area_level: 83, entered_at: at, left_at: at + 200_000, map_ms: 200_000, league: league.map(Into::into), ..MapRun::default() }
    }
    fn died(key: &str, ago: i64) -> Death { Death { id: format!("{ago}:Zed"), at: NOW - ago * HOUR, key: key.into(), run_key: Some(key.into()), ..Death::default() } }
    fn keys(l: &Listing) -> Vec<&str> { l.rows.iter().filter_map(Row::key).collect() }

    #[test]
    fn a_range_and_its_league() {
        let rules = Rules::poe1();
        let maps = [map("a:1", "Strand", 1, Some("Mirage")), map("b:1", "Dunes", 2, None), map("c:1", "Mesa", 3, Some("Old")), map("d:1", "Mesa", 24 * 9, Some("Mirage"))];
        let mut deaths = Deaths::default();
        deaths.deaths = vec![died("x:1", 1), died("a:1", 1), died("y:1", 4)];
        let k = Kept { rules: &rules, league: "Mirage", maps: &maps, deaths: &deaths, gains: &[], sold: None };
        let mut p = Pick { flipped: [day_start(maps[3].entered_at)].into(), ..Pick::default() };
        let l = list(k, &p, NOW);
        // Another league's map takes its deaths with it, and those before it.
        assert_eq!((l.maps, l.avg_ms, keys(&l)), (3, Some(200_000.), vec!["a:1", "1:Zed", "b:1", "d:1"]));
        p.range = Range::Week;
        assert_eq!(list(k, &p, NOW).maps, 2);
        p.range = Range::All;
        assert_eq!(list(k, &p, NOW).maps, 4);
    }
    #[test]
    fn a_filter_and_the_picked_map_it_hides() {
        let rules = Rules::poe1();
        let mut maps: Vec<MapRun> = (0..300).map(|i| map(&format!("m:{i}"), "Strand", i, None)).collect();
        maps[1].npcs = vec!["Alva".into(), "Alva".into()];
        maps[2].deaths = 2;
        let deaths = Deaths::default();
        let k = Kept { rules: &rules, league: "Mirage", maps: &maps, deaths: &deaths, gains: &[], sold: None };
        let mut p = Pick { filter: Filter::Met("Alva".into()), ..Pick::default() };
        let l = list(k, &p, NOW);
        assert_eq!((keys(&l), l.maps, l.met.clone(), l.died_in), (vec!["m:1"], 300, vec![("Alva".into(), 1)], 1));
        // Its day opens, whatever was filtered.
        assert_eq!(reveal(k, &mut p, maps[250].entered_at, NOW), Ok("m:250".into()));
        assert_eq!(p.filter, Filter::All);
        assert!(keys(&list(k, &p, NOW)).contains(&"m:250"));
        assert_eq!(reveal(k, &mut p, NOW - 5, NOW), Err(Away::Later));
        p.range = Range::Week;
        assert_eq!(reveal(k, &mut p, maps[250].entered_at, NOW), Err(Away::Range));
        p.filter = Filter::Met("Niko".into());
        assert_eq!(list(k, &p, NOW).filter, Filter::All);
    }
}
