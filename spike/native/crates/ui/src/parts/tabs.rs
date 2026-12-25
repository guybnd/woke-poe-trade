//! A window's tabs, as today's WTabs: words on a thin rule, the open one lit,
//! with a short bar under it that glides to the next.
use super::On;
use super::bits::keys;
use super::item::{Named, tipped};
use super::look::*;
use super::reach::ByKey;
use crate::art::Set;
use crate::places::{Placed as _, word};
use crate::widgets::tip;
use gpui::{App, Bounds, Pixels, Point, Rgba, SharedString, Stateful, Window, canvas, div, fill, linear_color_stop, linear_gradient, point, prelude::*, px, size};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

const GLIDE: Duration = Duration::from_millis(120);

pub struct Tab<T> { pub value: T, words: SharedString, sign: Option<char>, count: Option<SharedString>, title: Option<SharedString>, keys: Option<SharedString>, quiet: bool, item: Option<Named> }
pub fn tab<T>(value: T, words: impl Into<SharedString>) -> Tab<T> { Tab { value, words: words.into(), sign: None, count: None, title: None, keys: None, quiet: false, item: None } }
impl<T> Tab<T> {
    pub fn sign(mut self, sign: char) -> Self { self.sign = Some(sign); self }
    /// A figure after its words.
    pub fn count(mut self, n: impl ToString) -> Self { self.count = Some(n.to_string().into()); self }
    /// The key that opens it, as key caps after its words.
    pub fn keys(mut self, k: Option<impl Into<SharedString>>) -> Self { self.keys = k.map(Into::into); self }
    /// It's about this one item: its tooltip.
    pub fn item(mut self, of: Named) -> Self { self.item = Some(of); self }
    pub fn title(mut self, t: impl Into<SharedString>) -> Self { self.title = Some(t.into()); self }
    /// One that is only kept for what is old: dimmed until it's picked, behind a line. Put them last.
    pub fn quiet(mut self) -> Self { self.quiet = true; self }
}

/// Bronze and gold, or cold steel with PoE 2's art.
struct Ink { text: Rgba, lit: Rgba, edge: Rgba, glow: Rgba, rule: Rgba }
fn ink(art: Set) -> Ink {
    if art == Set::Poe2 { Ink { text: c(0x8fa3a4), lit: c(0xd8f0ef), edge: c(0x7fa3a4), glow: ca(0x78d2d2, 0.3), rule: c(0x2a3536) } }
    else { Ink { text: c(0xa38d6d), lit: c(0xffe2a0), edge: c(0xb08a4e), glow: ca(0xffbe5a, 0.35), rule: c(0x4a3a22) } }
}

/// Where the bar is, from the row's corner, and where it goes.
#[derive(Clone, Copy, PartialEq)]
struct Bar { x: f32, y: f32, w: f32 }
impl Bar {
    fn of(tab: Bounds<Pixels>, row: Point<Pixels>) -> Bar {
        let at = tab.origin - row;
        Bar { x: f32::from(at.x) - 6., y: f32::from(at.y + tab.size.height) - 1., w: f32::from(tab.size.width) + 12. }
    }
}
#[derive(Default)]
struct Glide { to: Option<Bar>, from: Option<(Bar, Instant)> }
impl Glide {
    /// Where it is now, and whether it's still on its way. The first time it's just there.
    fn at(&mut self, to: Bar, tab_changed: bool, now: Instant) -> (Bar, bool) {
        if self.to != Some(to) {
            // The same tab at another place: the window was sized, or its words changed.
            self.from = if tab_changed && let Some(was) = self.to { Some((self.now(was, now).0, now)) } else { None };
            self.to = Some(to);
        }
        self.now(to, now)
    }
    fn now(&self, to: Bar, now: Instant) -> (Bar, bool) {
        let Some((from, since)) = self.from else { return (to, false) };
        let t = now.duration_since(since).as_secs_f32() / GLIDE.as_secs_f32();
        if t >= 1. { return (to, false) }
        let eased = 1. - (1. - t).powi(3);
        let mix = |a: f32, b: f32| a + (b - a) * eased;
        (Bar { x: mix(from.x, to.x), y: mix(from.y, to.y), w: mix(from.w, to.w) }, true)
    }
}

/// The same light under the picked part of a switch, 2 from its sides (controls.css, `.w-seg`).
pub(super) fn lit_foot() -> impl IntoElement {
    let ink = ink(crate::look::worn());
    canvas(|_, _, _| (), move |b, _, w, _| draw_bar(Bar { x: 2., y: f32::from(b.size.height) - 2., w: f32::from(b.size.width) - 4. }, b.origin, &ink, w)).absolute().inset_0()
}
pub(super) fn lit_ink() -> Rgba { ink(crate::look::worn()).lit }

