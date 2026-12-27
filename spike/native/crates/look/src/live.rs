//! The window itself: opened again where the last one was, with the same clicks and keys
//! done in it, and worked and pictured from outside. tools/preview.mjs is the other side.
//!
//! LOOK_BOX is a folder both look into. `state.json`: where the window is and what was done
//! in it, for the one that comes after. `says.json`: `{"title", "error"}` to show. `do-<n>.json`:
//! words to do (`work`), answered in `did-<n>.json`.
//! LOOK_PIC: no window on the screen, only its picture in that file, after the words of LOOK_DO.
use gpui::*;
use serde_json::{Value, json};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use woke_ui::places;

thread_local! {
    /// Done in this window by hand or by `work`, to do again in the next.
    static DID: RefCell<Vec<Value>> = const { RefCell::new(vec![]) };
    static BOX: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
    /// Where everything is, as last drawn.
    static WHERE: RefCell<[Vec<places::Place>; 2]> = const { RefCell::new([vec![], vec![]]) };
}
fn has(name: &str) -> bool { std::env::var_os(name).is_some() }
fn read(file: &Path) -> Option<Value> { serde_json::from_slice(&std::fs::read(file).ok()?).ok() }
/// Whole or not at all: the other side may read at any moment.
fn write(file: &Path, v: &Value) {
    let part = file.with_extension("part");
    if std::fs::write(&part, v.to_string()).is_ok() { let _ = std::fs::rename(&part, file); }
}

