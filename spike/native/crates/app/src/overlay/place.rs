//! Where the window stands: beside the game's panel, or where the player
//! dragged it, and what the first checks' tour keeps.
use woke_base::place::Sides;
use super::{Checked, Open, Overlay, Shown};
use crate::paths;
use crate::platform::{self, Cmd, Rect};
use gpui::{Context, MouseButton, MouseMoveEvent, MouseUpEvent, Pixels, Point, canvas, prelude::*};
use serde::{Serialize, de::DeserializeOwned};
use woke_panel::Edge;
use woke_ui::tips;
use woke_price::frame::{Hints, DRAG_FROM, Floating, Position, Screen, Start, clamp_drag, floating, moved, resized};

/// The mouse is down on the title bar or an edge.
pub(super) struct Drag { pub edge: Edge, pub from: Point<Pixels>, pub start: Start, pub saved: Position, pub moving: bool, /** The loot filter's window, not the check's: by its title bar, or by which edges. */ pub loot: Option<Option<Sides>> }

/// A small file of the app's own folder. A damaged one is put aside, and `save` leaves one that couldn't be read alone.
pub(super) fn load<T: DeserializeOwned>(name: &str) -> Option<T> { woke_base::file::load(&paths::kept().join(name), |b| serde_json::from_slice(b).ok()) }
pub(super) fn save<T: Serialize>(name: &str, what: &T) { let _ = serde_json::to_vec(what).map(|b| woke_base::file::keep(&paths::kept().join(name), &b)); }
/// What the window's frame takes of its width.
const SIDES: f64 = 22.;
const FILE: &str = "window.json";
/// As today's app calls it (tour-steps.ts).
const TOUR: &str = "price-check-tour";
/// Never placed here: where today's app has it (`wokeWindow` in the settings).
pub(super) fn saved_place(todays: &serde_json::Value) -> Option<Position> {
    load::<Option<Position>>(FILE).unwrap_or_else(|| serde_json::from_value(todays.clone()).ok())
}

impl Overlay {
    pub(super) fn screen(&self) -> Screen { Screen { w: (self.rect.w as f32 / self.scale) as f64, h: (self.rect.h as f32 / self.scale) as f64 } }
    pub(super) fn standing(&self, right: bool) -> Floating {
        let screen = self.screen();
        // Its art keeps today's 22 pixels however big the rest is.
        let width = (f64::from(woke_panel::WIDTH) - SIDES) * f64::from(self.check_zoom()) + SIDES;
        if let Some(p) = &self.place { return floating(p, screen, width) }
        let gap = self.gap() as f64;
        Floating { left: if right { screen.w - gap - width } else { gap }, top: 0., width, height: None, right }
    }
    /// The window's place on the screen in real pixels.
    pub(super) fn area(&self, right: bool) -> Rect {
        let (f, scale) = (self.standing(right), self.scale as f64);
        let real = |v: f64| (v * scale) as i32;
        Rect { x: self.rect.x + real(f.left), y: self.rect.y + real(f.top), w: real(f.width), h: real(f.tallest(self.screen())) }
    }
    fn real(&self, b: gpui::Bounds<Pixels>) -> Rect {
        let real = |v: Pixels| (f32::from(v) * self.scale) as i32;
        Rect { x: self.rect.x + real(b.origin.x), y: self.rect.y + real(b.origin.y), w: real(b.size.width), h: real(b.size.height) }
    }
    /// The window as it is drawn, which on a short check is less.
    pub(super) fn ground(&self, right: bool) -> Rect {
        let drawn = (f32::from(self.drawn.get().size.height) * self.scale) as i32;
        let area = self.area(right);
        Rect { h: if drawn > 0 { drawn.min(area.h) } else { area.h }, ..area }
    }
    /// A pinned window grew or shrank with its content: the mouse is felt on it alone.
    pub(super) fn redrawn(&mut self) {
        if self.pinned || self.leaves { self.feel() }
    }
    /// Where the mouse is felt while you play: on a pinned window, and on one just
    /// unpinned by a click there until the mouse leaves it.
    pub(super) fn feel(&mut self) {
        let at = match &self.open { Some(Open { shown: Shown::Window(Checked { right, .. }), .. }) if (self.pinned || self.leaves) && !self.covered => Some(self.ground(*right)), _ => None };
        // An open menu counts as the window, wherever it reaches.
        let at = at.map(|r| self.check_menu.map_or(r, |m| r.with(m)));
        // So does the list of past searches, with the gap up to it.
        let at = at.map(|r| if self.past.is_some() { let b = self.beside_drawn.get(); r.with(self.real(b)) } else { r });
        platform::send(Cmd::Zone(at));
        self.check_area(at.filter(|_| self.rest.takes()));
    }
    /// The window's menu opened, moved or shut: the mouse can go onto it without leaving the window.
    pub(super) fn menu_moved(&mut self, cx: &mut Context<Self>) {
        let menu = match &self.open { Some(Open { shown: Shown::Window(Checked { view, .. }), .. }) => view.clone().frame(cx, |f| f.menu.get()), _ => None };
        // It counts in the window's own pixels.
        let (z, r) = (self.check_zoom() * self.scale, self.rect);
        let real = |v: Pixels| (f32::from(v) * z) as i32;
        let menu = menu.map(|m| Rect { x: r.x + real(m.origin.x), y: r.y + real(m.origin.y), w: real(m.size.width), h: real(m.size.height) });
        if std::mem::replace(&mut self.check_menu, menu) == menu { return }
        platform::send(Cmd::TrackAlso(menu));
        self.redrawn();
        // Its scroll bar beside it counts as one: the lists stand clear of it.
        cx.notify();
    }
    /// Tells the window its size, after a check opens and on every resize.
    pub(super) fn stand(&mut self, cx: &mut Context<Self>) {
        let Some(Open { shown: Shown::Window(Checked { view, right, .. }), .. }) = &self.open else { return };
        let (view, f) = (view.clone(), self.standing(*right));
        let (tall, moved) = (Some(f.tallest(self.screen()) as f32), self.place.is_some());
        let (banner, key, craft) = (self.banner(), self.pin_key(), self.craft_help());
        let font = self.check_font();
        let update = self.notices.there_is.clone();
        // Where it will be, so the first drawing is already right.
        // The window counts in its own pixels.
        let z = self.check_zoom();
        let outside = f.left + f.width + f64::from(woke_panel::HANGS * z) <= self.screen().w;
        view.frame(cx, |v| { v.will_stand(f.left as f32 / z, f.top as f32 / z, f.width as f32 / z); v.outside = outside; (v.width, v.tall, v.moved, v.banner, v.update, v.pin_key, v.craft, v.font) = (f.width as f32 / z, tall.map(|t| t / z), moved, banner, update, key, craft, font) });
        self.menu_moved(cx);
        cx.notify();
    }

