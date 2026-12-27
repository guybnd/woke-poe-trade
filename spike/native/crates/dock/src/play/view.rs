//! Draws the icons over the game. Nothing here decides: see `Core`.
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

/// A part of the overlay the mouse matters in, in the screen's own pixels from the overlay's top left.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct HitArea { pub id: u32, pub rect: Bounds<DevicePixels>, /** Clicks on it are ours; else the game's, and we only hear of them. */ pub takes: bool }

const SLOT: f32 = 32.;
const GAP: f32 = 6.;
const DRAG_FROM: f32 = 4.;
/// Card and shelf stay this far from the screen's edge.
const EDGE: f32 = 4.;

fn clock() -> f64 { woke_base::time::now_ms() as f64 }

/// What a picture of the page's is part of.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Lies { InCard, InTip, InMenu }
/// The words on the page's cards and where they are, for a test on a real screen.
#[derive(Clone, Default)]
pub struct Words(Rc<RefCell<Vec<(SharedString, Bounds<DevicePixels>)>>>);
impl Words {
    /// Hears where a card came to lie: its words at their own places in it.
    pub fn of(&self, texts: Vec<(SharedString, Bounds<Pixels>)>) -> impl IntoElement + use<> {
        let kept = self.0.clone();
        canvas(move |b, w, _| {
            let (z, seen) = (w.scale_factor(), w.content_mask().bounds);
            let real = |v: Pixels| DevicePixels((f32::from(v) * z).round() as i32);
            kept.borrow_mut().extend(texts.iter().filter_map(|(t, r)| {
                let r = Bounds::new(b.origin + r.origin, r.size);
                seen.contains(&r.center()).then(|| (t.clone(), bounds(point(real(r.left()), real(r.top())), size(real(r.size.width), real(r.size.height)))))
            }));
        }, |_, _, _, _| ()).absolute().inset_0()
    }
}
/// What a card is drawn with: a pinned one can be smaller.
pub struct Ink { pub words: Option<Words>, pub z: f32, pub id: Id, pub lies: Lies, scroll: Option<ScrollHandle>, pub poe2: bool, set: Set, play: WeakEntity<Play>, popups: Entity<Popups>, typing: Option<(u32, Entity<Field>)>, /** The one a tool's own card has open, by its name. */ box_of: Option<(SharedString, Entity<Field>)> }
impl Ink {
    /// The box typed in now, when it's this one.
    pub fn typing(&self, u: u32) -> Option<Entity<Field>> { self.typing.as_ref().filter(|t| t.0 == u).map(|t| t.1.clone()) }
    pub fn px(&self, v: f32) -> Pixels { px(v * self.z) }
    pub fn row(&self, gap: f32) -> Div { div().flex().items_center().gap(self.px(gap)) }
    pub fn col(&self, gap: f32) -> Div { div().flex().flex_col().gap(self.px(gap)) }
    pub fn sign(&self, name: &str, size: f32) -> Div { icon(glyph(name), self.px(size)) }
    pub fn chip(&self) -> Div {
        self.row(4.).flex_none().label(self.px(13.)).line_height(self.px(16.)).px(self.px(7.)).py(self.px(1.)).border_1().border_color(CHIP_LINE).rounded(px(2.)).bg(CHIP_GROUND).text_color(DIM).whitespace_nowrap()
    }
    pub fn keys(&self, keys: &str) -> Div { caps(keys, self.z).flex_none() }
    /// The game's own button, never narrower than its two ends.
    pub fn button(&self, id: impl Into<ElementId>, act: &str, arg: &str) -> Stateful<Div> {
        let (end, ink) = if self.set == Set::Poe2 { (20., c(0xe3cf9e)) } else { (16., c(0xf1c48c)) };
        self.does(self.row(6.).relative().flex_none().h(woke_ui::look::row_height() * self.z).min_w(self.px(end * 2.)).px(self.px(end + 4.)).label(self.px(13.)).spaced(0.04).text_color(ink).child(plate(self.set, end * self.z, false)), id, act, arg)
            .hover(|s| s.text_color(c(0xfff3d6)))
    }
    /// The wheel over it goes to the tool, down as "1", up as "-1".
    pub fn wheel(&self, d: Div, id: impl Into<ElementId>, act: &str) -> Stateful<Div> {
        let (play, tool, act) = (self.play.clone(), self.id, act.to_string());
        d.id(id).on_scroll(move |e, _, cx| {
            cx.stop_propagation();
            let _ = play.update(cx, |p, cx| p.wheel(tool, &act, e, cx));
        })
    }
    /// Where the menus of its items open: for `parts::item::names`.
    pub fn popups(&self) -> &Entity<Popups> { &self.popups }
    /// The "?" that keeps a longer explanation.
    pub fn help(&self, id: &'static str, text: &str) -> Stateful<Div> { help(id, text, self.set, self.z) }
    /// A small triangle, pointing up.
    pub fn point(&self, wide: f32) -> impl IntoElement + use<> {
        canvas(|_, _, _| (), |b, _, w, _| {
            let mut p = PathBuilder::fill();
            p.move_to(b.bottom_left());
            p.line_to(point(b.center().x, b.top()));
            p.line_to(b.bottom_right());
            p.close();
            if let Ok(p) = p.build() { w.paint_path(p, ACCENT) }
        }).w(self.px(wide)).h(self.px(wide / 2.))
    }
    /// The page hears when the mouse comes and goes, and shows its tooltip or a row's buttons.
    /// Without a number only the card needs to know: the part has the mouse to itself, so the card would think it left.
    pub fn over(&self, d: Stateful<Div>, n: Option<u32>) -> Stateful<Div> {
        if self.lies != Lies::InCard {
            let (Some(n), Lies::InTip) = (n, self.lies) else { return d };
            let (play, id) = (self.play.clone(), self.id);
            return d.on_hover(move |on, _, cx| { let on = *on; let _ = play.update(cx, |p, cx| p.over_word(id, n, on, cx)); });
        }
        let (play, moved, turned, id) = (self.play.clone(), self.play.clone(), self.play.clone(), self.id);
        let d = d.on_hover(move |on, w, cx| { let (on, at) = (*on, w.mouse_position()); let _ = play.update(cx, |p, cx| { p.on_card(id, at, cx); if let Some(n) = n { p.over_part(id, n, on, at, cx) } }); });
        if n.is_none() { return d }
        d.on_mouse_move(move |e, _, cx| { let _ = moved.update(cx, |p, cx| p.moved_over(e.position, cx)); })
            .on_scroll(move |e, _, cx| {
                let y = f32::from(e.delta.pixel_delta(px(16.)).y);
                if turned.update(cx, |p, cx| p.turned_level(y, cx)).unwrap_or(false) { cx.stop_propagation() }
            })
    }
    /// The wheel goes to the icon, as over itself. A card taller than its frame scrolls instead.
    pub fn steps(&self, d: Div) -> Div {
        let (play, id, scroll) = (self.play.clone(), self.id, self.scroll.clone());
        d.on_scroll(move |e, _, cx| {
            if scroll.as_ref().is_some_and(|s| s.max_offset().y > px(1.)) { return }
            cx.stop_propagation();
            let _ = play.update(cx, |p, cx| p.wheel(id, "wheel", e, cx));
        })
    }
    /// Presses anywhere in a card: the right button opens the menu of what is there, and a menu
    /// that any of them opens comes up here. Its parts keep the mouse from what is under them.
    pub fn presses(&self) -> impl IntoElement + use<> {
        let (play, id, z) = (self.play.clone(), self.id, self.z);
        canvas(|b, w, _| w.insert_hitbox(b, HitboxBehavior::Normal), move |b, over, w, _| {
            w.on_mouse_event(move |e: &MouseDownEvent, phase, w, cx| {
                if !phase.capture() || !over.should_handle_scroll(w) { return }
                let (at, s, right) = (e.position, w.scale_factor(), e.button == MouseButton::Right);
                if right { cx.stop_propagation() }
                let on = |v: Pixels, by: f32| (f32::from(v) * by).round();
                let to = serde_json::json!([on(at.x, s), on(at.y, s), on(at.x - b.left(), 1. / z), on(at.y - b.top(), 1. / z)]);
                let _ = play.update(cx, |p, cx| {
                    p.press_at = at;
                    if right { p.with(cx, |c| { c.shut_item_menu(); c.world.say(PlayEvent::Page(serde_json::json!({ "id": id, "do": "right", "at": to }))) }) }
                });
            });
        }).absolute().inset_0()
    }
    /// The page hears where on a part of its own the mouse is, as far as that part is the one under it.
    pub fn follows(&self, n: u32) -> impl IntoElement + use<> {
        let (play, id, own) = (self.play.clone(), self.id, matches!(self.lies, Lies::InCard));
        canvas(|_, _, _| (), move |b, _, w, _| {
            if !own { return }
            w.on_mouse_event(move |e: &MouseMoveEvent, phase, _, cx| {
                if phase != DispatchPhase::Bubble || !b.contains(&e.position) { return }
                let to = [(e.position.x - b.left()) / b.size.width, (e.position.y - b.top()) / b.size.height];
                let _ = play.update(cx, |p, cx| p.moved_on(id, n, to, cx));
            });
        }).absolute().inset_0()
    }
    /// A click on it goes to the tool, under this name.
    pub fn does(&self, d: Div, id: impl Into<ElementId>, act: &str, arg: &str) -> Stateful<Div> {
        let tell = self.tells(act, arg);
        d.placed(id).cursor_pointer().on_click(move |_, _, cx| tell(cx))
    }
    /// A box to type a number in, open under this name: put it where the number was.
    pub fn box_of(&self, name: &str) -> Option<Entity<Field>> { self.box_of.as_ref().filter(|b| *b.0 == *name).map(|b| b.1.clone()) }
    /// Opens it with `now` in it, also while the game has the keyboard. Enter, or a press
    /// elsewhere, comes to the tool as `act(name, what was typed)`, Escape as nothing.
    pub fn types(&self, name: &str, now: &str) -> impl Fn(&mut Window, &mut App) + use<> { self.opens(name, now, false) }
    /// The same for words. Every letter comes to the tool as `act(name, the text)`, then
    /// Enter as `act("name:enter", "")` or Escape as `act("name:escape", "")`; a press elsewhere only shuts it.
    pub fn types_words(&self, name: &str, now: &str) -> impl Fn(&mut Window, &mut App) + use<> { self.opens(name, now, true) }
    fn opens(&self, name: &str, now: &str, words: bool) -> impl Fn(&mut Window, &mut App) + use<> {
        let (play, tool, name, now) = (self.play.clone(), self.id, SharedString::from(name.to_string()), now.to_string());
        move |w, cx| { let _ = play.update(cx, |p, cx| p.open_box(tool, name.clone(), &now, words, w, cx)); }
    }
    /// The same on a summary, where a click elsewhere takes that away and a drag moves it.
    pub fn does_there(&self, d: Div, id: impl Into<ElementId>, act: &str, arg: &str) -> Stateful<Div> {
        let tell = self.tells(act, arg);
        d.placed(id).cursor_pointer().on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()).on_click(move |_, _, cx| { cx.stop_propagation(); tell(cx) })
    }
    /// The same for a part that has its own click.
    pub fn tells(&self, act: &str, arg: &str) -> impl Fn(&mut App) + use<> {
        let (play, tool, act, arg) = (self.play.clone(), self.id, act.to_string(), arg.to_string());
        move |cx| { let _ = play.update(cx, |p, cx| p.with(cx, |c| c.act(tool, &act, &arg))); }
    }
}

