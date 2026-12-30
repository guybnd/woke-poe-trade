//! The icons over the game: what they hold and hear. Nothing here decides: see `Core`. How they are drawn is in `view/drawn.rs`,
//! what a card is drawn with in `view/ink.rs`.
use super::look::{Choice, Group, Led, Look, Tone};
use super::row::{self, For, Row};
use super::shelf::{self, Side};
use super::notes::{Back, Note, Own, Place};
use super::{Core, Id, PlayEvent, PopSize, Spot};
use crate::{DIM, FAINT, PANEL, SLOT_LINE, Shared, caps, carved, glyph, tool_icon};
use gpui::*;
use gpui::prelude::FluentBuilder as _;
use serde_json::Value;
use futures::StreamExt as _;
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::Duration;
use woke_settings::Game;
use woke_ui::art::{self, Set};
use woke_ui::parts::{On, moves};
use woke_ui::parts::popup::{Did, Popups};
use woke_ui::text_input::{Field, FieldEvent};
use woke_ui::look::tall;
use woke_ui::places::Placed as _;
use woke_ui::theme::*;
use woke_ui::widgets::{Act, plate, tip, tip_acts, whole};
use keys::GripMenu;
pub use ink::{Ink, Lies, Words};
use drawn::*;

/// A part of the overlay the mouse matters in, in the screen's own pixels from the overlay's top left.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct HitArea { pub id: u32, pub rect: Bounds<DevicePixels>, /** Clicks on it are ours; else the game's, and we only hear of them. */ pub takes: bool }

const SLOT: f32 = 32.;
const GAP: f32 = 6.;
const DRAG_FROM: f32 = 4.;
/// Card and shelf stay this far from the screen's edge.
const EDGE: f32 = 4.;

fn clock() -> f64 { woke_base::time::now_ms() as f64 }

