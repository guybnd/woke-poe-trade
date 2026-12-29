//! The price history chart under the item's name: a view for each stretch of
//! time, last league's line on the same league days, and a price at the mouse.
use woke_ui::places::Placed as _;
use super::files::PATCHES;
use super::saved_day::{Ask, KEPT_DAYS, SavedPrices};
use super::ninja::{About, CARD_WELL, Kept, NINJA_BLUE, ninja_face, segments};
use gpui::{AnyElement, Context, SharedString, Window, div, prelude::*, px};
use std::rc::Rc;
use woke_net::js::civil_from_days;
use woke_net::prices::book::details_id;
use woke_net::prices::card::data_age;
use woke_net::prices::past::WEEK;
use woke_net::prices::history::{
    ChartRange, DAY_MS, History, NinjaItem, Point, SameDayLine, league_series, point_prices, price_line, same_day_extend, same_day_point,
};
use woke_net::prices::units::Show;
use woke_net::trade::leagues::league_day;
use woke_ui::theme::*;
use woke_ui::parts::chart::{self as drawn, Compared, Dots, Hover, Line, Mark, Reading, Says, Side};
use woke_ui::parts::on;
use woke_ui::widgets::tip;

/// What it was drawn for; a window of another width draws it bigger or smaller.
const W: f32 = 400.;
/// The dot on last league's line.
const LAST_DOT: gpui::Rgba = c(0x8a8070);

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
use woke_base::time::MONTHS;

/// "14:05" on this PC's clock.
pub fn clock(ts: f64) -> String { Local(local_offset()).time(ts) }
/// "Dec 24" on this PC's clock.
pub fn day(ts: f64) -> String { Local(local_offset()).day(ts) }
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

/// The game's patches in this time, as marks on a chart: none until `want_patches` read them.
pub fn patches(poe2: bool, from: f64, to: f64) -> Vec<Mark> {
    let local = Local(local_offset());
    PATCHES.get().map(|p| p.within(poe2, from, to, &super::patch_marks::seen(poe2))).unwrap_or_default().into_iter().map(|m| {
        let day = local.day_first(m.at);
        let title = if m.seen { format!("{}, seen {day} (first game start on it; the patch can be older)", m.title) } else { format!("{} · {day}", m.title) };
        Mark { at: m.at, title: title.into(), label: m.label.into(), ink: INFO }
    }).collect()
}
/// Reads the patches, and draws `cx`'s view again once they are there.
pub fn want_patches<E: 'static>(cx: &mut Context<E>) { PATCHES.want(cx, |_, _| ()) }
/// Reads them of the data now in use, for every chart that is open.
pub fn read_patches<E: 'static>(cx: &mut Context<E>) { PATCHES.want(cx, |_, cx| cx.refresh_windows()) }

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
    /// Goes up with a new league: an answer still on its way is of the one before.
    reads: u32,
    /// The app's own prices, and which item's were asked of them.
    saved: Option<SavedPrices>,
    day_of: Option<String>,
    /// Where the mouse is, from 0 to 1 over its width.
    mouse: Option<f32>,
    /// The window's.
    width: f32,
    local: Local,
}

