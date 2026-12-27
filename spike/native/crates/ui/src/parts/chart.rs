//! The one chart: numbers over time as a line, with an older line to compare
//! it with, marks where something happened, dates under it, and what the mouse
//! points at. Prices, levels and amounts are all drawn by it; what they mean,
//! and how a number or a date is written, comes from who draws it.
use super::On;
use super::draw::{dot, ground, stroke, strip};
use super::fit::within;
use super::look::*;
use super::mark_labels::{self, LETTER};
use super::price::price_text;
use crate::look::widened;
use crate::places::Placed as _;
use crate::widgets::{item_picture, tip, tip_frame};
use gpui::{AnyElement, App, Bounds, ElementId, IntoElement, MouseMoveEvent, Pixels, Point, Rgba, SharedString, Window, anchored, canvas, deferred, div, point, prelude::*, px};
use std::rc::Rc;

/// (when, how much). When is in any unit, as long as all of a chart is in the same.
pub type At = (f64, f64);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Dots { None, /** At its last point. */ Last, /** At each. */ All }
#[derive(Clone, Debug)]
pub struct Line {
    pub points: Vec<At>,
    /// Holds each number until the next, up to `until`; else straight from one to the next.
    pub stepped: bool,
    pub until: Option<f64>,
    pub ink: Rgba,
    pub thick: f32,
    pub dash: &'static [f32],
    /// The ground under it is tinted.
    pub fill: bool,
    pub dots: Dots,
}
impl Line {
    /// The one looked at: gold, tinted under it.
    pub fn price(points: Vec<At>) -> Line {
        let dots = if points.len() <= 10 { Dots::All } else { Dots::Last };
        Line { points, stepped: false, until: None, ink: ACCENT, thick: 1.6, dash: &[], fill: true, dots }
    }
    /// The one of before: grey and dashed.
    pub fn before(points: Vec<At>) -> Line { Line { ink: c(0x6a6256), thick: 2., dash: &[4., 3.], fill: false, dots: Dots::None, ..Line::price(points) } }
    /// Goes up in steps, and ends at `until`.
    pub fn steps(points: Vec<At>, until: f64) -> Line { Line { stepped: true, until: Some(until), thick: 1.5, fill: false, dots: Dots::None, ..Line::price(points) } }
    /// The steps it's compared with.
    pub fn other_steps(points: Vec<At>, until: f64) -> Line { Line { ink: INFO, thick: 1.2, ..Line::steps(points, until) } }

