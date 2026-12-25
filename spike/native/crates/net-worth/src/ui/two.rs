//! PoE 2's Holdings: your public tabs as the trade site lists them, a point of
//! the line a sync, with the same parts and the same list as PoE 1's.
use super::bits::*;
use super::details::{kind_row, number, press, split};
use super::hold::{hint, rate_window};
use super::items::{self, Row, Show};
use super::line::{self, Piece};
use super::parts::{cue, foot, hide_chip, progress, read_age, tab_label};
use super::sold::{Known, unit_switch};
use super::tabs_two::{leave_out, new_tabs};
use super::{NetWorthWindow, View};
use crate::away::Away;
use crate::feature::{Against, Do, State};
use crate::ledger::{self, Drawn, Filter, Selling};
use crate::poe2::{self, Held, Point, Rows, Since};
use crate::rates::{self, span};
use crate::sale;
use crate::value::{Line, Off};
use crate::words::{self, Hide, Limit};
use gpui::{AnyElement, App, Context, Div, Rgba, SharedString, Window, div, prelude::*, px};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;
use woke_net::prices::past::{WEEK, past};
use woke_net::prices::units::format_amount;
use woke_ui::parts::chart::chart;
use woke_ui::parts::choose::segmented;
use woke_ui::parts::item;
use woke_ui::parts::price::window_price;
use woke_ui::parts::look::*;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::search::search;
use woke_ui::parts::states::{chip_button, empty_with, sign};
use woke_ui::parts::table::{Sort, key_line};
use woke_ui::places::{Placed as _, word};
use woke_ui::widgets::{button, tip};

const SELL_RULE: &str = "held 1 div or more, down today and over the week on poe.ninja";
pub const TODAY: &str = "Items gained and lost since the last sync before today";
/// How high the line is.
const HIGH: f32 = 96.;

/// What the last sync comes to beside its rows.
pub struct Told { rows: Arc<Rows>, since: Option<Since>, today: Option<f64>, /** With a price note: how many, and poe.ninja's price for them. */ priced: (usize, f64), selling: Vec<Selling>, moves: Vec<ledger::Move> }
type ToldKey = (Same<Rows>, Same<Vec<Point>>, i64, Option<i64>, Option<u64>);
type CutKey = (Same<Rows>, super::hold::Picks, String, u64, Sort);
/// Kept while what it's made from stays.
#[derive(Default)]
pub struct Two { told: Memo<ToldKey, Told>, line: Memo<(Same<Vec<Point>>, Option<u64>), Vec<Drawn>>, cut: Memo<CutKey, Rc<Away<Row>>>, part: Option<f32>, pub tabs: super::tabs_two::TabPick }

