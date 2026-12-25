//! PoE 1's Holdings: what it all comes to in one line, the details under it,
//! your tabs and filters, and the list. What the rows are made from is only
//! worked out again when that changed.
use super::bits::*;
use super::items::{self, List, Row, Show};
use super::parts::{colour, cue, foot, hide_chip, progress, read_age, tab_label};
use super::{Kept, NetWorthWindow, View, details};
use crate::away::Away;
use crate::feature::State;
use crate::history::History;
use crate::ledger::{self, Drawn, Filter, Ledger, Move, Range, Selling};
use crate::price::Category;
use crate::value::{Line, Worth};
use crate::words::{self, Hide, Limit};
use crate::{glance, inflation, listed, rates, runs, sale, tabs};
use gpui::{AnyElement, Context, Div, Entity, SharedString, Window, div, prelude::*, px, relative};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;
use woke_ui::parts::bits::keys;
use woke_ui::parts::item;
use woke_ui::parts::look::*;
use woke_ui::parts::roll::roll;
use woke_ui::parts::search::search;
use woke_ui::parts::spark::{spark, trend};
use woke_ui::parts::states::chip_button;
use woke_ui::parts::table::{Sort, key_line};
use woke_ui::parts::tick::tick;
use woke_ui::parts::{On, on};
use woke_ui::places::Placed as _;
use woke_ui::text_input::{Field, FieldEvent};
use woke_ui::widgets::tip;

/// Show me keeps the Falling chip up this long with nothing in it.
const SHOWN_FOR: i64 = 60_000;
pub const SELL_RULE: &str = "Down 5% today and 15% in 7 days (or 20% today, week down), 1 div+ held. No thin markets, held or own prices";
/// The hint under the list goes once it was used, or after this many times.
const HINT: (&str, u64) = ("line-item-clicks", 3);

