//! A table: heads that sort, thousands of rows of which only those in sight
//! are made, each as tall as you say, the arrow keys, and a bar to drag.
//!
//! Your window keeps one [`Table`] and its [`Sort`]; the rows stay yours. Sort
//! and filter them when they change, not in `render`.
use super::look::*;
use super::reach::{ByKey, typing};
use super::On;
use crate::places::Placed as _;
use crate::widgets::tip;
use gpui::{AnyElement, App, Bounds, Div, KeyDownEvent, MouseButton, Pixels, ScrollHandle, SharedString, Stateful, Window, canvas, div, point, prelude::*, px, size};
use std::cell::{Cell, RefCell};
use std::cmp::Ordering;
use std::rc::Rc;

/// What the rows are sorted by: a column's id, and which end is on top.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sort { pub by: &'static str, pub down: bool }
impl Sort {
    /// After a click on that column's head: it turns round, or sorts by it.
    pub fn click(self, col: &Col) -> Sort { if self.by == col.id { Sort { down: !self.down, ..self } } else { Sort { by: col.id, down: col.down } } }
    /// Two rows by one value of theirs. A row without one goes last either way.
    pub fn order<T: PartialOrd>(self, a: Option<T>, b: Option<T>) -> Ordering {
        match (a, b) {
            (Some(a), Some(b)) => { let o = a.partial_cmp(&b).unwrap_or(Ordering::Equal); if self.down { o.reverse() } else { o } }
            (a, b) => b.is_some().cmp(&a.is_some()),
        }
    }
}

