//! A tool's real window off screen, on Linux with no display: for a tool's own
//! example, `#[path = "../../window/examples/stage/mod.rs"] mod stage;`. It's
//! worked with the mouse and the keys, and drawn to pictures.
#![allow(dead_code)]
use gpui::{prelude::*, *};
use serde_json::Value;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use woke_ui::places;
use woke_window::{Told, Windows};

pub struct Stage { pub all: Entity<Windows>, pub order: Vec<i64>, pub entries: Vec<Value>, pub told: Vec<Told>, /** Over the windows: the icons of the dock. */ pub over: Option<AnyView> }
impl Render for Stage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // The pages of other sites go where their panes are, as the app does it.
        woke_window::site::begin();
        let me = self.all.clone();
        let places = canvas(|_, _, _| (), move |_, _, w, cx| w.defer(cx, move |w, cx| {
            let at = woke_window::site::placed(me.read(cx), |_| woke_window::site::Front { at: vec![], named: vec![] }, w.scale_factor(), cx);
            woke_window::site::place(&at, cx)
        })).size_0();
        let all = self.all.read(cx);
        div().size_full().bg(woke_ui::look::Look::behind(0x0b0b0b)).children(self.order.iter().filter_map(|id| all.frame(*id).cloned())).children(self.over.clone()).child(places)
    }
}

