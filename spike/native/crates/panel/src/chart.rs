//! The price history chart under the item's name: a view for each stretch of
//! time, last league's line on the same league days, and a price at the mouse.
use woke_ui::places::Placed as _;
use super::files::PATCHES;
use super::saved_day::{Ask, SavedPrices};
use super::ninja::{About, CARD_WELL, Kept, NINJA_BLUE, dot, line_and_fill, ninja_face, segments, stroke};
use gpui::{Bounds, Context, Div, MouseMoveEvent, Pixels, SharedString, Window, anchored, canvas, deferred, div, point, prelude::*, px};
use std::cell::Cell;
use std::rc::Rc;
use woke_net::js::civil_from_days;
use woke_net::prices::book::details_id;
use woke_net::prices::card::data_age;
use woke_net::prices::history::{
    ChartRange, DAY_MS, History, NinjaItem, Point, SameDayLine, last_days, league_series, ninja_week, point_prices, same_day_extend, same_day_point,
};
use woke_net::prices::units::Show;
use woke_net::trade::leagues::league_day;
use woke_ui::theme::*;
use woke_ui::widgets::{tip, tip_frame};

const W: f32 = 400.;
const H: f32 = 88.;
const TOP: f32 = 6.;
const RIGHT: f32 = 6.;
const BOTTOM: f32 = 16.;
/// Last league's line and its dot.
const LAST: gpui::Rgba = c(0x6a6256);
const LAST_DOT: gpui::Rgba = c(0x8a8070);

// ---- the shape ----

/// A line laid out on the 400 by 88 the chart is drawn in.
#[derive(Clone, Debug)]
pub struct Shape {
    pub dots: Vec<(f32, f32)>,
    /// The grid lines, top first: where, and the price there.
    pub ys: Vec<(f32, f64)>,
    pub left: f32,
    from: f64,
    to: f64,
    lo: f64,
    hi: f64,
}
impl Shape {
    /// `extend`: last league's line, which widens the box past today.
    pub fn new(points: &[Point], left: f32, extend: &[Point]) -> Option<Shape> {
        let [first, .., last] = points else { return None };
        let to = extend.iter().map(|p| p.ts).fold(last.ts, f64::max);
        let all = || points.iter().chain(extend).map(|p| p.chaos);
        let (mut lo, mut hi) = (all().fold(f64::INFINITY, f64::min), all().fold(f64::NEG_INFINITY, f64::max));
        if hi - lo < hi * 0.02 {
            lo *= 0.98;
            hi *= 1.02;
        }
        let pad = (hi - lo) * 0.08;
        lo = (lo - pad).max(0.);
        hi += pad;
        let mut s = Shape { dots: vec![], ys: vec![], left, from: first.ts, to, lo, hi };
        s.dots = points.iter().map(|p| (s.x(p.ts), s.y(p.chaos))).collect();
        s.ys = [hi - pad, (hi + lo) / 2., lo + if lo > 0. { pad } else { 0. }].map(|v| (s.y(v), v)).to_vec();
        Some(s)
    }
    fn x(&self, ts: f64) -> f32 {
        let w = W - self.left - RIGHT;
        self.left + if self.to == self.from { w } else { ((ts - self.from) / (self.to - self.from)) as f32 * w }
    }
    fn y(&self, chaos: f64) -> f32 {
        TOP + (1. - (chaos - self.lo) / (self.hi - self.lo)) as f32 * (H - TOP - BOTTOM)
    }
    fn time(&self, x: f32) -> f64 {
        let part = (x.clamp(self.left, W - RIGHT) - self.left) / (W - RIGHT - self.left);
        self.from + f64::from(part) * (self.to - self.from)
    }
}

// ---- dates in the PC's time ----

