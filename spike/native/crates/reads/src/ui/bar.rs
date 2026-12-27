//! The runes you carry, in a row over the game while you're in the map they were taken in.
//! Clicks go through it to the game: the overlay's window says what the mouse is over
//! (`mouse_over`), and with that a tooltip is up at once and the player's own key takes the
//! rune off. With the overlay open it can be dragged, and a click takes a rune off.
use super::solver::square;
use crate::solver::{Do, Slot, Solver, State};
use futures::StreamExt;
use gpui::{AnyElement, Bounds, Context, CursorStyle, DevicePixels, EventEmitter, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, Render, Size, Window, bounds, canvas, div, point, prelude::*, px, size};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use woke_dock::Shared;
use woke_dock::play::row::{Place, Row};
use woke_feature::Handle;
use woke_ui::parts::bits::keys;
use woke_ui::parts::look::*;
use woke_ui::places::Placed as _;
use woke_ui::widgets::tip_frame;

/// A rune on it and where that is, in the window's real pixels. `id` is for the overlay's window; none is the icons'.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BarPlace { pub id: u32, pub at: Bounds<DevicePixels> }
#[derive(Clone, Debug, PartialEq)]
pub enum BarEvent {
    /// Whether it's to be on the screen.
    Shows(bool),
    /// All of it with a tooltip's place, and its runes. None while it isn't drawn.
    At(Vec<Bounds<DevicePixels>>, Vec<BarPlace>),
}

/// Where its runes' ids start.
const RUNES: u32 = 0x5000_0000;
/// The same with the mouse on one: up there they stay while Alt is held to look at the game
/// (crates/app/src/touch.rs, KEPT). The key that takes a rune off has Alt in it.
const HELD: u32 = 0x7800_0000;
const MOST: u32 = 0x1000;

const GAP: f32 = 4.;
/// Between it and the icons.
const OFF: f32 = 7.;
/// The mouse goes so far before it's a drag, not a click.
const DRAG_FROM: f32 = 4.;

struct Grab { /** From its top's middle to the mouse. */ off: Point<Pixels>, from: Point<Pixels>, moving: bool, rune: Option<String> }
pub struct Bar {
    of: Handle<Solver>,
    settings: Shared,
    /// The game is there and nothing has the screen to itself; the overlay is open.
    free: bool,
    open: bool,
    /// The marks are off the screen, as it is read.
    away: Rc<dyn Fn(&gpui::App) -> bool>,
    shows: bool,
    /// Which of its runes the mouse is on.
    over: Option<usize>,
    /// The same as the overlay's window last said it; it says so only when that changes.
    heard: Option<usize>,
    grab: Option<Grab>,
    /// Dragged there in this run, till the settings say so too.
    dragged: Option<(f32, f32)>,
    /// As it was drawn last, in the window's own pixels; its runes, in real ones; and what was told of them.
    drawn: Rc<Cell<Bounds<Pixels>>>,
    whole: Rc<RefCell<Vec<Bounds<DevicePixels>>>>,
    runes: Rc<RefCell<Vec<Bounds<DevicePixels>>>>,
    told: (Vec<Bounds<DevicePixels>>, Vec<BarPlace>),
}
impl EventEmitter<BarEvent> for Bar {}

impl Bar {
    pub fn new(of: Handle<Solver>, settings: Shared, away: Rc<dyn Fn(&gpui::App) -> bool>, cx: &mut Context<Self>) -> Bar {
        let mut rings = of.watch();
        cx.spawn(async move |this, cx| while rings.next().await.is_some() { if this.update(cx, |b, cx| b.look(cx)).is_err() { break } }).detach();
        Bar { of, settings, free: false, open: false, away, shows: false, over: None, heard: None, grab: None, dragged: None, drawn: Rc::default(), whole: Rc::default(), runes: Rc::default(), told: (vec![], vec![]) }
    }
    /// `free`: the game is there, and nothing of ours has the screen to itself.
    pub fn state(&mut self, free: bool, open: bool, cx: &mut Context<Self>) {
        // Who says where the mouse is changes with it.
        if std::mem::replace(&mut self.open, open) != open {
            self.let_go();
            self.over = self.heard.filter(|_| !open);
            cx.notify();
        }
        self.free = free;
        self.look(cx);
    }
    pub fn shows(&self) -> bool { self.shows }
    /// The mouse is on one of its runes.
    pub fn is_over(&self) -> bool { self.over.is_some() }

