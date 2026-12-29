//! The Net worth window, in both games: what you hold, your sales, what is
//! listed and, in PoE 1, your runs. It draws the feature's `State` and says
//! what you do as a `Do`; only what you filter, sort and fold open is its own.
mod allowance;
mod bits;
mod details;
mod dock;
mod hold;
mod items;
mod line;
mod parts;
mod picks;
mod run_row;
mod run_summary;
mod runs;
pub mod sold;
mod tabs_two;
mod two;
mod up;

use crate::away::Away;
use crate::feature::{Do, KIND, NetWorth, PickDo, State, Trouble};
use crate::ledger::Range;
use crate::words::{self, Layout, Money, SECTIONS};
use bits::*;
pub use dock::NetWorthIcon;
use futures::StreamExt;
use gpui::{AnyElement, App, Context, Entity, EventEmitter, FocusHandle, Focusable, IntoElement, KeyDownEvent, Render, SharedString, Task, Window, div, prelude::*, px};
use items::List;
use serde_json::{Value, json};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;
use woke_base::time::now_ms;
use woke_feature::Handle;
use woke_sessions::feature::Sessions;
use woke_ui::parts::bits::{Spot, icon_button};
use woke_ui::parts::look::*;
use woke_ui::parts::popup::{item, menu, opener};
use woke_ui::parts::states::{Tone, banner, empty_with, sign};
use woke_ui::parts::table::{stepped, time_key};
use woke_ui::parts::tabs::{pages, tab, tabs};
use woke_ui::parts::{On, on};
use woke_ui::text_input::Field;
use woke_ui::widgets::{button, tip};
use woke_window::{At, Body, Head, Say, Spec, Tall};

/// How long the frame shows a note.
const NOTE: Duration = Duration::from_millis(5200);
/// The ages and what a session makes an hour move on this often.
const CLOCK: Duration = Duration::from_secs(30);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum View { Holdings, Sales, Listed, Runs }
impl View {
    /// Which it is, as it's saved for each game. PoE 2 has only sales until your tabs are synced.
    fn of(s: &State) -> View {
        if s.poe2 && s.sync_on != Some(true) { return View::Sales }
        match s.set[if s.poe2 { "poe2View" } else { "view" }].as_str() { Some("sales") => View::Sales, Some("listed") => View::Listed, Some("runs") => View::Runs, _ => View::Holdings }
    }
    fn save(self, poe2: bool) -> Do {
        let id = match self { View::Holdings if poe2 => "stash", View::Holdings => "holdings", View::Sales => "sales", View::Listed => "listed", View::Runs => "runs" };
        Do::Set(if poe2 { "poe2View" } else { "view" }, id.into())
    }
}

pub struct NetWorthWindow {
    at: At,
    feature: Handle<NetWorth>,
    /// Tonight's session, where that tool is on.
    nights: Option<Handle<Sessions>>,
    focus: FocusHandle,
    /// The last note handed to the frame.
    told: u32,
    clock: Option<Task<()>>,
    /// The one price box that is open.
    edit: Option<Edit>,
    hold: hold::Hold,
    sold: sold::SoldList,
    up: up::Up,
    picks: picks::Picks,
    runs: runs::RunList,
    two: two::Two,
    /// While a sync waits, once a second.
    second: Option<Task<()>>,
    /// The edge you drag, and how the window is cut meanwhile.
    held: Option<Grab>,
    meter: woke_allowance::Meter,
    /// What the page has for the window's last line.
    foot: Option<parts::Foot>,
    draft: Option<Layout>,
}
impl EventEmitter<Say> for NetWorthWindow {}
impl Focusable for NetWorthWindow { fn focus_handle(&self, _: &App) -> FocusHandle { self.focus.clone() } }

