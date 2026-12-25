//! Under Details: the line and what you make an hour, side by side, then what
//! came and went beside your sales, where it all is, and how prices moved.
use woke_ui::parts::moves::Folds as _;
use super::bits::*;
use super::hold::{Known, Now, rate_tip};
use super::items::{Hold as Held, hold_line};
use super::line::{self, INKS, Piece};
use super::parts::counts_chip;
use super::sold::{SaleLine, sale_line, versus, versus_ink};
use super::{NetWorthWindow, View, line_word};
use crate::away::Away;
use crate::baseline::Change;
use crate::basket;
use crate::feature::{Do, Gains, State};
use crate::item::Uniques;
use crate::ledger::{self, Goal, Group, Ledger, Ran};
use crate::line_marks::Map;
use crate::listed::{LineOut, Listed, Row};
use crate::price::Category;
use crate::rates::{self, HOUR, span};
use crate::sale::{self, Sale};
use crate::words::{self, Layout, folded, section_on};
use gpui::{AnyElement, App, Context, Div, Entity, Rgba, SharedString, Stateful, Window, div, linear_color_stop, linear_gradient, prelude::*, px, relative};
use std::cell::Cell;
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;
use woke_net::prices::units::format_amount;
use woke_sessions::night::Night;
use woke_sessions::rates::{MIN_NIGHT, per_hour};
use woke_sessions::spend::{self, Share};
use woke_ui::parts::choose::segmented;
use woke_ui::parts::chart::chart;
use woke_ui::parts::fit::fit;
use woke_ui::parts::look::*;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::states::chip_button;
use woke_ui::parts::{On, on};
use woke_ui::places::Placed as _;
use woke_ui::text_input::Field;
use woke_ui::widgets::tip;

const MIN: f64 = 60_000.;
/// Groups shown, and how many more a click adds; the newest two are open.
const GROUPS: usize = 5;
/// A long AFK after its last log line doesn't drag a session's rate down.
const TAIL: i64 = 2 * 60_000;
const HERE: &str = "Play, + Hideout or All in Net worth's Per hour changes it for every tool";

/// A group with the sales in it, and its changes without what they explain.
struct Came { group: Group, sales: Vec<usize>, lines: Vec<Change> }
type CameKey = (Same<Ledger>, Option<Same<Night>>, Same<Away<Sale>>, bool);
type BandKey = (usize, Same<Listed>, Same<Vec<Row>>, Same<Away<Sale>>, Same<LineOut>);
#[derive(Default)]
pub struct Details {
    by_kind: bool,
    /// The mouse over the line.
    part: Option<f32>,
    /// The box in a clicked read's card.
    spent: Option<Entity<Field>>,
    /// The Runs view starts one from this read.
    pub run_from: Option<i64>,
    more: usize,
    toggled: HashMap<String, bool>,
    session: Option<i64>,
    split: Option<usize>,
    pub wide: [Rc<Cell<f32>>; 3],
    high: [Rc<Cell<f32>>; 2],
    came: Memo<CameKey, Vec<Came>>,
    shares: Memo<Same<Gains>, HashMap<i64, (usize, Share)>>,
    band: Memo<BandKey, Option<Rc<Vec<f64>>>>,
}

/// Tonight's, with what it made.
pub struct Session { pub chaos: f64, pub spent: f64, pub ms: f64, pub maps: usize, pub per_hour: Option<f64>, pub night: Arc<Night> }
pub fn session(v: &NetWorthWindow, ui: &Ui) -> Option<Session> {
    let night = v.nights.as_ref()?.state().filter(|n| n.poe2 == ui.poe2)?.live.clone()?;
    let shares = shares(v, &ui.s);
    let (mut chaos, mut spent) = (0., 0.);
    for (_, s) in shares.iter().filter(|(at, _)| **at >= night.started_at && **at <= ui.now).map(|s| s.1) { chaos += s.counted; spent += s.spent }
    let ms = (night.rate_ms(ui.s.hours.time) + (ui.now - night.ended_at).clamp(0, TAIL)) as f64;
    Some(Session { chaos, spent, ms, maps: night.maps.len(), per_hour: per_hour(chaos, ms, MIN_NIGHT), night })
}
fn shares(v: &NetWorthWindow, s: &State) -> Rc<HashMap<i64, (usize, Share)>> {
    v.hold.more.shares.get(Same(s.gains.clone()), || s.gains.0.iter().enumerate().zip(spend::shares(&s.gains.0)).map(|((i, g), x)| (g.at, (i, x))).collect())
}
fn came(v: &NetWorthWindow, ui: &Ui, session: Option<&Session>) -> Rc<Vec<Came>> {
    let s = &ui.s;
    v.hold.more.came.get((Same(s.ledger.clone()), session.map(|x| Same(x.night.clone())), Same(s.sales.list.clone()), s.uniques.is_some()), || {
        let groups = match session {
            Some(x) => ledger::by_runs(&s.ledger.diffs, &x.night.maps.iter().map(|m| Ran { name: m.name.clone(), entered_at: m.entered_at, ms: m.map_ms }).collect::<Vec<_>>(), x.night.started_at),
            None => { let mut all = ledger::by_read(&s.ledger.diffs, usize::MAX, ui.now); if ui.poe2 { for g in &mut all { g.title = g.title.replacen("Refresh", "Sync", 1) } } all }
        };
        let before: HashMap<i64, i64> = s.ledger.points.windows(2).map(|w| (w[1].at, w[0].at)).collect();
        groups.into_iter().map(|g| {
            let in_it = |x: &Sale| g.reads.first().zip(g.reads.last()).is_some_and(|(a, b)| x.at <= *b && x.at > before.get(a).copied().unwrap_or(a - HOUR));
            let sales: Vec<usize> = s.sales.list.iter().enumerate().filter(|(_, x)| in_it(x)).map(|(i, _)| i).collect();
            let sold: Vec<&Sale> = sales.iter().map(|i| &s.sales.list[*i]).collect();
            let lines = s.uniques.as_deref().filter(|_| !sold.is_empty()).map_or_else(|| g.rows.clone(), |u: &Uniques| sale::without_sold(&g.rows, &sold, u, ui.poe2, |c| (&c.key, c.count), |c, part| Change { count: c.count * part, chaos: c.chaos * part, ..c.clone() }));
            Came { group: g, sales, lines }
        }).collect()
    })
}
/// What was at Faustus at each point: as the read saved it, else worked out from the listings and sales.
fn band(v: &NetWorthWindow, s: &State, series: &Rc<Vec<ledger::Drawn>>) -> Option<Rc<Vec<f64>>> {
    if s.poe2 || s.set["countListed"] == false { return None }
    let key = (Rc::as_ptr(series) as usize, Same(s.listed.clone()), Same(s.rows.clone()), Same(s.sales.list.clone()), Same(s.out.clone()));
    v.hold.more.band.get(key, || {
        if !s.listed.known() && !series.iter().any(|p| p.listed.is_some_and(|l| l != 0.)) { return None }
        let out: HashSet<&str> = s.out.listed.iter().map(String::as_str).collect();
        let worth: HashMap<&str, f64> = s.rows.iter().filter_map(|r| Some((s.listed.listings.get(r.at)?.id.as_str(), r.worth()))).collect();
        let made = s.listed.at_times(&s.sales.list, &s.rates, |l| if out.contains(l.id.as_str()) { 0. } else { worth.get(l.id.as_str()).copied().or_else(|| s.rates.chaos(&l.price)).unwrap_or(0.) }, &series.iter().map(|p| p.at).collect::<Vec<_>>());
        let div = s.divine.filter(|d| *d > 0.).unwrap_or(1.);
        let all: Vec<f64> = series.iter().zip(made).map(|(p, m)| p.listed.unwrap_or(m / div)).collect();
        all.iter().any(|x| *x > 0.).then(|| Rc::new(all))
    }).as_ref().clone()
}

