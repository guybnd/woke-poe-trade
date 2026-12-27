//! When a tooltip shows, when it doesn't and where it stands: one test for each rule of today's app
//! (vendor/gpui/src/tips.rs says them all), under a made-up mouse.
use gpui::{AnyView, App, Bounds, Context, Empty, IntoElement, Modifiers, MouseButton, Pixels, Point, Render, ScrollDelta, ScrollHandle, ScrollEvent, TestAppContext, VisualTestContext, Window, div, point, prelude::*, px, size};
use std::{cell::Cell, rc::Rc, time::Duration};
use woke_ui::kept;
use woke_ui::widgets::{help_tip, tip};

struct Sized(f32, f32);
impl Render for Sized { fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { div().w(px(self.0)).h(px(self.1)) } }

/// The things a mouse can be on, and what a test changes.
#[derive(Default)]
struct Room { scroll: ScrollHandle, gone: Rc<Cell<bool>>, covered: Rc<Cell<bool>>, says: Rc<Cell<&'static str>>, held: Rc<Cell<bool>>, big: Rc<Cell<bool>>, menus: Rc<Cell<usize>>, zoom: Rc<Cell<f32>> }

fn item(big: Rc<Cell<bool>>) -> impl Fn(&mut Window, &mut App) -> AnyView {
    move |_, cx| { let inner = cx.new(|_| if big.get() { Sized(200., 900.) } else { Sized(200., 100.) }); kept::wrap(inner, None, false, cx) }
}
impl Render for Room {
    fn render(&mut self, w: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        if self.held.get() { w.quiet_tooltips() }
        let at = |id: &'static str, x: f32, y: f32| div().id(id).absolute().left(px(x)).top(px(y)).w(px(80.)).h(px(20.));
        let menus = self.menus.clone();
        let line = gpui::StyledText::new("one name and another");
        let all = div().size_full().relative()
            .when(!self.gone.get(), |d| d.child(at("words", 100., 100.).tooltip(tip(self.says.get())).on_drag(1usize, |_, _, _, cx| cx.new(|_| Empty))))
            .child(at("more", 100., 140.).tooltip(tip("more")))
            .child(at("item", 300., 100.).tooltip(item(self.big.clone())).on_mouse_down(MouseButton::Right, move |_, _, _| menus.set(menus.get() + 1))
                .child(div().id("part").absolute().left_0().top_0().w(px(20.)).h(px(20.)).tooltip(tip("in an item")))
                .child(div().id("now").absolute().right_0().top_0().w(px(20.)).h(px(20.)).tooltip_show_delay(Duration::ZERO).tooltip(tip("at once"))))
            .child(div().absolute().left(px(500.)).top(px(200.)).w(px(280.)).h(px(20.)).child(gpui::InteractiveText::new("line", line).tooltip_ranges(vec![0..8, 13..20]).tooltip({
                let show = item(self.big.clone());
                move |i, w, cx| (i < 8 || i >= 13).then(|| { LAST.set(i / 8); show(w, cx) })
            })))
            .child(at("item-2", 300., 140.).tooltip(item(self.big.clone())))
            .child(at("pick", 300., 180.).tooltip({ let show = item(self.big.clone()); move |w, cx| { let v = show(w, cx); gpui::tooltip_waits(Duration::from_millis(300)); gpui::tooltip_while_quiet(); v } }))
            .child(at("mark", 500., 100.).tooltip_show_delay(Duration::ZERO).tooltip(help_tip("a long explanation")))
            .child(at("under", 740., 60.).tooltip({ let show = tip("a card of it"); move |w, cx| { let v = show(w, cx); gpui::tooltip_is(gpui::TipKind::Under); v } }))
            .child(at("nothing", 500., 140.).tooltip(|_, cx| cx.new(|_| Empty).into()))
            .child(div().id("list").absolute().left(px(100.)).top(px(300.)).w(px(300.)).h(px(100.)).overflow_y_scroll().track_scroll(&self.scroll).children((0..20usize).map(|i| {
                let d = div().id(("row", i)).flex_none().h(px(40.)).w(px(300.));
                if i % 2 == 0 { d.tooltip(item(self.big.clone())) } else { d.tooltip(tip("row")) }
            })))
            .when(self.covered.get(), |d| d.child(div().absolute().size_full().occlude()));
        gpui::zoomed(match self.zoom.get() { 0. => 1., z => z }, all)
    }
}

thread_local!(static LAST: Cell<usize> = const { Cell::new(9) });
struct T<'a> { cx: &'a mut VisualTestContext, room: gpui::Entity<Room> }
const WORDS: Point<Pixels> = Point { x: px(110.), y: px(110.) };
const MORE: Point<Pixels> = Point { x: px(110.), y: px(150.) };
const ITEM: Point<Pixels> = Point { x: px(340.), y: px(110.) };
const ITEM_2: Point<Pixels> = Point { x: px(340.), y: px(150.) };
const PICK: Point<Pixels> = Point { x: px(340.), y: px(190.) };
const MARK: Point<Pixels> = Point { x: px(510.), y: px(110.) };
const OFF: Point<Pixels> = Point { x: px(700.), y: px(500.) };
impl<'a> T<'a> {
    fn new(cx: &'a mut TestAppContext) -> T<'a> {
        let (room, cx) = cx.add_window_view(|_, _| Room { says: Rc::new(Cell::new("words")), ..Room::default() });
        cx.simulate_resize(size(px(800.), px(600.)));
        cx.run_until_parked();
        T { cx, room }
    }
    fn go(&mut self, at: Point<Pixels>) { self.cx.simulate_mouse_move(at, None, Modifiers::none()) }
    fn drag(&mut self, at: Point<Pixels>) { self.cx.simulate_mouse_move(at, MouseButton::Left, Modifiers::none()) }
    fn alt(&mut self, at: Point<Pixels>) { self.cx.simulate_mouse_move(at, None, Modifiers::alt()) }
    fn down(&mut self, at: Point<Pixels>, b: MouseButton) { self.cx.simulate_mouse_down(at, b, Modifiers::none()) }
    fn up(&mut self, at: Point<Pixels>, b: MouseButton) { self.cx.simulate_mouse_up(at, b, Modifiers::none()) }
    fn after(&mut self, ms: u64) { self.cx.run_until_parked(); self.cx.executor().advance_clock(Duration::from_millis(ms)); self.cx.run_until_parked() }
    fn again(&mut self) { self.room.update(self.cx, |_, cx| cx.notify()); self.cx.run_until_parked() }
    fn wheel(&mut self, at: Point<Pixels>, by: f32) { self.cx.simulate_event(ScrollEvent { position: at, delta: ScrollDelta::Pixels(point(px(0.), px(by))), ..Default::default() }); self.cx.run_until_parked() }
    fn words(&mut self) -> Option<Bounds<Pixels>> { self.cx.run_until_parked(); self.cx.debug_bounds("tip") }
    /// Without the room around it.
    fn item(&mut self) -> Option<Bounds<Pixels>> { self.cx.run_until_parked(); self.cx.debug_bounds("item-tip").map(|b| Bounds::new(b.origin + point(px(15.), px(15.)), b.size - size(px(30.), px(30.)))) }
    fn any(&mut self) -> bool { self.words().is_some() || self.item().is_some() }
    fn set(&mut self, f: impl FnOnce(&Room)) { self.room.update(self.cx, |r, cx| { f(r); cx.notify() }); self.cx.run_until_parked() }
}

#[gpui::test]
fn words_wait_and_an_items_comes_almost_at_once(cx: &mut TestAppContext) {
    let mut t = T::new(cx);
    t.go(WORDS);
    t.after(440);
    assert!(!t.any());
    t.after(20);
    assert!(t.words().is_some());
    t.go(OFF);
    assert!(!t.any());
    t.go(ITEM);
    t.after(50);
    assert!(!t.any());
    t.after(20);
    assert!(t.item().is_some());
}
#[gpui::test]
fn the_next_words_come_at_once_for_a_moment(cx: &mut TestAppContext) {
    let mut t = T::new(cx);
    t.go(WORDS);
    t.after(500);
    t.go(OFF);
    t.after(500);
    t.go(MORE);
    t.after(60);
    assert!(t.words().is_some(), "half a second after the last ones");
    t.go(OFF);
    t.after(700);
    t.go(MORE);
    t.after(400);
    assert!(!t.any(), "too long after");
    t.after(60);
    assert!(t.words().is_some());
}
#[gpui::test]
fn one_can_say_its_own_wait(cx: &mut TestAppContext) {
    let mut t = T::new(cx);
    t.go(PICK);
    t.after(290);
    assert!(!t.any());
    t.after(20);
    assert!(t.item().is_some());
}
#[gpui::test]
fn an_items_is_right_below_the_pointer_and_goes_along(cx: &mut TestAppContext) {
    let mut t = T::new(cx);
    t.go(ITEM);
    t.after(70);
    assert_eq!(t.item().unwrap().origin, ITEM + point(px(16.), px(16.)));
    let to = ITEM + point(px(12.), px(4.));
    t.go(to);
    assert_eq!(t.item().unwrap().origin, to + point(px(16.), px(16.)));
}
#[gpui::test]
fn words_stay_where_the_pointer_was_under_the_arrow(cx: &mut TestAppContext) {
    let mut t = T::new(cx);
    t.go(WORDS);
    t.after(460);
    let at = t.words().unwrap();
    assert_eq!(at.origin, WORDS + point(px(-8.), px(20.)));
    t.go(WORDS + point(px(30.), px(4.)));
    assert_eq!(t.words().unwrap().origin, at.origin);
}
#[gpui::test]
fn a_help_marks_card_is_on_its_right_with_no_wait(cx: &mut TestAppContext) {
    let mut t = T::new(cx);
    t.go(MARK);
    t.after(0);
    assert_eq!(t.words().unwrap().origin, point(px(588.), px(96.)));
}
#[gpui::test]
fn a_card_that_hangs_under_its_thing_stays_there(cx: &mut TestAppContext) {
    let mut t = T::new(cx);
    // Near the right edge of the window: no further than that lets it.
    t.go(point(px(770.), px(70.)));
    t.after(70);
    let at = t.words().unwrap();
    assert_eq!((at.top(), at.right()), (px(86.), px(792.)));
    t.go(point(px(760.), px(75.)));
    assert_eq!(t.words().unwrap().origin, at.origin);
}
#[gpui::test]
fn one_too_tall_for_the_window_is_made_smaller_down_to_its_size_at_100(cx: &mut TestAppContext) {
    let mut t = T::new(cx);
    t.set(|r| r.big.set(true));
    t.go(ITEM);
    t.after(70);
    let at = t.item().unwrap();
    assert_eq!((at.size.height, at.top()), (px(900.), px(8.)), "at 100 % it keeps its size and starts at the top");
    assert!(at.left() >= ITEM.x + px(16.), "beside the pointer, not under it");
}
#[gpui::test]
fn a_press_sends_words_away_until_the_pointer_has_left(cx: &mut TestAppContext) {
    let mut t = T::new(cx);
    t.go(WORDS);
    t.after(460);
    t.down(WORDS, MouseButton::Left);
    assert!(!t.any(), "gone with the press");
    t.up(WORDS, MouseButton::Left);
    t.after(1000);
    t.go(WORDS + point(px(3.), px(0.)));
    t.after(1000);
    assert!(!t.any(), "not back while on it");
    t.go(OFF);
    t.go(WORDS);
    t.after(460);
    assert!(t.words().is_some());
}
#[gpui::test]
fn a_press_before_words_show_keeps_them_away(cx: &mut TestAppContext) {
    let mut t = T::new(cx);
    t.go(WORDS);
    t.after(200);
    t.down(WORDS, MouseButton::Left);
    t.up(WORDS, MouseButton::Left);
    t.after(1000);
    assert!(!t.any());
}
#[gpui::test]
fn none_opens_while_a_button_is_down(cx: &mut TestAppContext) {
    let mut t = T::new(cx);
    t.down(OFF, MouseButton::Left);
    for at in [WORDS, ITEM, MARK] {
        t.drag(at);
        t.after(1000);
        assert!(!t.any());
    }
}
#[gpui::test]
fn what_it_is_let_go_over_shows_its_own_after(cx: &mut TestAppContext) {
    let mut t = T::new(cx);
    t.down(OFF, MouseButton::Left);
    t.drag(ITEM);
    t.after(500);
    t.up(ITEM, MouseButton::Left);
    t.after(70);
    assert!(t.item().is_some(), "no move need follow");
}
#[gpui::test]
fn an_items_stays_through_a_click_and_goes_with_a_drag(cx: &mut TestAppContext) {
    let mut t = T::new(cx);
    t.go(ITEM);
    t.after(70);
    t.down(ITEM, MouseButton::Left);
    assert!(t.item().is_some());
    t.up(ITEM, MouseButton::Left);
    assert!(t.item().is_some());
    t.down(ITEM, MouseButton::Left);
    t.drag(ITEM + point(px(10.), px(0.)));
    assert!(!t.any());
    t.up(ITEM + point(px(10.), px(0.)), MouseButton::Left);
}
#[gpui::test]
fn a_dragged_thing_shuts_every_one(cx: &mut TestAppContext) {
    let mut t = T::new(cx);
    t.down(WORDS, MouseButton::Left);
    t.drag(WORDS + point(px(10.), px(0.)));
    t.drag(ITEM);
    t.after(1000);
    assert!(!t.any());
}
#[gpui::test]
fn a_right_click_opens_the_menu_with_none_beside_it(cx: &mut TestAppContext) {
    let mut t = T::new(cx);
    t.go(ITEM);
    t.after(70);
    t.down(ITEM, MouseButton::Right);
    t.up(ITEM, MouseButton::Right);
    assert_eq!(t.room.read_with(t.cx, |r, _| r.menus.get()), 1);
    assert!(!t.any());
    t.go(ITEM + point(px(2.), px(0.)));
    t.after(1000);
    assert!(!t.any());
    t.go(OFF);
    t.go(ITEM);
    t.after(70);
    assert!(t.item().is_some());
}
#[gpui::test]
fn scrolling_sends_them_away_and_an_items_comes_back_once_it_rests(cx: &mut TestAppContext) {
    let mut t = T::new(cx);
    let row = point(px(350.), px(320.));
    t.go(row);
    t.after(70);
    assert!(t.item().is_some());
    // Two rows on: another item's row is under the mouse.
    t.wheel(row, -80.);
    assert!(!t.any());
    t.go(row + point(px(1.), px(0.)));
    t.after(100);
    assert!(!t.any(), "not yet");
    t.after(120);
    assert!(t.item().is_some());
}
#[gpui::test]
fn scrolled_words_are_not_back_until_the_pointer_has_left(cx: &mut TestAppContext) {
    let mut t = T::new(cx);
    let row = point(px(350.), px(360.));
    t.go(row);
    t.after(460);
    assert!(t.words().is_some());
    t.wheel(row, -4.);
    t.after(1000);
    assert!(!t.any());
}
#[gpui::test]
fn none_is_left_when_the_window_loses_the_keyboard(cx: &mut TestAppContext) {
    let mut t = T::new(cx);
    for at in [WORDS, ITEM, MARK] {
        t.cx.update(|w, _| w.activate_window());
        t.go(OFF);
        t.go(at);
        t.after(460);
        assert!(t.any());
        t.cx.deactivate_window();
        t.cx.run_until_parked();
        assert!(!t.any());
    }
}
#[gpui::test]
fn the_innermost_wins_and_words_never_stand_beside_an_items(cx: &mut TestAppContext) {
    let mut t = T::new(cx);
    t.go(point(px(310.), px(110.)));
    t.after(70);
    assert!(t.item().is_some());
    t.after(1000);
    assert!(t.item().is_some() && t.words().is_none());
}
#[gpui::test]
fn a_part_that_shows_at_once_beats_the_items(cx: &mut TestAppContext) {
    let mut t = T::new(cx);
    t.go(ITEM);
    t.after(70);
    t.go(point(px(370.), px(110.)));
    t.after(1);
    assert!(t.words().is_some() && t.item().is_none());
    t.go(ITEM);
    assert!(t.item().is_some() && t.words().is_none());
}
#[gpui::test]
fn while_something_is_held_only_what_can_be_picked_shows(cx: &mut TestAppContext) {
    let mut t = T::new(cx);
    t.go(ITEM);
    t.after(70);
    assert!(t.item().is_some());
    t.set(|r| r.held.set(true));
    assert!(!t.any(), "it goes when something is taken up");
    t.go(ITEM_2);
    t.after(1000);
    assert!(!t.any());
    t.go(PICK);
    t.after(310);
    assert!(t.item().is_some());
    t.go(WORDS);
    t.after(460);
    assert!(t.words().is_some(), "a button's hint is no item's");
    t.set(|r| r.held.set(false));
    t.go(ITEM);
    t.after(70);
    assert!(t.item().is_some());
}
#[gpui::test]
fn one_whose_thing_is_gone_or_covered_goes(cx: &mut TestAppContext) {
    let mut t = T::new(cx);
    t.go(WORDS);
    t.after(460);
    t.set(|r| r.gone.set(true));
    assert!(!t.any());
    t.go(ITEM);
    t.after(70);
    assert!(t.item().is_some());
    t.set(|r| r.covered.set(true));
    assert!(!t.any());
}
#[gpui::test]
fn words_that_change_are_said_anew(cx: &mut TestAppContext) {
    let mut t = T::new(cx);
    t.go(WORDS);
    t.after(460);
    let before = t.words().unwrap().size.width;
    t.set(|r| r.says.set("many more words than there were"));
    t.again();
    assert!(t.words().unwrap().size.width > before);
}
#[gpui::test]
fn alt_keeps_an_items_in_its_place_until_a_click_beside_it(cx: &mut TestAppContext) {
    let mut t = T::new(cx);
    t.go(ITEM);
    t.after(70);
    let at = t.item().unwrap().origin;
    for to in [OFF, ITEM_2, WORDS] {
        t.alt(to);
        t.after(1000);
        assert_eq!(t.item().map(|b| b.origin), Some(at));
        assert!(t.words().is_none(), "no other opens meanwhile");
    }
    t.go(OFF);
    assert!(!t.any(), "let go of Alt, it goes");
    t.go(ITEM);
    t.after(70);
    t.alt(ITEM_2);
    t.cx.simulate_mouse_down(OFF, MouseButton::Left, Modifiers::alt());
    assert!(!t.any());
    t.cx.simulate_mouse_up(OFF, MouseButton::Left, Modifiers::alt());
}
/// A window drawn bigger or smaller: the gaps are the screen's own, the tooltip as big as its window.
#[gpui::test]
fn they_stand_as_far_from_the_mouse_in_a_window_of_any_size(cx: &mut TestAppContext) {
    for z in [0.8, 1.5, 2.] {
        let mut t = T::new(cx);
        t.cx.simulate_resize(size(px(800. * z), px(600. * z)));
        t.set(|r| r.zoom.set(z));
        let near = |a: Point<Pixels>, b: Point<Pixels>| (a - b).magnitude() < 0.6;
        for step in [0., 6.] {
            let at = ITEM * z + point(px(step), px(0.));
            t.go(at);
            t.after(70);
            let b = t.cx.debug_bounds("item-tip").unwrap();
            let to = at + point(px(16. - 15. * z), px(16. - 15. * z));
            assert!(near(b.origin, to), "{z}: {b:?}, not {to:?}");
        }
        t.go(WORDS * z);
        t.after(460);
        let b = t.words().unwrap();
        assert!(near(b.origin, WORDS * z + point(px(-8.), px(20.))), "{z}: {b:?}");
        t.go(MARK * z);
        t.after(0);
        let b = t.words().unwrap();
        assert!(near(b.origin, point(px(580. * z + 8.), px(100. * z - 4.))), "{z}: {b:?}");
    }
}
#[gpui::test]
fn one_too_tall_in_a_bigger_window_is_made_smaller_and_stays(cx: &mut TestAppContext) {
    let mut t = T::new(cx);
    t.cx.simulate_resize(size(px(1500.), px(1000.)));
    t.set(|r| { r.zoom.set(1.5); r.big.set(true) });
    t.go(ITEM * 1.5);
    t.after(70);
    let b = t.cx.debug_bounds("item-tip").expect("it shows");
    assert!(b.size.height <= px(1000.), "{b:?}");
    t.go(ITEM * 1.5 + point(px(5.), px(0.)));
    assert!(t.item().is_some(), "and stays while the mouse is on its row");
}
#[gpui::test]
fn each_name_in_a_line_has_its_own(cx: &mut TestAppContext) {
    let mut t = T::new(cx);
    let y = px(208.);
    t.go(point(px(504.), y));
    t.after(70);
    assert!(t.item().is_some());
    assert_eq!(LAST.get(), 0);
    let end = (0..280).rev().map(|x| px(500. + x as f32)).find(|x| { t.go(OFF); t.go(point(*x, y)); t.after(70); t.item().is_some() }).expect("the last name");
    t.go(point(px(504.), y));
    t.after(70);
    assert_eq!(LAST.get(), 0);
    t.go(point(end - px(4.), y));
    t.after(70);
    assert!(t.item().is_some());
    assert_ne!(LAST.get(), 0, "the next name's");
}
#[gpui::test]
fn the_mouse_goes_through_one(cx: &mut TestAppContext) {
    let mut t = T::new(cx);
    t.go(ITEM);
    t.after(70);
    // On to the row under it, which the tooltip lies over.
    t.go(ITEM_2);
    assert!(!t.any());
    t.after(70);
    assert_eq!(t.item().unwrap().origin, ITEM_2 + point(px(16.), px(16.)));
}
#[gpui::test]
fn one_with_nothing_to_say_is_none(cx: &mut TestAppContext) {
    let mut t = T::new(cx);
    t.go(point(px(510.), px(150.)));
    t.after(1000);
    assert!(!t.any());
    assert!(t.cx.update(|w, _| w.tooltip_at()).is_none());
}
/// Wherever the mouse is, an item's tooltip doesn't lie under it while there is any room beside it.
#[gpui::test]
fn none_covers_what_the_mouse_is_on(cx: &mut TestAppContext) {
    for (w, h) in [(800., 600.), (500., 300.), (440., 260.)] {
        let mut t = T::new(cx);
        t.cx.simulate_resize(size(px(w), px(h)));
        for at in [ITEM, ITEM_2, PICK, WORDS, MORE] {
            t.go(OFF);
            t.go(at);
            t.after(1000);
            let b = t.item().or(t.cx.debug_bounds("tip")).unwrap();
            assert!(!b.contains(&at), "{w} x {h}: {b:?} covers {at:?}");
        }
    }
}
