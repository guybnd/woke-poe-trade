//! Draws the frame every tool stands in, off screen, with a made-up tool in it,
//! and works it with the mouse and the keys: `window <out folder>`. On Linux,
//! with no display. A step that finds nothing, or does nothing, fails it.
#[cfg(not(target_os = "linux"))]
fn main() {}
#[cfg(target_os = "linux")]
fn main() { linux::main() }
#[cfg(target_os = "linux")]
mod stage;
#[cfg(target_os = "linux")]
mod linux {
use super::stage::Run;
use gpui::{prelude::*, *};
use serde_json::{Value, json};
use std::path::PathBuf;
use woke_ui::parts::bits::{empty, icon_button};
use woke_ui::parts::look::*;
use woke_ui::parts::on;
use woke_ui::parts::search::search;
use woke_ui::places::Placed as _;
use woke_ui::text_input::Field;
use woke_window::{Age, At, Body, Head, Say, Spec, Tall, Told};

const SCREEN: (f32, f32) = (1280., 800.);

/// A list with a search box, as most tools are.
struct Offers<const N: usize> { find: Entity<Field>, focus: FocusHandle, at: At, busy: bool, detail: bool }
impl<const N: usize> EventEmitter<Say> for Offers<N> {}
impl<const N: usize> Focusable for Offers<N> { fn focus_handle(&self, _: &App) -> FocusHandle { self.focus.clone() } }
impl<const N: usize> Body for Offers<N> {
    const KIND: &'static str = if N == 0 { "offers" } else { "runs" };
    const PIN: bool = N == 0;
    fn spec(_: bool) -> Spec {
        if N == 0 { Spec { title: "Offers and sales", picture: Some("/images/chaos.png"), width: 520., tall: Tall::Fits(0.6), least: (280., 200.) } }
        else { Spec { title: "Boss runs", picture: None, width: 300., tall: Tall::Px(260.), least: (200., 120.) } }
    }
    fn head(&mut self, _: &mut Window, _: &mut Context<Self>) -> Head {
        if N == 1 { return Head::default() }
        Head {
            lights: vec![(UP, "Following your chat".into())], busy: self.busy, hotkey: Some("Alt + O".into()),
            updated: Some((woke_base::time::now_ms() - 40 * 60_000, Age::default())),
            keys: vec![("Ctrl + click", "Invites the buyer"), ("/", "Search")],
            buttons: vec![icon_button("again", '\u{f021}', "Refresh").into_any_element()], ..Head::default()
        }
    }
    fn go(&mut self, to: &Value, _: &mut Window, _: &mut Context<Self>) { self.detail = to["tab"] == "detail" }
    fn back_out(&mut self, _: &mut Window, _: &mut Context<Self>) -> bool { std::mem::take(&mut self.detail) }
    fn search_box(&self) -> Option<Entity<Field>> { Some(self.find.clone()) }
}
impl<const N: usize> Offers<N> {
    fn new(at: At, w: &mut Window, cx: &mut Context<Self>) -> Self { Offers { find: cx.new(|cx| Field::new("Search offers", w, cx)), focus: cx.focus_handle(), at, busy: false, detail: false } }
}
impl<const N: usize> Render for Offers<N> {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = div().flex().flex_col().flex_1().min_h_0();
        if N == 1 { return body.child(empty("No runs yet: kill a boss.")) }
        let names = if self.at.poe2 { ["Divine Orb", "Greater Jeweller's Orb", "Perfect Exalted Orb", "Omen of Whittling"] } else { ["Divine Orb", "Mageblood", "Exalted Orb", "Screaming Invitation"] };
        body.child(div().flex().p(px(8.)).child(search(&self.find, 0., w, cx)))
            .child(div().id("list").flex().flex_col().flex_1().min_h_0().overflow_y_scroll().children(names.iter().map(|n| {
                div().placed(*n).flex().items_center().px(px(10.)).py(px(6.)).border_b_1().border_color(LINE).child(div().flex_1().child(*n)).child(div().text_color(DIM).child("2 div"))
                    .cursor_pointer().on_click(cx.listener(|_, _, _, cx| cx.emit(Say::Note("Offer removed".into(), Some(on(|(), _: &mut Window, _: &mut App| println!("undone")))))))
            })))
    }
}

pub fn main() {
    let out = PathBuf::from(std::env::args().nth(1).expect("window <out folder>"));
    for poe2 in [false, true] {
        let entries = vec![json!({ "wmId": 1, "wmType": "offers", "wmWants": "show", "anchor": { "pos": "tl", "x": 30, "y": 15 } }), json!({ "wmId": 2, "wmType": "runs", "wmWants": "show", "anchor": { "pos": "br", "x": 80, "y": 80 } })];
        let mut r = Run::new(out.clone(), if poe2 { "poe2" } else { "poe1" }, poe2, SCREEN, entries, |a| { a.add(Offers::<0>::new); a.add(Offers::<1>::new) });
        steps(&mut r);
        println!("{}: all steps", r.tag);
        std::mem::forget(r);
    }
    std::process::exit(0);
}

