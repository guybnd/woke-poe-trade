//! What the app itself has drawn over the game. A grab of the screen has it in
//! it, and a mark lies over the very thing it was read from: read again, that
//! gives less, or something else. So a scan never reads a picture with marks.
//! To see that nothing changed, their places are filled from the last picture
//! without them; to read, they're off the screen for that one grab.
use crate::image::{Image, Rect};
use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};
use woke_base::sync::Anyway;

/// How long a grab waits for the marks to go: a few drawings, then the next look tries again.
const LONGEST: Duration = Duration::from_millis(250);

type Tell = Box<dyn Fn(bool) + Send + Sync>;
#[derive(Default)]
struct State { places: Vec<Rect>, holds: usize }
#[derive(Default)]
pub struct Marks { state: Mutex<State>, changed: Condvar, tell: Mutex<Option<Tell>> }

impl Marks {
    /// Where there are any, from the game window's corner: said by who draws
    /// them, before they show and once they're off the screen.
    pub fn at(&self, places: Vec<Rect>) {
        self.state.lock().anyway().places = places;
        self.changed.notify_all();
    }
    /// `tell`: they're to go for a moment (true), and may be back. From any thread.
    pub fn told(&self, tell: impl Fn(bool) + Send + Sync + 'static) { *self.tell.lock().anyway() = Some(Box::new(tell)) }

    pub fn places(&self) -> Vec<Rect> { self.state.lock().anyway().places.clone() }
    /// Off the screen until dropped. None: they didn't go in time.
    pub fn hide(&self) -> Option<Hidden<'_>> {
        let mut s = self.state.lock().anyway();
        s.holds += 1;
        let (first, until) = (s.holds == 1, Instant::now() + LONGEST);
        drop(s);
        let hidden = Hidden(self);
        if first { self.say(true) }
        let mut s = self.state.lock().anyway();
        while !s.places.is_empty() {
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() { drop(s); return None }
            s = self.changed.wait_timeout(s, left).anyway().0;
        }
        drop(s);
        Some(hidden)
    }
    fn say(&self, hide: bool) { if let Some(t) = &*self.tell.lock().anyway() { t(hide) } }
}
pub struct Hidden<'a>(&'a Marks);
impl Drop for Hidden<'_> {
    fn drop(&mut self) {
        let mut s = self.0.state.lock().anyway();
        s.holds -= 1;
        let last = s.holds == 0;
        drop(s);
        if last { self.0.say(false) }
    }
}

pub fn overlap(a: Rect, b: Rect) -> Option<Rect> {
    let (x, y) = (a.x.max(b.x), a.y.max(b.y));
    let r = Rect { x, y, w: a.right().min(b.right()) - x, h: a.bottom().min(b.bottom()) - y };
    (r.w > 0 && r.h > 0).then_some(r)
}

/// A picture without marks, and its place in the window.
pub struct Clean { pub at: Rect, pub img: Image }
/// Fills the marks' places in a picture of `at` from an earlier one, black
/// where that has nothing.
pub fn fill(img: &mut Image, at: Rect, places: &[Rect], from: Option<&Clean>) {
    for p in places.iter().filter_map(|p| overlap(*p, at)) {
        let to = |r: Rect, by: Rect| Rect { x: r.x - by.x, y: r.y - by.y, ..r };
        img.fill(to(p, at), None);
        if let Some(c) = from && let Some(p) = overlap(p, c.at) { img.fill(to(p, at), Some((&c.img, p.x - c.at.x, p.y - c.at.y))) }
    }
}
