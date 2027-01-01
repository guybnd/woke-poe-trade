//! One window: its edge, title bar and foot notes, and what the mouse does with them.
use crate::place::{Anchor, HOLDS, Hold, Kept, grow, most, shrink, standing};
use crate::{Head, Held, Say, Spec, Tall};
use gpui::{prelude::*, *};
use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};
use woke_base::place::{DRAG_FROM, Screen, Sides, Start, clamp_drag, stretched};
use woke_ui::art;
use woke_ui::parts::bits::{keys, measured, spaced_width};
use woke_ui::parts::help::help;
use woke_ui::parts::look::*;
use woke_ui::parts::popup::{Did, Popups, any_open, item, menu};
use woke_ui::parts::reach::{typing, typing_words, walk};
use woke_ui::parts::{On, moves, on, price};
use woke_ui::places::Placed as _;
use woke_ui::text_input::{Field, FieldEvent};
use woke_ui::widgets::{Act, item_picture, note, shaded, tip, tip_acts, undo_word};

const BACK: MouseButton = MouseButton::Navigate(gpui::NavigationDirection::Back);
/// The title bar's height, and that bar alone.
pub const BAR: f32 = 40.;
/// The same of the app's own window.
const OPTIONS_BAR: f32 = 44.;
pub const SMALL: (f32, f32) = (256., BAR);
/// Nothing lies under the solid part of the edge.
const INSET: f32 = 11.;
const NOTE: Duration = Duration::from_secs(5);
/// A window lower than this has its note beside it, where there is this much room.
const SHORT: f64 = 300.;
const NOTE_ROOM: f64 = 80.;
/// "Next time: Alt + G from the game" (shared/key-peek.ts).
const NEXT_TIME: Duration = Duration::from_secs(3);

