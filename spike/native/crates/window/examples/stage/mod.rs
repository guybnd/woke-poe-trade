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

/// What this thread itself has used: a busy machine doesn't make it longer.
fn used() -> Duration {
    #[repr(C)] struct T(i64, i64);
    unsafe extern "C" { fn clock_gettime(id: i32, t: *mut T) -> i32; }
    let mut t = T(0, 0);
    unsafe { clock_gettime(3, &mut t) };
    Duration::new(t.0 as u64, t.1 as u32)
}

pub struct Stage { pub all: Entity<Windows>, pub order: Vec<i64>, pub entries: Vec<Value>, pub told: Vec<Told>, /** Over the windows: the icons of the dock. */ pub over: Option<AnyView> }
impl Render for Stage {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // The pages of other sites go where their panes are, as the app does it.
        woke_window::site::begin();
        let me = self.all.clone();
        let places = canvas(|_, _, _| (), move |_, _, w, cx| w.defer(cx, move |w, cx| {
            let at = woke_window::site::placed(me.read(cx), |_| woke_window::site::Front { at: vec![], named: vec![] }, w.scale_factor(), cx);
            woke_window::site::place(&at, cx)
        })).size_0();
        let all = self.all.read(cx);
        let windows = self.order.iter().filter_map(|id| Some(woke_ui::parts::moves::window(*id as u64, all.frame(*id)?.clone()))).collect();
        let windows = woke_ui::parts::moves::come_and_go("windows", windows, w, cx);
        div().size_full().bg(woke_ui::look::Look::behind(0x0b0b0b)).children(windows).children(self.over.clone()).child(places)
    }
}

