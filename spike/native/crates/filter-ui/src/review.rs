//! The Price updates tab's lists (PriceReviewTab.vue, price-review.ts,
//! picks.ts), without a window.
use crate::move_log::{Logged, day_of};
use crate::parts::item::{frame_of, price_note_in};
use crate::price::Rates;
use std::cmp::Ordering;
use std::collections::HashMap;
use woke_loot::Str;
use woke_loot::cats::{Cat, Kind};
use woke_loot::compose::Built;
use woke_loot::js::{locale_cmp, num, round};
use woke_loot::price_review::{MoveTrust, by_jump, by_worth, kept_drift, move_trust, starts_ticked};
use woke_loot::rows::Row;
use woke_loot::step_hold::{PriceReview, StepMove, hold_key};
use woke_net::js::{civil_from_days, days_from_civil};
use woke_net::prices::book::PriceBook;
use woke_panel::chart::local;

/// What a line shows of the Loot tab's item.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Item {
    /// The item its picture and tooltip are of.
    pub art: Str,
    pub frame: &'static str,
    pub unique: bool,
    /// The unique a base's price is of, or how many it is the average of.
    pub top: Option<(Str, Option<usize>)>,
    pub note: Option<String>,
}
impl Item {
    fn of(r: &Row, rates: &Rates) -> Item {
        let unique = r.cat.kind() == Kind::Uniques;
        Item { art: r.top.as_ref().or(r.bt.as_ref()).unwrap_or(&r.name).clone(), frame: frame_of(r), unique, top: if unique { top_unique(r) } else { None }, note: price_note_in(rates, r) }
    }
    fn named(name: &Str) -> Item { Item { art: name.clone(), frame: "normal", ..Item::default() } }
}
fn top_unique(r: &Row) -> Option<(Str, Option<usize>)> {
    if let (Some(_), Some(n)) = (&r.pool, r.of.filter(|n| *n > 1)) { return Some((r.name.clone(), Some(n))) }
    if let Some(t) = &r.top { return Some((t.clone(), None)) }
    let mut best: Option<(&Str, f64)> = None;
    for u in r.pool.iter().flat_map(|p| &p.uniques).filter(|u| !u.out) { if best.is_none_or(|b| u.chaos > b.1) { best = Some((&u.name, u.chaos)) } }
    best.map(|b| (b.0.clone(), None))
}

#[derive(Debug, Clone)]
pub struct Line {
    pub m: PriceReview,
    /// When it moves by itself (Moving soon).
    pub at: f64,
    pub trust: MoveTrust,
    /// Needs a second look.
    pub second: bool,
    pub item: Item,
}
impl Line {
    pub fn up(&self) -> bool { self.m.to > self.m.from }
}
#[derive(Default)]
pub struct Lists { pub waiting: Vec<Line>, pub later: Vec<Line>, pub kept: Vec<Line>, pub soon: Vec<Line> }

/// The Loot tab's items by the name their price is held under.
pub struct Items<'a> { by: HashMap<Str, &'a Row>, book: Option<&'a PriceBook>, rates: Rates }
impl<'a> Items<'a> {
    pub fn new(built: &'a Built, book: Option<&'a PriceBook>, rates: Rates) -> Items<'a> { Items { by: built.rows.iter().map(|r| (hold_key(r), r)).collect(), book, rates } }
    fn line(&self, m: PriceReview, at: f64) -> Line {
        let row = self.by.get(&m.key).copied();
        let trust = self.book.map_or(MoveTrust { week: vec![], days: 0, week_of: None, doubt: None, why: None }, |b| move_trust(&m, row, b));
        Line { second: m.doubt || trust.why.is_some(), item: row.map_or_else(|| Item::named(&m.name), |r| Item::of(r, &self.rates)), m, at, trust }
    }
    /// A logged move's item and week; an item the Loot tab no longer has draws no line, not a guess.
    pub fn logged(&self, m: &Logged) -> (Item, Vec<f64>, usize) {
        let Some(row) = self.by.get(&m.k).copied() else { return (Item::named(&m.n), vec![], 0) };
        let as_move = PriceReview { key: m.k.clone(), name: m.n.clone(), cat: row.cat, was: m.a, live: m.b, from: m.f, to: m.t, kept: false, kept_at: None, snoozed: None, doubt: false };
        let (week, days) = self.book.map_or((vec![], 0), |b| { let t = move_trust(&as_move, Some(row), b); (t.week, t.days) });
        (Item::of(row, &self.rates), week, days)
    }
}
pub fn lists(built: &Built, items: &Items) -> Lists {
    let mut out = Lists::default();
    for m in &built.review {
        let to = if m.kept { &mut out.kept } else if m.snoozed.is_some() { &mut out.later } else { &mut out.waiting };
        to.push(items.line(m.clone(), 0.));
    }
    out.later.sort_by(|a, b| by_worth(&a.m, &b.m));
    out.kept.sort_by(|a, b| by_worth(&a.m, &b.m));
    out.soon = built.soon.iter().map(|m| items.line(as_review(m), m.at)).collect();
    out
}
fn as_review(m: &StepMove) -> PriceReview {
    PriceReview { key: m.key.clone(), name: m.name.clone(), cat: m.cat, was: m.was, live: m.live, from: m.from, to: m.to, kept: false, kept_at: None, snoozed: None, doubt: m.doubt }
}
pub fn drifted(kept: &[Line], now: f64) -> usize { kept.iter().filter(|l| kept_drift(&l.m, now).is_some()).count() }

