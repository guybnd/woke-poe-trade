//! The Ctrl + Space search: its box over the game, what it lists and what it
//! says of the picked row. It has a place of its own over every window, so it
//! isn't one of `woke_window`'s; the app opens it, hands it what it searches
//! (`Given`) and does what it asks for (`Event`).
mod acts;
mod card;
mod cog;
pub mod detail;
mod draw;
pub mod given;
mod keys;
mod list;
pub mod model;
mod prices;
mod side;
mod view;

pub use acts::Press;
pub use given::{Given, Shelf, Unid};
use detail::Detail;
use gpui::{App, Focusable as _, Bounds, Context, Entity, EventEmitter, FocusHandle, Pixels, Point, ScrollHandle, SharedString, Size, Subscription, Task, Window, prelude::*, px, size};
use keys::Tail;
use model::{Line, Model, Want, is_search};
use serde_json::Value;
use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};
use woke_core::BaseType;
use woke_search::found::{Entry, Section, What};
use woke_search::items::Corrupted;
use woke_search_rows::Does;
use woke_ui::parts::On;
use woke_ui::parts::popup::{Did, Popups};
use woke_ui::text_input::{Field, FieldEvent};
use woke_window::place::Kept;

/// The search's own settings entry.
pub const KIND: &str = "woke-search";
/// Countdowns and "4m ago" move on by themselves.
const AGAIN: Duration = Duration::from_secs(30);

/// How it was opened.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum By { /** Its own key, which may still be held. */ Key, /** Letters typed over the game's windows. */ Letters, /** A click somewhere, or an example. */ Click }

pub enum Event {
    /// It closed. `game`: and the keyboard goes back to the game.
    Shut { game: bool },
    /// A change to the search's own settings entry. The app makes it, saves it and hands back a new `Given`.
    Keep(Rc<dyn Fn(&mut Value)>),
    /// Opens the window with this `wmId`.
    Tool(i64),
    /// Opens a tool by its kind.
    Kind(String),
    /// Something saved, in its tool.
    Open { tool: String, id: String },
    Settings { page: Option<String>, find: Option<String> },
    /// What a tool's key does.
    Send(String),
    Updates,
    /// Everything a step bigger or smaller.
    Size(i32),
    Report,
    Discord,
    /// A price check of an item's text.
    CheckText(String),
    /// `at`: in the game window's own pixels.
    Craft { info: Arc<BaseType>, at: Point<Pixels> },
    /// Shows a name in Market.
    Market(String),
    /// A card waits for the Currency Exchange's numbers.
    Exchange,
    /// One trade search for unidentified copies, or for a version of it.
    Unid(String),
    /// A line at the foot of the screen, and what its Undo does.
    Say(SharedString, Option<On<()>>),
}

/// `room`: how wide it was made.
struct Gem { name: String, room: f32, view: Entity<woke_panel::item_tip::GemView>, _seen: Subscription }
pub struct SearchBox {
    given: Option<Arc<Given>>,
    model: Model,
    field: Entity<Field>,
    popups: Entity<Popups>,
    up: bool,
    by: By,
    /// What the player typed themselves: not a jump, an example or a sample.
    own: String,
    corrupted: Corrupted,
    /// "What search shows" is in the list's place.
    cog: bool,
    /// The search under way, and whether what it is for changed since.
    finding: Option<Task<()>>,
    again: bool,
    /// Pressed before what was typed was found.
    queue: Vec<Press>,
    _tick: Option<Task<()>>,
    detail: Option<Arc<Detail>>,
    reading: Option<Task<()>>,
    /// What each version cost at the start of Market's range, by name and variant.
    then: HashMap<String, f64>,
    asking: Option<Task<()>>,
    /// Which of a unique's variants, and which of its Foulborn kinds.
    variant: Option<String>,
    /// The version whose row is under the pointer: its tooltip shows until it leaves.
    over: Option<String>,
    foul: Option<Option<String>>,
    /// A card's table rows opened to their tiers, and its tables unfolded.
    ladders: HashSet<(usize, usize)>,
    unfolded: HashSet<usize>,
    /// A gem's tooltip drawn in the side.
    tip: Option<Gem>,
    /// Any other item's.
    placed: Option<side::InPlace>,
    root: FocusHandle,
    list: ScrollHandle,
    cog_list: ScrollHandle,
    side: ScrollHandle,
    /// The picked row is to be in sight.
    moved: bool,
    /// The keyboard is to go back to the box.
    refocus: bool,
    /// A key that acts once, till it's let go.
    held: Option<String>,
    tail: Tail,
    opens: usize,
    checking: Option<Task<()>>,
    ran_again: Option<Instant>,
    kept: Kept,
    screen: Size<Pixels>,
    drawn: Rc<Cell<Bounds<Pixels>>>,
    drag: Option<view::Drag>,
    _heard: [Subscription; 2],
}
impl EventEmitter<Event> for SearchBox {}

