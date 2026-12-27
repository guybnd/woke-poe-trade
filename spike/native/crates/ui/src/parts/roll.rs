//! A figure that rolls to its new value: the old one moves up and fades while
//! the new one comes up from below (vRoll). The first is just there.
use gpui::{AnyElement, App, Div, ElementId, Window, div, prelude::*, px};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

const TAKES: Duration = Duration::from_millis(220);

/// CSS's cubic-bezier(0.2, 0.8, 0.2, 1): quick at first, slow at the end.
fn ease(x: f32) -> f32 {
    let at = |a: f32, b: f32, t: f32| 3. * a * t * (1. - t) * (1. - t) + 3. * b * t * t * (1. - t) + t * t * t;
    let (mut from, mut to) = (0f32, 1f32);
    for _ in 0..14 {
        let half = (from + to) / 2.;
        if at(0.2, 0.2, half) < x { from = half } else { to = half }
    }
    at(0.8, 1., (from + to) / 2.)
}

struct Rolls<T> { now: Option<T>, was: Option<(T, Instant)> }
impl<T: Clone + PartialEq> Rolls<T> {
    /// What to draw over the new one and how far it is, from 0 to 1. None: it's there.
    fn at(&mut self, now: &T, moves: bool, time: Instant) -> Option<(T, f32)> {
        if self.now.as_ref() != Some(now) {
            self.was = self.now.replace(now.clone()).filter(|_| moves).map(|was| (was, time));
        }
        let part = self.was.as_ref().map(|(_, since)| time.duration_since(*since).as_secs_f32() / TAKES.as_secs_f32()).filter(|t| *t < 1. && moves);
        if part.is_none() { self.was = None }
        self.was.as_ref().map(|(was, _)| was.clone()).zip(part)
    }
}

/// `now`: all that `draw` draws from, so also its colour. `high`: a line of it, in pixels.
pub fn roll<T: Clone + PartialEq + 'static>(id: impl Into<ElementId>, now: T, high: f32, draw: impl Fn(&T) -> AnyElement, w: &mut Window, cx: &mut App) -> Div {
    let moves = !cx.reduce_motion();
    let kept = w.use_keyed_state(id.into(), cx, |_, _| Rc::new(RefCell::new(Rolls { now: None, was: None }))).read(cx).clone();
    let going = kept.borrow_mut().at(&now, moves, Instant::now());
    let Some((was, part)) = going else { return div().relative().child(draw(&now)) };
    w.request_animation_frame();
    let t = ease(part);
    let lift = (high * 0.7).round().max(6.);
    div().relative()
        .child(div().relative().top(px(lift * (1. - t))).opacity(t).child(draw(&now)))
        .child(div().absolute().left_0().top(px(-lift * t)).opacity(1. - t).child(draw(&was)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn it_eases_as_css_does() {
        assert!(ease(0.) < 0.001 && ease(1.) > 0.999);
        assert!((ease(0.2) - 0.6).abs() < 0.15 && ease(0.5) > 0.9);
        assert!((0..20).all(|i| ease(i as f32 / 20.) <= ease((i + 1) as f32 / 20.)));
    }
    #[test]
    fn it_rolls_on_a_change_and_not_at_first() {
        let (mut r, t) = (Rolls { now: None, was: None }, Instant::now());
        assert_eq!(r.at(&1, true, t), None);
        assert_eq!(r.at(&1, true, t), None);
        assert_eq!(r.at(&2, true, t), Some((1, 0.)));
        let (was, part) = r.at(&2, true, t + TAKES / 2).unwrap();
        assert!(was == 1 && (part - 0.5).abs() < 0.01);
        // Another on the way: from the one that was on its way in.
        assert_eq!(r.at(&3, true, t + TAKES / 2), Some((2, 0.)));
        assert_eq!(r.at(&3, true, t + TAKES * 2), None);
        assert_eq!(r.at(&4, false, t + TAKES * 2), None, "animations are off");
        assert_eq!(r.at(&4, true, t + TAKES * 2), None);
    }
}