/// Hears a press anywhere in the window it is the last child of: its buttons, lists and boxes keep the mouse
/// from what lies under them (`occlude`), so the window itself wouldn't hear of it. Not one on a menu over it.
pub fn pressed(f: impl Fn(&mut Window, &mut App) + 'static) -> impl IntoElement { div().absolute().top_0().left_0().size_full().capture_any_mouse_down(move |_, w, cx| f(w, cx)) }
/// The same for the mouse's Back, let go.
pub fn let_go_back(f: impl Fn(&mut Window, &mut App) + 'static) -> impl IntoElement { div().absolute().top_0().left_0().size_full().on_mouse_up(BACK, move |_, w, cx| f(w, cx)) }

/// What a window tells whoever has them all.
pub(crate) enum FrameEvent { /** Pressed: it comes to the front. */ Raised, /** Its place or size changed for good. */ Kept, Shut { /** By the menu, which is easily hit by mistake. */ undo: bool }, Away, Settings, ToGame, /** The mouse's Back, which the tool had no use for. */ Back, /** It went out of sight with a note still up. */ Left(NoteLeft), /** It has a new note. */ Noted }
/// The mouse is down on the title bar (None) or on edges.
#[derive(Clone, Copy)]
struct Drag { by: Option<Sides>, from: Point<Pixels>, start: Start, moving: bool }
struct Note { n: u64, text: SharedString, undo: Option<On<()>>, door: Option<(SharedString, On<()>)>, since: Instant, _ends: Task<()> }
/// A note whose window went before its time was up: whoever draws the windows shows it on, since its Undo is wanted most then.
#[derive(Clone)]
pub struct NoteLeft { pub text: SharedString, pub undo: Option<On<()>>, /** When it came up. */ pub since: Instant, /** What it has still to go. */ pub stays: Duration }

/// A page beside a tool gets no narrower.
const PAGE: f64 = 320.;
pub struct Frame {
    kind: &'static str,
    spec: Spec,
    /// What stands beside the tool wants so much of the game's window, as last drawn.
    beside: Option<(f64, f64, usize)>,
    /// `Head::wider`, as last drawn.
    wider: f32,
    /// The same of a page alone (`Body::page`).
    page: Option<(f64, f64)>,
    poe2: bool,
    pub(crate) body: Rc<dyn Held>,
    popups: Entity<Popups>,
    pub(crate) kept: Kept,
    /// The game's window, as last drawn.
    screen: Screen,
    /// On the screen as last drawn, in its pixels.
    drawn: Rc<Cell<Bounds<Pixels>>>,
    /// Where its note is, on the screen: beside a low window, so not in what that covers.
    noted: Rc<Cell<Bounds<Pixels>>>,
    drag: Option<Drag>,
    /// How much of its height is the row under its frame (`Body::row_under`), on the screen.
    under: f64,
    /// The points it can be held by are shown.
    choosing: bool,
    /// The mouse's Back is down on it, and the tool had no step back for it.
    back_free: bool,
    note: Option<Note>,
    noted_so_far: u64,
    next_time: Option<(SharedString, &'static str, Task<()>)>,
    /// The overlay is up and this window open: what of it shows is another matter.
    up: bool,
    /// Body and frame both know: not told twice.
    in_sight: bool,
    _heard: [Subscription; 3],
}
impl EventEmitter<FrameEvent> for Frame {}

fn start_of(b: Bounds<Pixels>) -> Start {
    let n = |v: Pixels| f64::from(f32::from(v));
    Start { left: n(b.origin.x), top: n(b.origin.y), width: n(b.size.width), height: n(b.size.height) }
}
fn screen_of(w: &Window) -> Screen { let s = w.viewport_size(); Screen { w: f32::from(s.width).into(), h: f32::from(s.height).into() } }
fn zoom_of(s: Screen) -> f64 { f64::from(woke_ui::look::now().panel_zoom(s.h as f32)) }

impl Frame {
    pub(crate) fn new(kind: &'static str, spec: Spec, poe2: bool, body: Rc<dyn Held>, popups: Entity<Popups>, kept: Kept, w: &Window, cx: &mut Context<Self>) -> Frame {
        let [seen, said] = body.heard(cx);
        let _heard = [seen, said, cx.subscribe(&popups, |f, _, did: &Did, cx| f.note(did.0.clone(), did.1.clone(), None, cx))];
        Frame { screen: screen_of(w), kind, spec, beside: None, wider: 0., page: None, poe2, body, popups, kept, drawn: Rc::default(), noted: Rc::default(), drag: None, under: 0., choosing: false, back_free: false, note: None, noted_so_far: 0, next_time: None, up: false, in_sight: false, _heard }
    }
    fn zoom(&self, cx: &App) -> f64 { self.body.zoom(cx).map_or_else(|| zoom_of(self.screen), f64::from) }
    /// How big it may be now: its width, its height if it has one, and the most.
    fn size(&self, s: Screen, z: f64) -> (f64, Option<f64>, f64) {
        if self.kept.small.is_some() { return (f64::from(SMALL.0) * z, Some(f64::from(SMALL.1) * z), s.h) }
        if let Some(b) = self.beside {
            // It gets its room, and is moved for it: near an edge a page would be of no use.
            let h = self.kept.beside[b.2].1.map_or(b.1 * s.h, |h| h * z).min(s.h - 8.);
            return (self.parts((b.0, b.2), s, z).iter().sum(), Some(h), s.h)
        }
        let (wide, high) = most(self.kept.anchor, s);
        if let Some(p) = self.page {
            let own = |kept: Option<f64>, share: f64, all: f64| kept.map_or(share * all, |v| v * z);
            return (own(self.kept.page.0, p.0, s.w).min(wide), Some(own(self.kept.page.1, p.1, s.h).min(high)), high)
        }
        let w = (self.kept.size.0.unwrap_or((self.spec.width + self.wider).into()) * z).min(wide);
        match (self.kept.size.1, self.spec.tall) {
            (Some(h), _) => (w, Some((h * z).min(high)), high),
            (None, Tall::Px(h)) => (w, Some((f64::from(h) * z).min(high)), high),
            (None, Tall::Share(p)) => (w, Some((f64::from(p) * s.h).min(high)), high),
            (None, Tall::Fits(p)) => (w, None, (f64::from(p) * s.h).min(high)),
        }
    }
    /// How wide the tool and what stands beside it are. With too little room for both the page gives way first, then the list.
    fn parts(&self, (share, room): (f64, usize), s: Screen, z: f64) -> [f64; 2] {
        let all = s.w - 8.;
        let own = self.kept.size.0.unwrap_or((self.spec.width + self.wider).into()) * z;
        let own = own.min((all - PAGE * z).max(f64::from(self.spec.least.0) * z));
        [own, self.kept.beside[room].0.map_or(share * s.w, |w| w * z).min(all - own).max(0.)]
    }
    /// Where it is drawn now, and where its open menu is.
    pub fn place(&self, cx: &App) -> (Bounds<Pixels>, Option<Bounds<Pixels>>) { (self.drawn.get(), self.popups.read(cx).place()) }
    /// All it covers on the screen: itself, its note, its open menu.
    pub fn covers(&self, cx: &App) -> impl Iterator<Item = Bounds<Pixels>> {
        let (at, menu) = self.place(cx);
        let note = (self.note.is_some() && self.kept.small.is_none()).then(|| self.noted.get());
        std::iter::once(at).chain(note).chain(menu).filter(|b| b.size.width > Pixels::ZERO)
    }
    pub(crate) fn close_menu(&self, cx: &mut Context<Self>) { self.popups.update(cx, |p, cx| if p.any() { p.close(cx) }) }
    /// Seen while you play.
    pub fn stays(&self) -> bool { self.body.pins() && self.kept.pinned }
    /// What the settings keep of it.
    pub(crate) fn write(&self, entry: &mut serde_json::Value) {
        self.kept.write(entry);
        if self.body.pins() { crate::place::write_pin(entry, self.kept.pinned) }
    }
    fn pin(&mut self, cx: &mut Context<Self>) { self.kept.pinned = !self.kept.pinned; cx.emit(FrameEvent::Kept); cx.notify() }

    // ---- told by others ----

    /// As the settings say, unless the mouse is at it.
    pub(crate) fn keeps(&mut self, kept: Kept, cx: &mut Context<Self>) {
        if self.drag.is_some() || self.kept == kept { return }
        if self.kept.small.is_some() != kept.small.is_some() { self.drawn.set(Bounds::default()) }
        self.kept = kept;
        self.see(cx);
        cx.notify();
    }
    pub(crate) fn said(&mut self, say: &Say, cx: &mut Context<Self>) {
        match say {
            Say::Shut => cx.emit(FrameEvent::Shut { undo: false }),
            Say::Away => cx.emit(FrameEvent::Away),
            Say::Small(on) => self.small(*on, cx),
            Say::ToGame => cx.emit(FrameEvent::ToGame),
            Say::Settings => cx.emit(FrameEvent::Settings),
            Say::Note(text, undo) => self.note(text.clone(), undo.clone(), None, cx),
            Say::Door(text, word, go) => self.note(text.clone(), None, Some((word.clone(), go.clone())), cx),
        }
    }
    fn shut(&mut self, undo: bool, cx: &mut Context<Self>) { if !self.asks(cx) { cx.emit(FrameEvent::Shut { undo }) } }
    /// Whole again, if it has something to ask: its bar alone can't show that.
    pub(crate) fn asks(&mut self, cx: &mut Context<Self>) -> bool {
        let asks = self.body.asks(cx);
        if asks { self.small(false, cx) }
        asks
    }
    pub(crate) fn sight(&mut self, up: bool, cx: &mut Context<Self>) {
        if std::mem::replace(&mut self.up, up) != up { self.body.up(up, cx) }
        // Back again, it doesn't come with an old menu open.
        if !up { self.popups.update(cx, |p, cx| if p.any() { p.close(cx) }) }
        self.see(cx);
    }
    /// The overlay went, and it may still be seen: nothing on it can be clicked now.
    pub(crate) fn left(&mut self, cx: &mut Context<Self>) {
        self.close_menu(cx);
        self.choosing = false;
        if self.drag.take().is_some_and(|d| d.moving) { cx.emit(FrameEvent::Kept) }
        cx.notify();
    }
    fn see(&mut self, cx: &mut Context<Self>) {
        let on = self.up && self.kept.small.is_none();
        if std::mem::replace(&mut self.in_sight, on) == on { return }
        // The overlay went in the middle of it.
        if !on && self.drag.take().is_some_and(|d| d.moving) { cx.emit(FrameEvent::Kept) }
        self.body.shown(on, cx);
        self.leave_note(cx);
    }
    /// Nobody can see it here, so it goes on elsewhere.
    fn leave_note(&mut self, cx: &mut Context<Self>) {
        if self.in_sight { return }
        let Some(n) = self.note.take() else { return };
        let stays = NOTE.saturating_sub(n.since.elapsed());
        if !stays.is_zero() { cx.emit(FrameEvent::Left(NoteLeft { text: n.text, undo: n.undo, since: n.since, stays })) }
    }
    pub(crate) fn shown_again(&self, cx: &mut Context<Self>) { if self.in_sight { self.body.shown(true, cx) } }
    fn note(&mut self, text: SharedString, undo: Option<On<()>>, door: Option<(SharedString, On<()>)>, cx: &mut Context<Self>) {
        let since = Instant::now();
        let _ends = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(NOTE).await;
            let _ = this.update(cx, |f, cx| { f.note = None; cx.notify() });
        });
        self.noted_so_far += 1;
        self.note = Some(Note { n: self.noted_so_far, text, undo, door, since, _ends });
        if self.in_sight { cx.emit(FrameEvent::Noted) }
        self.leave_note(cx);
        cx.notify();
    }
    /// When its note with an Undo came up: Ctrl + Z is for the newest on the screen.
    pub fn undo_since(&self) -> Option<Instant> { self.note.as_ref().filter(|n| n.undo.is_some()).map(|n| n.since) }
    /// False: there is none.
    pub fn undo_note(&mut self, w: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(undo) = self.note.take_if(|n| n.undo.is_some()).and_then(|n| n.undo) else { return false };
        cx.notify();
        w.defer(cx, move |w, cx| undo((), w, cx));
        true
    }
    pub(crate) fn next_time(&mut self, keys: SharedString, what: &'static str, cx: &mut Context<Self>) {
        self.next_time = Some((keys, what, cx.spawn(async move |this, cx| {
            cx.background_executor().timer(NEXT_TIME).await;
            let _ = this.update(cx, |f, cx| { f.next_time = None; cx.notify() });
        })));
        cx.notify();
    }
    pub(crate) fn leave_box(&mut self, w: &mut Window, cx: &mut Context<Self>) { w.focus(&self.body.focus(cx), cx) }
    pub(crate) fn back_out(&mut self, w: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.popups.read(cx).any() { self.popups.update(cx, |p, cx| p.close(cx)); return true }
        if std::mem::take(&mut self.choosing) { cx.notify(); return true }
        // Out of the search box, which is emptied: the keys work again.
        if self.kept.small.is_none() && let Some(field) = self.body.search_box(cx) && field.read(cx).is_focused(w) {
            w.focus(&self.body.focus(cx), cx);
            field.update(cx, |f, cx| if !f.text().is_empty() { f.set("", cx); cx.emit(FieldEvent::Changed) });
            return true
        }
        self.kept.small.is_none() && self.body.clone().back_out(w, cx)
    }

    // ---- minimizing, moving and sizing ----

    /// To its title bar alone, or back.
    pub(crate) fn small(&mut self, small: bool, cx: &mut Context<Self>) {
        let s = self.screen;
        if self.kept.small.is_some() == small || small && !self.body.shrinks() { return }
        let at = start_of(self.drawn.get());
        // Not drawn yet: it stands where it is kept.
        let at = if at.width > 0. { at } else { let (w, h, most) = self.size(s, self.zoom(cx)); standing(self.kept.anchor, (w, h.unwrap_or(most)), s) };
        (self.drag, self.choosing) = (None, false);
        match self.kept.small.take() {
            Some(was) => self.kept.anchor = grow(was, self.kept.anchor, at, s),
            None => { let to = shrink(self.kept.anchor, at, s); (self.kept.anchor, self.kept.small) = (to.pinned, Some(to)) }
        }
        // Measured anew: its height is another.
        self.drawn.set(Bounds::default());
        self.see(cx);
        cx.emit(FrameEvent::Kept);
        cx.notify();
    }
    /// The player's size of what the window shows now.
    fn sized(&mut self) -> &mut crate::place::Size { if let Some(b) = self.beside { &mut self.kept.beside[b.2] } else if self.page.is_some() { &mut self.kept.page } else { &mut self.kept.size } }
    fn own_size(&mut self, cx: &mut Context<Self>) {
        *self.sized() = (None, None);
        cx.emit(FrameEvent::Kept);
        cx.notify();
    }
    /// `at`: in the screen's pixels.
    fn grab(&mut self, by: Option<Sides>, at: Point<Pixels>, cx: &mut Context<Self>) {
        self.drag = Some(Drag { by, from: at, start: start_of(self.drawn.get()), moving: false });
        cx.notify();
    }
    fn drag_to(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        let s = self.screen;
        let z = self.zoom(cx);
        // With a page beside it, an edge is the page's: the list stays as wide as it is.
        let own = self.beside.map(|b| self.parts((b.0, b.2), s, z)[0]);
        let least = (own.map_or(f64::from(self.spec.least.0) * z, |w| w + PAGE * z), f64::from(self.spec.least.1) * z + self.under);
        let under = self.under;
        let Some(d) = &mut self.drag else { return };
        let (dx, dy) = (f64::from(f32::from(at.x - d.from.x)), f64::from(f32::from(at.y - d.from.y)));
        if !d.moving && dx.hypot(dy) < if d.by.is_some() { 1. } else { DRAG_FROM } { return }
        d.moving = true;
        let to = match d.by {
            None => { let (dx, dy) = clamp_drag(d.start, dx, dy, s); Start { left: d.start.left + dx, top: d.start.top + dy, ..d.start } }
            Some(by) => stretched(d.start, by, (dx, dy), least, s),
        };
        if let Some(by) = d.by {
            let size = self.sized();
            if by.x != 0 { size.0 = Some(((to.width - own.unwrap_or(0.)) / z).round()) }
            if by.y != 0 { size.1 = Some(((to.height - under) / z).round()) }
        }
        self.kept.anchor = Anchor::of(self.kept.anchor.hold, to, s);
        cx.notify();
    }
    fn drop_it(&mut self, cx: &mut Context<Self>) {
        if self.drag.take().is_some_and(|d| d.moving) { cx.emit(FrameEvent::Kept) }
        cx.notify();
    }
    /// Hears the mouse everywhere while it's dragged: it leaves the window's own ground.
    fn ears(&self, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        self.drag?;
        let me = cx.entity();
        Some(canvas(|_, _, _| (), move |_, _, w, _| {
            let it = me.clone();
            w.on_mouse_event(move |e: &MouseMoveEvent, phase, _, cx| if phase.capture() {
                // The button came up where nothing heard it.
                let held = e.pressed_button == Some(MouseButton::Left);
                it.update(cx, |f, cx| if held { f.drag_to(e.position, cx) } else { f.drop_it(cx) });
            });
            w.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| if phase.capture() { me.update(cx, |f, cx| f.drop_it(cx)) });
        }).absolute().size_0())
    }
    fn menu(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        let (me, small, sized, choosing) = (cx.entity(), self.kept.small.is_some(), *self.sized() != (None, None), self.choosing);
        let (inner, gear, shrinks, paged) = (self.popups.clone(), self.body.has_settings(), small || self.body.shrinks(), self.page.is_some());
        self.popups.update(cx, |p, cx| p.show("window-menu", at, cx, move |_, _| {
            let tell = |f: fn(&mut Frame, &mut Context<Frame>)| { let me = me.clone(); on(move |(), _: &mut Window, cx: &mut App| me.update(cx, |it, cx| f(it, cx))) };
            let mut all = vec![];
            if shrinks { all.push(if small { item("Restore Window", tell(|f, cx| f.small(false, cx))).sign('\u{f2d0}') } else { item("Minimize Window", tell(|f, cx| f.small(true, cx))).sign('\u{f068}') }.into()) }
            // A page alone is gone once it's shut, so there is nothing to have back.
            if !paged { all.push(item("Hide Window", tell(|f, cx| f.shut(true, cx))).sign('\u{f00d}').into()) }
            if gear { all.push(item("Edit", tell(|_, cx| cx.emit(FrameEvent::Settings))).sign('\u{f013}').into()) }
            if !small { all.push(item(if choosing { "Done Choosing Anchor" } else { "Choose Anchor Corner" }, tell(|f, cx| { f.choosing = !f.choosing; cx.notify() })).sign('\u{f13d}').into()) }
            if sized && !small { all.push(item("Reset Size", tell(|f, cx| f.own_size(cx))).sign('\u{f0e2}').into()) }
            menu(&inner, all)
        }));
    }
    fn key(&mut self, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        if self.kept.small.is_some() { return }
        let (k, focus) = (&e.keystroke, self.body.focus(cx));
        let plain = !k.modifiers.control && !k.modifiers.alt && !k.modifiers.platform;
        if k.key == "tab" && plain { walk(&focus, k.modifiers.shift, w, cx); return cx.stop_propagation() }
        if typing(w) {
            // Down leaves the search box for the rows. They hear it as typed there, so it's the first of them.
            let from = k.key == "down" && plain && !k.modifiers.shift && self.body.search_box(cx).is_some_and(|f| f.read(cx).is_focused(w));
            if from && self.body.clone().key(e, w, cx) { w.focus(&focus, cx); return cx.stop_propagation() }
            // Out of any other box of one line to the first row, unless a list under it is open.
            if k.key == "down" && plain && !k.modifiers.shift && typing_words(w) && !any_open(cx) && w.arrow_row(&focus, true, true, cx) { cx.stop_propagation() }
            return
        }
        if k.key == "/" && plain && let Some(field) = self.body.search_box(cx) {
            let at = field.read(cx).focus_handle(cx);
            w.focus(&at, cx);
            field.update(cx, Field::select_all_text);
            return cx.stop_propagation()
        }
        // Enter and Space are the button's that has the keyboard: gpui clicks it when the key comes up.
        let on_button = !focus.is_focused(w) && focus.contains_focused(w, cx);
        if on_button && plain && !k.modifiers.shift && matches!(k.key.as_str(), "enter" | "space") { return cx.stop_propagation() }
        if self.body.clone().key(e, w, cx) {
            // From the header just clicked into the rows: Enter is the row's from here.
            if on_button && matches!(k.key.as_str(), "up" | "down") { w.focus(&focus, cx) }
            return cx.stop_propagation()
        }
        // No table there: over whatever is a row.
        if plain && !k.modifiers.shift && matches!(k.key.as_str(), "up" | "down") && w.arrow_row(&focus, k.key == "down", false, cx) { cx.stop_propagation() }
    }

    // ---- drawing ----

    fn bar(&self) -> f32 { if self.body.options() { OPTIONS_BAR } else { BAR } }
    /// The bar of the app's own window: the Options header, dark letters on its bright plaque.
    fn options_title(&self, head: &mut Head, cx: &mut Context<Self>) -> AnyElement {
        let set = woke_ui::look::art(self.poe2);
        let words = self.words(head);
        let right = if set == art::Set::Poe2 { 14. } else { 10. };
        let letters = |up: f32, ink: Rgba| div().absolute().top(px(up)).left_0().right_0().h(px(OPTIONS_BAR - 2.)).flex().items_center().justify_center().whitespace_nowrap().label(XL * 1.2).spaced(0.06).text_color(ink).child(words.clone());
        let ends = div().absolute().top(px((OPTIONS_BAR - 22.) / 2.)).right(px(right)).h(px(22.)).flex().items_center().gap(px(54. - right)).children(std::mem::take(&mut head.buttons))
            .child(div().placed("close").cursor_pointer().child(woke_ui::parts::bits::close_coin(set)).tooltip(tip("Close")).on_click(cx.listener(|f, _, _, cx| f.shut(false, cx))));
        div().placed("title").absolute().top_0().left_0().right_0().h(px(OPTIONS_BAR))
            .child(canvas(|_, _, _| (), move |b, _, w, _| { art::title_bar(w, set, b); art::options_crest(w, set, point(b.center().x, b.center().y - px(1.))) }).absolute().size_full())
            .child(letters(1., ca(0xffecbe, 0.35))).child(letters(0., c(0x2a1a0b)))
            .on_mouse_down(MouseButton::Left, cx.listener(move |f, e: &MouseDownEvent, _, cx| { cx.stop_propagation(); if e.click_count == 1 { f.grab(None, e.position * f.zoom(cx) as f32, cx) } }))
            .child(ends.on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()))
            .into_any_element()
    }
    /// Its own name, unless the player gave it another: settings keep the name it had, in other capitals, from before.
    fn words(&self, head: &mut Head) -> SharedString { head.title.take().filter(|t| !t.eq_ignore_ascii_case(self.spec.title)).unwrap_or_else(|| self.spec.title.into()) }
    fn title(&self, head: &mut Head, bar: f32, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let (set, small) = (woke_ui::look::art(self.poe2), self.kept.small.is_some());
        let words = self.words(head);
        let picture_of = head.picture.take().or(self.spec.picture.map(SharedString::from));
        // The dark socket of the bar's right end, which the close coin has to itself: the buttons end before the carving.
        let right = if set == art::Set::Poe2 { 14. } else { 10. };
        let gear = !small && self.body.has_settings();
        let ends = div().flex().flex_none().items_center().gap(px(6.))
            .children(gear.then(|| div().placed("settings").flex().items_center().justify_center().size(px(22.)).cursor_pointer().text_color(STEEL).hover(|s| s.text_color(STEEL_LIT)).child(icon('\u{f013}', XS)).tooltip(tip("Edit")).on_click(cx.listener(|_, _, _, cx| cx.emit(FrameEvent::Settings)))))
            .children((!small && self.body.pins()).then(|| {
                let on = self.kept.pinned;
                div().placed("pin").flex().items_center().justify_center().size(px(22.)).cursor_pointer().text_color(if on { ACCENT } else { STEEL }).hover(|s| s.text_color(STEEL_LIT)).child(icon('\u{f08d}', XS))
                    .tooltip(tip(if on { "Pinned: stays open while you play\n[[Click]] to unpin" } else { "Pin: stay open when you go back to the game" })).on_click(cx.listener(|f, _, _, cx| f.pin(cx)))
            }))
            .children((small || self.body.shrinks()).then(|| div().placed("small").flex().items_center().justify_center().size(px(22.)).cursor_pointer().text_color(STEEL).hover(|s| s.text_color(STEEL_LIT)).child(icon(if small { '\u{f2d0}' } else { '\u{f068}' }, XS)).tooltip(tip(if small { "Restore" } else { "Minimize" })).on_click(cx.listener(move |f, _, _, cx| f.small(!small, cx)))));
        let close = div().absolute().top(px(7.)).right(px(right)).child(div().placed("close").cursor_pointer().child(woke_ui::parts::bits::close_coin(set)).tooltip(tip("Close")).on_click(cx.listener(|f, _, _, cx| f.shut(false, cx))));
        let (clear, measure) = measured("ends", 22., w, cx);
        let wide = spaced_width(&words, LABEL, SPACED, f32::from(LG) * gpui::text_scale(), w);
        if !small { spare(head, bar - 52. - wide - TIGHT - 8. - 28. * (usize::from(gear) + usize::from(self.body.pins()) + usize::from(self.body.shrinks())) as f32) }
        let own = (!small).then(|| self.head(head));
        // The crest stands in the middle where it has the room beside the carved ends and the buttons (title-fit.ts).
        let cap = if set == art::Set::Poe1 { 33. } else { 85. };
        let crest = !small && (wide + 12.) / 2. + cap <= bar / 2. - (CARVED + clear + if clear > 0. { 6. } else { 0. }).max(80.) - 8.;
        let ends = div().absolute().top(px(7.)).right(px(if crest { CARVED } else { TIGHT })).h(px(22.)).flex().items_center().gap(px(6.)).child(measure).children(own).child(ends);
        let title = if crest {
            // The picture stands in the crest's dome.
            let up = if set == art::Set::Poe1 { 20. } else { 25. };
            div().absolute().top_0().left_0().right_0().h(px(BAR)).flex().items_center().justify_center().label(LG).spaced(SPACED).text_color(c(0xf3e2bd)).child(shaded(words))
                .children(picture_of.map(|p| div().absolute().top(px(BAR / 2. - 1. - up - 11.)).left_0().right_0().flex().justify_center().child(item_picture(&p, 22.))))
        } else {
            div().absolute().top_0().left(px(52.)).right(px(TIGHT + clear + 8.)).h(px(BAR)).flex().items_center().label(LG).spaced(SPACED).text_color(c(0xe7d3a8)).child(div().min_w_0().truncate().child(words))
        };
        let paint = canvas(|_, _, _| (), move |b, _, w, _| {
            art::title_bar(w, set, b);
            if crest { art::crest(w, set, bounds(point(b.center().x - px(wide / 2.), b.origin.y + px(14.)), size(px(wide), px(10.)))) }
        }).absolute().size_full();
        let busy = head.busy && !small;
        div().placed("title").absolute().top_0().left_0().right_0().h(px(BAR)).child(paint).child(title)
            .when(small || self.body.shrinks(), |d| d.tooltip(tip_acts(if small { "Restore" } else { "Minimize" }, vec![(Act::Twice, "".into())], None)))
            .on_mouse_down(MouseButton::Left, cx.listener(move |f, e: &MouseDownEvent, _, cx| {
                cx.stop_propagation();
                // Heard in its own pixels.
                if e.click_count == 2 { f.small(!small, cx) } else { f.grab(None, e.position * f.zoom(cx) as f32, cx) }
            }))
            .children([ends, close].map(|d| d.on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())))
            .children(busy.then(|| {
                let (still, line) = (cx.reduce_motion(), div().absolute().top_0().bottom_0().bg(ACCENT));
                div().absolute().bottom(px(-1.)).left(px(INSET)).right(px(INSET)).h(px(2.)).overflow_hidden().child(if still { line.left_0().right_0().opacity(0.5).into_any_element() } else {
                    line.w(relative(0.35)).with_animation("loading", Animation::new(Duration::from_millis(1300)).repeat().with_easing(ease_in_out), |d, t| d.left(relative(-0.35 + 1.35 * t))).into_any_element()
                })
            }))
            .into_any_element()
    }
    /// What the tool has at the bar's end.
    fn head(&self, head: &mut Head) -> Div {
        let now = woke_base::time::now_ms();
        let age = head.updated.and_then(|(at, age)| {
            let mins = (now - at).max(0) / 60_000;
            if mins < age.fresh && !head.busy { return None }
            let ink = if head.busy || mins < age.fresh { UP } else if mins < age.old { WARN } else { FAINT };
            let words = if head.busy { "refreshing".to_string() } else { ago(mins) };
            Some(div().placed("age").flex().flex_none().items_center().gap(px(4.)).num(XS).text_color(if mins < age.old { DIM } else { FAINT }).whitespace_nowrap()
                .child(div().size(px(6.)).rounded_full().bg(ink)).child(words).tooltip(tip(format!("Data from {}", woke_clock::date_and_time(at)))))
        });
        div().flex().flex_none().items_center().gap(px(6.))
            .children(std::mem::take(&mut head.lights).into_iter().enumerate().map(|(i, (ink, says))| div().placed(("light", i)).flex_none().size(px(8.)).rounded_full().bg(ink).tooltip(tip(says))))
            .children(age)
            .children(head.hotkey.take().filter(|k| !k.is_empty()).map(|k| div().placed("opens").child(keys(&k)).tooltip(tip(format!("Opens with {k}")))))
            .child(help("window-keys", "Keys and mouse in this window", std::mem::take(&mut head.keys).into_iter().chain(self.body.shrinks().then_some(("Double-click", "On the title: minimize"))).collect()))
            .children(std::mem::take(&mut head.buttons))
    }
    fn edges(&self, cx: &mut Context<Self>) -> [Stateful<Div>; 8] {
        use CursorStyle::{ResizeLeftRight as ACROSS, ResizeUpDown as DOWN, ResizeUpLeftDownRight as FALLS, ResizeUpRightDownLeft as RISES};
        let [left, right, top, bottom, top_left, top_right, low @ ..] = edges(cx.listener(|f, (by, e): &(Sides, MouseDownEvent), _, cx| f.grab(Some(*by), e.position, cx)), [ACROSS, DOWN, FALLS, RISES]);
        let [low_left, low_right] = low.map(|d| d.tooltip(tip_acts("Resize", vec![(Act::Drag, "".into()), (Act::Right, "Reset, on the window".into())], None)));
        [left, right, top, bottom, top_left, top_right, low_left, low_right]
    }
    /// The nine points it can be held by. A press on one holds it there, and moves it.
    fn holds(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        HOLDS.iter().filter(|_| self.choosing).filter_map(|name| {
            let hold = Hold::read(name)?;
            let lit = hold == self.kept.anchor.hold;
            Some(div().placed(*name).absolute().left(relative(hold.x as f32)).top(relative(hold.y as f32)).ml(px(-8.)).mt(px(-8.)).size(px(16.)).rounded_full().border_2().border_color(GOLD_HI).bg(if lit { ACCENT } else { c(0x14100b) }).cursor_pointer().occlude()
                .tooltip(tip(if lit { "It is held here: it grows away from this point" } else { "Hold it here" }))
                .on_mouse_down(MouseButton::Left, cx.listener(move |f, e: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    f.kept.anchor = Anchor::of(hold, start_of(f.drawn.get()), f.screen);
                    cx.emit(FrameEvent::Kept);
                    f.grab(None, e.position, cx);
                })).into_any_element())
        }).collect()
    }
    /// Over the window's foot. A window of a few rows would have its only ones under it, so there it
    /// stands below the window, or above where the screen ends. `high`: the window, in its own pixels.
    fn note_drawn(&self, high: f64, (over, under): (f64, f64), cx: &mut Context<Self>) -> Option<Div> {
        let n = self.note.as_ref()?;
        let undo = n.undo.is_some().then(|| undo_word("note-undo").on_click(cx.listener(|f, _, w, cx| { f.undo_note(w, cx); })));
        let door = n.door.clone().map(|(word, go)| div().placed("note-door").relative().flex_none().px(px(4.)).text_color(ACCENT).font_weight(gpui::FontWeight::SEMIBOLD).cursor_pointer().hover(|s| s.underline()).child(word)
            .on_click(cx.listener(move |f, _, w, cx| { f.note = None; cx.notify(); let go = go.clone(); w.defer(cx, move |w, cx| go((), w, cx)); })));
        let (cell, me) = (self.noted.clone(), cx.entity().downgrade());
        // A page of a window behind it makes way for it, its border too.
        let told = canvas(move |b, w, cx| { let b = b.map(|v| v * w.zoom()); if cell.replace(b) != b { w.defer(cx, move |_, cx| { let _ = me.update(cx, |_, cx| cx.notify()); }) } }, |_, _, _, _| ()).absolute().top_0().left_0().size_full();
        let place = div().absolute().left(px(INSET)).right(px(INSET)).flex().justify_center();
        let place = if high >= SHORT || over.max(under) < NOTE_ROOM { place.bottom(px(20.)) } else if under >= NOTE_ROOM { place.top(relative(1.)).pt(px(4.)) } else { place.bottom(relative(1.)).pb(px(24.)) };
        Some(place.child(note(n.text.clone(), undo).children(door).placed("note").occlude().child(div().absolute().inset_0().child(crate::site::over()).child(told))))
    }
}
/// The title bar's own buttons, and the space between a title's letters.
const STEEL: Rgba = c(0xb39a73);
const STEEL_LIT: Rgba = c(0xf0dcb2);
const SPACED: f32 = 0.04;
/// The row under the frame, with the gap over it.
fn under() -> f32 { UNDER_GAP + 24. * gpui::text_scale() }
const UNDER_GAP: f32 = 4.;
/// How much of the title bar's right end is carved: nothing but the close coin stands there.
const CARVED: f32 = 76.;
/// How far from the end the buttons stand where the crest has no room (poe-frame.css, `data-title-tight`).
const TIGHT: f32 = 62.;
/// In a bar too narrow for all of it the title stays readable: the key goes first, then the age.
fn spare(head: &mut Head, room: f32) {
    let needs = |h: &Head| 26. + 14. * h.lights.len() as f32 + 26. * h.buttons.len() as f32
        + if h.updated.is_some() || h.busy { 62. } else { 0. } + h.hotkey.as_ref().filter(|k| !k.is_empty()).map_or(0., |k| 9. * k.len() as f32 + 6.);
    if needs(head) > room { head.hotkey = None }
    if needs(head) > room { head.updated = None }
}
fn ago(mins: i64) -> String { match mins { 0 => "a moment".into(), m if m < 60 => format!("{m}m"), m if m < 1440 => format!("{}h", m / 60), m => format!("{}d", m / 1440) } }