mod drawn;
mod ink;
mod hovered;
mod keys;
mod marks;
/// The interface with its art. Its folder is one for the whole process, so every test here says the same one.
#[cfg(test)]
fn dressed(cx: &mut App) { woke_ui::init(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../out/assets"), cx) }
mod pinned;
mod popped;
mod sheets;
use popped::Float;
mod typing;

enum Drag { /** An icon, to another place in the row. */ Icon { id: Id, from: Point<Pixels>, moving: bool }, Row { grab: Point<Pixels>, from: Point<Pixels>, moving: bool }, Pin { id: Id, grab: Point<Pixels>, live: Option<super::pins::Spot> }, Fade(Id), /** By its top centre. */ Float { of: Float, grab: Point<Pixels>, from: Point<Pixels>, live: Option<(f32, f32)> }, /** The summary's corner. */ Corner { id: Id, had: Option<PopSize>, was: Size<Pixels>, from: Point<Pixels>, live: Option<PopSize> } }

/// A wheel's notch, where Windows scrolls one line for it.
const NOTCH: f32 = 16.;

pub struct Play {
    core: Core,
    /// For pictures and tests: the time stands still.
    pub still: Option<f64>,
    row: Rc<Cell<Bounds<Pixels>>>,
    /// The width the row is centred for.
    middle: f32,
    /// The row was just drawn before its place was known.
    unseen: bool,
    /// How much bigger than usual all of this is drawn (Settings, Look).
    zoom: f32,
    icons: Rc<RefCell<HashMap<Id, Bounds<Pixels>>>>,
    cards: Rc<RefCell<HashMap<Id, Bounds<Pixels>>>>,
    shelf: Rc<Cell<Bounds<Pixels>>>,
    shift: f32,
    areas: Rc<RefCell<Vec<HitArea>>>,
    /// Kept only for a test, which clicks by them; and what was told of it.
    words: Option<Words>,
    told: String,
    sent: Vec<HitArea>,
    drag: Option<Drag>,
    /// The press that opened the overlay is still down.
    opened: bool,
    grip_menu: Option<GripMenu>,
    /// What the row's gear or plus opened.
    sheet: Option<sheets::Sheet>,
    /// What the notes were placed by: where it was a frame before.
    noted: Vec<Bounds<Pixels>>,
    /// What is drawn over the windows, in the window's own pixels: of this frame, and as last told.
    lifted: Rc<RefCell<Vec<Bounds<Pixels>>>>,
    front: Vec<Bounds<Pixels>>,
    /// The mouse was on the overlay's window, or what lies over it is another one's: a page's.
    hovered: bool,
    /// The open cards and menus, and where in the row their icons were a frame before.
    hung: Vec<(Id, Option<Bounds<Pixels>>)>,
    /// Where each pin was laid out, and its slider.
    pins: Rc<RefCell<HashMap<Id, Bounds<Pixels>>>>,
    range: Rc<Cell<Bounds<Pixels>>>,
    /// Where the summary and the bars were laid out; where one was just dragged to, until its tool says so too: that
    /// is what it said before; and that the press now ending was such a drag.
    floats: Rc<RefCell<HashMap<Float, Bounds<Pixels>>>>,
    carried: HashMap<Float, (Option<(f32, f32)>, (f32, f32))>,
    /// The summary's size, the same way.
    resized: Option<(Id, Option<PopSize>, PopSize)>,
    was_drag: bool,
    /// Pinned from a row low on the screen: it stands above this, once its height is known.
    above: Option<(Id, Pixels)>,
    /// The box on a card that has the keyboard.
    typing: Option<typing::Typing>,
    /// One that lost it, until its page has heard.
    dropped: Option<(Id, u32)>,
    /// The part of a card the mouse is on, once its page is to know.
    under: Option<hovered::Under>,
    /// The tooltip the page shows for it, which Alt keeps.
    tip: Option<hovered::Tip>,
    /// Where a card was last pressed: a menu that opens comes up there.
    press_at: Point<Pixels>,
    /// The menus of cards drawn here; the card last pressed, and whether to open one; and
    /// the Undo of what they did, by number.
    popups: Entity<Popups>,
    pressed: Option<(Id, bool)>,
    menu_of: Option<Id>,
    /// The core knows of the open one: before that it isn't one that was shut.
    menu_known: bool,
    undos: Vec<(u32, On<()>)>,
    window: Option<AnyWindowHandle>,
    /// Told to the page: Alt is down over a tooltip.
    alt: bool,
    /// Where the mouse went on the cards meanwhile: off them, or on this part.
    along: Option<hovered::Along>,
    waiting: Option<Option<(Id, u32, Point<Pixels>)>>,
    /// The wheel's turn that is no whole notch yet, when it last turned, and when it last did something.
    spin: (f32, f64, f64),
    /// How far each card is scrolled, by its area.
    scrolls: RefCell<HashMap<u32, ScrollHandle>>,
    timer: Option<(f64, Task<()>)>,
    /// The page's clock, run from here while the game is there.
    beat: Option<(f64, Task<()>)>,
    page: Value,
    /// How often it was drawn, for measuring.
    pub drawn: Rc<Cell<u64>>,
}
impl EventEmitter<PlayEvent> for Play {}

impl Play {
    /// `offset`: this PC's minutes from UTC.
    pub fn new(settings: Shared, offset: f64, cx: &mut Context<Self>) -> Play {
        let popups = cx.new(|_| Popups::alone());
        cx.observe(&popups, |this, popups, cx| this.menu_told(&popups, cx)).detach();
        cx.subscribe(&popups, |this, _, did: &Did, cx| this.menu_did(did, cx)).detach();
        let mut p = Play {
            core: Core::new(settings, clock(), offset), still: None, row: Rc::default(), middle: 0., unseen: false, zoom: 1., icons: Rc::default(), cards: Rc::default(), shelf: Rc::default(), shift: 0.,
            areas: Rc::default(), words: None, told: String::new(), sent: vec![], drag: None, opened: false, grip_menu: None, sheet: None, noted: vec![], lifted: Rc::default(), front: vec![], hovered: false, hung: vec![], pins: Rc::default(), floats: Rc::default(), carried: HashMap::new(), resized: None, was_drag: false, range: Rc::default(), above: None, typing: None, dropped: None, under: None, along: None, tip: None, press_at: Point::default(), popups: popups.clone(), pressed: None, menu_of: None, menu_known: false, undos: vec![], window: None, alt: false, waiting: None, spin: (0., 0., 0.), scrolls: RefCell::default(), timer: None, beat: None, page: Value::Null, drawn: Rc::default(),
        };
        p.arm(cx);
        p
    }
    pub fn core(&self) -> &Core { &self.core }
    /// Where this icon is on the window, while it's there.
    pub fn icon_at(&self, id: Id) -> Option<Bounds<Pixels>> { self.icons.borrow().get(id).copied().filter(|b| b.size.width > px(0.) && self.core.world.seen.contains(id)) }
    /// The icon of a feature, from its own crate. `make`: for each game anew; none for a game without it.
    /// It's asked again whenever the feature's state is another. Its name is one of `row::ORDER`.
    /// Its number, for `also`.
    pub fn add<F: woke_feature::Feature>(&mut self, of: &woke_feature::Handle<F>, make: impl Fn(woke_feature::Handle<F>, Game) -> Option<Box<dyn super::Tool>> + 'static, cx: &mut Context<Self>) -> usize {
        let made = of.clone();
        let n = self.with(cx, |c| c.add(Box::new(move |game| make(made.clone(), game))));
        self.also(n, of, cx);
        n
    }
    /// That icon shows something of this feature too.
    pub fn also<F: woke_feature::Feature>(&mut self, n: usize, of: &woke_feature::Handle<F>, cx: &mut Context<Self>) {
        let mut rings = of.watch();
        cx.spawn(async move |this, cx| while rings.next().await.is_some() { if this.update(cx, |p, cx| p.heard(n, cx)).is_err() { break } }).detach();
    }
    /// A feature has something new. It says so too when it lets go of what nobody looks at: with only the icons there,
    /// and all of them as they were, nothing is drawn for that.
    fn heard(&mut self, n: usize, cx: &mut Context<Self>) {
        let was = self.core.only_icons();
        self.run(cx, |c| c.changed(n));
        if was.is_none() || was != self.core.only_icons() { cx.notify() }
    }
    /// From now on `PlayEvent::Where` says where everything is.
    pub fn tell_where(&mut self) { self.words = Some(Words::default()) }

    /// The one way to change anything: what comes of it goes to the app, and the clock is set again.
    pub fn with<R>(&mut self, cx: &mut Context<Self>, f: impl FnOnce(&mut Core) -> R) -> R {
        let r = self.run(cx, f);
        cx.notify();
        r
    }
    fn run<R>(&mut self, cx: &mut Context<Self>, f: impl FnOnce(&mut Core) -> R) -> R {
        self.core.world.now = self.still.unwrap_or_else(clock);
        let r = f(&mut self.core);
        self.off_card();
        // Shut by a press beside it, Escape, its card gone, or the mouse away from it.
        if self.menu_known && !self.core.own_menu() { self.menu_known = false; self.popups.update(cx, |p, cx| p.close(cx)) }
        if let Some(n) = self.core.menu_undone.take() && let Some(i) = self.undos.iter().position(|u| u.0 == n) && let Some(w) = self.window {
            let undo = self.undos.remove(i).1;
            cx.defer(move |cx| { let _ = w.update(cx, |_, w, cx| undo((), w, cx)); });
        }
        self.core.see();
        for (id, text, says) in self.core.copies() { self.core.say_note(if woke_ui::copy(text, cx) { says } else { woke_ui::NOT_COPIED.into() }, super::notes::STAYS, super::notes::Place::Icon(id), None) }
        for e in self.core.said() { cx.emit(e) }
        // Nothing of ours is laid out while it isn't seen, so nothing would say the areas are gone.
        if !self.core.wanted() && !self.sent.is_empty() { self.sent.clear(); cx.emit(PlayEvent::Areas(vec![])) }
        self.arm(cx);
        r
    }
    fn arm(&mut self, cx: &mut Context<Self>) {
        // With the game closed too: a session ends then, and a live search goes on.
        let beat = self.core.page_clock.filter(|_| self.still.is_none());
        if self.beat.as_ref().map(|b| b.0) != beat {
            // Draws nothing: what changed comes back from the page.
            self.beat = beat.map(|ms| (ms, cx.spawn(async move |this, cx| loop {
                cx.background_executor().timer(Duration::from_millis(ms as u64)).await;
                if this.update(cx, |_, cx| cx.emit(PlayEvent::Page(serde_json::json!({ "do": "tick" })))).is_err() { return }
            })));
        }
        let next = self.core.next().filter(|_| self.still.is_none());
        if self.timer.as_ref().map(|t| t.0) == next { return }
        self.timer = next.map(|at| (at, cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_millis((at - clock()).max(1.).ceil() as u64)).await;
            let _ = this.update(cx, |this, cx| { this.timer = None; this.with(cx, |c| { let now = c.world.now; c.tick(now) }) });
        })));
    }

    /// One of `popups` opened, moved or shut.
    fn menu_told(&mut self, popups: &Entity<Popups>, cx: &mut Context<Self>) {
        match (popups.read(cx).any(), self.pressed.take()) {
            (true, Some((id, right))) => {
                let at = self.press_at;
                if right { popups.update(cx, |p, _| p.put(at)) }
                self.with(cx, |c| c.own_menu_up(id));
                self.menu_known = true;
            }
            (false, _) if self.core.own_menu() => {
                self.menu_known = false;
                self.with(cx, Core::shut_item_menu);
            }
            _ => cx.notify(),
        }
    }
    /// What one of its lines did, by the icon, with its Undo.
    fn menu_did(&mut self, did: &Did, cx: &mut Context<Self>) {
        let Some(id) = self.menu_of else { return };
        let undo = did.1.clone().map(|undo| {
            let n = self.undos.last().map_or(1, |u| u.0 + 1);
            self.undos.push((n, undo));
            if self.undos.len() > 5 { self.undos.remove(0); }
            Back::Menu(n)
        });
        let text = did.0.to_string();
        self.with(cx, |c| { c.tool_note(id, text, undo); c.look_again() });
    }

    // ---- for the app ----

    /// The game's window is there; the overlay has the keyboard; something covers everything (the settings).
    pub fn state(&mut self, found: bool, active: bool, blocked: bool, cx: &mut Context<Self>) {
        if (self.core.found, self.core.active, self.core.blocked) == (found, active, blocked) { return }
        if !active { self.let_go(cx); (self.drag, self.grip_menu, self.sheet, self.opened, self.above, self.core.sorting) = (None, None, None, false, None, None) }
        self.with(cx, |c| c.state(found, active, blocked));
    }
    /// New lines of the game's log. Those that name no zone cost nothing.
    pub fn log(&mut self, lines: &[String], cx: &mut Context<Self>) {
        if lines.iter().any(|l| super::zone::read(l, self.core.world.poe2()).is_some_and(|s| matches!(s, super::zone::Said::Area { .. } | super::zone::Said::Zone(_)))) { self.with(cx, |c| c.log(lines, true)) }
    }
    /// Where you are when this starts mid-area: the log's last lines, from before.
    pub fn read_back(&mut self, lines: &[String], cx: &mut Context<Self>) {
        let last = lines.iter().rposition(|l| matches!(super::zone::read(l, self.core.world.poe2()), Some(super::zone::Said::Area { .. })));
        if let Some(last) = last { self.with(cx, |c| c.log(&lines[last..], false)) }
    }
    pub fn game(&mut self, game: Game, cx: &mut Context<Self>) { self.page = Value::Null; self.with(cx, |c| c.game(game)) }
    /// The settings changed elsewhere.
    pub fn settings(&mut self, cx: &mut Context<Self>) { self.with(cx, Core::look_again) }
    /// The league played in.
    pub fn league(&mut self, league: &str, cx: &mut Context<Self>) { if self.core.world.league != league { self.with(cx, |c| { c.world.league = league.into(); c.look_again() }) } }
    pub fn tell(&mut self, id: Id, what: &str, value: &Value, cx: &mut Context<Self>) { self.with(cx, |c| c.tell(id, what, value)) }
    pub fn from_page(&mut self, icons: Value, cx: &mut Context<Self>) {
        if icons == self.page { return }
        let held = self.core.tip_held();
        self.with(cx, |c| c.from_page(&icons));
        self.page = icons;
        self.see_tip(cx);
        if held && !self.core.tip_held() { self.tip_let_go(cx) }
    }
    /// What is on screen while you play, for the log.
    pub fn names(&self) -> String { self.core.names() }
    /// The pins, as `PlayEvent::Pins` last gave them.
    pub fn stored_pins(&mut self, raw: Option<&str>, cx: &mut Context<Self>) { self.with(cx, |c| c.stored_pins(raw)) }
    /// How big the pinned cards are, in percent.
    pub fn pin_scale(&mut self, to: f32, cx: &mut Context<Self>) { if self.core.pin_scale != to { self.with(cx, |c| c.pin_scale = to); cx.notify() } }
    /// The page's notes: see `Core::page_notes`.
    pub fn page_notes(&mut self, v: &Value, cx: &mut Context<Self>) { self.with(cx, |c| c.page_notes(v)) }
    /// One of the app's own, for this long.
    pub fn say_left(&mut self, text: String, stays: Duration, since: std::time::Instant, own: Option<Own>, cx: &mut Context<Self>) -> bool { self.with(cx, |c| c.say_left(text, stays.as_secs_f64() * 1000., since, own)) }
    pub fn say_note(&mut self, text: String, stays: Duration, place: Place, own: Option<Own>, cx: &mut Context<Self>) { self.with(cx, |c| c.say_note(text, stays.as_secs_f64() * 1000., place, own)) }
    pub fn end_foot(&mut self, cx: &mut Context<Self>) { self.with(cx, Core::end_foot) }
    pub fn end_beside(&mut self, cx: &mut Context<Self>) { self.with(cx, Core::end_beside) }
    /// `MouseOver`: the areas the mouse is in while the game has the keyboard.
    pub fn mouse_over(&mut self, ids: &[u32], cx: &mut Context<Self>) {
        if self.core.active { return }
        let over: HashSet<Spot> = ids.iter().filter_map(|n| Spot::of(*n)).collect();
        if over != self.core.over { self.with(cx, |c| c.mouse(over)); }
    }
    /// `Pressed`: a press on an area that left it to the game.
    pub fn pressed(&mut self, id: u32, right: bool, cx: &mut Context<Self>) {
        if let Some(Spot::Icon(id)) = Spot::of(id) { self.with(cx, |c| if right { c.right(id) } else { c.press(id, false); }) }
    }

    // ---- the mouse on our own window ----

    fn hover(&mut self, s: Spot, on: bool, cx: &mut Context<Self>) {
        // Its window is about to be opened: what that needs can be made ready.
        if on && matches!(s, Spot::Icon("loot-filter")) { cx.emit(PlayEvent::Filter("near".into(), String::new())) }
        // While you play the game side says where the mouse is: a window that gave it back hears no leaving.
        if self.core.active && self.core.is_over(s) != on { self.with(cx, |c| c.mouse_on(s, on)); }
    }
    fn down(&mut self, id: Id, cx: &mut Context<Self>) {
        // A new press: the one that opened the overlay may have come up where we didn't hear it.
        self.opened = !self.core.active && self.with(cx, |c| c.press(id, true));
    }
    fn up(&mut self, id: Id, cx: &mut Context<Self>) {
        if std::mem::take(&mut self.opened) || !self.core.active || std::mem::take(&mut self.was_drag) { return }
        self.with(cx, |c| c.click(id));
    }
    /// The wheel over an icon, its steps or its choices: a step a notch. A touchpad's small
    /// turns add up to one first, and there is one step at most every 120 ms (dock/wheel.ts).
    fn wheel(&mut self, id: Id, act: &str, e: &ScrollEvent, cx: &mut Context<Self>) {
        let now = self.still.unwrap_or_else(clock);
        let (sum, heard, stepped) = self.spin;
        let sum = if now - heard > 400. { 0. } else { sum } + f32::from(e.delta.pixel_delta(px(NOTCH)).y);
        if sum.abs() < NOTCH || now - stepped < 120. { self.spin = (sum, now, stepped); return }
        self.spin = (0., now, now);
        self.with(cx, |c| c.act(id, act, if sum < 0. { "1" } else { "-1" }));
    }
    fn drag_to(&mut self, at: Point<Pixels>, screen: Size<Pixels>, cx: &mut Context<Self>) {
        if matches!(self.drag, Some(Drag::Float { .. })) { return self.drag_float(at, screen, cx) }
        if matches!(self.drag, Some(Drag::Corner { .. })) { return self.drag_corner(at, cx) }
        if matches!(self.drag, Some(Drag::Icon { .. })) { return self.drag_icon(at, cx) }
        if !matches!(self.drag, Some(Drag::Row { .. })) { return self.drag_pin(at, screen, cx) }
        let Some(Drag::Row { grab, from, moving }) = &mut self.drag else { return };
        if !*moving && f32::from(at.x - from.x).hypot(f32::from(at.y - from.y)) < DRAG_FROM { return }
        *moving = true;
        let to = at - *grab;
        row::set_place(&mut self.core.world.settings.borrow_mut(), f64::from(to.x / screen.width) * 100., f64::from(to.y / screen.height) * 100.);
        cx.notify();
    }
    /// The dragged icon goes to the other side of each one whose middle the mouse passes.
    fn drag_icon(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(Drag::Icon { id, from, moving }) = &mut self.drag else { return };
        if !*moving && f32::from(at.x - from.x).hypot(f32::from(at.y - from.y)) < DRAG_FROM { return }
        let (id, first) = (*id, !std::mem::replace(moving, true));
        if first { self.was_drag = true; self.with(cx, |c| { c.close(); c.sorting = Some(id) }) }
        let vertical = Row::of(&self.core.world.settings.borrow()).place().vertical;
        let along = |p: Point<Pixels>| if vertical { p.y } else { p.x };
        let ids: Vec<Id> = self.core.groups().iter().map(|g| g.host.id).collect();
        let Some(own) = ids.iter().position(|i| *i == id) else { return };
        let passed = {
            let icons = self.icons.borrow();
            let middle = |i: usize| icons.get(ids[i]).map(|b| along(b.center()));
            (own + 1..ids.len()).rev().find(|i| middle(*i).is_some_and(|m| along(at) > m)).map(|i| (ids[i], true))
                .or_else(|| (0..own).find(|i| middle(*i).is_some_and(|m| along(at) < m)).map(|i| (ids[i], false)))
        };
        if let Some((by, after)) = passed { self.with(cx, |c| { row::move_icon(&mut c.world.settings.borrow_mut(), id, by, after); c.look_again() }) }
    }
    /// Ctrl and the wheel over the row: the toolbar's sizes, a step a notch.
    fn resize_row(&mut self, up: bool, cx: &mut Context<Self>) {
        let next = woke_settings::dock::step_size(Some(Row::of(&self.core.world.settings.borrow()).size()), up);
        if next == Row::of(&self.core.world.settings.borrow()).size() { return }
        // Centred again, with the mouse on it too.
        self.middle = 0.;
        self.with(cx, |c| c.set_row(|s| row::set(s, "size", next.into())));
    }
    fn drop(&mut self, cx: &mut Context<Self>) {
        match self.drag.take() {
            Some(Drag::Row { moving: true, .. }) => self.with(cx, |c| c.world.say(PlayEvent::Changed)),
            // Its place was kept with every step.
            Some(Drag::Icon { moving: true, .. }) => self.with(cx, |c| { c.sorting = None; c.world.say(PlayEvent::Changed) }),
            Some(Drag::Float { of, live, .. }) => self.put_float(of, live, cx),
            Some(Drag::Corner { id, had, live, .. }) => self.put_corner(id, had, live, cx),
            Some(Drag::Pin { id, live, .. }) => self.with(cx, |c| { c.dragged = None; if let Some(to) = live { c.put_pin(id, to) } }),
            _ => {}
        }
    }

    /// The mouse went from the overlay straight onto a page: the toolkit tells no part of ours that it left.
    fn mouse_gone(&mut self, cx: &mut Context<Self>) {
        self.core.mouse_left();
        if self.core.active && self.drag.is_none() && !self.core.over.is_empty() { self.with(cx, |c| c.mouse(HashSet::new())); }
    }
    /// What is over the windows now.
    pub fn front(&self) -> &[Bounds<Pixels>] { &self.front }
    /// A press on such a page, which this window doesn't hear: no menu stays open.
    pub fn pressed_beside(&mut self, cx: &mut Context<Self>) {
        if self.grip_menu.take().is_some() | self.sheet.take().is_some() { cx.notify() }
        if self.core.item_menu.is_some() { self.with(cx, Core::shut_item_menu); }
    }
    /// After everything was laid out: areas that moved are told.
    fn laid_out(&mut self, screen: Size<Pixels>, cx: &mut Context<Self>) {
        let size = self.row.get().size;
        let wide = f32::from(size.width);
        self.settle(screen, cx);
        let mut again = false;
        if (!self.core.busy() || self.middle == 0.) && self.middle != wide { self.middle = wide; again = true }
        // Drawn unseen, before its place was known: a row back at its old width too.
        if std::mem::take(&mut self.unseen) && wide > 0. { again = true }
        let now = if self.core.wanted() { self.areas.borrow().clone() } else { vec![] };
        if now != self.sent && !again { self.sent = now.clone(); cx.emit(PlayEvent::Areas(now)) }
        if !again && self.front != *self.lifted.borrow() { self.front = self.lifted.borrow().clone(); cx.emit(PlayEvent::Front) }
        if let Some(w) = self.words.as_ref().filter(|_| !again) {
            let place = |r: &Bounds<DevicePixels>| [r.origin.x.0, r.origin.y.0, r.size.width.0, r.size.height.0];
            let now = serde_json::json!({
                "areas": self.areas.borrow().iter().filter_map(|a| Some((Spot::of(a.id)?.name(), place(&a.rect)))).collect::<Vec<_>>(),
                "words": w.0.borrow().iter().map(|(t, r)| (t.to_string(), place(r))).collect::<Vec<_>>(),
            }).to_string();
            if now != self.told { self.told = now.clone(); cx.emit(PlayEvent::Where(now)) }
        }
        if self.noted != self.beside_notes() { again = true }
        // A card hangs by where its icon was a frame ago.
        if self.hung.iter().any(|(id, was)| self.in_row(*id).is_some_and(|b| was.is_none_or(|w| w != b))) { again = true }
        if again { cx.notify() }
    }
    /// The row and the icons that the notes on screen stand by.
    fn beside_notes(&self) -> Vec<Bounds<Pixels>> {
        let icons = self.icons.borrow();
        let mut at: Vec<_> = self.core.notes.shown().filter_map(|n| if let Place::Icon(id) = n.place { icons.get(&id).copied() } else { None }).collect();
        if self.core.notes.shown().next().is_some() { at.push(self.row.get()) }
        at
    }

    // ---- drawing ----

    fn set(&self) -> Set { woke_ui::look::art(self.core.world.poe2()) }
    fn ink(&self, id: Id, z: f32, cx: &Context<Self>) -> Ink { Ink { words: self.words.clone(), z, id, lies: Lies::InCard, scroll: None, set: self.set(), poe2: self.core.world.poe2(), play: cx.entity().downgrade(), popups: self.popups.clone(), typing: self.typing.as_ref().filter(|t| t.id == id).map(|t| (t.u, t.field.clone())), box_of: self.typing.as_ref().filter(|t| t.id == id).and_then(|t| Some((t.own.as_ref()?.name.clone(), t.field.clone()))) } }

}

