//! Not in the published crate: the text of a part drawn by [`selectable`] can be selected with the mouse and
//! copied with Ctrl + C, as a page's. A press on a text starts it, a second takes the word, a third the whole
//! text; Shift moves the end. It runs over all texts of the part, in the order they are drawn. What is clicked,
//! dragged or typed in isn't selected, as with a page's buttons.
use crate::elements::TextLayout;
use crate::fault::and_then_always;
use crate::{
    AnyElement, AnyWindowHandle, App, Bounds, ClipboardItem, CursorStyle, Element, ElementId, GlobalElementId, Hitbox, HitboxBehavior,
    Hsla, InspectorElementId, IntoElement, KeyDownEvent, LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, Pixels, Point, SharedString, TextAlign, Window, WindowId, fill, point, px,
};
use std::cell::{Cell, RefCell};
use std::ops::Range;
use std::rc::Rc;
use unicode_segmentation::UnicodeSegmentation;

/// The word at this byte of a text, or what stands there instead: spaces, or one sign.
pub fn word_at(text: &str, at: usize) -> Range<usize> {
    let mut last = 0..0;
    for (i, w) in text.split_word_bound_indices() {
        let blank = w.starts_with(char::is_whitespace);
        // Spaces in a row are one.
        last = if blank && last.end == i && text[last.clone()].ends_with(char::is_whitespace) { last.start..i + w.len() } else { i..i + w.len() };
        if at < last.end && !(blank && text[last.end..].starts_with(char::is_whitespace)) { break }
    }
    last
}
/// With the spaces after it, as a double click on Windows takes it.
pub fn word_and_space(text: &str, at: usize) -> Range<usize> {
    let word = word_at(text, at);
    let rest = &text[word.end..];
    word.start..word.end + rest.len() - rest.trim_start_matches(|c: char| c.is_whitespace() && c != '\n').len()
}

/// One text of a part, where it was drawn.
struct Text { whole: SharedString, layout: TextLayout, align: TextAlign, seen: Bounds<Pixels>, zoom: f32 }
/// A letter's place: in which text, and what that said, for when the texts before it are more or fewer.
#[derive(Clone, PartialEq)]
struct Place { nth: usize, of: SharedString, at: Range<usize> }
#[derive(Clone, Copy, PartialEq)]
enum Unit { Letter, Word, Text }
struct Selected { window: WindowId, handle: AnyWindowHandle, /** Its part is in the frame that is being drawn. */ seen: bool, part: GlobalElementId, from: Place, to: Place, unit: Unit, /** The mouse is still down. */ held: bool, texts: Rc<Vec<Text>> }
struct Part { id: GlobalElementId, texts: Vec<Text>, /** Where things to click, drag or type in are, each in its own zoom. */ used: Vec<(Bounds<Pixels>, f32)>, /** What is selected of it: from the first to before the second. */ lit: Option<((usize, usize), (usize, usize))> }
/// A part as it was drawn, for what listens to the mouse in it.
#[derive(Default)]
struct Drawn { texts: Rc<Vec<Text>>, used: Vec<(Bounds<Pixels>, f32)> }
thread_local! {
    static NOW: RefCell<Option<Part>> = const { RefCell::new(None) };
    /// How many things that are clicked or dragged we're in.
    static USED: Cell<usize> = const { Cell::new(0) };
    static SELECTED: RefCell<Option<Selected>> = const { RefCell::new(None) };
    static INK: Cell<Option<Hsla>> = const { Cell::new(None) };
}
/// The colour behind what is selected.
pub fn set_selection_colour(ink: impl Into<Hsla>) { INK.set(Some(ink.into())) }

