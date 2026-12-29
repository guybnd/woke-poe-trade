//! The price card's graph: prices down the right side, hours or days along the bottom. It always
//! spans the time that was picked, and is dashed where nobody saved a price.
use super::chart::{clock, local};
use gpui::{AnyElement, Bounds, Pixels, Point, Rgba, canvas, div, point, prelude::*, px};
use woke_net::prices::history::{DAY_MS, Point as Reading};
use woke_ui::parts::draw::{dot, ground, stroke};
use woke_ui::theme::*;

const HOUR_MS: f64 = DAY_MS / 24.;
/// The whole of it, and the plot in it.
pub(crate) const HIGH: f32 = 126.;
const LEFT: f32 = 10.;
const TOP: f32 = 8.;
const FLOOR: f32 = 104.;
const PRICES: f32 = 48.;
/// What a price takes: a line's is left out where the price now stands.
const ROOM: f32 = 12.;
const TAN: Rgba = c(0xaa9e82);
const SAYS: Rgba = c(0xa0978a);
const SAYS_NOW: Rgba = c(0xe8e2d6);

/// How a price reads on the card: as so many chaos, or as so many of it for one orb worth `of`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Reads { Chaos, For { of: f64 } }
impl Reads {
    /// `divine`: it's the Chaos Orb itself, whose line is a Divine Orb's turned over.
    pub fn of(chaos: f64, divine: Option<f64>) -> Reads {
        match divine { Some(of) => Reads::For { of }, None if chaos < 1. => Reads::For { of: 1. }, None => Reads::Chaos }
    }
    /// From one to the other, and back: the same sum.
    fn turn(self, v: f64) -> f64 { match self { Reads::Chaos => v, Reads::For { of } => of / v } }
}

/// The last `days` days of a line: it starts at their very beginning when prices go back that far.
pub(crate) fn cut(line: &[Reading], days: f64) -> Vec<Reading> {
    let Some(now) = line.last().map(|p| p.ts) else { return vec![] };
    let start = now - days * DAY_MS;
    let from = line.partition_point(|p| p.ts < start);
    let mut out = line[from..].to_vec();
    if let (Some(a), Some(b)) = (from.checked_sub(1).map(|i| line[i]), out.first().copied()) && b.ts > start {
        out.insert(0, Reading { ts: start, chaos: a.chaos + (b.chaos - a.chaos) * (start - a.ts) / (b.ts - a.ts) });
    }
    out
}

/// Round numbers between two, five or so of them, and how they are written.
fn steps(a: f64, b: f64) -> Vec<(f64, String)> {
    if !(b > a) || !(b - a).is_finite() { return vec![] }
    let ten = 10f64.powf(((b - a) / 5.5).log10().floor());
    let step = [1., 2., 5., 10.].into_iter().map(|s| s * ten).find(|s| (b - a) / s <= 5.5).unwrap_or(10. * ten);
    let write = |v: f64| {
        let (v, step, k) = if b >= 10_000. { (v / 1000., step / 1000., "k") } else { (v, step, "") };
        format!("{v:.*}{k}", (-(step * 1.0001).log10().floor()).max(0.) as usize)
    };
    ((a / step).ceil() as i64..=(b / step).floor() as i64).map(|n| (n as f64 * step, write(n as f64 * step))).collect()
}