/// "fas fa-route" is the sign "fa-route".
fn sign(class: &str) -> &str { class.rsplit(' ').next().unwrap_or(class) }

/// How wide a card's frame is.
const THIN: f32 = 6.;
/// A pop-up in the game's thin bronze frame, on its floor.
fn window(set: Set) -> Div { div().relative().occlude().p(px(THIN)).text_size(px(13.)).text_color(FG).child(crate::sheet(set, THIN, 1.)) }
/// An icon's card or menu: the same frame on plain black, as today's.
fn card_window(set: Set) -> Div {
    div().relative().occlude().p(px(THIN)).text_size(px(13.)).text_color(FG).child(woke_ui::widgets::sheet(set, THIN, 1.))
}
/// How far something is, round its icon.
fn ring(share: f32) -> AnyElement {
    canvas(|_, _, _| (), move |b, _, w, _| {
        let (mid, r) = (b.center(), px(16.));
        let mut arc = |share: f32, colour: Rgba| {
            if share <= 0. { return }
            let steps = (share * 48.).ceil().max(1.) as usize;
            let mut path = PathBuilder::stroke(px(2.5));
            for i in 0..=steps {
                let a = share * std::f32::consts::TAU * i as f32 / steps as f32 - std::f32::consts::FRAC_PI_2;
                let p = point(mid.x + r * a.cos(), mid.y + r * a.sin());
                if i == 0 { path.move_to(p) } else { path.line_to(p) }
            }
            if let Ok(p) = path.build() { w.paint_path(p, colour) }
        };
        arc(1., LINE);
        arc(share.clamp(0., 1.), ACCENT);
    }).absolute().left(px(-2.)).top(px(-2.)).size(px(36.)).into_any_element()
}

#[cfg(test)]
mod tests;
