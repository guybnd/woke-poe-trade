//! Text and number fields of one line, and boxes of several. Grown from gpui's input example.
use super::theme::{self, FAINT, GOLD_HI, Type, ca};
use gpui::{
    App, Bounds, ClipboardItem, Context, CursorStyle, ElementId, ElementInputHandler, Entity, EntityInputHandler,
    EventEmitter, FocusHandle, Focusable, GlobalElementId, Hsla, KeyBinding, LayoutId, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, Pixels, Point, ShapedLine, SharedString, Style, WrappedLine, Subscription, Task, TextAlign, TextRun,
    UTF16Selection, Window, actions, canvas, div, fill, point, prelude::*, px, relative, size,
};
use crate::steps::Steps;
use gpui::select::{word_and_space, word_at};
use std::ops::Range;
use std::time::Duration;

actions!(field, [
    Backspace, Delete, DeleteWord, DeleteWordAfter, Left, Right, WordLeft, WordRight, SelectLeft, SelectRight, SelectWordLeft,
    SelectWordRight, SelectHome, SelectEnd, SelectAll, Home, End, Paste, Cut, Copy, Submit, StepUp, StepDown, Undo, Redo, RowUp, RowDown,
    SelectUp, SelectDown, Start, Finish, SelectStart, SelectFinish
]);

pub fn bind_keys(cx: &mut App) {
    let on = Some("Field");
    cx.bind_keys([
        KeyBinding::new("backspace", Backspace, on),
        KeyBinding::new("ctrl-backspace", DeleteWord, on),
        KeyBinding::new("delete", Delete, on),
        KeyBinding::new("ctrl-delete", DeleteWordAfter, on),
        // As in the browser on Windows, the old keys for the clipboard too.
        KeyBinding::new("shift-insert", Paste, on),
        KeyBinding::new("ctrl-shift-v", Paste, on),
        KeyBinding::new("ctrl-insert", Copy, on),
        KeyBinding::new("shift-delete", Cut, on),
        KeyBinding::new("shift-backspace", Backspace, on),
        KeyBinding::new("ctrl-home", Start, on),
        KeyBinding::new("ctrl-end", Finish, on),
        KeyBinding::new("ctrl-shift-home", SelectStart, on),
        KeyBinding::new("ctrl-shift-end", SelectFinish, on),
        KeyBinding::new("left", Left, on),
        KeyBinding::new("right", Right, on),
        KeyBinding::new("ctrl-left", WordLeft, on),
        KeyBinding::new("ctrl-right", WordRight, on),
        KeyBinding::new("shift-left", SelectLeft, on),
        KeyBinding::new("shift-right", SelectRight, on),
        KeyBinding::new("ctrl-shift-left", SelectWordLeft, on),
        KeyBinding::new("ctrl-shift-right", SelectWordRight, on),
        KeyBinding::new("shift-home", SelectHome, on),
        KeyBinding::new("shift-end", SelectEnd, on),
        KeyBinding::new("ctrl-a", SelectAll, on),
        KeyBinding::new("home", Home, on),
        KeyBinding::new("end", End, on),
        KeyBinding::new("ctrl-v", Paste, on),
        KeyBinding::new("ctrl-x", Cut, on),
        KeyBinding::new("ctrl-c", Copy, on),
        KeyBinding::new("ctrl-z", Undo, on),
        KeyBinding::new("ctrl-y", Redo, on),
        KeyBinding::new("ctrl-shift-z", Redo, on),
        KeyBinding::new("enter", Submit, on),
        KeyBinding::new("up", StepUp, Some("Steps")),
        KeyBinding::new("down", StepDown, Some("Steps")),
        KeyBinding::new("up", RowUp, Some("Lines")),
        KeyBinding::new("down", RowDown, Some("Lines")),
        KeyBinding::new("shift-up", SelectUp, Some("Lines")),
        KeyBinding::new("shift-down", SelectDown, Some("Lines")),
    ]);
}

pub enum FieldEvent {
    /// Typed, pasted or cut; not sent for `set`.
    Changed,
    Submit,
    /// Up (true) or Down, in a box that is `stepped` by its owner.
    Step(bool),
    /// The wheel or the arrow keys changed the number (each step is `Changed` as well), and it rests now.
    Rest,
    Focus,
    Blur,
}