    pub(super) fn grab(&mut self, edge: Edge, at: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(Open { shown: Shown::Window(Checked { right, .. }), .. }) = &self.open else { return };
        let (f, drawn) = (self.standing(*right), f32::from(self.drawn.get().size.height) as f64);
        // One on a short check is drawn lower than its saved height, which a sideways drag must keep.
        let height = if edge == Edge::Bar { drawn } else { drawn.max(f.height.unwrap_or(0.)) };
        // Heard inside the window, in its own pixels.
        let at = at * self.check_zoom();
        let start = Start { left: f.left, top: f.top, width: f.width, height };
        self.drag = Some(Drag { edge, from: at, start, saved: self.place.unwrap_or_default(), moving: false, loot: None });
        cx.notify();
    }
    fn drag_to(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        let screen = self.screen();
        let Some(d) = &mut self.drag else { return };
        let (dx, dy) = (f32::from(at.x - d.from.x) as f64, f32::from(at.y - d.from.y) as f64);
        if !d.moving && d.edge == Edge::Bar && dx.hypot(dy) < DRAG_FROM { return }
        let first = !std::mem::replace(&mut d.moving, true);
        let (edge, start, saved, loot) = (d.edge, d.start, d.saved, d.loot);
        if let Some(Some(by)) = loot { return self.stretch_loot(by, saved, start, (dx, dy), cx) }
        let to = match edge {
            Edge::Bar => { let (dx, dy) = clamp_drag(start, dx, dy, screen); moved(saved, start, dx, dy, screen) }
            Edge::Right => resized(saved, start, Some(dx), None, screen),
            Edge::Bottom => resized(saved, start, None, Some(dy), screen),
            Edge::Corner => resized(saved, start, Some(dx), Some(dy), screen),
        };
        if loot.is_some() { return self.loot_to(to, cx) }
        self.place = Some(to);
        // The button coming up on the league's name is the drag's end, not a click.
        if first && let Some(Open { shown: Shown::Window(Checked { view, .. }), .. }) = &self.open { view.clone().frame(cx, |f| f.dragged = true) }
        self.stand(cx);
    }
    pub(super) fn drop_window(&mut self, cx: &mut Context<Self>) {
        match self.drag.take().filter(|d| d.moving) {
            Some(d) if d.loot.is_some() => self.loot_placed(),
            Some(_) => self.placed_window(cx),
            None => {}
        }
        cx.notify();
    }
    pub(super) fn dock(&mut self, cx: &mut Context<Self>) {
        self.place = None;
        self.placed_window(cx);
    }
    fn placed_window(&mut self, cx: &mut Context<Self>) {
        save(FILE, &self.place);
        self.stand(cx);
        self.redrawn();
    }
    /// Hears the mouse everywhere while the window is dragged: it leaves the window's own ground.
    pub(super) fn drag_ears(&self, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        self.drag.as_ref()?;
        let me = cx.entity();
        Some(canvas(|_, _, _| (), move |_, _, w, _| {
            let it = me.clone();
            w.on_mouse_event(move |e: &MouseMoveEvent, phase, _, cx| if phase.capture() {
                // The button came up where nothing heard it.
                let held = e.pressed_button == Some(MouseButton::Left);
                it.update(cx, |this, cx| if held { this.drag_to(e.position, cx) } else { this.drop_window(cx) });
            });
            w.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| if phase.capture() { me.update(cx, |this, cx| this.drop_window(cx)) });
        }).absolute().top_0().left_0().size_full())
    }

    // ---- the tour ----

    /// One more check in the window. True: the tour shows on it.
    pub(super) fn count_check(&mut self) -> bool {
        if self.offline { return false }
        let hints = |checks| Hints { checks, shows: tips::shows(TOUR) as u32, done: tips::gone(TOUR) };
        // Once it can't come any more there's nothing to count for.
        if !hints(u32::MAX).may_tour() { return false }
        hints(tips::count_check() as u32).may_tour() && tips::may_show() && tips::take(TOUR, u64::MAX)
    }
    pub(super) fn tour_over(&mut self) {
        tips::retire(TOUR);
    }
    /// The tips as the settings have them now. True: something was noted that is to be saved.
    pub(super) fn keep_tips(&self) -> bool {
        let value = &mut self.settings.borrow_mut().value;
        tips::keep(value.get_mut("woke").unwrap_or(&mut serde_json::Value::Null))
    }
}