impl NetWorthWindow {
    pub fn new(at: At, feature: Handle<NetWorth>, nights: Option<Handle<Sessions>>, w: &mut Window, cx: &mut Context<Self>) -> NetWorthWindow {
        let mut rings = feature.watch();
        cx.spawn(async move |this, cx| while rings.next().await.is_some() { if this.update(cx, |this, cx| { this.hear(cx); cx.notify() }).is_err() { break } }).detach();
        if let Some(n) = &nights { woke_window::follow(n, cx) }
        NetWorthWindow { at, feature, nights, focus: cx.focus_handle(), told: 0, clock: None, edit: None, hold: hold::Hold::new(w, cx), sold: sold::SoldList::new(w, cx), up: up::Up::new(w, cx), picks: picks::Picks::new(w, cx), runs: runs::RunList::new(w, cx), two: two::Two::default(), second: None, held: None, meter: Default::default(), foot: None, draft: None }
    }
    /// What there is to show, unless you have just gone to the other game.
    fn state(&self) -> Option<Arc<State>> { self.feature.state().filter(|s| s.poe2 == self.at.poe2) }
    fn hear(&mut self, cx: &mut Context<Self>) {
        let Some(s) = self.state() else { return };
        if let Some(site) = &s.site { self.meter.ask_with(site.ask.clone()) }
        // What you dragged is saved: from here on it's the settings'.
        if self.held.is_none() { self.draft = None }
        self.hold.heard(&s);
        let Some(note) = s.note.clone().filter(|n| n.in_window && n.n != self.told) else { return };
        self.told = note.n;
        // Shut by now: the frame leaves it at the foot of the screen.
        let (n, f) = (note.n, self.feature.clone());
        if note.sign_in { cx.emit(Say::Door(note.text.into(), "Sign in".into(), on(move |(), _: &mut Window, _: &mut App| f.act(Do::SignIn)))) }
        else { cx.emit(Say::Note(note.text.into(), note.undo.then(|| on(move |(), _: &mut Window, _: &mut App| f.act(Do::Undo(n)))))) }
        let f = self.feature.clone();
        cx.spawn(async move |_, cx| { cx.background_executor().timer(NOTE).await; f.act(Do::NoteOver(n)) }).detach();
    }

    /// PoE 2 can be shown in its small unit; until poe.ninja's rate is in everything is.
    fn money(&self) -> Money { self.state().map_or_else(Money::default, |s| money_of(&s)) }
    fn ui(&self, cx: &mut Context<Self>) -> Option<Ui> {
        let s = self.state()?;
        Some(Ui { money: money_of(&s), poe2: s.poe2, now: now_ms(), popups: self.at.popups.clone(), me: cx.weak_entity(), feature: self.feature.clone(), s })
    }
    fn items(&self) -> &List { &self.hold.list }
    fn items_mut(&mut self) -> &mut List { &mut self.hold.list }
    fn clear_filters(&mut self, cx: &mut Context<Self>) {
        self.hold.clear(cx);
        for key in ["hideDivOn", "hideChaosOn"] { self.feature.act(Do::Set(key, false.into())) }
    }

    // ---- the edges you drag ----

    fn layout(&self) -> Layout { self.draft.unwrap_or_else(|| self.state().map_or_else(|| Layout::of(&Value::Null), |s| Layout::of(&s.set))) }
    /// `room`: how wide what it cuts is, or how high.
    fn take(&mut self, what: Edge, from: f32, room: f32) { self.held = Some(Grab { what, from, wide: room, was: self.layout() }) }
    fn drag(&mut self, at: f32) {
        let Some(g) = self.held else { return };
        let (by, room) = (f64::from(at - g.from), f64::from(g.wide));
        let mut l = g.was;
        match g.what {
            Edge::Chart => l.chart = Some(words::clamp_chart(room + by)),
            Edge::Middle => l.middle = Some(words::clamp_middle(room + by)),
            Edge::Half => if room > 0. { l.half = words::clamp_half(g.was.half + by / room) },
            Edge::Cols => l.cols = words::drag_cols(g.was.cols, by, room),
        }
        self.draft = Some(l);
    }
    fn let_go(&mut self) {
        let (Some(g), Some(l)) = (self.held.take(), self.draft) else { return };
        let round = |n: f64| parts::whole((n * 1000.).round() / 1000.);
        self.cut(g.what, match g.what { Edge::Chart => l.chart.map(round), Edge::Middle => l.middle.map(round), Edge::Half => Some(round(l.half)), Edge::Cols => Some(json!({ "changes": round(l.cols[0]), "side": round(l.cols[1]) })) });
    }
    fn reset(&mut self, what: Edge) { self.draft = None; self.cut(what, None) }
    fn cut(&self, what: Edge, to: Option<Value>) {
        let Some(s) = self.state() else { return };
        let mut l = s.set["layout"].as_object().cloned().unwrap_or_default();
        let key = match what { Edge::Chart => "chartH", Edge::Middle => "midH", Edge::Half => "half", Edge::Cols => "cols" };
        match to { Some(v) => { l.insert(key.into(), v); } None => { l.remove(key); } }
        self.feature.act(Do::Set("layout", l.into()));
    }