/// Minutes to add to UTC now, where the app is only looked at (woke-look).
#[cfg(not(windows))]
fn local_offset() -> f64 {
    // SAFETY: both only fill what they are given; an all-zero `tm` is a valid one.
    unsafe {
        let (now, mut here) = (libc::time(std::ptr::null_mut()), std::mem::zeroed::<libc::tm>());
        libc::localtime_r(&now, &mut here);
        here.tm_gmtoff as f64 / 60.
    }
}
/// Minutes to add to UTC now, from Windows.
#[cfg(windows)]
fn local_offset() -> f64 {
    #[repr(C)]
    #[derive(Default)]
    struct Time([u16; 8]);
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetLocalTime(t: *mut Time);
        fn GetSystemTime(t: *mut Time);
    }
    let (mut here, mut utc) = (Time::default(), Time::default());
    // SAFETY: both only fill the 16 bytes they are given.
    unsafe {
        GetSystemTime(&mut utc);
        GetLocalTime(&mut here);
    }
    // year, month, weekday, day, hour, minute, second, ms
    let minutes = |t: &Time| woke_net::js::days_from_civil(i64::from(t.0[0]), i64::from(t.0[1]), i64::from(t.0[3])) as f64 * 1440. + f64::from(t.0[4]) * 60. + f64::from(t.0[5]);
    ((minutes(&here) - minutes(&utc)) / 15.).round() * 15.
}
const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/// "14:05" on this PC's clock.
pub fn clock(ts: f64) -> String { Local(local_offset()).time(ts) }
/// A time moved to this PC's clock, so UTC sums give local days and hours.
pub fn local(ts: f64) -> f64 { ts + local_offset() * 60_000. }
/// "Dec 24, 2026, 14:05" on this PC's clock.
pub fn moment(ts: f64) -> String { let l = Local(local_offset()); format!("{}, {}", l.date(ts), l.time(ts)) }

#[derive(Clone, Copy)]
struct Local(f64);
impl Local {
    fn day(self, ts: f64) -> String {
        let (_, m, d) = civil_from_days(((ts / 60_000. + self.0) / 1440.).floor() as i64);
        format!("{} {d}", MONTHS[m as usize - 1])
    }
    fn date(self, ts: f64) -> String {
        let (y, m, d) = civil_from_days(((ts / 60_000. + self.0) / 1440.).floor() as i64);
        format!("{} {d}, {y}", MONTHS[m as usize - 1])
    }
    /// "2 Dec 2026".
    fn day_first(self, ts: f64) -> String {
        let (y, m, d) = civil_from_days(((ts / 60_000. + self.0) / 1440.).floor() as i64);
        format!("{d} {} {y}", MONTHS[m as usize - 1])
    }
    fn time(self, ts: f64) -> String {
        let at = (ts / 60_000. + self.0).floor().rem_euclid(1440.) as u32;
        format!("{:02}:{:02}", at / 60, at % 60)
    }
}

// ---- the chart ----

pub struct Chart {
    about: About,
    history: History,
    kept: Kept,
    open: bool,
    /// The view picked by hand on this check.
    picked: Option<ChartRange>,
    league: Vec<Point>,
    last: Option<SameDayLine>,
    /// poe.ninja was asked for this league's line.
    asked: bool,
    loading: bool,
    /// The app's own prices, and which item's last 24 hours were asked of them.
    saved: Option<SavedPrices>,
    day_of: Option<String>,
    /// Where the mouse is, along the 400.
    mouse: Option<f32>,
    /// The window's.
    width: f32,
    at: Rc<Cell<Bounds<Pixels>>>,
    local: Local,
}

/// What the mouse points at.
struct Pointed {
    x: f32,
    own: Option<(f32, f32)>,
    last: Option<(f32, f32)>,
    lines: Vec<Vec<(SharedString, bool)>>,
}