/// When there is a mark along the bottom, and what it says.
fn times(now: f64, days: f64) -> Vec<(f64, String)> {
    let hourly = days <= 1.;
    let every = if hourly { 6. * HOUR_MS } else { DAY_MS };
    let shift = local(now) - now;
    let last = ((now + shift) / every).floor() * every - shift;
    let say = |ts: f64| {
        if hourly { return clock(ts) }
        let day = ((ts + shift) / DAY_MS).round() as i64;
        let (_, _, d) = woke_net::js::civil_from_days(day);
        format!("{} {d}", ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"][(day + 4).rem_euclid(7) as usize])
    };
    (0..).step_by(if days > 3. { 2 } else { 1 }).map(|i| last - f64::from(i) * every).take_while(|t| *t > now - days * DAY_MS).map(|t| (t, say(t))).collect()
}

/// Where everything stands in a box this wide.
struct Plan { x1: f32, now: f64, long: f64, lo: f64, hi: f64 }
impl Plan {
    fn new(line: &[Reading], days: f64, wide: f32) -> Plan {
        let (lo, hi) = line.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| (lo.min(p.chaos), hi.max(p.chaos)));
        let pad = if hi > lo { (hi - lo) * 0.1 } else { hi * 0.05 };
        Plan { x1: (wide - PRICES).max(LEFT + 1.), now: line.last().map_or(0., |p| p.ts), long: days * DAY_MS, lo: lo - pad, hi: hi + pad }
    }
    fn x(&self, ts: f64) -> f32 { self.x1 - ((self.now - ts) / self.long) as f32 * (self.x1 - LEFT) }
    fn y(&self, chaos: f64) -> f32 { TOP + ((self.hi - chaos) / (self.hi - self.lo)) as f32 * (FLOOR - TOP) }
    fn ts(&self, x: f32) -> f64 { self.now - f64::from((self.x1 - x) / (self.x1 - LEFT)) * self.long }
}
/// The moment under the mouse, `x` from the left of a graph this wide.
pub(crate) fn moment_at(line: &[Reading], days: f64, x: f32, wide: f32) -> f64 { Plan::new(line, days, wide).ts(x) }

/// `line`: as `cut` leaves it, two points at least. `says`: the price now, as the card has it.
/// `at`: the point the mouse is on.
pub(crate) fn graph(line: Vec<Reading>, days: f64, reads: Reads, says: String, ink: Rgba, at: Option<Reading>, wide: f32) -> AnyElement {
    let plan = Plan::new(&line, days, wide);
    let last = line[line.len() - 1];
    let (y_now, x1) = (plan.y(last.chaos), plan.x1);
    let (a, b) = (reads.turn(plan.lo), reads.turn(plan.hi));
    let prices: Vec<(f32, String)> = steps(a.min(b), a.max(b)).into_iter().map(|(v, t)| (plan.y(reads.turn(v)), t)).collect();
    let marks: Vec<(f32, String)> = times(plan.now, days).into_iter().map(|(ts, t)| (plan.x(ts), t)).collect();
    let word = |x: f32, y: f32, t: String| div().absolute().left(px(x)).top(px(y - 7.)).line_height(px(14.)).font_family(NUM).text_size(px(10.5)).text_color(SAYS).whitespace_nowrap().child(t);
    let beside: Vec<_> = prices.iter().filter(|(y, _)| (y - y_now).abs() > ROOM).map(|(y, t)| word(x1 + 7., *y, t.clone())).collect();
    let under: Vec<_> = marks.iter().filter(|(x, _)| *x > 24. && *x < x1 - 34.).map(|(x, t)| word(x - 40., FLOOR + 12.5, t.clone()).w(px(80.)).text_center()).collect();
    let (rows, ticks): (Vec<f32>, Vec<f32>) = (prices.iter().map(|p| p.0).collect(), marks.iter().map(|m| m.0).collect());
    div().relative().size_full()
        .child(canvas(|_, _, _| (), move |b: Bounds<Pixels>, _, w, _| {
            let to = |x: f32, y: f32| b.origin + point(px(x), px(y));
            let faint = |a: f32| Rgba { a, ..TAN };
            for y in rows { stroke(w, &[to(LEFT, y), to(x1, y)], 1., &[], faint(0.16)) }
            for x in ticks { stroke(w, &[to(x, FLOOR), to(x, FLOOR + 4.)], 1., &[], faint(0.55)) }
            let all: Vec<Point<Pixels>> = line.iter().map(|p| to(plan.x(p.ts), plan.y(p.chaos))).collect();
            ground(w, &all, b.origin.y + px(FLOOR), Rgba { a: 0.13, ..ink });
            stroke(w, &[to(LEFT, FLOOR), to(x1, FLOOR)], 1., &[], faint(0.55));
            if let Some(p) = &at { stroke(w, &[to(plan.x(p.ts), TOP), to(plan.x(p.ts), FLOOR)], 1., &[], LINE_STRONG) }
            for (from, until, saved) in runs(&line, days) {
                if saved { stroke(w, &all[from..=until], 1.8, &[], ink) } else { stroke(w, &all[from..=until], 1.4, &[4., 3.], Rgba { a: 0.7, ..ink }) }
            }
            dot(w, all[all.len() - 1], 3., ink);
            if let Some(p) = &at { dot(w, to(plan.x(p.ts), plan.y(p.chaos)), 3.5, ACCENT) }
        }).absolute().size_full())
        .children(beside).children(under)
        .child(word(x1 - 40., FLOOR + 12.5, "now".into()).w(px(40.)).text_right())
        .child(word(x1 + 7., y_now, says).text_size(px(11.5)).semibold().text_color(SAYS_NOW))
        .into_any_element()
}