#[derive(Clone, Copy)]
enum Wide { Px(f32), Part(f32) }
/// One column. As it comes it takes the room that is left; numbers get a width.
#[derive(Clone)]
pub struct Col { id: &'static str, label: SharedString, wide: Wide, right: bool, down: bool, sorts: bool, title: Option<SharedString>, beside: Option<Rc<dyn Fn() -> AnyElement>> }
impl Col {
    pub fn new(id: &'static str, label: impl Into<SharedString>) -> Col { Col { id, label: label.into(), wide: Wide::Part(1.), right: false, down: true, sorts: true, title: None, beside: None } }
    /// So wide, at the usual text size.
    pub fn wide(mut self, px: f32) -> Col { self.wide = Wide::Px(px); self }
    /// This many parts of the room that is left.
    pub fn part(mut self, n: f32) -> Col { self.wide = Wide::Part(n); self }
    /// Against its right edge, as numbers stand.
    pub fn right(mut self) -> Col { self.right = true; self }
    /// The first click puts the smallest on top: names.
    pub fn up_first(mut self) -> Col { self.down = false; self }
    /// Its head is only a word.
    pub fn plain(mut self) -> Col { self.sorts = false; self }
    pub fn title(mut self, t: impl Into<SharedString>) -> Col { self.title = Some(t.into()); self }
    /// Something after the word: the coin that swaps chaos and divines.
    pub fn beside(mut self, make: impl Fn() -> AnyElement + 'static) -> Col { self.beside = Some(Rc::new(make)); self }
    fn cell(&self) -> Div {
        div().flex().items_center().min_w_0().when(self.right, |d| d.justify_end())
            .map(|d| match self.wide { Wide::Px(w) => d.flex_none().w(crate::look::wide(w)), Wide::Part(n) => d.flex_grow(n).flex_shrink(1.).flex_basis(px(0.)) })
    }
}
/// The heads over the rows. It keeps its place while they scroll.
pub fn heads(cols: &[Col], sort: Sort, set: On<Sort>) -> Div {
    div().flex().flex_none().items_center().gap(px(8.)).min_h(crate::look::tall(24.)).px(px(12.)).border_b_1().border_color(ROW_FADE).label(MD).spaced(0.04).text_color(GOLD)
        .children(cols.iter().map(|c| {
            let lit = c.sorts && sort.by == c.id;
            let arrow = || lit.then(|| icon(if sort.down { '\u{f0d7}' } else { '\u{f0d8}' }, px(11.)));
            let word = div().placed(SharedString::from(format!("sort-{}", c.id))).flex().min_w_0().items_center().gap(px(3.)).whitespace_nowrap().when(lit, |d| d.text_color(ACCENT))
                .children(arrow().filter(|_| c.right)).child(c.label.clone()).children(arrow().filter(|_| !c.right))
                .when_some(c.title.clone(), |d, t| d.tooltip(tip(t)))
                .when(c.sorts, |d| {
                    let (set, next) = (set.clone(), sort.click(c));
                    d.cursor_pointer().reach().when(!lit, |d| d.hover(|s| s.text_color(FG))).on_click(move |_, w, cx| set(next, w, cx))
                });
            c.cell().gap(px(4.)).child(word).children(c.beside.as_ref().map(|b| b()))
        }))
}

/// A row with one line, and one with a small line under its name.
pub fn one_line() -> Pixels { crate::look::row_height() }
pub fn two_lines() -> Pixels { one_line().max(crate::look::tall(33.)) }

type Make = Rc<dyn Fn(&Line, &mut Window, &mut App) -> AnyElement>;
/// The rows as they are for this draw.
#[derive(Clone)]
pub struct Rows { count: usize, make: Make, tall: Option<Rc<dyn Fn(usize) -> Pixels>>, skip: Option<Rc<dyn Fn(usize) -> bool>>, open: Option<On<usize>>, key: Option<Rc<dyn Fn(usize) -> SharedString>> }
impl Rows {
    /// `make` draws row `line.i`: mostly `line.cells([..])`, with the row's
    /// tooltip and menu put on what that gives.
    pub fn new(count: usize, make: impl Fn(&Line, &mut Window, &mut App) -> AnyElement + 'static) -> Rows { Rows { count, make: Rc::new(make), tall: None, skip: None, open: None, key: None } }
    /// How tall each is: `one_line()` unless you say. Rows are drawn exactly so tall.
    pub fn tall(mut self, f: impl Fn(usize) -> Pixels + 'static) -> Rows { self.tall = Some(Rc::new(f)); self }
    /// Which the arrow keys pass over: day heads, notes.
    pub fn skip(mut self, f: impl Fn(usize) -> bool + 'static) -> Rows { self.skip = Some(Rc::new(f)); self }
    /// A click on a row, and Enter on the picked one. A button in a row stops its own click (`cx.stop_propagation()`).
    pub fn open(mut self, f: On<usize>) -> Rows { self.open = Some(f); self }
    /// What a row is, whatever line it's on: what was picked stays picked when the list comes in another order.
    pub fn key(mut self, f: impl Fn(usize) -> SharedString + 'static) -> Rows { self.key = Some(Rc::new(f)); self }
    fn skips(&self, i: usize) -> bool { self.skip.as_ref().is_some_and(|f| f(i)) }
    /// Where each starts, and where the last ends.
    fn tops(&self) -> Vec<Pixels> {
        let (one, mut y) = (one_line(), px(0.));
        std::iter::once(px(0.)).chain((0..self.count).map(|i| { y += self.tall.as_ref().map_or(one, |f| f(i)); y })).collect()
    }
}
/// The row being made.
pub struct Line { pub i: usize, pub picked: bool, cols: Rc<[Col]>, table: Table, open: Option<On<usize>> }
impl Line {
    /// The row, with one cell for each column.
    pub fn cells(&self, cells: impl IntoIterator<Item = AnyElement>) -> Stateful<Div> { self.row().children(self.cols.iter().zip(cells).map(|(c, cell)| c.cell().h_full().when(c.right, |d| d.digits()).child(cell))) }
    /// The row without cells, for one that isn't cut in columns.
    pub fn row(&self) -> Stateful<Div> {
        let (i, table, open) = (self.i, self.table.clone(), self.open.clone());
        div().placed(("row", i)).relative().flex().items_center().size_full().gap(px(8.)).px(px(12.)).border_b_1().border_color(ROW_FADE).body(MD).text_color(FG)
            .hover(|s| s.bg(ACCENT_SOFT)).when(self.picked, |d| d.bg(ACCENT_SOFT).child(div().absolute().left_0().top_0().bottom_0().w(px(2.)).bg(ACCENT)))
            // The arrows go on from here.
            .on_mouse_down(MouseButton::Left, move |_, w, _| if table.picked.replace(Some(i)) != Some(i) { w.refresh() })
            .when_some(open, |d, open| d.cursor(crate::cursors::ROW).on_click(move |_, w, cx| open(i, w, cx)))
    }
}

/// What a table keeps between draws. Copies are the same table.
#[derive(Clone, Default)]
pub struct Table { scroll: ScrollHandle, picked: Rc<Cell<Option<usize>>>, last: Rc<RefCell<Option<Rows>>> }
impl Table {
    pub fn new() -> Table { Table::default() }
    /// Back to the top with nothing picked: another list, another sort.
    pub fn top(&self) { self.picked.set(None); self.scroll.set_offset(point(px(0.), px(0.))) }
    pub fn picked(&self) -> Option<usize> { self.picked.get() }
    /// What was picked, by its `Rows::key`: for a key press that comes before a newer list is drawn.
    pub fn picked_key(&self) -> Option<SharedString> { let (i, last) = (self.picked.get()?, self.last.borrow()); let rows = last.as_ref().filter(|r| i < r.count)?; Some(rows.key.as_ref()?(i)) }
    /// Where what was picked is among the rows that come.
    fn follow(&self, rows: &Rows) {
        let Some(i) = self.picked.get() else { return };
        let now = match (self.picked_key(), &rows.key) {
            (Some(was), Some(key)) => if i < rows.count && key(i) == was { Some(i) } else { (0..rows.count).find(|n| key(*n) == was) },
            // Fewer or more of them: what was picked is another row now.
            _ => Some(i).filter(|_| self.last.borrow().as_ref().is_none_or(|l| l.count == rows.count)),
        };
        self.picked.set(now);
    }
    /// Where a row is on the window, for a menu that a key opens.
    pub fn place(&self, i: usize) -> Option<Bounds<Pixels>> {
        let (b, tops) = (self.scroll.bounds(), self.last.borrow().as_ref()?.tops());
        Some(Bounds::new(point(b.left(), b.top() + self.scroll.offset().y + *tops.get(i)?), size(b.size.width, *tops.get(i + 1)? - tops[i])))
    }
    /// `heads` for these rows: they stay over their columns beside a scroll bar too.
    pub fn heads(&self, cols: &[Col], sort: Sort, set: On<Sort>) -> Div {
        // A bar takes its room from the rows and not from what is over them.
        heads(cols, sort, set).pr(px(12.) + self.scroll.bar_room())
    }
    /// The rows, filling the room that is left. `cols` as given to `heads`.
    pub fn rows(&self, id: &'static str, cols: &[Col], rows: Rows, _: &mut Window, _: &mut App) -> Div {
        self.follow(&rows);
        *self.last.borrow_mut() = Some(rows.clone());
        let (cols, table, tops): (Rc<[Col]>, _, _) = (cols.into(), self.clone(), rows.tops());
        let all = tops[rows.count];
        let inside = canvas(move |b, window: &mut Window, cx: &mut App| {
            let seen = window.content_mask().bounds;
            // A row more at each end, for a quick turn of the wheel.
            let near = one_line();
            let first = tops.partition_point(|y| b.top() + *y + near < seen.top()).saturating_sub(1);
            let mut made = vec![];
            for i in first..rows.count {
                let top = b.top() + tops[i];
                if top - near > seen.bottom() { break }
                let line = Line { i, picked: table.picked.get() == Some(i), cols: cols.clone(), table: table.clone(), open: rows.open.clone() };
                let tall = tops[i + 1] - tops[i];
                let mut row = div().w(b.size.width).h(tall).overflow_hidden().child((rows.make)(&line, window, cx)).into_any_element();
                row.prepaint_as_root(point(b.left(), top), size(b.size.width.into(), tall.into()), window, cx);
                made.push(row);
            }
            made
        }, |_, made, window, cx| for mut row in made { row.paint(window, cx) }).flex_none().w_full().h(all);
        div().relative().flex().flex_col().flex_1().min_h_0()
            .child(div().placed(id).flex().flex_col().flex_1().min_h_0().overflow_y_scroll().track_scroll(&self.scroll).child(inside))
    }
    /// The keys every table has, for your `Body::key`: the arrows pick a row,
    /// Enter opens it. True when it was one of them.
    pub fn key(&self, e: &KeyDownEvent, w: &mut Window, cx: &mut App) -> bool {
        let m = e.keystroke.modifiers;
        if m.control || m.alt || m.platform || m.shift { return false }
        let Some(rows) = self.last.borrow().clone() else { return false };
        let now = self.picked.get().filter(|i| *i < rows.count);
        let next = match e.keystroke.key.as_str() {
            // Down out of the search box is always to the first.
            "down" => { let from = now.filter(|_| !typing(w)).map_or(0, |i| i + 1); (from..rows.count).find(|i| !rows.skips(*i)) }
            "up" => match now { Some(i) => (0..i).rev().find(|i| !rows.skips(*i)), None => (0..rows.count).find(|i| !rows.skips(*i)) },
            "enter" => {
                let (Some(i), Some(open)) = (now, rows.open) else { return false };
                // Your window is hearing this key: it can't be changed until it has.
                w.defer(cx, move |w, cx| open(i, w, cx));
                return true
            }
            _ => return false,
        };
        let Some(i) = next.or(now) else { return false };
        self.picked.set(Some(i));
        self.reveal(&rows, i);
        w.refresh();
        true
    }
    /// Scrolls no further than it has to.
    pub fn show(&self, i: usize) { if let Some(rows) = self.last.borrow().clone().filter(|r| i < r.count) { self.reveal(&rows, i) } }
    fn reveal(&self, rows: &Rows, i: usize) {
        let (tops, high, at) = (rows.tops(), self.scroll.bounds().size.height, -self.scroll.offset().y);
        // The first row brings what is over it: the head of its day.
        let (top, end) = (if (0..i).all(|i| rows.skips(i)) { px(0.) } else { tops[i] }, tops[i + 1]);
        let to = if top < at { top } else if end > at + high { end - high } else { return };
        self.scroll.set_offset(point(px(0.), -to.max(px(0.))));
    }
}
/// Shift with the left or right arrow: the time window before (-1) or after (1).
pub fn time_key(e: &KeyDownEvent, w: &Window) -> Option<isize> {
    let m = e.keystroke.modifiers;
    if !m.shift || m.control || m.alt || m.platform || typing(w) { return None }
    match e.keystroke.key.as_str() { "left" => Some(-1), "right" => Some(1), _ => None }
}
/// The one that many on, or none past an end: it doesn't go round.
pub fn stepped<T: Copy + PartialEq>(now: T, all: &[T], by: isize) -> Option<T> { all.get(all.iter().position(|x| *x == now)?.checked_add_signed(by)?).copied() }
/// The line that says which keys work.
pub fn key_line(time: bool) -> Div {
    let key = |k: &str| super::bits::keys(k);
    div().flex().flex_shrink(1.).min_w_0().overflow_hidden().items_center().gap(px(4.)).px(px(12.)).py(px(2.)).body(XS).text_color(FAINT).whitespace_nowrap()
        .child(key("/")).child("search ·").child(key("Up + Down")).child("move").when(time, |d| d.child("·").child(key("Shift")).child("+").child(key("Left + Right")).child("time window"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sorts_as_it_is_clicked() {
        let (name, value) = (Col::new("name", "Name").up_first(), Col::new("value", "Value"));
        let s = Sort { by: "value", down: true };
        assert_eq!([s.click(&name), s.click(&value), s.click(&name).click(&value)], [Sort { by: "name", down: false }, Sort { by: "value", down: false }, s]);
        let mut all = [Some(2.), None, Some(3.), Some(1.)];
        all.sort_by(|a, b| s.order(*a, *b));
        assert_eq!(all, [Some(3.), Some(2.), Some(1.), None]);
        all.sort_by(|a, b| s.click(&value).order(*a, *b));
        assert_eq!(all, [Some(1.), Some(2.), Some(3.), None]);
    }
    #[test]
    fn the_time_window_stops_at_its_ends() {
        assert_eq!([stepped(3, &[3, 24, 7], 1), stepped(3, &[3, 24, 7], -1), stepped(7, &[3, 24, 7], 1), stepped(9, &[3], 1)], [Some(24), None, None, None]);
    }
}
