//! Which tooltip is in front: one opened from another always is, whatever else shows, and a pressed one
//! comes to the front. Told by the order they are painted in and by who gets the mouse.
use gpui::{AnyElement, App, Context, Entity, IntoElement, Modifiers, MouseButton, Pixels, Point, Render, TestAppContext, VisualTestContext, Window, canvas, deferred, div, point, prelude::*, px, size};
use std::{cell::{Cell, RefCell}, rc::Rc, time::Duration};
use woke_ui::kept::{self, KeptTips, WordCard};
use woke_ui::widgets::tip;

type Said = Rc<RefCell<Vec<&'static str>>>;
/// 200 by 120, and says when it is painted.
fn sheet(name: &'static str, said: &Said) -> AnyElement {
    let said = said.clone();
    div().w(px(200.)).h(px(120.)).child(canvas(|_, _, _| (), move |_, _, _, _| said.borrow_mut().push(name)).size_full()).into_any_element()
}
struct Sheet(&'static str, Said);
impl Render for Sheet { fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { sheet(self.0, &self.1) } }

/// Two items, a pop-up as high as any, and the kept ones as the overlay has them.
struct Room { said: Said, tips: Entity<KeptTips>, drags: Rc<Cell<bool>> }
impl Render for Room {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.said.borrow_mut().clear();
        let row = |id: &'static str, y: f32| {
            let said = self.said.clone();
            div().id(id).absolute().left(px(20.)).top(px(y)).w(px(80.)).h(px(20.)).tooltip(move |_: &mut Window, cx: &mut App| { let v = cx.new(|_| Sheet(id, said.clone())); kept::wrap(v, None, false, cx) })
        };
        div().size_full().relative().child(row("one", 20.)).child(row("two", 400.))
            .child(div().id("hint").absolute().left(px(700.)).top(px(20.)).size(px(20.)).tooltip(tip("hint")))
            .when(self.drags.get(), |d| d.child(div().id("carried").absolute().left(px(700.)).top(px(80.)).size(px(20.)).on_drag(1usize, |_, _, _, cx| cx.new(|_| gpui::Empty))))
            .child(deferred(div().absolute().left(px(600.)).top(px(400.)).child(sheet("menu", &self.said))).with_priority(20))
            .children(self.tips.read(cx).busy().then(|| self.tips.clone()))
    }
}
const ONE: Point<Pixels> = point(px(30.), px(30.));
const TWO: Point<Pixels> = point(px(30.), px(410.));
const OFF: Point<Pixels> = point(px(780.), px(590.));
struct T<'a> { cx: &'a mut VisualTestContext, said: Said, room: Entity<Room> }
impl<'a> T<'a> {
    fn new(cx: &'a mut TestAppContext) -> T<'a> {
        let (said, tips) = (Said::default(), cx.update(KeptTips::host));
        let (s, k) = (said.clone(), tips.clone());
        let (room, cx) = cx.add_window_view(|_, cx| { cx.observe(&k, |_, _, cx| cx.notify()).detach(); Room { said: s, tips: k, drags: Rc::default() } });
        cx.simulate_resize(size(px(800.), px(600.)));
        T { cx, said, room }
    }
    /// What is painted, the frontmost last.
    fn order(&mut self) -> Vec<&'static str> {
        self.cx.run_until_parked();
        self.said.borrow_mut().clear();
        self.room.update(self.cx, |_, cx| cx.notify());
        self.cx.run_until_parked();
        self.said.borrow().iter().filter(|s| **s != "menu").copied().collect()
    }
    fn hover(&mut self, at: Point<Pixels>) {
        self.cx.simulate_mouse_move(OFF, None, Modifiers::none());
        self.cx.simulate_mouse_move(at, None, Modifiers::none());
        self.cx.run_until_parked();
        self.cx.executor().advance_clock(Duration::from_millis(600));
        self.cx.run_until_parked();
        self.cx.simulate_mouse_move(at + point(px(1.), px(0.)), None, Modifiers::alt());
        self.cx.run_until_parked();
    }
    /// A word at `word` is pinned, its card at `at`.
    fn pin(&mut self, name: &'static str, word: Point<Pixels>, at: Point<Pixels>, from_kept: bool) {
        let said = self.said.clone();
        let card = WordCard { key: name.as_ptr() as usize, draw: Rc::new(move || sheet(name, &said)), layer: Rc::new(|_| div().into_any_element()), word, at, size: Rc::default(), zoom: 1. };
        assert!(self.cx.update(|_, cx| kept::keep_word(card, from_kept, cx)));
        self.cx.run_until_parked();
    }
    fn place(&mut self, what: &'static str) -> gpui::Bounds<Pixels> { self.order(); self.cx.debug_bounds(what).unwrap_or_else(|| panic!("{what}")) }
    fn drag(&mut self, from: Point<Pixels>, to: Point<Pixels>) {
        let alt = Modifiers::alt();
        self.cx.simulate_mouse_move(from, None, alt);
        self.order();
        self.cx.simulate_mouse_down(from, MouseButton::Left, alt);
        for p in [from + point(px(6.), px(0.)), to] { self.order(); self.cx.simulate_mouse_move(p, Some(MouseButton::Left), alt) }
        self.cx.simulate_mouse_up(to, MouseButton::Left, alt);
    }
    fn press(&mut self, at: Point<Pixels>) { self.cx.simulate_mouse_move(at, None, Modifiers::alt()); self.order(); self.cx.simulate_click(at, Modifiers::alt()); }
}

/// Both dragged off, the second a little over the first.
fn two_kept(t: &mut T) -> (gpui::Bounds<Pixels>, gpui::Bounds<Pixels>) {
    for (at, to) in [(ONE, point(px(300.), px(100.))), (TWO, point(px(340.), px(140.)))] {
        t.hover(at);
        let grip = t.place("tip-handle").origin + point(px(20.), px(10.));
        t.drag(grip, to);
        t.cx.simulate_mouse_move(OFF, None, Modifiers::none());
    }
    // Dropped on the first it stood beside it.
    let grip = t.place("kept-2").origin + point(px(20.), px(10.));
    t.drag(grip, point(px(500.), px(300.)));
    t.cx.simulate_mouse_move(OFF, None, Modifiers::none());
    (t.place("kept-1"), t.place("kept-2"))
}

#[gpui::test]
fn a_words_card_is_over_the_tooltip_it_was_opened_from(cx: &mut TestAppContext) {
    let mut t = T::new(cx);
    t.hover(ONE);
    let tip = t.place("item-tip");
    let word = tip.center();
    t.pin("word", word, word - point(px(110.), px(40.)), false);
    assert_eq!(t.order(), ["one", "word"]);
    assert_eq!(t.said.borrow().last(), Some(&"word"), "over a pop-up too");
    // The mouse is the card's, though the tooltip lies there as well: its X works, and the tooltip isn't gone with it.
    let x = t.place("word-close").center();
    assert!(tip.contains(&x));
    t.press(x);
    assert_eq!(t.order(), ["one"]);
    assert!(!t.cx.update(|_, cx| kept::word_kept("word".as_ptr() as usize, cx)));
}
#[gpui::test]
fn each_card_is_over_the_one_it_was_opened_from(cx: &mut TestAppContext) {
    let mut t = T::new(cx);
    t.hover(ONE);
    let word = t.place("item-tip").center();
    t.pin("word", word, word - point(px(40.), px(40.)), false);
    t.pin("word in it", word, word - point(px(20.), px(20.)), true);
    t.pin("a third", word, word, true);
    assert_eq!(t.order(), ["one", "word", "word in it", "a third"]);
    let first = t.place("kept-word-0").origin + point(px(5.), px(5.));
    t.press(first);
    assert_eq!(t.order(), ["one", "word", "word in it", "a third"], "a pressed one doesn't cover its own");
    // Alt let go: the tooltip at the pointer goes, they stay.
    t.cx.simulate_mouse_move(OFF, None, Modifiers::none());
    assert_eq!(t.order(), ["word", "word in it", "a third"]);
}
#[gpui::test]
fn it_goes_along_when_its_tooltip_is_dragged_off(cx: &mut TestAppContext) {
    let mut t = T::new(cx);
    t.hover(ONE);
    let grip = t.place("tip-handle").origin + point(px(20.), px(10.));
    let word = t.place("item-tip").center();
    t.pin("word", word, word + point(px(0.), px(20.)), false);
    t.drag(grip, grip + point(px(30.), px(10.)));
    assert_eq!(t.order(), ["one", "word"]);
    // The next tooltip at the pointer is over the kept one, and stands with its own card over all.
    t.hover(TWO);
    assert_eq!(t.order(), ["one", "two", "word"], "as today's");
    let word = t.place("item-tip").center();
    t.pin("another", word, word, false);
    assert_eq!(t.order(), ["one", "two", "another"]);
}
#[gpui::test]
fn a_pressed_tooltip_comes_to_the_front_with_its_own(cx: &mut TestAppContext) {
    let mut t = T::new(cx);
    let (one, two) = two_kept(&mut t);
    assert_eq!(t.order(), ["one", "two"]);
    t.press(one.origin + point(px(60.), px(80.)));
    assert_eq!(t.order(), ["two", "one"]);
    t.pin("word", one.center(), one.center(), true);
    assert_eq!(t.order(), ["two", "one", "word"]);
    t.press(two.origin + point(px(190.), px(100.)));
    assert_eq!(t.order(), ["one", "word", "two"], "over the other's card too");
    t.press(one.origin + point(px(10.), px(60.)));
    assert_eq!(t.order(), ["two", "one", "word"], "and back with it");
    t.press(two.origin + point(px(190.), px(100.)));
    t.press(one.center() + point(px(5.), px(5.)));
    assert_eq!(t.order().last(), Some(&"word"), "a pressed card comes to the front as well");
}
/// Words on hover stay the front of all: what they are of may stand in a card.
#[gpui::test]
fn a_hint_is_over_a_words_card(cx: &mut TestAppContext) {
    let mut t = T::new(cx);
    t.hover(ONE);
    let word = t.place("item-tip").center();
    t.pin("word", word, point(px(400.), px(200.)), false);
    let x = t.place("word-close").center();
    t.cx.simulate_mouse_move(x, None, Modifiers::none());
    t.cx.run_until_parked();
    t.cx.executor().advance_clock(Duration::from_millis(1000));
    t.cx.run_until_parked();
    assert_eq!(t.order(), ["word"]);
    assert!(t.cx.debug_bounds("tip").is_some(), "its X says what it does");
}
/// A thing carried over the screen, with cards kept: nothing is lost.
#[gpui::test]
fn cards_stay_while_something_is_dragged(cx: &mut TestAppContext) {
    let mut t = T::new(cx);
    t.hover(ONE);
    let word = t.place("item-tip").center();
    t.pin("word", word, point(px(400.), px(200.)), false);
    t.cx.simulate_mouse_move(OFF, None, Modifiers::none());
    t.room.update(t.cx, |r, _| r.drags.set(true));
    t.order();
    let from = point(px(710.), px(90.));
    t.cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    t.cx.simulate_mouse_move(from + point(px(20.), px(20.)), MouseButton::Left, Modifiers::none());
    assert_eq!(t.order(), ["word"]);
    t.cx.simulate_mouse_up(from + point(px(20.), px(20.)), MouseButton::Left, Modifiers::none());
    assert_eq!(t.order(), ["word"]);
}
/// With no card left the order is only who was pressed last.
#[gpui::test]
fn a_closed_card_leaves_nothing_behind(cx: &mut TestAppContext) {
    let mut t = T::new(cx);
    let (one, two) = two_kept(&mut t);
    t.hover(TWO);
    let word = t.place("item-tip").center();
    t.pin("word", word, point(px(560.), px(20.)), false);
    t.cx.simulate_mouse_move(OFF, None, Modifiers::none());
    t.press(two.origin + point(px(190.), px(100.)));
    assert_eq!(t.order(), ["one", "word", "two"]);
    let x = t.place("word-close").center();
    t.press(x);
    assert_eq!(t.order(), ["one", "two"]);
    t.press(one.origin + point(px(10.), px(60.)));
    assert_eq!(t.order(), ["two", "one"]);
}
/// A word of the front one is that one's, also where another's card lies under it.
#[gpui::test]
fn a_card_belongs_to_the_one_its_word_was_seen_in(cx: &mut TestAppContext) {
    let mut t = T::new(cx);
    let (one, two) = two_kept(&mut t);
    let both = two.origin + point(px(60.), px(80.));
    t.pin("word", one.origin + point(px(20.), px(80.)), both - point(px(20.), px(20.)), true);
    t.press(two.origin + point(px(10.), px(110.)));
    assert_eq!(t.order(), ["one", "word", "two"]);
    t.pin("its own", both, both, true);
    assert_eq!(t.order(), ["one", "two", "its own"]);
    t.press(two.origin + point(px(10.), px(60.)));
    assert_eq!(t.order(), ["one", "two", "its own"]);
}
/// What a card covers isn't under the mouse: its tooltip goes, and none comes.
#[gpui::test]
fn a_row_under_a_card_shows_nothing(cx: &mut TestAppContext) {
    let mut t = T::new(cx);
    t.hover(TWO);
    let word = t.place("item-tip").center();
    t.pin("word", word, point(px(60.), px(10.)), false);
    t.hover(ONE);
    t.cx.simulate_mouse_move(ONE, None, Modifiers::none());
    assert_eq!(t.order(), ["one", "word"]);
    t.cx.simulate_mouse_move(point(px(80.), px(30.)), None, Modifiers::none());
    assert_eq!(t.order(), ["word"]);
}
/// A press on it isn't one beside the tooltip, which would send that away.
#[gpui::test]
fn a_press_on_a_card_leaves_the_tooltip(cx: &mut TestAppContext) {
    let mut t = T::new(cx);
    t.hover(ONE);
    let word = t.place("item-tip").center();
    t.pin("word", word, point(px(400.), px(200.)), false);
    t.press(point(px(450.), px(250.)));
    assert_eq!(t.order(), ["one", "word"]);
    t.press(OFF);
    assert_eq!(t.order(), ["word"]);
}
/// A word under a tooltip that was pressed to the front doesn't hear the mouse.
#[gpui::test]
fn what_is_covered_is_told(cx: &mut TestAppContext) {
    let mut t = T::new(cx);
    let (one, two) = two_kept(&mut t);
    let (both, only) = (two.origin + point(px(60.), px(80.)), one.origin + point(px(10.), px(60.)));
    let covered = |t: &mut T, at| { t.cx.simulate_mouse_move(at, None, Modifiers::none()); t.order(); t.cx.update(|w, _| kept::is_covered(w)) };
    assert!(!covered(&mut t, both), "the one at the pointer is over the kept ones");
    t.pin("word", one.center(), both - point(px(5.), px(5.)), true);
    assert!(covered(&mut t, both) && !covered(&mut t, only));
    t.press(both);
    let x = t.place("word-close").center();
    t.press(x);
    assert!(!covered(&mut t, both));
}
