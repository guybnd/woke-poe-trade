//! What a window had just said when it went.
use gpui::{Context, EventEmitter, FocusHandle, Focusable, TestAppContext, Window, div, prelude::*};
use serde_json::{Value, json};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;
use woke_ui::parts::on;
use woke_window::{Body, NoteLeft, Say, Spec, Tall, Told, Windows};

type Made = Rc<RefCell<Vec<gpui::Entity<Tool>>>>;
struct Tool { focus: FocusHandle }
impl Render for Tool { fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { div().flex_1().min_h_0() } }
impl Focusable for Tool { fn focus_handle(&self, _: &gpui::App) -> FocusHandle { self.focus.clone() } }
impl EventEmitter<Say> for Tool {}
impl Body for Tool {
    const KIND: &'static str = "tool";
    fn spec(_: bool) -> Spec { Spec { title: "Made up", width: 400., tall: Tall::Px(300.), ..Spec::default() } }
}
struct Stage(gpui::Entity<Windows>);
impl Render for Stage { fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { div() } }

/// Something is removed and its window shut, made small, or the overlay with it: the note and its Undo go on elsewhere, once.
#[gpui::test]
fn a_note_outlives_its_window(cx: &mut TestAppContext) {
    for poe2 in [false, true] {
        let (made, left): (Made, Rc<RefCell<Vec<NoteLeft>>>) = Default::default();
        let (keep, to, undone) = (made.clone(), left.clone(), Rc::new(Cell::new(0)));
        let (all, cx) = cx.add_window_view(|_, cx| {
            let all = cx.new(|_| {
                let mut all = Windows::new(poe2);
                all.add::<Tool>(move |_, _, cx| { keep.borrow_mut().push(cx.entity()); Tool { focus: cx.focus_handle() } });
                all
            });
            cx.subscribe(&all, move |_: &mut Stage, all, e: &Told, cx| if *e == Told::Notes { to.borrow_mut().extend(all.update(cx, |a, _| a.notes_left())) }).detach();
            Stage(all)
        });
        let entry = |id: i64| -> Value { json!({ "wmId": id, "wmType": "tool", "wmWants": "show", "anchor": { "pos": "tl", "x": 10., "y": 10. } }) };
        let took = || std::mem::take(&mut *left.borrow_mut());
        macro_rules! act { ($f:expr) => {{ cx.update(|w, cx| all.read(cx).0.clone().update(cx, |a, cx| { let f: &dyn Fn(&mut Windows, &mut Window, &mut Context<Windows>) = &$f; f(a, w, cx) })); cx.run_until_parked(); }} }
        macro_rules! say { ($i:expr, $text:expr) => {{ let (tool, n) = (made.borrow()[$i].clone(), undone.clone()); tool.update(cx, |_, cx| cx.emit(Say::Note($text.into(), Some(on(move |(), _, _| n.set(n.get() + 1)))))); cx.run_until_parked(); }} }
        act!(|a, w, cx| { a.see(true, cx); for id in [1, 2] { a.open(&entry(id), None, w, cx); } });
        say!(0, "first");
        assert!(took().is_empty(), "its window shows it");
        // Shut: it goes on for what is left of its time.
        act!(|a, _, cx| a.shut(1, cx));
        let had = took();
        assert!(had.len() == 1 && had[0].text == "first" && !had[0].stays.is_zero() && had[0].stays <= Duration::from_secs(5), "poe2 {poe2}");
        cx.update(|w, cx| had[0].undo.clone().unwrap()((), w, cx));
        assert_eq!(undone.get(), 1);
        act!(|a, w, cx| { a.open(&entry(1), None, w, cx); assert!(a.undo_since(cx).is_none(), "not there twice") });
        // The overlay goes: all of them, the oldest first.
        say!(1, "second");
        say!(0, "third");
        act!(|a, _, cx| a.see(false, cx));
        assert_eq!(took().iter().map(|n| n.text.to_string()).collect::<Vec<_>>(), ["second", "third"]);
        // Said by one that is gone already: its feature took its time.
        say!(1, "late");
        assert_eq!(took().len(), 1);
        act!(|a, _, cx| a.see(true, cx));
        assert!(took().is_empty());
        // One with a way on has nothing to take back, for Ctrl + Z neither, and goes on as words alone.
        made.borrow()[0].clone().update(cx, |_, cx| cx.emit(Say::Door("sign in first".into(), "Sign In".into(), on(|(), _, _| ()))));
        cx.run_until_parked();
        act!(|a, _, cx| { assert!(a.undo_since(cx).is_none()); a.see(false, cx) });
        let had = took();
        assert!(had.len() == 1 && had[0].text == "sign in first" && had[0].undo.is_none());
        act!(|a, _, cx| a.see(true, cx));
        // Only its bar is left.
        say!(0, "small");
        made.borrow()[0].clone().update(cx, |_, cx| cx.emit(Say::Small(true)));
        cx.run_until_parked();
        assert_eq!(took().len(), 1);
    }
}
