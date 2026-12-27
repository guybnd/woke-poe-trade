//! Not in the published crate: Page Up, Page Down, Home and End scroll, as in the web, when nothing else took
//! the key. What scrolls is the part with the keyboard in it, else the one that was pressed in last, else the one
//! under the mouse; at its end the one around it.
use crate::key_dispatch::DispatchNodeId;
use crate::{ListState, WeakListState};
use crate::{App, Bounds, EntityId, FocusHandle, Hitbox, KeyDownEvent, MouseButton, MouseDownEvent, Pixels, Point, Size, WeakFocusHandle, Window, WindowId, point, px};
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};
use std::time::Instant;

pub(crate) type Offset = Rc<RefCell<Point<Pixels>>>;
/// What holds how far a part is: a scrolling box, or a `list`, which counts in its rows.
#[derive(Clone)]
pub(crate) enum Of { Box(Weak<RefCell<Point<Pixels>>>), List(WeakListState) }
impl Of {
    pub fn of(offset: &Offset) -> Of { Of::Box(Rc::downgrade(offset)) }
    pub fn same(&self, other: &Of) -> bool {
        match (self, other) { (Of::Box(a), Of::Box(b)) => a.ptr_eq(b), (Of::List(a), Of::List(b)) => a.same(b), _ => false }
    }
    pub fn is_there(&self) -> bool { match self { Of::Box(o) => o.strong_count() > 0, Of::List(l) => l.upgrade().is_some() } }
    pub fn now(&self) -> Option<Pixels> {
        Some(match self { Of::Box(o) => -o.upgrade()?.borrow().y, Of::List(l) => -l.upgrade()?.scroll_px_offset_for_scrollbar().y })
    }
    /// Where it is, as it counts itself: a list by its rows, since their heights are only known once they were seen.
    pub fn put(&self) -> Option<(usize, Point<Pixels>)> {
        Some(match self { Of::Box(o) => (0, *o.upgrade()?.borrow()), Of::List(l) => { let at = l.upgrade()?.logical_scroll_top(); (at.item_ix, point(px(0.), at.offset_in_item)) } })
    }
    /// Its content comes so much further down or to the right.
    pub fn shift(&self, by: Point<Pixels>) {
        match self {
            Of::Box(o) => if let Some(o) = o.upgrade() { let mut o = o.borrow_mut(); *o = *o + by },
            Of::List(l) => if let Some(l) = l.upgrade() { l.scroll_by(-by.y) },
        }
    }
    pub fn go(&self, to: Pixels) {
        match self {
            Of::Box(o) => if let Some(o) = o.upgrade() { o.borrow_mut().y = -to },
            Of::List(l) => if let Some(l) = l.upgrade() { l.set_offset_from_scrollbar(point(px(0.), -to)) },
        }
    }
}
/// Something that scrolls down, as it was last drawn.
struct Part { window: WindowId, /** Its place among what may have the keyboard. */ node: Option<DispatchNodeId>, of: Of, hitbox: Hitbox, most: Pixels, size: Size<Pixels>, view: EntityId, /** In the pixels of its zoom. */ bounds: Bounds<Pixels>, zoom: f32 }
/// What the arrows go to, and the parts it scrolls in, the outermost first.
struct Row { window: WindowId, focus: WeakFocusHandle, /** In the window's own pixels. */ bounds: Bounds<Pixels>, inside: Vec<Of> }
thread_local! {
    /// Those of this frame, an outer one before what is in it.
    static PARTS: RefCell<Vec<Part>> = const { RefCell::new(vec![]) };
    static ROWS: RefCell<Vec<Row>> = const { RefCell::new(vec![]) };
    /// What is being painted scrolls in these.
    static INSIDE: RefCell<Vec<Of>> = const { RefCell::new(vec![]) };
    /// What was pressed in, an outer one first.
    static PRESSED: RefCell<Vec<Of>> = const { RefCell::new(vec![]) };
    static SCROLLED: Cell<Option<Instant>> = const { Cell::new(None) };
}

/// When the wheel last moved a list, in any window: a number box that comes under the mouse then isn't stepped.
pub fn scrolled() -> Option<Instant> { SCROLLED.get() }
pub(crate) fn moved() { SCROLLED.set(Some(Instant::now())) }