/// What is looked at, its width when it isn't the window's (the price check), its zoom.
pub struct Stage { view: AnyView, inner: Option<Pixels>, zoom: f32, error: Option<SharedString> }
impl Stage {
    pub fn new(view: AnyView, inner: Option<Pixels>, zoom: f32, _: &mut App) -> Stage { Stage { view, inner, zoom, error: None } }
}
impl Render for Stage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let view = div().h_full().child(if self.inner.is_some() { woke_ui::look::check(self.zoom, self.view.clone()) } else { woke_ui::look::window(self.zoom, self.view.clone()) });
        let error = self.error.clone().map(|e| div().id("error").absolute().bottom_0().left_0().right_0().max_h(relative(0.6)).overflow_y_scroll().occlude().p(px(10.)).bg(rgb(0x3a0f0c)).border_t_2().border_color(rgb(0xe0675a)).text_size(px(12.)).child(e));
        div().size_full().bg(rgb(0x30363c)).text_color(woke_ui::theme::FG).font_family("Inter")
            .child(match self.inner { Some(w) => view.w(w), None => view.w_full() })
            .child(canvas(|_, _, _| (), |_, _, w, _| listen(w)).absolute().size_0())
            .children(error)
            .children(if has("LOOK_WHERE") { places::told() } else { None })
    }
}
/// Notes what is done in the window, before anything in it hears of it.
fn listen(w: &mut Window) {
    if !has("LOOK_WHERE") && places::is_on() { WHERE.set(places::taken()) }
    if BOX.with_borrow(|b| b.is_none()) { return }
    let at = |p: Point<Pixels>| json!([f32::from(p.x), f32::from(p.y)]);
    let button = |b: MouseButton| match b { MouseButton::Left => 0, MouseButton::Right => 1, MouseButton::Middle => 2, _ => 3 };
    w.on_mouse_event(move |e: &MouseDownEvent, phase, w, _| if phase.capture() { note_at(e.position, json!({ "down": at(e.position), "button": button(e.button), "count": e.click_count, "mods": mods(&e.modifiers) }), w) });
    w.on_mouse_event(move |e: &MouseUpEvent, phase, w, _| if phase.capture() { note_at(e.position, json!({ "up": at(e.position), "button": button(e.button), "count": e.click_count, "mods": mods(&e.modifiers) }), w) });
    // Only a drag: where the mouse went otherwise does nothing that stays.
    w.on_mouse_event(move |e: &MouseMoveEvent, phase, w, _| if phase.capture() && let Some(b) = e.pressed_button { note_at(e.position, json!({ "drag": at(e.position), "button": button(b) }), w) });
    w.on_mouse_event(move |e: &ScrollEvent, phase, w, _| if phase.capture() {
        let (lines, by) = match e.delta { ScrollDelta::Lines(p) => (true, [p.x, p.y]), ScrollDelta::Pixels(p) => (false, [f32::from(p.x), f32::from(p.y)]) };
        note_at(e.position, json!({ "scroll": at(e.position), "lines": lines, "by": by, "mods": mods(&e.modifiers) }), w)
    });
}
fn mods(m: &Modifiers) -> Value { json!([m.control, m.alt, m.shift]) }
fn mods_of(v: &Value) -> Modifiers { Modifiers { control: v[0] == true, alt: v[1] == true, shift: v[2] == true, ..Default::default() } }
/// The smallest thing with a name at `p`: `{"in": its name, "nth" of that name, "from": its corner}`.
fn named(p: Point<Pixels>, scale: f32) -> Option<Value> {
    let (x, y) = (f32::from(p.x) * scale, f32::from(p.y) * scale);
    WHERE.with_borrow(|all| {
        let all: Vec<_> = all.iter().flatten().collect();
        let at = |i: &usize| all[*i].1.map(|v| v as f32);
        let n = (0..all.len()).filter(|i| { let [l, t, w, h] = at(i); x >= l && y >= t && x < l + w && y < t + h }).min_by_key(|i| { let [_, _, w, h] = at(i); (w * h) as u64 })?;
        let ([l, t, ..], name) = (at(&n), &all[n].0);
        Some(json!({ "in": name, "nth": all[..n].iter().filter(|p| p.0 == *name).count(), "from": [(x - l) / scale, (y - t) / scale] }))
    })
}
/// What was done, at where its thing is now. None: that isn't there.
fn moved_with(e: &Value, scale: f32) -> Option<Value> {
    let Some(name) = e["on"]["in"].as_str() else { return Some(e.clone()) };
    let nth = e["on"]["nth"].as_u64().unwrap_or(0) as usize;
    let [l, t, w, h] = WHERE.with_borrow(|all| all.iter().flatten().filter(|p| p.0 == name).nth(nth).map(|p| p.1.map(|v| v as f32 / scale)))?;
    let from = |i: usize, most: f32| (e["on"]["from"][i].as_f64().unwrap_or(0.) as f32).min(most - 1.).max(0.);
    let mut e = e.clone();
    for k in ["down", "up", "drag", "scroll"] { if e.get(k).is_some() { e[k] = json!([l + from(0, w), t + from(1, h)]) } }
    Some(e)
}
/// Notes what was done at `p`.
fn note_at(p: Point<Pixels>, mut what: Value, w: &Window) {
    if let Some(on) = named(p, w.scale_factor()) { what["on"] = on }
    note(what, w)
}
fn note(what: Value, w: &Window) {
    DID.with_borrow_mut(|all| {
        // Many turns of the wheel in one place are one, and of a drag only the way it took lately.
        match all.last_mut() {
            Some(l) if what.get("scroll").is_some() && l["scroll"] == what["scroll"] && l["lines"] == what["lines"] && l["mods"] == what["mods"] => for i in 0..2 { l["by"][i] = json!(l["by"][i].as_f64().unwrap_or(0.) + what["by"][i].as_f64().unwrap_or(0.)) },
            Some(l) if what.get("drag").is_some() && l.get("drag").is_some() => *l = what,
            _ => all.push(what),
        }
    });
    keep(w);
}
fn keep(w: &Window) {
    let Some(file) = BOX.with_borrow(|b| b.as_ref().map(|b| b.join("state.json"))) else { return };
    let (kind, b) = match w.window_bounds() { WindowBounds::Windowed(b) => ("windowed", b), WindowBounds::Maximized(b) => ("maximized", b), WindowBounds::Fullscreen(b) => ("fullscreen", b) };
    let at = [b.origin.x, b.origin.y, b.size.width, b.size.height].map(f32::from);
    write(&file, &DID.with_borrow(|did| json!({ "look": std::env::var("LOOK").unwrap_or_default(), "kind": kind, "at": at, "front": w.is_window_active(), "did": did })));
}