pub struct Run { cx: HeadlessAppContext, win: WindowHandle<Stage>, out: PathBuf, pub tag: String }
impl Run {
    /// `add`: puts the tool's windows in. `entries`: theirs in the settings.
    pub fn new(out: PathBuf, tag: &str, poe2: bool, screen: (f32, f32), entries: Vec<Value>, add: impl FnOnce(&mut Windows)) -> Run {
        std::fs::create_dir_all(&out).unwrap();
        places::on();
        let assets = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../out/assets");
        let text = Arc::new(gpui_renderer_wgpu::CosmicTextSystem::new("IBM Plex Sans"));
        let mut cx = HeadlessAppContext::with_platform(text, Arc::new(()), gpui_platform::current_headless_renderer);
        cx.allow_parking();
        cx.update(|cx| { woke_ui::init(&assets, cx); woke_ui::look::set(woke_ui::look::Look::from_env(), cx); cx.set_reduce_motion(true) });
        let win = cx.open_window(size(px(screen.0), px(screen.1)), |w, cx| {
            let all = cx.new(|_| { let mut a = Windows::new(poe2); add(&mut a); a });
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
                Stage { all, order: vec![], told: vec![], entries, over: None }
            })
        }).unwrap();
        let mut r = Run { cx, win, out, tag: tag.into() };
        // In front, or no box hears that it was left.
        r.with(|s, w, cx| { w.activate_window(); s.all.update(cx, |a, cx| a.see(true, cx)) });
        r
    }
    pub fn with<R>(&mut self, f: impl FnOnce(&mut Stage, &mut Window, &mut Context<Stage>) -> R) -> R { let r = self.win.update(&mut self.cx, f).unwrap(); self.cx.run_until_parked(); r }
    fn raw(&mut self, f: impl FnOnce(&mut Window, &mut App)) { let w: AnyWindowHandle = self.win.into(); self.cx.update(|cx| w.update(cx, |_, w, cx| { w.draw(cx).clear(cx); f(w, cx) }).unwrap()); self.cx.run_until_parked() }
    /// How long one drawing of it all takes, of parts that changed or not.
    pub fn draw_time(&mut self) -> Duration { let mut t = Duration::ZERO; self.raw(|w, cx| { w.refresh(); let at = Instant::now(); w.draw(cx).clear(cx); t = at.elapsed() }); t }
    /// Lets what other threads have said reach the window.
    pub fn settle(&mut self) { for _ in 0..3 { std::thread::sleep(Duration::from_millis(30)); self.cx.advance_clock(Duration::from_millis(20)); self.cx.run_until_parked(); self.raw(|w, _| w.refresh()) } }
    /// So much later, for what runs by the clock.
    pub fn later(&mut self, by: Duration) { self.cx.advance_clock(by); self.settle() }
    /// The areas and the words on the screen, as a Windows test gets them.
    pub fn places(&mut self) -> [Vec<places::Place>; 2] {
        // Measured pictures of a window need a second look.
        for _ in 0..3 { self.raw(|w, cx| { w.refresh(); let _ = places::taken(); w.draw(cx).clear(cx); }); }
        places::taken()
    }
    pub fn all(&mut self, name: &str) -> Vec<Bounds<Pixels>> {
        let scale = self.with(|_, w, _| w.scale_factor());
        let [areas, words] = self.places();
        areas.iter().chain(&words).filter(|a| a.0 == name).map(|(_, b)| { let at = |i: usize| px(b[i] as f32 / scale); Bounds::new(point(at(0), at(1)), size(at(2), at(3))) }).collect()
    }
    /// What the app itself says of its places in a test, `overlay where {...}`, in real pixels.
    pub fn told(&mut self) -> String {
        for _ in 0..2 { self.raw(|w, cx| { w.refresh(); let _ = places::taken(); w.draw(cx).clear(cx); }) }
        let [areas, words] = places::taken();
        serde_json::json!({ "areas": areas, "words": words }).to_string()
    }
    /// Real pixels to the window's own.
    pub fn from_real(&mut self, x: f32, y: f32) -> Point<Pixels> { let z = self.with(|_, w, _| w.scale_factor()); point(px(x / z), px(y / z)) }
    /// All that can be asked for now.
    pub fn names(&mut self) -> Vec<String> { self.raw(|w, cx| { w.refresh(); let _ = places::taken(); w.draw(cx).clear(cx); }); let [areas, words] = places::taken(); areas.into_iter().chain(words).map(|a| a.0.to_string()).collect() }
    /// What is called that, as last drawn: the last of those is the one on top.
    pub fn find(&mut self, name: &str) -> Option<Bounds<Pixels>> { self.all(name).pop() }
    /// Whether any thing's name starts so.
    pub fn any(&mut self, start: &str) -> bool { let _ = self.all(""); let _ = places::taken(); self.raw(|w, cx| { w.refresh(); w.draw(cx).clear(cx); }); places::taken()[0].iter().any(|a| a.0.starts_with(start)) }
    /// Whether it's there, drawing once, and how long that drawing took: for timing.
    pub fn once(&mut self, name: &str) -> (bool, Duration) {
        let w: AnyWindowHandle = self.win.into();
        let took = self.cx.update(|cx| w.update(cx, |_, w, cx| { let _ = places::taken(); w.refresh(); let t = Instant::now(); w.draw(cx).clear(cx); t.elapsed() }).unwrap());
        (places::taken().iter().flatten().any(|a| a.0 == name), took)
    }
    pub fn at(&mut self, name: &str) -> Bounds<Pixels> { self.find(name).unwrap_or_else(|| panic!("{}: no \"{name}\"", self.tag)) }
    /// Waits for it, 5 s at most.
    pub fn wait(&mut self, name: &str) -> Bounds<Pixels> {
        let end = Instant::now() + Duration::from_secs(5);
        loop { self.settle(); if let Some(b) = self.find(name) { return b } assert!(Instant::now() < end, "{}: \"{name}\" never came", self.tag) }
    }
    pub fn gone(&mut self, name: &str) {
        let end = Instant::now() + Duration::from_secs(5);
        loop { self.settle(); if self.find(name).is_none() { return } assert!(Instant::now() < end, "{}: \"{name}\" stayed", self.tag) }
    }
    pub fn hover(&mut self, p: Point<Pixels>) { self.hover_with(p, Modifiers::default()) }
    pub fn hover_with(&mut self, p: Point<Pixels>, modifiers: Modifiers) { self.raw(|w, cx| { w.dispatch_event(PlatformInput::MouseMove(MouseMoveEvent { position: p, pressed_button: None, modifiers }), cx); w.draw(cx).clear(cx); }); }
    pub fn press(&mut self, button: MouseButton, p: Point<Pixels>, click_count: usize, modifiers: Modifiers) {
        self.hover(p);
        self.raw(|w, cx| {
            w.dispatch_event(PlatformInput::MouseDown(MouseDownEvent { button, position: p, modifiers, click_count, first_mouse: false }), cx);
            w.draw(cx).clear(cx);
            w.dispatch_event(PlatformInput::MouseUp(MouseUpEvent { button, position: p, modifiers, click_count }), cx);
        });
    }
    /// Notches of the wheel: up is more than nothing.
    pub fn wheel(&mut self, p: Point<Pixels>, by: f32) { self.hover(p); self.raw(|w, cx| { w.dispatch_event(PlatformInput::Scroll(ScrollEvent { position: p, delta: ScrollDelta::Lines(point(0., by)), ..Default::default() }), cx); }) }
    pub fn left(&mut self, p: Point<Pixels>) { self.press(MouseButton::Left, p, 1, Modifiers::default()) }
    pub fn click(&mut self, name: &str) { let p = self.at(name).center(); self.press(MouseButton::Left, p, 1, Modifiers::default()) }
    pub fn right(&mut self, name: &str) { let p = self.at(name).center(); self.press(MouseButton::Right, p, 1, Modifiers::default()) }
    pub fn right_at(&mut self, p: Point<Pixels>) { self.press(MouseButton::Right, p, 1, Modifiers::default()) }
    pub fn drag(&mut self, from: Point<Pixels>, to: Point<Pixels>) { self.hold(from, to); self.release(to) }
    /// Pressed there and moved here, still held.
    pub fn hold(&mut self, from: Point<Pixels>, to: Point<Pixels>) {
        let moved = |position, held| PlatformInput::MouseMove(MouseMoveEvent { position, pressed_button: held, modifiers: Default::default() });
        self.raw(|w, cx| {
            w.dispatch_event(moved(from, None), cx);
            w.draw(cx).clear(cx);
            w.dispatch_event(PlatformInput::MouseDown(MouseDownEvent { button: MouseButton::Left, position: from, modifiers: Default::default(), click_count: 1, first_mouse: false }), cx);
            w.draw(cx).clear(cx);
            for part in [0.3, 0.7, 1., 1.] { w.dispatch_event(moved(point(from.x + (to.x - from.x) * part, from.y + (to.y - from.y) * part), Some(MouseButton::Left)), cx); w.draw(cx).clear(cx); }
        });
    }
    pub fn release(&mut self, to: Point<Pixels>) { self.raw(|w, cx| { w.dispatch_event(PlatformInput::MouseUp(MouseUpEvent { button: MouseButton::Left, position: to, modifiers: Default::default(), click_count: 1 }), cx); }) }
    pub fn key(&mut self, k: &'static str) { self.key_down(k); self.raw(|w, cx| { w.dispatch_event(PlatformInput::KeyUp(KeyUpEvent { keystroke: Keystroke::parse(k).unwrap() }), cx); }) }
    fn key_down(&mut self, k: &'static str) { self.raw(|w, cx| { w.dispatch_keystroke(Keystroke { key_char: (k.chars().count() == 1).then(|| k.into()), ..Keystroke::parse(k).unwrap() }, cx); }) }
    pub fn open(&mut self, i: usize, to: Option<Value>) { self.open_now(i, to); self.settle() }
    /// Without the wait after it: for timing.
    pub fn open_now(&mut self, i: usize, to: Option<Value>) { self.with(|s, w, cx| { let e = s.entries[i].clone(); assert!(s.all.update(cx, |a, cx| a.open(&e, to.as_ref(), Duration::ZERO, w, cx))) }) }
    pub fn back(&mut self, id: i64) -> bool { self.with(|s, w, cx| s.all.clone().update(cx, |a, cx| a.back_out(id, w, cx))) }
    /// As big and where that window is drawn now.
    /// All it covers: what a page behind it makes way for.
    #[allow(dead_code)]
    pub fn covers(&mut self, id: i64) -> Vec<Bounds<Pixels>> { self.with(|s, _, cx| s.all.read(cx).frame(id).unwrap().read(cx).covers(cx).collect()) }
    pub fn place(&mut self, id: i64) -> Bounds<Pixels> { let _ = self.find("title"); self.with(|s, _, cx| s.all.read(cx).frame(id).unwrap().read(cx).place(cx).0) }
    /// Down over all rows of the window in front and Up again: says which, and fails when one is passed over or stays out of sight.
    /// Not while something is typed in or a menu is open: the keys are theirs then. Nor in the middle of a drag: the list would scroll under it.
    pub fn arrows(&mut self, name: &str) {
        let id = self.with(|s, w, cx| {
            if cx.has_active_drag() || woke_ui::parts::reach::typing(w) || woke_ui::parts::popup::any_open(cx) { return None }
            let (id, had) = (*s.order.last()?, w.focused(cx));
            s.all.read_with(cx, |a, cx| a.focus(id, cx)).iter().for_each(|f| w.focus(f, cx));
            Some((id, had))
        });
        let Some((id, had)) = id else { return };
        let now = |r: &mut Run| { r.settle(); let rows = r.with(|_, w, _| w.arrow_rows()); (rows.iter().position(|x| x.1), rows, r.with(|_, w, cx| w.focused(cx))) };
        self.key("down");
        let (mut at, mut rows, mut has) = now(self);
        let mut went = vec![];
        while let Some(i) = at {
            let (b, seen) = (rows[i].0, self.place(id));
            assert!(b.top() >= seen.top() - px(1.) && b.bottom() <= seen.bottom() + px(1.), "{} {name}: row {i} of {} is out of sight: {b:?} in {seen:?}", self.tag, rows.len());
            let scale = self.with(|_, w, _| w.scale_factor());
            let near = |p: &places::Place| (0..2).all(|k| (p.1[k] as f32 / scale - f32::from(if k == 0 { b.left() } else { b.top() })).abs() < 1.5);
            went.push(self.places()[0].iter().find(|p| near(p)).map_or("?".to_string(), |p| p.0.to_string()));
            self.key("down");
            let was = has.take();
            (at, rows, has) = now(self);
            // By what has the keyboard: a long list draws only what is near, so a row's number changes.
            if has == was || went.len() > 400 { break }
        }
        println!("arrows {} {name}: {} {}", self.tag, went.len(), went.join(" "));
        for _ in 1..went.len() { self.key("up") }
        if !went.is_empty() { assert_eq!(now(self).0, Some(0), "{} {name}: Up goes back to the first", self.tag) }
        // As it was: what comes next goes by where the keyboard is.
        self.with(|_, w, cx| match &had { Some(f) => w.focus(f, cx), None => w.blur(cx) });
        self.settle();
    }
    pub fn shot(&mut self, name: &str) {
        self.settle();
        if std::env::var_os("WOKE_ARROWS").is_some() { self.arrows(name) }
        let all = self.cx.capture_screenshot(self.win.into()).unwrap();
        // The windows and what lies over them, not the empty game round them.
        let ground = *all.get_pixel(0, 0);
        let (mut x, mut y) = ((all.width(), 0), (all.height(), 0));
        for (px, py, p) in all.enumerate_pixels() { if *p != ground { x = (x.0.min(px), x.1.max(px + 1)); y = (y.0.min(py), y.1.max(py + 1)) } }
        let all = if x.0 < x.1 { image::imageops::crop_imm(&all, x.0, y.0, x.1 - x.0, y.1 - y.0).to_image() } else { all };
        all.save(self.out.join(format!("{name}-{}.png", self.tag))).unwrap();
    }
}