impl Chart {
    pub fn new(about: About, history: History, kept: Kept, _: &mut Context<Self>) -> Self {
        Chart {
            about, history, kept, open: false, picked: None, league: vec![], last: None, asked: false, loading: false, reads: 0, saved: None, day_of: None, mouse: None, width: super::WIDTH - super::frame::SIDES,
            local: Local(local_offset()),
        }
    }
    /// The width left for it in the window.
    pub fn set_width(&mut self, inner: f32, cx: &mut Context<Self>) {
        self.width = inner;
        cx.notify();
    }
    pub fn is_open(&self) -> bool {
        self.open
    }
    /// Where the half-hourly prices come from.
    pub fn set_saved(&mut self, saved: Option<SavedPrices>, cx: &mut Context<Self>) {
        self.saved = saved;
        self.load_day(cx);
    }
    pub fn set_open(&mut self, open: bool, cx: &mut Context<Self>) {
        (self.open, self.mouse) = (open, None);
        if open { want_patches(cx) }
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
    /// What was read is of the league before, or worth something else in this one.
    pub fn set_league(&mut self, league: &str, start: Option<f64>, cx: &mut Context<Self>) {
        (self.about.league, self.about.league_start) = (league.into(), start);
        (self.league, self.last, self.asked, self.loading) = (vec![], None, false, false);
        self.reads += 1;
        self.refresh(cx);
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
        self.mouse = part;
        cx.notify();
    }

    fn now(&self) -> f64 {
        self.about.market.client.now()
    }
    fn last(&self, days: f64) -> Vec<Point> {
        self.about.near().map(|f| price_line(&self.kept.saved, f.row.chaos, &f.row.graph, self.now(), days, self.about.poe2())).unwrap_or_default()
    }
    pub fn series(&self, range: ChartRange) -> Vec<Point> {
        match range {
            ChartRange::Day => self.last(1.),
            ChartRange::ThreeDays => self.last(3.),
            ChartRange::Week => self.last(WEEK as f64),
            ChartRange::League => league_series(&self.league, self.about.near().map(|f| Point { ts: self.now(), chaos: f.row.chaos })),
            ChartRange::Mine => self.kept.mine.clone(),
        }
    }
    /// The views with something to draw, shortest first.
    pub fn ranges(&self) -> Vec<ChartRange> {
        let (three, week) = (self.series(ChartRange::ThreeDays), self.series(ChartRange::Week));
        let day = self.now() - DAY_MS;
        let mut can = vec![];
        // poe.ninja's daily prices alone are no line of a day.
        if self.kept.saved.iter().filter(|p| p.ts >= day).count() >= 2 { can.push(ChartRange::Day) }
        // Only when the week goes further back.
        if three.len() >= 2 && week[0].ts < three[0].ts - DAY_MS / 2. { can.push(ChartRange::ThreeDays) }
        if week.len() >= 2 { can.push(ChartRange::Week) }
        if self.about.near().is_some_and(|f| !f.slug.is_empty()) { can.push(ChartRange::League) }
        if self.kept.mine.len() >= 2 { can.push(ChartRange::Mine) }
        can
    }
    pub fn range(&self) -> ChartRange {
        let can = self.ranges();
        self.picked.filter(|p| can.contains(p))
            .or_else(|| ChartRange::for_league_age(self.about.league_start, self.now()).opening(&can)).unwrap_or(ChartRange::Mine)
    }

    /// Reads the saved prices, once an item, when the chart is open.
    fn load_day(&mut self, cx: &mut Context<Self>) {
        let Some(saved) = self.saved.clone().filter(|_| self.open) else { return };
        let ask = self.about.near().and_then(|f| Ask::new(&self.about, &f, KEPT_DAYS));
        let of = ask.as_ref().map(Ask::of);
        if of == self.day_of { return }
        self.day_of = of.clone();
        self.kept.saved = vec![];
        let Some(ask) = ask else { return };
        let read = cx.background_spawn(async move { ask.line(&saved) });
        cx.spawn(async move |this, cx| {
            let line = read.await;
            let _ = this.update(cx, |this, cx| {
                if this.day_of != of { return }
                match line { Some(line) => this.kept.saved = line, None => this.day_of = None }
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
        let of = self.reads;
        cx.spawn(async move |this, cx| {
            let points = mine.await;
            let _ = this.update(cx, |this, cx| {
                if this.reads != of { return }
                this.league = points.unwrap_or_default();
                this.loading = false;
                cx.notify();
            });
            if let Ok(line) = last.await {
                let _ = this.update(cx, |this, cx| if this.reads == of { this.last = line; cx.notify() });
            }
        }).detach();
    }

    fn price(&self, chaos: f64, divines: bool) -> String {
        self.about.rates().format(chaos, if divines { Show::Divine } else { Show::Chaos }, false)
    }

    /// Last league's line, as far as it's drawn.
    fn ghost(&self, range: ChartRange, points: &[Point]) -> Vec<Point> {
        match &self.last {
            Some(l) if range == ChartRange::League => same_day_extend(&l.points, points),
            _ => vec![],
        }
    }
    /// Prices are written in divines when one of them reaches one.
    fn divines(&self, points: &[Point]) -> bool { self.about.rates().divine.is_some_and(|d| d > 0. && points.iter().any(|p| p.chaos >= d)) }

    fn pointed(&self, ts: f64, range: ChartRange) -> Option<Reading> {
        let points = self.series(range);
        let (ghost, divines) = (self.ghost(range, &points), self.divines(&points));
        let near = |list: &[Point], ts: f64| list.iter().copied().min_by(|a, b| (a.ts - ts).abs().total_cmp(&(b.ts - ts).abs()));
        let poe2 = self.about.poe2();
        if let (Some(last), true) = (&self.last, ghost.len() >= 2) {
            // Each line's point of the same league day; past today only last league has one.
            let past = ts > points.last()?.ts + DAY_MS / 2.;
            let at = if past { near(&ghost, ts)?.ts } else { near(&points, ts)?.ts };
            let own = same_day_point(&points, last.start, at).filter(|_| !past);
            let was = same_day_point(&last.points, last.start, at);
            let row = |line: Line, name: &str, note: &'static str, ts: f64, chaos: f64| Compared {
                ink: line.ink, dashed: !line.dash.is_empty(), name: name.to_string().into(), note: note.into(),
                day: self.local.date(ts).into(), price: self.price(chaos, divines), main: note.is_empty(),
            };
            let rows = own.map(|p| row(Line::price(vec![]), &self.about.league, "", p.ts, p.chaos)).into_iter()
                .chain(was.map(|p| row(Line::before(vec![]), &last.league, "(last league)", p.ts - last.shift, p.chaos))).collect();
            let says = Says::Compared { when: format!("League day {}", league_day(last.start, at)).into(), rows, poe2 };
            let dot = was.and_then(|p| Some(((same_day_point(&ghost, last.start, at)?.ts, p.chaos), 2.6, LAST_DOT)));
            return Some(Reading { at: own.map_or(at, |p| p.ts), dots: own.map(|p| ((p.ts, p.chaos), 3., ACCENT)).into_iter().chain(dot).collect(), says });
        }
        let p = near(&points, ts)?;
        // The app's own prices are times of day; poe.ninja's are daily.
        let timed = matches!(range, ChartRange::Day | ChartRange::Mine) || range != ChartRange::League && self.kept.saved.contains(&p);
        let when = if timed { format!("{}, {}", self.local.day(p.ts), self.local.time(p.ts)) } else { self.local.day(p.ts) };
        let prices = point_prices(p.chaos, &self.about.market.prices.book().rates(self.about.unit));
        Some(Reading { at: p.ts, dots: vec![((p.ts, p.chaos), 3., ACCENT)], says: Says::Price { when: when.into(), prices, poe2 } })
    }

    fn drawing(&self, range: ChartRange, cx: &mut Context<Self>) -> Option<AnyElement> {
        let points = self.series(range);
        let [first, .., last] = points[..] else { return None };
        let (ghost, divines) = (self.ghost(range, &points), self.divines(&points));
        let to = ghost.iter().map(|p| p.ts).fold(last.ts, f64::max);
        let day = |ts: f64| SharedString::from(if last.ts - first.ts > 2. * DAY_MS { self.local.day(ts) } else { self.local.time(ts) });
        let mut under = vec![(first.ts, Side::Right, day(first.ts)), (last.ts, Side::Left, day(last.ts))];
        let mut notes = vec![];
        if let (Some(l), Some(g)) = (&self.last, ghost.last()) {
            under.push((to, Side::Left, format!("day {}", league_day(l.start, g.ts)).into()));
            notes.push(((last.ts, last.chaos), format!("day {}", l.day).into(), DIM));
        }
        let at = |all: &[Point]| all.iter().map(|p| (p.ts, p.chaos)).collect::<Vec<_>>();
        let mut own = Line::price(at(&points));
        if range == ChartRange::Mine { own.dots = Dots::All }
        let (rates, me, me2) = (self.about.rates(), cx.entity(), cx.entity());
        let c = drawn::Chart {
            lines: vec![Line::before(at(&ghost)), own], span: Some((first.ts, to)), left: 34., zoom: self.width / W, under, notes,
            number: Rc::new(move |v| rates.format(v, if divines { Show::Divine } else { Show::Chaos }, false).into()),
            marks: patches(self.about.poe2(), first.ts, to),
            ..Default::default()
        };
        let hover = Hover { part: self.mouse, point_at: on(move |part, _, cx| me.update(cx, |c, cx| c.point_at(part, cx))), press: None, read: Rc::new(move |t, cx| me2.read(cx).pointed(t, range)) };
        Some(div().placed("price-chart").relative().w_full().flex_none().child(drawn::chart("price-line", c, Some(hover))).into_any_element())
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
