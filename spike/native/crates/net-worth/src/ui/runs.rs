//! Runs of a strategy: start one, see what it makes while it goes, and look
//! back at those that are over, one by one or side by side.
use woke_ui::parts::moves::Folds as _;
use super::NetWorthWindow;
use super::bits::*;
use super::parts::times_pick;
use super::run_row::{Editor, Row, Sign, Typed, exact, row, typed_box};
use super::run_summary;
use super::sold::Known;
use crate::away::Away;
use crate::feature::{Do, Phase, Shown, State, kit_price};
use crate::ledger::{self, clock};
use crate::line_marks::{DAYS, weekday};
use crate::open_run::{Flow, From, Moved, OpenRun};
use crate::outside;
use crate::rates::{EVERYWHERE, span};
use crate::run_edits::{Change, What};
use crate::runs::{self, By, Compared, Cost, Run, Runs, Small, Top, count_label, small, unit_of, worth_without};
use crate::sale::{Rates, Sale};
use crate::summary::Summary;
use crate::value::Worth;
use crate::words;
use gpui::{AnyElement, App, Context, Entity, KeyDownEvent, MouseButton, MouseDownEvent, NavigationDirection, Rgba, ScrollHandle, SharedString, Window, div, prelude::*, px, relative};
use std::cell::OnceCell;
use std::collections::HashSet;
use std::sync::Arc;
use woke_net::js;
use woke_net::prices::units;
use woke_sessions::rates::RateTime;
use woke_ui::parts::bits::{icon_button, info, measured};
use woke_ui::parts::choose::segmented;
use woke_ui::parts::item;
use woke_ui::parts::look::*;
use woke_ui::parts::profit::{self, Ask, Profit};
use woke_ui::parts::states::{chip, chip_button};
use woke_ui::parts::table::{Col, Sort, heads};
use woke_ui::parts::on;
use woke_ui::places::{Placed as _, word};
use woke_ui::text_input::{Field, FieldEvent, well};
use woke_ui::widgets::{button, tip};
use woke_window::Say;

/// This many rows of a list, and so many more on each click.
const FIRST: usize = 8;
const MORE: usize = 15;
/// A name is no longer than this.
const NAME: usize = 40;
/// A listing up longer than this says what poe.ninja has for it.
const DAY: i64 = 86_400_000;

#[derive(Clone, Copy, PartialEq, Eq)]
enum List { Came, Used, Listed, Sold }
/// The run that is shown, worked out.
pub struct Opened { pub open: OpenRun, pub flow: Flow, pub summary: OnceCell<Summary> }
type OpenKey = (Same<Runs>, Same<ledger::Ledger>, Same<Away<Sale>>, Same<Rates>, Option<Same<Worth>>, Option<Same<Shown>>, RateTime, units::Rates, String, i64);
type PastKey = (Same<Runs>, Option<Same<Worth>>, RateTime, bool, By);
pub struct RunList {
    scroll: ScrollHandle,
    pub name: Entity<Field>,
    craft: bool,
    /// Lines of the kit that don't come along.
    dropped: HashSet<String>,
    /// A run that is over, opened; and whether its summary is.
    opened: Option<String>,
    summary: bool,
    /// The one that came up by itself.
    took: Option<String>,
    pub edit: Option<Editor>,
    pub typed: Option<Typed>,
    changed: bool,
    before: bool,
    more: [usize; 4],
    by_name: bool,
    sort: By,
    /// What was last asked about: the run, its end, and how many reads there were.
    looked: Option<(String, Option<i64>, usize)>,
    open: Memo<OpenKey, Opened>,
    past: Memo<PastKey, Vec<Compared>>,
}
impl RunList {
    pub fn new(w: &mut Window, cx: &mut Context<NetWorthWindow>) -> RunList {
        let name = cx.new(|cx| Field::new("Start a run: name it, e.g. Nightmare maps", w, cx));
        cx.subscribe(&name, |v, _, e: &FieldEvent, cx| {
            match e { FieldEvent::Changed => v.runs.dropped.clear(), FieldEvent::Submit => v.start_run(cx), _ => {} }
            cx.notify()
        }).detach();
        RunList { scroll: ScrollHandle::new(), name, craft: false, dropped: HashSet::new(), opened: None, summary: false, took: None, edit: None, typed: None, changed: false, before: false, more: [FIRST; 4], by_name: false, sort: By::New, looked: None, open: Memo::default(), past: Memo::default() }
    }
    /// It's on screen again: its maps are asked for anew.
    pub fn again(&mut self) { self.looked = None }
    /// Down to those that are over.
    pub fn to_past(&mut self) { self.open(None, false); self.scroll.scroll_to_bottom() }
    /// From the summary to every item.
    pub fn details(&mut self) { self.summary = false }
    /// Another run, or none: what was open in the last one shuts.
    fn open(&mut self, id: Option<String>, summary: bool) { (self.opened, self.summary, self.edit, self.changed, self.before, self.more) = (id, summary, None, false, false, [FIRST; 4]); }
    fn shown<'a>(&self, s: &'a State) -> Option<&'a Run> { self.opened.as_ref().and_then(|id| s.runs.done.iter().find(|r| r.id == *id)).or(s.runs.live.as_ref()) }
}

// ---- words ----