impl Selected {
    /// In the order of the texts, whole words or texts where it was started so.
    fn ends(&self) -> ((usize, usize), (usize, usize)) {
        let start = |p: &Place| (p.nth, p.at.start);
        let end = |p: &Place| (p.nth, p.at.end);
        (start(&self.from).min(start(&self.to)), end(&self.from).max(end(&self.to)))
    }
}
/// What is selected of a text of so many bytes, the `nth` of its part.
fn of_text((from, to): ((usize, usize), (usize, usize)), nth: usize, len: usize) -> Option<Range<usize>> {
    if nth < from.0 || nth > to.0 { return None }
    let r = if nth == from.0 { from.1.min(len) } else { 0 }..if nth == to.0 { to.1.min(len) } else { len };
    (r.start < r.end).then_some(r)
}
/// Between two letters: a text that was cut off since has others at those bytes.
fn on_letters(text: &str, r: Range<usize>) -> Range<usize> { text.floor_char_boundary(r.start)..text.floor_char_boundary(r.end) }
/// An icon is drawn as a letter of its own font, and is no text.
fn is_icon(text: &str) -> bool { text.chars().all(|c| c.is_whitespace() || ('\u{e000}'..='\u{f8ff}').contains(&c)) }
/// What Ctrl + C would copy, if anything is selected.
pub fn selected_text() -> Option<String> {
    SELECTED.with_borrow(|s| {
        let s = s.as_ref()?;
        let ends = s.ends();
        let mut out = String::new();
        let mut last: Option<Bounds<Pixels>> = None;
        for (nth, t) in s.texts.iter().enumerate() {
            let shown = t.layout.text();
            let Some(r) = of_text(ends, nth, shown.len()).map(|r| on_letters(&shown, r)) else { continue };
            // A name that was cut off is copied whole.
            let words = if shown == *t.whole { &shown[r] } else if r == (0..shown.len()) { &t.whole[..] } else { shown[r].trim_end_matches('…') };
            let here = t.layout.bounds();
            if let Some(b) = last {
                // The next line, the next cell of a row, or the same words in another colour.
                if here.top() >= b.bottom() - (b.size.height * 0.4) || here.bottom() <= b.top() { out.push('\n') }
                else if here.left() - b.right() > px(1.) && !out.ends_with(char::is_whitespace) && !words.starts_with(char::is_whitespace) { out.push(' ') }
            }
            out.push_str(words);
            last = Some(here);
        }
        Some(out).filter(|t| !t.trim().is_empty())
    })
}
/// Whether something is selected in this window.
pub fn has_selection(window: &Window) -> bool { SELECTED.with_borrow(|s| s.as_ref().is_some_and(|s| s.window == window.handle.window_id())) && selected_text().is_some() }
/// Nothing is selected any more, in whichever window it was.
pub fn clear_selection(cx: &mut App) {
    let Some(was) = SELECTED.take() else { return };
    cx.defer(move |cx| { let _ = was.handle.update(cx, |_, window, _| window.refresh()); });
}
/// A new frame of this window.
pub(crate) fn begin(window: &Window) { SELECTED.with_borrow_mut(|s| if let Some(s) = s.as_mut().filter(|s| s.window == window.handle.window_id()) { s.seen = false }) }
/// It is drawn: what was selected goes with a part that is no longer there.
pub(crate) fn end(window: &Window) { SELECTED.with_borrow_mut(|s| if s.as_ref().is_some_and(|s| s.window == window.handle.window_id() && !s.seen) { *s = None }) }
/// Before the parts hear of a press: it ends what was selected, but not a right-click, nor Shift.
pub(crate) fn press(e: &MouseDownEvent, cx: &mut App) {
    if e.button == MouseButton::Left && !e.modifiers.shift { clear_selection(cx) }
}
/// A key that nothing took. True when it copied.
pub(crate) fn key(e: &KeyDownEvent, window: &Window, cx: &mut App) -> bool {
    let m = e.keystroke.modifiers;
    if !m.control || m.alt || m.shift || m.platform || !matches!(e.keystroke.key.as_str(), "c" | "insert") { return false }
    if SELECTED.with_borrow(|s| s.as_ref().is_none_or(|s| s.window != window.handle.window_id())) { return false }
    let Some(text) = selected_text() else { return false };
    cx.write_to_clipboard(ClipboardItem::new_string(text));
    true
}

/// While this lives, what is painted is something to click, drag or type in.
pub(crate) struct Used(bool);
pub(crate) fn used(clicked: bool, cursor: Option<CursorStyle>, bounds: Bounds<Pixels>, window: &Window) -> Used {
    let yes = clicked || cursor.is_some_and(|c| c != CursorStyle::Arrow);
    if yes {
        USED.set(USED.get() + 1);
        NOW.with_borrow_mut(|n| if let Some(part) = n { part.used.push((bounds.intersect(&window.content_mask().bounds), window.zoom())) });
    }
    Used(yes)
}
impl Drop for Used { fn drop(&mut self) { if self.0 { USED.set(USED.get() - 1) } } }