fn told(ui: &Ui, rows: &Arc<Rows>, items: &Arc<Away<Held>>, read_at: Option<i64>) -> Told {
    let s = &ui.s;
    let scope = s.sync.as_ref().and_then(|x| x.scope());
    // Not counted yet: as of the last sync, or all of it would count as lost today.
    let day = woke_clock::day_start(ui.now);
    let (since, today) = match (s.points.last().filter(|_| s.two.is_none()), &s.against) {
        (Some(p), _) => (poe2::since_last(&s.points, rows, read_at), poe2::gain_today(&s.points, p, day)),
        (None, Some(a)) if a.is_of(rows, &s.points, &scope, read_at, day) => (a.since.clone(), a.today),
        // The day turned with the window open and nothing else new.
        _ => { let a = Against::of(rows, &s.points, scope, read_at, day); (a.since, a.today) }
    };
    let at: HashMap<&str, usize> = rows.lines.iter().enumerate().map(|(i, l)| (&*l.key, i)).collect();
    let mut priced = (0, 0.);
    for h in items.iter().filter(|h| h.asks()) {
        priced.0 += 1;
        if let Some(l) = at.get(&*h.key()).map(|i| &rows.lines[*i]).filter(|l| l.off.is_none()) { priced.1 += l.unit * h.sale.stack.max(1.) }
    }
    let day = |l: &Line| if l.mine || l.off.is_some() || ui.money.divine.is_some() && &*l.name == "Divine Orb" { None } else { past_of(l, 1) };
    Told {
        since, today, priced,
        selling: ledger::worth_selling(&rows.lines, ledger::sell_from(ui.money.divine)), moves: ledger::moves(&rows.lines, day).into_iter().take(5).filter(|m| ui.money.of(m.chaos).abs() >= 0.01).collect(), rows: rows.clone(),
    }
}
/// The change over that many days. None without a price from then: the app writes one down only on days it runs.
fn past_of(l: &Line, days: usize) -> Option<f64> {
    let p = past(l.chaos, l.graph.as_deref().filter(|_| !l.mine && l.held.is_none()).unwrap_or(&[]), days, true);
    p.change.filter(|_| p.covers() == days).map(|c| c / 100.)
}
/// "+0.42": under one of the unit it takes a digit more than PoE 1's.
fn signed(ui: &Ui, chaos: f64) -> String { words::signed_by(ui.money.of(chaos), |x| if x >= 100. { format_amount(x) } else { woke_net::js::to_fixed(x, if x >= 1. { 1 } else { 2 }) }) }
pub fn change(ui: &Ui, chaos: f64, size: f32) -> Div { ui.with_coin(signed(ui, chaos), size).text_color(tone(Some(chaos))) }
fn count(n: usize, one: &str, more: &str) -> String { words::many(n, one, more) }

/// A line beside the list, with the item's own tooltip and menu.
fn small_line(ui: &Ui, id: String, of: Known, icon: &str, ink: Rgba, text: String, value: impl IntoElement) -> AnyElement {
    let (popups, named, text) = (ui.popups.clone(), of.named().clone(), SharedString::from(text));
    div().placed(SharedString::from(id)).flex().flex_none().items_center().gap(px(6.)).min_h(px(20.)).num(SM).child(art(icon, 16.))
        .child(div().flex().flex_1().min_w_0().child(of.tipped(div().placed("name").min_w_0().truncate().text_color(ink)).children(word(|| text.clone())).child(text))).child(div().flex_none().whitespace_nowrap().child(value))
        .on_mouse_down(gpui::MouseButton::Right, move |e: &gpui::MouseDownEvent, w, cx| { cx.stop_propagation(); item::menu(&named, vec![], e.position, &popups, w, cx) }).into_any_element()
}
/// The item behind a row, as it was synced.
fn known(items: &[Held], rows: &Rows, line: usize) -> Known { rows.first.get(line).and_then(|i| items.get(*i)).map_or_else(|| Known::Name(named(&rows.lines[line].name, -1, None)), |h| Known::of(&h.sale, true)) }