impl SearchBox {
    pub fn new(w: &mut Window, cx: &mut Context<Self>) -> SearchBox {
        let field = cx.new(|cx| Field::new("", w, cx));
        let popups = cx.new(|_| Popups::alone());
        let _heard = [
            cx.subscribe(&field, |b, f, e: &FieldEvent, cx| if let FieldEvent::Changed = e {
                b.own = f.read(cx).text().to_string();
                (b.tail, b.cog) = (Tail::Gone, false);
                b.find(cx);
            }),
            cx.subscribe(&popups, |_, _, d: &Did, cx| cx.emit(Event::Say(d.0.clone(), d.1.clone()))),
        ];
        SearchBox {
            given: None, model: Model::default(), field, popups, up: false, by: By::Click, own: String::new(), corrupted: Corrupted::Any, cog: false, finding: None, again: false, queue: vec![], _tick: None,
            detail: None, reading: None, then: HashMap::new(), asking: None, variant: None, over: None, foul: None, ladders: HashSet::new(), unfolded: HashSet::new(), tip: None, placed: None, root: cx.focus_handle(), list: ScrollHandle::new(), cog_list: ScrollHandle::new(), side: ScrollHandle::new(), moved: false, refocus: false,
            held: None, tail: Tail::Gone, opens: woke_base::time::now_ms() as usize % 8, checking: None, ran_again: None, kept: view::kept(&Value::Null), screen: size(px(0.), px(0.)), drawn: Rc::default(), drag: None, _heard,
        }
    }

    // ---- told by the app ----

    /// What it searches from now on. Any time: it's kept for the next opening too.
    pub fn give(&mut self, g: Arc<Given>, cx: &mut Context<Self>) {
        let entry = g.entry();
        self.model.poe2 = g.poe2();
        self.model.set_picks(entry["groups"].clone());
        if self.drag.is_none() { self.kept = view::kept(entry) }
        let other = self.given.as_ref().is_some_and(|o| !Arc::ptr_eq(o.data(), g.data()));
        self.given = Some(g);
        self.placed = None;
        if other { (self.detail, self.tip) = (None, None); self.model.start() }
        if self.up { self.read(true, cx); self.find(cx) }
        cx.notify();
    }
    /// The game changed or the data is let go: there is nothing to search till the next `give`.
    pub fn take_away(&mut self, cx: &mut Context<Self>) {
        self.shut(false, cx);
        (self.given, self.detail, self.tip, self.placed, self.finding, self.reading) = (None, None, None, None, None, None);
        self.model = Model::default();
    }
    pub fn is_up(&self) -> bool { self.up }
    /// Has what it needs to be opened.
    pub fn ready(&self) -> bool { self.given.is_some() }
    /// On the screen as last drawn, in its pixels, and where its open menu is.
    pub fn place(&self, cx: &App) -> (Bounds<Pixels>, Option<Bounds<Pixels>>) { (self.drawn.get(), self.popups.read(cx).place()) }

