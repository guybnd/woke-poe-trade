//! A big Stacked decks hit: the page finds it in the game's log and sounds it,
//! here it is shown for a moment. With the overlay open it can be dragged.
use crate::look::*;
use crate::{Over, OverEvent, Sources};
use gpui::{Animation, AnimationExt as _, AnyElement, Bounds, Context, CursorStyle, DispatchPhase, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, Task, canvas, div, ease_in_out, prelude::*, px, relative};
use serde_json::{Value, json};
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;
use woke_ui::theme::*;
use woke_ui::widgets::picture_or;

const KIND: &str = "woke-stacked-decks";
/// It fades in, stays and fades out: six seconds in all.
const COMES: Duration = Duration::from_millis(360);
const STAYS: Duration = Duration::from_millis(4440);
const GOES: Duration = Duration::from_millis(1200);

struct Hit { name: String, art: Option<String>, deck: i64, worth: String, result: String, sample: bool }
#[derive(Default, PartialEq, Clone, Copy)]
enum Step { #[default] Comes, Goes }
#[derive(Default)]
pub(crate) struct Popup {
    hit: Option<Hit>,
    step: Step,
    /// Which hit it is, so the next one fades in anew.
    count: usize,
    ending: Option<Task<()>>,
    /// Where it is, and where on the screen, as last drawn.
    seen: Rc<Cell<(Bounds<Pixels>, Bounds<Pixels>)>>,
    /// Where in it the mouse holds it: from its top's middle.
    held: Option<Point<Pixels>>,
}

impl Popup {
    pub fn any(&self) -> bool { self.hit.is_some() }
    pub fn clear(&mut self) { (self.hit, self.ending, self.held) = (None, None, None) }
    pub fn let_go(&mut self) { self.held = None }
    /// The page's `deck-hit`; null: it goes.
    pub fn hit(&mut self, h: &Value, cx: &mut Context<Over>) {
        self.clear();
        let Some(name) = h["name"].as_str() else { return };
        let text = |k: &str| h[k].as_str().unwrap_or("—").to_owned();
        let sample = h["sample"] == true;
        self.hit = Some(Hit { name: name.into(), art: h["art"].as_str().map(Into::into), deck: h["deck"].as_i64().unwrap_or(0), worth: text("chaosText"), result: text("resultText"), sample });
        self.step = Step::Comes;
        self.count += 1;
        if sample { return }
        self.ending = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(COMES + STAYS).await;
            let _ = this.update(cx, |o, cx| { o.popup.step = Step::Goes; o.changed(cx) });
            cx.background_executor().timer(GOES).await;
            let _ = this.update(cx, |o, cx| { o.popup.clear(); o.changed(cx) });
        }));
    }
    fn dragged(&mut self, to: Point<Pixels>, s: &Sources) {
        let (Some(held), (it, all)) = (self.held, self.seen.get()) else { return };
        let mut set = s.settings.borrow_mut();
        let Some(w) = set.widget_mut(KIND) else { return };
        let (x, y) = spot(to - held, it, all);
        w["hitPos"] = json!({ "x": x, "y": y });
    }

    pub fn draw(&self, s: &Sources, places: &Places, tips: Tips, cx: &mut Context<Over>) -> Option<AnyElement> {
        let h = self.hit.as_ref()?;
        let set = s.settings.borrow();
        let at = &set.widget(KIND)["hitPos"];
        let (x, y) = at["x"].as_f64().zip(at["y"].as_f64()).map_or((0.5, 0.24), |(x, y)| (x as f32, y as f32));
        let seen = self.seen.clone();
        let art = h.art.clone().or_else(|| (s.icon)(&h.name).map(|i| i.to_string()));
        let none = || icon('\u{f24d}', px(18.)).size(px(24.)).flex().items_center().justify_center().text_color(DIM).into_any_element();
        let moves = |d, id: &'static str| tips.words(d, id, "Big-hit popup: drag it to move it");
        let body = div().id("big-hit").relative().flex().items_center().gap(px(10.)).min_w(px(288.)).max_w(px(448.)).px(px(14.)).py(px(10.))
            .bg(PANEL).border_1().border_color(ACCENT).rounded(px(2.)).shadow(vec![shadow(0., 10., 30., 0., ca(0, 0.55), false), shadow(0., 0., 18., 0., faded(ACCENT, 0.4), false)])
            .body(MD).line_height(MD * LINE_HEIGHT).text_color(FG)
            .child(moves(div().flex_none().child(match art { Some(a) => picture_or(&a, 24., none), None => none() }), "art"))
            .child(div().flex_1().min_w_0().flex().flex_col()
                .child(tips.item(div().label(LG).line_height(LG * LINE_HEIGHT).text_color(ACCENT).truncate().child(h.name.clone()), "card", &h.name))
                .child(moves(div().text_size(px(12.)).line_height(px(16.)).text_color(DIM).child(format!("Deck {} · session {}", h.deck, h.result)), "deck")))
            .child(moves(div().flex_none().num(LG).semibold().text_color(UP).child(h.worth.clone()), "worth"))
            .child(canvas(move |b, _, _| seen.set((b, seen.get().1)), |_, _, _, _| ()).absolute().inset_0())
            .child(places.note())
            .when(tips.open, |d| d.occlude().cursor(CursorStyle::OpenHand).on_mouse_down(MouseButton::Left, cx.listener(|o: &mut Over, e: &MouseDownEvent, _, cx| {
                let it = o.popup.seen.get().0;
                o.popup.held = Some(gpui::point(e.position.x - it.center().x, e.position.y - it.top()));
                cx.stop_propagation();
                cx.notify();
            })));
        let body = if h.sample { body.into_any_element() } else {
            let (time, step) = match self.step { Step::Comes => (COMES, 0), Step::Goes => (GOES, 1) };
            body.with_animation(("big-hit", self.count * 2 + step), Animation::new(time).with_easing(ease_in_out), move |d, t| if step == 0 { d.opacity(t).top(px(-8. * (1. - t))) } else { d.opacity(1. - t) }).into_any_element()
        };
        let all = self.seen.clone();
        // As wide as the screen around its middle, so it's centred on its spot.
        Some(div().absolute().inset_0()
            .child(canvas(move |b, _, _| all.set((all.get().0, b)), |_, _, _, _| ()).absolute().inset_0())
            .child(div().absolute().top(relative(y)).left(relative(x - 1.)).w(relative(2.)).flex().justify_center().child(body))
            .children(self.held.map(|_| self.follow(cx)))
            .into_any_element())
    }
    /// The mouse, wherever it goes while the popup is held.
    fn follow(&self, cx: &mut Context<Over>) -> impl IntoElement + use<> {
        let me = cx.entity().downgrade();
        canvas(|_, _, _| (), move |_, _, w, _| {
            let up = me.clone();
            w.on_mouse_event(move |e: &MouseMoveEvent, phase, _, cx| if phase == DispatchPhase::Capture {
                let _ = me.update(cx, |o, cx| { let Over { popup, from, .. } = o; popup.dragged(e.position, from); cx.notify() });
            });
            w.on_mouse_event(move |e: &MouseUpEvent, phase, _, cx| if phase == DispatchPhase::Capture && e.button == MouseButton::Left {
                let _ = up.update(cx, |o, cx| { o.popup.held = None; cx.emit(OverEvent::Settings); cx.notify() });
            });
        })
    }
}
/// Its top's middle as a share of the screen, kept far enough in that no edge leaves it.
fn spot(to: Point<Pixels>, it: Bounds<Pixels>, all: Bounds<Pixels>) -> (f32, f32) {
    let half = (it.size.width / 2. / all.size.width).min(0.5);
    let x = (to.x - all.left()) / all.size.width;
    let y = (to.y - all.top()) / all.size.height;
    (x.min(1. - half).max(half), y.min(1. - it.size.height / all.size.height).max(0.))
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{point, size};
    #[test]
    fn it_stays_on_the_screen() {
        let b = |x, y, w, h| Bounds { origin: point(px(x), px(y)), size: size(px(w), px(h)) };
        let (it, all) = (b(100., 100., 300., 50.), b(0., 0., 1000., 500.));
        assert_eq!(spot(point(px(500.), px(100.)), it, all), (0.5, 0.2));
        assert_eq!(spot(point(px(-20.), px(-5.)), it, all), (0.15, 0.));
        assert_eq!(spot(point(px(2000.), px(900.)), it, all), (0.85, 0.9));
    }
}