pub fn draw(v: &mut NetWorthWindow, ui: &Ui, w: &mut Window, cx: &mut Context<NetWorthWindow>) -> Vec<AnyElement> {
    let s = ui.s.clone();
    let sync = s.sync.clone().unwrap_or_default();
    let (st, rows, items) = (&sync.status, s.two.clone().unwrap_or_default(), sync.items.clone());
    let t = v.two.told.get((Same(rows.clone()), Same(s.points.clone()), woke_clock::day_start(ui.now), st.read_at, ui.money.divine.map(f64::to_bits)), || told(ui, &rows, &items, st.read_at));
    let total = if s.two.is_some() { Some(rows.chaos) } else { s.points.last().map(|p| p.chaos).or((!s.two_waits).then_some(0.)) };
    let mut all = vec![summary(ui, &t, total).into_any_element()];
    // While it waits for its share of the site's limit, it counts down.
    let waits = st.resumes(ui.now);
    v.second = waits.is_some().then(|| cx.spawn(async move |this, cx| { cx.background_executor().timer(Duration::from_secs(1)).await; let _ = this.update(cx, |_, cx| cx.notify()); }));
    if st.running { let words = st.words(); all.push(progress(if words.is_empty() { "Reading your public tabs".into() } else { words }, st.progress.map(|p| (p.done, p.total)), waits, !items.is_empty()).into_any_element()) }
    // Not counted yet: what it was worth last stands meanwhile, above.
    if uncounted(&s, items.len()) {
        v.hold.rows = None;
        if !st.running { all.push(empty_with(Some(sign('\u{f252}')), if s.two_fails { "Couldn't read what your tabs had. Trying again…" } else if s.two_waits { "Reading what your tabs had…" } else { "Waiting for poe.ninja prices…" }, vec![]).into_any_element()) }
        all.extend([div().flex_1().into_any_element(), cues(v, ui, &t, items.len()).into_any_element()]);
        return all
    }
    if items.is_empty() {
        v.hold.rows = None;
        if !st.running {
            let off = st.next_sync_at.is_some_and(|n| n > ui.now) || s.league.is_empty();
            all.push(empty_with(Some(sign('\u{f49e}')), "Nothing read yet", vec![button("sync-tabs").gap(px(5.)).child(icon('\u{f2f1}', XS)).child("Sync tabs").when(off, |d| d.opacity(0.5).cursor_default()).when(!off, |d| d.on_click(ui.tells(|| Do::ReadStash))).into_any_element()]).into_any_element());
        }
        all.extend([div().flex_1().into_any_element(), cues(v, ui, &t, items.len()).into_any_element()]);
        return all
    }
    // A list this long leaves little room: what is above it scrolls then.
    all.push(div().id("details-part").flex().flex_col().min_h(px(80.)).overflow_y_scroll().child(halves(v, ui, w, cx)).child(columns(v, ui, &t, &items)).into_any_element());
    all.push(tab_line(v, ui, &t).into_any_element());
    all.extend(list(v, ui, &t, &items, w, cx));
    all.push(cues(v, ui, &t, items.len()).into_any_element());
    all
}

fn summary(ui: &Ui, t: &Told, total: Option<f64>) -> Div {
    let s = &ui.s;
    let i = rate_window(s);
    let sold = sold_today(ui);
    let globe = || icon('\u{f0ac}', px(10.)).text_color(UP);
    div().flex().flex_none().flex_wrap().items_center().gap_x(px(12.)).gap_y(px(4.)).px(px(PAD)).py(px(6.)).border_b_1().border_color(LINE).num(SM)
        .child(div().placed("total").num(px(20.)).map(|d| match total { Some(c) => d.child(ui.sum(c, 18.)).tooltip(tip(ui.money.raw(c))), None => d.child("—") }))
        .children(t.today.map(|c| div().placed("today").flex().items_center().gap(px(4.)).text_color(tone(Some(c))).child(change(ui, c, 13.)).child("today").tooltip(tip(TODAY))))
        .children(s.hours.each[i].per_hour.map(|p| div().placed("rate").flex().items_center().child(change(ui, p, 13.)).child(div().text_color(tone(Some(p))).child("/h\u{a0}")).child(div().text_color(DIM).child(rates::WINDOWS[i]))))
        .children((sold.count > 0).then(|| link("sold-today", GOLD).child("Sold").child(ui.sum(sold.chaos, 13.)).child("today").tooltip(tip(format!("{} today. Click for the Sales view", count(sold.count, "sale", "sales")))).on_click(ui.tells(|| View::Sales.save(true)))))
        .children((t.priced.0 > 0).then(|| link("priced", GOLD).child(globe()).map(|d| if t.priced.1 > 0. { d.child("Priced").child(ui.sum(t.priced.1, 13.)) } else { d.child(format!("{} priced", t.priced.0)) })
            .tooltip(tip(format!("{} with a price note in your public tabs. Click for the Listed view", count(t.priced.0, "item", "items")))).on_click(ui.tells(|| View::Listed.save(true)))))
        .child(div().flex_1()).children(unit_switch(ui, "Show values in divines or exalts"))
}
/// Today's sales, without those you left out.
pub fn sold_today(ui: &Ui) -> sale::Totals { sale::Totals::of(ui.s.sales.list.iter().filter(|x| !ui.s.out.sale.contains(&x.id) && sale::Range::Today.keeps(x.at, ui.now)), &ui.s.rates) }