    // ---- what stands in the way of a view ----

    /// Signed out, with nothing kept to show in it.
    fn asks_sign_in(&self, s: &State, v: View) -> bool {
        if s.poe2 { return s.signed_in == Some(false) && !s.league.is_empty() && s.sales.list.is_empty() }
        if s.reader.account.is_some() { return false }
        match v {
            View::Sales => s.sales.list.is_empty(),
            View::Listed => !s.league.is_empty() && !s.listed.known(),
            _ => s.worth.is_none() && s.reader.last_read_at.is_none() && !s.reader.running && !picking(s),
        }
    }
    fn banner(&self, s: &State, v: View) -> Option<AnyElement> {
        if self.asks_sign_in(s, v) { return None }
        let now = now_ms();
        let (e, slow): (&Trouble, fn(i64) -> String) = match v {
            View::Sales => (s.sales.error.as_ref()?, |m| format!("pathofexile.com allows few trade history reads. Try again in {m} min.")),
            // Before there is anything to show, the page itself says it.
            View::Holdings if s.poe2 && s.sync.as_ref().is_some_and(|x| x.items.is_empty() && !x.needs_pick()) => return None,
            _ if s.poe2 => return s.sync.as_ref()?.status.error.as_ref().filter(|e| !over(&e.kind, e.retry_at, now)).map(|e| said(&e.kind, &e.message, e.retry_at, now, |m| format!("The trade site asked to slow down. The next sync can start in {m} min."))),
            View::Listed => return s.listed_error.as_ref().map(|e| banner(Tone::Error, format!("Couldn't read your Faustus listings: {e}"), vec![]).into_any_element()),
            _ if picking(s) => return None,
            _ => (s.reader.error.as_ref()?, |m| format!("Rate-limited by pathofexile.com. Try again in {m} min.")),
        };
        if v == View::Sales && over(&e.kind, e.retry_at, now) { return None }
        Some(said(&e.kind, &e.message, e.retry_at, now, slow))
    }
}
fn money_of(s: &State) -> Money { Money { divine: s.divine.filter(|_| !s.poe2 || s.set["salesUnit"] != "c"), exalt: s.unit.exalt.filter(|_| s.poe2) } }
/// The list of your tabs is up, by your click or because nothing says yet which to read.
fn picking(s: &State) -> bool { s.picker.is_some() || s.needs_pick }
/// A wait that is over says nothing any more.
fn over(kind: &str, until: Option<i64>, now: i64) -> bool { kind == "rate-limited" && until.is_some_and(|u| u <= now) }
fn said(kind: &str, message: &str, until: Option<i64>, now: i64, slow: impl Fn(i64) -> String) -> AnyElement {
    let slows = kind == "rate-limited";
    let text = match until.filter(|_| slows) { Some(u) => slow(((u - now + 59_999) / 60_000).max(1)), None => message.to_string() };
    banner(if slows || kind == "busy" { Tone::Warn } else { Tone::Error }, text, vec![]).into_any_element()
}
/// When something sold, in a narrow place: a time of today, else the day.
pub(crate) fn line_word(at: i64, now: i64) -> String { if woke_clock::day_start(at) == woke_clock::day_start(now) { crate::ledger::clock(at) } else { crate::ledger::month_day(at) } }
/// "read 4m ago", for a button's hover.
fn read_words(at: Option<i64>, now: i64) -> Option<String> { at.map(|a| format!("read {}", words::ago_phrase(a, now))) }

fn refresh(ui: &Ui, off: bool, says: Option<String>, label: impl Into<SharedString>, what: fn() -> Do) -> AnyElement {
    button("refresh").gap(px(5.)).child(icon('\u{f2f1}', XS)).child(label.into()).when(off, |d| d.opacity(0.5).cursor_default()).when(!off, |d| d.on_click(ui.tells(what))).when_some(says, |d, t| d.tooltip(tip(t))).into_any_element()
}