/// The deeper shadow of a window that the mouse carries (`[data-w-lifted]`), under it. `z`: its size.
pub fn lifted(z: f32) -> Div {
    div().absolute().inset_0().rounded(px(4. * z)).shadow([(14., 32., 0.65), (3., 8., 0.5)].map(|(down, soft, dark)| shadow(0., down * z, soft * z, 0., ca(0, dark), false)).to_vec())
}
/// What sizes a window: thin strips along its sides, the corners over them. For any that stands like these.
pub fn edges(grab: impl Fn(&(Sides, MouseDownEvent), &mut Window, &mut App) + 'static, [across, down, falls, rises]: [CursorStyle; 4]) -> [Stateful<Div>; 8] {
    let grab = Rc::new(grab);
    let edge = |id: &'static str, x: i8, y: i8, cursor: CursorStyle| { let grab = grab.clone(); div().id(id).absolute().occlude().cursor(cursor).on_mouse_down(MouseButton::Left, move |e, w, cx| { cx.stop_propagation(); grab(&(Sides { x, y }, e.clone()), w, cx) }) };
    [
        edge("left", -1, 0, across).left_0().top(px(14.)).bottom(px(14.)).w(px(6.)),
        edge("right", 1, 0, across).right_0().top(px(14.)).bottom(px(14.)).w(px(6.)),
        edge("top", 0, -1, down).top_0().left(px(14.)).right(px(14.)).h(px(5.)),
        edge("bottom", 0, 1, down).bottom_0().left(px(14.)).right(px(14.)).h(px(6.)),
        // Beside the title bar's buttons, not over them.
        edge("top-left", -1, -1, falls).left_0().top_0().size(px(10.)),
        edge("top-right", 1, -1, rises).right_0().top_0().size(px(7.)),
        edge("bottom-left", -1, 1, rises).left_0().bottom_0().size(px(14.)),
        edge("bottom-right", 1, 1, falls).right_0().bottom_0().size(px(14.)),
    ]
}
/// Two short lines across each lower corner, while the mouse is on the window: it can be sized there.
/// The last thing in the window, over all that takes the mouse in it.
pub fn grips() -> impl IntoElement {
    canvas(|b, w, _| w.insert_hitbox(b, HitboxBehavior::Normal), |b, hit, w, _| {
        let over = hit.is_hovered(w);
        w.on_mouse_event(move |_: &MouseMoveEvent, phase, w, _| if phase.capture() && hit.is_hovered(w) != over { w.refresh() });
        if !over { return }
        for (corner, way) in [(b.bottom_left(), 1.), (b.bottom_right(), -1.)] {
            for long in [10.8, 5.5] {
                let mut line = PathBuilder::stroke(px(1.7));
                line.move_to(corner + point(px(way), px(-1. - long)));
                line.line_to(corner + point(px(way * (1. + long)), px(-1.)));
                if let Ok(line) = line.build() { w.paint_path(line, Hsla::from(LINE_STRONG)) }
            }
        }
    }).absolute().inset_0()
}