/// What "Per hour" stands for.
pub fn rate_says(ui: &Ui, i: usize) -> String {
    let h = &ui.s.hours;
    format!("{}\nPoE 2 reads your stash at each sync (at most hourly), so the rate moves when a sync lands.", rates::tip(i, &h.each[i], h.from_log, h.time, |c| ui.amount(c)))
}

// ---- the line, and what you make an hour ----

fn halves(v: &NetWorthWindow, ui: &Ui, w: &mut Window, cx: &mut Context<NetWorthWindow>) -> Div {
    let s = &ui.s;
    let block = || div().flex().flex_col().gap(px(6.)).min_w_0().p(px(8.)).border_1().border_color(LINE).rounded(px(2.)).bg(PANEL_2);
    // The line is in divines whatever the switch says.
    let in_div = Ui { money: words::Money { divine: s.divine, ..ui.money }, ..ui.clone() };
    let series = v.two.line.get((Same(s.points.clone()), s.divine.map(f64::to_bits)), || poe2::series(&s.points, s.divine));
    let p = Piece { series: series.clone(), sales: s.sales.list.clone(), ..Piece::default() };
    let line = if series.len() > 1 {
        let (part, room) = (v.two.part, v.hold.more.wide[1].clone());
        let point_at = ui.does(|v, p: Option<f32>, _, _| v.two.part = p);
        let press = press(&in_div, &p, false);
        div().relative().h(px(HIGH)).flex_none().child(sized(&room, true)).child(chart("worth-line", line::chart_of(&in_div, &p, HIGH, true), line::hover(&in_div, &p, part, room.get(), point_at, Some(press)))).into_any_element()
    } else { div().flex_1().min_h(px(60.)).flex().items_center().justify_center().text_center().num(XS).text_color(DIM).child("The line starts here: one point per sync, from this one on.").into_any_element() };
    let left = block().child(div().flex().items_center().justify_between().gap(px(8.)).child(caps("Stash")).child(div().num(XS).text_color(DIM).child(count(series.len(), "sync", "syncs")))).child(line);

    let i = rate_window(s);
    let r = &s.hours.each[i];
    let f = ui.clone();
    let head = div().flex().flex_wrap().items_center().justify_between().gap(px(8.)).child(caps("Per hour"))
        .child(segmented("rate-window", i, &[(0, "1h", None, FG), (1, "2h", None, FG), (2, "3h", None, FG), (3, "today", None, FG)], woke_ui::parts::on(move |i: usize, _: &mut Window, _: &mut App| f.set("rateWindow", rates::WINDOWS[i]))));
    let big = match r.per_hour { Some(p) => div().flex().items_center().text_color(tone(Some(p))).child(change(ui, p, 16.)).child("/h"), None => div().child(if r.hub_only { "No maps" } else { "—" }) };
    let says = rate_says(ui, i);
    let tiles = div().flex().gap(px(12.)).child(div().placed("rate-big").flex().flex_col().gap(px(1.)).flex_none().child(caps("Per hour")).child(div().num(px(18.)).child(big)).tooltip(tip(says)))
        .child(div().flex_1().min_w_0().child(number("Maps", r.maps.to_string())))
        .child(div().flex_1().min_w_0().child(number("Stash", change(ui, r.chaos, 13.)).tooltip(tip("Items gained and lost in this window, from sync to sync"))))
        .child(div().flex_1().min_w_0().child(number("Played", span(r.rate_ms))));
    let moved = Some(s.moved[i]).filter(|m| ui.money.of(*m).abs() >= 0.01).map(|m| div().placed("price-moves").flex().items_center().justify_between().gap(px(8.)).num(SM).text_color(DIM).child("Price moves").child(change(ui, m, 13.))
        .tooltip(tip(format!("Price changes on items you already had{}. Not part of Per hour, Today or Since last sync", if ui.money.divine.is_some() { ", against divines" } else { "" }))));
    let time = split(v, ui, r, w, cx).unwrap_or_else(|| div().num(XS).text_color(DIM).child("Per hour needs two syncs with play between them.").into_any_element());
    let right = block().placed("per-hour").child(head).child(tiles).children(moved).child(time);
    let part = |d: Div, n: f32| { let mut d = d; d.style().flex_grow = Some(n); d.flex_basis(px(0.)).min_w_0().flex().flex_col() };
    div().flex().flex_none().gap(px(8.)).px(px(PAD)).py(px(8.)).border_b_1().border_color(LINE).child(part(div(), 1.35).child(left.flex_1())).child(part(div(), 1.).child(right.flex_1()))
}