/// "Wed, Dec 23 03:13".
fn day(at: i64) -> String { format!("{}, {} {}", DAYS[weekday(at) as usize], ledger::month_day(at), clock(at)) }
/// A time today, with its day for anything older.
fn when(at: i64, now: i64) -> String { if woke_clock::day_start(at) == woke_clock::day_start(now) { clock(at) } else { day(at) } }
/// With its unit, for a sentence.
fn unit_word(ui: &Ui) -> &'static str { if ui.money.divine.is_some() { " div" } else { "c" } }
pub fn small_text(ui: &Ui, n: f64, profit: f64, top: Option<&Top>, s: Small, unit: &str) -> String {
    let many = if unit == "run" { "maps and fights".to_string() } else { format!("{unit}s") };
    let mut all = vec![];
    if s.few { all.push(format!("Only {} {many}: per {unit} can swing a lot. Over 30 reads steadier.", js::num(n))) }
    if let Some(p) = s.share { all.push(format!("Your best drop is {}% of the profit.", js::num(js::round(p * 100.)))) }
    if let Some(t) = top.filter(|t| worth_without(Some(t), profit) && n > 0.) { all.push(format!("Without your best drop ({}, {}{}): {}{} a {unit}.", t.name, ui.money.text(t.chaos), unit_word(ui), exact(ui, (profit - t.chaos) / n), unit_word(ui))) }
    all.join(" ")
}
fn profit_title(ui: &Ui, o: &OpenRun) -> String {
    let (t, less) = (&o.totals, |c: f64| format!("−{}", ui.money.text(c)));
    let mut all = vec![format!("Stash change {}", exact(ui, t.stash))];
    for (n, text) in [(t.cost, format!("typed costs {}", less(t.cost))), (t.once, format!("once-off {}", less(t.once))), (t.taken_over, format!("typed items' stash change {}", exact(ui, -t.taken_over))), (t.before, format!("sold from before the run {}", less(t.before))),
        (t.edits, format!("your edits {}", exact(ui, t.edits))), (t.manual, format!("added by hand {}", exact(ui, t.manual))), (o.outside.left_out_collected, format!("left-out sales collected {}", less(o.outside.left_out_collected)))] { if n != 0. { all.push(text) } }
    format!("{}. Profit counts from each {}.", all.join(", "), if ui.poe2 { "sync of your public tabs" } else { "stash read" })
}
/// Up or down; next to nothing is neither.
fn ink(n: Option<f64>) -> Rgba { tone(n.filter(|n| n.abs() >= 0.05)) }
/// What an item's tooltip goes by: the one you hold, else its name.
pub fn known(v: &NetWorthWindow, ui: &Ui, key: Option<&str>, name: &str) -> Known {
    let held = super::hold::known_of(&v.hold.known, &ui.s);
    Known::Name(name_of(held.as_deref(), key, name))
}
pub fn name_of(held: Option<&super::hold::Known>, key: Option<&str>, name: &str) -> woke_ui::parts::item::Named {
    match key.and_then(|k| held?.line(k)).or_else(|| held?.called(name)) { Some(l) => named(&l.tip, l.frame, l.variant.as_ref()), None => named(words::plain_name(name), -1, None) }
}

pub fn stop_says(poe2: bool) -> &'static str { if poe2 { "Syncs your public tabs one last time, then shows the summary. When the trade site can't be asked yet, the run ends with the last sync" } else { "Reads your stash one last time and your Faustus listings, then shows the summary" } }

// ---- what you do ----

impl NetWorthWindow {
    fn run_name(&self, cx: &App) -> String { woke_base::text::trim(self.runs.name.read(cx).text()).chars().take(NAME).collect() }
    /// The costs typed for this name last time.
    fn last_kit(&self, s: &State, cx: &App) -> Vec<Cost> {
        let name = self.run_name(cx);
        let name = if name.is_empty() { "Run" } else { &name };
        s.runs.done.iter().find(|r| r.name == name && !r.craft()).map_or(vec![], |r| r.costs.iter().map(|c| Cost { bought: None, ..c.clone() }).collect())
    }
    /// A read you picked on the chart, else the last one.
    fn run_from(&self, s: &State) -> Option<i64> { self.hold.more.run_from.or(s.ledger.points.last().map(|p| p.at)) }
    fn start_run(&mut self, cx: &mut Context<Self>) {
        let Some(s) = self.state() else { return };
        if s.starting || s.stopping.is_some() || s.runs.live.is_some() || self.run_from(&s).is_none() { return }
        let kit = if self.runs.craft { vec![] } else { self.last_kit(&s, cx).into_iter().filter(|c| !self.runs.dropped.contains(&c.id)).collect() };
        self.feature.act(Do::Start { name: self.run_name(cx), at: self.run_from(&s), kit: Some(kit), craft: self.runs.craft });
        self.runs.name.update(cx, |f, cx| f.set("", cx));
        self.runs.dropped.clear();
        self.runs.craft = false;
        self.hold.more.run_from = None;
        self.runs.open(None, false);
        cx.notify();
    }
    fn rename_run(&mut self, id: &str, name: &str, w: &mut Window, cx: &mut Context<Self>) {
        let run = id.to_string();
        // It moves no number.
        self.type_over(format!("rename {id}"), name.into(), false, move |v, text| {
            let text: String = text.chars().take(NAME).collect();
            v.feature.act(Do::Edit { id: run.clone(), keep: true, with: Box::new(move |r| r.name = text.clone()) })
        }, w, cx);
    }
    fn leave_kit(&mut self, id: String, name: &str, out: bool, cx: &mut Context<Self>) {
        let flip = move |v: &mut Self, on: bool| { if on { v.runs.dropped.insert(id.clone()); } else { v.runs.dropped.remove(&id); } };
        flip(self, out);
        let me = cx.weak_entity();
        let back = on(move |(), _: &mut Window, cx: &mut App| { let _ = me.update(cx, |v, cx| { flip(v, !out); cx.notify() }); });
        if let Some(text) = profit::said(Ask::Out(out), name) { cx.emit(Say::Note(text, Some(back))) }
        cx.notify();
    }
    /// Escape or the mouse's back button: the open box, then the run you opened.
    pub(super) fn runs_back(&mut self, cx: &mut Context<Self>) -> bool {
        if self.runs.typed.take().is_some() || self.runs.edit.take().is_some() { cx.notify(); return true }
        false
    }
}
/// F2 renames the run that is shown.
pub fn key(v: &mut NetWorthWindow, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<NetWorthWindow>) -> bool {
    if e.keystroke.key != "f2" { return false }
    let Some(r) = v.state().and_then(|s| v.runs.shown(&s).map(|r| (r.id.clone(), r.name.clone()))) else { return false };
    v.rename_run(&r.0, &r.1, w, cx);
    true
}

// ---- the view ----

pub fn draw(v: &mut NetWorthWindow, ui: &Ui, w: &mut Window, cx: &mut Context<NetWorthWindow>) -> Vec<AnyElement> {
    let s = ui.s.clone();
    // One that has just stopped comes up with its summary.
    if let Some(id) = s.summary.as_ref().filter(|id| v.runs.took.as_ref() != Some(id) && s.runs.done.iter().any(|r| r.id == **id)) {
        v.runs.took = Some(id.clone());
        v.runs.open(Some(id.clone()), true);
        ui.act(Do::SummarySeen);
    }
    if s.runs.live.is_some() { v.hold.more.run_from = None }
    let shown = v.runs.shown(&s).cloned();
    // Its maps, and again with each read while it goes.
    if s.open && let Some(r) = &shown {
        let key = (r.id.clone(), r.stopped_at, if r.stopped_at.is_none() { s.ledger.points.len() } else { 0 });
        if v.runs.looked.as_ref() != Some(&key) { v.runs.looked = Some(key); ui.act(Do::Look(Some(r.id.clone()))) }
    }
    let mut all = vec![];
    if s.runs.live.is_none() { all.push(start(v, ui, w, cx)) }
    if let Some(r) = &shown { all.push(card(v, ui, r, w, cx)) }
    if !s.runs.done.is_empty() { all.push(past(v, ui, w, cx)) }
    let scroll = v.runs.scroll.clone();
    vec![div().relative().flex().flex_col().flex_auto().min_h_0()
        .child(div().id("runs").flex().flex_col().flex_auto().min_h_0().gap(px(12.)).p(px(PAD)).overflow_y_scroll().track_scroll(&scroll).children(all)).into_any_element()]
}

