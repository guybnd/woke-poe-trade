//! The net worth line: a point a read, with what is at Faustus on top, small
//! ticks where things sold, your maps behind it, and what the mouse says of a
//! read. A click opens a card with what changed there.
use super::bits::*;
use super::sold;
use crate::away::Away;
use crate::feature::{Do, State};
use crate::ledger::{self, Drawn, Range};
use crate::line_marks::{self, Map, Sold};
use crate::price::Category;
use crate::sale::Sale;
use crate::words;
use gpui::{AnyElement, App, Div, Entity, Rgba, Window, div, prelude::*, px};
use std::rc::Rc;
use std::sync::Arc;
use woke_net::prices::units::format_amount;
use woke_ui::parts::chart::{Band, Chart, Column, Dots, Hover, Line, Reading, Said, Says, Scale, Side};
use woke_ui::parts::look::*;
use woke_ui::parts::{On, item, on};
use woke_ui::places::Placed as _;
use woke_ui::text_input::{Field, well};
use woke_ui::widgets::{button, tip_frame};

pub const INKS: [Rgba; 5] = [CURRENCY, NORMAL, DIVINATION, UNIQUE, FAINT];
/// How near a sale's tick the mouse has to be.
const NEAR: f64 = 6.;
const MOST_SOLD: usize = 6;