type Was = (SharedString, Range<usize>);
/// What Undo and Redo go through in one box, as a browser's: letters typed in a row are one step.
#[derive(Default)]
struct Past { back: Vec<Was>, on: Vec<Was>, /** Where the next letter typed belongs to the last step. */ typed_to: Option<usize> }
impl Past {
    /// Before a change of `was` that puts `new` at `at`.
    fn note(&mut self, was: Was, at: usize, new: &str) {
        let letter = was.1.is_empty() && new.chars().count() == 1;
        if !(letter && self.typed_to == Some(at)) { self.back.push(was); }
        if self.back.len() > 200 { self.back.remove(0); }
        self.on.clear();
        self.typed_to = letter.then_some(at + new.len());
    }
    /// The one before or after `now`.
    fn turn(&mut self, now: Was, back: bool) -> Option<Was> {
        let (from, to) = if back { (&mut self.back, &mut self.on) } else { (&mut self.on, &mut self.back) };
        let was = from.pop()?;
        to.push(now);
        self.typed_to = None;
        Some(was)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Stepping { No, /** Its owner does it. */ Owner, Itself(Steps) }
/// How often a text held past its edge moves.
const DRAG: Duration = Duration::from_millis(30);
/// The wheel and the arrows are through once they rest this long: what they came to is saved once.
const REST: Duration = Duration::from_millis(300);

pub struct Field {
    past: Past,
    focus: FocusHandle,
    text: SharedString,
    placeholder: SharedString,
    /// The placeholder's colour.
    pub hint: Hsla,
    /// Takes only what a number is written with.
    numeric: bool,
    steps: Stepping,
    /// It was stepped a moment ago.
    resting: Option<Task<()>>,
    /// Several lines: Enter starts another, and it grows with what is in it.
    tall: bool,
    /// Each line as it was drawn, folded at the box's edge.
    rows: std::rc::Rc<[WrappedLine]>,
    row_height: Pixels,
    /// "Wheel steps it up or down", under it for a moment.
    peek: Option<Task<()>>,
    align: TextAlign,
    colour: Hsla,
    selected: Range<usize>,
    reversed: bool,
    marked: Option<Range<usize>>,
    line: Option<ShapedLine>,
    bounds: Option<Bounds<Pixels>>,
    /// How far a text wider than the field is scrolled.
    scroll: Pixels,
    /// The mouse is held down in it: what the press took, a letter's place or a whole word.
    selecting: Option<Range<usize>>,
    /// The mouse is held past an edge: the text comes along.
    dragging: Option<Task<()>>,
    _focus: [Subscription; 2],
}

impl EventEmitter<FieldEvent> for Field {}
impl Focusable for Field {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Field {
    /// Where its words were drawn last.
    pub fn at(&self) -> Option<Bounds<Pixels>> { self.bounds }
    pub fn new(placeholder: impl Into<SharedString>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle().tab_index(0).tab_stop(true);
        let on = cx.on_focus(&focus, window, |this: &mut Self, _, cx| { this.teach(cx); cx.emit(FieldEvent::Focus); cx.notify() });
        let off = cx.on_blur(&focus, window, |this: &mut Self, _, cx| {
            (this.selecting, this.dragging) = (None, None);
            this.peek = None;
            // Its cursor stays where it was, unseen: the keyboard may come back by itself.
            cx.emit(FieldEvent::Blur);
            cx.notify()
        });
        Field {
            past: Past::default(), focus, text: "".into(), placeholder: placeholder.into(), hint: FAINT.into(), numeric: false, steps: Stepping::No, resting: None, tall: false, rows: [].into(), row_height: px(16.), peek: None, align: TextAlign::Left,
            colour: theme::FG.into(), selected: 0..0, reversed: false, marked: None, line: None, bounds: None,
            scroll: px(0.), selecting: None, dragging: None, _focus: [on, off],
        }
    }
    /// A min or max box. Up, Down and the wheel step it by one; see `steps` and `stepped`.
    pub fn number(placeholder: impl Into<SharedString>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        Field { numeric: true, steps: Stepping::Itself(Steps::default()), align: TextAlign::Center, colour: GOLD_HI.into(), ..Field::new(placeholder, window, cx) }
    }
    /// A box of several lines, as high as its text. Give it a least height where it's drawn.
    pub fn lines(placeholder: impl Into<SharedString>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        Field { tall: true, ..Field::new(placeholder, window, cx) }
    }
    /// To the right, in the words' own colour.
    pub fn plain(self) -> Self { Field { align: TextAlign::Right, colour: theme::FG.into(), hint: theme::DIM.into(), ..self } }
    /// Its owner steps it for Up, Down and the wheel: `FieldEvent::Step`, and `wheel::notch` where it is drawn.
    pub fn stepped(mut self) -> Self {
        self.steps = Stepping::Owner;
        self
    }
    /// How Up, Down and the wheel step it. Call while making or drawing it.
    pub fn set_steps(&mut self, by: Steps) { self.steps = Stepping::Itself(by) }
    pub fn steps(mut self, by: Steps) -> Self { self.set_steps(by); self }
    /// It was stepped a moment ago: what it's for may not show that yet.
    pub fn is_stepping(&self) -> bool { self.resting.is_some() }
    fn step(&mut self, up: bool, cx: &mut Context<Self>) {
        let by = match self.steps { Stepping::No => return, Stepping::Owner => return cx.emit(FieldEvent::Step(up)), Stepping::Itself(by) => by };
        let Some(n) = by.next(self.value(), up) else { return };
        self.set(show_number(n), cx);
        cx.emit(FieldEvent::Changed);
        self.resting = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(REST).await;
            if this.update(cx, |_, cx| cx.emit(FieldEvent::Rest)).is_err() { return }
            // What it's for answers in its own time: until then it isn't set back to what was.
            cx.background_executor().timer(REST).await;
            let _ = this.update(cx, |this, cx| { this.resting = None; cx.notify() });
        }));
    }
    /// A box just clicked into says that the wheel steps it: a few times ever, never once that was used.
    fn teach(&mut self, cx: &mut Context<Self>) {
        if self.steps == Stepping::No || !crate::tips::take(wheel::HINT, 3) { return }
        self.peek = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_millis(2500)).await;
            let _ = this.update(cx, |this, cx| { this.peek = None; cx.notify() });
        }));
    }
    pub fn centred(mut self) -> Self {
        self.align = TextAlign::Center;
        self
    }
    /// Where its text stands. Call while drawing: doesn't ask for another draw.
    pub fn set_align(&mut self, to: TextAlign) { self.align = to }
    /// What it says while it's empty.
    pub fn set_placeholder(&mut self, words: impl Into<SharedString>) { self.placeholder = words.into() }
    pub fn text(&self) -> &str {
        &self.text
    }
    pub fn value(&self) -> Option<f64> {
        self.text.trim().replace(',', ".").parse().ok().filter(|n: &f64| n.is_finite())
    }
    pub fn is_focused(&self, window: &Window) -> bool {
        self.focus.is_focused(window)
    }
    /// Call while drawing: doesn't ask for another draw.
    pub fn set_colour(&mut self, colour: impl Into<Hsla>) {
        self.colour = colour.into();
    }
    /// Puts a text in without telling anyone.
    pub fn set(&mut self, text: impl Into<SharedString>, cx: &mut Context<Self>) {
        let text = text.into();
        if text == self.text {
            return;
        }
        self.text = text;
        (self.selecting, self.dragging) = (None, None);
        self.past = Past::default();
        self.selected = self.text.len()..self.text.len();
        self.reversed = false;
        self.marked = None;
        cx.notify();
    }
    pub fn set_value(&mut self, n: Option<f64>, cx: &mut Context<Self>) {
        // A box being typed in keeps the player's own writing ("1.", "0.50").
        if self.value() != n || n.is_none() {
            self.set(n.map(show_number).unwrap_or_default(), cx);
        }
    }
    pub fn select_all_text(&mut self, cx: &mut Context<Self>) {
        self.selected = 0..self.text.len();
        self.reversed = false;
        cx.notify();
    }

    fn cursor(&self) -> usize {
        if self.reversed { self.selected.start } else { self.selected.end }
    }
    fn move_to(&mut self, at: usize, cx: &mut Context<Self>) {
        self.selected = at..at;
        self.reversed = false;
        cx.notify();
    }
    fn select_to(&mut self, at: usize, cx: &mut Context<Self>) {
        // One selection at a time, as in a page.
        gpui::clear_selection(cx);
        if self.reversed { self.selected.start = at } else { self.selected.end = at }
        if self.selected.end < self.selected.start {
            self.reversed = !self.reversed;
            self.selected = self.selected.end..self.selected.start;
        }
        cx.notify();
    }
    fn before(&self, at: usize) -> usize {
        self.text[..at].char_indices().next_back().map_or(0, |(i, _)| i)
    }
    fn after(&self, at: usize) -> usize {
        self.text[at..].chars().next().map_or(at, |c| at + c.len_utf8())
    }
    /// Where the word before the cursor starts, as Ctrl with an arrow goes.
    fn word_before(&self, at: usize) -> usize {
        let head = self.text[..at].trim_end();
        if head.is_empty() { 0 } else { word_at(head, self.before(head.len())).start }
    }
    /// Where the next word starts.
    fn word_after(&self, at: usize) -> usize {
        let word = if self.text[at..].starts_with(char::is_whitespace) { at } else { word_at(&self.text, at).end };
        self.text.len() - self.text[word..].trim_start().len()
    }
    /// Where the cursor of a text of several lines was last drawn, and before which letter: for what scrolls round it.
    pub fn caret(&self) -> Option<(usize, Bounds<Pixels>)> { self.bounds.filter(|_| self.tall).map(|b| (self.cursor(), Bounds::new(b.origin + self.spot_of(self.cursor()), size(px(1.), self.row_height)))) }
    /// Where the cursor is drawn at `at`, from the box's corner.
    fn spot_of(&self, at: usize) -> Point<Pixels> {
        let (mut from, mut top) = (0, px(0.));
        for row in self.rows.iter() {
            if at <= from + row.len() { return row.position_for_index(at - from, self.row_height).unwrap_or_default() + point(px(0.), top) }
            from += row.len() + 1;
            top += row.size(self.row_height).height;
        }
        point(px(0.), px(0.))
    }
    fn index_of(&self, spot: Point<Pixels>) -> usize {
        if self.text.is_empty() { return 0 }
        let (mut from, mut top) = (0, px(0.));
        for row in self.rows.iter() {
            let high = row.size(self.row_height).height;
            if spot.y < top + high { return from + row.closest_index_for_position(point(spot.x, (spot.y - top).max(px(0.))), self.row_height).unwrap_or_else(|i| i) }
            from += row.len() + 1;
            top += high;
        }
        self.text.len()
    }
    /// The same place a row up or down; the start or the end beyond the first and the last.
    fn row_from(&self, by: f32) -> usize {
        let spot = self.spot_of(self.cursor()) + point(px(0.), self.row_height * (by + 0.5));
        if spot.y < px(0.) { 0 } else { self.index_of(spot) }
    }
    fn line_start(&self) -> usize { self.text[..self.cursor()].rfind('\n').map_or(0, |i| i + 1) }
    fn line_end(&self) -> usize { self.text[self.cursor()..].find('\n').map_or(self.text.len(), |i| self.cursor() + i) }
    fn index_at(&self, position: Point<Pixels>) -> usize {
        if self.tall { return self.bounds.map_or(0, |b| self.index_of(position - b.origin)) }
        match (&self.bounds, &self.line) {
            (Some(b), Some(line)) if !self.text.is_empty() => line.closest_index_for_x(position.x - b.left() - self.inset(b, line)),
            _ => 0,
        }
    }
    /// The letter there, where `index_at` gives the nearest gap between two.
    fn letter_under(&self, at: Point<Pixels>) -> usize {
        match (&self.bounds, &self.line) {
            (Some(b), Some(line)) if !self.tall && !self.text.is_empty() => line.index_for_x(at.x - b.left() - self.inset(b, line)).unwrap_or(self.text.len()),
            _ => self.index_at(at),
        }
    }
    /// Where the text starts, from the field's left edge.
    fn inset(&self, b: &Bounds<Pixels>, line: &ShapedLine) -> Pixels {
        let room = b.size.width - line.width();
        if room < px(0.) {
            return -self.scroll;
        }
        match self.align {
            TextAlign::Left => px(0.),
            TextAlign::Center => room / 2.,
            TextAlign::Right => room,
        }
    }
    fn turn(&mut self, back: bool, cx: &mut Context<Self>) {
        let Some((text, selected)) = self.past.turn((self.text.clone(), self.selected.clone()), back) else { return };
        (self.text, self.selected, self.reversed, self.marked) = (text, selected, false, None);
        (self.resting, self.selecting, self.dragging) = (None, None, None);
        cx.emit(FieldEvent::Changed);
        cx.notify();
    }
    fn erase(&mut self, to: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected.is_empty() {
            self.select_to(to, cx);
        }
        self.replace_text_in_range(None, "", window, cx);
    }

    fn mouse_down(&mut self, e: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let was_focused = self.focus.is_focused(window);
        window.focus(&self.focus, cx);
        let at = self.index_at(e.position);
        if e.click_count >= 3 || self.numeric && (e.click_count == 2 || !was_focused) {
            // A first click into a number selects it, as today.
            self.select_all_text(cx);
        } else if e.modifiers.shift {
            self.selecting = Some(if self.reversed { self.selected.end..self.selected.end } else { self.selected.start..self.selected.start });
            self.select_to(at, cx);
        } else {
            // A second click takes the word, and what is dragged over then comes word by word.
            let from = if e.click_count == 2 { word_and_space(&self.text, self.letter_under(e.position)) } else { at..at };
            self.selecting = Some(from.clone());
            (self.selected, self.reversed) = (from, false);
            cx.notify();
        }
    }
    fn mouse_up(&mut self, _: &MouseUpEvent, _: &mut Window, _: &mut Context<Self>) {
        (self.selecting, self.dragging) = (None, None);
    }
    fn mouse_move(&mut self, e: &MouseMoveEvent, _: &mut Window, cx: &mut Context<Self>) {
        // Let go where nobody told.
        if e.pressed_button != Some(MouseButton::Left) { (self.selecting, self.dragging) = (None, None) }
        if self.selecting.is_none() { return }
        self.drag_to(e.position, cx);
        // Past an edge it goes on by itself while the mouse is held.
        let past = self.past(e.position);
        self.dragging = (past != px(0.)).then(|| { let at = e.position; cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(DRAG).await;
            if this.update(cx, |this, cx| { this.scroll += past; this.drag_to(at, cx) }).is_err() { return }
        }) });
    }
    /// How far a text wider than its box moves at a time with the mouse there.
    fn past(&self, at: Point<Pixels>) -> Pixels {
        let Some(b) = self.bounds.filter(|b| !self.tall && self.line.as_ref().is_some_and(|l| l.width() > b.size.width)) else { return px(0.) };
        let by = if at.x < b.left() { at.x - b.left() } else if at.x > b.right() { at.x - b.right() } else { return px(0.) };
        (by * 0.3).clamp(px(-24.), px(24.))
    }
    fn drag_to(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(from) = self.selecting.clone() else { return };
        let to = if from.is_empty() { let to = self.index_at(at); to..to } else { word_and_space(&self.text, self.letter_under(at)) };
        self.reversed = to.start < from.start;
        self.selected = from.start.min(to.start)..from.end.max(if self.reversed { from.end } else { to.end });
        cx.notify();
    }

    fn from_utf16(&self, at: usize) -> usize {
        let mut units = 0;
        self.text.char_indices().find(|(_, c)| { let here = units >= at; units += c.len_utf16(); here }).map_or(self.text.len(), |(i, _)| i)
    }
    fn to_utf16(&self, at: usize) -> usize {
        self.text[..at].encode_utf16().count()
    }
    fn range_from_utf16(&self, r: &Range<usize>) -> Range<usize> {
        self.from_utf16(r.start)..self.from_utf16(r.end)
    }
    fn range_to_utf16(&self, r: &Range<usize>) -> Range<usize> {
        self.to_utf16(r.start)..self.to_utf16(r.end)
    }
    fn clean(&self, text: &str) -> String {
        text.chars().filter(|c| if self.numeric { c.is_ascii_digit() || matches!(c, '.' | ',' | '-') } else { !c.is_control() || self.tall && *c == '\n' }).collect()
    }
}

