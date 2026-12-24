//! The loot filter's window: in the middle, or where the player dragged it. It
//! stays open beside a check, and is there again when the overlay comes back,
//! as the other tools' windows are.
use super::place::{Drag, load, save};
use super::Overlay;
use gpui::{prelude::FluentBuilder as _, *};
use woke_filter_ui::Editor;
use woke_panel::Edge;
use woke_price::frame::{Position, Start, floating};

const FILE: &str = "loot-window.json";
/// Smaller than this its pages don't fit.
const LEAST: (f64, f64) = (760., 420.);
pub(super) struct LootWindow { pub editor: Entity<Editor>, /** Clicked after the check beside it: drawn over it. */ pub front: bool, pub opened: usize, /** Its key, and what takes the line off again. */ pub next_time: Option<(String, Task<()>)>, pub _events: Subscription }
pub(super) fn saved_place() -> Option<Position> { load::<Option<Position>>(FILE).flatten() }

impl Overlay {
    pub(super) fn loot_standing(&self, screen: Size<Pixels>) -> Bounds<Pixels> {
        let z = self.panel_zoom();
        let (w, h) = (px(woke_filter_ui::SIZE.0 * z).min(screen.width - px(16.)), (screen.height * 0.85).min(px(woke_filter_ui::SIZE.1 * z)));
        let Some(p) = &self.loot_place else { return bounds(point((screen.width - w) / 2., (screen.height - h) / 2.), size(w, h)) };
        let f = floating(p, self.screen(), f64::from(f32::from(w)));
        let real = |v: f64| px(v as f32);
        bounds(point(real(f.left), real(f.top)), size(real(f.width), f.height.map_or(h, real)))
    }
    /// Its own X, or the dock's icon: the overlay stays.
    pub(super) fn shut_loot(&mut self, cx: &mut Context<Self>) {
        if self.loot_up.take().is_none() { return }
        self.loot_open(false);
        self.save_settings();
        self.dock.update(cx, |_, cx| cx.notify());
        cx.notify();
    }
    pub(super) fn grab_loot(&mut self, edge: Edge, e: &MouseDownEvent, cx: &mut Context<Self>) {
        // Twice on the title: back to the middle, at its own size.
        if edge == Edge::Bar && e.click_count == 2 {
            (self.loot_place, self.drag) = (None, None);
            self.loot_placed();
            return cx.notify()
        }
        let s = self.screen();
        let b = self.loot_standing(size(px(s.w as f32), px(s.h as f32)));
        let n = |v: Pixels| f64::from(f32::from(v));
        let start = Start { left: n(b.origin.x), top: n(b.origin.y), width: n(b.size.width), height: n(b.size.height) };
        self.drag = Some(Drag { edge, from: e.position, start, saved: self.loot_place.unwrap_or_default(), moving: false, loot: true });
        cx.notify();
    }
    pub(super) fn loot_to(&mut self, mut to: Position, cx: &mut Context<Self>) {
        let (z, s) = (f64::from(self.panel_zoom()), self.screen());
        // Never past the screen's own size, however big its pages are drawn.
        (to.w, to.h) = (to.w.map(|w| w.max((LEAST.0 * z).min(s.w))), to.h.map(|h| h.max((LEAST.1 * z).min(s.h))));
        self.loot_place = Some(to);
        cx.notify();
    }
    pub(super) fn loot_placed(&self) { save(FILE, &self.loot_place) }

    /// Over the check it stands beside, or under it: whichever was clicked last.
    pub(super) fn loot_drawn(&self, front: bool, screen: Size<Pixels>, cx: &mut Context<Self>) -> Option<AnyElement> {
        let w = self.loot_up.as_ref().filter(|w| self.active && !self.hidden && w.front == front)?;
        let b = self.loot_standing(screen);
        let edge = |id: &'static str, edge: Edge, cursor: CursorStyle| div().id(id).absolute().occlude().cursor(cursor).on_mouse_down(MouseButton::Left, cx.listener(move |this, e, _, cx| { this.grab_loot(edge, e, cx); cx.stop_propagation() }));
        let (fade, opened, z) = (super::fade_now(), w.opened, self.panel_zoom());
        let window = div().absolute().left(b.origin.x).top(b.origin.y).w(b.size.width).h(b.size.height).occlude()
            .when(!front, |d| d.capture_any_mouse_down(cx.listener(|this, _, _, cx| { if let Some(w) = &mut this.loot_up { w.front = true } cx.notify() })))
            .child(woke_ui::look::window(z, div().relative().size_full().child(w.editor.clone()).children(w.next_time.as_ref().map(|n| super::dock::next_time_line(&n.0).top(px(44.))))))
            .child(edge("loot-right", Edge::Right, CursorStyle::ResizeLeftRight).right_0().top(px(40. * z)).bottom(px(14.)).w(px(6.)))
            .child(edge("loot-bottom", Edge::Bottom, CursorStyle::ResizeUpDown).bottom_0().left_0().right(px(14.)).h(px(6.)))
            .child(edge("loot-corner", Edge::Corner, CursorStyle::ResizeUpLeftDownRight).right_0().bottom_0().size(px(14.)));
        if fade.is_zero() { return Some(window.into_any_element()) }
        Some(window.with_animation(("loot", opened), Animation::new(fade).with_easing(ease_out_quint()), |d, t| d.opacity(t)).into_any_element())
    }
}