    /// As if nothing was typed yet, on `text`.
    pub fn open(&mut self, text: &str, by: By, w: &mut Window, cx: &mut Context<Self>) {
        (self.up, self.by, self.cog, self.corrupted) = (true, by, false, Corrupted::Any);
        self.tail = if by == By::Key { Tail::Fresh } else { Tail::Gone };
        // Letters typed over the game are the player's own; an example isn't.
        self.own = if by == By::Letters { text.into() } else { String::new() };
        self.held = None;
        self.queue.clear();
        self.opens += 1;
        self.model.start();
        self.picked(cx);
        self.list.set_offset(Default::default());
        let words = woke_search::answers::small::placeholder(self.model.poe2, self.opens);
        self.field.update(cx, |f, cx| {
            f.set_placeholder(words);
            f.set(text.to_string(), cx);
            if by != By::Letters { f.select_all_text(cx) }
        });
        w.focus(&self.field.read(cx).focus_handle(cx), cx);
        self._tick = Some(cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(AGAIN).await;
            if this.update(cx, |b, cx| b.find(cx)).is_err() { return }
        }));
        self.find(cx);
        cx.notify();
    }
    /// The box you type in.
    pub fn typing(&self, cx: &App) -> FocusHandle { self.field.read(cx).focus_handle(cx) }
    /// The overlay got the keyboard while it was up.
    pub fn focus(&self, w: &mut Window, cx: &mut Context<Self>) { w.focus(&self.field.read(cx).focus_handle(cx), cx) }
    /// Letters that came while the box was still taking the keyboard.
    pub fn more(&mut self, letters: &str, cx: &mut Context<Self>) {
        let text = format!("{}{letters}", self.field.read(cx).text());
        self.own = text.clone();
        self.field.update(cx, |f, cx| f.set(text, cx));
        self.find(cx);
    }
    pub fn shut(&mut self, game: bool, cx: &mut Context<Self>) {
        if !std::mem::replace(&mut self.up, false) { return }
        // What was looked at last, and what was searched for.
        if self.searches() && let Some(e) = self.model.entry().cloned() { self.remember(&e, cx) }
        let own = std::mem::take(&mut self.own);
        if self.lines().typed(&own) { self.edit(move |l| { l.typed(&own); }, cx) }
        self.popups.update(cx, |p, cx| if p.any() { p.close(cx) });
        (self._tick, self.checking, self.drag, self.tail) = (None, None, None, Tail::Gone);
        self.queue.clear();
        cx.emit(Event::Shut { game });
        cx.notify();
    }
    /// Esc: out of a menu, out of the cog's list, or out.
    pub fn back_out(&mut self, cx: &mut Context<Self>) {
        if self.popups.read(cx).any() { return self.popups.update(cx, |p, cx| p.close(cx)) }
        if self.cog { return self.set_cog(false, cx) }
        self.shut(true, cx)
    }

    /// What was typed is found and its side is read.
    pub fn at_rest(&self, cx: &App) -> bool { self.finding.is_none() && !self.waits(cx) && self.model.entry().is_none_or(|e| self.detail.as_ref().is_some_and(|d| d.id == e.id)) }
    pub fn picked_name(&self) -> String { self.model.entry().map_or(String::new(), |e| e.name.clone()) }

    // ---- searching ----

    fn searches(&self) -> bool { self.model.typed().is_some_and(is_search) }
    /// What is listed isn't yet what the box says.
    fn waits(&self, cx: &App) -> bool { (self.finding.is_some() || self.given.is_none()) && self.model.typed() != Some(self.field.read(cx).text()) }
    fn find(&mut self, cx: &mut Context<Self>) {
        if self.finding.is_some() { self.again = true; return }
        let Some(g) = self.given.clone().filter(|_| self.up) else { return };
        let (typed, corrupted) = (self.field.read(cx).text().to_string(), self.corrupted);
        let text = typed.clone();
        let found = cx.background_executor().spawn(async move {
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let all = g.find(&text, corrupted);
                // A gem's row and side have its tooltip in them.
                if g.poe2() && all.iter().flat_map(|s| &s.entries).any(|e| matches!(&e.what, What::Card(c) if c.sections.iter().any(|s| s.tip.is_some()))) { woke_panel::item_tip::warm(true) }
                all
            })).ok()
        });
        self.finding = Some(cx.spawn(async move |this, cx| {
            let found = found.await;
            let _ = this.update(cx, |b, cx| b.found(typed, corrupted, found, cx));
        }));
    }
    /// None: the search failed; the list there is stays.
    fn found(&mut self, typed: String, corrupted: Corrupted, all: Option<Vec<Section>>, cx: &mut Context<Self>) {
        self.finding = None;
        let now = self.field.read(cx).text() == typed && corrupted == self.corrupted;
        let again = std::mem::take(&mut self.again) || !now;
        if !self.up { self.queue.clear(); return }
        let waits = all.iter().flatten().flat_map(|s| &s.entries).any(|e| matches!(&e.what, What::Card(c) if c.group == woke_search::answers::EXCHANGE));
        if let Some(all) = all {
            let new = self.model.typed() != Some(&typed);
            // A row to jump to is for the words in the box now.
            let want = if now { None } else { self.model.want.take() };
            self.model.found(&typed, all);
            if want.is_some() { self.model.want = want }
            if new { self.list.set_offset(Default::default()) }
        }
        if waits && matches!(self.given.as_ref().map(|g| &g.exchange), Some(woke_search::Reading::Waiting)) { cx.emit(Event::Exchange) }
        self.picked(cx);
        if again { self.find(cx) }
        if self.waits(cx) { return }
        for p in std::mem::take(&mut self.queue) { if self.up { self.press(p, cx) } }
        cx.notify();
    }
    /// Puts words in the box as a click on something does. `want`: the row to end on.
    fn type_in(&mut self, text: &str, want: Option<Want>, cx: &mut Context<Self>) {
        (self.cog, self.refocus) = (false, true);
        if self.field.read(cx).text() == text && !self.waits(cx) {
            if let Some(w) = want { self.model.jump(&w); self.moved = true; self.picked(cx) }
            return cx.notify()
        }
        self.model.want = want;
        self.own.clear();
        self.field.update(cx, |f, cx| f.set(text.to_string(), cx));
        self.find(cx);
        cx.notify();
    }
    /// A card's number box: that card stays picked, and the keyboard where it is.
    fn number(&mut self, text: &str, cx: &mut Context<Self>) {
        if self.field.read(cx).text() == text { return }
        let want = self.model.entry().map(|e| Want::Id(e.id.clone()));
        let was = self.refocus;
        self.type_in(text, want, cx);
        self.refocus = was;
    }
    fn set_cog(&mut self, on: bool, cx: &mut Context<Self>) { (self.cog, self.refocus) = (on, true); cx.notify() }

    // ---- the picked row ----

    /// After anything that may have changed which row is picked.
    fn picked(&mut self, cx: &mut Context<Self>) { self.read(false, cx); cx.notify() }
    /// What the side says of it. `anew`: the prices may be others.
    fn read(&mut self, anew: bool, cx: &mut Context<Self>) {
        let e = self.model.entry().cloned();
        let same = self.detail.as_ref().map(|d| &d.id) == e.as_ref().map(|e| &e.id);
        if !same {
            (self.detail, self.reading, self.variant, self.over, self.foul) = (None, None, None, None, None);
            self.ladders.clear();
            self.unfolded.clear();
            self.side.set_offset(Default::default());
        } else if !anew { return }
        let (Some(e), Some(g)) = (e, self.given.clone()) else { return };
        self.read_range(&e, &g, cx);
        let corrupted = self.corrupted;
        // The tooltips' files are read once, on the first row.
        if woke_panel::item_tip::is_prepared(g.data()) { self.detail = Some(Arc::new(Detail::of(&g, &e, corrupted))); return }
        let made = cx.background_executor().spawn(async move { Arc::new(Detail::of(&g, &e, corrupted)) });
        self.reading = Some(cx.spawn(async move |this, cx| {
            let made = made.await;
            let _ = this.update(cx, |b, cx| if b.model.entry().is_some_and(|e| e.id == made.id) { b.detail = Some(made); cx.notify() });
        }));
    }
    /// The picked row's prices as this PC saved them, back to the start of Market's range.
    fn read_range(&mut self, e: &Entry, g: &Arc<Given>, cx: &mut Context<Self>) {
        self.asking = None;
        let (Some(range), Some(saved), What::Price(p)) = (g.range(), g.saved.clone(), &e.what) else { return self.then.clear() };
        let ask = serde_json::json!({ "league": g.league, "type": &*p.kind, "span": range.ms, "names": [&*p.name] });
        let read = cx.background_executor().spawn(async move {
            let got = saved(ask)?;
            Some(got["rows"].as_object()?.iter().filter_map(|(k, line)| Some((k.clone(), line.get(0)?.as_f64().filter(|v| *v > 0.)?))).collect::<HashMap<_, _>>())
        });
        self.asking = Some(cx.spawn(async move |this, cx| {
            let then = read.await.unwrap_or_default();
            let _ = this.update(cx, |b, cx| { b.then = then; cx.notify() });
        }));
    }
    /// A click on a row.
    fn pick(&mut self, id: &str, cx: &mut Context<Self>) { self.model.pick(id); self.picked(cx) }
    /// A click on a row that runs at once, or the second one on any other.
    fn click(&mut self, id: &str, twice: bool, cx: &mut Context<Self>) {
        const ONE: Duration = Duration::from_millis(600);
        // The second click lands on whatever row came in its place.
        if self.ran_again.is_some_and(|t| t.elapsed() < ONE) && twice { return }
        self.pick(id, cx);
        let past = self.model.entry().is_some_and(|e| matches!(&e.what, What::Do(d) if matches!(d.act, woke_search::found::Act::Again(_))));
        let at_once = past || !matches!(self.model.picked(), Some(Line::Entry(_)));
        if at_once { self.ran_again = Some(Instant::now()) }
        if at_once || twice { self.run(cx) }
    }
    fn does(&mut self, does: &Does, cx: &mut Context<Self>) { self.refocus = true; self.act(does, cx) }
}