mod hovered;
mod keys;
mod marks;
#[cfg(all(test, target_os = "linux"))]
mod marks_test;
/// The interface with its art. Its folder is one for the whole process, so every test here says the same one.
#[cfg(test)]
fn dressed(cx: &mut App) { woke_ui::init(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../out/assets"), cx) }
mod pinned;
mod popped;
use popped::Float;
mod typing;

enum Drag { Row { grab: Point<Pixels>, from: Point<Pixels>, moving: bool }, Pin { id: Id, grab: Point<Pixels>, live: Option<super::pins::Spot> }, Fade(Id), /** By its top centre. */ Float { of: Float, grab: Point<Pixels>, from: Point<Pixels>, live: Option<(f32, f32)> }, /** The summary's corner. */ Corner { id: Id, had: Option<PopSize>, was: Size<Pixels>, from: Point<Pixels>, live: Option<PopSize> } }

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
            areas: Rc::default(), words: None, told: String::new(), sent: vec![], drag: None, opened: false, grip_menu: None, noted: vec![], lifted: Rc::default(), front: vec![], hovered: false, hung: vec![], pins: Rc::default(), floats: Rc::default(), carried: HashMap::new(), resized: None, was_drag: false, range: Rc::default(), above: None, typing: None, dropped: None, under: None, along: None, tip: None, press_at: Point::default(), popups: popups.clone(), pressed: None, menu_of: None, menu_known: false, undos: vec![], window: None, alt: false, waiting: None, spin: (0., 0., 0.), scrolls: RefCell::default(), timer: None, beat: None, page: Value::Null, drawn: Rc::default(),
        };
        p.arm(cx);
        p
    }
    pub fn core(&self) -> &Core { &self.core }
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
        if !active { self.let_go(cx); (self.drag, self.grip_menu, self.opened, self.above) = (None, None, false, None) }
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
        if std::mem::take(&mut self.opened) || !self.core.active { return }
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
        if !matches!(self.drag, Some(Drag::Row { .. })) { return self.drag_pin(at, screen, cx) }
        let Some(Drag::Row { grab, from, moving }) = &mut self.drag else { return };
        if !*moving && f32::from(at.x - from.x).hypot(f32::from(at.y - from.y)) < DRAG_FROM { return }
        *moving = true;
        let to = at - *grab;
        row::set_place(&mut self.core.world.settings.borrow_mut(), f64::from(to.x / screen.width) * 100., f64::from(to.y / screen.height) * 100.);
        cx.notify();
    }
    fn drop(&mut self, cx: &mut Context<Self>) {
        match self.drag.take() {
            Some(Drag::Row { moving: true, .. }) => self.with(cx, |c| c.world.say(PlayEvent::Changed)),
            Some(Drag::Float { of, live, .. }) => self.put_float(of, live, cx),
            Some(Drag::Corner { id, had, live, .. }) => self.put_corner(id, had, live, cx),
            Some(Drag::Pin { id, live, .. }) => self.with(cx, |c| { c.dragged = None; if let Some(to) = live { c.put_pin(id, to) } }),
            _ => {}
        }
    }
    /// While an icon keeps its card shut (`Core::quiet`): the mouse may leave before the icon knew it was there.
    fn left_yet(&self, cx: &Context<Self>) -> Option<impl IntoElement + use<>> {
        let id = self.core.quiet().filter(|_| self.core.active)?;
        let me = cx.entity().downgrade();
        Some(canvas(|_, _, _| (), move |_, _, w, _| w.on_mouse_event(move |e: &MouseMoveEvent, phase, _, cx| {
            if !phase.capture() { return }
            let _ = me.update(cx, |p, cx| if p.icons.borrow().get(&id).is_some_and(|b| !b.contains(&e.position)) { p.core.mouse_left(); cx.notify() });
        })).absolute().size_0())
    }
    fn ears(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        self.drag.as_ref()?;
        let me = cx.entity();
        Some(canvas(|_, _, _| (), move |_, _, w, _| {
            let it = me.clone();
            w.on_mouse_event(move |e: &MouseMoveEvent, phase, w, cx| if phase.capture() {
                let held = e.pressed_button == Some(MouseButton::Left);
                it.update(cx, |this, cx| if held { this.drag_to(e.position, w.viewport_size(), cx) } else { this.drop(cx) });
            });
            w.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| if phase.capture() { me.update(cx, |this, cx| this.drop(cx)) });
        }).absolute().size_full().into_any_element())
    }

    /// Notes where a part was laid out, and that the mouse is wanted there.
    fn area(&self, s: Spot, takes: bool, keep: impl Fn(Bounds<Pixels>) + 'static) -> AnyElement {
        let areas = self.areas.clone();
        canvas(move |b, w, _| {
            keep(b);
            let (z, screen) = (w.scale_factor(), w.viewport_size());
            // A scrolled or half hidden part answers only where it's seen.
            let b = b.intersect(&w.content_mask().bounds).intersect(&Bounds { origin: Point::default(), size: screen });
            if b.size.width <= px(0.) || b.size.height <= px(0.) { return }
            let real = |v: Pixels, up: bool| DevicePixels(if up { (f32::from(v) * z).ceil() } else { (f32::from(v) * z).floor() } as i32);
            let (l, t, r, d) = (real(b.left(), false), real(b.top(), false), real(b.right(), true), real(b.bottom(), true));
            areas.borrow_mut().push(HitArea { id: s.number(), rect: bounds(point(l, t), size(r - l, d - t)), takes });
        }, |_, _, _, _| ()).absolute().inset_0().into_any_element()
    }
    /// Notes that this part is over the windows, with so much around it: a page of another site in one has to
    /// make room, as that is a window of its own over all of ours.
    fn lifts(&self, around: f32) -> AnyElement {
        let lifted = self.lifted.clone();
        canvas(move |b, w, _| if b.size.width > px(0.) && b.size.height > px(0.) { lifted.borrow_mut().push(b.dilate(px(around)).map(|v| v * w.zoom())) }, |_, _, _, _| ()).absolute().inset_0().into_any_element()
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
        if self.grip_menu.take().is_some() { cx.notify() }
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

    fn icon(&self, g: &Group, marks: &marks::Marks, cx: &mut Context<Self>) -> AnyElement {
        let (id, l) = (g.host.id, &g.host.look);
        let (hot, set) = (self.core.is_open(id) || self.core.menu() == Some(id), self.set());
        let lit = hot || l.glow;
        let beside = !l.readouts.is_empty();
        let edge = |lit: bool| {
            let mut e = vec![shadow(0., 0., 0., 1., ca(0, 0.7), false), shadow(0., 0., 0., 1., if lit { c(0xa8834c) } else { SLOT_LINE }, true)];
            if lit { e.extend([shadow(0., 0., 12., 0., ca(0xd6a050, 0.45), true), shadow(0., 0., 8., 0., ca(0xd6a050, 0.35), false)]) }
            e
        };
        let slot = div().relative().flex_none().size(px(SLOT)).flex().items_center().justify_center()
            .map(|d| if !beside { d.bg(ca(0x18110a, 0.45)).shadow(edge(lit)) } else if lit { d.shadow(vec![shadow(0., 0., 0., 1., c(0xa8834c), true), shadow(0., 0., 12., 0., ca(0xd6a050, 0.45), true)]) } else { d.child(div().absolute().right_0().top_0().h_full().w(px(1.)).bg(SLOT_LINE)) })
            .child(carved::slot_art(lit, set).group_hover(SharedString::from(id), |s| s.opacity(0.75)))
            .child(div().relative().text_color(ACCENT).child(tool_icon(l.art.as_deref(), sign(&l.icon), 22., 13.)));
        let icons = self.icons.clone();
        let badge = l.badge.as_ref().filter(|b| !b.is_empty());
        let ground = |t: Tone| match t { Tone::Up => (UP, c(0x0d1f13)), Tone::Down => (DOWN, c(0xffffff)), Tone::Warn => (WARN, c(0x1a1408)), _ => (GOLD, c(0x1a1408)) };
        let words = |t: Option<Tone>| match t { Some(Tone::Up) => UP, Some(Tone::Down) => DOWN, Some(Tone::Dim) => DIM, _ => FG };
        let active = self.core.active;
        let body = div().id(SharedString::from(id)).group(SharedString::from(id)).relative().flex().items_center().h(px(SLOT)).cursor_default()
            .when(beside, |d| d.gap(px(9.)).pr(px(10. + if l.badge.is_some() { (gpui::text_scale() - 1.).max(0.) * 60. } else { 0. })).bg(ca(0x18110a, 0.55)).shadow(edge(false)).opacity(if hot { 1. } else { 0.85 }).hover(|s| s.opacity(1.)))
            .occlude()
            .child(self.area(Spot::Icon(id), true, move |b| { icons.borrow_mut().insert(id, b); }))
            .child(slot)
            .children(l.progress.map(ring))
            .children(l.readouts.iter().enumerate().map(|(i, r)| whole(("readout", i), r.text.clone()).num(px(12.)).text_color(words(r.tone)).max_w(px(288.)).min_w(px(r.min_ch * 7.2))))
            .on_hover(cx.listener(move |this, on: &bool, _, cx| this.hover(Spot::Icon(id), *on, cx)))
            // The mouse was on it before the overlay opened: that's no coming, so `on_hover` says nothing.
            .on_mouse_move(cx.listener(move |this, _, _, cx| if this.core.active && !this.core.is_over(Spot::Icon(id)) { this.hover(Spot::Icon(id), true, cx) }))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.down(id, cx) }))
            .on_mouse_down(MouseButton::Right, cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.with(cx, |c| c.right(id)) }))
            .on_click(cx.listener(move |this, _, _, cx| this.up(id, cx)))
            .when(l.wheel, |d| d.on_scroll(cx.listener(move |this, e: &ScrollEvent, _, cx| {
                this.wheel(id, "wheel", e, cx)
            })))
            // Its name and what its clicks do, once the overlay is open: while you play the card says it.
            .when(active && !hot && !self.core.is_quiet(id), |d| d.tooltip(tip_acts(l.title.clone(), [l.wm_id.map(|_| (Act::Click, "Open".into())), Some((Act::Right, "Menu".into())), l.wheel.then(|| (Act::Wheel, "Step through".into()))].into_iter().flatten().collect(), None)));
        // As pale as its icon.
        let over = div().relative().size_full().when(beside && !hot && !self.core.is_over(Spot::Icon(id)), |d| d.opacity(0.85))
            .children(l.stack.as_ref().filter(|_| badge.is_none()).map(|s| {
                let colour = match s.tone { Some(Tone::Up) => c(0x8fe39c), Some(Tone::Down) => c(0xff8a7d), _ => c(0xffffff) };
                div().absolute().left(px(-15.)).bottom(px(-4.)).w(px(60.)).flex().justify_center().num(px(11.)).bold().line_height(px(11.)).text_color(colour).child(woke_ui::widgets::shaded(s.text.clone().into()))
            }))
            .children(badge.map(|b| {
                let (bg, fg) = ground(l.tone);
                div().absolute().top(px(-5.)).right(px(-5.)).min_w(tall(16.)).h(tall(16.)).px(px(4.)).flex().justify_center().rounded(px(8.)).bg(bg).border_1().border_color(c(0)).shadow(vec![shadow(0., 0., 0., 1., FRAME_HI, false)])
                    .num(XS).bold().line_height(px(14.)).text_color(fg).whitespace_nowrap().child(b.clone())
            }))
            .children(l.led.map(|led| {
                let (colour, glows) = match led { Led::On => (UP, true), Led::Warn => (WARN, false), Led::Error => (DOWN, true) };
                div().absolute().bottom(px(-1.)).right(px(-1.)).size(px(8.)).rounded_full().bg(colour).border_1().border_color(PANEL).when(glows, |d| d.shadow(vec![shadow(0., 0., 5., 0., colour, false)]))
            }))
            .when(self.core.pins.has(id), |d| d.child(div().absolute().top(px(-5.)).left(px(-5.)).child(icon(glyph("fa-thumbtack"), XS).text_color(ACCENT))));
        div().relative().flex_none().child(own(body)).child(marks.later(div().absolute().inset_0().child(own(over)))).into_any_element()
    }

    /// Where an icon stands in the row, as last laid out.
    fn in_row(&self, id: Id) -> Option<Bounds<Pixels>> {
        let row = self.row.get();
        self.icons.borrow().get(&id).filter(|b| b.size.width > px(0.) && row.size.width > px(0.)).map(|b| Bounds::new(b.origin - row.origin, b.size))
    }
    /// The icon's card, or its menu: on the side with room. `of`: its icon in the row, `row`: where that is drawn now.
    /// Not inside the row: that may be raised itself, and what is raised inside something raised takes the clicks of menus drawn over it.
    fn popup(&self, g: &Group, of: Option<Bounds<Pixels>>, row: Point<Pixels>, screen: Size<Pixels>, raised: bool, cx: &mut Context<Self>) -> AnyElement {
        let id = g.host.id;
        let at = of.map(|b| Bounds::new(row + b.origin, b.size)).unwrap_or_default();
        let vertical = Row::of(&self.core.world.settings.borrow()).place().vertical;
        let (low, far) = (at.top() > screen.height * 0.55, at.left() > screen.width * 0.6);
        let place = div().absolute().map(|d| match (vertical, low, far) {
            (false, true, _) => d.bottom(relative(1.)).pb(px(GAP)), (false, false, _) => d.top(relative(1.)).pt(px(GAP)),
            (true, _, true) => d.right(relative(1.)).pr(px(GAP)), (true, _, false) => d.left(relative(1.)).pl(px(GAP)),
        }).map(|d| match (vertical, low, far) { (false, _, true) => d.right_0(), (false, _, false) => d.left_0(), (true, true, _) => d.bottom_0(), (true, false, _) => d.top_0() });
        let menu = self.core.menu() == Some(id);
        let (spot, width) = if menu { (Spot::Menu(id), 284.) } else { (Spot::Card(id), g.host.look.card_width) };
        let cards = self.cards.clone();
        let inside = if menu { self.menu(g, cx) } else { self.card(g, cx) };
        let sheet =
            card_window(self.set()).id(("card", spot.number() as usize)).w(px(width)).child(self.area(spot, true, move |b| { cards.borrow_mut().insert(id, b); }))
                .child(woke_ui::look::dented(div().id("inside").track_scroll(&self.scroll(spot)).max_h(screen.height * 0.7 - px(2. * THIN)).overflow_y_scroll().child(inside)))
                .on_hover(cx.listener(move |this, _, w, cx| { let at = w.mouse_position(); this.on_card(id, at, cx) }))
                // Back from a page the toolkit takes it for never gone, see `mouse_gone`.
                .on_mouse_move(cx.listener(move |this, e: &MouseMoveEvent, _, cx| if this.core.active && !this.core.is_over(spot) { this.on_card(id, e.position, cx) }))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());
        // A menu wears the player's own colours, a card doesn't.
        let sheet = if menu { woke_ui::look::frame(1., sheet).into_any_element() } else { sheet.into_any_element() };
        // Its icon's place isn't known the first time.
        let by = div().absolute().left(at.left()).top(at.top()).w(at.size.width).h(at.size.height).when(of.is_none(), |d| d.opacity(0.));
        let shown = raised && of.is_some();
        let by = by.child(place.child(div().relative().child(sheet).when(shown, |d| d.child(self.lifts(0.)))));
        // One held open goes under the windows with its icon.
        if raised { deferred(by).with_priority(2).into_any_element() } else { by.into_any_element() }
    }
    fn head(&self, l: &Look, acts: Vec<AnyElement>, z: f32) -> Div {
        let room = match acts.len() { 0 => 12., 1 => 32., _ => 58. } * z;
        div().relative().flex().items_center().justify_center().gap(px(6. * z)).px(px(room)).py(px(4. * z)).mb(px(1.)).label(px(15. * z)).text_color(GOLD)
            .child(tool_icon(l.art.as_deref(), sign(&l.icon), 20. * z, 15. * z))
            .child(whole("title", l.title.clone()))
            .child(div().absolute().right(px(6. * z)).top_0().h_full().flex().items_center().gap(px(1.)).children(acts))
            .child(div().absolute().left(px(12. * z)).right(px(12. * z)).bottom(px(-1.)).h(px(1.)).bg(GOLD_FADE))
    }
    fn head_button(id: &'static str, sign: &str, name: &str, z: f32) -> Stateful<Div> {
        div().placed(id).px(px(6. * z)).py(px(2. * z)).rounded(px(2.)).text_color(DIM).cursor_pointer().hover(|s| s.text_color(FG).bg(ACCENT_SOFT)).child(icon(glyph(sign), px(11. * z))).tooltip(tip(name.to_string()))
    }
    fn scroll(&self, area: Spot) -> ScrollHandle { self.scrolls.borrow_mut().entry(area.number()).or_default().clone() }
    /// A card's inside, and those of the icons folded into it. `area`: what it scrolls in.
    fn inside(&self, id: Id, area: Spot, z: f32, cx: &Context<Self>) -> AnyElement {
        let ink = Ink { scroll: Some(self.scroll(area)), ..self.ink(id, z, cx) };
        match self.core.tool(id) {
            // Which card was pressed, and where: a menu of one of its items opens there.
            Some(t) => div().id(("inside", super::row::order(id)))
                .capture_any_mouse_down(cx.listener(move |this, e: &MouseDownEvent, _, _| (this.press_at, this.pressed, this.menu_of) = (e.position, Some((id, e.button == MouseButton::Right)), Some(id))))
                .child(t.card(&self.core.world, &ink)).into_any_element(),
            None => match self.core.page_card(id) { Some(p) => p.draw(&ink), None => div().h(px(24. * z)).into_any_element() },
        }
    }
    fn card(&self, g: &Group, cx: &mut Context<Self>) -> AnyElement {
        let (id, l) = (g.host.id, &g.host.look);
        let mut acts: Vec<AnyElement> = vec![];
        if let Some(h) = &l.head {
            let (act, arg) = (h.act.clone(), h.arg.clone());
            acts.push(Self::head_button("head", sign(&h.icon), &h.label, 1.).on_click(cx.listener(move |this, _, _, cx| this.with(cx, |c| c.act(id, &act, &arg)))).into_any_element());
        }
        acts.push(Self::head_button("pin", "fa-thumbtack", "Pin on screen", 1.).on_click(cx.listener(move |this, _, w, cx| {
            let (screen, at) = (w.viewport_size(), this.cards.borrow().get(&id).copied());
            let at = at.map(|b| super::pins::Spot { x: f64::from(b.left() / screen.width) * 100., y: f64::from(b.top() / screen.height) * 100. });
            this.with(cx, |c| c.pin(id, at));
        })).into_any_element());
        div().child(self.head(l, acts, 1.)).child(self.inside(id, Spot::Card(id), 1., cx))
            .children(g.extras.iter().map(|e| div()
                .child(div().flex().items_center().gap(px(4.)).px(px(12.)).pt(px(4.)).pb(px(2.)).border_t_1().border_color(LINE).label(MD).text_color(FAINT).child(tool_icon(e.look.art.as_deref(), sign(&e.look.icon), 14., 13.)).child(e.look.title.clone()))
                .child(self.inside(e.id, Spot::Card(id), 1., cx))))
            .when(l.wm_id.is_some(), |d| d.child(
                div().placed("open").flex().items_center().gap(px(6.)).px(px(12.)).py(px(4.)).border_t_1().border_color(LINE).label(MD).text_color(GOLD).cursor_pointer().hover(|s| s.bg(ACCENT_SOFT).text_color(GOLD_HI))
                    .child(format!("Open {}", self.core.name(id))).child(icon(glyph("fa-external-link-alt"), px(10.4)))
                    .on_click(cx.listener(move |this, _, _, cx| this.with(cx, |c| c.open_window(id))))))
            .into_any_element()
    }
    fn menu(&self, g: &Group, cx: &mut Context<Self>) -> AnyElement {
        let (id, l) = (g.host.id, &g.host.look);
        let line = || div().h(px(1.)).mx(px(2.)).my(px(4.)).bg(LINE);
        let mut rows: Vec<AnyElement> = vec![];
        for (i, a) in l.menu.iter().enumerate() {
            let (act, arg, off) = (a.act.clone(), a.arg.clone(), a.disabled);
            rows.push(choice(("own", i), a).when(!off, |d| d.on_click(cx.listener(move |this, _, _, cx| this.with(cx, |c| { c.close(); c.act(id, &act, &arg) })))).into_any_element());
        }
        let pinned = self.core.pins.has(id);
        rows.push(choice("pin-card", &Choice::new(if pinned { "Unpin card" } else { "Pin card on screen" }, "fas fa-thumbtack", "").checked(pinned)).on_click(cx.listener(move |this, _, w, cx| {
            if pinned { return this.with(cx, |c| c.unpin(id)) }
            let (screen, at) = (w.viewport_size(), this.icons.borrow().get(&id).copied().unwrap_or_default());
            // Beside its icon; above one low on the screen, once its height is known (`pins`).
            let y = if at.top() > screen.height * 0.55 { at.top() - screen.height * 0.4 } else { at.bottom() + px(GAP) };
            let at = super::pins::Spot { x: f64::from(at.left() / screen.width) * 100., y: f64::from(y / screen.height) * 100. };
            if f32::from(y) < f32::from(this.icons.borrow().get(&id).copied().unwrap_or_default().top()) { this.above = Some((id, this.icons.borrow().get(&id).copied().unwrap_or_default().top())) }
            this.with(cx, |c| c.pin(id, Some(at)));
        })).into_any_element());
        if l.wm_id.is_some() { rows.push(choice("open-window", &Choice::new(format!("Open {}", self.core.name(id)), "fas fa-expand-alt", "")).on_click(cx.listener(move |this, _, _, cx| this.with(cx, |c| c.open_window(id)))).into_any_element()) }
        rows.push(line().into_any_element());
        rows.push(div().px(px(8.)).pt(px(2.)).pb(px(4.)).text_size(SM).text_color(DIM).child("Dismiss this icon").into_any_element());
        // The toolkit speaks up only when something is wrong: never for good.
        let ways = [(self.core.here(), For::Here), ("30 min".into(), For::HalfHour), ("Today".into(), For::Today), ("Always".into(), For::Always)];
        rows.push(div().flex().flex_wrap().gap(px(4.)).px(px(4.)).pb(px(4.)).children(ways.into_iter().filter(|w| w.1 != For::Always || id != "toolkit").enumerate().map(|(i, (name, how))| {
            div().placed(("dismiss", i)).flex_1().flex().justify_center().items_center().h(tall(25.)).px(px(7.)).border_1().border_color(CHIP_LINE).rounded(px(2.)).bg(CHIP_GROUND).label(MD).text_color(DIM).whitespace_nowrap().cursor_pointer()
                .hover(|s| s.text_color(GOLD_HI).border_color(FRAME_HI)).child(name).on_click(cx.listener(move |this, _, _, cx| this.with(cx, |c| c.dismiss(id, how))))
        })).into_any_element());
        let peeks = row::PEEKS.contains(&id) && Row::of(&self.core.world.settings.borrow()).all_peeks();
        let module = self.core.module(id);
        if peeks || module.is_some() { rows.push(line().into_any_element()) }
        if peeks {
            let on = Row::of(&self.core.world.settings.borrow()).peeks(id);
            rows.push(choice("peeks", &Choice::new("No pop-ups from this", "fas fa-bell-slash", "").checked(!on)).on_click(cx.listener(move |this, _, _, cx| this.with(cx, |c| { c.close(); c.world.change(|s| row::set_peeks(s, id, !on)) }))).into_any_element());
        }
        if let Some((_, name)) = module {
            rows.push(choice("off", &Choice::new(format!("Turn off {name}"), "fas fa-power-off", "")).text_color(DOWN).on_click(cx.listener(move |this, _, _, cx| this.with(cx, |c| c.turn_off(id)))).into_any_element());
        }
        div().p(px(4.)).children(rows).into_any_element()
    }

    /// The messages beside the row.
    fn shelf(&self, screen: Size<Pixels>, cx: &mut Context<Self>) -> Option<AnyElement> {
        let now = self.core.world.now;
        let steady: Vec<(Id, &super::look::Steady)> = self.core.groups().iter().flat_map(|g| std::iter::once(g.host).chain(g.extras.iter().copied()).filter_map(|s| Some((s.id, s.look.steady.as_ref()?)))).collect();
        let (lines, more) = self.core.lines();
        if steady.is_empty() && lines.is_empty() { return None }
        let place = Row::of(&self.core.world.settings.borrow()).place();
        let (side, end) = (shelf::side(place), shelf::align_end(place));
        let mut buttons = 0;
        let mut button = |d: Stateful<Div>| { buttons += 1; let s = Spot::Button(buttons); d.relative().child(self.area(s, true, |_| ())).occlude() };
        let mut rows: Vec<Div> = vec![];
        let base = || div().relative().flex().items_center().gap(px(6.)).pl(px(4.)).pr(px(4.)).pt(px(2.)).pb(px(3.)).min_h(px(26.)).min_w_0();
        let face = |id: Id, n: usize, cx: &mut Context<Self>| {
            let l = self.core.look(id);
            div().placed(("shelf-icon", n)).size(px(20.)).flex_none().flex().items_center().justify_center().text_color(ACCENT).cursor_pointer()
                .children(l.map(|l| tool_icon(l.art.as_deref(), sign(&l.icon), 16., 11.))).when_some(l, |d, l| d.tooltip(tip(format!("Open {}", l.title)))).on_click(cx.listener(move |this, _, _, cx| this.with(cx, |c| c.hold(id))))
        };
        let cross = |n: usize, what: &'static str| div().placed(("shelf-close", n)).tooltip(tip(what)).size(px(22.)).flex_none().flex().items_center().justify_center().rounded(px(2.)).text_color(DIM).opacity(0.6).cursor_pointer().hover(|s| s.opacity(1.).bg(crate::PANEL_3).text_color(FG)).child(icon(glyph("fa-times"), px(11.5)));
        let mut n = 0;
        let raised = self.raised();
        for (id, s) in steady {
            n += 1;
            let mut d = base().bg(ca(0xd4a64a, 0.07)).child(button(face(id, n, cx)))
                .child(div().flex_1().min_w_0().flex().flex_col().child(whole(("shelf-text", n), s.text.clone()).text_color(ACCENT)).children(s.sub.as_ref().map(|t| whole(("shelf-sub", n), t.clone()).text_size(XS).text_color(DIM))));
            if self.core.asking == Some(id) {
                d = d.child(div().text_color(DIM).child("Hide"));
                for (i, a) in s.menu.iter().enumerate() {
                    let (act, arg) = (a.act.clone(), a.arg.clone());
                    d = d.child(button(crate::plate(self.set(), ("hide", n * 10 + i), a.label.clone()).on_click(cx.listener(move |this, _, _, cx| this.with(cx, |c| { c.asking = None; c.act(id, &act, &arg) })))));
                }
                d = d.child(button(cross(n, "Keep it").on_click(cx.listener(|this, _, _, cx| this.with(cx, |c| c.asking = None)))));
            } else if !s.menu.is_empty() { d = d.child(button(cross(n, "Hide this line").on_click(cx.listener(move |this, _, _, cx| this.with(cx, |c| c.asking = Some(id)))))) }
            rows.push(d);
        }
        let all = lines.len();
        for (id, m) in lines {
            n += 1;
            let key = m.key.clone();
            // How much of its time is left.
            let left = m.until.is_finite().then(|| ((m.until - now) / m.ms).clamp(0., 1.) as f32);
            rows.push(base().child(button(face(id, n, cx))).child(whole(("shelf-text", n), m.text.clone()).flex_1())
                .children(shelf::countdown(&m, now).map(|t| div().id(("shelf-secs", n)).num(XS).text_color(FAINT).tooltip(tip("Goes in")).child(t)))
                .child(button(cross(n, "Close").on_click(cx.listener(move |this, _, _, cx| this.with(cx, |c| c.close_line(id, &key))))))
                .children(left.map(|f| div().absolute().left_0().bottom_0().h(px(2.)).w(relative(f)).bg(ca(0xd4a64a, 0.6)))));
        }
        let fold = if more > 0 { Some(format!("+{more} more")) } else { (self.core.all_lines && all > shelf::SHOWN).then(|| "Show fewer".to_string()) };
        if let Some(t) = fold {
            let open = more > 0;
            rows.push(div().flex().child(button(div().id("more").pl(px(4.)).pr(px(8.)).pt(px(2.)).pb(px(3.)).text_color(ACCENT).cursor_pointer().hover(|s| s.underline()).child(t).on_click(cx.listener(move |this, _, _, cx| this.with(cx, |c| c.all_lines = open))))));
        }
        let rows = rows.into_iter().enumerate().map(|(i, d)| d.when(i > 0, |d| d.border_t_1().border_color(ca(0xd4a64a, 0.1))));
        let (seen, me, was) = (self.shelf.clone(), cx.entity().downgrade(), self.shift);
        let strip = div().relative().left(px(was)).min_w(px(256.)).max_w(px(512.)).flex().flex_col().text_size(px(12.)).text_color(FG).bg(ca(0x120d08, 0.82))
            .shadow(vec![shadow(0., 0., 0., 1., ca(0, 0.7), false), shadow(0., 0., 0., 1., SLOT_LINE, true)]).children(rows)
            // Slid back in where a long line runs off the screen.
            .child(canvas(move |b, w, cx| {
                seen.set(b);
                let (l, r) = (f32::from(b.left()) - was, f32::from(b.right()) - was);
                let mut s = (f32::from(screen.width) - EDGE - r).min(0.);
                if l + s < EDGE { s = EDGE - l }
                if (s - was).abs() > 0.5 { w.defer(cx, move |_, cx| { let _ = me.update(cx, |this, cx| { this.shift = s.round(); cx.notify() }); }) }
            }, |_, _, _, _| ()).absolute().inset_0());
        let place = div().absolute().flex().map(|d| match side { Side::Below => d.top(relative(1.)).pt(px(GAP)), Side::Above => d.bottom(relative(1.)).pb(px(GAP)), Side::Right => d.left(relative(1.)).pl(px(GAP)).top(px(22.)), Side::Left => d.right(relative(1.)).pr(px(GAP)).top(px(22.)) })
            .map(|d| match (side, end) { (Side::Below | Side::Above, true) => d.right_0(), (Side::Below | Side::Above, false) => d.left(px(22.)), _ => d });
        Some(place.child(div().relative().child(own(strip)).when(raised, |d| d.child(div().absolute().inset_0().left(px(was)).right(px(-was)).child(self.lifts(1.))))).into_any_element())
    }

    /// Over the windows, and not under them: over the game, or with the mouse on it or a card open (Dock.vue `under`).
    fn raised(&self) -> bool { !self.core.active || self.core.busy() }
    /// The row with its messages, and the cards and menus of its icons.
    fn row(&mut self, screen: Size<Pixels>, window: &mut Window, cx: &mut Context<Self>) -> Option<(AnyElement, Vec<AnyElement>)> {
        let active = self.core.active;
        let place = Row::of(&self.core.world.settings.borrow()).place();
        let ids: Vec<Id> = self.core.groups().iter().map(|g| g.host.id).collect();
        if ids.is_empty() && (!active || self.core.blocked) { self.row.set(Bounds::default()); return None }
        self.icons.borrow_mut().retain(|id, _| ids.contains(id));
        let size = self.row.get().size;
        self.unseen = size.width == px(0.);
        let (x, y) = row::spot(place, (size.width.into(), size.height.into()), self.middle, (screen.width.into(), screen.height.into()));
        // Always takes its room, so the icons don't move when the overlay opens.
        let grip = div().placed("row-grip").flex_none().flex().items_center().justify_center().map(|d| if place.vertical { d.w(px(30.)).h(px(16.)) } else { d.w(px(16.)).h(px(30.)) }).when(active, |d| d
            .rounded(px(2.)).text_color(FAINT).cursor_grab().hover(|s| s.text_color(FG).bg(PANEL)).child(icon(if place.vertical { '\u{f58d}' } else { glyph("fa-grip-vertical") }, MD)).tooltip(tip_acts("Icon row", Act::read("drag:Move|dbl:Stand on its side|right:Dismissed icons"), None))
            .on_mouse_down(MouseButton::Left, cx.listener(|this, e: &MouseDownEvent, _, cx| {
                cx.stop_propagation();
                this.drag = Some(Drag::Row { grab: e.position - this.row.get().origin, from: e.position, moving: false });
                if e.click_count == 2 { this.drag = None; this.with(cx, |c| c.world.change(row::flip)) }
                cx.notify();
            }))
            .on_mouse_down(MouseButton::Right, cx.listener(|this, e: &MouseDownEvent, _, cx| { cx.stop_propagation(); this.grip_menu = Some(GripMenu { at: e.position, lit: None }); cx.notify() })));
        let marks = marks::Marks::default();
        let icons: Vec<AnyElement> = ids.iter().filter_map(|id| cx.part_if_any(self, window, |t, _, cx| { let groups = t.core.groups(); let g = groups.iter().find(|g| g.host.id == *id)?; Some(t.icon(g, &marks, cx)) })).collect();
        let raised = self.raised();
        let open: Vec<Id> = ids.into_iter().filter(|id| self.core.is_open(*id) || self.core.menu() == Some(*id)).collect();
        let popups = open.into_iter().filter_map(|id| cx.part_if_any(self, window, |t, _, cx| {
            let of = t.in_row(id);
            t.hung.push((id, of));
            let groups = t.core.groups();
            Some(t.popup(groups.iter().find(|g| g.host.id == id)?, of, point(px(x), px(y)), screen, raised, cx))
        })).collect();
        let shelf = cx.part_if_any(self, window, |t, _, cx| t.shelf(screen, cx));
        let seen = self.row.clone();
        let row = div().absolute().left(px(x)).top(px(y)).flex().gap(px(GAP)).map(|d| if place.vertical { d.flex_col().items_center() } else { d.items_start() })
            // Its place is known once it was laid out.
            .when(size.width == px(0.), |d| d.opacity(0.))
            .child(canvas(move |b, _, _| seen.set(b), |_, _, _, _| ()).absolute().inset_0())
            // Its badges stand out a little.
            .when(raised && size.width > px(0.), |d| d.child(self.lifts(6.)))
            .child(own(grip)).children(icons).child(marks.drawn()).children(shelf);
        let row = if raised { deferred(row).with_priority(1).into_any_element() } else { row.into_any_element() };
        Some((row, popups))
    }

    /// The grip's menu: icons put away, to bring back.
    fn grip_layer(&self, screen: Size<Pixels>, cx: &mut Context<Self>) -> Option<AnyElement> {
        let GripMenu { at, lit } = self.grip_menu?;
        // One line lit at a time, the mouse's or the arrow keys'.
        let line = |i: usize, id: ElementId, c: &Choice, cx: &mut Context<Self>| choice_line(id, c).when(lit == Some(i), |d| d.bg(ACCENT_SOFT))
            .on_mouse_move(cx.listener(move |this, _, _, cx| if let Some(m) = &mut this.grip_menu && m.lit != Some(i) { m.lit = Some(i); cx.notify() }))
            .on_click(cx.listener(move |this, _, _, cx| this.grip_pick(i, cx))).into_any_element();
        let away = self.core.away();
        let mut rows: Vec<AnyElement> = away.iter().enumerate().map(|(i, (id, left))| {
            let name = self.core.world.facts.icons.get(*id).map_or(*id, |i| &i.name);
            line(i, (*id).into(), &Choice::new(format!("{name} · {left}"), "fas fa-eye", ""), cx)
        }).collect();
        if !rows.is_empty() { rows.push(div().h(px(1.)).mx(px(2.)).my(px(4.)).bg(LINE).into_any_element()) }
        rows.push(line(away.len(), "row-settings".into(), &Choice::new("Icon row settings", "fas fa-cog", ""), cx));
        let up = at.y > screen.height / 2.;
        Some(deferred(div().absolute().inset_0().child(div().id("grip-away").absolute().inset_0().occlude().on_any_mouse_down(cx.listener(|this, _, _, cx| { cx.stop_propagation(); this.grip_menu = None; cx.notify() })))
            .child(div().absolute().left(at.x.min(screen.width - px(280.)).max(px(EDGE))).map(|d| if up { d.bottom(screen.height - at.y) } else { d.top(at.y) }).child(woke_ui::parts::moves::menu("menu comes", window(self.set()).child(self.lifts(0.)).child(div().p(px(4.)).min_w(px(200.)).children(rows)))))).with_priority(3).into_any_element())
    }
    /// What was just done, with its Undo: by the icon it was about, or where it belongs.
    /// Those that would cover each other stand in one column, the newest nearest to its place.
    fn notes(&mut self, screen: Size<Pixels>, w: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        // The screen's own size: today's distances don't grow with the panels.
        self.noted = self.beside_notes();
        let far = |v: f32| px(v / self.zoom);
        let row = Some(self.row.get()).filter(|b| b.size.width > px(0.));
        let mut spots: Vec<(Pixels, Pixels, bool, Vec<AnyElement>)> = vec![];
        for n in self.core.notes.shown() {
            let icon = if let Place::Icon(id) = n.place { self.icons.borrow().get(&id).copied().filter(|b| b.size.width > px(0.)) } else { None };
            // At the foot of the screen it stands clear of a row that is there.
            let foot = || row.filter(|r| r.bottom() > screen.height - far(140.)).map(|r| Bounds::new(point(screen.width / 2., r.top()), size(px(0.), r.size.height)));
            let beside = icon.or_else(|| if matches!(n.place, Place::At(..)) { None } else { foot() });
            // About as high as it will be: lines of 38 letters beside an Undo, else 57.
            let tall = px(24. + 20. * gpui::text_scale() * n.text.chars().count().div_ceil(if n.back.is_some() { 38 } else { 57 }) as f32);
            // Above what it is about if there's room, else below.
            let (x, y, up) = match (beside, n.place) {
                (Some(b), _) if b.top() > far(10.) + tall => (b.center().x, b.top() - far(6.), true),
                (Some(b), _) => (b.center().x, b.bottom() + far(6.), false),
                (None, Place::At(x, y)) => (screen.width * x as f32, screen.height * y as f32, false),
                (None, _) => (screen.width / 2., screen.height - far(40.), true),
            };
            let line = moves::came(("note", n.n), moves::note_comes, self.note_line(n, cx)).kept(moves::key("notes", n.n)).into_any_element();
            match spots.iter_mut().find(|s| s.2 == up && (s.0 - x).abs() < px(376.) && (s.1 - y).abs() < px(46.)) { Some(s) => s.3.push(line), None => spots.push((x, y, up, vec![line])) }
        }
        let gone = moves::come_and_go("notes", self.core.notes.shown().map(|n| moves::elsewhere(n.n).goes(moves::note_goes)).collect(), w, cx);
        spots.into_iter().map(|(x, y, up, mut lines)| {
            if !up { lines.reverse() }
            // The whole of it stays on screen beside an icon near the edge.
            let left = (x - px(186.)).min(screen.width - px(376.)).max(px(4.));
            // They push the room between them and the screen's edge together before they leave the screen.
            let room = |high: Pixels| div().h(high.max(px(0.))).flex_shrink(1.).min_h_0();
            let lines = lines.into_iter().map(|l| div().flex_none().max_w_full().child(l));
            deferred(div().absolute().left(left).w(px(372.)).top(px(4.)).bottom(px(4.)).flex().flex_col().items_center().map(|d| if up { d.justify_end() } else { d.child(room(y - px(4.))) })
                .child(div().flex_none().w_full().flex().flex_col().items_center().gap(px(4.)).children(lines)).when(up, |d| d.child(room(screen.height - y - px(4.))))).with_priority(3).into_any_element()
        }).chain((!gone.is_empty()).then(|| deferred(div().absolute().children(gone)).with_priority(3).into_any_element())).collect()
    }
    fn note_line(&self, n: &Note, cx: &mut Context<Self>) -> AnyElement {
        let id = n.n;
        let spot = Spot::Button(90 + (id % 10) as u32);
        // Without an Undo to click it takes no clicks meant for the game.
        let takes = n.back.is_some() && (n.clicks || self.core.active);
        let undo = n.back.is_some().then(|| woke_ui::widgets::undo_word(("note-undo", id)).children(woke_ui::places::spot(|| "button undo"))
            // Of a note over the game that isn't the icons' own, only the word itself takes a click.
            .when(!takes, |d| d.occlude().child(self.area(spot, true, |_| ())))
            .on_click(cx.listener(move |this, _, _, cx| { this.with(cx, |c| c.undo(Some(id))); })));
        woke_ui::widgets::note(n.text.clone(), undo).child(self.lifts(0.)).when(takes, |d| d.occlude().child(self.area(spot, true, |_| ())))
            .into_any_element()
    }
}