/// A new frame of this window.
pub(crate) fn begin(window: &Window) {
    let id = window.handle.window_id();
    PARTS.with_borrow_mut(|p| p.retain(|p| p.window != id && p.of.is_there()));
    ROWS.with_borrow_mut(|r| r.retain(|r| r.window != id && r.focus.upgrade().is_some()));
    INSIDE.with_borrow_mut(Vec::clear);
}
/// While it's painted, before what is in it.
pub(crate) fn drawn(offset: &Offset, hitbox: &Hitbox, most: Pixels, bounds: Bounds<Pixels>, window: &mut Window) { add(Of::Box(Rc::downgrade(offset)), hitbox, most, bounds, window) }
/// The same for a `list`.
pub(crate) fn drawn_list(state: &ListState, hitbox: &Hitbox, bounds: Bounds<Pixels>, window: &mut Window) { add(Of::List(state.downgrade()), hitbox, state.max_offset_for_scrollbar().y, bounds, window) }
fn add(of: Of, hitbox: &Hitbox, most: Pixels, bounds: Bounds<Pixels>, window: &mut Window) {
    let id = window.handle.window_id();
    let view = window.current_view();
    PARTS.with_borrow_mut(|p| p.push(Part { window: id, node: window.next_frame.dispatch_tree.active_node_id(), of: of.clone(), hitbox: hitbox.clone(), most, size: bounds.size, view, bounds, zoom: window.zoom() }));
    let hitbox = hitbox.clone();
    window.on_mouse_event(move |e: &MouseDownEvent, phase, window, _| if phase.capture() && e.button == MouseButton::Left && hitbox.is_hovered(window) { PRESSED.with_borrow_mut(|p| p.push(of.clone())) });
}
/// Before the parts hear of a press.
pub(crate) fn press(e: &MouseDownEvent) { if e.button == MouseButton::Left { PRESSED.with_borrow_mut(Vec::clear) } }

/// A screenful but for a strip of what was there, as Chromium.
pub(crate) fn page(high: Pixels) -> Pixels { (high * 0.875).max(high - px(40.)).max(px(1.)) }
/// The innermost one under the mouse that has anywhere to go.
pub(crate) fn under_mouse(window: &Window) -> Option<Of> {
    let id = window.handle.window_id();
    PARTS.with_borrow(|p| p.iter().rev().find(|p| p.window == id && p.most >= px(1.) && p.hitbox.should_handle_scroll(window)).map(|p| p.of.clone()))
}
/// The view that draws it, its size and how far down it goes.
pub(crate) fn part(of: &Of, window: WindowId) -> Option<(EntityId, Size<Pixels>, Pixels)> {
    PARTS.with_borrow(|p| p.iter().rev().find(|p| p.window == window && p.of.same(of)).map(|p| (p.view, p.size, p.most)))
}

/// The key moves it: false when it isn't one of these, or it's at its end.
fn scroll(of: &Of, e: &KeyDownEvent, window: &Window, cx: &App) -> bool {
    let m = e.keystroke.modifiers;
    if m.control || m.alt || m.platform || m.shift || m.function { return false }
    let Some((most, size)) = PARTS.with_borrow(|p| p.iter().rev().find(|p| p.of.same(of)).map(|p| (p.most, p.size))) else { return false };
    let Some(now) = of.now() else { return false };
    let page = page(size.height);
    let to = match e.keystroke.key.as_str() { "pagedown" => now + page, "pageup" => now - page, "home" => px(0.), "end" => most, _ => return false }.clamp(px(0.), most);
    if to == now { return false }
    of.go(to);
    crate::wheel::went(of, point(px(0.), now - to), size, crate::wheel::How::Key, window, cx);
    true
}
/// A key that nothing took, and what the keyboard is in, the outermost first. True when it scrolled something.
pub(crate) fn key(e: &KeyDownEvent, path: &[DispatchNodeId], window: &mut Window, cx: &App) -> bool {
    let id = window.handle.window_id();
    let inside: Vec<_> = PARTS.with_borrow(|p| p.iter().rev().filter(|p| p.window == id && p.node.is_some_and(|n| path.contains(&n))).map(|p| p.of.clone()).collect());
    let pressed: Vec<_> = PRESSED.with_borrow(|w| PARTS.with_borrow(|p| w.iter().rev().filter(|w| p.iter().any(|p| p.window == id && p.of.same(w))).cloned().collect()));
    let parts = if !inside.is_empty() { inside } else if !pressed.is_empty() { pressed } else {
        PARTS.with_borrow(|p| p.iter().rev().filter(|p| p.window == id && p.hitbox.should_handle_scroll(window)).map(|p| p.of.clone()).collect())
    };
    let took = parts.iter().any(|p| scroll(p, e, window, cx));
    if took { window.refresh() }
    took
}