impl Chart {
    pub fn new(about: About, history: History, kept: Kept, _: &mut Context<Self>) -> Self {
        Chart {
            about, history, kept, open: false, picked: None, league: vec![], last: None, asked: false, loading: false, saved: None, day_of: None, mouse: None, width: super::WIDTH,
            at: Rc::default(), local: Local(local_offset()),
        }
    }
    pub fn set_width(&mut self, window: f32, cx: &mut Context<Self>) {
        self.width = window;
        cx.notify();
    }
    pub fn is_open(&self) -> bool {
        self.open
    }
    /// Where the 24h view comes from.
    pub fn set_saved(&mut self, saved: Option<SavedPrices>, cx: &mut Context<Self>) {
        self.saved = saved;
        self.load_day(cx);
    }
    pub fn set_open(&mut self, open: bool, cx: &mut Context<Self>) {
        (self.open, self.mouse) = (open, None);
        if open { PATCHES.want(cx, |_, _| ()) }
        self.load_day(cx);
        self.load(cx);
        cx.notify();
    }
    pub fn set_kept(&mut self, kept: Kept, cx: &mut Context<Self>) {
        self.kept = kept;
        cx.notify();
    }
    /// This search's own checks.
    pub fn set_mine(&mut self, mine: Vec<Point>, cx: &mut Context<Self>) {
        if self.kept.mine.is_empty() && mine.is_empty() { return }
        self.kept.mine = mine;
        cx.notify();
    }
    pub fn set_unit(&mut self, unit: woke_net::prices::units::PriceUnit, cx: &mut Context<Self>) {
        self.about.unit = unit;
        cx.notify();
    }
    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        self.load_day(cx);
        self.load(cx);
        cx.notify();
    }
    pub fn pick(&mut self, range: ChartRange, cx: &mut Context<Self>) {
        (self.picked, self.mouse) = (Some(range), None);
        self.load(cx);
        cx.notify();
    }
    /// Points at a part of the chart's width, 0 to 1.
    pub fn point_at(&mut self, part: Option<f32>, cx: &mut Context<Self>) {
        self.mouse = part.map(|p| p * W);
        cx.notify();
    }

    fn now(&self) -> f64 {
        self.about.market.client.now()
    }
    fn week(&self) -> Vec<Point> {
        self.about.near().map(|f| ninja_week(f.row.chaos, &f.row.graph, self.now())).unwrap_or_default()
    }
    pub fn series(&self, range: ChartRange) -> Vec<Point> {
        match range {
            ChartRange::Day => self.kept.day.clone(),
            ChartRange::ThreeDays => last_days(&self.week(), 3., self.now()),
            ChartRange::Week => self.week(),
            ChartRange::League => league_series(&self.league, self.about.near().map(|f| Point { ts: self.now(), chaos: f.row.chaos })),
            ChartRange::Mine => self.kept.mine.clone(),
        }
    }
    /// The views with something to draw, shortest first.
    pub fn ranges(&self) -> Vec<ChartRange> {
        let week = self.week().len();
        let three = self.series(ChartRange::ThreeDays).len();
        let mut can = vec![];
        if self.kept.day.len() >= 2 { can.push(ChartRange::Day) }
        if three >= 2 && three < week { can.push(ChartRange::ThreeDays) }
        if week >= 2 { can.push(ChartRange::Week) }
        if self.about.near().is_some_and(|f| !f.slug.is_empty()) { can.push(ChartRange::League) }
        if self.kept.mine.len() >= 2 { can.push(ChartRange::Mine) }
        can
    }
    pub fn range(&self) -> ChartRange {
        let can = self.ranges();
        self.picked.filter(|p| can.contains(p))
            .or_else(|| ChartRange::for_league_age(self.about.league_start, self.now()).opening(&can)).unwrap_or(ChartRange::Mine)
    }

    /// Reads the last 24 hours of saved prices, once an item, when the chart is open.
    fn load_day(&mut self, cx: &mut Context<Self>) {
        let Some(saved) = self.saved.clone().filter(|_| self.open) else { return };
        let ask = self.about.near().and_then(|f| Ask::new(&self.about, &f, 13, true));
        let of = ask.as_ref().map(Ask::of);
        if of == self.day_of { return }
        self.day_of = of.clone();
        self.kept.day = vec![];
        let Some(ask) = ask else { return };
        let read = cx.background_spawn(async move { ask.line(&saved) });
        cx.spawn(async move |this, cx| {
            let line = read.await;
            let _ = this.update(cx, |this, cx| {
                if this.day_of != of { return }
                match line { Some(line) => this.kept.day = line, None => this.day_of = None }
                // The view it opens on can be another one now.
                this.load(cx);
                cx.notify();
            });
        }).detach();
    }

    /// Asks poe.ninja for the league's line, once, when that view is on screen.
    fn load(&mut self, cx: &mut Context<Self>) {
        if !self.open || self.asked || self.range() != ChartRange::League { return }
        let Some(f) = self.about.near() else { return };
        let poe2 = self.about.poe2();
        let item = NinjaItem { league: self.about.league.clone(), kind: self.about.kind(&f), id: details_id(&f.row.name, f.row.variant.as_deref()), poe2 };
        let divine = self.about.rates().divine.filter(|_| poe2);
        let (mine, last) = (self.history.league_prices(item.clone()), self.history.same_day_last_league(item, self.about.league_start, divine));
        (self.asked, self.loading) = (true, true);
        cx.spawn(async move |this, cx| {
            let points = mine.await;
            let _ = this.update(cx, |this, cx| {
                this.league = points.unwrap_or_default();
                this.loading = false;
                cx.notify();
            });
            if let Ok(line) = last.await {
                let _ = this.update(cx, |this, cx| { this.last = line; cx.notify() });
            }
        }).detach();
    }

    fn price(&self, chaos: f64, divines: bool) -> String {
        self.about.rates().format(chaos, if divines { Show::Divine } else { Show::Chaos }, false)
    }

    fn pointed(&self, s: &Shape, points: &[Point], ghost: &[Point], range: ChartRange, divines: bool) -> Option<Pointed> {
        let mouse = self.mouse?;
        let near = |list: &[Point], ts: f64| list.iter().copied().min_by(|a, b| (a.ts - ts).abs().total_cmp(&(b.ts - ts).abs()));
        let ts = s.time(mouse);
        let plain = |t: String| (SharedString::from(t), false);
        let bold = |t: String| (SharedString::from(t), true);
        if let (Some(last), true) = (&self.last, ghost.len() >= 2) {
            // Each line's point of the same league day; past today only last league has one.
            let past = ts > points.last()?.ts + DAY_MS / 2.;
            let at = if past { near(ghost, ts)?.ts } else { near(points, ts)?.ts };
            let own = same_day_point(points, last.start, at).filter(|_| !past);
            let was = same_day_point(&last.points, last.start, at);
            let mut lines = vec![vec![plain(format!("League day {}", league_day(last.start, at)))]];
            if let Some(p) = own {
                lines.push(vec![bold(self.about.league.clone()), plain(format!(" {}: {}", self.local.date(p.ts), self.price(p.chaos, divines)))]);
            }
            if let Some(p) = was {
                lines.push(vec![bold(last.league.clone()), plain(format!(" (last league) {}: {}", self.local.date(p.ts - last.shift), self.price(p.chaos, divines)))]);
            }
            let dot = was.and_then(|p| Some((s.x(same_day_point(ghost, last.start, at)?.ts), s.y(p.chaos)))).filter(|d| (TOP - 0.5..=H - BOTTOM + 0.5).contains(&d.1));
            return Some(Pointed { x: s.x(own.map_or(at, |p| p.ts)), own: own.map(|p| (s.x(p.ts), s.y(p.chaos))), last: dot, lines });
        }
        let p = near(points, ts)?;
        // The app's own prices are times of day; poe.ninja's are daily.
        let timed = matches!(range, ChartRange::Day | ChartRange::Mine);
        let when = if timed { format!("{}, {}", self.local.day(p.ts), self.local.time(p.ts)) } else { self.local.day(p.ts) };
        let prices = point_prices(p.chaos, &self.about.market.prices.book().rates(self.about.unit));
        let rest: String = prices[1..].iter().map(|t| format!(" · {t}")).collect();
        let at = (s.x(p.ts), s.y(p.chaos));
        Some(Pointed { x: at.0, own: Some(at), last: None, lines: vec![vec![plain(when)], vec![bold(prices[0].clone()), plain(rest)]] })
    }

    fn drawing(&self, range: ChartRange, cx: &mut Context<Self>) -> Option<Div> {
        let points = self.series(range);
        let ghost = match &self.last {
            Some(l) if range == ChartRange::League => same_day_extend(&l.points, &points),
            _ => vec![],
        };
        let divine = self.about.rates().divine;
        let divines = divine.is_some_and(|d| d > 0. && points.iter().any(|p| p.chaos >= d));
        let wide = |s: &Shape| s.ys.iter().map(|y| self.price(y.1, divines).chars().count()).max().unwrap_or(0) as f32 * 6.5;
        // Room on the left for the widest price.
        let left = Shape::new(&points, 34., &ghost).map(|s| (wide(&s).ceil() + 6.).max(34.))?;
        let s = Shape::new(&points, left, &ghost)?;
        let k = (self.width - super::frame::SIDES) / W;
        let span = points[points.len() - 1].ts - points[0].ts;
        let day = |ts: f64| if span > 2. * DAY_MS { self.local.day(ts) } else { self.local.time(ts) };
        let (start, end) = (s.dots[0], s.dots[s.dots.len() - 1]);

        // Words: where, which side of it they sit, and what.
        let mut words: Vec<(f32, f32, bool, String, gpui::Rgba)> = s.ys.iter().map(|(y, v)| (left - 4., y + 3., true, self.price(*v, divines), FAINT)).collect();
        words.push((start.0, H - 3., false, day(points[0].ts), FAINT));
        if ghost.is_empty() || end.0 - start.0 >= 70. { words.push((end.0, H - 3., true, day(points[points.len() - 1].ts), FAINT)) }
        if let (Some(l), Some(g)) = (&self.last, ghost.last()) {
            let edge = W - RIGHT;
            if edge - end.0 >= 40. { words.push((edge, H - 3., true, format!("day {}", league_day(l.start, g.ts)), FAINT)) }
            let (x, y, back) = if end.0 > W - 44. { (end.0 - 6., end.1 - 6., true) } else { (end.0 + 6., end.1 + 3., false) };
            words.push((x, y, back, format!("day {}", l.day), DIM));
        }
        // A thin line at each game patch, its version beside it where there's room.
        let patches: Vec<_> = PATCHES.get().map(|p| p.within(self.about.poe2(), s.from, s.to)).unwrap_or_default().into_iter().map(|m| (s.x(m.at), m)).collect();
        let line: Vec<(f32, f32)> = ghost.iter().map(|p| (s.x(p.ts), s.y(p.chaos))).collect();
        let labels = super::patch_marks::place(&patches.iter().map(|(x, m)| (*x, m.label.len())).collect::<Vec<_>>(), (s.left, W - RIGHT), (TOP, H - BOTTOM), &s.dots, &line);
        words.extend(patches.iter().zip(labels).filter_map(|((_, m), at)| at.map(|(x, y)| (x, y + 10., false, m.label.clone(), INFO))));
        let marks: Vec<_> = patches.iter().enumerate().map(|(i, (x, m))| {
            div().placed(("patch", i)).absolute().left(px((x - 3.) * k)).top(px(TOP * k)).w(px(6. * k)).h(px((H - TOP - BOTTOM) * k))
                .tooltip(tip(format!("{} · {}", m.title, self.local.day_first(m.at))))
        }).collect();
        let patched: Vec<f32> = patches.iter().map(|p| p.0).collect();
        let words = words.into_iter().map(|(x, y, back, text, colour)| {
            // The words' line sits 11 above and 3 under its base.
            let d = div().absolute().top(px((y - 11.) * k)).h(px(14. * k)).flex().items_center().whitespace_nowrap().num(px(11. * k)).text_color(colour).child(text);
            if back { d.right(px((W - x) * k)) } else { d.left(px(x * k)) }
        }).collect::<Vec<_>>();

        let pointed = self.pointed(&s, &points, &ghost, range, divines);
        let ghost: Vec<(f32, f32)> = ghost.iter().map(|p| (s.x(p.ts), s.y(p.chaos))).collect();
        let every = range == ChartRange::Mine || s.dots.len() <= 10;
        let hover = pointed.as_ref().map(|p| (p.x, p.own, p.last));
        let at = self.at.clone();
        let paint = canvas(move |b, _, _| at.set(b), move |b, _, w, _| {
            let to = |(x, y): (f32, f32)| b.origin + point(px(x * k), px(y * k));
            let all = |l: &[(f32, f32)]| l.iter().map(|p| to(*p)).collect::<Vec<_>>();
            let base = H - BOTTOM;
            stroke(w, &all(&ghost), 2. * k, &[4. * k, 3. * k], LAST);
            for (y, _) in &s.ys { stroke(w, &all(&[(s.left, *y), (W - RIGHT, *y)]), k, &[], LINE_SOFT) }
            for x in &patched { stroke(w, &all(&[(*x, TOP), (*x, base)]), k, &[3. * k, 3. * k], gpui::Rgba { a: 0.8, ..INFO }) }
            if let Some((x, ..)) = hover { stroke(w, &all(&[(x, TOP), (x, base)]), k, &[], LINE_STRONG) }
            line_and_fill(w, &all(&s.dots), to((0., base)).y, ACCENT, 0.12, 1.6 * k);
            if let Some((_, own, last)) = hover {
                if let Some(p) = own { dot(w, to(p), 3. * k, ACCENT) }
                if let Some(p) = last { dot(w, to(p), 2.6 * k, LAST_DOT) }
            }
            for (i, p) in s.dots.iter().enumerate() {
                let end = i == s.dots.len() - 1;
                if every || end { dot(w, to(*p), if end { 3.2 } else { 2.2 } * k, ACCENT) }
            }
        }).absolute().size_full();
        let b = self.at.get();
        Some(div().relative().w_full().h(px(H * k)).child(div().placed("price-chart").absolute().size_full()
            .on_mouse_move(cx.listener(|this, e: &MouseMoveEvent, _, cx| {
                let b = this.at.get();
                this.point_at(Some((e.position.x - b.origin.x) / b.size.width), cx);
            }))
            .on_hover(cx.listener(|this, on: &bool, _, cx| if !on { this.point_at(None, cx) }))
            .child(paint).children(words).children(marks))
            .children(pointed.map(|p| deferred(anchored().position(point(b.origin.x + b.size.width + px(8.), b.origin.y - px(4.))).snap_to_window_with_margin(px(8.))
                .child(tip_frame().max_w(px(300.)).num(SM).flex().flex_col().gap(px(3.)).children(p.lines.into_iter().map(|l| {
                    div().flex().flex_wrap().children(l.into_iter().map(|(t, strong)| div().when(strong, |d| d.semibold()).child(t)))
                })))).with_priority(2))))
    }

    fn empty_text(&self, range: ChartRange) -> &'static str {
        match range {
            _ if self.loading => "Reading saved prices…",
            ChartRange::League => "No league history from poe.ninja for this item.",
            ChartRange::Mine => "Check this search again later to build up its history.",
            _ => "Not enough points to draw.",
        }
    }
}