impl Render for Frame {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        woke_ui::look::draws(self.poe2);
        let s = screen_of(window);
        self.screen = s;
        let z = self.zoom(cx);
        let beside = if self.kept.small.is_some() { None } else { self.body.clone().beside(window, cx) };
        let mut head = self.body.clone().head(window, cx);
        if self.kept.small.is_some() { head = Head { title: head.title, ..Head::default() } }
        self.wider = head.wider;
        self.beside = beside.as_ref().map(|(b, room)| (b.width.into(), b.tall.into(), *room as usize));
        if let Some(w) = head.width { self.spec.width = w }
        self.page = self.body.page(cx).map(|(w, h)| (w.into(), h.into()));
        let under = if self.kept.small.is_some() { None } else { self.body.clone().row_under(window, cx) };
        self.under = if under.is_some() { f64::from(self::under()) * z } else { 0. };
        let (w, h, high) = self.size(s, z);
        // The row under the frame has its room in the height the window may have.
        let (high, h) = (high - self.under, h.map(|h| h.min(high - self.under)));
        let was = self.drawn.get().size.height;
        let known = h.map_or(f64::from(f32::from(was)), |h| h + self.under);
        let a = self.kept.anchor;
        let at = standing(a, (w, known), s);
        let (small, own) = (self.kept.small.is_some(), |v: f64| px((v / z) as f32));
        let set = woke_ui::look::art(self.poe2);
        let busy = head.busy;
        let title = if self.body.options() && self.kept.small.is_none() { self.options_title(&mut head, cx) } else { self.title(&mut head, (w / z) as f32, window, cx) };
        let focus = self.body.focus(cx);
        let inside = div().placed(self.kind).track_focus(&focus).on_key_down(cx.listener(Self::key)).relative().flex().flex_col().w(own(w)).map(|d| match h {
            Some(h) => d.h(own(h)),
            // Rows that are on their way don't make it jump.
            None => d.max_h(own(high)).when(busy, |d| d.min_h(own((f64::from(f32::from(was)) - self.under).min(high)))),
        }).text_color(FG).body(MD)
            .on_mouse_down(MouseButton::Right, cx.listener(|f, e: &MouseDownEvent, w, cx| { cx.stop_propagation(); if !price::units_menu(e.position, &f.popups, cx) && !typing(w) { f.menu(e.position, cx) } }))
            .capture_any_mouse_down(|_, _, _| price::forget());
        let note = self.note_drawn((known - self.under) / z, (at.top / z, (s.h - at.top - known) / z), cx).filter(|_| !small);
        let note = moves::come_and_go("note", self.note.as_ref().zip(note).map(|(n, el)| moves::note(n.n, el)).into_iter().collect(), window, cx);
        let inside = if small { inside.bg(PANEL_SOLID).child(title).child(self.popups.clone()) } else {
            inside.border_1().border_color(c(0)).child(crate::site::inside(Some(cx.entity_id())))
                .child(art::floor(set))
                .child(div().flex().flex_col().flex_1().min_h_0().mt(px(self.bar())).mx(px(INSET)).mb(px(INSET)).overflow_hidden().when(!self.body.options(), |d| d.bg(woke_ui::look::VEIL)).map(|d| match beside {
                    None => d.child(gpui::selectable("words", self.body.view())),
                    Some((b, room)) => {
                        let list = self.parts((b.width.into(), room as usize), s, z)[0];
                        d.flex_row().child(div().flex().flex_col().flex_none().min_h_0().w(own(list) - px(2. * INSET + 2.)).child(gpui::selectable("words", self.body.view())))
                            .child(div().placed("beside").flex().flex_col().flex_1().min_w_0().min_h_0().border_l_1().border_color(LINE_STRONG).child(gpui::selectable("beside-words", b.view)))
                    }
                }))
                .child(canvas(|_, _, _| (), move |b, _, w, _| if let Some(img) = set.get("frame") { art::frame(w, &img, b, 44., set.frame_width()) }).absolute().size_full())
                .child(title)
                .children(self.next_time.as_ref().map(|n| div().absolute().top(px(self.bar() + 4.)).right(px(6.)).flex().items_center().gap(px(5.)).px(px(8.)).py(px(3.)).bg(PANEL_2).border_1().border_color(LINE_STRONG).rounded(px(2.)).body(XS).whitespace_nowrap().child(crate::site::over()).child("Next time:").child(keys(&n.0)).child(n.1)))
                .children(note).child(crate::site::inside(None)).child(self.popups.clone())
        };
        let (cell, me, raised) = (self.drawn.clone(), cx.entity().downgrade(), cx.entity().downgrade());
        let measure = canvas(move |b, w, cx| if cell.replace(b) != b {
            // Held by its middle or its foot it stands elsewhere now, and what lies under it is told where it is.
            w.defer(cx, move |_, cx| { let _ = me.update(cx, |_, cx| cx.notify()); });
        }, |_, _, _, _| ()).absolute().top_0().left_0().size_full();
        let foot = h.is_none() && a.hold.y == 1. && at.top > 0.;
        let carried = self.drag.is_some_and(|d| d.moving && d.by.is_none());
        let window = div().absolute().left(px(at.left as f32)).map(|d| if foot { d.bottom(px((s.h * (1. - a.y / 100.)).max(0.) as f32)) } else { d.top(px(at.top as f32)) }).occlude()
            // A tool with a step back takes the press for itself, and then letting go does nothing more.
            .capture_any_mouse_down(cx.listener(|f, _, _, _| f.back_free = false))
            .on_mouse_down(BACK, cx.listener(|f, _, _, cx| { cx.stop_propagation(); f.back_free = true }))
            .on_mouse_up(BACK, cx.listener(|f, _, _, cx| { cx.stop_propagation(); if std::mem::take(&mut f.back_free) { cx.emit(FrameEvent::Back) } }))
            // Lifted off the others while it's moved.
            .when(carried, |d| d.rounded(px(4.)).shadow(vec![shadow(0., 14., 32., 0., ca(0, 0.65), false), shadow(0., 3., 8., 0., ca(0, 0.5), false)]))
            // Its height isn't known before it was drawn once, and with that its place.
            .when(h.is_none() && was == px(0.) && a.hold.y != 0., |d| d.opacity(0.))
            .child(div().relative().child(if self.body.options() { woke_ui::look::own_panel(z as f32, inside) } else { woke_ui::look::panel(z as f32, inside) })
                .when(!small, |d| d.children(self.edges(cx)).child(grips())))
            .children(under.map(|u| woke_ui::look::panel(z as f32, div().w(own(w)).h(px(self::under())).pt(px(UNDER_GAP)).flex().flex_col().justify_center().text_color(FG).child(u))))
            .child(measure).children(self.holds(cx)).children(self.ears(cx))
            .child(pressed(move |w, cx| { let _ = raised.update(cx, |f, cx| {
                cx.emit(FrameEvent::Raised);
                // What was pressed may take the keyboard after this.
                let focus = f.body.focus(cx);
                if !focus.contains_focused(w, cx) { w.focus(&focus, cx) }
            }); }));
        window
    }
}
