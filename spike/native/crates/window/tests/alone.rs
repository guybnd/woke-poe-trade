//! A window that has the overlay to itself while it's open.
use gpui::{Context, EventEmitter, FocusHandle, Focusable, TestAppContext, Window, div, prelude::*};
use serde_json::{Value, json};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;
use woke_window::{Body, Say, Spec, Tall, Windows};

type Told = Rc<RefCell<Vec<(bool, bool)>>>;
struct Tool<const ALONE: bool> { told: Told, focus: FocusHandle }
impl<const A: bool> Render for Tool<A> { fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { div().flex_1().min_h_0() } }
impl<const A: bool> Focusable for Tool<A> { fn focus_handle(&self, _: &gpui::App) -> FocusHandle { self.focus.clone() } }
impl<const A: bool> EventEmitter<Say> for Tool<A> {}
impl<const A: bool> Body for Tool<A> {
    const KIND: &'static str = if A { "card" } else { "tool" };
    const ALONE: bool = A;
    const PIN: bool = !A;
    fn spec(_: bool) -> Spec { Spec { title: "Made up", width: 400., tall: Tall::Px(300.), ..Spec::default() } }
    fn shown(&mut self, on: bool, _: &mut Context<Self>) { self.told.borrow_mut().push((A, on)) }
}

#[gpui::test]
fn the_others_are_out_of_sight_and_come_back(cx: &mut TestAppContext) {
    for poe2 in [false, true] {
        let told: Told = Rc::default();
        let (one, two) = (told.clone(), told.clone());
        let took = || std::mem::take(&mut *told.borrow_mut());
        let (all, cx) = cx.add_window_view(|_, cx| {
            let mut all = Windows::new(poe2);
            all.add::<Tool<false>>(move |_, _, cx| Tool { told: one.clone(), focus: cx.focus_handle() });
            all.add::<Tool<true>>(move |_, _, cx| Tool { told: two.clone(), focus: cx.focus_handle() });
            Stage(cx.new(|_| all))
        });
        let entry = |id: i64, kind: &str| -> Value { json!({ "wmId": id, "wmType": kind, "wmWants": "show", "anchor": { "pos": "tl", "x": 10., "y": 10. } }) };
        let mut act = |f: &mut dyn FnMut(&mut Windows, &mut Window, &mut Context<Windows>)| cx.update(|w, cx| all.read(cx).0.clone().update(cx, |a, cx| f(a, w, cx)));
        act(&mut |a, w, cx| {
            assert_eq!(a.alone_kinds(), ["card"]);
            a.see(true, cx);
            // The settings alone don't open it.
            a.follow(&[entry(3, "card")], poe2, |_| true, Duration::ZERO, w, cx);
            assert!(!a.is_open(3));
            for id in [1, 2] { a.open(&entry(id, "tool"), None, Duration::ZERO, w, cx); }
            assert!(a.alone().is_none() && a.is_drawn(1) && a.is_drawn(2));
        });
        assert_eq!(took(), [(false, true); 2], "poe2 {poe2}");
        act(&mut |a, w, cx| { a.open(&entry(3, "card"), None, Duration::ZERO, w, cx); assert_eq!((a.alone(), [1, 2, 3].map(|i| a.is_drawn(i)), a.is_open(1)), (Some(3), [false, false, true], true)) });
        assert_eq!(took(), [(false, false), (false, false), (true, true)]);
        // The overlay goes and comes: only that one is seen again.
        act(&mut |a, _, cx| { a.see(false, cx); a.see(true, cx) });
        assert_eq!(took(), [(true, false), (true, true)]);
        // One the settings open meanwhile isn't seen either.
        act(&mut |a, w, cx| a.follow(&[entry(1, "tool"), entry(2, "tool"), entry(4, "tool"), entry(3, "card")], poe2, |_| true, Duration::ZERO, w, cx));
        assert_eq!(took(), []);
        act(&mut |a, _, cx| { a.shut(3, cx); assert!(a.alone().is_none()) });
        let mut after = took();
        after.sort();
        assert_eq!(after, [(false, true), (false, true), (false, true), (true, false)]);
    }
}
struct Stage(gpui::Entity<Windows>);
impl Render for Stage { fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { div() } }

/// Pinned it is seen while you play, all along: no feature stops its work in between.
#[gpui::test]
fn a_pinned_one_stays_while_you_play(cx: &mut TestAppContext) {
    for poe2 in [false, true] {
        let told: Told = Rc::default();
        let one = told.clone();
        let took = || std::mem::take(&mut *told.borrow_mut());
        let (all, cx) = cx.add_window_view(|_, cx| {
            let mut all = Windows::new(poe2);
            all.add::<Tool<false>>(move |_, _, cx| Tool { told: one.clone(), focus: cx.focus_handle() });
            Stage(cx.new(|_| all))
        });
        let entry = |id: i64, pinned: bool| -> Value { json!({ "wmId": id, "wmType": "tool", "wmWants": "show", "pinned": pinned, "wmFlags": ["hide-on-blur", "menu::skip"], "anchor": { "pos": "tl", "x": 10., "y": 10. } }) };
        cx.update(|w, cx| all.read(cx).0.clone().update(cx, |a, cx| {
            a.see(true, cx);
            assert!(!a.any_stays(cx));
            for (id, pinned) in [(1, true), (2, false)] { a.open(&entry(id, pinned), None, Duration::ZERO, w, cx); }
            assert!(a.any_stays(cx) && a.goes(&entry(2, false)) && !a.goes(&entry(1, true)));
        }));
        assert_eq!(took(), [(false, true); 2]);
        cx.update(|_, cx| all.read(cx).0.clone().update(cx, |a, cx| {
            a.see_or_play(false, true, cx);
            assert_eq!(told.borrow().len(), 1);
            a.see_or_play(true, false, cx);
            assert_eq!(told.borrow().len(), 2);
            // Under a price check, and with everything hidden.
            a.see_or_play(false, false, cx);
            assert_eq!(told.borrow().len(), 4);
            // Today's app goes by the flag.
            let (mut on, mut off) = (entry(1, false), entry(2, true));
            a.keep(1, &mut on, cx);
            a.keep(2, &mut off, cx);
            assert_eq!((&on["pinned"], &on["wmFlags"], &off["pinned"], &off["wmFlags"]), (&json!(true), &json!(["menu::skip"]), &json!(false), &json!(["menu::skip", "hide-on-blur"])));
        }));
    }
}