/// A number as JavaScript writes it in a box: no trailing zeros.
pub fn show_number(n: f64) -> String {
    format!("{n}")
}

impl EntityInputHandler for Field {
    fn text_for_range(&mut self, r: Range<usize>, actual: &mut Option<Range<usize>>, _: &mut Window, _: &mut Context<Self>) -> Option<String> {
        let range = self.range_from_utf16(&r);
        actual.replace(self.range_to_utf16(&range));
        Some(self.text[range].to_string())
    }
    fn selected_text_range(&mut self, _: bool, _: &mut Window, _: &mut Context<Self>) -> Option<UTF16Selection> {
        Some(UTF16Selection { range: self.range_to_utf16(&self.selected), reversed: self.reversed })
    }
    fn set_selected_text_range(&mut self, r: Range<usize>, _: &mut Window, cx: &mut Context<Self>) {
        self.selected = self.range_from_utf16(&r);
        self.reversed = false;
        cx.notify();
    }
    fn text_length_utf16(&mut self, _: &mut Window, _: &mut Context<Self>) -> Option<usize> {
        Some(self.text.encode_utf16().count())
    }
    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.marked.as_ref().map(|r| self.range_to_utf16(r))
    }
    fn unmark_text(&mut self, _: &mut Window, _: &mut Context<Self>) {
        self.marked = None;
    }
    fn replace_text_in_range(&mut self, r: Option<Range<usize>>, new: &str, _: &mut Window, cx: &mut Context<Self>) {
        let range = r.map(|r| self.range_from_utf16(&r)).or(self.marked.take()).unwrap_or(self.selected.clone());
        let new = self.clean(new);
        if new != self.text[range.clone()] { self.past.note((self.text.clone(), self.selected.clone()), range.start, &new) }
        self.text = format!("{}{new}{}", &self.text[..range.start], &self.text[range.end..]).into();
        self.move_to(range.start + new.len(), cx);
        (self.resting, self.selecting, self.dragging) = (None, None, None);
        cx.emit(FieldEvent::Changed);
    }
    fn replace_and_mark_text_in_range(&mut self, r: Option<Range<usize>>, new: &str, _: Option<Range<usize>>, window: &mut Window, cx: &mut Context<Self>) {
        let start = r.as_ref().map(|r| self.range_from_utf16(r)).or(self.marked.clone()).unwrap_or(self.selected.clone()).start;
        self.replace_text_in_range(r, new, window, cx);
        let end = self.selected.end;
        self.marked = (end > start).then_some(start..end);
    }
    fn bounds_for_range(&mut self, r: Range<usize>, b: Bounds<Pixels>, _: &mut Window, _: &mut Context<Self>) -> Option<Bounds<Pixels>> {
        let range = self.range_from_utf16(&r);
        if self.tall { return Some(Bounds::new(b.origin + self.spot_of(range.start), size(px(1.), self.row_height))) }
        let line = self.line.as_ref()?;
        let left = b.left() + self.inset(&b, line);
        Some(Bounds::from_corners(point(left + line.x_for_index(range.start), b.top()), point(left + line.x_for_index(range.end), b.bottom())))
    }
    fn selection_bounds_for_range(&mut self, r: Range<usize>, b: Bounds<Pixels>, w: &mut Window, cx: &mut Context<Self>) -> Vec<Bounds<Pixels>> {
        self.bounds_for_range(r, b, w, cx).into_iter().collect()
    }
    fn character_index_for_point(&mut self, p: Point<Pixels>, _: &mut Window, _: &mut Context<Self>) -> Option<usize> {
        Some(self.to_utf16(self.index_at(p)))
    }
}