impl Body for NetWorthWindow {
    const KIND: &'static str = KIND;
    fn spec(poe2: bool) -> Spec { Spec { title: "Net worth", picture: Some(if poe2 { "/images/poe2/divine.png" } else { "/images/divine.png" }), width: 704., tall: Tall::Fits(0.85), least: (480., 260.) } }
    fn first(_: bool) -> Value { json!({ "wmFlags": ["invisible-on-blur"], "wmTitle": "Net worth", "anchor": { "pos": "tl", "x": 10, "y": 12 }, "hotkey": null, "dockIcon": true }) }
    fn head(&mut self, _: &mut Window, cx: &mut Context<Self>) -> Head {
        let Some(ui) = self.ui(cx) else { return Head::default() };
        let (s, v) = (&ui.s, View::of(&ui.s));
        let asks = self.asks_sign_in(s, v);
        let (mut all, busy) = (vec![], match v {
            View::Sales => s.sales.reading,
            _ if s.poe2 => s.sync.as_ref().is_some_and(|x| x.status.running),
            View::Listed => s.reading_listed,
            _ => s.reader.running,
        });
        match v {
            View::Sales => all.push(refresh(&ui, busy || asks || s.league.is_empty(), if busy { Some("Sales reading…".into()) } else { read_words(s.sales.read_at, ui.now).map(|t| format!("Sales {t}")) }, "Refresh", || Do::ReadSales)),
            _ if s.poe2 => {
                let st = s.sync.as_ref().map(|x| &x.status);
                let cools = st.and_then(|x| x.next_sync_at).is_some_and(|n| n > ui.now);
                let says = if cools { "Sync now waits 15 minutes after the last sync, to go easy on the trade site" } else { "Read your public tabs from the trade site now" };
                all.push(refresh(&ui, busy || cools || asks || s.league.is_empty(), Some(says.into()), st.map_or("Sync now".into(), |x| x.button(ui.now)), || Do::ReadStash));
                if s.sync.as_ref().is_some_and(|x| x.can_pick()) { all.push(icon_button("choose-tabs", '\u{f5fd}', "Choose which tabs count").on_click(ui.click(|v, _, _| v.two.tabs.toggle())).into_any_element()) }
            }
            View::Listed => all.push(refresh(&ui, busy || asks || s.league.is_empty(), Some("Read your Faustus listings: one trade search".into()), "Refresh", || Do::ReadListed)),
            _ => {
                let says = if busy { Some(s.reader.progress.as_ref().map_or("Stash reading…".into(), |p| format!("Stash reading {}/{}", p.done, p.total))) } else { read_words(s.reader.last_read_at, ui.now).map(|t| format!("Stash {t}")) };
                all.push(refresh(&ui, busy || picking(s) || asks, says, "Refresh", || Do::ReadStash));
                let off = s.reader.account.is_none() || busy;
                all.push(icon_button("choose-tabs", '\u{f5fd}', "Choose which tabs to read").when(off, |d| d.opacity(0.4).cursor_default()).when(!off, |d| d.on_click(ui.tells(|| Do::Tabs(PickDo::Open)))).into_any_element());
            }
        }
        if !s.poe2 || v == View::Holdings && s.two.is_some() {
            let (spot, feature) = (Spot::default(), self.feature.clone());
            let opens = opener(&spot, &ui.popups, "sections".into(), move |pop| {
                let Some(s) = feature.state() else { return div().into_any_element() };
                menu(pop, SECTIONS.iter().map(|(id, label)| {
                    let (is, f, list) = (words::section_on(&s.set, id), feature.clone(), s.set["hiddenSections"].clone());
                    item(*label, on(move |(), _: &mut Window, _: &mut App| f.act(Do::Set("hiddenSections", words::listed(&list, id, is))))).sign(if is { '\u{f14a}' } else { '\u{f0c8}' }).into()
                }).collect())
            });
            all.push(icon_button("sections", '\u{f1de}', "Sections to show").relative().child(spot.mark()).on_click(opens).into_any_element());
        }
        Head { busy, hotkey: s.set["hotkey"].as_str().map(String::from), buttons: all, ..Head::default() }
    }
    fn go(&mut self, to: &Value, _: &mut Window, cx: &mut Context<Self>) {
        let poe2 = self.at.poe2;
        let see = |this: &Self, v: View| this.feature.act(v.save(poe2));
        match to["tab"].as_str() { Some("holdings") => see(self, View::Holdings), Some("sales") => see(self, View::Sales), Some("listed") => see(self, View::Listed), Some("runs") => see(self, View::Runs), _ => {} }
        if to["spot"] == "stale" { self.up.stale(); cx.notify() }
        let Some(s) = self.state() else { return };
        match to["spot"].as_str() {
            // It's under Details, and can be switched off or folded.
            Some("per-hour" | "inflation") => {
                self.feature.act(Do::Set("detailsOpen", true.into()));
                self.feature.act(Do::Set("hiddenSections", words::listed(&s.set["hiddenSections"], "perHour", false)));
                if words::folded(&s.set, "perHour") { self.fold("perHour") }
            }
            // From Settings, where the sync was just switched on.
            Some("first-read") => self.feature.act(Do::ReadStash),
            Some("past-runs") => { self.runs.to_past(); cx.notify() }
            Some("worth-selling") => { self.hold.reveal(now_ms()); cx.notify() }
            _ => {}
        }
    }
    fn shown(&mut self, on: bool, cx: &mut Context<Self>) {
        if on { self.runs.again() }
        self.feature.act(Do::Shown(on));
        self.clock = on.then(|| cx.spawn(async move |this, cx| loop { cx.background_executor().timer(CLOCK).await; if this.update(cx, |_, cx| cx.notify()).is_err() { break } }));
        self.hear(cx);
        cx.notify();
    }
    fn back_out(&mut self, _: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.edit.is_some() { self.edited(false, cx); return true }
        if self.two.tabs.shut() { cx.notify(); return true }
        if self.state().is_some_and(|s| View::of(&s) == View::Runs) && self.runs_back(cx) { return true }
        if let Some(s) = self.state() && s.picker.is_some() && !s.needs_pick { self.feature.act(Do::Tabs(PickDo::Shut)); return true }
        false
    }
    fn key(&mut self, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(s) = self.state() else { return false };
        if picking(&s) && !s.poe2 || s.poe2 && self.two.tabs.shown(&s) && View::of(&s) != View::Sales { return false }
        match View::of(&s) {
            View::Holdings => {
                if let Some(by) = time_key(e, w) {
                    if let Some(r) = stepped(self.hold.range, &Range::ALL, by) { self.hold.range = r; cx.notify() }
                    return true
                }
                if self.hold.list.table.key(e, w, cx) { return true }
                let rows = self.hold.rows.clone();
                rows.is_some_and(|rows| items::key(self, &e.keystroke.key, &rows, w, cx))
            }
            View::Sales => sold::key(self, e, w, cx),
            View::Listed => up::key(self, e, w, cx),
            View::Runs => runs::key(self, e, w, cx),
        }
    }
    fn search_box(&self) -> Option<Entity<Field>> {
        let s = self.state()?;
        Some(match View::of(&s) { View::Holdings if !s.poe2 && picking(&s) => self.picks.find.clone(), View::Holdings => self.hold.find.clone(), View::Sales => self.sold.find.clone(), View::Listed => self.up.find.clone(), _ => return None })
    }
}
impl NetWorthWindow {
    /// Folds a part of Details, or opens it.
    fn fold(&self, id: &'static str) {
        let Some(s) = self.state() else { return };
        let mut l = s.set["layout"].as_object().cloned().unwrap_or_default();
        l.insert("folded".into(), words::listed(&s.set["layout"]["folded"], id, !words::folded(&s.set, id)));
        self.feature.act(Do::Set("layout", l.into()));
    }
    fn tabs(&self, ui: &Ui, v: View, w: &mut Window, cx: &mut App) -> Option<AnyElement> {
        if ui.poe2 && ui.s.sync_on != Some(true) { return None }
        let all = vec![tab(View::Holdings, "Holdings"), tab(View::Sales, "Sales"), tab(View::Listed, "Listed"), tab(View::Runs, "Runs")];
        let (f, poe2) = (ui.feature.clone(), ui.poe2);
        let pick: On<View> = on(move |to: View, _: &mut Window, _: &mut App| f.act(to.save(poe2)));
        Some(div().flex_none().px(px(8.)).pt(px(8.)).bg(ca(0, 0.18)).child(tabs("net-worth-tabs", &v, all, woke_ui::look::art(ui.poe2), pick, w, cx)).into_any_element())
    }
    fn page(&mut self, ui: &Ui, v: View, w: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let s = &ui.s;
        let one = |e: gpui::Div| vec![e.into_any_element()];
        if s.league.is_empty() { return one(empty_with(Some(sign('\u{f54e}')), "Pick a league under Settings › Game & league.", vec![])) }
        let asks = self.asks_sign_in(s, v);
        match v {
            View::Sales if asks => one(parts::sign_in(ui, "Sign in to pathofexile.com to see your sales.")),
            View::Listed if asks => one(parts::sign_in(ui, "Sign in to pathofexile.com to see your Faustus listings.")),
            View::Sales => sold::draw(self, ui, w, cx),
            _ if s.poe2 && self.two.tabs.shown(s) => tabs_two::draw(self, ui, w, cx),
            View::Listed => up::draw(self, ui, w, cx),
            View::Runs if s.worth.is_some() || s.poe2 && !s.points.is_empty() => runs::draw(self, ui, w, cx),
            _ if s.poe2 => { self.hold.settle(); two::draw(self, ui, w, cx) }
            _ if picking(s) => picks::draw(self, ui, w, cx),
            _ if s.worth.is_none() && s.reader.running => one(parts::progress("Reading your tabs", s.reader.progress.as_ref().map(|p| (p.done, p.total)), None, false)),
            _ if asks => one(parts::sign_in(ui, "Sign in to pathofexile.com to see what your stash is worth.")),
            _ if s.worth.is_none() && s.reader.last_read_at.is_none() => one(empty_with(Some(sign('\u{f24e}')), "See what your stash is worth, and how it changes. You pick which tabs count.", vec![
                button("read-now").gap(px(5.)).child(icon('\u{f2f1}', XS)).child("Read my stash now").on_click(ui.tells(|| Do::ReadStash)).into_any_element(),
                button("choose").gap(px(5.)).child(icon('\u{f5fd}', XS)).child("Choose tabs").on_click(ui.tells(|| Do::Tabs(PickDo::Open))).into_any_element(),
            ])),
            _ if s.worth.is_none() => one(empty_with(Some(sign('\u{f252}')), "Waiting for poe.ninja prices…", vec![])),
            _ => hold::draw(self, ui, w, cx),
        }
    }
}
impl Render for NetWorthWindow {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let root = div().relative().flex().flex_col().flex_auto().min_h_0().body(MD);
        let Some(ui) = self.ui(cx) else { return root };
        let v = View::of(&ui.s);
        let head = self.tabs(&ui, v, w, cx);
        let banner = self.banner(&ui.s, v);
        let mut page = self.page(&ui, v, w, cx);
        // Over the foot, which is the last of any page with more than one thing on it.
        let own = std::mem::take(&mut self.foot);
        // PoE 2's trade limit stands on every tab, also on one with nothing else at its foot.
        let meter = if ui.poe2 { two::limit_matters(&ui.s) } else { own.as_ref().is_some_and(|f| f.meter) };
        // At the window's bottom, however little is above it.
        if ui.poe2 && own.is_none() && meter { page.push(div().flex_1().into_any_element()) }
        page.extend(two::turn_on(&ui, &ui.s));
        let foot = (own.is_some() || meter).then(|| {
            let foot = own.unwrap_or_default();
            let ways: Vec<_> = foot.ways().into_iter().map(|w| w.1).collect();
            let (meters, card) = if meter { woke_allowance::meter(self, &ways, w, cx) } else { (vec![], None) };
            foot.draw(meters).children(card)
        });
        root.children(head).children(banner).children(pages("net-worth-tabs", page, w, cx)).children(foot).children(follow(&ui, self.held))
    }
}
/// The box that is open, for the rows to look in.
type Open = Option<(SharedString, Entity<Field>, bool)>;
impl NetWorthWindow { fn open_box(&self) -> Open { self.edit.as_ref().map(|e| (e.id.clone(), e.field.clone(), e.div)) } }
/// Kept rows, shared with the table that draws them.
type Kept = Option<Rc<Away<items::Row>>>;
