//! Where Expedition Solver reads the Combinations panel: a box over the game that you
//! drag onto the panel, with a corner to size it. The app draws it over every window.
use crate::expedition::{KIND, value};
use crate::look::{glow, panel};
use crate::{Over, OverEvent};
use gpui::{Bounds, Context, CursorStyle, DispatchPhase, Div, EventEmitter, FontWeight, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, Rgba, Window, canvas, div, prelude::*, px, relative};
use serde_json::{Value, json};
use std::cell::Cell;
use std::rc::Rc;
use woke_ui::places::Placed as _;
use woke_ui::theme::*;
use woke_ui::widgets::{button, tip};

const EDGE: Rgba = c(0xffe2a0);
/// The smallest: a few rows of runes.
const LEAST: f32 = 0.04;

/// Shares of the game's picture.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Place { x: f32, y: f32, w: f32, h: f32 }
/// Where the reader looks when neither the settings nor it say.
const FIRST: Place = Place { x: 0.03, y: 0.14, w: 0.26, h: 0.5 };
impl Place {
    fn of(v: &Value) -> Option<Place> {
        let n = |k: &str| v[k].as_f64().map(|n| n as f32);
        Some(Place { x: n("x")?, y: n("y")?, w: n("width")?, h: n("height")? })
    }
    fn value(&self) -> Value {
        let r = |v: f32| (f64::from(v) * 1e4).round() / 1e4;
        json!({ "x": r(self.x), "y": r(self.y), "width": r(self.w), "height": r(self.h) })
    }
    /// Pulled by so much, by its corner or as a whole: it stays on the game.
    fn pulled(self, size: bool, dx: f32, dy: f32) -> Place {
        // `max` last: a place kept from elsewhere may lie outside, and `clamp` panics there.
        if size { Place { w: (self.w + dx).min(1. - self.x).max(LEAST), h: (self.h + dy).min(1. - self.y).max(LEAST), ..self } }
        else { Place { x: (self.x + dx).min(1. - self.w).max(0.), y: (self.y + dy).min(1. - self.h).max(0.), ..self } }
    }
}
struct Drag { size: bool, from: Point<Pixels>, was: Place }

pub struct AreaBox { at: Place, drag: Option<Drag>, /** Where the game is in the window; none: all of it. */ zone: Option<Bounds<Pixels>>, /** As last drawn. */ all: Rc<Cell<Bounds<Pixels>>> }
/// What the player made of it: the place to save, null for the reader's own; none: left as it was.
struct Done(Option<Value>);
impl EventEmitter<Done> for AreaBox {}
impl AreaBox {
    fn hold(&mut self, size: bool, e: &MouseDownEvent, cx: &mut Context<Self>) {
        self.drag = Some(Drag { size, from: e.position, was: self.at });
        cx.stop_propagation();
        cx.notify();
    }
    /// The mouse, wherever it goes while the box is held.
    fn follow(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let me = cx.entity().downgrade();
        canvas(|_, _, _| (), move |_, _, w, _| {
            let up = me.clone();
            w.on_mouse_event(move |e: &MouseMoveEvent, phase, _, cx| if phase == DispatchPhase::Capture {
                let _ = me.update(cx, |this, cx| {
                    // The button went up where nobody heard it.
                    if e.pressed_button != Some(MouseButton::Left) { this.drag = None; return cx.notify() }
                    let (Some(d), size) = (&this.drag, this.all.get().size) else { return };
                    this.at = d.was.pulled(d.size, (e.position.x - d.from.x) / size.width, (e.position.y - d.from.y) / size.height);
                    cx.notify();
                });
            });
            w.on_mouse_event(move |e: &MouseUpEvent, phase, _, cx| if phase == DispatchPhase::Capture && e.button == MouseButton::Left { let _ = up.update(cx, |this, cx| { this.drag = None; cx.notify() }); });
        })
    }
}
impl Render for AreaBox {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (b, all) = (self.at, self.all.clone());
        let dim = || div().absolute().bg(ca(0, 0.45));
        // All around it, so the panel under it stands out.
        let around: [Div; 4] = [
            dim().top_0().left_0().right_0().h(relative(b.y)), dim().bottom_0().left_0().right_0().top(relative(b.y + b.h)),
            dim().top(relative(b.y)).h(relative(b.h)).left_0().w(relative(b.x)), dim().top(relative(b.y)).h(relative(b.h)).right_0().left(relative(b.x + b.w)),
        ];
        let me = cx.entity().downgrade();
        let say = |to: Option<Value>| { let me = me.clone(); move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut gpui::App| { let _ = me.update(cx, |_, cx| cx.emit(Done(to.clone()))); } };
        div().id("scan-area").occlude().absolute().overflow_hidden().map(|d| match self.zone { Some(z) => d.left(z.origin.x).top(z.origin.y).w(z.size.width).h(z.size.height), None => d.top_0().left_0().size_full() })
            .child(canvas(move |b, _, _| all.set(b), |_, _, _, _| ()).absolute().inset_0())
            .children(around)
            .child(div().placed("scan-area-box").absolute().left(relative(b.x)).top(relative(b.y)).w(relative(b.w)).h(relative(b.h)).border_2().border_color(EDGE).rounded(px(2.)).cursor(CursorStyle::OpenHand)
                .children(glow(EDGE, 0.45, 10., 2., 2., 2.))
                .on_mouse_down(MouseButton::Left, cx.listener(|this, e, _, cx| this.hold(false, e, cx)))
                .child(div().placed("scan-area-corner").occlude().absolute().right(px(-9.)).bottom(px(-9.)).size(px(14.)).bg(EDGE).border_1().border_color(c(0x0a0806)).rounded(px(2.)).cursor(CursorStyle::ResizeUpLeftDownRight).on_mouse_down(MouseButton::Left, cx.listener(|this, e, _, cx| this.hold(true, e, cx)))))
            .child(div().absolute().left(relative(b.x)).top(relative((b.y + b.h + 0.01).min(0.92))).child(panel().flex().items_center().gap(px(6.)).px(px(8.)).py(px(6.)).body(SM)
                .child("Drag over the Combinations panel")
                .child(button("scan-area-save").text_color(GOLD_HI).border_color(FRAME_HI).font_weight(FontWeight::BOLD).child("Save").on_click(say(Some(b.value()))))
                .child(button("scan-area-auto").child("Automatic").tooltip(tip("The built-in place for your resolution")).on_click(say(Some(Value::Null))))
                .child(button("scan-area-cancel").child("Cancel").on_click(say(None)))))
            .children(self.drag.is_some().then(|| self.follow(cx)))
    }
}

