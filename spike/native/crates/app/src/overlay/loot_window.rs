//! The loot filter's window: in the middle, or where the player dragged it. It
//! stays open beside a check, and is there again when the overlay comes back,
//! as the other tools' windows are. Minimized it is its title bar alone
//! (window-anchor.ts); every edge and corner sizes it (WPanel.vue, panel-fit.ts).
use super::place::{Drag, load, save};
use super::{Layer, Open, Overlay, Shown};
use gpui::{prelude::FluentBuilder as _, *};
use woke_filter_ui::Editor;
use woke_panel::Edge;
use woke_base::place::{self, Sides};
use woke_price::frame::{Position, Screen, Start, floating};

const FILE: &str = "loot-window.json";
/// Smaller than this its pages don't fit.
const LEAST: (f64, f64) = (760., 420.);
/// Closed this long, its pages are let go.
const REST: std::time::Duration = std::time::Duration::from_secs(60);
pub(super) struct LootWindow { pub editor: Entity<Editor>, pub opened: usize, /** Its key, and what takes the line off again. */ pub next_time: Option<(String, Task<()>)>, pub small: Option<Small>, /** The filter stays built while it's up. */ pub _showing: woke_filter_ui::Showing, pub _events: Subscription }
/// Minimized: where the bar is, and whether it was dragged there.
#[derive(Clone, Copy)]
pub(super) struct Small { at: Position, moved: bool }
fn stretched(saved: Position, s: Start, by: Sides, d: (f64, f64), least: (f64, f64), screen: Screen) -> Position {
    let to = place::stretched(s, by, d, least, screen);
    Position { x: to.left / screen.w * 100., y: to.top / screen.h * 100., w: if by.x == 0 { saved.w } else { Some(to.width) }, h: if by.y == 0 { saved.h } else { Some(to.height) } }
}
/// Where the bar goes: on the left end of the title, or the right one of a window wholly on the right half.
fn shrunk(b: Start, bar: f64, screen: Screen) -> Position {
    let left = if b.left >= screen.w / 2. { b.left + b.width - bar } else { b.left };
    Position { x: left / screen.w * 100., y: b.top / screen.h * 100., w: None, h: None }
}
/// A bar dragged away opens toward the free side of the screen, as big as it was.
fn grown(bar: Start, full: (f64, f64), was: Position, screen: Screen) -> Position {
    let axis = |from: f64, long: f64, full: f64, screen: f64| if from + long / 2. <= screen / 2. { from } else { from + long - full }.min(screen - full).max(0.) / screen * 100.;
    Position { x: axis(bar.left, bar.width, full.0, screen.w), y: axis(bar.top, bar.height, full.1, screen.h), ..was }
}
fn start_of(b: Bounds<Pixels>) -> Start {
    let n = |v: Pixels| f64::from(f32::from(v));
    Start { left: n(b.origin.x), top: n(b.origin.y), width: n(b.size.width), height: n(b.size.height) }
}

pub(super) fn saved_place() -> Option<Position> { load::<Option<Position>>(FILE).flatten() }