/// A line as it stands: its letters, and where it starts from the text's corner.
struct Row { letters: Range<usize>, line: usize, x: Pixels, skipped: Pixels, y: Pixels }
fn rows(layout: &TextLayout, align: TextAlign) -> (Vec<Row>, Pixels) {
    layout.measured(|lines, high, bounds| {
        let (mut all, mut from, mut y) = (vec![], 0, px(0.));
        for (n, l) in lines.iter().enumerate() {
            let whole = &l.unwrapped_layout;
            let mut starts = vec![(0, px(0.))];
            starts.extend(l.wrap_boundaries().iter().map(|b| { let g = &whole.runs[b.run_ix].glyphs[b.glyph_ix]; (g.index, g.position.x) }));
            for (i, (start, x)) in starts.iter().enumerate() {
                let (end, right) = starts.get(i + 1).copied().unwrap_or((whole.len, whole.width));
                let room = bounds.size.width - (right - *x);
                let shift = match align { TextAlign::Left => px(0.), TextAlign::Center => room / 2., TextAlign::Right => room };
                all.push(Row { letters: from + start..from + end, line: n, x: shift, skipped: *x, y });
                y += high;
            }
            from += l.len() + 1;
        }
        (all, high)
    })
}
impl Row {
    fn x_of(&self, at: usize, layout: &TextLayout) -> Pixels {
        layout.measured(|lines, _, _| { let start: usize = lines[..self.line].iter().map(|l| l.len() + 1).sum(); lines[self.line].unwrapped_layout.x_for_index(at - start) }) - self.skipped + self.x
    }
}
/// The gap between two letters nearest to `spot`, from the text's corner, or the letter `under` it.
fn letter_at(layout: &TextLayout, align: TextAlign, spot: Point<Pixels>, under: bool) -> usize {
    let (rows, high) = rows(layout, align);
    let Some(row) = rows.iter().find(|r| spot.y < r.y + high).or(rows.last()) else { return 0 };
    layout.measured(|lines, _, _| {
        let start: usize = lines[..row.line].iter().map(|l| l.len() + 1).sum();
        let (line, x) = (&lines[row.line].unwrapped_layout, spot.x - row.x + row.skipped);
        (start + if under { line.index_for_x(x).unwrap_or(line.len) } else { line.closest_index_for_x(x) }).clamp(row.letters.start, row.letters.end)
    })
}
/// A text is about to be painted: it's noted, and what is selected of it lit.
pub(crate) fn paint(whole: &str, layout: &TextLayout, bounds: Bounds<Pixels>, window: &mut Window) {
    if USED.get() > 0 || is_icon(whole) { return }
    let align = window.text_style().text_align;
    let lit = NOW.with_borrow_mut(|now| {
        let part = now.as_mut()?;
        let len = layout.len();
        if len == 0 { return None }
        let nth = part.texts.len();
        part.texts.push(Text { whole: SharedString::from(whole.to_owned()), layout: layout.clone(), align, seen: bounds.intersect(&window.content_mask().bounds), zoom: window.zoom() });
        of_text(part.lit?, nth, len)
    });
    let (Some(lit), Some(ink)) = (lit, INK.get()) else { return };
    let (rows, high) = rows(layout, align);
    for r in rows {
        let (a, b) = (lit.start.max(r.letters.start), lit.end.min(r.letters.end));
        if a >= b { continue }
        let y = bounds.top() + r.y;
        window.paint_quad(fill(Bounds::from_corners(point(bounds.left() + r.x_of(a, layout), y), point(bounds.left() + r.x_of(b, layout), y + high)), ink));
    }
}