/// A name, from the last read or the point of the chart you clicked.
fn start(v: &NetWorthWindow, ui: &Ui, w: &mut Window, cx: &mut Context<NetWorthWindow>) -> AnyElement {
    let s = &ui.s;
    let (name, craft, at) = (v.run_name(cx), v.runs.craft, v.run_from(s));
    let off = at.is_none() || s.starting || s.stopping.is_some();
    let line = div().flex().items_center().gap(px(8.))
        .child(well(v.runs.name.read(cx).is_focused(w)).id("run-name").flex().flex_1().min_w_0().items_center().h(woke_ui::look::tall(24.)).px(px(7.)).child(div().flex_1().min_w_0().child(v.runs.name.clone())))
        .child(chip_button("run-craft", craft).child("Crafting").tooltip(tip("A crafting or trading session: no maps; shows what you made, the orbs used and what sold")).on_click(ui.click(|v, _, _| v.runs.craft = !v.runs.craft)))
        .child(button("run-start").child(if s.starting { "Starting…" } else { "Start" }).tooltip(tip(if ui.poe2 { "Counts what your public tabs gain from that sync on" } else { "Reads your Faustus listings (one trade search): what is listed now is from before the run" })).when(off, |d| d.opacity(0.5).cursor_default()).when(!off, |d| d.on_click(ui.click(|v, _, cx| v.start_run(cx)))));
    let mut names: Vec<&str> = vec![];
    for r in &s.runs.done { if r.name != "Run" && !names.contains(&&*r.name) && names.len() < 6 { names.push(&r.name) } }
    let from = match at {
        None => div().child(if ui.poe2 { "Sync your tabs once first" } else { "Refresh your stash once first" }),
        Some(at) if v.hold.more.run_from.is_some() => div().flex().gap(px(4.)).child(format!("From {} ·", when(at, ui.now))).child(link("run-last-read", ACCENT).body(SM).child(if ui.poe2 { "use the last sync" } else { "use the last read" }).on_click(ui.click(|v, _, _| v.hold.more.run_from = None))),
        Some(at) => div().flex().items_center().gap(px(5.)).child(format!("From {}", when(at, ui.now))).child(info("run-from", if ui.poe2 { "The last sync. To start earlier, click a point on the chart." } else { "The last stash read. To start earlier, click a point on the chart." })),
    };
    let chips = div().flex().flex_wrap().items_center().gap(px(4.)).children(names.iter().map(|n| {
        let to = n.to_string();
        chip_button(SharedString::from(format!("name {n}")), *n == name).child(n.to_string()).on_click(ui.click(move |v, _, cx| { v.runs.name.update(cx, |f, cx| f.set(to.clone(), cx)); v.runs.dropped.clear() }))
    })).child(div().flex_1()).child(from.flex_none().body(SM).text_color(DIM));
    let kit = if craft { vec![] } else { v.last_kit(s, cx) };
    let price = |c: &Cost| if c.live { kit_price(s.worth.as_deref(), &s.book, c.key.as_deref(), &c.name).unwrap_or(c.unit_chaos) } else { c.unit_chaos };
    let sum: f64 = kit.iter().filter(|c| !v.runs.dropped.contains(&c.id)).map(|c| c.qty.max(0.) * price(c)).sum();
    let mut lines = vec![];
    for c in &kit {
        let out = v.runs.dropped.contains(&c.id);
        // Its price is changed once the run goes, under Out.
        let p = Profit { edits: false, removes: false, ..Profit::read(out, false) };
        let (cid, cname) = (c.id.clone(), c.name.clone());
        let act = ui.does(move |v, a: Ask, _, cx| if let Ask::Out(on) = a { v.leave_kit(cid.clone(), &cname, on, cx) });
        let (id, of) = (SharedString::from(format!("kit {}", c.id)), known(v, ui, c.key.as_deref(), &c.name).count(c.qty));
        let text = SharedString::from(if c.qty == 1. { c.name.clone() } else { format!("{} × {}", js::num(c.qty), c.name) });
        let tag = if out { div().id("tag").body(XS).text_color(DIM).px(px(4.)).border_1().border_dashed().border_color(LINE_STRONG).child("not this run") }
            else { chip(c.live).id("tag").child(if c.live { "live" } else { "typed" }).tooltip(tip(if c.live { "Follows the price while the run goes" } else { "Your price, kept as typed" })) };
        lines.push(p.row(id.clone(), of.named().clone(), &ui.popups, &act, w, cx).gap(px(8.)).min_h(px(22.)).body(SM)
            .child(div().relative().flex().flex_1().min_w_0().items_center().gap(px(6.)).child(of.tipped(div().placed("name").min_w_0().truncate().when(out, |d| d.line_through().text_color(DIM))).children(word(|| text.clone())).child(text)).child(tag.flex_none()).child(p.acts(id, of.named().clone(), &ui.popups, &act)))
            .child(ui.sum(price(c), 12.).num(XS).when(out, |d| d.line_through().text_color(DIM))).into_any_element());
    }
    div().flex().flex_col().flex_none().gap(px(8.)).child(line).child(chips).when(!kit.is_empty(), |d| d.child(
        div().flex().flex_col().gap(px(2.)).border_l_2().border_color(LINE_STRONG).pl(px(8.))
            .child(div().flex().items_baseline().gap(px(8.)).child(caps("Kit, per map")).child(div().flex().items_center().num(XS).text_color(DIM).child(ui.sum(sum, 12.)).child(format!("\u{a0}a map · from your last {} run", if name.is_empty() { "Run" } else { &name })))).children(lines))).into_any_element()
}

