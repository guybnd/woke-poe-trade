//! Draws the frame every tool stands in, off screen, with a made-up tool in it,
//! and works it with the mouse and the keys: `window <out folder>`. On Linux,
//! with no display. A step that finds nothing, or does nothing, fails it.
#[cfg(not(target_os = "linux"))]
fn main() {}
#[cfg(target_os = "linux")]
fn main() { linux::main() }
#[cfg(target_os = "linux")]
mod linux {
use gpui::{prelude::*, *};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use woke_ui::parts::bits::{empty, icon_button};
use woke_ui::parts::look::*;
use woke_ui::parts::on;
use woke_ui::parts::search::search;
use woke_ui::places::{self, Placed as _};
use woke_ui::text_input::Field;
use woke_window::{Age, At, Body, Head, Say, Spec, Tall, Told, Windows};

const SCREEN: (f32, f32) = (1280., 800.);

/// A list with a search box, as most tools are.
struct Offers<const N: usize> { find: Entity<Field>, focus: FocusHandle, at: At, busy: bool, detail: bool }
impl<const N: usize> EventEmitter<Say> for Offers<N> {}
impl<const N: usize> Focusable for Offers<N> { fn focus_handle(&self, _: &App) -> FocusHandle { self.focus.clone() } }
impl<const N: usize> Body for Offers<N> {
    const KIND: &'static str = if N == 0 { "offers" } else { "runs" };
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

struct Stage { all: Entity<Windows>, order: Vec<i64>, entries: Vec<Value>, told: Vec<Told> }
impl Render for Stage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let all = self.all.read(cx);
        div().size_full().bg(rgb(0x2b3138)).children(self.order.iter().filter_map(|id| all.frame(*id).cloned()))
    }
}