const OS: OperatingSystem = if cfg!(windows) { OperatingSystem::Windows } else { OperatingSystem::Linux };
/// One thing that was done, done again.
fn again(e: &Value, w: &mut Window, cx: &mut App) {
    let at = |v: &Value| point(px(v[0].as_f64().unwrap_or(0.) as f32), px(v[1].as_f64().unwrap_or(0.) as f32));
    let button = match e["button"].as_u64() { Some(1) => MouseButton::Right, Some(2) => MouseButton::Middle, _ => MouseButton::Left };
    let (count, modifiers) = (e["count"].as_u64().unwrap_or(1) as usize, mods_of(&e["mods"]));
    let mut moved = |position, pressed_button, cx: &mut App| { w.dispatch_event(PlatformInput::MouseMove(MouseMoveEvent { position, pressed_button, modifiers }), cx); };
    if let Some(p) = e.get("down").map(at) {
        moved(p, None, cx);
        w.draw(cx).clear(cx);
        w.dispatch_event(PlatformInput::MouseDown(MouseDownEvent { button, position: p, modifiers, click_count: count, first_mouse: false }), cx);
    } else if let Some(p) = e.get("up").map(at) {
        w.dispatch_event(PlatformInput::MouseUp(MouseUpEvent { button, position: p, modifiers, click_count: count }), cx);
    } else if let Some(p) = e.get("drag").map(at) {
        moved(p, Some(button), cx)
    } else if let Some(p) = e.get("scroll").map(at) {
        moved(p, None, cx);
        w.draw(cx).clear(cx);
        let by = |i: usize| e["by"][i].as_f64().unwrap_or(0.) as f32;
        let delta = if e["lines"] == true { ScrollDelta::Lines(point(by(0), by(1))) } else { ScrollDelta::Pixels(point(px(by(0)), px(by(1)))) };
        w.dispatch_event(PlatformInput::Scroll(ScrollEvent { position: p, delta, modifiers, ..Default::default() }), cx);
    } else if let Some(p) = e.get("move").map(at) {
        moved(p, None, cx)
    } else if let Some(k) = e["key"].as_str().and_then(|k| Keystroke::parse_with_os(k, OS).ok()) {
        let typed = e["typed"].as_str().map(str::to_string);
        w.dispatch_keystroke(Keystroke { key_char: typed.or(k.key_char.clone()), ..k }, cx);
    }
}
/// The window draws now, on the screen or not.
async fn drawn(win: AnyWindowHandle, cx: &mut AsyncApp) {
    let _ = win.update(cx, |_, w, cx| { w.refresh(); w.draw(cx).clear(cx) });
    cx.background_executor().timer(Duration::from_millis(16)).await;
}
#[cfg(windows)]
fn picture(win: AnyWindowHandle, cx: &mut AsyncApp) -> Option<image::RgbaImage> { win.update(cx, |_, w, cx| { w.refresh(); w.draw(cx).clear(cx); w.render_to_image() }).ok()?.map_err(|e| eprintln!("no picture: {e}")).ok() }
/// What the processor has done for this program so far: a tool that still reads or reckons something shows here,
/// whatever its window says meanwhile.
#[cfg(windows)]
fn worked() -> Duration {
    #[link(name = "kernel32")]
    unsafe extern "system" { fn GetCurrentProcess() -> isize; fn GetProcessTimes(process: isize, from: *mut u64, to: *mut u64, kernel: *mut u64, user: *mut u64) -> i32; }
    let mut t = [0u64; 4];
    let [from, to, kernel, user] = &mut t;
    unsafe { GetProcessTimes(GetCurrentProcess(), from, to, kernel, user) };
    Duration::from_nanos((t[2] + t[3]) * 100)
}
#[cfg(not(windows))]
fn worked() -> Duration {
    let all = std::fs::read_to_string("/proc/self/stat").unwrap_or_default();
    // In hundredths of a second, behind the name, which may have spaces.
    let n = |i: usize| all.rsplit(')').next().and_then(|r| r.split_whitespace().nth(i)?.parse::<u64>().ok()).unwrap_or(0);
    Duration::from_millis((n(11) + n(12)) * 10)
}
/// Once it has nothing more to do: twice in a row hardly any work. 30 s at most.
async fn idle(win: AnyWindowHandle, cx: &mut AsyncApp) {
    let (end, mut calm) = (Instant::now() + Duration::from_secs(30), 0);
    while calm < 2 && Instant::now() < end {
        // What it has read shows only in a new drawing, and that may ask for more.
        drawn(win, cx).await;
        let before = worked();
        cx.background_executor().timer(Duration::from_millis(200)).await;
        if worked() - before < Duration::from_millis(30) { calm += 1 } else { calm = 0 }
    }
}
/// Once two pictures `rest` apart are the same. 10 s at most.
#[cfg(windows)]
async fn settled(win: AnyWindowHandle, rest: u64, cx: &mut AsyncApp) -> Option<image::RgbaImage> {
    let end = Instant::now() + Duration::from_secs(10);
    let mut last = picture(win, cx)?;
    loop {
        cx.background_executor().timer(Duration::from_millis(rest)).await;
        let now = picture(win, cx)?;
        if now == last || Instant::now() > end { return Some(now) }
        last = now;
    }
}
#[cfg(not(windows))]
async fn settled(win: AnyWindowHandle, rest: u64, cx: &mut AsyncApp) { cx.background_executor().timer(Duration::from_millis(rest * 4)).await; drawn(win, cx).await }