/// The run that goes, or one that is over and was opened.
fn card(v: &mut NetWorthWindow, ui: &Ui, r: &Run, w: &mut Window, cx: &mut Context<NetWorthWindow>) -> AnyElement {
    let s = &ui.s;
    let same = |w: &Option<Arc<Worth>>| w.clone().map(Same);
    let key = (Same(s.runs.clone()), Same(s.ledger.clone()), Same(s.sales.list.clone()), Same(s.rates.clone()), same(&s.worth), s.looked.clone().map(Same), s.hours.time, s.unit, r.id.clone(), ui.now / 60_000);
    let opened = v.runs.open.get(key, || {
        let open = OpenRun::of(r.clone(), From { points: &s.ledger.points, sales: &crate::feature::counted_sales(&s.sales.list, ui.poe2, s.points.last().map(|p| p.at)), rates: &s.rates, worth: s.worth.as_deref(), shown: s.looked.clone(), time: s.hours.time, now: ui.now });
        Opened { flow: Flow::of(&open, s.divine), open, summary: OnceCell::new() }
    });
    let (o, live) = (&opened.open, r.stopped_at.is_none());
    let (t, craft, unit) = (&o.totals, r.craft(), unit_of(o.totals.maps, o.totals.fights));
    let summary = !live && !craft && v.runs.summary;

    let id = r.id.clone();
    let name = typed_box(v.runs.typed.as_ref(), &format!("rename {id}"), 200.).unwrap_or_else(|| {
        let (id, name) = (id.clone(), r.name.clone());
        div().placed("run-title").min_w_0().truncate().label(px(15.)).text_color(GOLD).cursor_text().hover(|s| s.underline()).child(r.name.clone()).tooltip(tip("Rename (F2)")).on_click(ui.click(move |v, w, cx| v.rename_run(&id, &name, w, cx))).into_any_element()
    });
    let said = format!("{} → {} · {} · {}", clock(r.start_at), r.stopped_at.map_or("now".into(), clock), span(t.ms), if craft { "Crafting".into() } else { count_label(t.maps, t.fights) });
    let end = if live {
        let off = s.stopping.is_some() || s.reading_listed;
        button("run-stop").child(match s.stopping { Some(Phase::Stash) => if ui.poe2 { "Syncing…" } else { "Reading stash…" }, Some(Phase::Listings) => "Stopping…", None => "Stop" }).tooltip(tip(stop_says(ui.poe2))).when(off, |d| d.opacity(0.5).cursor_default()).when(!off, |d| d.on_click(ui.tells(|| Do::Stop))).into_any_element()
    } else if craft { div().into_any_element() } else { segmented("run-shows", summary, &[(true, "Summary", None, FG), (false, "Details", None, FG)], ui.does(|v, on: bool, _, _| { v.runs.summary = on; v.runs.edit = None })).into_any_element() };
    let back = (!live).then(|| link("runs-back", DIM).child(icon('\u{f053}', px(9.))).child("Runs").on_click(ui.click(|v, _, _| v.runs.open(None, false))));
    let head = div().flex().items_center().gap(px(8.)).children(back).child(name).child(div().min_w_0().truncate().num(XS).text_color(DIM).child(said)).child(div().flex_1()).child(end);

    let top = r.top_drop();
    let few = small(t.runs(), t.profit, top.as_ref());
    let big = |id: &'static str, label: AnyElement, n: Option<f64>, says: Option<String>| div().id(id).flex().flex_col().child(label).child(div().num(px(15.)).text_color(ink(n)).child(n.map_or("—".into(), |n| exact(ui, n)))).when_some(says, |d, t| d.tooltip(tip(t)));
    let per = |t: &str| caps(t.to_string()).into_any_element();
    let mut hero = vec![div().id("run-profit").flex().flex_col().child(caps("Profit")).child(div().num(px(24.)).line_height(relative(1.1)).text_color(ink(Some(t.profit))).child(ui.with_coin(exact(ui, t.profit), 20.))).tooltip(tip(profit_title(ui, o)))];
    if !craft {
        let label = div().flex().items_center().gap(px(5.)).child(caps(format!("Per {unit}"))).children(few.map(|f| tag("small-sample", "small sample").tooltip(tip(small_text(ui, t.runs(), t.profit, top.as_ref(), f, unit)))));
        hero.push(big("run-per", label.into_any_element(), t.per_map, (unit != "map").then(|| "Per map or boss fight".into())));
    }
    let time = if craft && s.hours.time == RateTime::Play { RateTime::Hub } else { s.hours.time };
    let spent = o.shown.as_ref().and_then(|x| x.spent);
    hero.push(big("run-hour", per("Per hour"), o.per_hour, Some(if spent.is_some() { format!("Per hour, {}. {EVERYWHERE}", time.left_out()) } else { "Per hour of the whole run: Client.txt not read".into() })));
    if t.faustus != 0. { hero.push(big("run-total", per(if ui.poe2 { "With sales" } else { "With Faustus" }), Some(t.total()), Some(if ui.poe2 { "Profit plus what sold, whose currency isn't in your public tabs" } else { "Profit plus what's at Faustus or held outside the stash" }.into()))) }
    if t.left_out != 0. { hero.push(div().id("run-left-out").flex().flex_col().child(caps("Left out")).child(div().num(px(15.)).text_color(DIM).child(ui.money.text(t.left_out))).tooltip(tip("Long shots you left out. None of it counts"))) }

    let mut all = vec![head.into_any_element(), div().flex().flex_wrap().items_end().gap_x(px(24.)).gap_y(px(8.)).children(hero).into_any_element()];
    all.extend(time_bar(ui, spent.map(|x| x.time).or(r.done.as_ref().and_then(|d| d.time)), t.runs(), unit));
    if summary {
        let sum = opened.summary.get_or_init(|| o.summary(&s.runs.done, &|c| s.unit.price(c)));
        all.push(run_summary::draw(v, ui, o, sum, w, cx));
    } else {
        all.extend(columns(v, ui, &opened, w, cx));
        if r.tally_partial { all.push(div().flex().items_center().gap(px(5.)).body(SM).text_color(DIM).child("Started in the past: small items before Start may be missing").child(info("run-partial", "Reads before you pressed Start keep only their biggest changes.")).into_any_element()) }
    }
    let closes = (!live).then(|| ui.does(|v, (), _, _| v.runs.open(None, false)));
    div().placed("run-card").flex().flex_col().flex_none().gap(px(12.)).px(px(12.)).py(px(8.)).border_1().border_color(LINE).children(all)
        .when_some(closes, |d, go| d.on_mouse_down(MouseButton::Navigate(NavigationDirection::Back), move |_: &MouseDownEvent, w, cx| { cx.stop_propagation(); go((), w, cx) })).into_any_element()
}
/// Small gold words in a frame.
fn tag(id: &'static str, text: &'static str) -> gpui::Stateful<gpui::Div> { div().placed(id).flex_none().num(px(10.)).px(px(4.)).border_1().border_color(GOLD).text_color(GOLD).whitespace_nowrap().child(text) }