// ---- what changed, sold and moved ----

fn change_line(ui: &Ui, rows: &Rows, items: &[Held], c: &poe2::Change) -> AnyElement {
    let l = &rows.lines[c.line];
    let value = if c.chaos == 0. { div().child("—") } else { change(ui, c.chaos, 12.) };
    small_line(ui, format!("change {}", l.key), known(items, rows, c.line), &l.icon, ink_of(l.frame), format!("{}{} {}", if c.count > 0. { '+' } else { '−' }, format_amount(c.count.abs()), l.name), value)
}
/// The first of what came and went with the last sync, for the icon's card.
pub fn changed(ui: &Ui, most: usize) -> Vec<AnyElement> {
    let (Some(a), Some(sync)) = (&ui.s.against, &ui.s.sync) else { return vec![] };
    a.since.iter().flat_map(|x| x.changes.iter().take(most)).map(|c| change_line(ui, &a.rows, &sync.items, c)).collect()
}
pub fn last_sold(ui: &Ui, most: usize) -> Vec<AnyElement> { ui.s.sales.list.iter().take(most).map(|x| small_line(ui, format!("sold {}", x.id), Known::of(x, true), &x.icon, ink_of(x.frame), x.label(), div().text_color(GOLD).child(window_price(&super::up::set_text(&x.price, true), 12., true)))).collect() }
fn columns(v: &NetWorthWindow, ui: &Ui, t: &Told, items: &Arc<Away<Held>>) -> Div {
    let (s, rows) = (&ui.s, &t.rows);
    let head = |name: &'static str, right: Option<AnyElement>| div().flex().items_center().justify_between().gap(px(8.)).mb(px(4.)).child(caps(name)).children(right);
    let dim = |text: &'static str| div().num(XS).text_color(DIM).child(text).into_any_element();

    let mut came = vec![head("Since last sync", t.since.as_ref().and_then(|x| x.chaos).map(|c| div().placed("since-total").num(SM).child(change(ui, c, 13.)).into_any_element())).into_any_element()];
    let changes = t.since.as_ref().map_or(&[][..], |x| &x.changes);
    came.extend(changes.iter().take(8).map(|c| change_line(ui, rows, items, c)));
    if changes.is_empty() { came.push(dim(if t.since.is_some() { "Nothing changed." } else if s.points.len() > 1 { "Shows once two syncs in a row cover the same items." } else { "Shows from the second sync on." })) }

    let mut middle = vec![];
    if !s.sales.list.is_empty() {
        middle.push(head("Sold", Some(div().num(XS).text_color(DIM).child(s.sales.list.len().to_string()).into_any_element())).into_any_element());
        middle.extend(last_sold(ui, 4));
        middle.push(div().flex().mb(px(8.)).child(div().placed("all-sales").mt(px(2.)).pl(px(22.)).num(XS).text_color(DIM).cursor_pointer().reach().hover(|s| s.text_color(GOLD)).child("All sales ›").on_click(ui.tells(|| View::Sales.save(true)))).into_any_element());
    }
    middle.push(head("Where it is", None).into_any_element());
    let most = rows.kinds.first().map_or(1., |k| k.chaos).max(f64::MIN_POSITIVE);
    middle.extend(rows.kinds.iter().map(|k| {
        let (kind, lit) = (k.kind, v.hold.picks.kind == Some(k.kind));
        kind_row(ui, kind, &k.icon, kind, k.chaos, (k.chaos / most).max(0.02), lit).on_click(ui.click(move |v, _, _| { let p = &mut v.hold.picks; p.kind = if p.kind == Some(kind) { None } else { Some(kind) }; v.hold.list.table.top() })).into_any_element()
    }));
    if rows.kinds.is_empty() { middle.push(dim("Nothing with a poe.ninja price yet.")) }

    let mut moves = vec![head("Price moves today", None).into_any_element()];
    moves.extend(t.moves.iter().map(|m| { let l = &rows.lines[m.at]; small_line(ui, format!("move {}", l.key), known(items, rows, m.at), &l.icon, FG, l.name.to_string(), div().flex().items_center().gap(px(6.)).text_color(tone(Some(m.change))).child(words::percent(Some(m.change))).child(change(ui, m.chaos, 12.))) }));
    if t.moves.is_empty() { moves.push(dim("No big moves today.")) }

    let col = |n: f32, first: bool, inside: Vec<AnyElement>| { let mut d = div(); d.style().flex_grow = Some(n); d.flex_basis(px(0.)).min_w_0().flex().flex_col().gap(px(2.)).px(px(PAD)).py(px(8.)).when(!first, |d| d.border_l_1().border_color(LINE)).children(inside) };
    div().flex().flex_none().border_b_1().border_color(LINE).child(col(1., true, came)).child(col(1., false, middle)).child(col(1.25, false, moves))
}