/// Its share of what is left of a row.
fn grows(mut d: Div, n: f64) -> Div { d.style().flex_grow = Some(n as f32); d.flex_basis(px(0.)).min_w_0() }
fn folds(ui: &Ui, id: &'static str) -> On<()> { ui.does(move |v, (), _, _| v.fold(id)) }
/// The head of a folded part: its name, to open it.
fn shut(ui: &Ui, id: &'static str, says: &'static str, name: &'static str) -> Stateful<Div> { fold(SharedString::from(format!("fold-{id}")), false, Some(caps(name).into_any_element()), Some(says), folds(ui, id)) }

pub fn draw(v: &mut NetWorthWindow, ui: &Ui, n: &Now, w: &mut Window, cx: &mut Context<NetWorthWindow>) -> Option<AnyElement> {
    let s = &ui.s;
    let (line, rate) = (section_on(&s.set, "chart"), section_on(&s.set, "perHour"));
    let l = v.layout();
    let tonight = session(v, ui);
    // Another session is another list.
    let began = tonight.as_ref().map(|x| x.night.started_at);
    if v.hold.more.session != began { (v.hold.more.session, v.hold.more.more) = (began, 0); v.hold.more.toggled.clear() }
    let groups = came(v, ui, tonight.as_ref());
    let mut parts: Vec<AnyElement> = vec![];
    if line || rate {
        let d = &v.hold.more;
        let room = d.wide[0].clone();
        let edge = (line && rate).then(|| handle(ui, Edge::Half, room.clone()).left(px(-4.)));
        parts.push(div().flex_none().px(px(PAD)).py(px(8.)).border_b_1().border_color(LINE).child(div().relative().flex().gap(px(8.)).child(sized(&room, true))
            .children(line.then(|| grows(div(), if rate { l.half } else { 1. }).child(chart_part(v, ui, n, &l, rate, tonight.as_ref(), &groups, w, cx))))
            .children(rate.then(|| grows(div(), if line { 1. - l.half } else { 1. }).relative().child(hour_part(v, ui, n, w, cx)).children(edge)))).into_any_element());
    }
    parts.extend(columns(v, ui, n, &l, tonight.as_ref(), &groups, w, cx));
    // It may be higher than there is room: then it scrolls, and the list keeps its own.
    (!parts.is_empty()).then(|| div().id("details-part").flex().flex_col().min_h(px(80.)).overflow_y_scroll().children(parts).into_any_element())
}

// ---- the line ----

#[allow(clippy::too_many_arguments)]
fn chart_part(v: &NetWorthWindow, ui: &Ui, n: &Now, l: &Layout, beside: bool, tonight: Option<&Session>, groups: &[Came], _: &mut Window, _: &mut Context<NetWorthWindow>) -> AnyElement {
    let (s, d) = (&ui.s, &v.hold.more);
    let block = div().relative().flex().flex_col().size_full().gap(px(4.)).p(px(8.)).border_1().border_color(LINE).rounded(px(2.));
    if folded(&s.set, "chart") { return block.child(div().flex().child(shut(ui, "chart", "Open the chart", "Chart"))).into_any_element() }
    let series = v.hold.series(s, ui.now);
    let div_of = |c: f64| s.divine.filter(|d| *d > 0.).map_or(c, |d| c / d);
    let goal = s.set["goal"]["div"].as_f64().filter(|g| *g > 0.);
    let listed = band(v, s, &series).filter(|_| !d.by_kind);
    // What is listed and counted brings it closer: the stash has that much less to go.
    let to_go = goal.map(|g| (g - s.divine.map_or(0., |_| div_of(n.counted))).max(0.));
    let maps_on = s.set["chartMaps"] == true;
    let ran = tonight.map_or(&[][..], |t| &t.night.maps);
    let gain: HashMap<&str, f64> = groups.iter().map(|g| (g.group.key.as_str(), g.group.net)).collect();
    let maps = if maps_on && !d.by_kind { ran.iter().enumerate().map(|(i, m)| Map { from: m.entered_at, to: m.entered_at + m.map_ms, name: format!("Map {} · {}", i + 1, m.name), gain: gain.get(format!("run:{i}").as_str()).map(|g| div_of(*g)) }).collect() } else { vec![] };
    let live = s.runs.live.as_ref();
    let p = Piece { series: series.clone(), goal: if listed.is_some() { goal } else { to_go }, listed, sales: s.sales.list.clone(), maps, by_kind: d.by_kind, began: live.map(|r| r.start_at) };

    let words = goal.map(|g| {
        let name = s.set["goal"]["name"].as_str().filter(|n| !n.is_empty()).unwrap_or("Goal");
        let when = match ledger::goal(&v.hold.last_week(s, ui.now), to_go.unwrap_or(g)) { Goal::Reached => "reached".into(), Goal::Days(x) => format!("about {}", words::eta(x)), Goal::Unknown => "no ETA yet".to_string() };
        div().flex().items_center().gap(px(3.)).body(SM).text_color(UP).child(format!("{name}:")).child(ui.with_coin_of(format_amount(g), "div", 12.)).child(format!("· {when}"))
    });
    let (f, set_kind) = (ui.clone(), ui.does(|v, k: bool, _, _| v.hold.more.by_kind = k));
    let head = div().flex().flex_wrap().items_center().gap(px(8.)).child(fold("fold-chart", true, None, Some("Fold the chart"), folds(ui, "chart")))
        .child(segmented("chart-shows", d.by_kind, &[(false, "Total", None, FG), (true, "By category", None, FG)], set_kind)).children(words).child(div().flex_1())
        .children((!d.by_kind && !ran.is_empty()).then(|| div().placed("chart-maps").label(SM).cursor_pointer().reach().text_color(if maps_on { GOLD } else { FAINT }).border_b_1().border_dashed().border_color(if maps_on { GOLD } else { Rgba { a: 0., ..GOLD } }).hover(|s| s.text_color(FG)).child("Maps")
            .tooltip(tip(if maps_on { "Hide your maps behind the line" } else { "Show your maps behind the line" })).on_click(move |_, _, _| f.set("chartMaps", !maps_on))))
        .child(segmented("chart-range", v.hold.range, &line::RANGES.map(|(r, t)| (r, t, None, FG)), ui.does(|v, r, _, _| v.hold.range = r)));

    let (part, wide) = (d.part, d.wide[1].clone());
    let point_at = ui.does(|v, p: Option<f32>, _, _| v.hold.more.part = p);
    let can_start = live.is_none();
    // The line is in divines whatever PoE 2's switch says.
    let in_div = if ui.poe2 { Ui { money: words::Money { divine: s.divine, ..ui.money }, ..ui.clone() } } else { ui.clone() };
    let press = press(&in_div, &p, can_start);
    let empty = series.len() < 2;
    let least = l.chart.unwrap_or(if beside { 80. } else { 60. }) as f32;
    let (u, piece) = (in_div.clone(), p.clone());
    let line = div().placed("line-room").relative().child(sized(&d.wide[1], true)).child(sized(&d.high[0], false)).map(|d| if beside { d.flex_1().min_h(px(least)) } else { d.flex_none().h(px(least)) })
        .child(if empty { div().size_full().flex().items_center().justify_center().body(SM).text_color(DIM).child(if ui.poe2 { "The line fills in as your tabs are synced." } else { "The line fills in as you refresh." }).into_any_element() } else {
            div().absolute().top_0().left_0().size_full().child(fit(move |_, h, _, _| chart("worth-line", line::chart_of(&u, &piece, h, true), line::hover(&u, &piece, part, wide.get(), point_at.clone(), Some(press.clone()))).into_any_element())).into_any_element()
        });
    let key = |id: &'static str, sign: AnyElement, t: &'static str, says: Option<&'static str>| div().id(id).flex().items_center().gap(px(4.)).child(sign).child(t).when_some(says, |d, t| d.tooltip(tip(t))).into_any_element();
    let square = |ink: Rgba| div().flex_none().size(px(8.)).bg(ink).into_any_element();
    let keys: Vec<AnyElement> = if d.by_kind { Category::ALL.iter().map(|c| key(c.id(), square(Rgba { a: 0.7, ..INKS[*c as usize] }), c.label(), None)).collect() } else if let Some((a, b)) = p.span().filter(|_| !empty) {
        [p.listed.is_some().then(|| key("key-band", div().flex_none().size(px(9.)).bg(Rgba { a: 0.45, ..HIGHER }).border_t_1().border_color(HIGHER).into_any_element(), "At Faustus", Some("What you have listed at Faustus, on top of your stash"))),
            p.sales.iter().any(|x| x.at >= a && x.at <= b).then(|| key("key-sale", div().flex_none().w(px(2.)).h(px(9.)).bg(ACCENT).into_any_element(), "Sale", Some("Something sold here. Hover the chart there for the items"))),
            p.maps.iter().any(|m| m.to > a && m.from < b).then(|| key("key-maps", square(Rgba { a: 0.25, ..GOLD }), "Maps", Some("Your maps this session")))].into_iter().flatten().collect()
    } else { vec![] };
    block.child(head).child(line).when(!keys.is_empty(), |d| d.child(div().flex().flex_wrap().gap_x(px(10.)).body(XS).text_color(DIM).children(keys)))
        .child(handle(ui, Edge::Chart, d.high[0].clone()).top(relative(1.))).into_any_element()
}

/// A click on a read: what changed there, in a card. `can_start`: a run from there.
pub fn press(ui: &Ui, p: &Piece, can_start: bool) -> On<(usize, gpui::Point<gpui::Pixels>)> {
    let (ui2, p) = (ui.clone(), p.clone());
    ui.does(move |v, (i, at): (usize, gpui::Point<gpui::Pixels>), w, cx| {
        let field = cx.new(|cx| { let mut f = Field::number("", w, cx).steps(woke_ui::steps::Steps::from(0.).by(0.1)); f.set(line::dropped(&p.series[i]), cx); f });
        v.hold.more.spent = Some(field.clone());
        let (from, p, was, known) = (p.series[i].at, p.clone(), ui2.clone(), super::hold::known_of(&v.hold.known, &ui2.s));
        let start: Option<On<i64>> = can_start.then(|| was.does(|v, at: i64, _, _| { v.hold.more.run_from = Some(at); v.feature.act(View::Runs.save(v.at.poe2)) }));
        ui2.popups.update(cx, |pop, cx| pop.toggle(SharedString::from(format!("read {from}")), at, cx, move |w, cx| {
            // As things are now: a mark you just set shows.
            let Some(s) = was.feature.state() else { return div().into_any_element() };
            line::card(&Ui { s, ..was.clone() }, &p, i, known.as_deref(), &field, start.clone(), w, cx)
        }));
    })
}

// ---- what you make an hour ----

pub fn number(label: &'static str, v: impl IntoElement) -> Stateful<Div> { div().id(label).flex().flex_col().justify_between().gap(px(1.)).min_w_0().overflow_hidden().child(caps(label).truncate()).child(div().num(MD).child(v)) }
fn hour_part(v: &NetWorthWindow, ui: &Ui, n: &Now, w: &mut Window, cx: &mut Context<NetWorthWindow>) -> AnyElement {
    let (s, i) = (&ui.s, n.window);
    let (h, r) = (&s.hours, &s.hours.each[i]);
    let rate = |size: f32| match r.per_hour { Some(p) => ui.change(p, size), None => div().child(if r.hub_only { "No maps" } else { "—" }) };
    let block = div().placed("per-hour").flex().flex_col().size_full().gap(px(6.)).p(px(8.)).border_1().border_color(LINE).rounded(px(2.)).bg(PANEL_2);
    if folded(&s.set, "perHour") {
        return block.child(div().flex().items_center().justify_between().child(shut(ui, "perHour", "Open Per hour", "Per hour")).child(div().id("rate-folded").num(MD).text_color(tone(r.per_hour)).child(rate(13.)).tooltip_show_delay(std::time::Duration::ZERO).tooltip(help(rate_tip(ui, i))))).into_any_element();
    }
    let f = ui.clone();
    let head = div().flex().flex_wrap().items_center().gap(px(8.)).child(fold("fold-hour", true, None, Some("Fold Per hour"), folds(ui, "perHour")))
        .child(segmented("rate-window", i, &[(0, "1h", None, FG), (1, "2h", None, FG), (2, "3h", None, FG), (3, "Today", None, FG)], on(move |i: usize, _: &mut Window, _: &mut App| f.set("rateWindow", rates::WINDOWS[i])))).child(div().flex_1()).child(div().placed("inflation").child(counts_chip(ui)));
    let four = |a: [Stateful<Div>; 4]| { let [a, b, c, d] = a; div().flex().gap(px(12.)).child(grows(div(), 1.3).child(a)).children([b, c, d].map(|x| grows(div(), 1.).child(x))) };
    use woke_sessions::rates::RateTime;
    let (with_hub, with_off) = (h.time != RateTime::Play, h.time == RateTime::All);
    let (u, figure) = (ui.clone(), (r.per_hour.map_or_else(|| if r.hub_only { "No maps" } else { "—" }.to_string(), |p| ui.signed(p)), r.per_hour.map(|p| p.total_cmp(&0.)), ui.money.coin()));
    let big = woke_ui::parts::roll::roll("rate-roll", figure, 22., move |(t, way, coin)| {
        let ink = tone(way.map(|w| w as i8 as f64));
        if way.is_some() { u.with_coin_of(t.clone(), coin, 16.) } else { div().child(t.clone()) }.text_color(ink).into_any_element()
    }, w, cx);
    let tiles = four([
        div().placed("rate-big").flex().flex_col().gap(px(1.)).child(caps("Per hour")).child(div().num(px(18.)).child(big)).tooltip_show_delay(std::time::Duration::ZERO).tooltip(help(rate_tip(ui, i))),
        number("Maps", r.maps.to_string()),
        number("Median map", r.median_map.map_or("—".into(), rates::short_span)).tooltip(tip("The middle map's time: short visits barely move it")),
        number("Played", span(r.rate_ms)).tooltip(tip(words::played_tip(r, h.from_log, with_hub, with_off))),
    ]);
    // Time with no map and sales, apart from the rate. A sale counts when it sold.
    let from = if i == 3 { woke_clock::day_start(h.at) } else { h.at - (i as i64 + 1) * HOUR };
    let out: HashSet<&str> = s.out.sale.iter().map(String::as_str).collect();
    let sold = sale::Totals::of(sale::between(&s.sales.list, Some(from - 1), h.at).filter(|x| !out.contains(x.id.as_str())), &s.rates);
    let hub = (r.times.hub >= MIN || sold.count > 0).then(|| {
        let x = words::hub(r, h.from_log, with_hub);
        let moved = s.loot.as_ref().filter(|_| s.inflation).map(|l| r.chaos - l.each[i].chaos);
        let sum = |c: f64| div().text_color(tone(Some(c))).child(ui.change(c, 13.));
        four([
            number("Hideout", span(r.times.hub)).tooltip(tip(x.tip)),
            number("Sold", if sold.chaos != 0. { sum(sold.chaos) } else { div().child(ui.with_coin("0", 13.)) }).tooltip(tip(format!("{} in the window, counted when they sold. Their currency reaches the stash when you collect it", words::many(sold.count, "sale", "sales")))),
            number("Stash in hideout", x.chaos.map_or_else(|| div().child("—"), sum)).tooltip(tip(x.stash_tip)),
            number("Net", sum(r.chaos)).children(moved.filter(|m| ui.money.of(*m).abs() >= 0.05).map(|m| div().num(XS).text_color(DIM).truncate().flex().items_center().gap(px(3.)).child("incl.").child(ui.change(m, 11.)).child("inflation"))).tooltip(tip(words::net_tip(r, moved, sold.chaos, |c| ui.said(c)))),
        ]).pt(px(8.)).border_t_1().border_dashed().border_color(LINE)
    });
    let moved = s.basket.as_ref().map(|b| {
        let one = |name: &'static str, x: f64| {
            let (ink, sign) = match basket::went(x) { Ordering::Greater => (HIGHER, Some('\u{f0d8}')), Ordering::Less => (LOWER, Some('\u{f0d7}')), Ordering::Equal => (DIM, None) };
            div().flex().items_center().gap(px(4.)).child(name).child(div().flex().items_center().gap(px(2.)).text_color(ink).children(sign.map(|c| icon(c, px(10.)))).child(basket::size(x)))
        };
        let dot = || div().text_color(FAINT).child("·");
        let says = list(format!("**{}**", b.sentence()), [format!("Divine {} in chaos over the last {}", basket::percent(b.divine), b.span), format!("Basket of {} staple currencies {} in chaos, {} in divines", b.items, basket::percent(b.chaos), basket::percent(b.divines))]);
        div().placed("basket").flex().items_center().gap(px(8.)).mt(px(2.)).pt(px(8.)).border_t_1().border_dashed().border_color(LINE).num(XS).whitespace_nowrap().overflow_hidden().child(one("Divine", b.divine)).child(dot()).child(one("Basket", b.chaos)).child(dot()).child(div().text_color(DIM).child(b.span.clone())).tooltip_show_delay(std::time::Duration::ZERO).tooltip(help(says))
    });
    // PoE 2 says what the market did in the window in place of the divine's own line.
    let swing = Some(s.moved[i]).filter(|m| ui.poe2 && ui.money.of(*m).abs() >= 0.01).map(|m| div().placed("price-moves").flex().items_center().justify_between().gap(px(8.)).pt(px(8.)).border_t_1().border_dashed().border_color(LINE).body(SM).text_color(DIM).child("Price moves").child(div().text_color(tone(Some(m))).child(ui.change(m, 12.)))
        .tooltip(tip("What poe.ninja's price changes did to items you already had")));
    block.child(head).child(tiles).children(hub).children(split(v, ui, r, w, cx)).children(moved).children(swing).into_any_element()
}
/// The window's time by what it went on, as one bar.
pub fn split(v: &NetWorthWindow, ui: &Ui, r: &rates::Rate, w: &mut Window, cx: &mut App) -> Option<AnyElement> {
    let t = r.times;
    let parts: Vec<(&'static str, &'static str, f64, Rgba)> = [("Maps", "Maps", t.map, UP), ("Other", "Other areas (campaign, bosses)", t.play, INFO), ("Hideout", "Hideout and town", t.hub, GOLD), ("Off", "Closed or AFK", t.off, Rgba { a: 0.22, ..FG })].into_iter().filter(|p| p.2 >= MIN).collect();
    let total: f64 = parts.iter().map(|p| p.2).sum();
    if total <= 0. { return None }
    let (wide, mark) = woke_ui::parts::bits::measured("split-wide", 280., w, cx);
    let labels = words::split_labels(&parts.iter().map(|p| (p.0, p.2)).collect::<Vec<_>>(), f64::from(wide));
    let lit = v.hold.more.split.filter(|i| *i < parts.len());
    let above = lit.map(|i| {
        let mid = (parts[..i].iter().map(|p| p.2).sum::<f64>() + parts[i].2 / 2.) / total;
        let share = parts[i].2 / total * 100.;
        let text = format!("{} {}", parts[i].0, if share < 1. { "<1%".into() } else { format!("{}%", woke_net::js::num(woke_net::js::round(share))) });
        let d = div().absolute().bottom(px(19.)).px(px(5.)).border_1().border_color(LINE).rounded(px(2.)).bg(PANEL_SOLID).num(XS).whitespace_nowrap().child(text);
        if mid < 0.2 { d.left_0() } else if mid > 0.8 { d.right_0() } else { d.left(relative(mid as f32)).ml(px(-30.)) }
    });
    Some(div().relative().flex().flex_none().h(px(17.)).border_1().border_color(LINE).rounded(px(2.)).child(mark).children(parts.iter().zip(labels).enumerate().map(|(i, ((_, name, ms, ink), text))| {
        let at = ui.does(move |v, over: bool, _, _| if over { v.hold.more.split = Some(i) } else if v.hold.more.split == Some(i) { v.hold.more.split = None });
        grows(div(), *ms).id(("split", i)).h_full().flex().items_center().justify_center().overflow_hidden().bg(*ink).when(lit.is_some_and(|l| l != i), |d| d.opacity(0.45))
            .num(XS).text_color(if *ink == UP || *ink == INFO || *ink == GOLD { ca(0, 0.82) } else { FG }).whitespace_nowrap().child(text).on_hover(move |over, w, cx| at(*over, w, cx)).tooltip(tip(format!("{name}: {}", span(*ms))))
    })).children(above).into_any_element())
}

// ---- what came and went, and what stands beside it ----

#[allow(clippy::too_many_arguments)]
fn columns(v: &NetWorthWindow, ui: &Ui, n: &Now, l: &Layout, tonight: Option<&Session>, groups: &[Came], w: &mut Window, cx: &mut Context<NetWorthWindow>) -> Option<AnyElement> {
    let (s, d) = (&ui.s, &v.hold.more);
    let on_it = |id| section_on(&s.set, id);
    let changes = on_it("changes") && (!groups.is_empty() || tonight.is_some());
    let (sold, place, moves) = (on_it("sold") && !s.sales.list.is_empty(), on_it("where"), on_it("moves") && !n.known.moves.is_empty());
    let side = sold || place || moves;
    if !changes && !side { return None }
    let is = |id| folded(&s.set, id);
    let all_shut = (!changes || is("changes")) && (!sold || is("sold")) && (!place || is("where")) && (!moves || is("moves"));
    let fixed = l.middle.filter(|_| !all_shut);
    let col = |id: &'static str, inside: Vec<AnyElement>| div().id(id).flex().flex_col().size_full().px(px(PAD)).py(px(8.)).when(fixed.is_some(), |d| d.overflow_y_scroll()).children(inside);
    let left = changes.then(|| col("changes", changes_col(v, ui, n, tonight, groups, fixed.is_some(), w, cx)));
    let right = side.then(|| col("side", side_col(v, ui, n, [sold, place, moves], w, cx)));
    let both = changes && side;
    Some(div().relative().flex().flex_none().border_b_1().border_color(LINE).child(sized(&d.wide[2], true)).child(sized(&d.high[1], false)).when_some(fixed, |d, h| d.h(px(h as f32)))
        .children(left.map(|c| grows(div(), if both { l.cols[0] } else { 1. }).child(c)))
        .children(right.map(|c| grows(div(), if both { l.cols[1] } else { 1. }).relative().when(both, |d| d.border_l_1().border_color(LINE)).child(c).children(both.then(|| handle(ui, Edge::Cols, d.wide[2].clone()).left_0()))))
        .children((!all_shut).then(|| handle(ui, Edge::Middle, d.high[1].clone()).top(relative(1.)))).into_any_element())
}
/// Something of a kind is said of a group, in a small frame.
fn mark(id: &'static str, text: &'static str, ink: Rgba, says: &'static str) -> Stateful<Div> { div().id(id).flex_none().px(px(5.)).border_1().border_color(ink).rounded(px(2.)).body(XS).text_color(ink).child(text).tooltip(tip(says)) }

#[allow(clippy::too_many_arguments)]
fn changes_col(v: &NetWorthWindow, ui: &Ui, n: &Now, tonight: Option<&Session>, groups: &[Came], fixed: bool, w: &mut Window, cx: &mut Context<NetWorthWindow>) -> Vec<AnyElement> {
    let (s, d) = (&ui.s, &v.hold.more);
    let shut = folded(&s.set, "changes");
    let name = tonight.map_or(if ui.poe2 { "Since last sync" } else { "Since last refresh" }.into(), |t| format!("Session · {} · {}", span(t.ms), words::many(t.maps, "map", "maps")));
    let head = div().flex().flex_none().flex_wrap().items_center().justify_between().gap_x(px(8.)).mb(px(2.)).child(fold("fold-changes", !shut, Some(caps(name).into_any_element()), None, folds(ui, "changes")))
        .children(tonight.map(|t| div().id("session").flex().items_center().gap(px(4.)).num(SM).text_color(tone(Some(t.chaos))).child(ui.change(t.chaos, 13.)).children(t.per_hour.map(|p| div().flex().items_center().child("· ").child(ui.with_coin(format_amount(ui.money.of(p)), 13.)).child("/h"))).tooltip(tip(format!("Per hour, {}. {HERE}", s.hours.time.left_out())))
            .children((t.spent > 0.).then(|| div().id("session-spent").flex().items_center().gap(px(3.)).ml(px(6.)).num(XS).text_color(INFO).child("spent").child(ui.sum(t.spent, 12.)).tooltip(tip("Purchases in this session: left out of its profit"))))));
    let mut out = vec![head.into_any_element()];
    if shut { return out }
    let most = GROUPS + d.more;
    let (shares, edit) = (shares(v, s), v.open_box());
    let mut rows: Vec<AnyElement> = vec![];
    for (i, g) in groups.iter().take(most).enumerate() {
        let open = d.toggled.get(&g.group.key).copied().unwrap_or(i < 2);
        let spends = spend_rows(ui, &g.group, &shares);
        let key = g.group.key.clone();
        let title = if open { g.group.title.clone() } else { format!("{} · {}", g.group.title, words::many(g.group.rows.len(), "change", "changes")) };
        rows.push(div().placed(SharedString::from(format!("group {key}"))).folds(open).flex().flex_none().items_center().gap(px(6.)).mt(px(4.)).body(XS).text_color(DIM).border_b_1().border_dashed().border_color(LINE).cursor_pointer().reach().hover(|s| s.text_color(FG))
            .child(div().flex_none().w(px(8.)).child(icon(if open { '\u{f078}' } else { '\u{f054}' }, px(8.)))).child(div().min_w_0().truncate().child(title))
            .children(spends.iter().any(|r| r.spent).then(|| mark("purchase", "purchase", INFO, "A purchase: it counts 0 toward profit per hour and the session"))).children((!g.sales.is_empty()).then(|| mark("sale", "sale", GOLD, "Items sold on pathofexile.com since the one before"))).child(div().flex_1())
            .child(div().id("net").flex_none().text_color(tone(Some(g.group.net))).child(ui.change(g.group.net, 12.)).tooltip(tip(ui.money.raw(g.group.net)))).on_click(ui.click(move |v, _, _| { v.hold.more.toggled.insert(key.clone(), !open); })).into_any_element());
        if !open { continue }
        for i in &g.sales { rows.push(sale_line(ui, SaleLine { id: format!("feed {} {i}", g.group.key).into(), at: *i, sale: &s.sales.list[*i], lead: "Sold ", beside: None, end: None }, w, cx)) }
        for c in g.lines.iter().take(5) { rows.push(change_line(ui, &n.known, &g.group.key, c, edit.as_ref(), w, cx)) }
        if g.lines.len() > 5 { rows.push(div().body(XS).text_color(DIM).child(format!("+{} more", g.lines.len() - 5)).into_any_element()) }
        for r in spends { let (at, mark) = (r.at, r.mark); rows.push(div().flex().items_center().justify_between().gap(px(6.)).body(XS).text_color(DIM).child(div().id(("spend-says", at as usize)).flex().items_center().gap(px(3.)).min_w_0().overflow_hidden().whitespace_nowrap().child(div().min_w_0().truncate().child(r.text)).children(r.not.map(|c| div().flex().flex_none().gap(px(3.)).child(ui.sum(c, 11.)).child("not counted"))).tooltip(tip("Purchases count 0 toward profit per hour or in Sessions"))).child(small_link(("spend", at as usize), r.label).text_color(ACCENT).on_click(ui.tells(move || Do::Spend { at, mark, chaos: None }))).into_any_element()) }
    }
    if groups.len() > most { rows.push(small_link("older", format!("Show older ({})", groups.len() - most)).mt(px(4.)).on_click(ui.click(|v, _, _| v.hold.more.more += GROUPS)).into_any_element()) }
    out.push(div().id("changes-list").flex().flex_col().gap(px(1.)).pr(px(2.)).when(!fixed, |d| d.max_h(px(320.)).overflow_y_scroll()).children(rows).into_any_element());
    if tonight.is_some() { out.push(div().flex_none().mt(px(8.)).body(XS).text_color(DIM).child("Gains are read when you enter your hideout").into_any_element()) }
    out
}
type OpenBox = (SharedString, Entity<Field>, bool);
pub fn change_line(ui: &Ui, known: &Known, group: &str, c: &Change, edit: Option<&OpenBox>, w: &mut Window, cx: &mut App) -> AnyElement {
    let (count, chaos, up) = (c.count.abs(), c.chaos.abs(), c.count > 0.);
    let out = ui.s.prefs.ignored.contains(&c.key);
    let text = if count > 1. { format!("{} × {}", format_amount(count), c.name) } else { c.name.clone() };
    let value = ui.with_coin(format!("{}{}", if up { '+' } else { '−' }, ui.money.text(chaos)), 13.).when(!out, |d| d.text_color(if up { UP } else { DOWN }));
    hold_line(ui, Held { id: format!("{group} {}{}", if up { '+' } else { '-' }, c.key).into(), key: &c.key, icon: &c.icon, name: &c.name, count, text, held: known.line(&c.key), like: known.called(&c.name), prefs: &ui.s.prefs, title: ui.money.raw(chaos) }, value, edit, w, cx)
}
struct SpendRow { at: i64, text: String, /** Of a purchase: what isn't counted. */ not: Option<f64>, spent: bool, label: &'static str, mark: Option<&'static str> }
/// The reads of a group that are purchases, cancel one or lost currency, each
/// with its switch. A loss without a divine of currency in it has none here:
/// maps eat scarabs at every read. The line offers them all.
fn spend_rows(ui: &Ui, g: &Group, shares: &HashMap<i64, (usize, Share)>) -> Vec<SpendRow> {
    let small = ui.s.divine.unwrap_or(150.);
    g.reads.iter().filter_map(|at| {
        let (i, r) = shares.get(at)?;
        let x = ui.s.gains.0.get(*i)?;
        let (label, mark) = ledger::mark_action(x, r.back)?;
        if x.mark.is_none() && x.auto.is_none() && r.back == 0. && x.cash_chaos.is_none_or(|c| c > -small) { return None }
        let when = if g.reads.len() > 1 { format!("{}: ", ledger::clock(*at)) } else { String::new() };
        let what = if r.spent > 0. { "Purchase,".into() } else if r.back != 0. { "Back from a purchase,".into() } else if x.net_chaos < 0. { "Counted as a loss".into() } else { "Counted as profit".to_string() };
        let not = if r.spent > 0. { Some(r.spent) } else { Some(r.back).filter(|b| *b != 0.) };
        Some(SpendRow { at: *at, text: format!("{when}{what}"), not, spent: r.spent > 0., label, mark })
    }).collect()
}

fn side_col(v: &NetWorthWindow, ui: &Ui, n: &Now, [sold, place, moves]: [bool; 3], w: &mut Window, cx: &mut Context<NetWorthWindow>) -> Vec<AnyElement> {
    let s = &ui.s;
    let is = |id| folded(&s.set, id);
    let recent = s.sales.list.len().min(6);
    let chips = [(sold, "sold", "Sold", recent), (place, "where", "Where it is", 0), (moves, "moves", "Price moves", n.known.moves.len())].into_iter().filter(|c| c.0).map(|(_, id, label, count)| {
        chip_button(SharedString::from(format!("side-{id}")), !is(id)).child(label).children((count > 0).then(|| div().ml(px(5.)).num(XS).text_color(FG).child(count.to_string()))).on_click(ui.click(move |v, _, _| v.fold(id)))
    });
    let head = |t: &'static str| div().flex().items_center().justify_between().gap(px(8.)).mb(px(4.)).child(caps(t));
    let mut out = vec![div().flex().flex_none().flex_wrap().gap(px(4.)).pb(px(8.)).border_b_1().border_color(LINE).children(chips).into_any_element()];
    let part = || div().flex().flex_col().flex_none().pt(px(12.));
    if sold && !is("sold") {
        let sum = |c: f64| div().text_color(GOLD).child(ui.money.text(c));
        let rows: Vec<AnyElement> = s.sales.list.iter().take(recent).enumerate().map(|(i, x)| {
            let v = versus(ui, i, x);
            let beside = v.map(|_| div().flex_none().body(XS).text_color(versus_ink(v)).child(sale::versus_words(v)).into_any_element());
            sale_line(ui, SaleLine { id: format!("side {i}").into(), at: i, sale: x, lead: "", beside, end: Some(line_word(x.at, ui.now)) }, w, cx)
        }).collect();
        out.push(part().child(head("Sold").child(div().flex().items_center().gap(px(4.)).num(XS).text_color(DIM).child("today").child(sum(n.sold[0].chaos)).child("· 7 days").child(sum(n.sold[1].chaos)).child(ui.coin(12.)))).children(rows)
            .child(div().flex().child(div().placed("all-sales").mt(px(2.)).pl(px(22.)).body(XS).text_color(DIM).cursor_pointer().reach().hover(|s| s.text_color(GOLD)).child("All sales ›").on_click(ui.tells({ let poe2 = ui.poe2; move || View::Sales.save(poe2) })))).into_any_element());
    }
    if place && !is("where") {
        let most = n.worth.by_category.iter().copied().fold(1., f64::max);
        // PoE 2 has kinds of its own.
        if let Some(rows) = s.two.as_ref().filter(|_| ui.poe2) {
            let most = rows.kinds.first().map_or(1., |k| k.chaos).max(f64::MIN_POSITIVE);
            out.push(part().child(head("Where it is")).children(rows.kinds.iter().map(|k| {
                let (kind, lit) = (k.kind, v.hold.picks.kind == Some(k.kind));
                kind_row(ui, kind, &k.icon, kind, k.chaos, (k.chaos / most).max(0.02), lit).on_click(ui.click(move |v, _, _| { let p = &mut v.hold.picks; p.kind = if p.kind == Some(kind) { None } else { Some(kind) }; v.hold.list.table.top() }))
            })).children(rows.kinds.is_empty().then(|| div().body(SM).text_color(DIM).child("Nothing with a poe.ninja price yet."))).into_any_element());
        } else { out.push(part().child(head("Where it is")).children(Category::ALL.map(|c| {
            let (chaos, lit) = (n.worth.by_category[c as usize], v.hold.picks.category == Some(c));
            kind_row(ui, c.id(), &n.known.icons[c as usize], c.label(), chaos, chaos / most, lit).on_click(ui.click(move |v, _, _| { let p = &mut v.hold.picks; p.category = if p.category == Some(c) { None } else { Some(c) }; v.hold.list.table.top() }))
        })).into_any_element()); }
    }
    if moves && !is("moves") {
        let (all, edit) = (&n.known.moves, v.open_box());
        let said = |m: &ledger::Move| format!("{} {} ({})", n.worth.lines[m.at].name, words::percent(Some(m.change)), ui.said(m.chaos));
        let rows: Vec<AnyElement> = all.iter().take(8).map(|m| move_line(ui, m, &n.worth.lines[m.at], edit.as_ref(), w, cx)).collect();
        out.push(part().gap(px(2.)).child(head("Price moves today")).children(rows).children((all.len() > 8).then(|| div().id("more-moves").body(XS).text_color(DIM).child(format!("+{} more", all.len() - 8)).tooltip(tip(all[8..].iter().map(said).collect::<Vec<_>>().join("\n"))))).into_any_element());
    }
    out
}
pub fn move_line(ui: &Ui, m: &ledger::Move, l: &crate::value::Line, edit: Option<&OpenBox>, w: &mut Window, cx: &mut App) -> AnyElement {
    let value = div().flex().items_center().text_color(tone(Some(m.change))).child(format!("{} (", words::percent(Some(m.change)))).child(ui.change(m.chaos, 13.)).child(")");
    hold_line(ui, Held { id: format!("move {}", l.key).into(), key: &l.key, icon: &l.icon, name: &l.name, count: 0., text: l.name.to_string(), held: Some(l), like: None, prefs: &ui.s.prefs, title: ui.money.raw(m.chaos) }, value, edit, w, cx)
}
/// One kind and what it holds, as a bar: a click shows only that.
pub fn kind_row(ui: &Ui, id: &'static str, picture: &str, name: impl Into<SharedString>, chaos: f64, share: f64, lit: bool) -> Stateful<Div> {
    let sum = div().w(px(62.)).child(ui.sum(chaos, 13.));
    div().placed(id).relative().flex().flex_none().items_center().gap(px(6.)).px(px(4.)).py(px(2.)).body(SM).cursor_pointer().reach().hover(|s| s.bg(PANEL_2)).when(lit, |d| d.bg(PANEL_3).child(div().absolute().left_0().top_0().bottom_0().w(px(2.)).bg(GOLD)))
        .child(div().flex().flex_none().items_center().gap(px(6.)).w(px(118.)).overflow_hidden().whitespace_nowrap().child(art(picture, 16.)).child(name.into()))
        .child(div().flex_1().min_w_0().child(div().h(px(8.)).min_w(px(2.)).w(relative(share.clamp(0., 1.) as f32)).bg(linear_gradient(90., linear_color_stop(Rgba { a: 0.5, ..GOLD }, 0.), linear_color_stop(GOLD, 1.)))))
        .child(sum.id("sum").flex().flex_none().justify_end().tooltip(tip(ui.money.raw(chaos))))
}