struct FieldText(Entity<Field>);
impl Element for FieldText {
    type RequestLayoutState = ();
    type PrepaintState = Option<ShapedLine>;

    fn id(&self) -> Option<ElementId> {
        None
    }
    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }
    fn request_layout(&mut self, _: Option<&GlobalElementId>, _: Option<&gpui::InspectorElementId>, window: &mut Window, cx: &mut App) -> (LayoutId, ()) {
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        style.size.height = window.line_height().into();
        (window.request_layout(style, [], cx), ())
    }
    fn prepaint(&mut self, _: Option<&GlobalElementId>, _: Option<&gpui::InspectorElementId>, _: Bounds<Pixels>, _: &mut (), window: &mut Window, cx: &mut App) -> Self::PrepaintState {
        let field = self.0.read(cx);
        let style = window.text_style();
        let (text, color) = if field.text.is_empty() { (field.placeholder.clone(), field.hint) } else { (field.text.clone(), style.color) };
        let run = TextRun { len: text.len(), font: style.font(), color, background_color: None, underline: None, strikethrough: None };
        Some(window.text_system().shape_line(text, style.font_size.to_pixels(window.rem_size()), &[run], None))
    }
    fn paint(&mut self, _: Option<&GlobalElementId>, _: Option<&gpui::InspectorElementId>, b: Bounds<Pixels>, _: &mut (), line: &mut Self::PrepaintState, window: &mut Window, cx: &mut App) {
        let Some(line) = line.take() else { return };
        let focus = self.0.read(cx).focus.clone();
        window.handle_input(&focus, ElementInputHandler::new(b, self.0.clone()), cx);
        let focused = focus.is_focused(window);
        let (left, selected, cursor, empty) = self.0.update(cx, |f, _| {
            // Keep the cursor in sight of a text wider than the field.
            let x = line.x_for_index(f.cursor().min(line.len()));
            let most = (line.width() + px(2.) - b.size.width).max(px(0.));
            f.scroll = if focused { f.scroll.clamp((x + px(2.) - b.size.width).max(px(0.)), x) } else { px(0.) }.min(most);
            (b.left() + f.inset(&b, &line), f.selected.clone(), f.cursor(), f.text.is_empty())
        });
        window.with_content_mask(Some(gpui::ContentMask { bounds: b }), |window| {
            if focused && !selected.is_empty() {
                let (x0, x1) = (line.x_for_index(selected.start), line.x_for_index(selected.end));
                window.paint_quad(fill(Bounds::from_corners(point(left + x0, b.top()), point(left + x1, b.bottom())), ca(0xd4a64a, 0.35)));
            }
            let _ = line.paint(point(left, b.origin.y), window.line_height(), TextAlign::Left, None, window, cx);
            if focused && selected.is_empty() {
                let x = if empty { px(0.) } else { line.x_for_index(cursor) };
                window.paint_quad(fill(Bounds::new(point(left + x, b.top() + px(2.)), size(px(1.), b.size.height - px(4.))), GOLD_HI));
            }
        });
        self.0.update(cx, |f, _| {
            f.line = Some(line);
            f.bounds = Some(b);
        });
    }
}