/// Its title, beside what stands in it.
fn bar_of(at: Bounds<Pixels>) -> Point<Pixels> { at.origin + point(px(60.), px(20.)) }
fn drag(r: &mut Run, from: Point<Pixels>, by: (f32, f32)) { r.drag(from, from + point(px(by.0), px(by.1))) }

fn steps(r: &mut Run) {
    r.open(0, None);
    r.shot("one");
    let first = r.place(1);
    // By its title bar.
    let title = r.at("title").center();
    drag(r, title - point(px(150.), px(0.)), (100., 60.));
    let moved = r.place(1);
    assert_eq!(moved.origin, first.origin + point(px(100.), px(60.)));
    assert_eq!(moved.size, first.size);
    // Wider by its right edge, then as it was.
    drag(r, point(moved.right() - px(2.), moved.center().y), (120., 0.));
    assert_eq!(r.place(1).size.width, moved.size.width + px(120.));
    r.press(MouseButton::Right, moved.origin + point(px(60.), px(20.)), 1, Modifiers::default());
    r.shot("menu");
    r.click("Reset size");
    assert_eq!(r.place(1).size, moved.size);
    // To its bar and back, by a double click and by the button.
    let title = r.at("title").center();
    r.press(MouseButton::Left, title - point(px(100.), px(0.)), 2, Modifiers::default());
    r.shot("small");
    assert!(r.place(1).size.height < px(50.));
    r.click("small");
    assert_eq!(r.place(1), moved);
    r.click("pin");
    r.shot("pinned");
    r.with(|s, _, cx| assert!(s.entries[0]["pinned"] == true && s.entries[0]["wmFlags"] == json!([]) && s.all.read(cx).any_stays(cx)));
    // Too narrow for the crest.
    drag(r, point(moved.right() - px(2.), moved.center().y), (-150., 0.));
    r.shot("tight");
    drag(r, point(moved.right() - px(152.), moved.center().y), (150., 0.));
    assert_eq!(r.place(1), moved);
    // A row, and its Undo by the button.
    r.click("Divine Orb");
    r.shot("note");
    // So few rows: it stands below them, not on one, and above the window at the foot of the screen.
    let (note, at) = (r.at("note"), r.place(1));
    assert!(note.top() >= at.bottom(), "{note:?} {at:?}");
    // Its border too.
    let covers = r.covers(1);
    assert!(covers.len() == 2 && covers[0] == at && covers[1].left() < note.left() && covers[1].bottom() > note.bottom(), "{covers:?} {note:?}");
    drag(r, bar_of(at), (0., SCREEN.1 - f32::from(at.bottom()) - 5.));
    let (note, low) = (r.at("note"), r.place(1));
    assert!(note.bottom() <= low.top() && note.top() >= px(0.), "{note:?} {low:?}");
    r.shot("note-above");
    drag(r, bar_of(low), (0., f32::from(at.top() - low.top())));
    assert_eq!(r.place(1), at);
    r.click("note-undo");
    assert!(r.find("note").is_none());
    // "/" goes to the box, Escape out of the detail only.
    r.key("/");
    r.key("d");
    assert!(r.with(|s, w, cx| s.all.read(cx).frame(1).is_some() && w.context_stack().iter().any(|c| c.contains("Field"))));
    r.shot("find");
    r.open(0, Some(json!({ "tab": "detail" })));
    let back = |r: &mut Run| r.back(1);
    assert!(back(r) && !back(r));
    // The points it's held by: one pressed holds it there, and it stays where it was.
    let at = r.place(1);
    r.press(MouseButton::Right, at.origin + point(px(60.), px(20.)), 1, Modifiers::default());
    r.click("Choose anchor corner");
    r.shot("holds");
    r.click("br");
    assert_eq!(r.with(|s, _, _| s.entries[0]["anchor"]["pos"].clone()), "br");
    let now = r.place(1);
    assert!((now.origin.x - at.origin.x).abs() < px(1.) && (now.origin.y - at.origin.y).abs() < px(1.), "{at:?} {now:?}");
    assert!(back(r));
    // Two of them: the one pressed comes to the front.
    r.open(1, None);
    assert_eq!(r.with(|s, _, _| s.order.clone()), [1, 2]);
    r.with(|s, _, cx| s.all.update(cx, |a, cx| a.next_time(2, "Alt + B".into(), "from the game", cx)));
    r.shot("two");
    r.press(MouseButton::Left, now.origin + point(px(80.), px(20.)), 1, Modifiers::default());
    assert_eq!(r.with(|s, _, _| s.order.clone()), [2, 1]);
    // Its gear.
    r.click("settings");
    assert!(r.with(|s, _, _| s.told.contains(&Told::Settings(1))));
    // Shut by its X: gone, and told.
    r.click("close");
    assert!(r.with(|s, _, cx| !s.all.read(cx).is_open(1) && s.told.contains(&Told::Shut { id: 1, undo: false })));
    // Opened again it stands where it was left.
    r.open(0, None);
    r.with(|s, _, _| s.order = vec![1, 2]);
    assert_eq!(r.place(1), now);
}
}
