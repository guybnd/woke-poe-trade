//! The table and the item finder under a real mouse and keyboard.
use gpui::{Context, Entity, FocusHandle, Focusable, IntoElement, KeyDownEvent, Modifiers, MouseButton, Render, ScrollDelta, ScrollEvent, TestAppContext, VisualTestContext, Window, div, point, prelude::*, px, size};
use std::{cell::RefCell, rc::Rc};
use woke_ui::parts::{item::Named, on, picker::{Found, picker}, popup::Popups, table::*};
use woke_ui::text_input::{Field, bind_keys};

struct Root { /** What each row is, when it says so. */ keys: Option<Vec<&'static str>>, table: Table, sort: Sort, count: usize, opened: Vec<usize>, made: Rc<RefCell<Vec<usize>>>, focus: FocusHandle, field: Entity<Field>, popups: Entity<Popups> }
impl Root {
    fn new(w: &mut Window, cx: &mut Context<Self>) -> Root { Root { keys: None, table: Table::new(), sort: Sort { by: "value", down: true }, count: 5000, opened: vec![], made: Rc::default(), focus: cx.focus_handle(), field: cx.new(|cx| Field::new("Find", w, cx)), popups: cx.new(|_| Popups::alone()) } }
}
impl Render for Root {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let cols = [Col::new("name", "Name").up_first(), Col::new("value", "Value").wide(80.).right()];
        let (a, b, made) = (cx.entity(), cx.entity(), self.made.clone());
        made.borrow_mut().clear();
        let rows = Rows::new(self.count, move |l, _, _| {
            made.borrow_mut().push(l.i);
            if l.i == 0 { return div().child("Today").into_any_element() }
            l.cells([div().child(format!("Item {}", l.i)).into_any_element(), div().debug_selector(|| format!("value-{}", l.i)).child("1").into_any_element()]).into_any_element()
        }).tall(|i| px(if i % 2 == 0 { 40. } else { 28. })).skip(|i| i == 0).open(on(move |i, _, cx| a.update(cx, |r, _| r.opened.push(i))));
        let rows = match self.keys.clone() { Some(k) => rows.key(move |i| k[i].into()), None => rows };
        let typed = self.field.read(cx).text().to_string();
        let found = ["Divine Orb", "Divine Vessel", "Exalted Orb"].into_iter().filter(|n| !typed.is_empty() && n.to_lowercase().contains(&typed)).map(|n| Found { of: Named::new(n), price: Some("1 div".into()) }).collect();
        let c = cx.entity();
        let all = div().size_full().flex().flex_col().track_focus(&self.focus).on_key_down(cx.listener(|r, e: &KeyDownEvent, w, cx| { r.table.key(e, w, cx); }))
            .child(picker("find", &self.field, 200., found, false, &self.popups, on(move |i, _, cx| c.update(cx, |r, _| r.opened.push(9000 + i))), w, cx))
            .child(self.table.heads(&cols, self.sort, on(move |s, _, cx| b.update(cx, |r, cx| { r.sort = s; cx.notify() }))).child(div().debug_selector(|| "heads-end".into()))).child(self.table.rows("rows", &cols, rows, w, cx)).child(self.popups.clone());
        woke_ui::look::panel(1., all)
    }
}
fn start(cx: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext) {
    cx.update(bind_keys);
    let (root, cx) = cx.add_window_view(Root::new);
    cx.simulate_resize(size(px(400.), px(400.)));
    cx.run_until_parked();
    (root, cx)
}
fn picked(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<usize> { root.read_with(cx, |r, _| r.table.picked()) }

#[gpui::test]
fn only_what_is_in_sight_is_made(cx: &mut TestAppContext) {
    let (root, cx) = start(cx);
    let made = root.read_with(cx, |r, _| r.made.borrow().clone());
    assert!(made.contains(&0) && made.len() < 20, "{made:?}");
    let at = cx.debug_bounds("value-1").unwrap().center();
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.simulate_event(ScrollEvent { position: at, delta: ScrollDelta::Pixels(point(px(0.), px(-34_000.))), ..Default::default() });
    cx.run_until_parked();
    let made = root.read_with(cx, |r, _| r.made.borrow().clone());
    assert!(made.contains(&1003) && made.len() < 20, "two rows are 68 tall: {made:?}");
    // Rows stand where they are told to be.
    let place = root.read_with(cx, |r, _| r.table.place(1003)).unwrap();
    assert!(place.contains(&cx.debug_bounds("value-1003").unwrap().center()), "{place:?}");
}
#[gpui::test]
fn the_keys_and_a_click(cx: &mut TestAppContext) {
    let (root, cx) = start(cx);
    root.update_in(cx, |r, w, cx| w.focus(&r.focus, cx));
    cx.simulate_keystrokes("down down down enter");
    assert_eq!(picked(&root, cx), Some(3), "the head of the day is passed over");
    cx.simulate_keystrokes("up up up up");
    assert_eq!(picked(&root, cx), Some(1));
    // Far down, the picked row is kept in sight.
    for _ in 0..30 { cx.simulate_keystrokes("down") }
    cx.run_until_parked();
    let (place, all) = root.read_with(cx, |r, _| (r.table.place(31).unwrap(), px(400.)));
    assert!(place.bottom() <= all && place.top() > px(0.), "{place:?}");
    let at = cx.debug_bounds("value-30").unwrap().center();
    cx.simulate_click(at, Modifiers::default());
    assert_eq!(picked(&root, cx), Some(30));
    root.update(cx, |r, cx| { assert_eq!(r.opened, [3, 30]); r.count = 2; cx.notify() });
    cx.run_until_parked();
    assert_eq!(picked(&root, cx), None);
    root.update(cx, |r, cx| { r.count = 0; cx.notify() });
    cx.run_until_parked();
    cx.simulate_keystrokes("down up enter");
    assert_eq!(picked(&root, cx), None);
}
#[gpui::test]
fn what_is_picked_stays_picked_in_another_order(cx: &mut TestAppContext) {
    let (root, cx) = start(cx);
    let give = |cx: &mut VisualTestContext, keys: &[&'static str]| { root.update(cx, |r, cx| { (r.count, r.keys) = (keys.len(), Some(keys.to_vec())); cx.notify() }); cx.run_until_parked() };
    give(cx, &["", "a", "b", "c"]);
    root.update_in(cx, |r, w, cx| w.focus(&r.focus, cx));
    cx.simulate_keystrokes("down down");
    assert_eq!(picked(&root, cx), Some(2));
    give(cx, &["", "b", "c", "a"]);
    assert_eq!((picked(&root, cx), root.read_with(cx, |r, _| r.table.picked_key())), (Some(1), Some("b".into())));
    give(cx, &["", "x", "c", "a", "b"]);
    assert_eq!(picked(&root, cx), Some(4));
    give(cx, &["", "x", "c", "a", "y"]);
    assert_eq!(picked(&root, cx), None, "it's gone");
}
#[gpui::test]
fn the_bar_is_dragged(cx: &mut TestAppContext) {
    let (root, cx) = start(cx);
    let top = root.read_with(cx, |r, _| r.table.place(0)).unwrap().origin.y + px(4.);
    cx.simulate_mouse_move(point(px(396.), top), None, Modifiers::default());
    cx.simulate_mouse_down(point(px(396.), top), MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    cx.simulate_mouse_move(point(px(396.), px(1000.)), MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    root.read_with(cx, |r, _| assert!(r.made.borrow().contains(&4999)));
    cx.simulate_mouse_up(point(px(396.), px(1000.)), MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_move(point(px(396.), top), None, Modifiers::default());
    cx.run_until_parked();
    root.read_with(cx, |r, _| assert!(r.made.borrow().contains(&4999) && r.opened.is_empty(), "let go"));
}
/// A bar takes room beside the rows only while there is more than fits, and the heads go with them.
#[gpui::test]
fn the_heads_stay_over_their_columns(cx: &mut TestAppContext) {
    let (root, cx) = start(cx);
    let ends = |cx: &mut VisualTestContext| [cx.debug_bounds("value-1").unwrap().right(), cx.debug_bounds("heads-end").unwrap().right()].map(f32::from);
    let gap = |[row, head]: [f32; 2]| head - row;
    let long = ends(cx);
    // The room is given back with the frame it asked for, which a test has to draw itself.
    for _ in 0..2 { root.update(cx, |r, cx| { r.count = 3; cx.notify() }); cx.run_until_parked() }
    let short = ends(cx);
    assert_eq!((short[0] - long[0], gap(long)), (f32::from(woke_ui::look::BAR), gap(short)), "{long:?} {short:?}");
    // There is no bar to press where one was.
    let top = root.read_with(cx, |r, _| r.table.place(1)).unwrap().center().y;
    cx.simulate_click(point(px(396.), top), Modifiers::default());
    assert_eq!(picked(&root, cx), Some(1));
}
/// A list of rows that are only made in sight has one too, and it goes to the last row.
#[gpui::test]
fn the_bar_of_a_long_list_is_dragged(cx: &mut TestAppContext) {
    struct Long(gpui::ListState, Rc<RefCell<Vec<usize>>>);
    impl Render for Long {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let made = self.1.clone();
            made.borrow_mut().clear();
            let row = move |i: usize, _: &mut Window, _: &mut gpui::App| { made.borrow_mut().push(i); div().h(px(if i % 2 == 0 { 40. } else { 28. })).w_full().child("row").into_any_element() };
            woke_ui::look::panel(1., div().size_full().flex().flex_col().child(gpui::list(self.0.clone(), row).flex_1().min_h_0()))
        }
    }
    let state = gpui::ListState::new(0, gpui::ListAlignment::Top, px(50.));
    state.reset_with_uniform_height(900, px(20.));
    let (root, cx) = cx.add_window_view(|_, _| Long(state.clone(), Rc::default()));
    cx.simulate_resize(size(px(400.), px(400.)));
    cx.run_until_parked();
    assert_eq!(state.viewport_bounds().size.width, px(400.) - woke_ui::look::BAR);
    cx.simulate_mouse_move(point(px(396.), px(4.)), None, Modifiers::default());
    cx.simulate_mouse_down(point(px(396.), px(4.)), MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    // The rows turn out taller than was thought: a little more is needed to get to the end.
    for y in [900., 901., 902.] { cx.simulate_mouse_move(point(px(396.), px(y)), MouseButton::Left, Modifiers::default()); cx.run_until_parked() }
    root.read_with(cx, |r, _| assert!(r.1.borrow().contains(&899), "{:?}", r.1.borrow()));
    cx.simulate_mouse_up(point(px(396.), px(902.)), MouseButton::Left, Modifiers::default());
    state.reset_with_uniform_height(3, px(20.));
    for _ in 0..2 { root.update(cx, |_, cx| cx.notify()); cx.run_until_parked() }
    assert_eq!(state.viewport_bounds().size.width, px(400.), "all of it is in sight");
}
#[gpui::test]
fn the_item_finder(cx: &mut TestAppContext) {
    let (root, cx) = start(cx);
    root.update_in(cx, |r, w, cx| { let at = r.field.read(cx).focus_handle(cx); w.focus(&at, cx) });
    cx.simulate_input("divine");
    cx.run_until_parked();
    root.read_with(cx, |r, cx| assert!(r.popups.read(cx).is_open("find")));
    cx.simulate_keystrokes("down down enter");
    cx.run_until_parked();
    root.read_with(cx, |r, cx| assert!(r.opened == [9001] && !r.popups.read(cx).any() && r.table.picked().is_none(), "{:?}", r.opened));
}