pub struct Run { cx: HeadlessAppContext, win: WindowHandle<Stage>, out: PathBuf, pub tag: String, moved: usize, tried: std::collections::HashSet<String> }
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
        let mut r = Run { cx, win, out, tag: tag.into(), moved: 0, tried: Default::default() };
        // In front, or no box hears that it was left.
        r.with(|s, w, cx| { w.activate_window(); s.all.update(cx, |a, cx| a.see(true, cx)) });
        r
    }
    pub fn with<R>(&mut self, f: impl FnOnce(&mut Stage, &mut Window, &mut Context<Stage>) -> R) -> R { let r = self.win.update(&mut self.cx, f).unwrap(); self.cx.run_until_parked(); r }
    fn raw(&mut self, f: impl FnOnce(&mut Window, &mut App)) { let w: AnyWindowHandle = self.win.into(); self.cx.update(|cx| w.update(cx, |_, w, cx| { w.draw(cx).clear(cx); f(w, cx) }).unwrap()); self.cx.run_until_parked() }
    /// How long one drawing of it all takes, of parts that changed or not.
    pub fn draw_time(&mut self) -> Duration { let mut t = Duration::ZERO; self.raw(|w, cx| { w.refresh(); let at = used(); w.draw(cx).clear(cx); t = used() - at }); t }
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
        if button == MouseButton::Left && std::env::var_os("MOVES").is_some() { return self.moves(|r| r.pressed(button, p, click_count, modifiers)) }
        self.pressed(button, p, click_count, modifiers)
    }
    fn pressed(&mut self, button: MouseButton, p: Point<Pixels>, click_count: usize, modifiers: Modifiers) {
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
    /// With MOVES set: pictures of what a click moves, on its way.
    fn moves(&mut self, press: impl FnOnce(&mut Self)) {
        self.cx.update(|cx| cx.set_reduce_motion(false));
        self.places();
        press(self);
        // What the click asked of another thread comes a little later.
        for _ in 0..20 { self.raw(|w, cx| { w.refresh(); w.draw(cx).clear(cx) }); if self.with(|_, w, _| w.is_moving()) { break } std::thread::sleep(Duration::from_millis(5)); self.cx.run_until_parked() }
        if self.with(|_, w, _| w.is_moving()) {
            self.moved += 1;
            for ms in [0, 25, 60, 200] {
                self.with(|_, w, cx| w.show_at(Duration::from_millis(ms), cx));
                self.cx.capture_screenshot(self.win.into()).unwrap().save(self.out.join(format!("moves-{}-{:02}-{ms:03}.png", self.tag, self.moved))).unwrap();
            }
        }
        self.cx.update(|cx| cx.set_reduce_motion(true));
        self.raw(|w, _| w.refresh());
    }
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
    pub fn open(&mut self, i: usize, to: Option<Value>) {
        if std::env::var_os("OPEN_TIMES").is_none() { self.open_now(i, to); return self.settle() }
        let still = std::env::var_os("STILL").is_some();
        self.cx.update(|cx| cx.set_reduce_motion(still));
        let t = used();
        self.open_now(i, to);
        self.raw(|w, cx| { w.refresh(); w.draw(cx).clear(cx) });
        println!("{} {i}: open until it is drawn {:.2} ms", self.tag, (used() - t).as_secs_f64() * 1000.);
        self.cx.update(|cx| cx.set_reduce_motion(true));
        self.settle()
    }
    /// Without the wait after it: for timing.
    pub fn open_now(&mut self, i: usize, to: Option<Value>) { self.with(|s, w, cx| { let e = s.entries[i].clone(); assert!(s.all.update(cx, |a, cx| a.open(&e, to.as_ref(), w, cx))) }) }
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
    /// What a turn of the wheel costs: a drawing at rest, one with the strip it comes from (a notch, and three at once),
    /// and each picture on its way.
    fn wheel_times(&mut self, name: &str) {
        let Some(id) = self.with(|s, _, _| s.order.last().copied()) else { return };
        let b = self.place(id);
        for part in [0.25, 0.75] {
            let p = point(b.left() + b.size.width * part, b.top() + b.size.height * 0.6);
            let mut took = [vec![], vec![], vec![], vec![]];
            for n in 0..42 {
                for (i, (still, by)) in [(true, 3.), (false, 3.), (false, 9.)].into_iter().enumerate() {
                    self.cx.update(|cx| cx.set_reduce_motion(still));
                    let w: AnyWindowHandle = self.win.into();
                    let by = if n % 2 == 0 { -by } else { by };
                    let (draw, moves) = self.cx.update(|cx| w.update(cx, |_, w, cx| {
                        w.dispatch_event(PlatformInput::Scroll(ScrollEvent { position: p, delta: ScrollDelta::Lines(point(0., by)), ..Default::default() }), cx);
                        w.refresh();
                        let t = used();
                        w.draw(cx).clear(cx);
                        let draw = used() - t;
                        let t = used();
                        w.show_at(Duration::from_millis(60), cx);
                        (draw, w.is_moving().then(|| used() - t))
                    }).unwrap());
                    if still || moves.is_some() { took[i].push(draw) }
                    took[3].extend(moves);
                    self.cx.advance_clock(Duration::from_millis(400));
                    self.raw(|w, _| w.refresh());
                }
            }
            if took[1].is_empty() { continue }
            let mid = |t: &mut Vec<Duration>| { t.sort(); t.get(t.len() / 2).map_or(0., |t| t.as_secs_f64() * 1000.) };
            let [still, one, three, moves] = &mut took;
            println!("{name}-{} at {part}: at rest {:.2} ms, a notch {:.2}, three {:.2}, a picture on its way {:.3}", self.tag, mid(still), mid(one), mid(three), mid(moves));
        }
        // With CLICK_TIMES, from a click on a tab to its page being drawn, both ways. The steps after it may not find their page.
        let tabs: Vec<_> = self.names().into_iter().filter(|n| n.starts_with("tab-") || n.starts_with("tab ")).take(3).collect();
        if tabs.len() > 1 && std::env::var_os("CLICK_TIMES").is_some() {
            let mut took = [vec![], vec![]];
            for n in 0..60 {
                let Some(at) = self.find(&tabs[n / 2 % tabs.len()]) else { continue };
                // Each page from another one, moving and not in turn.
                let still = (n / 2 + n / 2 / tabs.len() + n) % 2 == 0;
                self.cx.update(|cx| cx.set_reduce_motion(still));
                let from = tabs[(n / 2 + 1) % tabs.len()].clone();
                if let Some(b) = self.find(&from) { self.pressed(MouseButton::Left, b.center(), 1, Modifiers::default()) }
                self.cx.run_until_parked();
                self.cx.advance_clock(Duration::from_millis(400));
                self.raw(|w, cx| { w.refresh(); w.draw(cx).clear(cx) });
                self.hover(at.center());
                let t = used();
                self.pressed(MouseButton::Left, at.center(), 1, Modifiers::default());
                self.raw(|w, cx| { w.draw(cx).clear(cx) });
                took[still as usize].push(used() - t);
                self.cx.run_until_parked();
                self.cx.advance_clock(Duration::from_millis(400));
            }
            let [on, off] = &mut took;
            on.sort(); off.sort();
            if !on.is_empty() && !off.is_empty() { println!("{name}-{}: a click on a tab until its page is there: {:.2} ms, with movement off {:.2}", self.tag, on[on.len() / 2].as_secs_f64() * 1000., off[off.len() / 2].as_secs_f64() * 1000.) }
        }
        self.cx.update(|cx| cx.set_reduce_motion(true));
        self.raw(|w, _| w.refresh());
    }
    pub fn shot(&mut self, name: &str) {
        self.settle();
        if std::env::var_os("WOKE_ARROWS").is_some() { self.arrows(name) }
        if std::env::var_os("MOVES").is_some() {
            let heads = ["fold", "group ", "quits", "head", "below", "history", "cheap", "run-before", "details", "tabs-open", "day", "presets", "saved-ones", "next", "notables", "more-rolls", "tips", "totals-fold", "stage", "open", "row ", "all", "dir", "Leveling", "base"];
            for n in self.names() {
                if self.tried.len() > 40 || self.tried.contains(&n) || !heads.iter().any(|h| n.starts_with(h)) { continue }
                self.tried.insert(n.clone());
                for _ in 0..2 { let was = self.moved; if self.find(&n).is_some() { self.click(&n); self.settle() } if self.moved > was { println!("{} {:02} {n}", self.tag, self.moved) } }
            }
        }
        if std::env::var_os("WHEEL_TIMES").is_some() { self.wheel_times(name) }
        if std::env::var_os("DRAW_TIMES").is_some() { let mut t: Vec<_> = (0..21).map(|_| self.draw_time()).collect(); t.sort(); println!("{name}-{}: a drawing takes {:.2} ms", self.tag, t[2].as_secs_f64() * 1000.) }
        let all = self.cx.capture_screenshot(self.win.into()).unwrap();
        // The windows and what lies over them, not the empty game round them.
        let ground = *all.get_pixel(0, 0);
        let (mut x, mut y) = ((all.width(), 0), (all.height(), 0));
        for (px, py, p) in all.enumerate_pixels() { if *p != ground { x = (x.0.min(px), x.1.max(px + 1)); y = (y.0.min(py), y.1.max(py + 1)) } }
        let all = if x.0 < x.1 { image::imageops::crop_imm(&all, x.0, y.0, x.1 - x.0, y.1 - y.0).to_image() } else { all };
        all.save(self.out.join(format!("{name}-{}.png", self.tag))).unwrap();
    }
}