    /// What it shows may be another.
    fn look(&mut self, cx: &mut Context<Self>) {
        let s = self.of.state();
        if self.dragged.is_some() && self.grab.is_none() && s.as_ref().is_some_and(|s| s.bar_at == self.dragged) { self.dragged = None }
        let shows = self.free && s.is_some_and(|s| s.bar);
        if shows || self.shows { cx.notify() }
        if std::mem::replace(&mut self.shows, shows) == shows { return }
        if !shows { self.let_go(); self.over = None; self.tell(vec![], vec![], cx) }
        cx.emit(BarEvent::Shows(shows));
    }
    /// Its end wasn't heard: where it was dragged is its place all the same.
    fn let_go(&mut self) {
        if self.grab.take().is_some_and(|g| g.moving) && let Some((x, y)) = self.dragged { self.of.act(Do::Place(x, y)) }
    }
    fn tell(&mut self, all: Vec<Bounds<DevicePixels>>, runes: Vec<BarPlace>, cx: &mut Context<Self>) {
        let now = (all, runes);
        if now != self.told { self.told = now.clone(); cx.emit(BarEvent::At(now.0, now.1)) }
    }
    /// Everything the mouse is over while the game has it, by its ids.
    pub fn mouse_over(&mut self, ids: &[u32], cx: &mut Context<Self>) {
        let mine = |id: &u32| [RUNES, HELD].iter().find_map(|from| id.checked_sub(*from).filter(|n| *n < MOST));
        // An icon's card may lie over it.
        let covered = ids.iter().any(|id| mine(id).is_none());
        self.heard = ids.iter().find_map(mine).map(|n| n as usize).filter(|_| !covered);
        if !self.open { self.hover(self.heard.filter(|_| self.shows), cx) }
    }
    fn hover(&mut self, on: Option<usize>, cx: &mut Context<Self>) { if std::mem::replace(&mut self.over, on) != on { cx.notify() } }
    /// The player's key: takes off the rune under the mouse. False: there is none.
    pub fn take_off(&mut self, _: &mut Context<Self>) -> bool {
        if self.open || !self.shows { return false }
        let Some(id) = self.over.and_then(|i| Some(self.of.state()?.carried.get(i)?.id.clone())) else { return false };
        self.of.act(Do::Off(id));
        true
    }

    fn drag_to(&mut self, to: Point<Pixels>, screen: Size<Pixels>, cx: &mut Context<Self>) {
        let size = self.drawn.get().size;
        let Some(g) = &mut self.grab else { return };
        if !g.moving && f32::from(to.x - g.from.x).hypot(f32::from(to.y - g.from.y)) < DRAG_FROM { return }
        g.moving = true;
        self.dragged = Some(share(to - g.off, size, screen));
        self.over = None;
        cx.notify();
    }
    fn drop(&mut self, cx: &mut Context<Self>) {
        match (self.grab.take(), self.dragged) {
            (Some(Grab { moving: true, .. }), Some((x, y))) => self.of.act(Do::Place(x, y)),
            (Some(Grab { rune: Some(id), .. }), _) => self.of.act(Do::Off(id)),
            _ => {}
        }
        cx.notify();
    }
    /// The mouse, wherever it goes while the bar is held.
    fn ears(&self, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        self.grab.as_ref()?;
        let me = cx.entity().downgrade();
        Some(canvas(|_, _, _| (), move |_, _, w, _| {
            let it = me.clone();
            w.on_mouse_event(move |e: &MouseMoveEvent, phase, w, cx| if phase.capture() {
                let held = e.pressed_button == Some(MouseButton::Left);
                let _ = it.update(cx, |b, cx| if held { b.drag_to(e.position, w.viewport_size(), cx) } else { b.drop(cx) });
            });
            w.on_mouse_event(move |e: &MouseUpEvent, phase, _, cx| if phase.capture() && e.button == MouseButton::Left { let _ = me.update(cx, |b, cx| b.drop(cx)); });
        }).absolute().size_full())
    }