    fn known(&self) -> impl Iterator<Item = At> + '_ { self.points.iter().copied().filter(|p| p.0.is_finite() && p.1.is_finite()) }
    /// Its corners as they are drawn.
    fn corners(&self) -> Vec<At> {
        let mut all: Vec<At> = vec![];
        for p in self.known() {
            if let Some(last) = all.last().filter(|_| self.stepped) { all.push((p.0, last.1)) }
            all.push(p);
        }
        if let (Some(to), Some(last)) = (self.until, all.last().copied()) && to > last.0 { all.push((to, last.1)) }
        all
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Scale {
    /** Around what the lines hold. For prices. */ Fit,
    /** From nothing to the next multiple of this. */ Whole(f64),
    /** From one to the other, with the numbers of `Chart::values`. */ Between(f64, f64),
}
/// A filled strip from one line up to another: one of several stacked parts,
/// or what comes on top of a line.
#[derive(Clone, Debug)]
pub struct Band {
    /// (when, its bottom, its top).
    pub points: Vec<(f64, f64, f64)>,
    /// With how much of the ground it lets through.
    pub ink: Rgba,
    /// A dashed line along its top.
    pub edge: Option<Rgba>,
}
/// A stretch of time, tinted from top to bottom.
#[derive(Clone, Debug)]
pub struct Column { pub from: f64, pub to: f64, pub ink: Rgba, /** In it, where there is room. */ pub label: SharedString }
/// A dashed line from top to bottom.
#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    pub at: f64,
    /** Beside it, where there is room. */ pub label: SharedString,
    /** On hover. */ pub title: SharedString,
    pub ink: Rgba,
}
/// Which side of its time a word stands on.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Side { /** It starts there. */ Right, /** It ends there. */ Left, Middle }
#[derive(Clone)]
pub struct Chart {
    /// The last is the one looked at; the others lie behind it.
    pub lines: Vec<Line>,
    /// From when to when. None: as long as the lines are.
    pub span: Option<(f64, f64)>,
    pub scale: Scale,
    /// How a number is written at the left.
    pub number: Rc<dyn Fn(f64) -> SharedString>,
    /// Words under it, most needed first: one that runs into another is left out.
    pub under: Vec<(f64, Side, SharedString)>,
    pub marks: Vec<Mark>,
    /// Words beside a point.
    pub notes: Vec<(At, SharedString, Rgba)>,
    pub height: f32,
    /// Room kept at the left, though the numbers need less: charts one under the other line up.
    pub left: f32,
    /// Drawn this many times as big, words too.
    pub zoom: f32,
    /// Behind the lines, the first at the back.
    pub bands: Vec<Band>,
    pub columns: Vec<Column>,
    /// Which numbers stand at the left, with `Scale::Between`.
    pub values: Vec<f64>,
    /// A dashed line all the way across: a goal.
    pub level: Option<(f64, Rgba)>,
    /// Small ticks standing on the bottom.
    pub feet: Vec<(f64, Rgba)>,
    /// A full line from top to bottom: where something began.
    pub begins: Option<(f64, Rgba)>,
}
impl Default for Chart {
    fn default() -> Chart {
        Chart { lines: vec![], span: None, scale: Scale::Fit, number: Rc::new(|v| format!("{}", (v * 10.).round() / 10.).into()), under: vec![], marks: vec![], notes: vec![], height: 88., left: 0., zoom: 1., bands: vec![], columns: vec![], values: vec![], level: None, feet: vec![], begins: None }
    }
}
/// What is said of the place the mouse is at.
pub struct Reading {
    /// Where the line through the chart stands.
    pub at: f64,
    /// Where, how big (3 is usual) and in what colour.
    pub dots: Vec<(At, f32, Rgba)>,
    pub says: Says,
}
/// The box beside the chart.
pub enum Says {
    /// Sentences, which wrap.
    Lines(Vec<Said>),
    /// One price, in each unit it has: the first is the one looked at.
    Price { when: SharedString, prices: Vec<String>, poe2: bool },
    /// What several lines were at, one under the other.
    Compared { when: SharedString, rows: Vec<Compared>, poe2: bool },
}
/// A line of the chart, and its price there.
pub struct Compared {
    pub ink: Rgba,
    pub dashed: bool,
    pub name: SharedString,
    /** Dim, after the name. */ pub note: SharedString,
    pub day: SharedString,
    pub price: String,
    /** The one looked at. */ pub main: bool,
}
impl Says {
    fn is_empty(&self) -> bool { matches!(self, Says::Lines(l) if l.is_empty()) }
    /// All of it as one line, for tests.
    fn text(&self) -> String {
        match self {
            Says::Lines(l) => l.iter().map(Said::text).collect::<Vec<_>>().join(" | "),
            Says::Price { when, prices, .. } => format!("{when} | {}", prices.join(" · ")),
            Says::Compared { when, rows, .. } => std::iter::once(when.to_string())
                .chain(rows.iter().map(|r| format!("{}{}{} {}: {}", r.name, if r.note.is_empty() { "" } else { " " }, r.note, r.day, r.price))).collect::<Vec<_>>().join(" | "),
        }
    }
    /// Only as wide as what it says. No `flex_wrap` here: a row that wraps, even by a
    /// rounding, takes all the width there is, however short its words are.
    fn card(self) -> gpui::Div {
        let quiet = |t: SharedString| div().num(XS).text_color(crate::theme::DIM).child(t);
        let card = tip_frame().px(px(12.)).py(px(9.)).flex().flex_col();
        match self {
            Says::Lines(lines) => card.max_w(px(300.)).num(SM).gap(px(3.)).children(lines.into_iter().map(Said::line)),
            Says::Price { when, prices, poe2 } => card.whitespace_nowrap().gap(px(1.)).child(quiet(when))
                .child(div().flex().items_center().gap(px(9.)).children(prices.iter().enumerate().map(|(i, t)| {
                    if i == 0 { price_text(t, 15., poe2).bold().text_color(GOLD_HI) } else { price_text(t, 11., poe2).text_color(crate::theme::DIM) }
                }))),
            Says::Compared { when, rows, poe2 } => {
                // Columns, so that the days and the prices line up.
                let column = || div().flex().flex_none().flex_col();
                let cell = || div().flex().flex_none().items_center().h(crate::look::tall(18.));
                let (mut names, mut days, mut prices) = (column(), column(), column().items_end());
                for r in rows {
                    let swatch = div().flex().flex_none().w(px(12.)).gap(px(2.)).children((0..if r.dashed { 2 } else { 1 }).map(|_| div().flex_1().h(px(2.)).bg(r.ink)));
                    names = names.child(cell().gap(px(6.)).child(swatch).child(div().num(SM).semibold().child(r.name)).children(Some(r.note).filter(|n| !n.is_empty()).map(quiet)));
                    days = days.child(cell().child(quiet(r.day)));
                    let price = price_text(&r.price, 12.5, poe2);
                    prices = prices.child(cell().child(if r.main { price.bold().text_color(GOLD_HI) } else { price }));
                }
                card.whitespace_nowrap().gap(px(2.)).child(quiet(when)).child(div().flex().gap(px(12.)).child(names).child(days).child(prices))
            }
        }
    }
}
/// One line of it. True: bold.
#[derive(Clone, Default)]
pub struct Said {
    pub words: Vec<(SharedString, bool)>,
    /// The picture of what it's about, before them.
    pub art: Option<SharedString>,
    /// It doesn't count: dimmed.
    pub faded: bool,
    /// Dim words at its end.
    pub after: Option<SharedString>,
}
impl From<Vec<(SharedString, bool)>> for Said { fn from(words: Vec<(SharedString, bool)>) -> Said { Said { words, ..Said::default() } } }
impl Said {
    fn text(&self) -> String { self.words.iter().map(|t| &*t.0).chain(self.after.as_deref()).collect() }
    /// The bold words, the picture and the end stay whole; the rest wraps beside them.
    fn line(self) -> gpui::Div {
        let d = div().when(self.faded, |d| d.opacity(0.55));
        let word = |(t, strong): (SharedString, bool)| div().when(strong, |d| d.semibold()).child(t);
        if self.words.len() == 1 && self.art.is_none() && self.after.is_none() { return d.children(self.words.into_iter().map(word)) }
        d.flex().items_center().children(self.art.filter(|a| !a.is_empty()).map(|a| div().flex_none().mr(px(5.)).child(item_picture(&a, 14.))))
            .children(self.words.into_iter().map(|w| { let strong = w.1; word(w).map(|d| if strong { d.flex_none() } else { d.min_w_0() }) }))
            .children(self.after.map(|t| div().flex_none().text_color(crate::theme::DIM).child(t)))
    }
}
/// The mouse over the chart.
#[derive(Clone)]
pub struct Hover {
    /// Where it is, from 0 to 1 over the whole width: as `point_at` last said.
    pub part: Option<f32>,
    pub point_at: On<Option<f32>>,
    /// What to say of a time.
    pub read: Rc<dyn Fn(f64, &App) -> Option<Reading>>,
    /// A click: the time there, and where on the window.
    pub press: Option<On<(f64, Point<Pixels>)>>,
}
impl Hover {
    /// Reads the point nearest to the mouse.
    pub fn points(part: Option<f32>, point_at: On<Option<f32>>, points: Vec<At>, say: impl Fn(At) -> Says + 'static) -> Hover {
        Hover { part, point_at, press: None, read: Rc::new(move |t, _| nearest(&points, t).map(|p| Reading { at: p.0, dots: vec![(p, 3., ACCENT)], says: say(p) })) }
    }
}
pub fn nearest(points: &[At], t: f64) -> Option<At> { points.iter().copied().min_by(|a, b| (a.0 - t).abs().total_cmp(&(b.0 - t).abs())) }

const TOP: f32 = 6.;
const RIGHT: f32 = 6.;

/// The chart laid out on a room this wide, before it's made bigger.
#[derive(Clone, Debug)]
struct Laid { left: f32, right: f32, bottom: f32, from: f64, to: f64, lo: f64, hi: f64, ys: Vec<f64> }
impl Laid {
    fn new(c: &Chart, width: f32) -> Option<Laid> {
        let all = || c.lines.iter().flat_map(|l| l.corners());
        let (from, to) = c.span.unwrap_or_else(|| all().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), p| (a.min(p.0), b.max(p.0))));
        if !(from.is_finite() && to.is_finite()) { return None }
        let (mut lo, mut hi) = all().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), p| (a.min(p.1), b.max(p.1)));
        let ys;
        match c.scale {
            Scale::Fit => {
                if hi - lo < hi * 0.02 { lo *= 0.98; hi *= 1.02 }
                let pad = (hi - lo) * 0.08;
                lo = (lo - pad).max(0.);
                hi += pad;
                if hi <= lo { hi = lo + 1. }
                ys = vec![hi - pad, (hi + lo) / 2., lo + if lo > 0. { pad } else { 0. }];
            }
            Scale::Whole(step) => {
                let step = if step > 0. { step } else { 1. };
                (lo, hi) = (0., (hi.max(step) / step).ceil() * step);
                ys = vec![hi, hi / 2.];
            }
            Scale::Between(a, b) => {
                (lo, hi) = (a, if b > a { b } else { a + 1. });
                ys = c.values.iter().copied().filter(|v| (lo..=hi).contains(v)).collect();
            }
        }
        let letters = ys.iter().map(|v| (c.number)(*v).chars().count()).max().unwrap_or(0) as f32;
        let bottom = c.height - if c.under.is_empty() { 3. } else { 16. * widened() };
        Some(Laid { left: ((letters * 6.5 * widened()).ceil() + 6.).max(c.left), right: width - RIGHT, bottom, from, to, lo, hi, ys })
    }
    fn x(&self, t: f64) -> f32 {
        let w = self.right - self.left;
        self.left + if self.to == self.from { w } else { ((t - self.from) / (self.to - self.from)) as f32 * w }
    }
    fn y(&self, v: f64) -> f32 { TOP + (1. - (v - self.lo) / (self.hi - self.lo)) as f32 * (self.bottom - TOP) }
    fn at(&self, p: At) -> (f32, f32) { (self.x(p.0), self.y(p.1)) }
    fn time(&self, x: f32) -> f64 {
        let part = (x.clamp(self.left, self.right.max(self.left)) - self.left) / (self.right - self.left);
        self.from + f64::from(part) * (self.to - self.from)
    }
}
/// The words under it that fit beside those before them: where each starts, its side and its words.
fn under(c: &Chart, l: &Laid) -> Vec<(f32, Side, SharedString)> {
    let mut taken: Vec<(f32, f32)> = vec![];
    c.under.iter().filter_map(|(t, side, text)| {
        let (x, wide) = (l.x(*t), text.chars().count() as f32 * LETTER * widened());
        let from = match side { Side::Right => x, Side::Left => x - wide, Side::Middle => x - wide / 2. };
        if taken.iter().any(|b| from < b.1 + 4. && b.0 < from + wide + 4.) { return None }
        taken.push((from, from + wide));
        Some((x, *side, text.clone()))
    }).collect()
}