// ---- the list ----

fn tab_line(v: &mut NetWorthWindow, ui: &Ui, t: &Told) -> Div {
    let picked = &mut v.hold.picks.tabs;
    // One that is gone drops out of the pick.
    picked.retain(|p| t.rows.tabs.iter().any(|x| x.name == *p));
    div().flex().flex_none().flex_wrap().items_center().gap(px(8.)).px(px(PAD)).py(px(4.)).border_b_1().border_color(LINE).num(SM).child(caps("Tabs"))
        .child(tab_label("tab-all", "All tabs", "", None, picked.is_empty(), false).on_click(ui.click(|v, _, _| { v.hold.picks.tabs.clear(); v.hold.list.table.top() })))
        .children(t.rows.tabs_by_worth().into_iter().map(|i| {
            let x = &t.rows.tabs[i];
            let name = x.name.clone();
            tab_label(SharedString::from(format!("tab {name}")), name.clone(), ui.sum(x.chaos, 11.), None, picked.contains(&name), true).tooltip(tip(format!("{name}: public · {} · {}", count(x.count, "item", "items"), ui.money.raw(x.chaos))))
                .on_click(ui.click(move |v, _, _| { let t = &mut v.hold.picks.tabs; if t.contains(&name) { t.retain(|x| *x != name) } else { t.push(name.clone()) } v.hold.list.table.top() }))
        }))
        .children(match &picked[..] { [one] => leave_out(ui, one), _ => None })
}
fn cut(v: &NetWorthWindow, t: &Told, items: &Arc<Away<Held>>, query: &str, least: f64) -> Rc<Away<Row>> {
    let (p, sort, rows) = (&v.hold.picks, v.hold.list.sort, &t.rows);
    v.two.cut.get((Same(rows.clone()), p.clone(), query.into(), least.to_bits(), sort), || {
        let tabs = rows.tabs.iter().enumerate().filter(|(_, x)| p.tabs.contains(&x.name)).map(|(i, _)| i as u32).collect();
        let any = Filter { category: None, tabs, query: query.into(), least: 0. };
        let f = Filter { least, ..any.clone() };
        let yours = |l: &Line| l.mine || l.off == Some(Off::Ignored);
        let keeps = |i: usize, l: &Line| if p.changed { yours(l) && any.keeps(l) } else if p.falling { t.selling.iter().any(|x| x.at == i) && any.keeps(l) } else {
            match l.off { None => p.kind.is_none_or(|k| rows.kind_of[i] == k) && f.keeps(l), Some(Off::Unpriced) => p.unpriced && any.keeps(l), Some(Off::Ignored) => p.ignored && any.keeps(l) }
        };
        let own = |i: usize| rows.first.get(i).map(|at| (items.clone(), *at));
        let names = names(rows);
        Rc::new(Away::from(items::sorted(rows.lines.iter().enumerate().filter(|(i, l)| keeps(*i, l)).map(|(i, l)| Row { own: own(i), day: past_of(l, 1), week: past_of(l, WEEK), ..Row::of(l) }).collect(), sort, |l| items::tab_word(l, &names))))
    }).as_ref().clone()
}
fn names(rows: &Rows) -> Vec<SharedString> { rows.tabs.iter().map(|t| t.name.clone().into()).collect() }
fn list(v: &mut NetWorthWindow, ui: &Ui, t: &Told, items: &Arc<Away<Held>>, w: &mut Window, cx: &mut Context<NetWorthWindow>) -> Vec<AnyElement> {
    let changed = t.rows.lines.iter().filter(|l| l.mine || l.off == Some(Off::Ignored)).count();
    // A chip with nothing left in it is off.
    let p = &mut v.hold.picks;
    if changed == 0 { p.changed = false }
    if t.selling.is_empty() { p.falling = false }
    if t.rows.ignored == 0 { p.ignored = false }
    if p.kind.is_some_and(|k| !t.rows.by_kind.contains_key(k)) { p.kind = None }
    let p = p.clone();
    let query = v.hold.find.read(cx).text().to_string();
    let (floor, _) = Hide::of(&ui.s.set).floor(ui.money.divine);
    let rows = cut(v, t, items, &query, floor);
    v.hold.rows = Some(rows.clone());
    let set = |f: fn(&mut super::hold::Picks)| ui.click(move |v, _, _| { f(&mut v.hold.picks); v.hold.list.table.top() });
    let mut all = vec![div().flex().flex_none().flex_wrap().items_center().gap(px(4.)).px(px(PAD)).py(px(6.)).border_b_1().border_color(LINE).child(search(&v.hold.find, 200., w, cx))
        .children((changed > 0).then(|| chip_button("changed", p.changed).child(format!("Changed {changed}")).tooltip(tip("Only the items you priced yourself or left out")).on_click(set(|p| { p.changed = !p.changed; p.falling = false }))))
        .children((!t.selling.is_empty()).then(|| chip_button("worth-selling", p.falling).child(format!("Falling {}", t.selling.len())).tooltip(tip(format!("Worth selling: {SELL_RULE}"))).on_click(set(|p| { p.falling = !p.falling; p.changed = false }))))
        .children(p.kind.map(|k| chip_button("category", true).child(format!("{k} ×")).tooltip(tip(format!("Only {k}. Click to show every kind"))).on_click(set(|p| p.kind = None))))
        .children(ui.money.divine.map(|_| hide_chip(ui, Limit::Div, w, cx))).child(hide_chip(ui, Limit::Chaos, w, cx)).into_any_element()];
    let some = !rows.is_empty();
    let filtered = p.falling || p.changed || p.kind.is_some() || !p.tabs.is_empty() || !query.trim().is_empty() || floor > 0.;
    let show = Show { list: &v.hold.list, rows, tabs: Rc::new(names(&t.rows)), whole: t.rows.chaos, week: p.falling, edit: v.open_box(), filtered };
    all.push(div().flex().flex_col().flex_auto().flex_shrink(1000.).min_h(px(170.)).children(items::table(ui, show, w, cx)).into_any_element());
    if some {
        if woke_ui::tips::line("line-item-clicks", 3) { all.push(hint().into_any_element()) }
        all.push(div().placed("table-keys").flex_none().child(key_line(false)).into_any_element());
    }
    all
}