fn draw_bar(b: Bar, row: Point<Pixels>, ink: &Ink, w: &mut Window) {
    let at = |from: f32, to: f32| Bounds { origin: row + point(px(b.x + b.w * from), px(b.y)), size: size(px(b.w * (to - from)), px(2.)) };
    let clear = |c: Rgba| Rgba { a: 0., ..c };
    w.paint_drop_shadows(at(0.15, 0.85), Default::default(), &[shadow(0., 0., 8., 0., ink.glow, false)]);
    for (from, to, a, z) in [(0., 0.2, clear(ink.edge), ink.edge), (0.2, 0.5, ink.edge, ink.lit), (0.5, 0.8, ink.lit, ink.edge), (0.8, 1., ink.edge, clear(ink.edge))] {
        w.paint_quad(fill(at(from, to), linear_gradient(90., linear_color_stop(a, 0.), linear_color_stop(z, 1.))));
    }
}

/// `art`: `look::art(poe2)`. Too many for the width wrap to another row.
pub fn tabs<T: Clone + PartialEq + 'static>(id: impl Into<SharedString>, now: &T, all: Vec<Tab<T>>, art: Set, pick: On<T>, window: &mut Window, cx: &mut App) -> Stateful<gpui::Div> {
    let id: SharedString = id.into();
    let ink = Rc::new(ink(art));
    let lit_at = all.iter().position(|t| t.value == *now);
    let glide = window.use_keyed_state(SharedString::from(format!("{id}-glide")), cx, |_, _| Rc::new((RefCell::new(Glide::default()), Cell::new(None::<usize>)))).read(cx).clone();
    let place = Rc::new(Cell::new(None::<Bounds<Pixels>>));
    let bar = {
        let (place, ink) = (place.clone(), ink.clone());
        canvas(|_, _, _| (), move |row, _, w, _| {
            let Some(tab) = place.get() else { return };
            let changed = glide.1.replace(lit_at).is_some_and(|was| Some(was) != lit_at);
            let (b, moving) = glide.0.borrow_mut().at(Bar::of(tab, row.origin), changed, Instant::now());
            draw_bar(b, row.origin, &ink, w);
            if moving { w.request_animation_frame() }
        }).absolute().top_0().left_0().size_full()
    };
    let first_quiet = all.iter().position(|t| t.quiet).filter(|i| *i > 0);
    div().placed(id).relative().flex().flex_none().flex_wrap().items_end().gap_x(px(22.)).gap_y(px(4.)).px(px(8.)).border_b_1().border_color(ink.rule)
        .children(all.into_iter().enumerate().map(|(i, t)| {
            let (lit, pick, value, mark) = (lit_at == Some(i), pick.clone(), t.value, place.clone());
            let hi = ink.lit;
            div().placed(SharedString::from(format!("tab-{}", t.words))).relative().flex().flex_none().items_baseline().whitespace_nowrap().px(px(2.)).pt(px(4.)).pb(px(7.)).label(MD).spaced(0.05).cursor_pointer().reach()
                .text_color(if lit { hi } else if t.quiet { FAINT } else { ink.text }).hover(move |s| s.text_color(hi))
                .when(first_quiet == Some(i), |d| d.child(div().absolute().left(px(-12.)).top(px(6.)).bottom(px(6.)).w(px(1.)).bg(LINE_STRONG)))
                .when(lit, |d| d.child(canvas(move |b, _, _| mark.set(Some(b)), |_, _, _, _| ()).absolute().top_0().left_0().size_full()))
                .children(t.sign.map(|s| icon(s, XS).mr(px(6.)).opacity(0.8))).children(word(|| t.words.clone())).child(t.words)
                .children(t.count.map(|n| div().ml(px(5.)).text_size(XS).opacity(0.75).child(n)))
                .children(t.keys.map(|k| div().ml(px(7.)).child(keys(&k))))
                .when_some(t.title, |d, t| d.tooltip(tip(t))).when_some(t.item, tipped)
                .on_click(move |_, w, cx| if !lit { pick(value.clone(), w, cx) })
        }))
        .child(bar)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_bar_glides_to_another_tab_and_only_then() {
        let (a, b) = (Bar { x: 0., y: 20., w: 50. }, Bar { x: 100., y: 20., w: 80. });
        let (mut g, t) = (Glide::default(), Instant::now());
        assert!(g.at(a, false, t) == (a, false));
        // Its words grew: it's there at once.
        let wider = Bar { w: 60., ..a };
        assert!(g.at(wider, false, t) == (wider, false));
        let (at, moving) = g.at(b, true, t);
        assert!(at == wider && moving);
        let (half, moving) = g.at(b, false, t + GLIDE / 2);
        assert!(moving && half.x > 50. && half.x < 100. && half.w > 60.);
        // Back in the middle of it: from where it is.
        let (from, _) = g.at(wider, true, t + GLIDE / 2);
        assert!((from.x - half.x).abs() < 0.01);
        assert!(g.at(wider, false, t + GLIDE * 2) == (wider, false));
    }
}