    fn rune(&self, i: usize, r: &Slot, names: bool, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let runes = self.runes.clone();
        let id = r.id.clone();
        square(r).when(names && r.colour.is_some(), |d| d.gap(px(3.)).pl(px(3.)).pr(px(7.)).child(div().flex_none().label(LG).whitespace_nowrap().text_color(FG).child(r.name.clone())))
            .when(self.open, |d| d.cursor_pointer().hover(|s| s.bg(PANEL_2))
                .on_hover(cx.listener(move |b, on: &bool, _, cx| if !*on && b.over == Some(i) { b.hover(None, cx) }))
                // Not by its coming: after a drag, or from before the overlay opened, it's there already.
                .on_mouse_move(cx.listener(move |b, _: &MouseMoveEvent, _, cx| if b.open && b.grab.is_none() { b.hover(Some(i), cx) }))
                .on_mouse_down(MouseButton::Left, cx.listener(move |b, _: &MouseDownEvent, _, _| b.grab = Some(Grab { off: Point::default(), from: Point::default(), moving: false, rune: Some(id.clone()) }))))
            // Laid out in their order.
            .child(canvas(move |b, w, _| runes.borrow_mut().push(real(b, w)), |_, _, _, _| ()).absolute().inset_0())
    }
    fn tooltip(&self, s: &State, screen: Size<Pixels>) -> Option<AnyElement> {
        const WIDE: f32 = 340.;
        let i = self.over.filter(|_| self.grab.is_none())?;
        let (r, at, all) = (s.carried.get(i)?, *self.told.1.get(i)?, self.drawn.get());
        let zoom = self.told.0.first()?.size.width.0 as f32 / f32::from(all.size.width).max(1.);
        let middle = (at.at.origin.x.0 as f32 + at.at.size.width.0 as f32 / 2.) / zoom.max(0.1);
        let off = |d: gpui::Div| d.flex().items_center().gap(px(5.)).pt(px(6.)).text_color(DIM);
        let how = if self.open { Some(off(div()).child("Click: take it off")) } else { s.carry_key.as_ref().map(|k| off(div()).child(keys(k)).child("take it off")) };
        let left = (middle - WIDE / 2.).min(f32::from(screen.width) - WIDE).max(0.);
        let body = tip_frame().flex_none().max_w(px(320.)).debug_selector(|| "rune-tip".into()).child(div().child(r.title.clone())).children(how)
            // With its shadow.
            .child(canvas({ let whole = self.whole.clone(); move |b, w, _| whole.borrow_mut().push(real(b.dilate(px(24.)), w)) }, |_, _, _, _| ()).absolute().inset_0());
        let hung = div().absolute().left(px(left)).w(px(WIDE)).flex().justify_center().child(body);
        Some(if all.top() > screen.height * 0.4 { hung.bottom(screen.height - all.top() + px(OFF)) } else { hung.top(all.bottom() + px(OFF)) }.into_any_element())
    }
}

/// Its top's middle as shares of the screen, no edge outside of it.
fn share(to: Point<Pixels>, it: Size<Pixels>, screen: Size<Pixels>) -> (f32, f32) {
    let half = (it.width / 2. / screen.width).min(0.5);
    ((to.x / screen.width).min(1. - half).max(half), (to.y / screen.height).min(1. - it.height / screen.height).max(0.))
}
/// Its top left corner. Never dragged, it's above the icons, on their middle; under them where they're at the top.
fn corner(at: Option<(f32, f32)>, icons: Place, it: Size<Pixels>, screen: Size<Pixels>) -> Point<Pixels> {
    let inside = |v: Pixels, size: Pixels, all: Pixels| v.min(all - size).max(px(0.));
    let (x, y) = match at {
        Some((x, y)) => (screen.width * x - it.width / 2., screen.height * y),
        None => {
            let (x, y) = (screen.width * (icons.x as f32 / 100.), screen.height * (icons.y as f32 / 100.));
            let above = y - it.height - px(OFF);
            // The icons are 30 high, and 40 with what is around them.
            (if icons.centred { x - it.width / 2. } else { x }, if above > px(0.) { above } else { y + px(40. + OFF) })
        }
    };
    point(inside(x, it.width, screen.width), inside(y, it.height, screen.height))
}
fn real(b: Bounds<Pixels>, w: &Window) -> Bounds<DevicePixels> {
    let z = w.scale_factor();
    let (from, to) = (b.origin.map(|v| (f32::from(v) * z).floor() as i32), b.bottom_right().map(|v| (f32::from(v) * z).ceil() as i32));
    bounds(point(DevicePixels(from.x), DevicePixels(from.y)), size(DevicePixels(to.x - from.x), DevicePixels(to.y - from.y)))
}