fn shape(field: &Field, width: Option<Pixels>, window: &Window) -> Vec<WrappedLine> {
    let style = window.text_style();
    let (text, color) = if field.text.is_empty() { (field.placeholder.clone(), field.hint) } else { (field.text.clone(), field.colour) };
    let run = TextRun { len: text.len(), font: style.font(), color, background_color: None, underline: None, strikethrough: None };
    window.text_system().shape_text(text, style.font_size.to_pixels(window.rem_size()), &[run], width, None).map(|l| l.into_vec()).unwrap_or_default()
}
/// The same for a box of several lines: as high as they are.
struct LinesText(Entity<Field>);
impl Element for LinesText {
    type RequestLayoutState = ();
    type PrepaintState = Vec<WrappedLine>;

    fn id(&self) -> Option<ElementId> { None }
    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> { None }
    fn request_layout(&mut self, _: Option<&GlobalElementId>, _: Option<&gpui::InspectorElementId>, window: &mut Window, _: &mut App) -> (LayoutId, ()) {
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        let field = self.0.clone();
        let high = window.line_height();
        (window.request_measured_layout(style, move |known, room, window, cx| {
            let width = known.width.or(match room.width { gpui::AvailableSpace::Definite(w) => Some(w), _ => None });
            let rows = shape(field.read(cx), width, window);
            size(width.unwrap_or_default(), rows.iter().fold(px(0.), |h, l| h + l.size(high).height).max(high))
        }), ())
    }
    fn prepaint(&mut self, _: Option<&GlobalElementId>, _: Option<&gpui::InspectorElementId>, b: Bounds<Pixels>, _: &mut (), window: &mut Window, cx: &mut App) -> Vec<WrappedLine> { shape(self.0.read(cx), Some(b.size.width), window) }
    fn paint(&mut self, _: Option<&GlobalElementId>, _: Option<&gpui::InspectorElementId>, b: Bounds<Pixels>, _: &mut (), rows: &mut Vec<WrappedLine>, window: &mut Window, cx: &mut App) {
        let focus = self.0.read(cx).focus.clone();
        window.handle_input(&focus, ElementInputHandler::new(b, self.0.clone()), cx);
        let high = window.line_height();
        let rows = std::mem::take(rows);
        let marks = self.0.update(cx, |f, _| {
            (f.rows, f.row_height, f.bounds) = (rows.into(), high, Some(b));
            if !focus.is_focused(window) { return vec![] }
            if f.selected.is_empty() || f.text.is_empty() { return vec![fill(Bounds::new(b.origin + f.spot_of(if f.text.is_empty() { 0 } else { f.cursor() }) + point(px(0.), px(2.)), size(px(1.), high - px(4.))), GOLD_HI)] }
            let (from, to) = (f.spot_of(f.selected.start), f.spot_of(f.selected.end));
            let mut out = vec![];
            let mut y = from.y;
            while y <= to.y + px(0.5) {
                let (l, r) = (if y == from.y { from.x } else { px(0.) }, if (y - to.y).abs() < px(0.5) { to.x } else { b.size.width });
                out.push(fill(Bounds::from_corners(b.origin + point(l, y), b.origin + point(r, y + high)), ca(0xd4a64a, 0.35)));
                y += high;
            }
            out
        });
        for m in marks { window.paint_quad(m) }
        let mut at = b.origin;
        let rows = self.0.read(cx).rows.clone();
        for l in rows.iter() {
            let _ = l.paint(at, high, TextAlign::Left, None, window, cx);
            at.y += l.size(high).height;
        }
    }
}