/// While this lives, what is painted scrolls in it.
pub(crate) struct Inside;
pub(crate) fn inside(offset: &Offset) -> Inside { INSIDE.with_borrow_mut(|i| i.push(Of::Box(Rc::downgrade(offset)))); Inside }
impl Drop for Inside { fn drop(&mut self) { INSIDE.with_borrow_mut(|i| { i.pop(); }) } }
/// A row is painted.
pub(crate) fn row(focus: &FocusHandle, bounds: Bounds<Pixels>, window: &Window) {
    if bounds.size.width <= px(0.) || bounds.size.height <= px(0.) { return }
    let row = Row { window: window.handle.window_id(), focus: focus.downgrade(), bounds: crate::zoom::zoom_bounds(bounds, window.zoom()), inside: INSIDE.with_borrow(Clone::clone) };
    ROWS.with_borrow_mut(|r| r.push(row));
}
/// Scrolls no further than it has to for the row to be seen whole.
fn reveal(bounds: Bounds<Pixels>, inside: &[Of]) {
    let (mut top, mut end) = (bounds.top(), bounds.bottom());
    for of in inside.iter().rev() {
        let Some((most, b, zoom)) = PARTS.with_borrow(|p| p.iter().rev().find(|p| p.of.same(of)).map(|p| (p.most, crate::zoom::zoom_bounds(p.bounds, p.zoom), p.zoom))) else { continue };
        let by = if top < b.top() { top - b.top() } else if end > b.bottom() { (end - b.bottom()).min(top - b.top()) } else { continue };
        let Some(now) = of.now() else { continue };
        let to = (now + by / zoom).clamp(px(0.), most);
        of.go(to);
        let went = (to - now) * zoom;
        (top, end) = (top - went, end - went);
    }
}
impl Window {
    /// Not in the published crate: the rows as last drawn, in the window's own pixels, and whether each has the keyboard. For tests.
    pub fn arrow_rows(&self) -> Vec<(Bounds<Pixels>, bool)> {
        let id = self.handle.window_id();
        ROWS.with_borrow(|r| r.iter().filter(|r| r.window == id).filter_map(|r| Some((r.bounds, r.focus.upgrade()?.is_focused(self)))).collect())
    }
    /// Not in the published crate: scrolls to the row that has the keyboard, as a page does when Tab gets to one.
    pub fn reveal_row(&mut self) {
        let id = self.handle.window_id();
        let row = ROWS.with_borrow(|r| r.iter().filter(|r| r.window == id).find(|r| r.focus.upgrade().is_some_and(|f| f.is_focused(self))).map(|r| (r.bounds, r.inside.clone())));
        if let Some((bounds, inside)) = row { reveal(bounds, &inside); self.refresh() }
    }
    /// Not in the published crate: Up or Down among the rows in `root` (`arrow_row`), in the order they're drawn. The
    /// next one gets the keyboard and is scrolled to; at an end it stays. None has it yet, or `first`: the first does.
    /// False when there are none.
    pub fn arrow_row(&mut self, root: &FocusHandle, down: bool, first: bool, cx: &mut App) -> bool {
        let id = self.handle.window_id();
        let rows: Vec<_> = ROWS.with_borrow(|r| r.iter().filter(|r| r.window == id).filter_map(|r| Some((r.focus.upgrade()?, r.bounds, r.inside.clone()))).collect());
        let rows: Vec<_> = rows.into_iter().filter(|r| root.contains(&r.0, self)).collect();
        let Some(last) = rows.len().checked_sub(1) else { return false };
        let to = match rows.iter().position(|r| !first && r.0.is_focused(self)) { Some(i) if down => (i + 1).min(last), Some(i) => i.saturating_sub(1), None => 0 };
        let (focus, bounds, inside) = &rows[to];
        self.focus(focus, cx);
        reveal(*bounds, inside);
        self.refresh();
        true
    }
}