/// As wide as its parent. Nothing is drawn of lines with nothing in them.
pub fn chart(id: impl Into<ElementId>, c: Chart, hover: Option<Hover>) -> impl IntoElement {
    let (id, high) = (id.into(), px(c.height * c.zoom));
    // How wide it is decides where the words go, so all of it is made once that's known.
    div().id(id).relative().w_full().flex_none().h(high).child(within(move |b, _, cx| drawing(c, hover, b, cx).unwrap_or_else(|| div().into_any_element())))
}
fn drawing(c: Chart, hover: Option<Hover>, b: Bounds<Pixels>, cx: &App) -> Option<AnyElement> {
    let k = if c.zoom > 0. { c.zoom } else { 1. };
    let wide = f32::from(b.size.width) / k;
    let l = Laid::new(&c, wide).filter(|l| l.right > l.left)?;
    let lines: Vec<Vec<(f32, f32)>> = c.lines.iter().map(|line| line.corners().into_iter().map(|p| l.at(p)).collect()).collect();
    let none = vec![];
    let (main, soft) = (lines.last().unwrap_or(&none), if lines.len() > 1 { &lines[lines.len() - 2] } else { &none });

    // Words: where, which side of it they are, and what. A line sits 11 above and 3 under its base.
    let mut words: Vec<(f32, f32, Side, SharedString, Rgba)> = l.ys.iter().map(|v| (l.left - 4., l.y(*v) + 3., Side::Left, (c.number)(*v), crate::theme::FAINT)).collect();
    words.extend(under(&c, &l).into_iter().map(|(x, side, text)| (x, c.height - 3., side, text, crate::theme::FAINT)));
    words.extend(c.notes.iter().map(|(p, text, ink)| {
        let (x, y) = l.at(*p);
        if x > wide - 44. * widened() { (x - 6., y - 6., Side::Left, text.clone(), *ink) } else { (x + 6., y + 3., Side::Right, text.clone(), *ink) }
    }));
    let marks: Vec<(f32, &Mark)> = c.marks.iter().filter(|m| m.at >= l.from && m.at <= l.to).map(|m| (l.x(m.at), m)).collect();
    let named: Vec<&(f32, &Mark)> = marks.iter().filter(|m| !m.1.label.is_empty()).collect();
    let places = mark_labels::place(&named.iter().map(|(x, m)| (*x, (m.label.chars().count() as f32 * widened()).ceil() as usize)).collect::<Vec<_>>(), (l.left, l.right), (TOP, l.bottom), main, soft);
    words.extend(named.iter().zip(places).filter_map(|((_, m), at)| at.map(|(x, y)| (x, y + 10., Side::Right, m.label.clone(), m.ink))));
    let words: Vec<_> = words.into_iter().map(|(x, y, side, text, ink)| {
        let word = crate::places::word(|| text.clone());
        let d = div().absolute().top(px((y - 11.) * k)).h(px(14. * k)).flex().items_center().whitespace_nowrap().num(px(11. * k)).text_color(ink).child(text).children(word);
        match side {
            Side::Left => d.right(px((wide - x) * k)),
            Side::Right => d.left(px(x * k)),
            Side::Middle => d.left(px((x - 100.) * k)).w(px(200. * k)).justify_center(),
        }
    }).collect();
    let titles: Vec<_> = marks.iter().enumerate().filter(|(_, m)| !m.1.title.is_empty()).map(|(i, (x, m))| {
        div().placed(("mark", i)).absolute().left(px((x - 3.) * k)).top(px(TOP * k)).w(px(6. * k)).h(px((l.bottom - TOP) * k)).tooltip(tip(m.title.clone()))
    }).collect();
    let inside = |t: f64| t >= l.from && t <= l.to;
    let bands: Vec<(Vec<(f32, f32)>, Vec<(f32, f32)>, Rgba, Option<Rgba>)> = c.bands.iter().map(|b| {
        let of = |f: fn(&(f64, f64, f64)) -> f64| b.points.iter().filter(|p| p.0.is_finite() && p.1.is_finite() && p.2.is_finite()).map(|p| l.at((p.0, f(p)))).collect::<Vec<_>>();
        (of(|p| p.2), of(|p| p.1), b.ink, b.edge)
    }).collect();
    let columns: Vec<(f32, f32, Rgba)> = c.columns.iter().filter(|m| m.to >= l.from && m.from <= l.to).map(|m| (l.x(m.from.max(l.from)), l.x(m.to.min(l.to)), m.ink)).collect();
    let column_words: Vec<_> = c.columns.iter().zip(&columns).filter(|(m, (a, b, _))| !m.label.is_empty() && b - a >= m.label.chars().count() as f32 * LETTER * widened() + 4.).map(|(m, (a, b, ink))| {
        div().absolute().top(px((TOP - 2.) * k)).left(px(a * k)).w(px((b - a) * k)).h(px(14. * k)).flex().justify_center().whitespace_nowrap().num(px(10. * k)).text_color(Rgba { a: 1., ..*ink }).child(m.label.clone())
    }).collect();
    let feet: Vec<(f32, Rgba)> = c.feet.iter().filter(|f| inside(f.0)).map(|f| (l.x(f.0), f.1)).collect();
    let begins = c.begins.filter(|b| inside(b.0)).map(|b| (l.x(b.0), b.1));
    let level = c.level.filter(|v| v.0 >= l.lo && v.0 <= l.hi).map(|v| (l.y(v.0), v.1));
    let marks: Vec<(f32, Rgba)> = marks.iter().map(|(x, m)| (*x, m.ink)).collect();

    let reading = hover.as_ref().and_then(|h| (h.read)(l.time(h.part? * wide), cx));
    let guide = reading.as_ref().map(|r| l.x(r.at));
    let dots: Vec<((f32, f32), f32, Rgba)> = reading.iter().flat_map(|r| &r.dots).map(|(p, r, ink)| (l.at(*p), *r, *ink))
        .filter(|d| (TOP - 0.5..=l.bottom + 0.5).contains(&d.0.1)).collect();
    let looks = c.lines;
    let spot = l.clone();
    let paint = canvas(|_, _, _| (), move |b, _, w, _| {
        let to = |(x, y): (f32, f32)| b.origin + point(px(x * k), px(y * k));
        let line = |w: &mut Window, at: &[(f32, f32)], look: &Line| {
            let at: Vec<_> = at.iter().map(|p| to(*p)).collect();
            if at.len() < 2 { return }
            if look.fill { ground(w, &at, to((0., l.bottom)).y, Rgba { a: 0.12, ..look.ink }) }
            stroke(w, &at, look.thick * k, &look.dash.iter().map(|d| d * k).collect::<Vec<_>>(), look.ink);
        };
        let upright = |w: &mut Window, x: f32, dash: &[f32], ink: Rgba| stroke(w, &[to((x, TOP)), to((x, l.bottom))], k, dash, ink);
        let last = lines.len().saturating_sub(1);
        for (from, till, ink) in &columns { w.paint_quad(gpui::fill(Bounds::from_corners(to((*from, TOP)), to((till.max(from + 1.), l.bottom))), *ink)) }
        for (top, under, ink, edge) in &bands {
            let (top, under): (Vec<_>, Vec<_>) = (top.iter().map(|p| to(*p)).collect(), under.iter().map(|p| to(*p)).collect());
            if top.len() < 2 { continue }
            strip(w, &top, &under, *ink);
            if let Some(ink) = edge { stroke(w, &top, k, &[3. * k, 2. * k], *ink) }
        }
        for (at, look) in lines.iter().zip(&looks).take(last) { line(w, at, look) }
        for v in l.ys.iter() { let y = l.y(*v); stroke(w, &[to((l.left, y)), to((l.right, y))], k, &[], LINE_SOFT) }
        for (x, ink) in &marks { upright(w, *x, &[3. * k, 3. * k], Rgba { a: ink.a * 0.8, ..*ink }) }
        if let Some((y, ink)) = level { stroke(w, &[to((l.left, y)), to((l.right, y))], k, &[4. * k, 3. * k], ink) }
        if let Some((x, ink)) = begins { stroke(w, &[to((x, TOP)), to((x, l.bottom))], 2. * k, &[], ink) }
        for (x, ink) in &feet { w.paint_quad(gpui::fill(Bounds::from_corners(to((x - 1., l.bottom - 7.)), to((x + 1., l.bottom))), *ink)) }
        if let Some(x) = guide { upright(w, x, &[], LINE_STRONG) }
        if let (Some(at), Some(look)) = (lines.last(), looks.last()) { line(w, at, look) }
        for (at, r, ink) in dots { dot(w, to(at), r * k, ink) }
        for (at, look) in lines.iter().zip(&looks) {
            for (i, p) in at.iter().enumerate() {
                let end = i + 1 == at.len();
                if look.dots == Dots::All || (look.dots == Dots::Last && end) { dot(w, to(*p), if end { 3.2 } else { 2.2 } * k, look.ink) }
            }
        }
    }).absolute().size_full();
    let all = div().id("chart").relative().size_full().child(paint).children(column_words).children(words).children(titles);
    let Some(h) = hover else { return Some(all.into_any_element()) };
    let gone = h.point_at.clone();
    let press = h.press.clone();
    Some(all
        .when_some(press, |d, press| d.cursor(crate::cursors::ROW).on_click(move |e, w, cx| {
            let at = e.position();
            press((spot.time(f32::from(at.x - b.origin.x) / k), at), w, cx)
        }))
        .on_mouse_move(move |e: &MouseMoveEvent, w, cx| (h.point_at)(Some((e.position.x - b.origin.x) / b.size.width), w, cx))
        .on_hover(move |on, w, cx| if !on { gone(None, w, cx) })
        .children(reading.filter(|r| !r.says.is_empty()).map(|r| deferred(anchored().position(point(b.right() + px(8.), b.top() - px(4.))).snap_to_window_with_margin(px(8.))
            .child({ let word = crate::places::word(|| format!("reading {}", r.says.text())); r.says.card().children(word) })).with_priority(2)))
        .into_any_element())
}