impl Render for Bar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let screen = window.viewport_size();
        self.runes.borrow_mut().clear();
        self.whole.borrow_mut().clear();
        let s: Option<Arc<State>> = self.of.state().filter(|_| self.shows);
        // While the screen is read it's away, and so quickly back that nobody is told.
        let Some(s) = s.filter(|_| !(self.away)(cx)) else { return div() };
        let size = self.drawn.get().size;
        let at = corner(self.dragged.or(s.bar_at), Row::of(&self.settings.borrow()).place(), size, screen);
        let (drawn, whole) = (self.drawn.clone(), self.whole.clone());
        let bar = div().placed("carried-bar").absolute().left(at.x).top(at.y).flex().flex_none().items_center().gap(px(GAP)).p(px(GAP))
            .bg(ca(0x0a0806, 0.82)).border_1().border_color(FRAME).rounded(px(3.))
            // Its size isn't known before it's laid out once.
            .when(size.width == px(0.), |d| d.opacity(0.))
            .children(s.carried.iter().enumerate().map(|(i, r)| self.rune(i, r, s.names, cx)).collect::<Vec<_>>())
            .child(canvas(move |b, w, _| { drawn.set(b); whole.borrow_mut().push(real(b, w)) }, |_, _, _, _| ()).absolute().inset_0())
            .when(self.open, |d| d.occlude().cursor(CursorStyle::OpenHand).on_mouse_down(MouseButton::Left, cx.listener(|b, e: &MouseDownEvent, _, cx| {
                let it = b.drawn.get();
                // A rune under the mouse heard it first.
                let rune = b.grab.take().and_then(|g| g.rune);
                b.grab = Some(Grab { off: point(e.position.x - it.center().x, e.position.y - it.top()), from: e.position, moving: false, rune });
                cx.stop_propagation();
                cx.notify();
            })));
        let me = cx.entity().downgrade();
        let from = if self.over.is_some() && !self.open { HELD } else { RUNES };
        div().absolute().top_0().left_0().size_full().child(bar).children(self.tooltip(&s, screen)).children(self.ears(cx))
            // After the bar is laid out.
            .child(canvas(move |_, _, cx| { let _ = me.update(cx, |b, cx| {
                let runes = b.runes.borrow().iter().zip(from..).map(|(at, id)| BarPlace { id, at: *at }).collect();
                // Another size: drawn again, on its middle.
                if b.drawn.get().size != size { cx.notify() }
                let all = b.whole.borrow().clone();
                b.tell(all, runes, cx);
            }); }, |_, _, _, _| ()).absolute().size_0())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn wide(w: f32, h: f32) -> Size<Pixels> { size(px(w), px(h)) }
    #[test]
    fn it_stands_over_the_icons_and_stays_on_the_screen() {
        let (screen, it) = (wide(1000., 500.), wide(200., 40.));
        let icons = |x, y, centred| Place { x, y, centred, vertical: false };
        assert_eq!(corner(None, icons(50., 92., true), it, screen), point(px(400.), px(413.)));
        assert_eq!(corner(None, icons(20., 92., false), it, screen).x, px(200.));
        assert_eq!(corner(None, icons(97., 92., false), it, screen).x, px(800.));
        // No room over them.
        assert_eq!(corner(None, icons(50., 2., true), it, screen).y, px(57.));
        // Dragged, on that middle, whatever its size.
        assert_eq!(corner(Some((0.5, 0.2)), icons(50., 92., true), it, screen), point(px(400.), px(100.)));
        assert_eq!(corner(Some((0.5, 0.2)), icons(50., 92., true), wide(300., 40.), screen).x, px(350.));
        assert_eq!(share(point(px(-50.), px(900.)), it, screen), (0.1, 0.92));
        assert_eq!(share(point(px(500.), px(100.)), it, screen), (0.5, 0.2));
    }
}