/// Draws `child` with its texts to select. One part at a time holds a selection; what is put off till later (menus) isn't in it.
pub fn selectable(id: impl Into<ElementId>, child: impl IntoElement) -> Selectable { Selectable { id: id.into(), child: child.into_any_element() } }
/// See [`selectable`].
pub struct Selectable { id: ElementId, child: AnyElement }
impl Element for Selectable {
    type RequestLayoutState = ();
    type PrepaintState = Hitbox;
    fn id(&self) -> Option<ElementId> { Some(self.id.clone()) }
    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> { None }
    fn request_layout(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, window: &mut Window, cx: &mut App) -> (LayoutId, ()) { (self.child.request_layout(window, cx), ()) }
    fn prepaint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, bounds: Bounds<Pixels>, _: &mut (), window: &mut Window, cx: &mut App) -> Hitbox {
        let hitbox = window.insert_hitbox(bounds, HitboxBehavior::Normal);
        self.child.prepaint(window, cx);
        hitbox
    }
    fn paint(&mut self, id: Option<&GlobalElementId>, _: Option<&InspectorElementId>, _: Bounds<Pixels>, _: &mut (), hitbox: &mut Hitbox, window: &mut Window, cx: &mut App) {
        let Some(id) = id.cloned() else { return self.child.paint(window, cx) };
        let win = window.handle.window_id();
        let lit = SELECTED.with_borrow(|s| s.as_ref().filter(|s| s.window == win && s.part == id).map(Selected::ends));
        if lit.is_some() { SELECTED.with_borrow_mut(|s| if let Some(s) = s { s.seen = true }) }
        // Before what is in it: of those that hear a press the last goes first, so a thing in it can keep it.
        let drawn = Rc::new(RefCell::new(Drawn::default()));
        listen(id.clone(), hitbox.clone(), drawn.clone(), window);
        let mut was = NOW.replace(Some(Part { id: id.clone(), texts: vec![], used: vec![], lit }));
        let used = USED.replace(0);
        let (mut texts, mut taken) = (vec![], vec![]);
        and_then_always(&mut was, |_| { self.child.paint(window, cx); if let Some(p) = NOW.take() { debug_assert!(p.id == id); (texts, taken) = (p.texts, p.used) } }, |was| { NOW.set(was.take()); USED.set(used) });
        let texts = Rc::new(texts);
        if lit.is_some() && follow(&texts) { window.defer(cx, |window, _| window.refresh()) }
        *drawn.borrow_mut() = Drawn { texts, used: taken };
    }
}
/// The texts as they are now. True when what is selected stands elsewhere among them, or is gone.
fn follow(texts: &Rc<Vec<Text>>) -> bool {
    SELECTED.with_borrow_mut(|s| {
        let Some(sel) = s else { return false };
        let find = |p: &Place| {
            if texts.get(p.nth).is_some_and(|t| t.whole == p.of) { return Some(p.nth) }
            // Of several that say the same nobody knows which it was.
            let mut same = texts.iter().enumerate().filter(|(_, t)| t.whole == p.of).map(|(n, _)| n);
            same.next().filter(|_| same.next().is_none())
        };
        let (Some(from), Some(to)) = (find(&sel.from), find(&sel.to)) else { *s = None; return true };
        let moved = (from, to) != (sel.from.nth, sel.to.nth);
        (sel.from.nth, sel.to.nth, sel.texts) = (from, to, texts.clone());
        moved
    })
}
fn place(texts: &[Text], nth: usize, at: Point<Pixels>, zoom: f32, unit: Unit) -> Place {
    let t = &texts[nth];
    let shown = t.layout.text();
    let i = letter_at(&t.layout, t.align, at * (zoom / t.zoom) - t.layout.bounds().origin, unit == Unit::Word);
    Place { nth, of: t.whole.clone(), at: match unit { Unit::Letter => i..i, Unit::Word => word_and_space(&shown, i), Unit::Text => 0..shown.len() } }
}
fn listen(id: GlobalElementId, hitbox: Hitbox, drawn: Rc<RefCell<Drawn>>, window: &mut Window) {
    let (win, handle) = (window.handle.window_id(), window.handle);
    let ours = { let id = id.clone(); move |s: &Selected| s.window == win && s.part == id };
    window.on_mouse_event({
        let (drawn, ours) = (drawn.clone(), ours.clone());
        move |e: &MouseDownEvent, phase, window, _| {
            if !phase.bubble() || e.button != MouseButton::Left || !hitbox.is_hovered(window) { return }
            let zoom = window.zoom();
            let drawn = drawn.borrow();
            let texts = &drawn.texts;
            if drawn.used.iter().any(|(b, z)| b.contains(&(e.position * (zoom / z)))) { return }
            if e.modifiers.shift {
                let Some(nth) = nearest(texts, e.position, zoom) else { return };
                let turned = SELECTED.with_borrow_mut(|s| s.as_mut().filter(|s| ours(s)).map(|s| { (s.to, s.held) = (place(texts, nth, e.position, zoom, s.unit), true) }).is_some());
                if turned { window.refresh() }
                return
            }
            // A little beside its first letter counts too.
            let Some(nth) = texts.iter().rposition(|t| { let s = t.seen; s.size.width > px(0.) && s.size.height > px(0.) && s.dilate(px(4.)).contains(&(e.position * (zoom / t.zoom))) }) else { return };
            let unit = match e.click_count { 0 | 1 => Unit::Letter, 2 => Unit::Word, _ => Unit::Text };
            let at = place(texts, nth, e.position, zoom, unit);
            SELECTED.set(Some(Selected { window: win, handle, seen: true, part: id.clone(), from: at.clone(), to: at, unit, held: true, texts: texts.clone() }));
            window.refresh();
        }
    });
    window.on_mouse_event({
        let ours = ours.clone();
        move |e: &MouseMoveEvent, phase, window, cx| {
            if !phase.capture() { return }
            let zoom = window.zoom();
            let drawn = drawn.borrow();
            let texts = &drawn.texts;
            // Let go outside the window, or it became a drag of something else.
            let through = e.pressed_button != Some(MouseButton::Left) || cx.has_active_drag();
            let turned = SELECTED.with_borrow_mut(|s| {
                let Some(s) = s.as_mut().filter(|s| s.held && ours(s)) else { return false };
                if through { s.held = false; return false }
                let Some(nth) = nearest(texts, e.position, zoom) else { return false };
                let to = place(texts, nth, e.position, zoom, s.unit);
                std::mem::replace(&mut s.to, to.clone()) != to
            });
            if turned { window.refresh() }
        }
    });
    window.on_mouse_event(move |e: &MouseUpEvent, phase, _, _| if phase.capture() && e.button == MouseButton::Left {
        SELECTED.with_borrow_mut(|s| if let Some(sel) = s.as_mut().filter(|s| ours(s)) {
            sel.held = false;
            let (a, b) = sel.ends();
            if a == b { *s = None }
        })
    });
}
/// The text a place belongs to: one on its line first, else the nearest line.
fn nearest(texts: &[Text], at: Point<Pixels>, zoom: f32) -> Option<usize> {
    let off = |v: Pixels, a: Pixels, b: Pixels| if v < a { f32::from(a - v) } else if v > b { f32::from(v - b) } else { 0. };
    texts.iter().enumerate().filter(|(_, t)| t.seen.size.height > px(0.) && t.seen.size.width > px(0.)).map(|(n, t)| {
        let (at, k) = (at * (zoom / t.zoom), t.zoom);
        (n, (off(at.y, t.seen.top(), t.seen.bottom()) * k, off(at.x, t.seen.left(), t.seen.right()) * k))
    }).min_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal)).map(|(n, _)| n)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn words() {
        let t = "+45% to  Fire-Resistance, 1.5 it's";
        let word = |at| &t[word_at(t, at)];
        assert_eq!([word(1), word(2), word(3), word(5), word(7), word(8), word(9), word(13), word(14), word(26), word(31), word(99)], ["45", "45", "%", "to", "  ", "  ", "Fire", "-", "Resistance", "1.5", "it's", "it's"]);
        assert_eq!([&t[word_and_space(t, 5)], &t[word_and_space(t, 9)], &t[word_and_space(t, 26)]], ["to  ", "Fire", "1.5 "]);
        assert_eq!([on_letters("Hea…", 0..5), on_letters("철퇴", 1..3), on_letters("abc", 1..3)], [0..3, 0..3, 1..3]);
        assert_eq!([is_icon("\u{f00c}"), is_icon("1c"), is_icon("\u{f00c} Sold")], [true, false, false]);
        assert_eq!((word_at("", 0), of_text(((1, 2), (3, 4)), 2, 9), of_text(((1, 2), (3, 4)), 3, 9), of_text(((1, 2), (1, 2)), 1, 9)), (0..0, Some(0..9), Some(0..4), None));
    }
}