type Cx = HeadlessAppContext;
struct Run { cx: Cx, win: WindowHandle<Stage>, out: PathBuf, tag: &'static str }
impl Run {
    fn with<R>(&mut self, f: impl FnOnce(&mut Stage, &mut Window, &mut Context<Stage>) -> R) -> R { let r = self.win.update(&mut self.cx, f).unwrap(); self.cx.run_until_parked(); r }
    fn raw(&mut self, f: impl FnOnce(&mut Window, &mut App)) { let w: AnyWindowHandle = self.win.into(); self.cx.update(|cx| w.update(cx, |_, w, cx| { w.draw(cx).clear(cx); f(w, cx) }).unwrap()); self.cx.run_until_parked() }
    /// The middle of what is called that, as last drawn: the last of those is the one on top.
    fn find(&mut self, name: &str) -> Option<Point<Pixels>> {
        let (mut at, scale) = (None, self.with(|_, w, _| w.scale_factor()));
        // Measured pictures of a window need a second look.
        for _ in 0..3 { self.raw(|w, cx| { w.refresh(); let _ = places::taken(); w.draw(cx).clear(cx); }); }
        let [areas, words] = places::taken();
        if let Some((_, b)) = areas.iter().chain(&words).rfind(|a| a.0 == name) { at = Some(point(px((b[0] as f32 + b[2] as f32 / 2.) / scale), px((b[1] as f32 + b[3] as f32 / 2.) / scale))) }
        at
    }
    fn at(&mut self, name: &str) -> Point<Pixels> { self.find(name).unwrap_or_else(|| panic!("{}: no \"{name}\"", self.tag)) }
    fn press(&mut self, button: MouseButton, p: Point<Pixels>, click_count: usize) {
        self.raw(|w, cx| {
            w.dispatch_event(PlatformInput::MouseMove(MouseMoveEvent { position: p, pressed_button: None, modifiers: Default::default() }), cx);
            w.draw(cx).clear(cx);
            w.dispatch_event(PlatformInput::MouseDown(MouseDownEvent { button, position: p, modifiers: Default::default(), click_count, first_mouse: false }), cx);
            w.draw(cx).clear(cx);
            w.dispatch_event(PlatformInput::MouseUp(MouseUpEvent { button, position: p, modifiers: Default::default(), click_count }), cx);
        });
    }
    fn click(&mut self, name: &str) { let p = self.at(name); self.press(MouseButton::Left, p, 1) }
    fn drag(&mut self, from: Point<Pixels>, by: (f32, f32)) {
        self.raw(|w, cx| {
            let to = from + point(px(by.0), px(by.1));
            let moved = |position, held| PlatformInput::MouseMove(MouseMoveEvent { position, pressed_button: held, modifiers: Default::default() });
            w.dispatch_event(moved(from, None), cx);
            w.draw(cx).clear(cx);
            w.dispatch_event(PlatformInput::MouseDown(MouseDownEvent { button: MouseButton::Left, position: from, modifiers: Default::default(), click_count: 1, first_mouse: false }), cx);
            w.draw(cx).clear(cx);
            w.dispatch_event(moved(to, Some(MouseButton::Left)), cx);
            w.draw(cx).clear(cx);
            w.dispatch_event(PlatformInput::MouseUp(MouseUpEvent { button: MouseButton::Left, position: to, modifiers: Default::default(), click_count: 1 }), cx);
        });
    }
    fn key(&mut self, k: &'static str) { self.raw(|w, cx| { w.dispatch_keystroke(Keystroke { key_char: (k.len() == 1).then(|| k.into()), ..Keystroke::parse(k).unwrap() }, cx); }) }
    /// As big and where the first window is drawn now.
    fn place(&mut self) -> Bounds<Pixels> { let _ = self.find("title"); self.with(|s, _, cx| { let id = s.order[0]; s.all.read(cx).frame(id).unwrap().read(cx).place(cx).0 }) }
    fn open(&mut self, i: usize, to: Option<Value>) { self.with(|s, w, cx| { let e = s.entries[i].clone(); assert!(s.all.update(cx, |a, cx| a.open(&e, to.as_ref(), Duration::ZERO, w, cx))) }) }
    fn shot(&mut self, name: &str) {
        for _ in 0..3 { self.raw(|w, _| w.refresh()); std::thread::sleep(Duration::from_millis(30)); self.cx.advance_clock(Duration::from_millis(20)); self.cx.run_until_parked() }
        self.cx.capture_screenshot(self.win.into()).unwrap().save(self.out.join(format!("{name}-{}.png", self.tag))).unwrap();
    }
}

pub fn main() {
    let out = PathBuf::from(std::env::args().nth(1).expect("window <out folder>"));
    std::fs::create_dir_all(&out).unwrap();
    let assets = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../out/assets");
    places::on();
    for poe2 in [false, true] {
        let text = Arc::new(gpui_renderer_wgpu::CosmicTextSystem::new("IBM Plex Sans"));
        let mut cx = HeadlessAppContext::with_platform(text, Arc::new(()), gpui_platform::current_headless_renderer);
        cx.allow_parking();
        cx.update(|cx| { woke_ui::init(&assets, cx); cx.set_reduce_motion(true) });
        let win = cx.open_window(size(px(SCREEN.0), px(SCREEN.1)), |w, cx| {
            let all = cx.new(|_| { let mut a = Windows::new(poe2); a.add(Offers::<0>::new); a.add(Offers::<1>::new); a });
            cx.new(|cx| {
                cx.subscribe(&all, |s: &mut Stage, all, e: &Told, cx| {
                    s.told.push(*e);
                    match *e {
                        Told::Front(id) => { s.order.retain(|o| *o != id); s.order.push(id) }
                        Told::Kept(id) => { if let Some(x) = s.entries.iter_mut().find(|x| x["wmId"] == id) { all.read(cx).keep(id, x, cx) } }
                        _ => {}
                    }
                    cx.notify();
                }).detach();
                // As the app does.
                cx.on_focus_lost(w, |s: &mut Stage, w, cx| if let Some(id) = s.order.last() { s.all.read_with(cx, |a, cx| a.focus(*id, cx)).iter().for_each(|f| w.focus(f, cx)) }).detach();
                Stage { all, order: vec![], told: vec![], entries: vec![json!({ "wmId": 1, "wmType": "offers", "wmWants": "show", "anchor": { "pos": "tl", "x": 30, "y": 15 } }), json!({ "wmId": 2, "wmType": "runs", "wmWants": "show", "anchor": { "pos": "br", "x": 80, "y": 80 } })] }
            })
        }).unwrap();
        let mut r = Run { cx, win, out: out.clone(), tag: if poe2 { "poe2" } else { "poe1" } };
        r.with(|s, _, cx| s.all.update(cx, |a, cx| a.see(true, cx)));
        steps(&mut r);
        println!("{}: all steps", r.tag);
        std::mem::forget(r);
    }
    std::process::exit(0);
}

fn steps(r: &mut Run) {
    r.open(0, None);
    r.shot("one");
    let first = r.place();
    // By its title bar.
    let title = r.at("title");
    r.drag(title - point(px(150.), px(0.)), (100., 60.));
    let moved = r.place();
    assert_eq!(moved.origin, first.origin + point(px(100.), px(60.)));
    assert_eq!(moved.size, first.size);
    // Wider by its right edge, then as it was.
    r.drag(point(moved.right() - px(2.), moved.center().y), (120., 0.));
    assert_eq!(r.place().size.width, moved.size.width + px(120.));
    r.press(MouseButton::Right, moved.origin + point(px(60.), px(20.)), 1);
    r.shot("menu");
    r.click("Reset size");
    assert_eq!(r.place().size, moved.size);
    // To its bar and back, by a double click and by the button.
    let title = r.at("title");
    r.press(MouseButton::Left, title - point(px(100.), px(0.)), 2);
    r.shot("small");
    assert!(r.place().size.height < px(50.));
    r.click("small");
    assert_eq!(r.place(), moved);
    // Too narrow for the crest.
    r.drag(point(moved.right() - px(2.), moved.center().y), (-150., 0.));
    r.shot("tight");
    r.drag(point(moved.right() - px(152.), moved.center().y), (150., 0.));
    assert_eq!(r.place(), moved);
    // A row, and its Undo by the button.
    r.click("Divine Orb");
    r.shot("note");
    r.click("note-undo");
    assert!(r.find("note").is_none());
    // "/" goes to the box, Escape out of the detail only.
    r.key("/");
    r.key("d");
    assert!(r.with(|s, w, cx| s.all.read(cx).frame(1).is_some() && w.context_stack().iter().any(|c| c.contains("Field"))));
    r.shot("find");
    r.open(0, Some(json!({ "tab": "detail" })));
    let back = |r: &mut Run| r.with(|s, w, cx| s.all.clone().update(cx, |a, cx| a.back_out(1, w, cx)));
    assert!(back(r) && !back(r));
    // The points it's held by: one pressed holds it there, and it stays where it was.
    let at = r.place();
    r.press(MouseButton::Right, at.origin + point(px(60.), px(20.)), 1);
    r.click("Choose anchor corner");
    r.shot("holds");
    r.click("br");
    assert_eq!(r.with(|s, _, _| s.entries[0]["anchor"]["pos"].clone()), "br");
    let now = r.place();
    assert!((now.origin.x - at.origin.x).abs() < px(1.) && (now.origin.y - at.origin.y).abs() < px(1.), "{at:?} {now:?}");
    assert!(back(r));
    // Two of them: the one pressed comes to the front.
    r.open(1, None);
    assert_eq!(r.with(|s, _, _| s.order.clone()), [1, 2]);
    r.with(|s, _, cx| s.all.update(cx, |a, cx| a.next_time(2, "Alt + B".into(), "from the game", cx)));
    r.shot("two");
    r.press(MouseButton::Left, now.origin + point(px(80.), px(20.)), 1);
    assert_eq!(r.with(|s, _, _| s.order.clone()), [2, 1]);
    // Shut by its X: gone, and told.
    r.click("close");
    assert!(r.with(|s, _, cx| !s.all.read(cx).is_open(1) && s.told.contains(&Told::Shut { id: 1, undo: false })));
    // Opened again it stands where it was left.
    r.open(0, None);
    r.with(|s, _, _| s.order = vec![1, 2]);
    assert_eq!(r.place(), now);
}
}
