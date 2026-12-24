//! Where things lie on the screen, for a test that clicks them: one line,
//! `overlay where {"areas": [["button undo", [x, y, w, h]], ...], "words": [["Search", ...]]}`, each
//! time that changes, in the overlay's own real pixels, as the dock's `dock where`. Off, and
//! nothing is measured or kept, unless `on` was called.
use gpui::{Bounds, Canvas, ElementId, InteractiveElement, ParentElement, Pixels, Stateful, Styled, Window, canvas};
use std::cell::{Cell, RefCell};

pub type Place = (String, [i32; 4]);
thread_local! {
    static ON: Cell<bool> = const { Cell::new(false) };
    static NOW: RefCell<[Vec<Place>; 2]> = const { RefCell::new([vec![], vec![]]) };
    static TOLD: RefCell<String> = const { RefCell::new(String::new()) };
}
pub fn on() { ON.set(true) }
pub fn is_on() -> bool { ON.get() }
/// What lies over the game by itself, from the game window's corner: `marks where [[x, y, w, h], ...]`.
pub fn marks(all: impl IntoIterator<Item = [i32; 4]>) {
    if ON.get() { println!("marks where {}", serde_json::json!(all.into_iter().collect::<Vec<_>>())) }
}
/// A line for a test to read, made only in one.
pub fn say(line: impl FnOnce() -> String) { if ON.get() { println!("{}", line()) } }
fn note(kind: usize, name: String, b: Bounds<Pixels>, scale: f32) {
    let px = |v: Pixels| (f32::from(v) * scale).round() as i32;
    NOW.with_borrow_mut(|n| n[kind].push((name, [px(b.origin.x), px(b.origin.y), px(b.size.width), px(b.size.height)])));
}
/// A place known without measuring.
pub fn put(name: &str, b: Bounds<Pixels>, scale: f32) { if ON.get() { note(0, name.into(), b, scale) } }
fn seen<S: Into<String>>(kind: usize, name: impl FnOnce() -> S) -> Option<Canvas<()>> {
    ON.get().then(|| {
        let name = name().into();
        canvas(move |b, w, _| {
            // Scrolled away or cut off, it's where it can be clicked, or nowhere.
            let b = b.intersect(&w.content_mask().bounds);
            if f32::from(b.size.width) >= 1. && f32::from(b.size.height) >= 1. { note(kind, name, b, w.scale_factor()) }
        }, |_, _, _, _| ()).absolute().top_0().left_0().size_full()
    })
}
/// A line of a text drawn by hand, at `b`.
pub fn line(text: &str, b: Bounds<Pixels>, w: &Window) {
    if !ON.get() { return }
    let b = b.intersect(&w.content_mask().bounds);
    if f32::from(b.size.width) >= 1. && f32::from(b.size.height) >= 1. { note(1, text.into(), b, w.scale_factor()) }
}
/// As a child of what is to be found. The name is only made in a test.
pub fn spot<S: Into<String>>(name: impl FnOnce() -> S) -> Option<Canvas<()>> { seen(0, name) }
/// The same for words on the screen, which go by what they say.
pub fn word<S: Into<String>>(text: impl FnOnce() -> S) -> Option<Canvas<()>> { seen(1, text) }
/// `placed` is `id`, and in a test its place is told under that id: ("row", 3) is "row-3".
/// Its place is a child, so a list that scrolls to an item by number keeps `id`.
pub trait Placed: InteractiveElement + ParentElement {
    fn placed(self, id: impl Into<ElementId>) -> Stateful<Self> {
        let id = id.into();
        let place = spot(|| id.to_string());
        self.id(id).children(place)
    }
}
impl<E: InteractiveElement + ParentElement> Placed for E {}
/// The last child of a window's root: says what the others put.
pub fn told() -> Option<Canvas<()>> {
    ON.get().then(|| canvas(|_, _, _| (), |_, _, _, _| if let Some(line) = news() { println!("overlay where {line}") }).absolute().size_0())
}
/// Areas and words put since the last time: for a test in the same process.
pub fn taken() -> [Vec<Place>; 2] { NOW.take() }
fn news() -> Option<String> {
    let [areas, words] = NOW.take();
    let line = serde_json::json!({ "areas": areas, "words": words }).to_string();
    TOLD.with_borrow_mut(|t| (*t != line).then(|| { *t = line.clone(); line }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{point, px, size};
    #[test]
    fn says_a_place_once_and_that_it_went() {
        let b = Bounds { origin: point(px(10.), px(20.)), size: size(px(30.), px(12.)) };
        put("button undo", b, 1.5);
        say(|| panic!("no line is made"));
        assert!(NOW.take()[0].is_empty() && spot(|| -> String { panic!("no name is made") }).is_none(), "off");
        on();
        assert!(spot(|| "a").is_some() && word(|| "a").is_some());
        put("button undo", b, 1.5);
        assert_eq!(news().unwrap(), r#"{"areas":[["button undo",[15,30,45,18]]],"words":[]}"#);
        put("button undo", b, 1.5);
        assert_eq!(news(), None);
        assert_eq!(news().unwrap(), r#"{"areas":[],"words":[]}"#);
    }
}