impl Render for Chart {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let can = self.ranges();
        if !self.open || can.is_empty() { return div().into_any_element() }
        let range = self.range();
        let prices = &self.about.market.prices;
        let age = data_age(&self.about.rates(), prices.book().updated_at, self.now(), prices.is_loading());
        let me = cx.entity();
        let url = self.about.near().map(|f| f.url);
        let drawing = self.drawing(range, cx);
        div().mx(px(-16.)).mb(px(8.)).flex().flex_col().bg(CARD_WELL).border_b_1().border_color(LINE).text_color(FG).num(MD)
            .children(age.filter(|a| a.stale).map(|a| div().px(px(16.)).pt(px(6.)).num(SM).line_height(px(17.)).text_color(WARN).child(a.text)))
            .child(div().flex().flex_col().gap(px(4.)).px(px(16.)).pt(px(6.)).pb(px(8.)).border_t_1().border_color(LINE_SOFT)
                .child(div().flex().items_center().gap(px(6.))
                    .map(|d| if can.len() > 1 {
                        d.child(segments("chart-range", can.iter().map(|r| (*r, r.label())).collect(), range, move |r, _, cx| me.update(cx, |this, cx| this.pick(r, cx))))
                    } else {
                        d.child(div().num(px(12.)).text_color(DIM).child(range.label()))
                    })
                    .child(div().flex_1())
                    .children(url.map(|url| div().placed("chart-link").flex().items_center().gap(px(4.)).text_color(FAINT).cursor_pointer().hover(|s| s.text_color(NINJA_BLUE))
                        .child(ninja_face(15.)).child(icon('\u{f35d}', XS)).tooltip(tip("Open this item on poe.ninja"))
                        .on_click(cx.listener(move |_, _, _, cx| woke_ui::open_link(&url, cx))))))
                .map(|d| match drawing {
                    Some(drawn) => d.child(drawn),
                    None => d.child(div().py(px(6.)).num(px(12.)).text_color(FAINT).child(self.empty_text(range))),
                }))
            .into_any_element()
    }
}