impl Over {
    /// Shows the box, over the open overlay.
    pub(crate) fn area_key(&mut self, cx: &mut Context<Self>) {
        let saved = self.from.settings.borrow().widget(KIND)["area"].clone();
        let ask = self.from.ask.clone();
        cx.spawn(async move |this, cx| {
            let of = saved.clone();
            let told = cx.background_executor().spawn(async move { value(ask("runeshape-scan-area", &json!({ "area": of }))) }).await.unwrap_or_default();
            let _ = this.update(cx, |o, cx| {
                let at = Place::of(&saved).or_else(|| Place::of(&told["auto"])).unwrap_or(FIRST);
                let zone = o.zone;
                let shown = cx.new(|_| AreaBox { at, drag: None, zone, all: Rc::default() });
                cx.subscribe(&shown, |o: &mut Over, _, done: &Done, cx| o.area_done(done.0.clone(), cx)).detach();
                o.area = Some(shown);
                cx.emit(OverEvent::Area);
            });
        }).detach();
    }
    fn area_done(&mut self, to: Option<Value>, cx: &mut Context<Self>) {
        self.area = None;
        cx.emit(OverEvent::Area);
        let Some(to) = to else { return };
        let text = if to.is_null() { "Scan area: automatic again" } else { "Scan area saved" };
        if let Some(w) = self.from.settings.borrow_mut().widget_mut(KIND) { w["area"] = to }
        // The reader hears of it from what follows the settings.
        cx.emit(OverEvent::Settings);
        cx.emit(OverEvent::Say { text: text.into(), undo: false });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn it_stays_on_the_game() {
        let b = Place { x: 0.5, y: 0.5, w: 0.25, h: 0.25 };
        assert_eq!(b.pulled(false, 1., -1.), Place { x: 0.75, y: 0., ..b });
        assert_eq!(b.pulled(true, 1., -1.), Place { w: 0.5, h: LEAST, ..b });
        // One saved off the edge doesn't end the app.
        assert_eq!(Place { x: 0.99, ..b }.pulled(true, 0., 0.).w, LEAST);
        assert_eq!(Place { w: 2., ..b }.pulled(false, 0., 0.).x, 0.);
        assert_eq!(b.value(), json!({ "x": 0.5, "y": 0.5, "width": 0.25, "height": 0.25 }));
    }
}