/// The stretches of a line, from point to point, and whether prices were saved all along.
fn runs(line: &[Reading], days: f64) -> Vec<(usize, usize, bool)> {
    let most = if days <= 1. { 2. } else { 30. } * HOUR_MS;
    let mut out: Vec<(usize, usize, bool)> = vec![];
    for i in 1..line.len() {
        let saved = line[i].ts - line[i - 1].ts <= most;
        match out.last_mut() { Some(r) if saved && r.2 => r.1 = i, _ => out.push((i - 1, i, saved)) }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(of: &[(f64, f64)]) -> Vec<Reading> { of.iter().map(|(h, chaos)| Reading { ts: 1e12 + h * HOUR_MS, chaos: *chaos }).collect() }

    #[test]
    fn it_spans_the_picked_time_and_dashes_what_nobody_saved() {
        let l = cut(&line(&[(-30., 1.), (-20., 2.), (-19., 2.), (-10., 3.), (-9., 3.), (0., 4.)]), 1.);
        assert_eq!((l.len(), l[0].ts, (l[0].chaos * 10.).round()), (6, 1e12 - DAY_MS, 16.));
        assert_eq!(runs(&l, 1.), [(0, 1, false), (1, 2, true), (2, 3, false), (3, 4, true), (4, 5, false)]);
        assert_eq!(runs(&l, 3.), [(0, 5, true)]);
        // Prices that don't go back that far start where they start.
        assert_eq!(cut(&line(&[(-3., 1.), (0., 2.)]), 1.).len(), 2);
        let p = Plan::new(&l, 1., 333.);
        assert_eq!((p.x(l[0].ts), p.x(1e12), p.x(p.ts(100.)).round()), (LEFT, 285., 100.));
    }

    #[test]
    fn its_numbers_are_the_cards_own() {
        let words = |a, b| steps(a, b).into_iter().map(|s| s.1).collect::<Vec<_>>();
        assert_eq!(words(17.2, 19.8), ["17.5", "18.0", "18.5", "19.0", "19.5"]);
        assert_eq!(words(198., 214.), ["200", "205", "210"]);
        assert_eq!(words(9_000., 21_000.), ["10k", "15k", "20k"]);
        assert!(words(5., 5.).is_empty());
        // One chaos buys 19.5 of it: more of them is a lower price, further down.
        let l = line(&[(-24., 1. / 17.), (0., 1. / 19.5)]);
        let (p, r) = (Plan::new(&l, 1., 333.), Reads::of(1. / 19.5, None));
        assert!((r.turn(l[1].chaos) - 19.5).abs() < 1e-9 && p.y(r.turn(19.)) > p.y(r.turn(18.)));
        assert_eq!((Reads::of(202., None), Reads::of(1., Some(202.)).turn(1.)), (Reads::Chaos, 202.));
    }
}