impl Render for Field {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full().flex().map(|d| if self.tall { d.items_start() } else { d.items_center() })
            .key_context(if self.numeric { "Field Steps Number" } else if self.steps != Stepping::No { "Field Steps" } else if self.tall { "Field Lines" } else { "Field" }).track_focus(&self.focus).cursor(CursorStyle::IBeam)
            .text_color(self.colour)
            .on_action(cx.listener(|f, _: &Backspace, w, cx| f.erase(f.before(f.cursor()), w, cx)))
            .on_action(cx.listener(|f, _: &DeleteWord, w, cx| f.erase(f.word_before(f.cursor()), w, cx)))
            .on_action(cx.listener(|f, _: &Delete, w, cx| f.erase(f.after(f.cursor()), w, cx)))
            .on_action(cx.listener(|f, _: &DeleteWordAfter, w, cx| f.erase(f.word_after(f.cursor()), w, cx)))
            .on_action(cx.listener(|f, _: &Start, _, cx| f.move_to(0, cx)))
            .on_action(cx.listener(|f, _: &Finish, _, cx| f.move_to(f.text.len(), cx)))
            .on_action(cx.listener(|f, _: &SelectStart, _, cx| f.select_to(0, cx)))
            .on_action(cx.listener(|f, _: &SelectFinish, _, cx| f.select_to(f.text.len(), cx)))
            .on_action(cx.listener(|f, _: &Left, _, cx| { let to = if f.selected.is_empty() { f.before(f.cursor()) } else { f.selected.start }; f.move_to(to, cx) }))
            .on_action(cx.listener(|f, _: &Right, _, cx| { let to = if f.selected.is_empty() { f.after(f.cursor()) } else { f.selected.end }; f.move_to(to, cx) }))
            .on_action(cx.listener(|f, _: &WordLeft, _, cx| f.move_to(f.word_before(f.cursor()), cx)))
            .on_action(cx.listener(|f, _: &WordRight, _, cx| f.move_to(f.word_after(f.cursor()), cx)))
            .on_action(cx.listener(|f, _: &SelectLeft, _, cx| f.select_to(f.before(f.cursor()), cx)))
            .on_action(cx.listener(|f, _: &SelectRight, _, cx| f.select_to(f.after(f.cursor()), cx)))
            .on_action(cx.listener(|f, _: &SelectWordLeft, _, cx| f.select_to(f.word_before(f.cursor()), cx)))
            .on_action(cx.listener(|f, _: &SelectWordRight, _, cx| f.select_to(f.word_after(f.cursor()), cx)))
            .on_action(cx.listener(|f, _: &SelectHome, _, cx| f.select_to(f.line_start(), cx)))
            .on_action(cx.listener(|f, _: &SelectEnd, _, cx| f.select_to(f.line_end(), cx)))
            .on_action(cx.listener(|f, _: &SelectAll, _, cx| { gpui::clear_selection(cx); f.select_all_text(cx) }))
            .on_action(cx.listener(|f, _: &Home, _, cx| f.move_to(f.line_start(), cx)))
            .on_action(cx.listener(|f, _: &End, _, cx| f.move_to(f.line_end(), cx)))
            .on_action(cx.listener(|f, _: &Submit, w, cx| if f.tall { f.replace_text_in_range(None, "\n", w, cx) } else { cx.emit(FieldEvent::Submit) }))
            .on_action(cx.listener(|f, _: &RowUp, _, cx| f.move_to(f.row_from(-1.), cx)))
            .on_action(cx.listener(|f, _: &RowDown, _, cx| f.move_to(f.row_from(1.), cx)))
            .on_action(cx.listener(|f, _: &SelectUp, _, cx| f.select_to(f.row_from(-1.), cx)))
            .on_action(cx.listener(|f, _: &SelectDown, _, cx| f.select_to(f.row_from(1.), cx)))
            .on_action(cx.listener(|f, _: &StepUp, _, cx| f.step(true, cx)))
            .on_action(cx.listener(|f, _: &StepDown, _, cx| f.step(false, cx)))
            .on_action(cx.listener(|f, _: &Paste, w, cx| {
                if let Some(text) = cx.read_from_clipboard().and_then(|c| c.text()) {
                    let text = if f.tall { text.replace("\r\n", "\n").replace('\r', "\n") } else { text.replace(['\r', '\n'], " ") };
                    f.replace_text_in_range(None, &text, w, cx);
                }
            }))
            .on_action(cx.listener(|f, _: &Undo, _, cx| f.turn(true, cx)))
            .on_action(cx.listener(|f, _: &Redo, _, cx| f.turn(false, cx)))
            .on_action(cx.listener(|f, _: &Copy, w, cx| {
                // Words of the window are, not the box's own: the window copies them.
                if f.selected.is_empty() || gpui::has_selection(w) { cx.propagate() } else {
                    cx.write_to_clipboard(ClipboardItem::new_string(f.text[f.selected.clone()].to_string()));
                }
            }))
            .on_action(cx.listener(|f, _: &Cut, w, cx| {
                if !f.selected.is_empty() {
                    cx.write_to_clipboard(ClipboardItem::new_string(f.text[f.selected.clone()].to_string()));
                    f.replace_text_in_range(None, "", w, cx);
                }
            }))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::mouse_down))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::mouse_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::mouse_up))
            .when(matches!(self.steps, Stepping::Itself(by) if by.takes_wheel()), |d| d.on_scroll(cx.listener(|f, e, _, cx| if let Some(up) = wheel::notch(cx.entity_id(), e, cx) { f.step(up, cx) })))
            .child(if self.tall { LinesText(cx.entity()).into_any_element() } else { FieldText(cx.entity()).into_any_element() })
            // Held down it hears the mouse wherever that goes.
            .children(self.selecting.is_some().then(|| { let me = cx.entity().downgrade(); canvas(|_, _, _| (), move |_, _, w, _| w.on_mouse_event(move |e: &MouseMoveEvent, phase, w, cx| if phase.capture() { let _ = me.update(cx, |f, cx| f.mouse_move(e, w, cx)); })).absolute().size_0() }))
            .children(self.peek.as_ref().filter(|_| !crate::tips::gone(wheel::HINT)).map(|_| peek(self.bounds)))
            .children(crate::places::spot(|| format!("box {}", self.placeholder))).children(crate::places::word(|| self.text.clone()))
    }
}