/// What a chart shows.
#[derive(Clone, Default)]
pub struct Piece {
    pub series: Rc<Vec<Drawn>>,
    /// At Faustus, a number a point. None: nothing to show, or it isn't counted.
    pub listed: Option<Rc<Vec<f64>>>,
    pub sales: Arc<Away<Sale>>,
    pub maps: Vec<Map>,
    pub by_kind: bool,
    pub goal: Option<f64>,
    /// Where the run going on began.
    pub began: Option<i64>,
}
impl Piece {
    pub fn on_top(&self, i: usize) -> f64 { self.listed.as_ref().filter(|_| !self.by_kind).and_then(|l| l.get(i)).copied().unwrap_or(0.).max(0.) }
    pub fn span(&self) -> Option<(i64, i64)> { let (a, b) = (self.series.first()?.at, self.series.last()?.at); Some((a, if a == b { a + 1 } else { b })) }
    /// Those between the read before point `i` and it.
    fn sold(&self, i: usize) -> Vec<(usize, &Sale)> {
        // The first counts only sales at its own time, not the league before it.
        let (to, from) = (self.series[i].at, if i > 0 { self.series[i - 1].at } else { self.series[i].at - 1 });
        self.sales.iter().enumerate().filter(|(_, s)| s.at > from && s.at <= to).collect()
    }
    /// The point a time stands for: on a sale's tick the read that counts it, else the nearest.
    fn at(&self, t: f64, near: f64, ticks: &[i64]) -> Option<usize> {
        let on = ticks.iter().copied().min_by(|a, b| (*a as f64 - t).abs().total_cmp(&(*b as f64 - t).abs())).filter(|x| (*x as f64 - t).abs() <= near);
        on.and_then(|x| self.series.iter().position(|p| p.at >= x)).or_else(|| (0..self.series.len()).min_by(|a, b| (self.series[*a].at as f64 - t).abs().total_cmp(&(self.series[*b].at as f64 - t).abs())))
    }
}
fn worth(s: &State, x: &Sale) -> Option<f64> { s.rates.chaos(&x.price).map(|c| match s.divine { Some(d) if d > 0. => c / d, _ => c }) }
fn marks(s: &State, l: &[(usize, &Sale)]) -> Vec<Sold> { l.iter().map(|(_, x)| Sold { at: x.at, worth: worth(s, x), out: s.out.sale.contains(&x.id) }).collect() }
fn ticks(ui: &Ui, p: &Piece) -> Vec<line_marks::Tick> {
    let Some((a, b)) = p.span().filter(|_| !p.by_kind && p.series.len() > 1) else { return vec![] };
    line_marks::ticks(&marks(&ui.s, &p.sales.iter().enumerate().collect::<Vec<_>>()), a, b, 48.)
}
/// How much of each kind lies under each: the bottoms and tops of the stack.
fn stacked(s: &[Drawn]) -> Vec<Band> {
    let mut base = vec![0.; s.len()];
    Category::ALL.iter().map(|c| {
        let points = s.iter().enumerate().map(|(i, p)| { let from = base[i]; base[i] += p.by[*c as usize]; (p.at as f64, from, base[i]) }).collect();
        Band { points, ink: Rgba { a: 0.55, ..INKS[*c as usize] }, edge: None }
    }).collect()
}
/// `axes`: values at the side and times under it.
pub fn chart_of(ui: &Ui, p: &Piece, height: f32, axes: bool) -> Chart {
    let s = &p.series;
    let Some((t0, t1)) = p.span().filter(|_| s.len() > 1) else { return Chart { height, ..Chart::default() } };
    let (mut lo, mut hi) = s.iter().enumerate().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), (i, x)| (a.min(x.div), b.max(x.div + p.on_top(i))));
    // The goal joins the scale when it's within reach of the line.
    if let Some(g) = p.goal.filter(|g| *g <= hi * 1.5) { hi = hi.max(g) }
    if p.by_kind { lo = 0. }
    if hi == lo { (lo, hi) = ((lo - 1.).max(0.), hi + 1.) }
    let line = Line { points: s.iter().map(|x| (x.at as f64, x.div)).collect(), stepped: false, until: None, ink: ACCENT, thick: 1.5, dash: &[], fill: true, dots: Dots::None };
    let mut bands = if p.by_kind { stacked(s) } else { vec![] };
    if !p.by_kind && p.listed.is_some() { bands.push(Band { points: s.iter().enumerate().map(|(i, x)| (x.at as f64, x.div, x.div + p.on_top(i))).collect(), ink: Rgba { a: 0.24, ..HIGHER }, edge: Some(Rgba { a: 0.85, ..HIGHER }) }) }
    let seen: Vec<&Map> = p.maps.iter().filter(|m| !p.by_kind && m.to > t0 && m.from < t1).collect();
    let best = seen.iter().filter_map(|m| Some((m.from, m.gain.filter(|g| *g > 0.)?))).fold(None, |b: Option<(i64, f64)>, m| if b.is_some_and(|b| b.1 >= m.1) { b } else { Some(m) });
    let columns = seen.iter().map(|m| {
        let top = best.is_some_and(|b| b.0 == m.from);
        Column { from: m.from.max(t0) as f64, to: m.to.min(t1) as f64, ink: if top { Rgba { a: 0.13, ..GOLD } } else { Rgba { a: 0.05, ..FG } }, label: if top { format!("{} {}", m.name, words::signed(m.gain.unwrap_or(0.))).into() } else { "".into() } }
    }).collect();
    let feet = ticks(ui, p).iter().map(|t| (t.at as f64, Rgba { a: if t.out { 0.35 } else { 1. }, ..ACCENT })).collect();
    let (values, under) = if axes {
        // Those that read the same once rounded show once.
        let mut v = line_marks::values(lo, hi, 3.);
        v.dedup_by_key(|v| format_amount(*v));
        let (all, day) = line_marks::times(t0, t1, 7.);
        let long = t1 - t0 > 14 * ledger::DAY_MS;
        let part = |t: i64| (t - t0) as f64 / (t1 - t0) as f64;
        (v, all.into_iter().filter(|t| (0.04..=0.92).contains(&part(*t))).map(|t| (t as f64, Side::Middle, line_marks::time_word(t, day, long).into())).collect())
    } else { (vec![], vec![]) };
    Chart {
        lines: vec![if p.by_kind { Line { ink: Rgba { a: 0., ..ACCENT }, fill: false, ..line } } else { line }], span: Some((t0 as f64, t1 as f64)), scale: Scale::Between(lo, hi), number: Rc::new(|v| format_amount(v).into()), under, height, bands, columns, values,
        level: p.goal.filter(|g| *g >= lo && *g <= hi).map(|g| (g, UP)), feet, begins: p.began.filter(|b| *b >= t0 && *b <= t1).map(|b| (b as f64, Rgba { a: 0.7, ..GOLD })), ..Chart::default()
    }
}
/// After a sale that you left out of the totals.
const LEFT_OUT: &str = " · left out";
/// "Sold 3 items · 1.2 d · 1 left out".
fn sold_line(ui: &Ui, l: &[Sold]) -> Option<(String, bool)> {
    let (n, sum, out) = line_marks::sold(l);
    let unit = ui.money.unit();
    if n > 0 { Some((format!("Sold {}{}{}", words::many(n, "item", "items"), if sum > 0. { format!(" · {} {unit}", format_amount(sum)) } else { String::new() }, if out > 0 { format!(" · {out} left out") } else { String::new() }), true)) }
        else if out > 0 { Some((format!("Sold {}, left out", words::many(out, "item", "items")), false)) } else { None }
}
/// What there is to say of a read before its items: each line, and whether it's one that counts.
fn lead(ui: &Ui, p: &Piece, i: usize) -> Vec<(String, Rgba)> {
    let (x, unit, top) = (&p.series[i], ui.money.unit(), p.on_top(i));
    let mut out = vec![(format!("{} · {} {unit}{}", line_marks::when(x.at, ui.now), format_amount(x.div + top), x.net.map_or(String::new(), |n| format!(" · {} {unit}", words::signed(n)))), GOLD_HI)];
    if top > 0. { out.push((format!("Stash {} {unit} · At Faustus {} {unit}", format_amount(x.div), format_amount(top)), HIGHER)) }
    if let Some(m) = line_marks::map_of(&p.maps, x.at).filter(|_| !p.by_kind) { out.push((format!("{}{}", m.name, m.gain.map_or(String::new(), |g| format!(" · {} {unit}", words::signed(g)))), FG)) }
    if let Some((t, counts)) = sold_line(ui, &marks(&ui.s, &p.sold(i))) { out.push((t, if counts { GOLD } else { DIM })) }
    if let Some(c) = x.spent.filter(|s| *s != 0.) { out.push((format!("Purchase: {} {unit}, not counted as a loss", format_amount(c)), INFO)) }
    if x.daily { out.push(("That day's last read".into(), DIM)) }
    out
}
/// The dearest of them first.
fn dearest<'a>(s: &State, mut l: Vec<(usize, &'a Sale)>) -> Vec<(usize, &'a Sale)> { l.sort_by(|a, b| worth(s, b.1).unwrap_or(-1.).total_cmp(&worth(s, a.1).unwrap_or(-1.))); l }
fn words_of(ui: &Ui, s: &Sale) -> (String, String) { let (p, c) = sold::price_text(ui, s); (s.base_label(), if c.is_some() { format!("{p} {}", ui.money.unit()) } else { p }) }
/// The switch of a read that is a purchase, or may be one.
fn switch(s: &State, at: i64) -> Option<(&'static str, Option<&'static str>)> {
    let i = s.gains.0.iter().position(|g| g.at == at)?;
    ledger::mark_action(&s.gains.0[i], woke_sessions::spend::shares(&s.gains.0).get(i)?.back)
}
/// What the mouse says over it. `wide`: how wide the line is drawn. `press`: a click on a read.
pub fn hover(ui: &Ui, p: &Piece, part: Option<f32>, wide: f32, point_at: On<Option<f32>>, press: Option<On<(usize, gpui::Point<gpui::Pixels>)>>) -> Option<Hover> {
    let (t0, t1) = p.span().filter(|_| p.series.len() > 1)?;
    let near = NEAR / f64::from(wide.max(1.)) * (t1 - t0) as f64;
    let feet: Rc<Vec<i64>> = Rc::new(ticks(ui, p).iter().map(|t| t.at).collect());
    let clicks = press.is_some();
    let read = { let (ui, p, feet) = (ui.clone(), p.clone(), feet.clone()); move |t: f64, _: &App| {
        let i = p.at(t, near, &feet)?;
        let x = &p.series[i];
        let mut says: Vec<Said> = lead(&ui, &p, i).into_iter().enumerate().map(|(n, (t, _))| vec![(t.into(), n == 0)].into()).collect();
        let all = dearest(&ui.s, p.sold(i));
        says.extend(all.iter().take(MOST_SOLD).map(|(_, s)| { let (name, price) = words_of(&ui, s); let (f, out) = (s.fact(), sold::is_out(&ui, s)); Said { words: vec![(format!("{name}{}  ", if f.is_empty() { f } else { format!(" {f}") }).into(), false), (price.into(), true)], art: Some(s.icon.clone().into()), faded: out, after: out.then(|| LEFT_OUT.into()) } }));
        if all.len() > MOST_SOLD { says.push(vec![(format!("+{} more sold", all.len() - MOST_SOLD).into(), false)].into()) }
        if clicks && (!x.top.is_empty() || !x.daily && x.net.is_some() && switch(&ui.s, x.at).is_some()) { says.push(vec![("Click for what changed".into(), false)].into()) }
        let high = if p.by_kind { x.by.iter().sum() } else { x.div + p.on_top(i) };
        Some(Reading { at: x.at as f64, dots: vec![((x.at as f64, high), 3., ACCENT)], says: Says::Lines(says) })
    } };
    let press = press.map(|f| { let (p, feet) = (p.clone(), feet); on(move |(t, at): (f64, gpui::Point<gpui::Pixels>), w: &mut Window, cx: &mut App| if let Some(i) = p.at(t, near, &feet) { f((i, at), w, cx) }) });
    Some(Hover { part, point_at, read: Rc::new(read), press })
}

/// The card a click opens at a read: its items, each with its own tooltip and
/// menu, and the switch of a purchase. `spent`: the box for how much.
pub fn card(ui: &Ui, p: &Piece, i: usize, known: Option<&super::hold::Known>, spent: &Entity<Field>, start: Option<On<i64>>, w: &mut Window, cx: &mut App) -> AnyElement {
    let Some(x) = p.series.get(i).cloned() else { return div().into_any_element() };
    let shut = { let popups = ui.popups.clone(); move |cx: &mut App| popups.update(cx, |p, cx| p.close(cx)) };
    let all = dearest(&ui.s, p.sold(i));
    let rows: Vec<Div> = all.iter().take(MOST_SOLD).map(|(at, s)| {
        let (out, (name, _)) = (sold::is_out(ui, s), words_of(ui, s));
        let known = sold::Known::of(s, ui.poe2);
        let (u, k) = (ui.clone(), known.clone());
        div().flex().items_center().gap(px(5.)).num(XS).when(out, |d| d.opacity(0.5).line_through()).child(art(&s.icon, 14.))
            .child(known.tipped(div().placed(("sold", *at))).min_w_0().truncate().text_color(ink_of(s.frame)).child(name).on_mouse_down(gpui::MouseButton::Right, move |e: &gpui::MouseDownEvent, w, cx| { cx.stop_propagation(); sold::menu_at(&k, vec![], e.position, &u, w, cx) }))
            .children(Some(s.fact()).filter(|f| !f.is_empty()).map(|f| div().flex_none().text_color(DIM).child(f))).child(div().flex_1()).child(sold::price(ui, s, 12.).text_color(GOLD)).children(out.then(|| div().flex_none().text_color(DIM).child(LEFT_OUT)))
    }).collect();
    let tops = x.top.iter().enumerate().map(|(n, t)| {
        let (count, name) = words::parse_top(t);
        let of = super::runs::name_of(known, None, name).count(count);
        item::names(div().placed(("top", n)).border_b_1().border_dashed().border_color(DIM).child(format!("{t}{}", if n + 1 < x.top.len() { "," } else { "" })), of, &ui.popups, Vec::new)
    }).collect::<Vec<_>>();
    let small = |id: &'static str, t: &'static str| button(id).num(XS).child(t);
    let bar = switch(&ui.s, x.at).filter(|_| !x.daily && x.net.is_some()).map(|(label, mark)| {
        let (f, at, shut) = (ui.feature.clone(), x.at, shut.clone());
        if mark != Some("spend") { return div().flex().child(small("mark", label).on_click(move |_, _, cx| { f.act(Do::Spend { at, mark, chaos: None }); shut(cx) })) }
        // The line shows each read at its own rate: back to chaos at that one.
        let g = ui.s.gains.0.iter().find(|g| g.at == at);
        let rate = g.and_then(|g| g.net_divine.filter(|d| *d != 0. && g.net_chaos != 0.).map(|d| g.net_chaos / d)).or(ui.s.divine).unwrap_or(1.);
        let field = spent.clone();
        div().flex().items_center().gap(px(6.)).num(XS).child("Spent").child(well(spent.read(cx).is_focused(w)).id("spent").w(px(64.)).h(px(20.)).flex().items_center().px(px(4.)).child(div().flex_1().min_w_0().child(spent.clone()))).child(ui.coin(13.))
            .child(small("mark", "Mark as purchase").on_click(move |_, _, cx| { let n = field.read(cx).value().filter(|n| *n >= 0.); f.act(Do::Spend { at, mark, chaos: n.map(|n| n * rate) }); shut(cx) }))
    });
    let start = start.filter(|_| !x.daily).map(|go| { let at = x.at; let shut = shut.clone(); div().flex().child(small("run-from", "Start a run from here").on_click(move |_, w, cx| { go(at, w, cx); shut(cx) })) });
    tip_frame().id("chart-card").border_1().border_color(GOLD).max_w(px(320.)).flex().flex_col().gap(px(3.)).on_click(|_, _, cx| cx.stop_propagation())
        .children(lead(ui, p, i).into_iter().enumerate().map(|(n, (t, ink))| div().num(if n == 0 { SM } else { XS }).when(n == 0, |d| d.font_weight(gpui::FontWeight::BOLD)).text_color(ink).child(t)))
        .children(rows).children((all.len() > MOST_SOLD).then(|| div().num(XS).text_color(DIM).child(format!("+{} more sold", all.len() - MOST_SOLD))))
        .when(!tops.is_empty(), |d| d.child(div().flex().flex_wrap().gap_x(px(4.)).num(XS).children(tops))).children(bar).children(start).into_any_element()
}
/// What the box for a purchase opens with: the whole drop.
pub fn dropped(x: &Drawn) -> String { x.net.filter(|n| *n < 0.).map_or(String::new(), |n| woke_net::js::num(woke_net::js::round(-n * 10.) / 10.)) }

/// How many words the ranges are in.
pub const RANGES: [(Range, &str); 4] = [(Range::ThreeHours, "3h"), (Range::Day, "24h"), (Range::Week, "7d"), (Range::League, "League")];