/// Does words: `click <name or x,y>`, `right <..>`, `hover <..>`, `scroll <..> <lines>`, `key <key>`, `type <text>`.
/// A name is what a test calls it by (`placed`), or words on the screen. Returns what went wrong.
async fn work(win: AnyWindowHandle, words: &[String], cx: &mut AsyncApp) -> Result<(), String> {
    places::on();
    let mut words = words.iter();
    while let Some(what) = words.next() {
        let to = words.next().ok_or(format!("{what} what?"))?;
        settled(win, 60, cx).await;
        let steps: Vec<Value> = match what.as_str() {
            "key" => { Keystroke::parse_with_os(to, OS).map_err(|e| e.to_string())?; vec![json!({ "key": to })] }
            "type" => to.chars().map(|c| json!({ "key": match c { ' ' => "space".into(), c => c.to_lowercase().to_string() }, "typed": c.to_string() })).collect(),
            "click" | "right" | "hover" | "scroll" => {
                // It may still be on its way.
                let end = Instant::now() + Duration::from_secs(5);
                let at = loop {
                    if let Some(at) = place(to, win, cx) { break at }
                    if Instant::now() > end { return Err(format!("no \"{to}\" here. There is: {}", names())) }
                    drawn(win, cx).await;
                };
                let button = u8::from(what == "right");
                match what.as_str() {
                    "hover" => vec![json!({ "move": at })],
                    "scroll" => vec![json!({ "scroll": at, "lines": true, "by": [0., words.next().and_then(|n| n.parse::<f32>().ok()).ok_or("scroll <where> <lines>")?], "mods": mods(&Modifiers::default()) })],
                    _ => vec![json!({ "down": at, "button": button }), json!({ "up": at, "button": button })],
                }
            }
            _ => return Err(format!("{what}? One of click, right, hover, scroll, key, type")),
        };
        for s in &steps { let _ = win.update(cx, |_, w, cx| again(s, w, cx)); drawn(win, cx).await }
    }
    Ok(())
}
fn names() -> String { WHERE.with_borrow(|[areas, words]| { let mut all: Vec<&str> = areas.iter().chain(words).map(|p| p.0.as_str()).collect(); all.dedup(); all.join(", ") }) }
/// In the window's own pixels.
fn place(name: &str, win: AnyWindowHandle, cx: &mut AsyncApp) -> Option<[f32; 2]> {
    let scale = win.update(cx, |_, w, _| w.scale_factor()).ok()?;
    if let Some((x, y)) = name.split_once(',') && let (Ok(x), Ok(y)) = (x.trim().parse::<f32>(), y.trim().parse::<f32>()) { return Some([x / scale, y / scale]) }
    WHERE.with_borrow(|[areas, words]| areas.iter().rev().chain(words.iter().rev()).find(|p| p.0 == name).map(|(_, [x, y, w, h])| [(*x as f32 + *w as f32 / 2.) / scale, (*y as f32 + *h as f32 / 2.) / scale]))
}

