//! Where things lie on the screen, for a test that clicks them: one line,
//! `overlay where {"areas": [["button undo", [x, y, w, h]], ...], "words": []}`, each
//! time that changes, in the overlay's own real pixels, as the dock's `dock where`. Off, and
//! nothing is measured or kept, unless `on` was called.
use gpui::{Bounds, IntoElement, Pixels, Styled, canvas};
use std::cell::{Cell, RefCell};

type Place = (String, [i32; 4]);
thread_local! {
    static ON: Cell<bool> = const { Cell::new(false) };
    static NOW: RefCell<Vec<Place>> = const { RefCell::new(vec![]) };
    static TOLD: RefCell<String> = const { RefCell::new(String::new()) };
}
pub fn on() { ON.set(true) }
/// What lies over the game by itself, from the game window's corner: `marks where [[x, y, w, h], ...]`.
pub fn marks(all: impl IntoIterator<Item = [i32; 4]>) {
    if ON.get() { println!("marks where {}", serde_json::json!(all.into_iter().collect::<Vec<_>>())) }
}
/// A place known without measuring.
pub fn put(name: &str, b: Bounds<Pixels>, scale: f32) {
    if !ON.get() { return }
    let px = |v: Pixels| (f32::from(v) * scale).round() as i32;
    NOW.with_borrow_mut(|n| n.push((name.into(), [px(b.origin.x), px(b.origin.y), px(b.size.width), px(b.size.height)])));
}
/// As a child of what is to be found; that has to be `relative` or a button of `widgets`.
pub fn spot(name: &'static str) -> Option<impl IntoElement> {
    ON.get().then(|| canvas(move |b, w, _| put(name, b, w.scale_factor()), |_, _, _, _| ()).absolute().top_0().left_0().size_full())
}
/// The last child of a window's root: says what the others put.
pub fn told() -> Option<impl IntoElement> {
    ON.get().then(|| canvas(|_, _, _| (), |_, _, _, _| if let Some(line) = news() { println!("overlay where {line}") }).absolute().size_0())
}
fn news() -> Option<String> {
    let areas = NOW.take();
    let line = serde_json::json!({ "areas": areas, "words": [] }).to_string();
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
        assert_eq!(NOW.take(), vec![], "off");
        on();
        put("button undo", b, 1.5);
        assert_eq!(news().unwrap(), r#"{"areas":[["button undo",[15,30,45,18]]],"words":[]}"#);
        put("button undo", b, 1.5);
        assert_eq!(news(), None);
        assert_eq!(news().unwrap(), r#"{"areas":[],"words":[]}"#);
    }
}