impl Overlay {
    pub(super) fn loot_standing(&self, screen: Size<Pixels>) -> Bounds<Pixels> {
        let Some(small) = self.loot_up.as_ref().and_then(|w| w.small) else { return self.loot_full(screen) };
        let (w, h) = self.bar_size();
        let f = floating(&Position { h: Some(h), ..small.at }, self.screen(), w);
        bounds(point(px(f.left as f32), px(f.top as f32)), size(px(w as f32), px(h as f32)))
    }
    fn bar_size(&self) -> (f64, f64) { let z = self.panel_zoom(); (f64::from(woke_filter_ui::SMALL.0 * z), f64::from(woke_filter_ui::SMALL.1 * z)) }
    /// To its title bar alone, or back.
    pub(super) fn small_loot(&mut self, small: bool, cx: &mut Context<Self>) {
        let s = self.screen();
        let full = start_of(self.loot_full(size(px(s.w as f32), px(s.h as f32))));
        let bar = start_of(self.loot_standing(size(px(s.w as f32), px(s.h as f32))));
        let wide = self.bar_size().0;
        let Some(w) = self.loot_up.as_mut().filter(|w| w.small.is_some() != small) else { return };
        let was = std::mem::replace(&mut w.small, small.then(|| Small { at: shrunk(full, wide, s), moved: false }));
        self.drag = None;
        if was.is_some_and(|b| b.moved) {
            self.loot_place = Some(grown(bar, (full.width, full.height), self.loot_place.unwrap_or_default(), s));
            self.loot_placed();
        }
        self.loot_told(cx);
    }
    /// "Reset size": it stays where it is.
    pub(super) fn own_size_loot(&mut self, cx: &mut Context<Self>) {
        if let Some(p) = &mut self.loot_place { (p.w, p.h) = (None, None) }
        self.loot_placed();
        self.loot_told(cx);
    }
    /// The window draws itself by it.
    pub(super) fn loot_told(&self, cx: &mut Context<Self>) {
        let sized = self.loot_place.is_some_and(|p| p.w.is_some() || p.h.is_some());
        if let Some(w) = &self.loot_up { let small = w.small.is_some(); w.editor.update(cx, |e, cx| if (e.small, e.sized) != (small, sized) { (e.small, e.sized) = (small, sized); cx.notify() }) }
        cx.notify();
    }
    fn loot_full(&self, screen: Size<Pixels>) -> Bounds<Pixels> {
        let z = self.panel_zoom();
        let (w, h) = (px(woke_filter_ui::SIZE.0 * z).min(screen.width - px(16.)), (screen.height * 0.85).min(px(woke_filter_ui::SIZE.1 * z)));
        let Some(p) = &self.loot_place else { return bounds(point((screen.width - w) / 2., (screen.height - h) / 2.), size(w, h)) };
        let f = floating(p, self.screen(), f64::from(f32::from(w)));
        let real = |v: f64| px(v as f32);
        bounds(point(real(f.left), real(f.top)), size(real(f.width), f.height.map_or(h, real)))
    }
    /// Its own X, or the dock's icon: the overlay stays.
    pub(super) fn shut_loot(&mut self, cx: &mut Context<Self>) {
        let Some(up) = self.loot_up.take() else { return };
        up.editor.update(cx, |e, _| e.put_away());
        self.loot_open(false);
        self.loot_rest = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(REST).await;
            let _ = this.update(cx, |this, cx| {
                if let Some(e) = &this.loot { e.update(cx, |e, cx| e.rest(cx)) }
                this.give_back(cx);
            });
        }));
        self.save_settings();
        self.dock.update(cx, |_, cx| cx.notify());
        cx.notify();
    }
    /// By its title bar, or by an edge or corner.
    pub(super) fn grab_loot(&mut self, by: Option<Sides>, e: &MouseDownEvent, cx: &mut Context<Self>) {
        let s = self.screen();
        let start = start_of(self.loot_standing(size(px(s.w as f32), px(s.h as f32))));
        // The bar alone goes down to the screen's end.
        let saved = if self.loot_up.as_ref().is_some_and(|w| w.small.is_some()) { Position { h: Some(start.height), ..Position::default() } } else { self.loot_place.unwrap_or_default() };
        self.drag = Some(Drag { edge: if by.is_some() { Edge::Corner } else { Edge::Bar }, from: e.position, start, saved, moving: false, loot: Some(by) });
        cx.notify();
    }
    /// An edge went this far.
    pub(super) fn stretch_loot(&mut self, by: Sides, saved: Position, start: Start, d: (f64, f64), cx: &mut Context<Self>) {
        let z = f64::from(self.panel_zoom());
        self.loot_place = Some(stretched(saved, start, by, d, (LEAST.0 * z, LEAST.1 * z), self.screen()));
        self.loot_told(cx);
    }
    pub(super) fn loot_to(&mut self, to: Position, cx: &mut Context<Self>) {
        match self.loot_up.as_mut().and_then(|w| w.small.as_mut()) {
            Some(small) => *small = Small { at: Position { w: None, h: None, ..to }, moved: true },
            None => self.loot_place = Some(to),
        }
        cx.notify();
    }
    pub(super) fn loot_placed(&self) { save(FILE, &self.loot_place) }

    /// The steps for a new filter file, over every window and whoever asked for the save.
    /// Escape and closing the overlay leave them for the next opening, as today. With all
    /// panels hidden they still show: the filter counts them as read.
    pub(super) fn steps_drawn(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let steps = woke_filter_ui::new_file::steps(self.filter.as_ref().filter(|_| self.active)?, cx)?;
        let (drawn, me) = (self.steps_drawn.clone(), cx.entity().downgrade());
        // The page's windows get a hole here once it's laid out.
        let measure = canvas(move |b, w, cx| if drawn.replace(b) != b { w.defer(cx, move |_, cx| { let _ = me.update(cx, |_, cx| cx.notify()); }) }, |_, _, _, _| ()).absolute().top_0().left_0().size_full();
        Some(div().absolute().top(relative(0.18)).left_0().right_0().flex().justify_center().child(div().relative().child(woke_ui::look::window(self.panel_zoom(), steps)).child(measure)).into_any_element())
    }
    pub(super) fn steps_at(&self, cx: &App) -> Option<Bounds<Pixels>> {
        self.filter.as_ref().filter(|f| self.active && f.read(cx).new_file_steps().is_some())?;
        Some(self.steps_drawn.get()).filter(|b| b.size.width > px(0.))
    }
    /// The trade site beside a check is a window of its own, over all of this one: away while the steps are up,
    /// and not back beside an item card opened since.
    pub(super) fn trade_seen(&self, cx: &App) -> bool { matches!(&self.open, Some(Open { shown: Shown::Window(_), .. })) && self.by_itself(cx).is_none() && self.filter.as_ref().is_none_or(|f| f.read(cx).new_file_steps().is_none()) }
    pub(super) fn show_trade(&self, on: bool, cx: &mut Context<Self>) { self.web.update(cx, |w, _| w.show_trade(on)) }
    /// The filter hears whether anything over the game can be clicked.
    pub(super) fn filter_told_open(&self, cx: &mut Context<Self>) { if let Some(f) = &self.filter { f.update(cx, |f, _| f.overlay_open(self.active)) } }

    pub(super) fn loot_drawn(&self, screen: Size<Pixels>, cx: &mut Context<Self>) -> Option<AnyElement> {
        let w = self.loot_up.as_ref().filter(|_| self.active && self.loot_seen(cx))?;
        let front = self.layers.in_front(Layer::Loot);
        let b = self.loot_standing(screen);
        let edge = |id: &'static str, x: i8, y: i8, cursor: CursorStyle| div().id(id).absolute().occlude().cursor(cursor).on_mouse_down(MouseButton::Left, cx.listener(move |this, e, _, cx| { this.grab_loot(Some(Sides { x, y }), e, cx); cx.stop_propagation() }));
        use CursorStyle::{ResizeLeftRight as ACROSS, ResizeUpDown as DOWN, ResizeUpLeftDownRight as FALLS, ResizeUpRightDownLeft as RISES};
        let (fade, opened, z) = (super::fade_now(), w.opened, self.panel_zoom());
        let window = div().absolute().left(b.origin.x).top(b.origin.y).w(b.size.width).h(b.size.height).occlude()
            .when(!front, |d| d.capture_any_mouse_down(cx.listener(|this, _, _, cx| this.raise(Layer::Loot, cx))))
            .child(woke_ui::look::window(z, div().relative().size_full().child(w.editor.clone()).children(w.next_time.as_ref().map(|n| super::dock::next_time_line(&n.0).top(px(44.))))))
            .when(w.small.is_none(), |d| d
                .child(edge("loot-left", -1, 0, ACROSS).left_0().top(px(14.)).bottom(px(14.)).w(px(6.)))
                .child(edge("loot-right", 1, 0, ACROSS).right_0().top(px(14.)).bottom(px(14.)).w(px(6.)))
                .child(edge("loot-top", 0, -1, DOWN).top_0().left(px(14.)).right(px(14.)).h(px(5.)))
                .child(edge("loot-bottom", 0, 1, DOWN).bottom_0().left(px(14.)).right(px(14.)).h(px(6.)))
                // Beside the title bar's buttons, not over them.
                .child(edge("loot-top-left", -1, -1, FALLS).left_0().top_0().size(px(10.)))
                .child(edge("loot-top-right", 1, -1, RISES).right_0().top_0().size(px(7.)))
                .child(edge("loot-bottom-left", -1, 1, RISES).left_0().bottom_0().size(px(14.)))
                .child(edge("loot-corner", 1, 1, FALLS).right_0().bottom_0().size(px(14.))));
        if fade.is_zero() { return Some(window.into_any_element()) }
        Some(window.with_animation(("loot", opened), Animation::new(fade).with_easing(ease_out_quint()), |d, t| d.opacity(t)).into_any_element())
    }
}

#[cfg(test)]
mod tests {
    use super::{Position, Screen, Start, grown, shrunk};
    const S: Screen = Screen { w: 2000., h: 1000. };
    const FROM: Start = Start { left: 500., top: 100., width: 1000., height: 800. };

    #[test]
    fn small_and_back() {
        // In pixels: a share of the screen isn't exact.
        let bar = |b: Start| { let p = shrunk(b, 256., S); ((p.x * 20.).round(), (p.y * 10.).round()) };
        assert_eq!(bar(FROM), (500., 100.));
        assert_eq!(bar(Start { left: 1100., width: 800., ..FROM }), (1644., 100.));
        // Dragged to the bottom right it opens up and to the left; to the top left the other way.
        let at = |left, top| { let p = grown(Start { left, top, width: 256., height: 40. }, (1000., 800.), Position { w: Some(1000.), ..Position::default() }, S); ((p.x * 20.).round(), (p.y * 10.).round(), p.w) };
        assert_eq!(at(1700., 950.), (956., 190., Some(1000.)));
        assert_eq!(at(10., 20.), (10., 20., Some(1000.)));
        // Never off the screen.
        assert_eq!(at(800., 480.), (800., 200., Some(1000.)));
    }
}