fn peek(at: Option<Bounds<Pixels>>) -> impl IntoElement {
    let at = at.map_or(point(px(0.), px(0.)), |b| point(b.left(), b.bottom() + px(4.)));
    gpui::deferred(gpui::anchored().position(at).snap_to_window_with_margin(px(4.)).child(
        div().flex().items_center().gap(px(5.)).px(px(8.)).py(px(3.)).bg(theme::PANEL_SOLID).border_1().border_color(theme::LINE_STRONG).rounded(px(3.))
            .shadow(vec![theme::shadow(0., 2., 8., 0., ca(0, 0.45), false)]).num(theme::XS).text_color(theme::DIM).whitespace_nowrap()
            .child(crate::widgets::wheel_cap()).child("steps it up or down"),
    )).with_priority(20)
}

/// The mouse wheel over number boxes (number-wheel.ts). A box takes it, unless
/// a scroll is going on that only carried the box under the mouse.
pub mod wheel {
    use gpui::{App, ScrollDelta, ScrollEvent};
    use std::cell::RefCell;
    use std::hash::{DefaultHasher, Hash, Hasher};
    use std::time::{Duration, Instant};

    pub(super) const HINT: &str = "number-wheel";
    /// Windows can be set to scroll one line a notch; a touchpad's small moves add up to one.
    const NOTCH: f32 = 25.;
    const SCROLLING: Duration = Duration::from_millis(500);
    const PAUSE: Duration = Duration::from_millis(400);