/// Where its time went.
fn time_bar(ui: &Ui, t: Option<crate::marks::Times>, runs: f64, unit: &str) -> Option<AnyElement> {
    let t = t?;
    let parts: Vec<(&str, f64, Rgba)> = [("Maps", t.map, UP), ("Other zones", t.play, INFO), ("Hideout and town", t.hub, GOLD), ("Away", t.off, LINE_STRONG)].into_iter().filter(|p| p.1 >= 60_000.).collect();
    if parts.is_empty() { return None }
    let sum: f64 = parts.iter().map(|p| p.1).sum();
    let part = |ms: f64| js::num(js::round(ms / sum * 100.));
    let each = (runs > 0.).then(|| div().id("time-per").num(XS).child(format!("{} a {unit}", span((t.map + t.play) / runs))).tooltip(tip(if unit == "map" { "Time in maps per map" } else { "Time in maps and boss fights, per map or fight" })));
    Some(div().flex().flex_col().gap(px(4.)).child(div().flex().items_center().gap(px(10.)).child(caps("Time")).children(each).child(div().flex_1()).child(times_pick(ui, "run-time")))
        .child(div().flex().h(px(10.)).gap(px(2.)).rounded(px(2.)).overflow_hidden().children(parts.iter().enumerate().map(|(i, p)| div().id(i).h_full().min_w(px(3.)).flex_grow((p.1 / sum) as f32).flex_basis(px(0.)).bg(p.2).tooltip(tip(format!("{}: {} ({}%)", p.0, span(p.1), part(p.1)))))))
        .child(div().flex().flex_wrap().items_center().gap_x(px(14.)).gap_y(px(2.)).num(XS).children(parts.iter().map(|p| div().flex().items_center().gap(px(4.)).child(div().flex_none().size(px(8.)).rounded_full().bg(p.2)).child(div().text_color(DIM).child(p.0.to_string())).child(span(p.1)).child(div().text_color(DIM).child(format!("{}%", part(p.1)))))))
        .into_any_element())
}

// ---- in, out and Faustus ----