/// In the player's own colours, when there are any: icons, grip and messages wear them, cards don't.
fn own(part: impl IntoElement) -> AnyElement {
    if woke_ui::look::now().colors.is_some() { woke_ui::look::frame(1., part).into_any_element() } else { part.into_any_element() }
}

/// "fas fa-route" is the sign "fa-route".
fn sign(class: &str) -> &str { class.rsplit(' ').next().unwrap_or(class) }

/// The game's info coin, with a long explanation on hover.
fn help(id: &'static str, text: &str, set: Set, z: f32) -> Stateful<Div> {
    div().placed(id).flex_none().size(tall(24. * z)).cursor(woke_ui::cursors::HELP).child(canvas(|_, _, _| (), move |b, _, w, _| if let Some(img) = set.get("info") { art::whole(w, &img, b) }).size_full()).tooltip_show_delay(std::time::Duration::ZERO).tooltip(woke_ui::widgets::help_tip(text.to_string()))
}
/// How wide a card's frame is.
const THIN: f32 = 6.;
/// A pop-up in the game's thin bronze frame, on its floor.
fn window(set: Set) -> Div { div().relative().occlude().p(px(THIN)).text_size(px(13.)).text_color(FG).child(crate::sheet(set, THIN, 1.)) }
/// An icon's card or menu: the same frame on plain black, as today's.
fn card_window(set: Set) -> Div {
    div().relative().occlude().p(px(THIN)).text_size(px(13.)).text_color(FG).child(woke_ui::widgets::sheet(set, THIN, 1.))
}
/// A row of a menu.
fn choice(id: impl Into<ElementId>, a: &Choice) -> Stateful<Div> { choice_line(id, a).when(!a.disabled, |d| d.hover(|s| s.bg(ACCENT_SOFT))) }
/// Unlit under the mouse: for a menu that says itself which line is on.
fn choice_line(id: impl Into<ElementId>, a: &Choice) -> Stateful<Div> {
    div().placed(id).flex().items_center().gap(px(8.)).h(woke_ui::look::row_height()).px(px(8.)).rounded(px(2.)).body(MD).text_color(FG)
        .map(|d| if a.disabled { d.opacity(0.45) } else { d.cursor_pointer() })
        .child(div().w(px(16.)).flex_none().flex().justify_center().child(icon(glyph(sign(&a.icon)), SM).text_color(DIM)))
        .child(whole("label", a.label.clone()).flex_1())
        .when(a.checked, |d| d.child(icon(glyph("fa-check"), XS).text_color(ACCENT)))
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

impl Render for Play {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let screen = window.viewport_size();
        self.zoom = window.zoom();
        self.window = Some(window.window_handle());
        self.areas.borrow_mut().clear();
        self.lifted.borrow_mut().clear();
        if let Some(w) = &self.words { w.0.borrow_mut().clear() }
        self.drawn.set(self.drawn.get() + 1);
        self.box_asked(window, cx);
        let on = window.is_window_hovered();
        if std::mem::replace(&mut self.hovered, on) && !on { let me = cx.entity(); window.defer(cx, move |_, cx| me.update(cx, |this, cx| this.mouse_gone(cx))) }
        let seen = self.core.active || self.core.found;
        self.hung.clear();
        let (row, popups) = seen.then(|| self.row(screen, window, cx)).flatten().unzip();
        let notes = self.notes(screen, window, cx);
        let menu = self.grip_layer(screen, cx);
        let summary = self.summary(seen, screen, window, cx);
        let bars = if seen { self.bars_drawn(screen, cx) } else { vec![] };
        let pins = if seen { self.pins_drawn(screen, window, cx) } else { vec![] };
        // Only to look at: the mouse there is the game's.
        let kept = self.core.kept().filter(|_| seen).map(|k| {
            // The page gave it as big as it is to be.
            let ink = self.ink("craft", 1. / self.zoom, cx);
            div().absolute().left(ink.px(k.r.0)).top(ink.px(k.r.1)).w(ink.px(k.r.2)).h(ink.px(k.r.3)).overflow_hidden().child(k.card.draw(&ink))
        });
        let me = cx.entity().downgrade();
        div().absolute().top_0().left_0().size_full().body(MD).line_height(px(20.)).text_color(FG).children(kept).children(pins).children(bars).children(row).children(popups.into_iter().flatten()).child(summary).children(notes).children(menu).child(self.popups.clone()).children(self.item_menu(screen, cx)).children(self.page_tip(screen, cx)).children(self.ears(cx)).children(self.press_elsewhere(cx)).children(self.left_yet(cx))
            // Drawn after all of it was laid out.
            .child(canvas(|_, _, _| (), move |_, _, w, cx| w.defer(cx, move |_, cx| { let _ = me.update(cx, |this, cx| this.laid_out(screen, cx)); })).absolute().size_0())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::hovered::AWAY;
    use super::super::picture::Part;
    use gpui::{Modifiers, ScrollDelta, ScrollEvent, TestAppContext};
    use serde_json::json;
    use std::prelude::v1::test;
    use woke_settings::{Book, Game, Settings};

    fn comes_back(game: Game, cx: &mut TestAppContext) {
        let settings = Rc::new(RefCell::new(Settings::new(game, Book::of(game).default.clone())));
        let (play, cx) = cx.add_window_view(|_, cx| Play::new(settings, 0., cx));
        let wrong = |text: Option<&str>, cx: &mut gpui::VisualTestContext| {
            play.update(cx, |p, cx| { p.state(true, false, false, cx); p.tell("toolkit", "problem", &json!({ "key": "client-log", "text": text }), cx) });
            cx.run_until_parked();
            play.read_with(cx, |p, _| (p.row.get().size.width > px(0.), p.unseen))
        };
        for _ in 0..3 {
            assert_eq!(wrong(Some("Not found"), cx), (true, false), "{game:?}: its icon is drawn, and seen");
            // It went with the mouse still on it.
            play.update(cx, |p, cx| p.mouse_over(&[Spot::Icon("toolkit").number()], cx));
            assert!(!wrong(None, cx).0);
        }
    }
    #[gpui::test]
    fn an_icon_that_comes_back_is_seen_poe1(cx: &mut TestAppContext) { comes_back(Game::Poe1, cx) }
    #[gpui::test]
    fn an_icon_that_comes_back_is_seen_poe2(cx: &mut TestAppContext) { comes_back(Game::Poe2, cx) }

    /// A name cut short shows whole on hover, one that fits shows nothing.
    #[gpui::test]
    fn a_cut_name_shows_whole(cx: &mut TestAppContext) {
        cx.update(super::dressed);
        struct Names;
        impl Render for Names {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div().size_full().flex().flex_col()
                    .child(div().w(px(60.)).h(px(20.)).child(whole("cut", "Orb of Unravelling and more")))
                    .child(div().w(px(600.)).h(px(20.)).child(whole("fits", "Orb")))
            }
        }
        let (_, cx) = cx.add_window_view(|_, _| Names);
        for (y, shows) in [(10., true), (30., false)] {
            cx.simulate_mouse_move(point(px(5.), px(y)), None, Modifiers::default());
            cx.executor().advance_clock(Duration::from_secs(2));
            cx.run_until_parked();
            assert_eq!(cx.debug_bounds("tip").is_some(), shows, "at {y}");
        }
    }
    #[test]
    fn a_hint_reads_what_the_page_wrote() {
        let p: Part = serde_json::from_value(json!({ "k": "hit", "r": [0, 0, 9, 9], "n": 1, "tip": "Remove", "acts": "click:Fold|right:Menu|odd:x", "keys": "Del" })).unwrap();
        let Part::Hit { acts, keys, .. } = p else { panic!() };
        assert_eq!((Act::read(&acts), keys.as_deref()), (vec![(Act::Click, "Fold".into()), (Act::Right, "Menu".into())], Some("Del")));
        assert!(Act::read("").is_empty());
    }
    /// A right click, its menu's Pin, and the half-moon by a click and the keys, as a hand does it.
    #[gpui::test]
    fn pinned_and_faded_by_hand(cx: &mut TestAppContext) {
        for game in [Game::Poe1, Game::Poe2] {
            let mut book = Book::of(game).default.clone();
            book["woke"]["seenNews"] = json!([]);
            book["woke"]["setupDone"] = json!(true);
            let settings = Rc::new(RefCell::new(Settings::new(game, book)));
            woke_ui::places::on();
            let (play, cx) = cx.add_window_view(|_, cx| { let mut p = Play::new(settings, 0., cx); p.tell_where(); p });
            let last = Rc::new(RefCell::new(Value::Null));
            let kept = last.clone();
            cx.update(|_, cx| cx.subscribe(&play, move |_, e: &PlayEvent, _| if let PlayEvent::Where(v) = e { *kept.borrow_mut() = serde_json::from_str(v).unwrap() }).detach());
            play.update(cx, |p, cx| p.state(true, true, false, cx));
            // In the window's own pixels: the icons' and cards' by `dock where`, the rest by `overlay where`.
            let find = |name: &str, cx: &mut gpui::VisualTestContext| {
                for _ in 0..3 { woke_ui::places::taken(); cx.update(|w, _| w.refresh()); cx.run_until_parked() }
                let z = cx.update(|w, _| w.scale_factor());
                let mine: Vec<(String, [i32; 4])> = serde_json::from_value(last.borrow()["areas"].clone()).unwrap();
                let all: Vec<_> = mine.into_iter().chain(woke_ui::places::taken().concat()).collect();
                let b = all.iter().find(|a| a.0 == name).unwrap_or_else(|| panic!("{game:?}: no {name} in {all:?}")).1.map(|v| v as f32 / z);
                point(px(b[0] + b[2] / 2.), px(b[1] + b[3] / 2.))
            };
            let press = |name: &str, button: MouseButton, cx: &mut gpui::VisualTestContext| {
                let at = find(name, cx);
                cx.simulate_mouse_move(at, None, Modifiers::none());
                cx.simulate_mouse_down(at, button, Modifiers::none());
                cx.simulate_mouse_up(at, button, Modifiers::none());
                cx.executor().advance_clock(Duration::from_secs(1));
                cx.run_until_parked();
            };
            press("icon whats-new", MouseButton::Right, cx);
            press("pin-card", MouseButton::Left, cx);
            press("pin-fade", MouseButton::Left, cx);
            let level = |cx: &mut gpui::VisualTestContext| play.read_with(cx, |p, _| (p.core.slider, p.core.pin_level("whats-new")));
            assert_eq!(level(cx).0, Some("whats-new"), "{game:?}: its slider");
            find(&format!("{}%", level(cx).1), cx);
        }
    }
    #[gpui::test]
    fn a_long_line_of_the_shelf_shows_whole(cx: &mut TestAppContext) {
        cx.update(super::dressed);
        const LONG: &str = "Buyer_two wants Headhunter Leather Belt of the very long name that no line of the shelf has room for, 5 chaos";
        for (game, zoom) in [Game::Poe1, Game::Poe2].into_iter().flat_map(|g| [0.75, 1., 1.33].map(|z| (g, z))) {
            let mut book = Book::of(game).default.clone();
            book["woke"]["setupDone"] = json!(true);
            book["woke"]["seenNews"] = json!([]);
            let settings = Rc::new(RefCell::new(Settings::new(game, book)));
            woke_ui::places::on();
            // On a big screen all of it is drawn bigger, on a small one smaller.
            struct Zoomed(Entity<Play>, f32);
            impl Render for Zoomed { fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { div().size_full().child(woke_ui::look::window(self.1, self.0.clone())) } }
            let (at, cx) = cx.add_window_view(|_, cx| Zoomed(cx.new(|cx| Play::new(settings, 0., cx)), zoom));
            let play = at.read_with(cx, |z, _| z.0.clone());
            play.update(cx, |p, cx| { p.state(true, true, false, cx); p.with(cx, |c| c.peek("whats-new", "x", LONG, None)) });
            for _ in 0..3 { woke_ui::places::taken(); cx.update(|w, _| w.refresh()); cx.run_until_parked() }
            let z = cx.update(|w, _| w.scale_factor());
            let [_, words] = woke_ui::places::taken();
            let b = words.iter().find(|w| w.0 == LONG).unwrap_or_else(|| panic!("{game:?}: {words:?}")).1.map(|v| v as f32 / z);
            cx.simulate_mouse_move(point(px(b[0] + b[2] / 2.), px(b[1] + b[3] / 2.)), None, Modifiers::none());
            cx.executor().advance_clock(Duration::from_secs(2));
            cx.run_until_parked();
            assert!(cx.debug_bounds("tip").is_some(), "{game:?}: at {b:?}, zoom {zoom}");
        }
    }
    /// The dock with a window over all of it, drawn after it, that counts its clicks.
    struct Under(Entity<Play>, Rc<Cell<u32>>);
    impl Render for Under {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let hit = self.1.clone();
            div().size_full().child(self.0.clone()).child(div().id("window").absolute().inset_0().occlude().on_any_mouse_down(move |_, _, _| hit.set(hit.get() + 1)))
        }
    }
    fn under_a_window(game: Game, active: bool, place: Value, cx: &mut TestAppContext) -> (Entity<Play>, Rc<Cell<u32>>, &mut gpui::VisualTestContext) {
        let mut book = Book::of(game).default.clone();
        book["woke"]["setupDone"] = json!(true);
        book["woke"]["seenNews"] = json!([]);
        if !place.is_null() { book["woke"]["dock"] = place }
        let settings = Rc::new(RefCell::new(Settings::new(game, book)));
        let hit = Rc::new(Cell::new(0));
        let seen = hit.clone();
        let (at, cx) = cx.add_window_view(|_, cx| Under(cx.new(|cx| Play::new(settings, 0., cx)), seen));
        let play = at.read_with(cx, |u, _| u.0.clone());
        play.update(cx, |p, cx| p.state(true, active, false, cx));
        (play, hit, cx)
    }
    fn frames(cx: &mut gpui::VisualTestContext) { for _ in 0..3 { cx.update(|w, _| w.refresh()); cx.run_until_parked() } }

    /// A window covers the icons and their lines while the overlay is open; over the game, and with an icon's card open, they are on top.
    #[gpui::test]
    fn a_window_covers_the_row(cx: &mut TestAppContext) {
        for game in [Game::Poe1, Game::Poe2] {
            // The overlay open, an icon's card open, who gets the click.
            for (active, card, window) in [(true, false, true), (true, true, false), (false, false, false)] {
                let (play, hit, cx) = under_a_window(game, active, Value::Null, cx);
                play.update(cx, |p, cx| p.with(cx, |c| { c.peek("whats-new", "x", "Buyer wants a Divine Orb", None); if card { c.show_card("whats-new") } }));
                frames(cx);
                let (line, icon) = play.read_with(cx, |p, _| { assert_eq!(p.core.busy(), card); (p.shelf.get(), p.icons.borrow()["whats-new"]) });
                assert!(line.size.width > px(0.), "{game:?}: the line is there");
                // The line's own button at its right end, then the icon.
                for (what, at) in [("line", point(line.right() - px(14.), line.bottom() - px(13.))), ("icon", icon.center())] {
                    hit.set(0);
                    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
                    assert_eq!(hit.get() == 1, window, "{game:?}: {what}, overlay open {active}, card open {card}");
                }
            }
        }
    }
    /// What is over the windows is told, for the pages in them to make room; what is under them isn't, a card held open with it.
    #[gpui::test]
    fn what_is_over_the_windows_is_told(cx: &mut TestAppContext) {
        for game in [Game::Poe1, Game::Poe2] {
            let (play, hit, cx) = under_a_window(game, true, Value::Null, cx);
            let told = Rc::new(Cell::new(0));
            let kept = told.clone();
            cx.update(|_, cx| cx.subscribe(&play, move |_, e: &PlayEvent, _| if matches!(e, PlayEvent::Front) { kept.set(kept.get() + 1) }).detach());
            play.update(cx, |p, cx| p.with(cx, |c| { c.peek("whats-new", "x", "Buyer wants a Divine Orb", None); c.hold("whats-new"); c.close() }));
            frames(cx);
            let card = |cx: &mut gpui::VisualTestContext| play.read_with(cx, |p, _| { assert!(p.core.is_open("whats-new"), "{game:?}: held open"); p.cards.borrow()["whats-new"] });
            let at = card(cx);
            assert!(play.read_with(cx, |p, _| p.front().is_empty() && !p.core.busy()), "{game:?}: nothing is over the windows");
            cx.simulate_mouse_down(at.center(), MouseButton::Left, Modifiers::none());
            assert_eq!(hit.get(), 1, "{game:?}: the held card is under the window, with its icon");
            play.update(cx, |p, cx| p.with(cx, |c| c.show_card("whats-new")));
            frames(cx);
            let at = card(cx);
            let (front, line, icon) = play.read_with(cx, |p, _| (p.front().to_vec(), p.shelf.get(), p.icons.borrow()["whats-new"]));
            for (what, b) in [("card", at), ("line", line), ("icon", icon)] {
                assert!(front.iter().any(|f| f.contains(&b.origin) && f.contains(&(b.bottom_right() - point(px(1.), px(1.))))), "{game:?}: the {what} is over them: {b:?} in {front:?}");
            }
            assert!(told.get() > 0);
            let was = told.get();
            frames(cx);
            assert_eq!(told.get(), was, "{game:?}: told once");
            // The press left the mouse on the card.
            cx.simulate_mouse_move(point(px(1.), px(1.)), None, Modifiers::none());
            play.update(cx, |p, cx| p.with(cx, |c| c.close()));
            frames(cx);
            assert!(play.read_with(cx, |p, _| p.front().is_empty()) && told.get() > was, "{game:?}: and that it went");
        }
    }
    /// From a card straight onto a page in a window: the card shuts, and makes no hole in it any more. Back on it in time, it stays.
    #[gpui::test]
    fn the_mouse_goes_from_a_card_onto_a_page(cx: &mut TestAppContext) {
        for (game, back) in [Game::Poe1, Game::Poe2].into_iter().flat_map(|g| [(g, false), (g, true)]) {
            let (play, _, cx) = under_a_window(game, true, Value::Null, cx);
            play.update(cx, |p, cx| { p.still = Some(1000.); p.with(cx, |c| { c.peek("whats-new", "x", "Buyer wants a Divine Orb", None); c.show_card("whats-new") }) });
            frames(cx);
            let card = play.read_with(cx, |p, _| p.cards.borrow()["whats-new"]);
            let on = |cx: &mut gpui::VisualTestContext| play.read_with(cx, |p, _| p.core.is_over(Spot::Card("whats-new")));
            cx.simulate_mouse_move(card.center(), None, Modifiers::none());
            assert!(on(cx), "{game:?}: the mouse is on the card");
            play.update(cx, |p, cx| p.mouse_gone(cx));
            frames(cx);
            assert!(!on(cx));
            if back { cx.simulate_mouse_move(card.center() + point(px(3.), px(3.)), None, Modifiers::none()); assert!(on(cx), "{game:?}: and is on it again") }
            play.update(cx, |p, cx| { p.still = Some(2000.); p.with(cx, |c| c.tick(2000.)) });
            frames(cx);
            assert!(play.read_with(cx, |p, _| (p.core.is_open("whats-new"), p.front().is_empty()) == (back, !back)), "{game:?}, back on it {back}");
        }
    }
    /// The right-click menu of something in a card lies over that card, and takes the clicks there.
    #[gpui::test]
    fn a_cards_own_menu_is_above_it(cx: &mut TestAppContext) {
        for (game, active) in [Game::Poe1, Game::Poe2].into_iter().flat_map(|g| [(g, true), (g, false)]) {
            let (play, hit, cx) = under_a_window(game, active, Value::Null, cx);
            let page = json!({ "icons": [{ "id": "trade", "title": "Trades", "show": true, "card": { "h": 200, "parts": [] } }], "menu": { "id": "trade", "card": { "w": 100, "h": 50, "parts": [] } } });
            play.update(cx, |p, cx| { p.with(cx, |c| c.show_card("trade")); p.from_page(page, cx) });
            frames(cx);
            // Opened in the middle of the card.
            let card = play.read_with(cx, |p, _| p.cards.borrow()["trade"]);
            play.update(cx, |p, cx| { p.press_at = card.center(); cx.notify() });
            frames(cx);
            let on = |cx: &mut gpui::VisualTestContext, s: Spot| play.read_with(cx, |p, _| p.core.is_over(s));
            cx.simulate_mouse_move(card.center() + point(px(10.), px(10.)), None, Modifiers::none());
            // While you play the game's side says what the mouse is on, by the areas.
            if active { assert!(on(cx, Spot::Popup) && !on(cx, Spot::Card("trade")), "{game:?}: the menu has the mouse, not the card under it") }
            cx.simulate_mouse_down(card.center() + point(px(10.), px(10.)), MouseButton::Left, Modifiers::none());
            assert!(hit.get() == 0 && play.read_with(cx, |p, _| p.core.item_menu.is_some()), "{game:?}: pressed on it, it stays");
        }
    }
    /// A card hangs at its icon wherever the row is, from the first frame it can be seen in, and goes with it.
    #[gpui::test]
    fn a_card_hangs_at_its_icon(cx: &mut TestAppContext) {
        for game in [Game::Poe1, Game::Poe2] {
            for (x, y, vertical) in [(5., 5., false), (5., 90., false), (80., 5., false), (80., 90., false), (5., 10., true), (90., 80., true)] {
                let (play, _, cx) = under_a_window(game, true, json!({ "x": x, "y": y, "vertical": vertical }), cx);
                play.update(cx, |p, cx| { p.with(cx, |c| c.show_card("toolkit")); p.tell("toolkit", "problem", &json!({ "key": "client-log", "text": "Not found" }), cx) });
                let look = |cx: &mut gpui::VisualTestContext| { frames(cx); play.read_with(cx, |p, _| (p.icons.borrow()["toolkit"], p.cards.borrow()["toolkit"])) };
                let by = |(i, c): (Bounds<Pixels>, Bounds<Pixels>)| {
                    let near = |a: Pixels, b: Pixels| (a - b).abs() < px(1.);
                    if vertical { (near(c.left(), i.right() + px(GAP)) || near(c.right(), i.left() - px(GAP))) && (near(c.top(), i.top()) || near(c.bottom(), i.bottom())) }
                    else { (near(c.top(), i.bottom() + px(GAP)) || near(c.bottom(), i.top() - px(GAP))) && (near(c.left(), i.left()) || near(c.right(), i.right())) }
                };
                let was = look(cx);
                assert!(by(was), "{game:?} at {x} {y} {vertical}: {was:?}");
                play.update(cx, |p, cx| p.with(cx, |c| c.world.change(|s| s.value["woke"]["dock"]["y"] = json!(y - 4.))));
                let now = look(cx);
                assert!(by(now) && now.0 != was.0, "{game:?} at {x} {y} {vertical}: {now:?}");
            }
        }
    }
    /// Over the game an Undo takes its click whoever's note it is; the rest of the note, and one without it, lets clicks through.
    #[gpui::test]
    fn an_undo_over_the_game_takes_its_click(cx: &mut TestAppContext) {
        for game in [Game::Poe1, Game::Poe2] {
            for (undo, ours) in [(true, false), (true, true), (false, false)] {
                let settings = Rc::new(RefCell::new(Settings::new(game, Book::of(game).default.clone())));
                let (play, cx) = cx.add_window_view(|_, cx| Play::new(settings, 0., cx));
                play.update(cx, |p, cx| {
                    p.state(true, false, false, cx);
                    p.with(cx, |c| {
                        if ours { c.icon_note("trade", "Trades turned off".into(), super::super::notes::Back::Module("x".into())) } else { c.say_note("Removed Maps, all of it".into(), 9000., Place::Foot, undo.then_some(super::super::notes::Own::Scan)) }
                    });
                });
                for _ in 0..3 { cx.update(|w, _| w.refresh()); cx.run_until_parked() }
                let takes: Vec<_> = play.read_with(cx, |p, _| p.areas.borrow().iter().filter(|a| a.takes).map(|a| a.rect.size.width.0).collect());
                let z = cx.update(|w, _| w.scale_factor());
                match (undo, ours) {
                    (false, _) => assert!(takes.is_empty(), "{game:?}: {takes:?}"),
                    // The whole note, as with every icon's own.
                    (_, true) => assert!(takes.len() == 1 && takes[0] as f32 / z > 80., "{game:?}: {takes:?}"),
                    _ => assert!(takes.len() == 1 && takes[0] as f32 / z < 60., "{game:?}: only the word, {takes:?}"),
                }
            }
        }
    }
    /// The mouse in a card of the page's, with the overlay open: its right button, its wheel, Alt.
    /// What a test on a real screen clicks by.
    #[gpui::test]
    fn where_things_are(cx: &mut TestAppContext) {
        for game in [Game::Poe1, Game::Poe2] {
            let settings = Rc::new(RefCell::new(Settings::new(game, Book::of(game).default.clone())));
            let (play, cx) = cx.add_window_view(|_, cx| { let mut p = Play::new(settings, 0., cx); p.tell_where(); p });
            let last = Rc::new(RefCell::new(Value::Null));
            let kept = last.clone();
            cx.update(|_, cx| cx.subscribe(&play, move |_, e: &PlayEvent, _| if let PlayEvent::Where(v) = e { *kept.borrow_mut() = serde_json::from_str(v).unwrap() }).detach());
            let page = json!({ "icons": [{ "id": "trade", "title": "Trades", "show": true, "card": { "h": 60, "parts": [
                { "k": "text", "r": [10, 20, 40, 16], "t": "Invite", "f": "body", "s": 13, "c": "#ffffff" }] } }] });
            play.update(cx, |p, cx| { p.state(true, true, false, cx); p.from_page(page, cx); p.with(cx, |c| c.click("trade")) });
            for _ in 0..3 { cx.update(|w, _| w.refresh()); cx.run_until_parked() }
            let (all, z) = (last.borrow().clone(), cx.update(|w, _| w.scale_factor()));
            let find = |of: &str, name: &str| all[of].as_array().unwrap().iter().find(|a| a[0] == name).unwrap_or_else(|| panic!("{game:?}: no {name} in {all}"))[1].clone();
            let (icon, card, word) = (find("areas", "icon trade"), find("areas", "card trade"), find("words", "Invite"));
            assert!(icon[2].as_i64().unwrap() > 0);
            let inside = |i: usize| word[i].as_i64() >= card[i].as_i64() && word[i].as_i64().unwrap() + word[i + 2].as_i64().unwrap() <= card[i].as_i64().unwrap() + card[i + 2].as_i64().unwrap();
            assert!(inside(0) && inside(1) && word[2].as_f64().unwrap() == (40. * z as f64).round(), "{game:?}: {word} in {card}");
        }
    }
    /// The overlay opens with the mouse already on an icon: its card opens as it does today, without leaving first.
    fn opened_under_the_mouse(game: Game, cx: &mut TestAppContext) {
        let settings = Rc::new(RefCell::new(Settings::new(game, Book::of(game).default.clone())));
        let (play, cx) = cx.add_window_view(|_, cx| Play::new(settings, 0., cx));
        play.update(cx, |p, cx| { p.state(true, false, false, cx); p.from_page(json!({ "icons": [{ "id": "boss-runs", "title": "Boss runs", "show": true, "card": { "h": 200, "parts": [] } }] }), cx) });
        for _ in 0..3 { cx.update(|w, _| w.refresh()); cx.run_until_parked() }
        let icon = Spot::Icon("boss-runs");
        let at = play.read_with(cx, |p, _| p.icons.borrow()["boss-runs"].center());
        // While you play the game side says so, and the overlay's window is handed the move.
        play.update(cx, |p, cx| p.mouse_over(&[icon.number()], cx));
        cx.simulate_mouse_move(at, None, Modifiers::none());
        play.update(cx, |p, cx| p.state(true, true, false, cx));
        cx.run_until_parked();
        assert!(!play.read_with(cx, |p, _| p.core.is_over(icon)), "{game:?}: opened, it knows of no mouse yet");
        // The one it hears when it opened (platform.rs `opened`).
        cx.simulate_mouse_move(at, None, Modifiers::none());
        assert!(play.read_with(cx, |p, _| p.core.is_over(icon)), "{game:?}: the mouse on it is heard");
        play.update(cx, |p, cx| p.with(cx, |c| { let later = c.world.now + 1000.; c.tick(later) }));
        assert!(play.read_with(cx, |p, _| p.core.is_open("boss-runs")), "{game:?}: its card opens");
        // More moves on it change nothing, and off it the card goes.
        cx.simulate_mouse_move(at + point(px(2.), px(2.)), None, Modifiers::none());
        assert!(play.read_with(cx, |p, _| p.core.is_open("boss-runs")));
        cx.simulate_mouse_move(point(px(3.), px(3.)), None, Modifiers::none());
        assert!(!play.read_with(cx, |p, _| p.core.is_over(icon)), "{game:?}: gone from it");
    }
    #[gpui::test]
    fn the_overlay_opens_under_the_mouse_poe1(cx: &mut TestAppContext) { opened_under_the_mouse(Game::Poe1, cx) }
    #[gpui::test]
    fn the_overlay_opens_under_the_mouse_poe2(cx: &mut TestAppContext) { opened_under_the_mouse(Game::Poe2, cx) }
    /// Opening a tool from its icon or its card's "Open" line: the card goes at once, and comes back
    /// only for a mouse that was elsewhere. `playing`: with the overlay still shut.
    fn makes_way(game: Game, playing: bool, by_line: bool, cx: &mut TestAppContext) {
        let why = format!("{game:?}, playing {playing}, by its line {by_line}");
        let settings = Rc::new(RefCell::new(Settings::new(game, Book::of(game).default.clone())));
        woke_ui::places::on();
        let (play, cx) = cx.add_window_view(|_, cx| Play::new(settings, 0., cx));
        let opened = Rc::new(Cell::new(0));
        let count = opened.clone();
        cx.update(|_, cx| cx.subscribe(&play, move |_, e: &PlayEvent, _| if matches!(e, PlayEvent::Open(super::super::look::Window::Own(12))) { count.set(count.get() + 1) }).detach());
        let draw = |cx: &mut gpui::VisualTestContext| for _ in 0..3 { woke_ui::places::taken(); cx.update(|w, _| w.refresh()); cx.run_until_parked() };
        // A click of today's would keep this one open: `pinnable`.
        play.update(cx, |p, cx| { p.state(true, !playing, false, cx); p.from_page(json!({ "icons": [{ "id": "campaign", "title": "Campaign", "show": true, "pinnable": true, "wmId": 12, "card": { "h": 200, "parts": [] } }] }), cx) });
        draw(cx);
        let icon = Spot::Icon("campaign");
        let is_open = |cx: &mut gpui::VisualTestContext| play.read_with(cx, |p, _| p.core.is_open("campaign"));
        // The game side says where the mouse is while you play.
        let mouse = |at: Point<Pixels>, on: &[Spot], cx: &mut gpui::VisualTestContext| {
            let ids: Vec<u32> = on.iter().map(|s| s.number()).collect();
            play.update(cx, |p, cx| p.mouse_over(&ids, cx));
            cx.simulate_mouse_move(at, None, Modifiers::none());
        };
        let later = |cx: &mut gpui::VisualTestContext| { play.update(cx, |p, cx| p.with(cx, |c| { let t = c.world.now + 500.; c.tick(t) })); draw(cx) };
        let at = play.read_with(cx, |p, _| p.icons.borrow()["campaign"].center());
        mouse(at, &[icon], cx);
        later(cx);
        assert!(is_open(cx), "{why}: its card, before");
        let press = if by_line {
            let z = cx.update(|w, _| w.scale_factor());
            let all = woke_ui::places::taken().concat();
            let b = all.iter().find(|a| a.0 == "open").unwrap_or_else(|| panic!("{why}: {all:?}")).1.map(|v| v as f32 / z);
            let at = point(px(b[0] + b[2] / 2.), px(b[1] + b[3] / 2.));
            mouse(at, &[Spot::Card("campaign")], cx);
            at
        } else { at };
        cx.simulate_mouse_down(press, MouseButton::Left, Modifiers::none());
        if by_line { cx.simulate_mouse_up(press, MouseButton::Left, Modifiers::none()) }
        assert!(by_line || !playing || opened.get() == 1, "{why}: with the button down");
        if playing {
            // The areas are gone for a moment before the overlay is up.
            play.update(cx, |p, cx| { p.mouse_over(&[], cx); p.mouse_over(&[icon.number()], cx); p.state(true, true, false, cx) });
        }
        if !by_line { cx.simulate_mouse_up(press, MouseButton::Left, Modifiers::none()) }
        assert_eq!((opened.get(), is_open(cx)), (1, false), "{why}: opened once, and the card gone at once");
        for by in [0., 1., 2.] {
            cx.simulate_mouse_move(press + point(px(by), px(0.)), None, Modifiers::none());
            later(cx);
            assert!(!is_open(cx), "{why}: it stays away");
        }
        cx.simulate_mouse_move(point(px(3.), px(3.)), None, Modifiers::none());
        later(cx);
        cx.simulate_mouse_move(at, None, Modifiers::none());
        later(cx);
        assert!(is_open(cx), "{why}: back for a mouse that comes again");
        // One pinned was asked for.
        play.update(cx, |p, cx| p.with(cx, |c| { c.pin("campaign", None); c.click("campaign") }));
        assert_eq!((opened.get(), play.read_with(cx, |p, _| p.core.pins.has("campaign"))), (2, true), "{why}: its pin stays");
    }
    #[gpui::test]
    fn a_card_makes_way_for_its_window_poe1(cx: &mut TestAppContext) { for (playing, line) in [(true, false), (true, true), (false, false), (false, true)] { makes_way(Game::Poe1, playing, line, cx) } }
    #[gpui::test]
    fn a_card_makes_way_for_its_window_poe2(cx: &mut TestAppContext) { for (playing, line) in [(true, false), (true, true), (false, false), (false, true)] { makes_way(Game::Poe2, playing, line, cx) } }
    fn in_a_card(game: Game, cx: &mut TestAppContext) {
        let settings = Rc::new(RefCell::new(Settings::new(game, Book::of(game).default.clone())));
        let (play, cx) = cx.add_window_view(|_, cx| Play::new(settings, 0., cx));
        let said = Rc::new(RefCell::new(Vec::<Value>::new()));
        let all = said.clone();
        cx.update(|_, cx| cx.subscribe(&play, move |_, e: &PlayEvent, _| if let PlayEvent::Page(v) = e { all.borrow_mut().push(v.clone()) }).detach());
        let take = |what: &str| said.borrow_mut().extract_if(.., |v| v["do"] == what).collect::<Vec<_>>();
        let page = |tall: u32, more: Value| {
            let mut all = json!({ "icons": [{ "id": "campaign", "title": "Campaign", "show": true, "pinnable": true, "card": { "h": tall, "parts": [
                { "k": "wheel", "r": [0, 0, 320, 60] }, { "k": "hit", "r": [10, 70, 200, 20], "n": 3, "over": true, "still": true }] } }] });
            all.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
            all
        };
        let show = |all: Value, cx: &mut gpui::VisualTestContext| { play.update(cx, |p, cx| p.from_page(all, cx)); for _ in 0..3 { cx.update(|w, _| w.refresh()); cx.run_until_parked() } };
        play.update(cx, |p, cx| p.state(true, true, false, cx));
        show(page(200, json!({})), cx);
        play.update(cx, |p, cx| p.with(cx, |c| c.click("campaign")));
        show(page(200, json!({ "x": 1 })), cx);
        let card = play.read_with(cx, |p, _| p.scroll(Spot::Card("campaign")).bounds());
        // The body starts under the card's own head.
        let head = card.size.height - px(200.);
        let on = |x: f32, y: f32| point(card.left() + px(x), card.top() + head + px(y));
        let turn = |at: Point<Pixels>, y: f32, cx: &mut gpui::VisualTestContext| { cx.simulate_event(ScrollEvent { position: at, delta: ScrollDelta::Pixels(point(px(0.), px(y))), ..Default::default() }); cx.run_until_parked() };

        // The wheel over the steps is the icon's; a card taller than its frame scrolls.
        cx.simulate_mouse_move(on(20., 20.), None, Modifiers::none());
        turn(on(20., 20.), -30., cx);
        assert_eq!(take("wheel").iter().map(|v| v["arg"].clone()).collect::<Vec<_>>(), [json!("1")], "{game:?}");
        show(page(4000, json!({})), cx);
        turn(on(20., 20.), -30., cx);
        assert!(take("wheel").is_empty(), "{game:?}: it scrolled");
        turn(on(20., 20.), 9000., cx);
        show(page(200, json!({ "x": 2 })), cx);

        // Right button: the page hears where, and its menu comes up there and takes the mouse.
        let at = on(30., 80.);
        cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
        cx.run_until_parked();
        let right = take("right");
        assert_eq!((right.len(), &right[0]["id"], right[0]["at"][2].as_f64(), right[0]["at"][3].as_f64()), (1, &json!("campaign"), Some(30.), Some(80.)), "{game:?}");
        let menu = json!({ "menu": { "id": "campaign", "card": { "w": 150, "h": 60, "parts": [{ "k": "hit", "r": [0, 0, 150, 30], "n": 9 }] } } });
        show(page(200, menu.clone()), cx);
        play.read_with(cx, |p, _| assert!(p.areas.borrow().iter().any(|a| a.id == Spot::Popup.number() && a.takes), "{game:?}"));
        take("click");
        cx.simulate_mouse_move(at + point(px(5.), px(5.)), None, Modifiers::none());
        cx.simulate_click(at + point(px(5.), px(5.)), Modifiers::none());
        cx.run_until_parked();
        assert_eq!(take("click").iter().map(|v| v["arg"].clone()).collect::<Vec<_>>(), [json!("9")], "{game:?}");
        // A press beside it shuts it, and does nothing else.
        cx.simulate_click(on(20., 20.), Modifiers::none());
        cx.run_until_parked();
        assert_eq!((take("menu-shut").len(), take("click").len()), (1, 0), "{game:?}");
        assert!(play.read_with(cx, |p, _| p.core.item_menu.is_none() && p.core.is_open("campaign")));
        show(page(200, json!({})), cx);

        // A gem's tooltip: the wheel turns its level, until its last.
        let tip = |held: bool, level: u32| json!({ "tip": { "id": "campaign", "n": 3, "held": held, "level": [level, 1, 20], "card": { "w": 200, "h": 80, "parts": [{ "k": "hit", "r": [0, 0, 200, 20], "n": 12, "over": true }] },
            "words": if held { json!([{ "r": [10, 5, 40, 12], "card": { "w": 100, "h": 40, "parts": [] } }]) } else { json!([]) } } });
        cx.simulate_mouse_move(on(20., 82.), None, Modifiers::none());
        cx.run_until_parked();
        show(page(200, tip(false, 19)), cx);
        turn(on(20., 82.), 30., cx);
        assert_eq!(take("level").iter().map(|v| (v["arg"].clone(), v["key"].clone())).collect::<Vec<_>>(), [(json!("3"), json!("-1"))], "{game:?}");
        show(page(200, tip(false, 20)), cx);
        turn(on(20., 82.), 30., cx);
        assert!(take("level").is_empty());

        // Alt keeps it where it is, and the mouse goes into it.
        play.update(cx, |p, cx| p.alt(true, false, cx));
        assert!(take("alt").is_empty(), "with Ctrl it is another key");
        play.update(cx, |p, cx| p.alt(true, true, cx));
        assert_eq!(take("alt").len(), 1);
        show(page(200, tip(true, 20)), cx);
        let kept = play.read_with(cx, |p, _| p.under.as_ref().unwrap().at);
        take("hover");
        cx.simulate_mouse_move(kept + point(px(AWAY + 20.), px(AWAY + 10.)), None, Modifiers::none());
        cx.run_until_parked();
        assert_eq!(take("hover").last().map(|v| v["arg"].clone()), Some(json!("12")), "{game:?}: a word in it");
        assert_eq!(play.read_with(cx, |p, _| p.under.as_ref().unwrap().at), kept);
        // Up again: it goes, as the mouse isn't on its row.
        play.update(cx, |p, cx| p.alt(false, true, cx));
        assert_eq!(take("alt")[0]["on"], json!(false));
        show(page(200, tip(false, 20)), cx);
        assert!(play.read_with(cx, |p, _| p.under.is_none()), "{game:?}");
        // Shut with Alt down: nothing stays held.
        play.update(cx, |p, cx| p.over_part("campaign", 3, true, kept, cx));
        show(page(200, tip(false, 5)), cx);
        play.update(cx, |p, cx| { p.alt(true, true, cx); p.state(true, false, false, cx) });
        assert_eq!(take("alt").last().unwrap()["on"], json!(false));
    }
    /// A chart on a card: the page hears where along it the mouse is, first of the chart itself, and not too often.
    #[gpui::test]
    fn a_chart_follows_the_mouse(cx: &mut TestAppContext) {
        for game in [Game::Poe1, Game::Poe2] {
            let settings = Rc::new(RefCell::new(Settings::new(game, Book::of(game).default.clone())));
            let (play, cx) = cx.add_window_view(|_, cx| Play::new(settings, 0., cx));
            let said = Rc::new(RefCell::new(Vec::<Value>::new()));
            let all = said.clone();
            cx.update(|_, cx| cx.subscribe(&play, move |_, e: &PlayEvent, _| if let PlayEvent::Page(v) = e { all.borrow_mut().push(v.clone()) }).detach());
            let page = |x: u32| json!({ "icons": [{ "id": "campaign", "title": "Campaign", "show": true, "card": { "h": 200, "parts": [{ "k": "hit", "r": [0, 100, 200, 50], "n": 4, "over": true, "move": true }] } }], "x": x });
            let show = |x: u32, cx: &mut gpui::VisualTestContext| { play.update(cx, |p, cx| p.from_page(page(x), cx)); for _ in 0..3 { cx.update(|w, _| w.refresh()); cx.run_until_parked() } };
            play.update(cx, |p, cx| p.state(true, true, false, cx));
            show(0, cx);
            play.update(cx, |p, cx| p.with(cx, |c| c.click("campaign")));
            show(1, cx);
            let card = play.read_with(cx, |p, _| p.scroll(Spot::Card("campaign")).bounds());
            let on = |x: f32, y: f32| point(card.left() + px(x), card.bottom() - px(200.) + px(y));
            let acts = || said.borrow_mut().drain(..).filter(|v| v["do"] == "hover" || v["do"] == "move").map(|v| if v["do"] == "hover" { format!("on {}", v["arg"].as_str().unwrap()) } else { format!("{:.2} {:.2}", v["at"][0].as_f64().unwrap(), v["at"][1].as_f64().unwrap()) }).collect::<Vec<_>>();
            let wait = |ms: u64, cx: &mut gpui::VisualTestContext| { cx.executor().advance_clock(Duration::from_millis(ms)); cx.run_until_parked() };
            acts();
            cx.simulate_mouse_move(on(50., 125.), None, Modifiers::none());
            wait(0, cx);
            assert!(acts().is_empty(), "{game:?}: it only passes");
            wait(70, cx);
            assert_eq!(acts(), ["on 4", "0.25 0.50"], "{game:?}");
            wait(40, cx);
            for x in [60., 80., 100.] { cx.simulate_mouse_move(on(x, 125.), None, Modifiers::none()) }
            wait(0, cx);
            assert_eq!(acts(), ["0.30 0.50"], "{game:?}");
            wait(40, cx);
            assert_eq!(acts(), ["0.50 0.50"], "{game:?}: where it ended");
            wait(200, cx);
            assert!(acts().is_empty(), "{game:?}: a mouse at rest says nothing");
            cx.simulate_mouse_move(on(50., 20.), None, Modifiers::none());
            wait(200, cx);
            assert_eq!(acts(), ["on "], "{game:?}");
        }
    }
    /// Alt over a tooltip, then its name dragged: it stays there, and a word's card with a click.
    #[gpui::test]
    fn a_tooltip_dragged_off_is_kept(cx: &mut TestAppContext) {
        use woke_ui::kept::KeptTips;
        struct Both(Entity<Play>, Entity<KeptTips>);
        impl Render for Both {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { div().size_full().child(self.0.clone()).child(self.1.clone()) }
        }
        for game in [Game::Poe1, Game::Poe2] {
            let settings = Rc::new(RefCell::new(Settings::new(game, Book::of(game).default.clone())));
            let (both, cx) = cx.add_window_view(|_, cx| Both(cx.new(|cx| Play::new(settings, 0., cx)), KeptTips::host(cx)));
            let (play, tips) = both.read_with(cx, |b, _| (b.0.clone(), b.1.clone()));
            let tip = |held: bool| json!({ "id": "trade", "n": 3, "held": held, "card": { "w": 200, "h": 120, "parts": [
                    { "k": "text", "r": [10, 60, 60, 16], "t": "+40 to", "f": "body", "s": 13, "c": "#ffffff" }, { "k": "text", "r": [75, 60, 60, 16], "t": "Life", "f": "body", "s": 13, "c": "#ffffff" },
                    { "k": "hit", "r": [75, 60, 60, 16], "n": 12, "over": true }] },
                "words": if held { json!([{ "r": [75, 60, 60, 16], "foot": 10, "card": { "w": 100, "h": 40, "parts": [] } }]) } else { json!([]) } });
            let show = |tip: Value, cx: &mut gpui::VisualTestContext| {
                let all = json!({ "icons": [{ "id": "trade", "title": "Trades", "show": true, "card": { "h": 200, "parts": [{ "k": "hit", "r": [10, 70, 200, 20], "n": 3, "over": true }] } }], "tip": tip });
                play.update(cx, |p, cx| p.from_page(all, cx));
                for _ in 0..3 { cx.update(|w, _| w.refresh()); cx.run_until_parked() }
            };
            play.update(cx, |p, cx| p.state(true, true, false, cx));
            show(Value::Null, cx);
            play.update(cx, |p, cx| p.with(cx, |c| c.click("trade")));
            show(Value::Null, cx);
            let card = play.read_with(cx, |p, _| p.scroll(Spot::Card("trade")).bounds());
            cx.simulate_mouse_move(point(card.left() + px(20.), card.bottom() - px(200. - 80.)), None, Modifiers::none());
            cx.run_until_parked();
            show(tip(false), cx);
            play.update(cx, |p, cx| p.alt(true, true, cx));
            cx.simulate_modifiers_change(Modifiers::alt());
            show(tip(true), cx);
            // The word's card: Alt + click, and it is there without the page.
            let corner = play.read_with(cx, |p, _| p.under.as_ref().unwrap().at) + point(px(AWAY), px(AWAY));
            cx.simulate_click(corner + point(px(80.), px(66.)), Modifiers::alt());
            cx.run_until_parked();
            assert!(cx.debug_bounds("kept-word-0").is_some_and(|b| b.size.height == px(30.)), "{game:?}: {:?}", cx.debug_bounds("kept-word-0"));
            // The name, dragged.
            let name = corner + point(px(20.), px(10.));
            cx.simulate_mouse_down(name, MouseButton::Left, Modifiers::alt());
            cx.simulate_mouse_move(name + point(px(60.), px(90.)), Some(MouseButton::Left), Modifiers::alt());
            cx.simulate_mouse_up(name + point(px(60.), px(90.)), MouseButton::Left, Modifiers::alt());
            cx.run_until_parked();
            assert_eq!(tips.read_with(cx, |t, _| t.pairs().len()), 1, "{game:?}");
            assert!(play.read_with(cx, |p, _| p.tip.is_none() && p.under.is_none() && !p.alt), "{game:?}");
            cx.simulate_modifiers_change(Modifiers::none());
            show(Value::Null, cx);
            assert!(cx.debug_bounds("kept-1").is_some_and(|b| b.size.width == px(200.) && b.size.height >= px(120.)), "{game:?}: {:?}", cx.debug_bounds("kept-1"));
        }
    }
    /// What stands side by side is one line, to compare by.
    #[test]
    fn a_line_is_read_whole() {
        let p: super::super::picture::Picture = serde_json::from_value(json!({ "h": 60, "parts": [
            { "k": "text", "r": [10, 0, 60, 16], "t": "+40 to", "f": "body", "s": 13, "c": "#ffffff" }, { "k": "text", "r": [75, 1, 60, 14], "t": "Life", "f": "body", "s": 13, "c": "#ffffff" },
            { "k": "text", "r": [10, 20, 60, 16], "t": "Fire", "f": "body", "s": 13, "c": "#ffffff" }] })).unwrap();
        assert_eq!(p.lines().iter().map(|l| l.0.as_str()).collect::<Vec<_>>(), ["+40 to Life", "Fire"]);
    }
    #[gpui::test]
    fn the_mouse_in_a_card_poe1(cx: &mut TestAppContext) { in_a_card(Game::Poe1, cx) }
    #[gpui::test]
    fn the_mouse_in_a_card_poe2(cx: &mut TestAppContext) { in_a_card(Game::Poe2, cx) }
}