/// What a line's colour stands for: put these in a row under the chart.
pub fn key(line: &Line, words: impl Into<SharedString>) -> gpui::Div {
    div().flex().items_center().gap(px(4.)).body(XS).text_color(crate::theme::DIM).child(div().flex_none().w(px(10.)).h(px(2.)).bg(line.ink)).child(words.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn laid(lines: Vec<Line>, scale: Scale) -> Laid { Laid::new(&Chart { lines, scale, ..Chart::default() }, 400.).unwrap() }

    #[test]
    fn a_stepped_line_holds_each_number_until_the_next_and_ends_at_its_own_end() {
        assert_eq!(Line::steps(vec![(0., 1.), (50., 5.), (100., 8.)], 200.).corners(), [(0., 1.), (50., 1.), (50., 5.), (100., 5.), (100., 8.), (200., 8.)]);
        assert_eq!(Line::price(vec![(0., 1.), (f64::NAN, 2.), (50., 5.)]).corners(), [(0., 1.), (50., 5.)]);
    }
    #[test]
    fn a_price_that_never_moves_lies_in_the_middle() {
        for v in [100., 0.] {
            let l = laid(vec![Line::price(vec![(0., v), (1., v)])], Scale::Fit);
            assert!(l.y(v).is_finite() && l.y(v) >= TOP && l.y(v) <= l.bottom, "{l:?}");
        }
    }
    #[test]
    fn the_mouse_reads_the_nearest_time_and_stays_inside() {
        let l = laid(vec![Line::price(vec![(0., 1.), (100., 2.)])], Scale::Fit);
        assert_eq!((l.time(-5.), l.time(400.)), (0., 100.));
        assert!((l.time(l.x(40.)) - 40.).abs() < 0.01);
        assert_eq!(nearest(&[(0., 1.), (30., 2.), (90., 3.)], 40.), Some((30., 2.)));
        assert_eq!(nearest(&[], 40.), None);
    }
}