struct Cols<'a> { v: &'a NetWorthWindow, ui: &'a Ui, run: &'a Run, only: bool }
impl Cols<'_> {
    fn row(&self, r: Row, w: &mut Window, cx: &mut App) -> AnyElement { row(self.ui, self.v.runs.edit.as_ref(), &self.run.id, r, w, cx) }
    fn keeps(&self, out: bool, edited: bool) -> bool { !self.only || out || edited }
    fn known(&self, key: Option<&str>, name: &str) -> Known { known(self.v, self.ui, key, name) }
    fn most(&self, l: List) -> usize { self.v.runs.more[l as usize] }
    fn more(&self, l: List, count: usize, what: &'static str) -> Option<AnyElement> {
        let left = count.checked_sub(self.most(l)).filter(|n| *n > 0)?;
        Some(link(["more-in", "more-out", "more-listed", "more-sold"][l as usize], ACCENT).body(SM).self_start().child(format!("+{left} more{what}")).on_click(self.ui.click(move |v, _, _| v.runs.more[l as usize] += MORE)).into_any_element())
    }
    fn empty(&self, text: &'static str) -> AnyElement { div().body(SM).text_color(DIM).child(if self.only { "Nothing changed here" } else { text }).into_any_element() }
    fn head(&self, title: &'static str, beside: Option<AnyElement>, sum: String, ink: Rgba) -> AnyElement {
        div().flex().flex_none().items_baseline().gap(px(8.)).pb(px(2.)).mb(px(2.)).border_b_1().border_color(LINE_STRONG).child(div().label(MD).text_color(GOLD).child(title)).children(beside).child(div().flex_1()).child(self.ui.with_coin(sum, 12.).num(MD).text_color(ink)).into_any_element()
    }
    fn by_hand(&self, is_in: bool, sign: Sign, w: &mut Window, cx: &mut App) -> Vec<AnyElement> {
        self.run.manual.iter().filter(|m| m.is_in() == is_in).map(|m| {
            let r = Row::new(format!("hand {}", m.id), m.icon.as_deref().unwrap_or(""), &m.name, self.known(m.key.as_deref(), &m.name), sign).is(m.count, Some(m.worth())).sub("added").edits(What::Manual(m.id.clone()), false, false);
            self.row(Row { each: Some(m.each), p: Profit { leaves: false, removes: true, ..r.p }, ..r }, w, cx)
        }).collect()
    }
    fn moved(&self, id: &str, m: &Moved, sign: Sign) -> Row { Row::new(format!("{id} {}", m.key), &m.icon, &m.name, self.known(Some(&m.key), &m.name), sign).is(m.count, m.chaos).edits(What::Item(m.key.clone()), m.out, m.edited) }

    fn came(&self, f: &Flow, w: &mut Window, cx: &mut App) -> Vec<AnyElement> {
        let mut out = vec![self.head(if self.run.craft() { "Made" } else { "In" }, None, exact(self.ui, f.in_sum), UP)];
        let made: Vec<&Moved> = f.made.iter().filter(|m| self.keeps(m.out, m.edited)).collect();
        for m in &made { let r = self.moved("made", m, Sign::In); out.push(self.row(if m.edited { r } else { r.sub("set price") }, w, cx)) }
        let came: Vec<&Moved> = f.came.iter().filter(|m| self.keeps(m.out, m.edited)).collect();
        for m in came.iter().take(self.most(List::Came)) {
            out.push(self.row(Row { more: m.before.map_or(0., |b| b.0), ..self.moved("in", m, Sign::In) }, w, cx));
            if let Some((n, c)) = m.before { out.push(self.row(Row { struck: true, ..Row::new(format!("in-before {}", m.key), &m.icon, &m.name, self.known(Some(&m.key), &m.name), Sign::None).is(n, Some(c)).sub("from pre-run listings") }, w, cx)) }
        }
        let hand = self.by_hand(true, Sign::In, w, cx);
        if came.is_empty() && made.is_empty() && hand.is_empty() { out.push(self.empty("Nothing yet")) }
        out.extend(hand);
        out.extend(self.more(List::Came, came.len(), ""));
        out
    }
    fn used(&self, o: &OpenRun, f: &Flow, w: &mut Window, cx: &mut App) -> Vec<AnyElement> {
        let (ui, run, t) = (self.ui, self.run, &o.totals);
        let unit = unit_of(t.maps, t.fights);
        let by_hand = run.manual.iter().any(|m| !m.is_in());
        let each = t.cost_per_map.filter(|_| !run.craft()).map(|c| div().id("cost-per").num(XS).text_color(DIM).child(format!("{} a {unit}", ui.money.text(c)))
            .tooltip(tip(format!("Maps, scarabs and fragments used up{}, per {}", if by_hand { ", plus the costs you typed" } else { "" }, if unit == "run" { "map or fight" } else { unit }))).into_any_element());
        let mut out = vec![self.head(if run.craft() { "Used" } else { "Out" }, each, format!("{}{}", if f.out_sum > 0. { "−" } else { "" }, ui.money.text(f.out_sum)), DOWN)];
        let live = run.stopped_at.is_none();
        for c in &run.costs {
            let (cid, key, name, was) = (c.id.clone(), c.key.clone(), c.name.clone(), c.live);
            let says = match (c.live, live) { (true, true) => "Follows the price at each stash read. Click to keep this price", (true, false) => "Was live; kept at its price at Stop", _ => "Kept at your price. Click to follow the price at each stash read" };
            let id = run.id.clone();
            // It starts at today's price again.
            let flip = ui.click(move |v, _, _| {
                let Some(s) = v.state() else { return };
                let (cid, price) = (cid.clone(), kit_price(s.worth.as_deref(), &s.book, key.as_deref(), &name).filter(|p| *p > 0. && !was));
                v.feature.act(Do::Edit { id: id.clone(), keep: false, with: Box::new(move |r| if let Some(c) = r.costs.iter_mut().find(|c| c.id == cid) { c.live = !was; if let Some(p) = price { c.unit_chaos = p } }) })
            });
            let chip = (live || c.live).then(|| chip_button("live", c.live).child("live").tooltip(tip(says)).when(!live, |d| d.opacity(0.7)).when(live, |d| d.on_click(flip)).into_any_element());
            let left = c.left(t.runs()).map_or(String::new(), |l| format!(" · {} left", js::num(l)));
            let r = Row::new(format!("cost {}", c.id), "", &c.name, self.known(c.key.as_deref(), &c.name), Sign::Out).is(c.qty, Some(c.of(t.runs()))).sub(format!("{} a {unit}{left}", js::num(c.qty))).edits(What::Cost(c.id.clone()), false, false);
            out.push(self.row(Row { each: Some(c.unit_chaos), bought: Some(c.bought), beside: chip.into_iter().collect(), p: Profit { leaves: false, removes: true, ..r.p }, ..r }, w, cx));
        }
        for x in &run.once {
            let r = Row::new(format!("once {}", x.id), "", &x.name, self.known(None, &x.name), Sign::Out).sub("once").edits(What::Once(x.id.clone()), false, false);
            out.push(self.row(Row { chaos: Some(x.chaos), p: Profit { edits: false, leaves: false, removes: true, ..r.p }, ..r }, w, cx));
        }
        out.extend(self.by_hand(false, Sign::Out, w, cx));
        let used: Vec<&Moved> = f.used.iter().filter(|m| self.keeps(m.out, m.edited)).collect();
        for m in used.iter().take(self.most(List::Used)) {
            out.push(self.row(self.moved("out", m, Sign::Out), w, cx));
            if let Some((n, c)) = m.before { out.push(self.row(Row { faint: true, ..Row::new(format!("out-before {}", m.key), &m.icon, &m.name, self.known(Some(&m.key), &m.name), Sign::Out).is(n, Some(c)).sub("spent, came from pre-run listings") }, w, cx)) }
        }
        out.extend(self.more(List::Used, used.len(), ""));
        if f.other != 0. && !self.only {
            out.push(div().id("other-out").flex().justify_between().py(px(2.)).num(XS).child(div().text_color(DIM).child("Other, not this run's")).child(div().text_color(if f.other > 0. { DOWN } else { UP }).child(format!("{}{}", if f.other > 0. { "−" } else { "+" }, ui.money.text(f.other.abs()))))
                .tooltip(tip("Taken off Profit with no row of its own: last run's held items, collected left-out sales, oversized pre-run listings, small rows.")).into_any_element());
        }
        out
    }
    fn sold_row(&self, r: &outside::Row, w: &mut Window, cx: &mut App) -> AnyElement {
        let (id, before) = (r.item.id.clone(), r.before);
        let run = self.run.id.clone();
        let marks = chip_button("before", before).child("before").tooltip(tip(if before { "From before the run: not its profit. Click: it is the run's" } else { "The run's. Click if the item was from before the run" }))
            .on_click(self.ui.tells(move || { let id = id.clone(); Do::Edit { id: run.clone(), keep: false, with: Box::new(move |r| r.sale_marks.entry(id.clone()).or_default().before = Some(!before)) } }));
        let says = div().id("sold").flex_none().body(XS).text_color(DIM).child(if r.collected { "collected" } else { "sold" }).tooltip(tip(if r.collected { "A stash read saw its currency come in" } else if self.ui.poe2 { "Its currency wasn't seen in your public tabs" } else { "Its currency isn't in your stash yet" }));
        // From before: off the profit once collected. The run's: at Faustus until then.
        let sign = match (r.before, r.collected) { (true, true) => Sign::Out, (false, false) => Sign::In, _ => Sign::None };
        let of = Row::new(format!("sold {}", r.item.id), &r.item.icon, &r.item.one(), Known::of(&r.item, false), sign).is(r.item.stack, r.chaos).edits(What::Sale(r.item.id.clone()), r.out, r.edited);
        self.row(Row { beside: vec![says.into_any_element(), marks.into_any_element()], p: Profit { edits: !r.before && !r.collected, leaves: !r.before, ..of.p }, ..of }, w, cx)
    }
    fn faustus(&self, o: &OpenRun, w: &mut Window, cx: &mut App) -> Vec<AnyElement> {
        let (ui, run, x) = (self.ui, self.run, &o.outside);
        let says = info("faustus-info", if ui.poe2 { "What sold during the run, as of the last sync. A sale counts in Profit once a sync finds its currency in your public tabs." } else { "Listed at Faustus during the run (your price), and sold but not collected. A sale counts in Profit once its currency is in your stash." }).into_any_element();
        let mut out = vec![self.head(if run.craft() || ui.poe2 { "Sold" } else { "Faustus" }, Some(says), exact(ui, o.totals.faustus), if o.totals.faustus != 0. { UP } else { DIM })];
        let listed: Vec<&outside::Row> = x.listed.iter().filter(|r| self.keeps(r.out, r.edited)).collect();
        for r in listed.iter().take(self.most(List::Listed)) {
            let old = (ui.now - r.item.at > DAY).then(|| {
                let ninja = ui.s.sales.list.iter().position(|s| s.id == r.item.id).and_then(|i| ui.s.asks.get(i).copied().flatten()).or_else(|| ui.s.rows.iter().find(|x| ui.s.listed.listings.get(x.at).is_some_and(|l| l.id == r.item.id)).and_then(|x| x.ninja).map(|n| n / r.item.stack.max(1.)));
                format!(" · ninja {}", ninja.map_or("—".into(), |n| ui.money.text(n * r.item.stack)))
            });
            let of = Row::new(format!("listed {}", r.item.id), &r.item.icon, &r.item.one(), Known::of(&r.item, false), Sign::In).is(r.item.stack, r.chaos).sub(format!("listed {}{}", when(r.item.at, ui.now), old.unwrap_or_default())).edits(What::Sale(r.item.id.clone()), r.out, r.edited);
            out.push(self.row(of, w, cx));
        }
        let held: Vec<&outside::HeldRow> = x.held.iter().filter(|r| self.keeps(r.out, r.edited)).collect();
        for h in &held {
            let what = if h.carried { What::Carried(h.item.id.clone()) } else { What::Held(h.item.id.clone()) };
            let of = Row::new(format!("held {}", h.item.id), &h.item.icon, &h.item.name, self.known(Some(&h.item.key), &h.item.name), if h.carried { Sign::None } else { Sign::In }).is(h.left, Some(h.chaos)).sub(if h.carried { "from last run" } else { "held" }).edits(what, h.out, h.edited);
            out.push(self.row(Row { p: Profit { edits: !h.carried, leaves: !h.carried, removes: true, ..of.p }, ..of }, w, cx));
        }
        // What was listed before the run and is collected folds into one line.
        let is_old = |r: &&outside::Row| r.before && r.collected;
        let sold: Vec<&outside::Row> = x.sold.iter().filter(|r| !is_old(r) && self.keeps(r.out, r.edited)).collect();
        for r in sold.iter().take(self.most(List::Sold)) { out.push(self.sold_row(r, w, cx)) }
        let old: Vec<&outside::Row> = x.sold.iter().filter(is_old).collect();
        let open = self.v.runs.before;
        if !old.is_empty() {
            let sum: f64 = old.iter().filter_map(|r| r.chaos).sum();
            out.push(link("run-before", ACCENT).folds(open).body(SM).self_start().child(icon(if open { '\u{f078}' } else { '\u{f054}' }, px(8.))).child(format!("{} sold · {}", words::many(old.len(), "pre-run listing", "pre-run listings"), ui.money.text(sum)))
                .tooltip(tip("Listed before the run, sold since: not this run's profit. Their currency shows under In, as not counted")).on_click(ui.click(|v, _, _| v.runs.before = !v.runs.before)).into_any_element());
            if open { for r in &old { out.push(self.sold_row(r, w, cx)) } }
        }
        out.extend(self.more(List::Listed, listed.len(), " listed"));
        out.extend(self.more(List::Sold, sold.len(), " sold"));
        if listed.is_empty() && held.is_empty() && if self.only { sold.is_empty() } else { x.sold.is_empty() } { out.push(self.empty(if ui.poe2 { "Nothing sold" } else { "Nothing listed" })) }
        let read = run.faustus.as_ref().map(|f| format!("Read {}{}", clock(f.at), if f.more { " · newest 100" } else { "" }));
        let (id, busy) = (run.id.clone(), ui.s.reading_listed || ui.s.stopping.is_some());
        let again = (run.stopped_at.is_none() && !ui.poe2).then(|| link("run-listings", ACCENT).body(SM).child(if busy { "Reading…" } else { "Read now" }).tooltip(tip("One trade search on your account, plus a fetch per 10 listings")).when(!busy, |d| d.on_click(ui.tells(move || Do::ReadRun(id.clone())))));
        out.push(div().flex().flex_wrap().items_center().gap_x(px(8.)).gap_y(px(2.)).mt(px(4.)).body(SM).text_color(DIM).children(read).children((x.unpriced > 0).then(|| format!("{} unpriced", x.unpriced))).children(again).into_any_element());
        out
    }
}
fn columns(v: &mut NetWorthWindow, ui: &Ui, x: &Opened, w: &mut Window, cx: &mut Context<NetWorthWindow>) -> Vec<AnyElement> {
    let (o, f) = (&x.open, &x.flow);
    let s = &o.outside;
    let changed = f.changed() + s.listed.iter().chain(&s.sold).filter(|r| r.out || r.edited).count() + s.held.iter().filter(|r| r.out || r.edited).count();
    if changed == 0 { v.runs.changed = false }
    let only = v.runs.changed;
    let mut all = vec![];
    if changed > 0 {
        let says = if only { "Show every row".to_string() } else { format!("Only the rows you edited or left out{}", if o.run.manual.is_empty() { "" } else { ", and the ones you added" }) };
        all.push(div().flex().justify_end().child(chip_button("run-changed", only).child(format!("Changed {changed}")).tooltip(tip(says)).on_click(ui.click(|v, _, _| v.runs.changed = !v.runs.changed))).into_any_element());
    }
    const GAP: f32 = 18.;
    let (wide, mark) = measured("run-cols", 640., w, cx);
    // Three beside each other, or two, or one under the other.
    let n = (((wide + GAP) / (240. + GAP)) as usize).clamp(1, 3);
    let c = Cols { v, ui, run: &o.run, only };
    let col = |rows: Vec<AnyElement>| div().flex().flex_col().gap(px(2.)).w(px((wide - GAP * (n as f32 - 1.)) / n as f32)).flex_none().min_w_0().children(rows);
    let cols = [col(c.came(f, w, cx)), col(c.used(o, f, w, cx)), col(c.faustus(o, w, cx))];
    let mut cols = cols.into_iter();
    let mut lines = vec![];
    while cols.len() > 0 { lines.push(div().flex().items_start().gap(px(GAP)).children(cols.by_ref().take(n))) }
    all.push(div().relative().flex().flex_col().gap(px(8.)).child(mark).children(lines).into_any_element());
    all
}