/// There are tabs, but what they hold isn't there yet, or not summed.
fn uncounted(s: &State, items: usize) -> bool { s.two.is_none() && (s.two_waits || items > 0) }
/// What wasn't counted.
fn cues(v: &NetWorthWindow, ui: &Ui, t: &Told, items: usize) -> Div {
    let (p, st) = (&v.hold.picks, ui.s.sync.as_ref().map(|x| x.status.clone()).unwrap_or_default());
    let flips = |f: fn(&mut super::hold::Picks)| ui.does(move |v, (), _, _| f(&mut v.hold.picks));
    let mut all = vec![];
    // How many there are isn't known before they are counted.
    if !uncounted(&ui.s, items) { all.push(cue("cue-tabs", '\u{f0ac}', if st.read_at.is_none() { "Public tabs".into() } else { count(t.rows.tabs.len(), "public tab", "public tabs") }, "Only public tabs are read: the trade site never shows private ones. To count a tab, make it public in its tab settings.", None)) }
    let picks = |id: &'static str, symbol: char, text: String, says: &'static str| cue(id, symbol, text, says, Some((false, ui.does(|v, (), _, _| v.two.tabs.toggle()))));
    let (new, left) = (new_tabs(&ui.s), ui.s.sync.as_ref().map_or(0, |x| x.tabs.iter().filter(|t| !t.on).count()));
    if new > 0 { all.push(picks("cue-new-tabs", '\u{f067}', count(new, "new tab", "new tabs"), "Not there when you picked. Click to choose which tabs count")) }
    if left > 0 { all.push(picks("cue-left-tabs", '\u{f05e}', format!("{} left out", count(left, "tab", "tabs")), "They count nowhere. Click to choose which tabs count")) }
    if t.rows.unpriced > 0 { all.push(cue("cue-unpriced", '\u{f059}', format!("{} no price", t.rows.unpriced), format!("No poe.ninja price. Click to {}", if p.unpriced { "hide them" } else { "list them, to set your own" }), Some((p.unpriced, flips(|p| p.unpriced = !p.unpriced))))) }
    if t.rows.ignored > 0 { all.push(cue("cue-out", '\u{f05e}', format!("{} left out", t.rows.ignored), format!("Left out of the total by you. Click to {}", if p.ignored { "hide them" } else { "list them" }), Some((p.ignored, flips(|p| p.ignored = !p.ignored))))) }
    let rest = if st.running { String::new() } else { st.rest(items) };
    if st.unseen > 0 && !st.running { all.push(cue("cue-unseen", '\u{f070}', format!("{} not seen", st.unseen), rest, None)) }
        else if !rest.is_empty() { all.push(cue("cue-rest", '\u{f252}', rest.clone(), rest, None)) }
    let label = |k: &str| ui.s.kinds["options"].as_array().and_then(|l| l.iter().find(|o| o["key"] == k)).and_then(|o| o["label"].as_str()).unwrap_or(k).to_string();
    let left = st.left_out(label);
    if !left.is_empty() { all.push(cue("cue-kinds", '\u{f0b0}', left.clone(), left, None)) }
    foot(all.into_iter().map(IntoElement::into_any_element).collect(), read_age(ui, "Public tabs", st.read_at, st.running))
}
/// Under your sales while the sync is off.
pub fn turn_on(ui: &Ui, s: &State) -> Option<AnyElement> {
    if !ui.poe2 || s.league.is_empty() || s.signed_in == Some(false) || s.sync_on != Some(false) { return None }
    Some(div().placed("sync-hint").flex().flex_none().items_center().justify_between().gap(px(8.)).mx(px(PAD)).my(px(8.)).px(px(8.)).py(px(6.)).border_1().border_dashed().border_color(LINE_STRONG).rounded(px(2.)).num(XS).text_color(DIM)
        .child(div().min_w_0().child("Count your public stash tabs too, read from the trade site.")).child(button("sync-on").flex_none().gap(px(5.)).child(icon('\u{f013}', XS)).child("Turn on stash sync").on_click(ui.tells(|| Do::Settings("Net worth")))).into_any_element())
}