pub fn open(title: String, size: Size<Pixels>, cx: &mut App, make: impl FnOnce(&mut Window, &mut App) -> Stage + 'static) {
    let folder = std::env::var_os("LOOK_BOX").map(PathBuf::from);
    let pic = std::env::var_os("LOOK_PIC").map(PathBuf::from);
    // Of the same view only: another one has other things in those places.
    let before = folder.as_ref().and_then(|b| read(&b.join("state.json"))).filter(|s| s["look"] == std::env::var("LOOK").unwrap_or_default());
    let at = before.as_ref().map_or(Bounds::new(point(px(0.), px(0.)), size), |b| { let n = |i: usize| px(b["at"][i].as_f64().unwrap_or(0.) as f32); Bounds::new(point(n(0), n(1)), gpui::size(n(2), n(3))) });
    let bounds = match before.as_ref().and_then(|b| b["kind"].as_str()) { Some("maximized") => WindowBounds::Maximized(at), Some("fullscreen") => WindowBounds::Fullscreen(at), _ => WindowBounds::Windowed(at) };
    // Opened beside other work, it doesn't take the keyboard, unless the last one had it.
    let focus = folder.is_none() && pic.is_none() || before.as_ref().is_some_and(|b| b["front"] == true);
    if pic.is_some() || folder.is_some() { places::on() }
    if pic.is_some() { cx.set_reduce_motion(true) }
    let named = title.clone();
    let opened = cx.open_window(WindowOptions {
        window_bounds: Some(bounds), focus, show: pic.is_none(),
        kind: if pic.is_some() { WindowKind::PopUp } else { WindowKind::Normal },
        titlebar: pic.is_none().then(|| TitlebarOptions { title: Some(title.into()), ..Default::default() }), ..Default::default()
    }, move |w, cx| { let stage = make(w, cx); cx.new(|_| stage) });
    // The one that started this is gone, so nobody would ever close it.
    if folder.is_some() { std::thread::spawn(|| { let _ = std::io::copy(&mut std::io::stdin(), &mut std::io::sink()); std::process::exit(0) }); }
    cx.spawn(async move |cx| {
        let stage = opened.await.unwrap_or_else(|e| panic!("no window: {e}"));
        let win: AnyWindowHandle = stage.into();
        #[cfg(windows)]
        if let Some(file) = pic { std::process::exit(pictured(win, size, &file, cx).await) }
        #[cfg(not(windows))]
        let _ = pic;
        let Some(folder) = folder else {
            // look.sh takes the picture, once this is said.
            if let Some(words) = std::env::var("LOOK_DO").ok().and_then(|w| serde_json::from_str::<Vec<String>>(&w).ok()) {
                places::on();
                idle(win, cx).await;
                let went = work(win, &words, cx).await;
                idle(win, cx).await;
                match went { Ok(()) => println!("look done"), Err(e) => println!("{e}\nlook wrong") }
            }
            return
        };
        settled(win, 40, cx).await;
        let did = before.map(|b| b["did"].as_array().cloned().unwrap_or_default()).unwrap_or_default();
        // What a tool reads first may take a while; what an edit took out never comes.
        let end = Instant::now() + Duration::from_secs(3);
        for e in &did {
            let now = loop {
                let now = win.update(cx, |_, w, _| moved_with(e, w.scale_factor())).ok().flatten();
                if now.is_some() || Instant::now() > end { break now }
                drawn(win, cx).await;
            };
            match now {
                Some(e) => { let _ = win.update(cx, |_, w, cx| again(&e, w, cx)); }
                None => if e.get("up").is_none() { println!("Not done again, it isn't there now: {}", e["on"]["in"]) }
            }
            drawn(win, cx).await
        }
        if !did.is_empty() { settled(win, 40, cx).await; }
        // From here on it's noted. What was done again is what there was.
        DID.set(did);
        BOX.set(Some(folder.clone()));
        let _ = stage.update(cx, |_, w, cx| {
            cx.observe_window_bounds(w, |_, w, _| keep(w)).detach();
            cx.observe_window_activation(w, |_, w, _| keep(w)).detach();
            keep(w);
            cx.notify();
        });
        cx.update(|cx| cx.intercept_keystrokes(|e, w, _| note(json!({ "key": e.keystroke.unparse(OS), "typed": e.keystroke.key_char }), w)).detach());
        println!("look open");
        let mut said = Value::Null;
        loop {
            cx.background_executor().timer(Duration::from_millis(50)).await;
            let now = read(&folder.join("says.json")).unwrap_or_default();
            if now != said {
                let error = now["error"].as_str().map(|e| SharedString::from(e.to_string()));
                let title = format!("{named}{}", now["title"].as_str().unwrap_or(""));
                if stage.update(cx, |s, w, cx| { s.error = error; w.set_window_title(&title); cx.notify() }).is_err() { return }
                said = now;
            }
            let Ok(all) = std::fs::read_dir(&folder) else { continue };
            for f in all.flatten().map(|f| f.path()) {
                let Some(n) = f.file_name().and_then(|n| n.to_str()).and_then(|n| n.strip_prefix("do-")?.strip_suffix(".json")).map(str::to_string) else { continue };
                let Some(asked) = read(&f) else { continue };
                let _ = std::fs::remove_file(&f);
                let words: Vec<String> = asked["words"].as_array().into_iter().flatten().filter_map(|w| w.as_str().map(str::to_string)).collect();
                #[allow(unused_mut)]
                let mut went = work(win, &words, cx).await;
                #[cfg(windows)]
                if went.is_ok() && let Some(to) = asked["shot"].as_str() { went = shot(win, Path::new(to), 150, cx).await }
                write(&folder.join(format!("did-{n}.json")), &json!({ "wrong": went.err() }));
            }
        }
    }).detach();
}
#[cfg(windows)]
async fn shot(win: AnyWindowHandle, file: &Path, rest: u64, cx: &mut AsyncApp) -> Result<(), String> {
    let p = settled(win, rest, cx).await.ok_or("no picture")?;
    // Nothing drawn would pass for a picture.
    if p.pixels().all(|x| x == p.get_pixel(0, 0)) { return Err(format!("{}: nothing is drawn, {}x{}", file.display(), p.width(), p.height())) }
    p.save(file).map_err(|e| format!("{}: {e}", file.display()))?;
    println!("{} {}x{}", file.display(), p.width(), p.height());
    Ok(())
}
#[cfg(windows)]
fn frameless(w: &Window) {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    #[link(name = "user32")]
    unsafe extern "system" { fn SetWindowLongPtrW(window: isize, which: i32, value: isize) -> isize; }
    const STYLE: i32 = -16;
    const POPUP: isize = 0x8000_0000;
    if let Ok(h) = HasWindowHandle::window_handle(w) && let RawWindowHandle::Win32(h) = h.as_raw() { unsafe { SetWindowLongPtrW(h.hwnd.get(), STYLE, POPUP); } }
}
#[cfg(windows)]
async fn pictured(win: AnyWindowHandle, size: Size<Pixels>, file: &Path, cx: &mut AsyncApp) -> i32 {
    // Never shown, a window has no size of its own yet. One with a frame can't be bigger than the screen.
    let _ = win.update(cx, |_, w, _| { frameless(w); w.resize(size) });
    let end = Instant::now() + Duration::from_secs(5);
    let mut asked = size;
    while Instant::now() < end {
        cx.background_executor().timer(Duration::from_millis(10)).await;
        let Ok(now) = win.update(cx, |_, w, _| w.viewport_size()) else { break };
        let over = gpui::size(now.width - size.width, now.height - size.height);
        if over.width.abs() < px(1.) && over.height.abs() < px(1.) { break }
        // It reckons with a frame that this window hasn't.
        if asked == size && over.width > px(-1.) && over.height > px(-1.) { asked = gpui::size(size.width - over.width, size.height - over.height); let _ = win.update(cx, |_, w, _| w.resize(asked)); }
    }
    idle(win, cx).await;
    let words: Vec<String> = std::env::var("LOOK_DO").ok().and_then(|w| serde_json::from_str(&w).ok()).unwrap_or_default();
    let went = match work(win, &words, cx).await { Ok(()) => { if !words.is_empty() { idle(win, cx).await } shot(win, file, 100, cx).await } e => e };
    went.map_or_else(|e| { eprintln!("{e}"); 1 }, |_| 0)
}