// ---- those that are over, side by side ----

const WIDE: [f32; 7] = [0., 52., 46., 80., 54., 40., 142.];
fn past(v: &mut NetWorthWindow, ui: &Ui, w: &mut Window, cx: &mut Context<NetWorthWindow>) -> AnyElement {
    let (s, by_name, sort) = (&ui.s, v.runs.by_name, v.runs.sort);
    let rows = v.runs.past.get((Same(s.runs.clone()), s.worth.clone().map(Same), s.hours.time, by_name, sort), || {
        let also: Vec<&str> = s.worth.iter().flat_map(|w| &w.lines).filter(|l| runs::is_map_cost(&l.name, Some(l.category))).map(|l| &*l.key).collect();
        let mut all = runs::compare(&s.runs.done, s.hours.time, by_name, &also);
        sort.sort(&mut all);
        all
    });
    let unit = if rows.iter().any(|r| r.fights > 0.) { if rows.iter().any(|r| r.maps > 0.) { "run" } else { "fight" } } else { "map" };
    let col = |by: By, label: String, says: &'static str| { let c = Col::new(by.id(), label).title(says); if by == By::New { c } else { c.wide(WIDE[by as usize]).right() } };
    let mut cols = vec![
        col(By::New, "Run".into(), "Newest first"), col(By::Maps, "Maps".into(), "Most maps and boss fights first"), col(By::Profit, "Profit".into(), "Biggest profit first"), col(By::PerMap, format!("Per {unit}"), "Best per map or fight first"), col(By::PerHour, "Per hour".into(), "Best per hour first"),
        col(By::Cost, "Cost".into(), "Cost a map: maps, scarabs and fragments used up, plus costs typed on older runs. Cheapest first").up_first(),
        col(By::WithoutTop, format!("Per {unit}, no best drop"), "Per map with the run's single biggest drop taken out (currency and plain maps aren't drops), so one lucky drop doesn't decide it. The drop shows under the number. Best first"),
    ];
    if !by_name { cols.push(Col::new("acts", "").wide(ACTS).plain()) }
    let head = heads(&cols, Sort { by: sort.id(), down: sort != By::Cost }, ui.does(|v, to: Sort, _, _| if let Some(by) = By::ALL.into_iter().find(|b| b.id() == to.by) { v.runs.sort = by })).px(px(4.));
    let shown = v.runs.opened.clone();
    let lines: Vec<AnyElement> = rows.iter().map(|r| past_row(v, ui, r, unit, by_name, shown.as_deref() == Some(&*r.id))).collect();
    let _ = (w, cx);
    let mut foot = format!("In {}. Per hour: {}.", if ui.money.divine.is_some() { "divines" } else { "chaos" }, s.hours.time.left_out());
    if !by_name && s.runs.done.len() > rows.len() { foot += &format!(" · {} without totals", s.runs.done.len() - rows.len()) }
    div().placed("past-runs").flex().flex_col().flex_none().gap(px(8.)).child(div().flex().items_center().justify_between().child(caps("Past runs")).child(segmented("past-shows", by_name, &[(false, "Each run", None, FG), (true, "By strategy", None, FG)], ui.does(|v, b: bool, _, _| v.runs.by_name = b))))
        .child(div().flex().flex_col().child(head).children(lines)).child(div().body(SM).text_color(DIM).child(foot)).into_any_element()
}
const ACTS: f32 = 38.;
fn past_row(v: &NetWorthWindow, ui: &Ui, r: &Compared, unit: &'static str, by_name: bool, open: bool) -> AnyElement {
    let cell = |by: By, d: gpui::Div| d.flex().flex_none().flex_col().items_end().w(woke_ui::look::wide(WIDE[by as usize])).whitespace_nowrap();
    let num = |by: By, n: Option<f64>| cell(by, div()).text_color(ink(n)).child(n.map_or("—".into(), |n| exact(ui, n)));
    let name = SharedString::from(r.name.clone());
    let title = if by_name { div().truncate().child(name).into_any_element() } else {
        let id = r.id.clone();
        div().placed("past-open").truncate().cursor_pointer().when(open, |d| d.text_color(GOLD)).hover(|s| s.text_color(GOLD)).children(word(|| name.clone())).child(name).tooltip(tip(format!("Open {}", r.name)))
            .on_click(ui.click(move |v, _, _| { let to = (v.runs.opened.as_deref() != Some(&*id)).then(|| id.clone()); v.runs.open(to, false) })).into_any_element()
    };
    let under = format!("{} · {}", if by_name { words::many(r.count, "run", "runs") } else { day(r.start_at) }, span(r.ms));
    let few = r.small.map(|f| tag("small", "small").tooltip(tip(small_text(ui, r.runs(), r.profit, r.top.as_ref(), f, unit))));
    let top = r.top.as_ref().map(|t| {
        let (of, text) = (known(v, ui, None, &t.name), SharedString::from(t.name.clone()));
        div().flex().w_full().justify_end().gap(px(4.)).body(XS).text_color(DIM).child(item::names(div().placed("top-drop").min_w_0().truncate(), of.named().clone(), &ui.popups, Vec::new).children(word(|| text.clone())).child(text)).child(div().flex_none().digits().child(ui.money.text(t.chaos)))
    });
    let no_top = num(By::WithoutTop, r.without_top).id("no-top").children(top).when_some(r.top.as_ref(), |d, t| d.tooltip(tip(format!("Per {unit} without your best drop ({}, {}{})", t.name, ui.money.text(t.chaos), unit_word(ui)))));
    let acts = (!by_name).then(|| {
        let (a, b, n) = (r.id.clone(), r.id.clone(), r.name.clone());
        let was = n.clone();
        div().flex().flex_none().w(woke_ui::look::wide(ACTS)).justify_end()
            .child(icon_button("past-rename", '\u{f304}', "Rename").on_click(ui.click(move |v, w, cx| { v.runs.open(Some(a.clone()), false); v.rename_run(&a, &was, w, cx) })))
            .child(icon_button("past-remove", '\u{f1f8}', "Remove").on_click(ui.click(move |v, _, _| {
                if v.runs.opened.as_ref() == Some(&b) { v.runs.open(None, false) }
                v.feature.act(Do::Delete(b.clone()));
                v.feature.act(Do::Say(format!("Deleted {n}"), None));
            })))
    });
    div().placed(SharedString::from(format!("past {}", r.id))).flex().flex_none().items_start().gap(px(8.)).px(px(4.)).py(px(3.)).border_b_1().border_color(LINE).num(SM)
        .child(div().flex().flex_col().flex_1().min_w_0().body(SM).child(title).child(div().truncate().num(XS).text_color(DIM).child(under)))
        .child(cell(By::Maps, div()).child(if r.craft { "Crafting".into() } else { count_label(r.maps, r.fights) })).child(num(By::Profit, Some(r.profit)))
        .child(cell(By::PerMap, div()).child(div().flex().items_center().gap(px(4.)).child(div().text_color(ink(r.per_map)).child(r.per_map.map_or("—".into(), |n| exact(ui, n)))).children(few)))
        .child(num(By::PerHour, r.per_hour)).child(cell(By::Cost, div()).text_color(DIM).child(r.cost_per_map.map_or("—".into(), |c| ui.money.text(c)))).child(no_top).children(acts).into_any_element()
}
/// A best drop's number or place changed, from the summary.
pub fn drop_change(v: &NetWorthWindow, run: &str, what: What, each: f64) { v.feature.act(Do::Edit { id: run.into(), keep: false, with: Box::new(move |r| what.change(r, Change::Set { count: None, each: Some(each), bought: None })) }) }