/// The sections with waiting items, the most first.
pub fn sections(waiting: &[Line]) -> Vec<(Cat, usize)> {
    let mut out: Vec<(Cat, usize)> = vec![];
    for l in waiting { match out.iter_mut().find(|c| c.0 == l.m.cat) { Some(c) => c.1 += 1, None => out.push((l.m.cat, 1)) } }
    out.sort_by(|a, b| b.1.cmp(&a.1));
    out
}
/// One line of chips: the biggest five and the one picked; the rest go under More.
pub fn chip_line(all: &[(Cat, usize)], picked: Option<Cat>) -> (Vec<(Cat, usize)>, Vec<(Cat, usize)>) {
    all.iter().enumerate().map(|(i, c)| (i < 5 || Some(c.0) == picked, *c)).fold((vec![], vec![]), |mut o, (on, c)| { if on { o.0.push(c) } else { o.1.push(c) } o })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Fold { Second, Up, Down, Later, Kept, Soon }
/// The waiting items of a section (None: all), by what they ask of you.
pub fn groups(waiting: &[Line], cat: Option<Cat>) -> Vec<(Fold, Vec<&Line>)> {
    let mut out = [(Fold::Second, vec![]), (Fold::Up, vec![]), (Fold::Down, vec![])];
    for l in waiting.iter().filter(|l| cat.is_none_or(|c| l.m.cat == c)) { out[if l.second { 0 } else if l.up() { 1 } else { 2 }].1.push(l) }
    out.into_iter().filter(|g| !g.1.is_empty()).map(|(f, mut l)| { l.sort_by(|a, b| by_jump(&a.m, &b.m)); (f, l) }).collect()
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Sort { Name, Step, Price, When }
/// Biggest step first, the higher of the two ends, then by price.
fn big_first(a: &Line, b: &Line) -> Ordering { b.m.from.max(b.m.to).cmp(&a.m.from.max(a.m.to)).then(b.m.live.total_cmp(&a.m.live)) }
pub fn sort(list: &mut [Line], by: Sort, back: bool) {
    list.sort_by(|a, b| match by {
        Sort::Step => Ordering::Equal,
        Sort::Name => locale_cmp(&a.m.name, &b.m.name),
        Sort::Price => b.m.live.total_cmp(&a.m.live),
        Sort::When => a.at.total_cmp(&b.at),
    }.then_with(|| big_first(a, b)));
    if back { list.reverse() }
}

/// Ticked rows: what you set stays, the rest starts by what the row is.
#[derive(Default)]
pub struct Ticks { set: HashMap<Str, bool>, last: Option<Str> }
impl Ticks {
    pub fn on(&self, l: &Line) -> bool { self.set.get(&l.m.key).copied().unwrap_or_else(|| starts_ticked(&l.m, l.second)) }
    pub fn count(&self, rows: &[&Line]) -> usize { rows.iter().filter(|l| self.on(l)).count() }
    pub fn put(&mut self, rows: &[&Line], on: impl Fn(&Line) -> bool) {
        for l in rows { self.set.insert(l.m.key.clone(), on(l)); }
        self.last = None;
    }
    /// A box clicked: with shift, every row on screen from the last one clicked to this.
    pub fn click(&mut self, shown: &[&Line], key: &Str, shift: bool) {
        let place = |k: &Str| shown.iter().position(|l| l.m.key == *k);
        let Some(at) = place(key) else { return };
        let (on, from) = (!self.on(shown[at]), self.last.as_ref().filter(|_| shift).and_then(place).unwrap_or(at));
        for l in &shown[from.min(at)..=from.max(at)] { self.set.insert(l.m.key.clone(), on); }
        self.last = Some(key.clone());
    }
    pub fn unanchor(&mut self) { self.last = None }
    /// Rows you answered start fresh if they come back.
    pub fn forget(&mut self, keys: impl Iterator<Item = Str>) { for k in keys { self.set.remove(&k); } }
}

// ---- times ----

const DAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
/// "in 21 h", "in 40 min".
pub fn in_text(at: f64, now: f64) -> String {
    let ms = (at - now).max(0.);
    if ms < 3_600_000. { format!("in {} min", num(round(ms / 60_000.).max(1.))) } else { format!("in {} h", num(round(ms / 3_600_000.))) }
}
/// "2:05 PM".
pub fn time_text(at: f64) -> String {
    let m = (local(at) / 60_000.).floor().rem_euclid(1440.) as u32;
    let h = m / 60;
    format!("{}:{:02} {}", if h % 12 == 0 { 12 } else { h % 12 }, m % 60, if h < 12 { "AM" } else { "PM" })
}
/// "Wed 2:05 PM".
pub fn until_text(at: f64) -> String { format!("{} {}", weekday((local(at) / 86_400_000.).floor() as i64), time_text(at)) }
fn weekday(z: i64) -> &'static str { DAYS[(z + 4).rem_euclid(7) as usize] }
/// "Today", "Yesterday", "Tue 22 Dec".
pub fn day_label(day: &str, now: f64) -> String {
    if day == day_of(now) { return "Today".into() }
    let mut n = day.split('-').filter_map(|p| p.parse::<i64>().ok());
    let (Some(y), Some(m), Some(d)) = (n.next(), n.next(), n.next()) else { return day.into() };
    let z = days_from_civil(y, m, d);
    let (ty, tm, td) = civil_from_days((local(now) / 86_400_000.).floor() as i64);
    if z + 1 == days_from_civil(ty, tm, td) { return "Yesterday".into() }
    format!("{} {d} {}", weekday(z), MONTHS[(m - 1).clamp(0, 11) as usize])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(name: &str, cat: Cat, from: u8, to: u8, live: f64, second: bool) -> Line {
        let m = PriceReview { key: name.into(), name: name.into(), cat, was: 1., live, from, to, kept: false, kept_at: None, snoozed: None, doubt: second };
        Line { m, at: live, trust: MoveTrust { week: vec![], days: 0, week_of: None, doubt: None, why: None }, second, item: Item::default() }
    }
    fn names(l: &[&Line]) -> Vec<String> { l.iter().map(|l| l.m.name.to_string()).collect() }

    #[test]
    fn doubtful_first_then_up_then_down_by_steps_jumped() {
        let all = [line("a", Cat::Orbs, 1, 2, 50., false), line("b", Cat::Orbs, 1, 4, 9., false), line("c", Cat::Orbs, 3, 0, 1., false), line("d", Cat::Atlas, 1, 5, 900., true)];
        let g = groups(&all, None);
        assert_eq!(g.iter().map(|g| (g.0, names(&g.1))).collect::<Vec<_>>(), [(Fold::Second, vec!["d".into()]), (Fold::Up, vec!["b".into(), "a".into()]), (Fold::Down, vec!["c".to_string()])]);
        assert_eq!(groups(&all, Some(Cat::Atlas)).len(), 1);
        assert_eq!(sections(&all), [(Cat::Orbs, 3), (Cat::Atlas, 1)]);
    }
    #[test]
    fn ticks_start_by_the_row_and_shift_sets_a_run() {
        let all = [line("a", Cat::Orbs, 1, 2, 5., false), line("b", Cat::Orbs, 1, 0, 5., false), line("c", Cat::Orbs, 1, 2, 5., true), line("d", Cat::Orbs, 1, 2, 5., false)];
        let shown: Vec<&Line> = all.iter().collect();
        let mut t = Ticks::default();
        // Not one that would hide the item, nor a doubtful one.
        assert_eq!(shown.iter().map(|l| t.on(l)).collect::<Vec<_>>(), [true, false, false, true]);
        t.click(&shown, &"b".into(), false);
        t.click(&shown, &"d".into(), true);
        assert_eq!(shown.iter().map(|l| t.on(l)).collect::<Vec<_>>(), [true, false, false, false]);
        t.forget(["d".into()].into_iter());
        assert!(t.on(shown[3]));
    }
    #[test]
    fn a_picked_section_keeps_its_chip() {
        let all: Vec<(Cat, usize)> = Cat::ALL.iter().take(8).map(|c| (*c, 1)).collect();
        assert_eq!(chip_line(&all, None).0.len(), 5);
        let (line, more) = chip_line(&all, Some(all[6].0));
        assert_eq!((line.len(), line[5].0, more.len()), (6, all[6].0, 2));
    }
    #[test]
    fn moving_soon_sorts_and_turns_round() {
        let mut l = vec![line("b", Cat::Orbs, 1, 2, 50., false), line("a", Cat::Orbs, 5, 1, 2., false), line("c", Cat::Orbs, 2, 1, 70., false)];
        let of = |l: &[Line]| l.iter().map(|l| l.m.name.to_string()).collect::<String>();
        sort(&mut l, Sort::Step, false);
        assert_eq!(of(&l), "acb");
        sort(&mut l, Sort::Name, true);
        assert_eq!(of(&l), "cba");
        sort(&mut l, Sort::When, false);
        assert_eq!(of(&l), "abc");
    }
    #[test]
    fn times_read_as_today() {
        assert_eq!((in_text(100., 0.), in_text(5_400_000., 0.), in_text(75_600_000., 0.)), ("in 1 min".into(), "in 2 h".into(), "in 21 h".into()));
        let now = 1_766_400_000_000.;
        assert_eq!(day_label(&day_of(now), now), "Today");
        assert_eq!(day_label(&day_of(now - 86_400_000.), now), "Yesterday");
        assert_eq!(day_label("2025-12-02", now), "Tue 2 Dec");
    }
}