    #[derive(Default)]
    struct Last { at: Option<Instant>, /** The box it turned, 0 for anything else. */ on: u64, sum: f32 }
    impl Last {
        /// None: the scroll carries on. Else the notches it made: -1, 0 or 1.
        fn turn(&mut self, on: u64, by: f32, now: Instant) -> Option<f32> {
            let rest = self.at.map(|at| now - at);
            self.at = Some(now);
            if self.on != on && rest.is_some_and(|r| r < SCROLLING) { return None }
            if self.on != on || rest.is_none_or(|r| r > PAUSE) { self.sum = 0. }
            self.on = on;
            self.sum += by;
            if self.sum.abs() < NOTCH { return Some(0.) }
            Some(std::mem::take(&mut self.sum).signum())
        }
    }
    thread_local! { static LAST: RefCell<Last> = RefCell::default() }

    /// The wheel turned over something that isn't a box: the list scrolls.
    pub fn elsewhere() { LAST.with_borrow_mut(|l| (l.at, l.on) = (Some(Instant::now()), 0)) }
    /// Over the box `on`: whether to step it up or down. Left alone, the event goes on to the list.
    pub fn notch(on: impl Hash, e: &ScrollEvent, cx: &mut App) -> Option<bool> {
        if e.modifiers.control { return None }
        // A mouse's own notch counts whole, however few lines it scrolls.
        let by = match e.delta { ScrollDelta::Lines(l) if l.y != 0. => l.y.signum() * NOTCH, ScrollDelta::Lines(_) => 0., ScrollDelta::Pixels(p) => p.y.into() };
        if by == 0. { return None }
        let mut h = DefaultHasher::new();
        on.hash(&mut h);
        let turned = LAST.with_borrow_mut(|l| {
            if let Some(at) = gpui::scroll_keys::scrolled().filter(|at| l.at.is_none_or(|was| *at > was)) { (l.at, l.on) = (Some(at), 0) }
            l.turn(h.finish() | 1, by, Instant::now())
        })?;
        cx.stop_propagation();
        if turned == 0. { return None }
        used();
        Some(turned > 0.)
    }
    /// The wheel stepped a number: nothing left to teach.
    pub fn used() { crate::tips::retire(HINT) }

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn a_scroll_going_on_carries_on() {
            let (mut l, t) = (Last::default(), Instant::now());
            let at = |ms| t + Duration::from_millis(ms);
            assert_eq!(l.turn(1, NOTCH, at(0)), Some(1.));
            // Another box slid under the mouse.
            assert_eq!((l.turn(2, -NOTCH, at(300)), l.turn(2, -NOTCH, at(600))), (None, None));
            assert_eq!(l.turn(2, -NOTCH, at(1200)), Some(-1.));
            // A touchpad.
            assert_eq!((l.turn(2, 10., at(1300)), l.turn(2, 10., at(1310)), l.turn(2, 10., at(1320))), (Some(0.), Some(0.), Some(1.)));
        }
    }
}

/// The recessed box a field sits in.
pub fn well(focused: bool) -> gpui::Div {
    div().bg(theme::WELL).border_1().border_color(if focused { theme::FRAME_HI } else { theme::WELL_LINE })
        .rounded(px(2.)).shadow(theme::well_shadow()).num(theme::MD)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Types `new` over `now`'s selection.
    fn put(past: &mut Past, now: &mut Was, new: &str) {
        let r = now.1.clone();
        past.note(now.clone(), r.start, new);
        *now = (format!("{}{new}{}", &now.0[..r.start], &now.0[r.end..]).into(), r.start + new.len()..r.start + new.len());
    }
    #[test]
    fn a_box_undoes_its_own_typing() {
        let (mut past, mut now): (Past, Was) = (Past::default(), ("".into(), 0..0));
        for l in ["a", "b", "é"] { put(&mut past, &mut now, l) }
        put(&mut past, &mut now, " pasted");
        put(&mut past, &mut now, "!");
        let mut go = |past: &mut Past, back| { now = past.turn(now.clone(), back)?; Some(now.0.to_string()) };
        let some = |t: &str| Some(t.to_string());
        assert_eq!([go(&mut past, true), go(&mut past, true), go(&mut past, true), go(&mut past, true)], [some("abé pasted"), some("abé"), some(""), None]);
        assert_eq!([go(&mut past, false), go(&mut past, false)], [some("abé"), some("abé pasted")]);
        // Something new typed, and there is nothing to go forward to.
        put(&mut past, &mut now, "x");
        assert!(past.turn(now.clone(), false).is_none() && past.turn(now, true).is_some_and(|w| w.0 == "abé pasted"));
    }
}