/// What you picked of the list, and which rows the foot's cues show.
#[derive(Clone, Default, PartialEq)]
pub struct Picks { pub category: Option<Category>, /** PoE 2's own kinds. */ pub kind: Option<&'static str>, /** Tabs by their id; none is every tab. */ pub tabs: Vec<String>, pub changed: bool, pub falling: bool, pub unpriced: bool, pub ignored: bool }
/// What a stash's lines come to beside their sum.
pub struct Known {
    pub worth: Arc<Worth>,
    /// The dearest of each kind.
    pub icons: [Arc<str>; 5],
    pub moves: Vec<Move>,
    pub selling: Vec<Selling>,
    by_key: HashMap<Arc<str>, (u8, u32)>,
    by_name: HashMap<Arc<str>, (u8, u32)>,
}
impl Known {
    pub fn of(worth: &Arc<Worth>, divine: Option<f64>, poe2: bool) -> Known {
        let l = &worth.lines;
        let day = |l: &Line| if l.mine || l.held.is_some() || poe2 && divine.is_some() && &*l.name == "Divine Orb" { None } else if poe2 { super::two::past_of(l, 1) } else { ledger::change_1d(l.graph.as_deref().unwrap_or(&[])) };
        // PoE 2's prices are smaller.
        let least = if poe2 { 0.01 } else { 0.1 };
        let lists = [&worth.lines, &worth.unpriced_lines, &worth.ignored_lines];
        let mut by_name = HashMap::new();
        for (n, all) in lists.iter().enumerate() { for (i, l) in all.iter().enumerate() { by_name.entry(l.name.clone()).or_insert((n as u8, i as u32)); } }
        Known {
            icons: Category::ALL.map(|c| l.iter().find(|l| l.category == c).map(|l| l.icon.clone()).unwrap_or_default()),
            moves: ledger::moves(l, day).into_iter().filter(|m| (m.chaos / divine.unwrap_or(1.)).abs() >= least).collect(),
            selling: ledger::worth_selling(l, ledger::sell_from(divine)),
            by_key: lists.iter().enumerate().flat_map(|(n, l)| l.iter().enumerate().map(move |(i, l)| (l.key.clone(), (n as u8, i as u32)))).collect(),
            by_name,
            worth: worth.clone(),
        }
    }
    /// The line of an item that is held.
    pub fn line(&self, key: &str) -> Option<&Line> { self.at(*self.by_key.get(key)?) }
    /// The dearest one of that name, for what only its name is known of.
    pub fn called(&self, name: &str) -> Option<&Line> { self.at(*self.by_name.get(name)?) }
    fn at(&self, (n, i): (u8, u32)) -> Option<&Line> {
        [&self.worth.lines, &self.worth.unpriced_lines, &self.worth.ignored_lines][n as usize].get(i as usize)
    }
}
pub type KnownKept = Memo<(Same<Worth>, Option<u64>), Known>;
/// Of the stash as it is now, once there is one.
pub fn known_of(kept: &KnownKept, s: &State) -> Option<Rc<Known>> { s.worth.as_ref().map(|w| kept.get((Same(w.clone()), s.divine.map(f64::to_bits)), || Known::of(w, s.divine, s.poe2))) }
type RowKey = (Same<Worth>, Picks, Vec<u32>, String, u64, Vec<String>, Sort);
/// The rows, and how many the chips hide.
pub struct Cut { pub rows: Rc<Away<Row>>, pub hidden: usize, pub changed: usize }
/// The line of the chart, by what it's made from: the range, and the minute it ends in.
type LineKey = (Same<Ledger>, Same<History>, Range, i64, Option<u64>);

pub struct Hold {
    pub list: List,
    pub range: Range,
    pub rows: Kept,
    pub find: Entity<Field>,
    /// Left out a moment ago: they stay where they were, dimmed.
    pub just_out: HashSet<String>,
    pub picks: Picks,
    revealed: i64,
    read: (Arc<str>, Option<i64>),
    pub known: KnownKept,
    cut: Memo<RowKey, Cut>,
    week: Memo<LineKey, Vec<Drawn>>,
    pub line: Memo<LineKey, Vec<Drawn>>,
    pub more: details::Details,
    spread: Rc<std::cell::Cell<f32>>,
}
fn typed(w: &mut Window, cx: &mut Context<NetWorthWindow>, hint: &'static str) -> Entity<Field> {
    let f = cx.new(|cx| Field::new(hint, w, cx));
    cx.subscribe(&f, |v, _, e: &FieldEvent, cx| { if matches!(e, FieldEvent::Changed) { v.hold.list.table.top() } cx.notify() }).detach();
    f
}
impl Hold {
    pub fn new(w: &mut Window, cx: &mut Context<NetWorthWindow>) -> Hold {
        Hold { list: List::default(), range: Range::default(), rows: None, find: typed(w, cx, "Filter items"), just_out: HashSet::new(), picks: Picks::default(), revealed: 0, read: Default::default(), known: Memo::default(), cut: Memo::default(), week: Memo::default(), line: Memo::default(), more: details::Details::default(), spread: Default::default() }
    }
    pub fn heard(&mut self, s: &State) {
        let read = (s.league.clone(), s.reader.last_read_at);
        if read != self.read {
            // Another league has other tabs.
            if read.0 != self.read.0 { self.picks = Picks::default() }
            self.just_out.clear();
            self.read = read;
        }
        // Tabs that are gone drop out of the pick; so do all with their labels switched off.
        let on = words::section_on(&s.set, "tabs");
        if let Some(stash) = &s.stash { self.picks.tabs.retain(|t| on && stash.tabs.iter().any(|x| x.id == *t)) }
    }
    /// The 7d column shows with the Falling chip only: with it gone, the list isn't sorted by it.
    pub fn settle(&mut self) { if !self.picks.falling && self.list.sort.by == "week" { self.list.sort = List::default().sort } }
    pub fn clear(&mut self, cx: &mut Context<NetWorthWindow>) {
        self.picks = Picks { unpriced: self.picks.unpriced, ignored: self.picks.ignored, ..Picks::default() };
        self.find.update(cx, |f, cx| f.set("", cx));
        self.list.table.top();
    }
    /// Show me: the Falling chip, also with nothing in it.
    pub fn reveal(&mut self, now: i64) { self.revealed = now }
    fn drawn(&self, memo: &Memo<LineKey, Vec<Drawn>>, s: &State, range: Range, now: i64) -> Rc<Vec<Drawn>> {
        memo.get((Same(s.ledger.clone()), Same(s.history.clone()), range, now / 60_000, s.divine.map(f64::to_bits)), || ledger::series(&s.ledger.points, &s.history.days, range, now, s.divine))
    }
    pub fn series(&self, s: &State, now: i64) -> Rc<Vec<Drawn>> { self.drawn(&self.line, s, self.range, now) }
    /// The last 7 days, whatever the chart shows.
    pub fn last_week(&self, s: &State, now: i64) -> Rc<Vec<Drawn>> { self.drawn(&self.week, s, Range::Week, now) }
    fn cut(&self, s: &State, worth: &Arc<Worth>, known: &Known, query: &str) -> Rc<Cut> {
        let at: Vec<u32> = s.stash.iter().flat_map(|x| x.tabs.iter().enumerate()).filter(|(_, t)| self.picks.tabs.contains(&t.id)).map(|(i, _)| i as u32).collect();
        let (floor, _) = Hide::of(&s.set).floor(s.divine);
        let mut just: Vec<String> = self.just_out.iter().cloned().collect();
        just.sort();
        self.cut.get((Same(worth.clone()), self.picks.clone(), at.clone(), query.into(), floor.to_bits(), just, self.list.sort), || {
            let p = &self.picks;
            let any = Filter { category: p.category, tabs: at, query: query.into(), least: 0. };
            let f = Filter { least: floor, ..any.clone() };
            let changed = || worth.lines.iter().filter(|l| l.mine).chain(&worth.ignored_lines).filter(|l| any.keeps(l));
            let lines: Vec<&Line> = if p.changed { changed().collect() }
                else if p.falling { known.selling.iter().map(|x| &worth.lines[x.at]).filter(|l| any.keeps(l)).collect() }
                else {
                    let out = worth.ignored_lines.iter().filter(|l| p.ignored || self.just_out.contains(&*l.key));
                    worth.lines.iter().filter(|l| f.keeps(l)).chain(worth.unpriced_lines.iter().filter(|_| p.unpriced).chain(out).filter(|l| any.keeps(l))).collect()
                };
            let hidden = if floor > 0. { worth.lines.iter().filter(|l| any.keeps(l) && !f.keeps(l)).count() } else { 0 };
            let names = names(s);
            Cut { rows: Rc::new(items::sorted(lines.into_iter().map(Row::of).collect(), self.list.sort, |l| items::tab_word(l, &names)).into()), hidden, changed: changed().count() }
        })
    }
}
fn names(s: &State) -> Vec<SharedString> { s.stash.iter().flat_map(|x| &x.tabs).map(|t| t.name.clone().into()).collect() }

/// The numbers more than one part shows.
pub struct Now {
    pub worth: Arc<Worth>,
    pub known: Rc<Known>,
    pub listed: listed::Totals,
    /// What of them is in the total.
    pub counted: f64,
    /// Those you didn't leave out, today and in 7 days.
    pub sold: [sale::Totals; 2],
    pub window: usize,
    pub details: bool,
}
pub fn rate_window(s: &State) -> usize { rates::WINDOWS.iter().position(|w| s.set["rateWindow"] == *w).unwrap_or(0) }
/// The lines on inflation that end most of the summary's hovers.
pub fn on_inflation(s: &State) -> Vec<String> {
    let mut out = vec![format!("**Inflation** ({}): {}. The **Loot / + Inflation** switch in Per hour's chip changes it", inflation::TIP.trim_start_matches("Inflation: "), if s.inflation { "counted" } else { "left out" })];
    out.extend(s.basket.as_ref().map(|b| b.line()));
    out
}
pub fn rate_tip(ui: &Ui, i: usize) -> String {
    let h = &ui.s.hours;
    let all = rates::tip(i, &h.each[i], h.from_log, h.time, |c| ui.said(c));
    let mut l = all.split('\n').map(String::from);
    list(l.next().unwrap_or_default(), l.chain(on_inflation(&ui.s)))
}
pub fn summary(v: &NetWorthWindow, ui: &Ui, n: &Now, priced: Option<AnyElement>, w: &mut Window, cx: &mut Context<NetWorthWindow>) -> Div {
    let (s, on_section) = (&ui.s, |id| words::section_on(&ui.s.set, id));
    let d = |c: f64| ui.amount(c);
    let (stash, liquid, all) = (n.worth.chaos, n.worth.by_category[0], n.worth.chaos + n.counted);
    let total = list(format!("**{}** · {}", d(all), ui.money.raw(all)), [
        format!("**{}** {}", if ui.poe2 { "Public tabs" } else { "Stash" }, d(stash)), format!("**Liquid** {}", d(liquid)),
        if n.counted != 0. { format!("**At Faustus** {} ({} unsold)", d(n.counted), n.listed.count) } else { String::new() },
        if n.counted != 0. { "A sold listing drops out at the next sales read; its currency counts once you collect it (twice if you collect before that read)".into() } else { String::new() },
    ]);
    let (label, since) = glance::since(s.since_day.as_deref(), s.hours.at);
    let t = s.hours.today();
    let in_div = |x: f64| format!("{} d", words::signed_shown(x));
    let mut more = vec![t.per_hour.map_or(String::new(), |p| format!("Per hour today: {}/h over {}, {}", ui.said(p), rates::span(t.rate_ms), s.hours.time.left_out())), s.today.split.map_or(String::new(), |x| format!("**Loot** {}, **inflation** {}", in_div(x.loot), in_div(x.inflation)))];
    more.extend(on_inflation(s));
    let today = match s.today.div {
        Some(x) => div().flex().items_center().gap(px(4.)).text_color(tone(Some(x))).child(ui.with_coin_of(words::signed_shown(x), "div", 13.)).child(SharedString::from(label)),
        None => div().child("— today"),
    };
    let i = n.window;
    let rate = s.hours.each[i].per_hour.filter(|_| !(n.details && on_section("perHour"))).map(|p| div().placed("rate").flex().items_center().gap(px(4.)).text_color(tone(Some(p))).child(ui.change(p, 13.)).child(format!("/h {}", rates::WINDOWS[i])).tooltip_show_delay(std::time::Duration::ZERO).tooltip(help(rate_tip(ui, i))));
    let sold = (n.sold[0].count > 0).then(|| link("sold-today", GOLD).num(SM).child(div().child("Sold")).child(ui.sum(n.sold[0].chaos, 13.)).child(div().child("today")).tooltip(tip(format!("{} today. Click for the Sales view", words::many(n.sold[0].count, "sale", "sales")))).on_click(ui.tells({ let poe2 = ui.poe2; move || View::Sales.save(poe2) })));
    let counts = s.set["countListed"] != false;
    let faustus = (n.listed.count > 0 && !ui.poe2).then(|| {
        let l = n.listed;
        let says = list(format!("**{} not sold yet**, worth about {}", words::many(l.count, "listing", "listings"), d(l.worth)), [
            format!("Asking {}", d(l.asks)), if counts { "Counted in your total; the chart shows it as a band on top of your stash" } else { "Left out of your total (tick the box to count it)" }.into(),
            if l.stale > 0 { format!("{} unsold {} days or more", l.stale, woke_net::js::num(s.set["staleDays"].as_f64().unwrap_or(listed::STALE_DAYS))) } else { String::new() }, "Click for the Listed view".into(),
        ]);
        let f = ui.clone();
        div().placed("faustus-box").flex().flex_none().items_center().gap(px(5.)).child(tick("count-listed", counts, Some(on(move |to: bool, _: &mut Window, _: &mut gpui::App| f.set("countListed", to)))).tooltip(tip(if counts { "Counted in your total. Click to leave it out" } else { "Left out of your total. Click to count it" })))
            .child(link("at-faustus", GOLD).num(SM).child(div().flex().items_center().gap(px(4.)).when(!counts, |d| d.text_color(DIM).line_through()).child("At Faustus").child(ui.sum(l.worth, 13.))).children((l.stale > 0).then(|| div().text_color(WARN).child(format!("· {} stale", l.stale)))).tooltip_show_delay(std::time::Duration::ZERO).tooltip(help(says)).on_click(ui.tells(|| View::Listed.save(false))))
    });
    let run = s.run.as_ref().filter(|_| s.runs.live.is_some()).map(|g| link("run-chip", tone(Some(g.profit_chaos))).num(SM).child(div().child("Run")).child(ui.change(g.profit_chaos, 13.)).tooltip(tip(format!("Run {}: {}. Click for the Runs view", g.name, runs::count_label(g.maps, g.fights)))).on_click(ui.tells(|| View::Runs.save(false))));
    let week = v.hold.last_week(s, ui.now);
    let line = (week.len() > 1 && !(n.details && on_section("chart"))).then(|| { let all: Vec<f64> = week.iter().map(|p| p.div).collect(); div().w(px(90.)).h(px(18.)).flex_none().child(spark(&all, trend(&all))) });
    let named_sum = |t: &'static str, c: f64| div().id(t).flex().flex_none().items_center().gap(px(4.)).child(caps(t)).child(ui.sum(c, 12.)).tooltip(tip(ui.money.raw(c)));
    let numbers = (n.details && on_section("numbers")).then(|| div().flex().min_w_0().items_center().gap(px(12.)).num(XS).child(named_sum("Liquid", liquid))
        .children(n.worth.lines.first().map(|l| div().flex().min_w_0().items_center().gap(px(4.)).child(caps("Best")).child(item::names(div().placed("best").min_w_0().truncate().child(SharedString::from(l.name.clone())), named(&l.tip, l.frame, l.variant.as_ref()).count(l.count), &ui.popups, Vec::new)).child(ui.sum(l.chaos, 12.).id("best-sum").tooltip(tip(ui.money.raw(l.chaos))))))
        .children(details::session(v, ui).map(|x| div().flex().flex_none().items_center().gap(px(4.)).text_color(tone(Some(x.chaos))).child(caps("Session")).child(ui.change(x.chaos, 12.)))));
    let any = ["chart", "perHour", "numbers", "moves", "changes", "where"].into_iter().any(on_section) || on_section("sold") && !s.sales.list.is_empty();
    let (open, f) = (n.details, ui.clone());
    let toggle = any.then(|| fold("details", open, Some(div().body(SM).child("Details").into_any_element()), None, on(move |(), _: &mut Window, _: &mut gpui::App| f.set("detailsOpen", !open))));
    let (u, figure) = (ui.clone(), (ui.money.text(all), ui.money.coin()));
    let figure = roll("total-roll", figure, 24., move |(t, coin)| u.with_coin_of(t.clone(), coin, 18.).into_any_element(), w, cx);
    div().flex().flex_none().flex_wrap().items_center().gap_x(px(12.)).gap_y(px(4.)).px(px(PAD)).py(px(6.)).border_b_1().border_color(LINE).num(SM)
        .child(div().placed("total").num(px(20.)).text_color(FG).child(figure).tooltip_show_delay(std::time::Duration::ZERO).tooltip(help(total)))
        .child(div().placed("today").child(today).tooltip_show_delay(std::time::Duration::ZERO).tooltip(help(list(since, more))))
        .children(rate).children(sold).children(priced).children(faustus).children(run).children((line.is_some() || numbers.is_some()).then(|| div().flex_1())).children(line).children(numbers).children(toggle)
        .when(ui.poe2, |d| d.child(div().flex_1()))
        .children(super::sold::unit_switch(ui, "Show values in divines or exalts"))
}

struct Label { id: String, name: String, /** None: its items can't be read. */ chaos: Option<f64>, ink: Option<gpui::Rgba>, says: String }
fn labels(ui: &Ui, worth: &Worth) -> Vec<Label> {
    let s = &ui.s;
    s.stash.iter().flat_map(|x| x.tabs.iter().zip(&worth.tabs)).map(|(t, chaos)| {
        let of = |chaos: Option<f64>, says: String| Label { id: t.id.clone(), name: t.name.clone(), chaos, ink: t.colour.as_deref().and_then(colour), says };
        if tabs::unreadable(&t.kind) { return of(None, "pathofexile.com sends none of this tab's items".into()) }
        let by = s.ledger.tab_chaos.prev.get(&t.id).map(|p| chaos - p).filter(|c| ui.money.of(*c).abs() >= 0.05);
        of(Some(*chaos), format!("{}: {} ({}){}", t.name, ui.amount(*chaos), ui.money.raw(*chaos), by.map_or(String::new(), |c| format!(" · {} since the read before", ui.said(c)))))
    }).collect()
}
/// One line with your tabs in it. When they don't fit it fades out, and opens to all of them.
fn tab_line(v: &NetWorthWindow, ui: &Ui, worth: &Worth, w: &mut Window, cx: &mut Context<NetWorthWindow>) -> Vec<AnyElement> {
    let (all, picked) = (labels(ui, worth), &v.hold.picks.tabs);
    let count = all.len();
    let one = |l: &Label| {
        let (id, lit) = (l.id.clone(), picked.contains(&l.id));
        tab_label(SharedString::from(format!("tab {}", l.id)), l.name.clone(), l.chaos.map_or_else(|| div().child("not readable"), |c| ui.sum(c, 11.)), l.ink, lit, false).tooltip(tip(l.says.clone())).on_click(ui.click(move |v, _, _| {
            let t = &mut v.hold.picks.tabs;
            if t.contains(&id) { t.retain(|x| *x != id) } else { t.push(id.clone()) }
            v.hold.list.table.top();
        }))
    };
    let (room, mark) = woke_ui::parts::bits::measured("tab-room", 400., w, cx);
    let wide = v.hold.spread.get();
    let over = wide > room + 1.;
    let open = over && ui.s.set["tabsOpen"] == true;
    let f = ui.clone();
    let lead = if over { fold("tabs-open", open, Some(div().body(SM).child("Tabs").into_any_element()), None, on(move |(), _: &mut Window, _: &mut gpui::App| f.set("tabsOpen", !open))).into_any_element() } else { caps("Tabs").into_any_element() };
    // The picked ones first when they don't all fit.
    let mut row: Vec<&Label> = all.iter().collect();
    if over { row.sort_by_key(|l| !picked.contains(&l.id)) }
    let strip = div().relative().flex_1().min_w_0().overflow_hidden().child(mark)
        .child(div().relative().flex().flex_none().w(relative(1.)).child(div().relative().flex().flex_none().gap(px(3.)).child(sized(&v.hold.spread, true)).children(row.into_iter().map(one))).when(open, |d| d.invisible()))
        .when(over && !open, |d| {
            let ground = PANEL_SOLID;
            d.child(div().placed("tabs-more").absolute().top_0().bottom_0().right_0().w(px(56.)).cursor_pointer().bg(gpui::linear_gradient(90., gpui::linear_color_stop(gpui::Rgba { a: 0., ..ground }, 0.), gpui::linear_color_stop(ground, 1.))).tooltip(tip("Show every tab")).on_click(ui.tells(|| crate::feature::Do::Set("tabsOpen", true.into()))))
        });
    let sum: f64 = ui.s.stash.iter().flat_map(|x| x.tabs.iter().zip(&worth.tabs)).filter(|(t, _)| picked.contains(&t.id)).map(|(_, c)| c).sum();
    let line = div().flex().flex_none().items_center().gap(px(8.)).px(px(PAD)).py(px(4.)).border_b_1().border_color(LINE).body(SM).child(lead)
        .child(tab_label("tab-all", "All tabs", "", None, picked.is_empty(), false).tooltip(tip("Every tab")).on_click(ui.click(|v, _, _| { v.hold.picks.tabs.clear(); v.hold.list.table.top() })))
        .child(strip).children((!picked.is_empty()).then(|| div().id("tabs-picked").flex().flex_none().items_center().gap(px(4.)).num(XS).text_color(GOLD).child(format!("{} picked ·", picked.len())).child(ui.sum(sum, 12.)).tooltip(tip(ui.money.raw(sum)))))
        .child(div().flex_none().body(SM).text_color(DIM).child(format!("{count} synced")));
    let mut out = vec![line.into_any_element()];
    if open { out.push(div().id("all-tabs").flex().flex_none().flex_wrap().gap(px(3.)).max_h(px(160.)).overflow_y_scroll().px(px(PAD)).py(px(6.)).border_b_1().border_color(LINE).children(all.iter().map(|l| one(l).id(SharedString::from(format!("all {}", l.id))))).into_any_element()) }
    out
}

/// What there is now. None until the stash is counted.
pub fn now(v: &NetWorthWindow, ui: &Ui) -> Option<Now> {
    let s = &ui.s;
    let (worth, known) = (s.worth.clone()?, known_of(&v.hold.known, s)?);
    let out: HashSet<&str> = s.out.listed.iter().map(String::as_str).collect();
    let up = listed::Totals::of(s.rows.iter().filter(|r| s.listed.listings.get(r.at).is_none_or(|l| !out.contains(l.id.as_str()))));
    let left: HashSet<&str> = s.out.sale.iter().map(String::as_str).collect();
    let sold = [sale::Range::Today, sale::Range::Week].map(|r| sale::Totals::of(s.sales.list.iter().filter(|x| !left.contains(x.id.as_str()) && r.keeps(x.at, ui.now)), &s.rates));
    Some(Now { counted: if ui.poe2 || s.set["countListed"] == false { 0. } else { up.worth }, listed: up, sold, window: rate_window(s), details: details_open(ui), known, worth })
}
/// PoE 2's stand open until you shut them.
fn details_open(ui: &Ui) -> bool { let open = &ui.s.set["detailsOpen"]; if ui.poe2 { *open != false } else { *open == true } }

pub fn draw(v: &mut NetWorthWindow, ui: &Ui, w: &mut Window, cx: &mut Context<NetWorthWindow>) -> Vec<AnyElement> {
    let s = ui.s.clone();
    let Some(n) = now(v, ui) else { return vec![] };
    let (worth, known) = (n.worth.clone(), n.known.clone());
    let query = v.hold.find.read(cx).text().to_string();
    // A chip with nothing left in it is off.
    if known.selling.is_empty() { v.hold.picks.falling = false }
    v.hold.settle();
    if worth.ignored_lines.is_empty() { v.hold.picks.ignored = false }
    let mut cut = v.hold.cut(&s, &worth, &known, &query);
    if cut.changed == 0 && v.hold.picks.changed { v.hold.picks.changed = false; cut = v.hold.cut(&s, &worth, &known, &query) }
    v.hold.rows = Some(cut.rows.clone());

    let mut all = vec![summary(v, ui, &n, None, w, cx).into_any_element()];
    if s.reader.running { all.push(progress(s.reader.progress.as_ref().map_or("Reading".into(), |p| format!("Reading {}/{}", p.done, p.total)), s.reader.progress.as_ref().map(|p| (p.done, p.total)), None, true).into_any_element()) }
    if n.details { all.extend(details::draw(v, ui, &n, w, cx)) }
    if words::section_on(&s.set, "tabs") { all.extend(tab_line(v, ui, &worth, w, cx)) }

    let p = v.hold.picks.clone();
    let lost: f64 = known.selling.iter().map(|x| x.lost).sum();
    let falls = if known.selling.is_empty() { format!("Nothing worth selling. {SELL_RULE}") } else { format!("{}: {} lost in 7 days. {SELL_RULE}", if p.falling { "Show every item" } else { "Only worth selling" }, ui.amount(lost)) };
    let set = |f: fn(&mut Picks)| ui.click(move |v, _, _| { f(&mut v.hold.picks); v.hold.list.table.top() });
    all.push(div().flex().flex_none().flex_wrap().items_center().gap(px(4.)).px(px(PAD)).py(px(6.)).border_b_1().border_color(LINE).child(search(&v.hold.find, 200., w, cx))
        .children((cut.changed > 0).then(|| chip_button("changed", p.changed).child(format!("Changed {}", cut.changed)).tooltip(tip(if p.changed { "Show every item" } else { "Only the items you priced yourself or left out" })).on_click(set(|p| { p.changed = !p.changed; p.falling = false }))))
        .children((!known.selling.is_empty() || ui.now - v.hold.revealed < SHOWN_FOR).then(|| chip_button("worth-selling", p.falling).child(format!("Falling {}", known.selling.len())).tooltip(tip(falls)).on_click(set(|p| { p.falling = !p.falling; p.changed = false }))))
        .children(p.category.map(|c| chip_button("category", true).child(format!("{} ×", c.label())).tooltip(tip(format!("Only {}. Click to show every category", c.label()))).on_click(set(|p| p.category = None))))
        .children(s.divine.map(|_| hide_chip(ui, Limit::Div, w, cx))).child(hide_chip(ui, Limit::Chaos, w, cx)).into_any_element());

    let some = !cut.rows.is_empty();
    let filtered = p.falling || p.category.is_some() || !p.tabs.is_empty() || !query.trim().is_empty() || Hide::of(&s.set).floor(s.divine).0 > 0.;
    let show = Show { list: &v.hold.list, rows: cut.rows.clone(), tabs: Rc::new(names(&s)), whole: worth.chaos, week: p.falling, edit: v.open_box(), filtered };
    // The list gives way first, and keeps a few rows whatever is open above it.
    all.push(div().flex().flex_col().flex_auto().flex_shrink(1000.).min_h(px(170.)).children(items::table(ui, show, w, cx)).into_any_element());
    if some {
        if woke_ui::tips::line(HINT.0, HINT.1) { all.push(hint().into_any_element()) }
        let time = n.details && words::section_on(&s.set, "chart") && !words::folded(&s.set, "chart");
        all.push(div().placed("table-keys").flex_none().child(key_line(time)).into_any_element());
    }
    all.push(super::allowance::draw(v, w, cx));
    all.push(cues(ui, &worth, &cut, &p).into_any_element());
    all
}
/// Teaches the row's clicks until one is used.
pub fn hint() -> Div { div().flex_none().px(px(PAD)).py(px(4.)).flex().items_center().gap(px(4.)).body(XS).text_color(DIM).child(keys("Click")).child("a dashed number: your own price · hover a row: ⊘ leave it out ·").child(keys("Right-click")).child("more") }
/// Shows those rows, or not.
fn flips(ui: &Ui, f: fn(&mut Hold)) -> On<()> { ui.does(move |v, (), _, _| f(&mut v.hold)) }
fn cues(ui: &Ui, worth: &Worth, cut: &Cut, p: &Picks) -> Div {
    let (s, r) = (&ui.s, &ui.s.reader);
    let mut all = vec![match r.listed.filter(|l| *l > 0) {
        Some(l) => { let c = r.chosen.unwrap_or(0); cue("cue-tabs", '\u{f5fd}', format!("{c}/{l} tabs"), format!("{c} of your {l} tabs are read. The layers button picks them"), None) }
        None => cue("cue-tabs", '\u{f5fd}', format!("{} tabs", worth.tabs.len()), "Tabs read", None),
    }];
    if let Some(n) = r.skipped.filter(|n| *n > 0) { all.push(cue("cue-skipped", '\u{f023}', format!("{n} skipped"), "Remove-only tabs: pathofexile.com doesn't let them be read, so they're always left out", None)) }
    if worth.unpriced > 0 { all.push(cue("cue-unpriced", '\u{f059}', format!("{} no price", worth.unpriced), format!("{} no poe.ninja price (rares aren't searched). Click to {}", words::many(worth.unpriced, "item has", "items have"), if p.unpriced { "hide them" } else { "list them, to set your own price" }), Some((p.unpriced, flips(ui, |h| h.picks.unpriced = !h.picks.unpriced))))) }
    if cut.hidden > 0 {
        let f = ui.clone();
        all.push(cue("cue-hidden", '\u{f0b0}', format!("{} hidden", cut.hidden), "Hidden by the Hide < limits. Click to switch them off", Some((false, on(move |(), _: &mut Window, _: &mut gpui::App| for k in ["hideDivOn", "hideChaosOn"] { f.set(k, false) })))));
    }
    if !worth.ignored_lines.is_empty() { all.push(cue("cue-out", '\u{f05e}', format!("{} left out", worth.ignored_lines.len()), format!("Left out of your total by you. Click to {}", if p.ignored { "hide them" } else { "list them, to count one again" }), Some((p.ignored, flips(ui, |h| { h.picks.ignored = !h.picks.ignored; h.just_out.clear() }))))) }
    foot(all.into_iter().map(IntoElement::into_any_element).collect(), read_age(ui, "Stash", s.reader.last_read_at, s.reader.running))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;
    fn line(key: &str, name: &str, chaos: f64) -> Line { Line { key: key.into(), name: name.into(), icon: "".into(), category: Category::ALL[0], count: 1., unit: chaos, chaos, tabs: vec![], frame: 0, tip: name.into(), variant: None, graph: None, mine: false, ninja: None, off: None, held: None, solid: None, released: None } }
    #[test]
    fn a_name_finds_the_dearest_you_hold() {
        let w = Arc::new(Worth { lines: vec![line("a", "Ring", 9.), line("b", "Ring", 2.)].into(), unpriced_lines: vec![line("c", "Ring", 0.), line("d", "Belt", 0.)].into(), ignored_lines: vec![line("e", "Orb", 5.)].into(), ..Worth::default() });
        let k = Known::of(&w, None, false);
        let key = |l: Option<&Line>| l.map(|l| l.key.to_string());
        assert_eq!(["Ring", "Belt", "Orb", "Gone"].map(|n| key(k.called(n))), [Some("a".into()), Some("d".into()), Some("e".into()), None]);
        assert_eq!(["b", "Ring"].map(|n| key(k.line(n))), [Some("b".into()), None], "a key is only a key");
    }
}
