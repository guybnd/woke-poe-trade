//! When the scans look, what they say, and that they stop.
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};
use woke_screen::apart::Helper;
use woke_screen::{Game, Image, Input, Key, Ocr, Rect, Screen, picture};

fn at(more: &str) -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..").join(more) }
fn load(file: &str) -> Image { picture::decode(&std::fs::read(at("testing/fixtures").join(file)).unwrap(), u64::MAX).unwrap() }
fn combos() -> Image { load("screens/runeshape-combos-1080p.png") }
fn blank() -> Image { Image { w: 1280, h: 720, data: vec![20; 1280 * 720 * 4].into() } }

struct Fake { img: Mutex<Image>, mouse: Mutex<(i32, i32)>, active: Mutex<bool>, focused: Mutex<bool>, shots: AtomicUsize, parts: Mutex<Vec<Rect>>, rests: AtomicUsize, breaks: AtomicBool }
impl Game for Fake {
    fn bounds(&self) -> Option<Rect> { let i = self.img.lock().unwrap(); Some(Rect { x: 0, y: 0, w: i.w, h: i.h }) }
    fn active(&self) -> bool { *self.active.lock().unwrap() }
    fn focused(&self) -> bool { self.active() && *self.focused.lock().unwrap() }
    fn shot(&self, part: Rect) -> Result<Image, String> { if self.breaks.swap(false, Ordering::SeqCst) { std::panic::resume_unwind(Box::new(())) } self.shots.fetch_add(1, Ordering::SeqCst); self.parts.lock().unwrap().push(part); Ok(self.img.lock().unwrap().crop(part)) }
    fn cursor(&self) -> (i32, i32) { *self.mouse.lock().unwrap() }
    fn rest(&self) { self.rests.fetch_add(1, Ordering::SeqCst); }
}
type Said = Arc<Mutex<Vec<(String, Value)>>>;
struct Desk { game: Arc<Fake>, said: Said, screen: Screen, _one: MutexGuard<'static, ()> }

/// One test at a time: they count this process's threads.
static ONE: Mutex<()> = Mutex::new(());
/// It looks four times as often as in the app.
fn desk(img: Image, minute: u64) -> Desk { desk_with(img, minute, 4, model().into()) }
fn model() -> PathBuf { at("renderer/public/data/ocr/poe.traineddata") }
fn desk_with(img: Image, minute: u64, faster: u32, reader: Ocr) -> Desk {
    let one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let game = Arc::new(Fake { img: Mutex::new(img), mouse: Mutex::new((5, 5)), active: Mutex::new(true), focused: Mutex::new(true), shots: AtomicUsize::new(0), parts: Mutex::default(), rests: AtomicUsize::new(0), breaks: AtomicBool::new(false) });
    let said = Said::default();
    let to = said.clone();
    let emit = Arc::new(move |name: &str, v: Value| {
        assert_eq!(name, "MAIN->CLIENT::woke-event");
        to.lock().unwrap().push((v["topic"].as_str().unwrap().into(), v["data"].clone()));
    });
    let screen = Screen::with_minute(game.clone(), emit, reader, None, Duration::from_millis(minute), faster);
    Desk { game, said, screen, _one: one }
}
impl Desk {
    fn ask(&self, op: &str, v: Value) -> Value { self.screen.answer(op, &v).expect("ours").unwrap() }
    fn shots(&self) -> usize { self.game.shots.load(Ordering::SeqCst) }
    fn count(&self, kind: &str) -> usize { self.said.lock().unwrap().iter().filter(|(_, d)| d["type"] == kind).count() }
    fn show(&self, img: Image) { *self.game.img.lock().unwrap() = img }
}
#[track_caller]
fn wait(what: &str, f: impl Fn() -> bool) {
    let from = Instant::now();
    while !f() { assert!(from.elapsed() < Duration::from_secs(20), "never: {what}"); std::thread::sleep(Duration::from_millis(5)) }
}
fn nap(ms: u64) { std::thread::sleep(Duration::from_millis(ms)) }
/// Our own threads still running.
#[cfg(target_os = "linux")]
fn threads() -> usize {
    std::fs::read_dir("/proc/self/task").unwrap().filter(|t| std::fs::read_to_string(t.as_ref().unwrap().path().join("comm")).is_ok_and(|n| n.starts_with("woke"))).count()
}

#[test]
fn nothing_starts_by_itself() {
    let d = desk(combos(), 60_000);
    d.ask("ocr-check", json!({}));
    d.ask("runeshape-scan-status", json!({}));
    nap(200);
    assert_eq!((d.shots(), d.screen.reader_loaded(), d.screen.listening(), d.said.lock().unwrap().len()), (0, false, false, 0));
    #[cfg(target_os = "linux")]
    assert_eq!(threads(), 0);
    assert!(d.screen.answer("pob-list", &json!({})).is_none(), "not ours");
}

#[test]
fn a_panel_is_read_once_and_cleared_when_it_goes() {
    let d = desk(combos(), 60_000);
    assert_eq!(d.ask("runeshape-scan-start", json!({})), json!({ "running": true }));
    wait("a reading", || d.count("reading") == 1);
    assert!(d.screen.listening());
    // Still there: looked at, not read or told again.
    let shots = d.shots();
    wait("two more looks", || d.shots() >= shots + 2);
    assert_eq!((d.count("reading"), d.count("clear")), (1, 0));
    // Only its place was grabbed, the first look too.
    let whole = |p: &Rect| p.w == 1920;
    assert!(!d.game.parts.lock().unwrap().iter().any(whole));
    d.show(blank());
    wait("the marks go", || d.count("clear") == 1);
    assert!(d.game.parts.lock().unwrap().iter().any(|p| p.w == 1280), "gone from its place: the whole window is looked at");
    assert_eq!(d.game.rests.load(Ordering::SeqCst), 0);
    d.ask("runeshape-scan-stop", json!({}));
    assert_eq!(d.game.rests.load(Ordering::SeqCst), 1, "what grabs the screen is told to close");
    nap(100);
    let shots = d.shots();
    nap(250);
    assert_eq!((d.shots(), d.screen.listening()), (shots, false), "it still looks");
    assert_eq!(d.ask("runeshape-scan-status", json!({}))["running"], false);
}

#[test]
fn a_scan_that_broke_off_is_stopped_and_starts_again() {
    let d = desk(combos(), 60_000);
    d.game.breaks.store(true, Ordering::SeqCst);
    d.ask("runeshape-scan-start", json!({}));
    wait("it to stop", || d.ask("runeshape-scan-status", json!({}))["running"] == false);
    assert!(!d.screen.listening() && states(&d).last() == Some(&(false, false)));
    d.ask("runeshape-scan-start", json!({}));
    wait("a reading", || d.count("reading") == 1);
}

#[test]
fn esc_clears_at_once_and_a_panel_still_there_is_read_again() {
    let d = desk(combos(), 60_000);
    d.ask("runeshape-scan-start", json!({}));
    wait("a reading", || d.count("reading") == 1);
    d.screen.input(Input::Key { key: Key::Esc, held: false });
    assert_eq!(d.count("clear"), 1);
    wait("it back", || d.count("reading") == 2);
}

#[test]
fn a_single_look_ends_at_a_click() {
    let d = desk(combos(), 60_000);
    d.ask("runeshape-scan-start", json!({ "once": true }));
    wait("a reading", || d.count("reading") == 1);
    d.screen.input(Input::Down { button: 1, x: 50, y: 50 });
    assert_eq!(d.ask("runeshape-scan-status", json!({}))["running"], false);
}

#[test]
fn a_right_click_is_told_where() {
    let d = desk(combos(), 60_000);
    d.ask("runeshape-scan-start", json!({}));
    let (w, h) = { let i = d.game.img.lock().unwrap(); (i.w, i.h) };
    d.screen.input(Input::Down { button: 2, x: w / 2, y: h / 4 });
    let said = d.said.lock().unwrap();
    let click = said.iter().find(|(_, d)| d["type"] == "right-click").expect("told");
    assert_eq!(click.0, "runeshape-scan");
    assert!((click.1["at"]["x"].as_f64().unwrap() - 0.5).abs() < 0.01 && (click.1["at"]["y"].as_f64().unwrap() - 0.25).abs() < 0.01);
}

#[test]
fn another_scan_takes_the_screen_and_gives_it_back() {
    let d = desk(blank(), 60_000);
    d.ask("runeshape-scan-start", json!({}));
    d.ask("essence-scan-start", json!({}));
    let paused = |op: &str| d.ask(op, json!({}))["paused"] == true;
    assert!(paused("runeshape-scan-status") && !paused("essence-scan-status"));
    d.ask("essence-scan-stop", json!({}));
    wait("it goes on", || !paused("runeshape-scan-status"));
}

#[test]
fn no_looks_with_the_game_in_the_background() {
    let d = desk(combos(), 60_000);
    *d.game.active.lock().unwrap() = false;
    d.ask("runeshape-scan-start", json!({}));
    nap(250);
    assert_eq!(d.shots(), 0);
    *d.game.active.lock().unwrap() = true;
    wait("a reading", || d.count("reading") == 1);
}

#[test]
fn it_stops_with_nothing_to_read_and_the_reader_is_freed() {
    // A minute is 60 ms here: ten without a panel is over at once.
    let d = desk(blank(), 60);
    d.ask("runeshape-scan-start", json!({}));
    wait("it stops", || d.ask("runeshape-scan-status", json!({}))["running"] == false);
    assert!(d.said.lock().unwrap().iter().any(|(_, d)| d["message"].as_str().is_some_and(|m| m.contains("nothing to read"))));
    wait("the reader is freed", || !d.screen.reader_loaded());
}

#[test]
fn without_its_files_the_reader_says_so() {
    let d = desk_with(blank(), 60, 1, PathBuf::from("/nowhere/poe.traineddata").into());
    assert_eq!(d.ask("ocr-warm", json!(null)), json!({ "ok": false }));
}

#[test]
fn dropped_mid_scan_everything_stops() {
    let d = desk(combos(), 60_000);
    d.ask("runeshape-scan-start", json!({}));
    d.ask("essence-scan-start", json!({}));
    wait("looks", || d.shots() > 0);
    let Desk { game, said, screen, _one } = d;
    drop(screen);
    // Every scan's thread holds the game until its last line.
    assert_eq!(Arc::strong_count(&game), 1, "something still holds the game");
    // Joined threads can stay listed for a moment on a busy PC.
    #[cfg(target_os = "linux")]
    wait("no threads", || threads() == 0);
    let before = (game.shots.load(Ordering::SeqCst), said.lock().unwrap().len());
    nap(250);
    assert_eq!((game.shots.load(Ordering::SeqCst), said.lock().unwrap().len()), before);
}

#[test]
fn a_scan_goes_on_when_its_reader_dies() {
    let d = desk_with(combos(), 60_000, 4, Ocr::from(model()).apart(Helper { program: env!("CARGO_BIN_EXE_woke-reader").into(), args: vec![] }));
    d.ask("runeshape-scan-start", json!({}));
    wait("a reading", || d.count("reading") == 1);
    let id = d.screen.reader_process().unwrap().to_string();
    let end = if cfg!(windows) { std::process::Command::new("taskkill").args(["/F", "/PID", &id]).status() } else { std::process::Command::new("kill").args(["-9", &id]).status() };
    assert!(end.unwrap().success());
    d.screen.input(Input::Key { key: Key::Esc, held: false });
    wait("another reading", || d.count("reading") == 2);
    assert_eq!(d.ask("runeshape-scan-status", json!({}))["running"], true);
}

/// What the app drew over the game, as the overlay's window does it: off and
/// on a little after it's asked.
fn mark(d: &Desk, places: Vec<Rect>) -> (Arc<woke_screen::marks::Marks>, Arc<AtomicUsize>) {
    let (marks, hides) = (d.screen.marks(), Arc::new(AtomicUsize::new(0)));
    let clean = d.game.img.lock().unwrap().crop(Rect { x: 0, y: 0, w: 1920, h: 1080 });
    let (game, m, h) = (d.game.clone(), Arc::downgrade(&marks), hides.clone());
    let show = move |up: bool| {
        let Some(m) = m.upgrade() else { return };
        if up { m.at(places.clone()) }
        for p in &places { game.img.lock().unwrap().fill(*p, if up { None } else { Some((&clean, p.x, p.y)) }) }
        if !up { m.at(vec![]) }
    };
    show(true);
    marks.told(move |hide| { h.fetch_add(hide as usize, Ordering::SeqCst); show(!hide) });
    (marks, hides)
}

#[test]
fn our_own_marks_are_never_read() {
    let d = desk(combos(), 60_000);
    d.ask("runeshape-scan-start", json!({}));
    wait("a reading", || d.count("reading") == 1);
    let first = d.said.lock().unwrap().iter().find(|(_, d)| d["type"] == "reading").unwrap().1["reading"]["data"].clone();
    // Black over the runes themselves: nothing is read again, or taken off the screen.
    let on = |r: &Value| { let n = |k: &str, by: i32| (r[k].as_f64().unwrap() * by as f64) as i32; Rect { x: n("x", 1920), y: n("y", 1080), w: n("width", 1920), h: n("height", 1080) } };
    let places: Vec<Rect> = first["rows"].as_array().unwrap().iter().flat_map(|r| r["keys"].as_array().unwrap()).map(|k| on(&k["rect"])).collect();
    assert!(places.len() > 3);
    let (_marks, hides) = mark(&d, places);
    let shots = d.shots();
    wait("three more looks", || d.shots() >= shots + 3);
    assert_eq!((d.count("reading"), d.count("clear"), hides.load(Ordering::SeqCst)), (1, 0, 0));
    // Read anew at the player's wish: once, without them, and the same is read.
    d.ask("runeshape-scan-reread", json!({}));
    wait("it read again", || d.count("reading") == 2);
    let again = d.said.lock().unwrap().iter().filter(|(_, d)| d["type"] == "reading").nth(1).unwrap().1["reading"]["data"].clone();
    assert_eq!((again, hides.load(Ordering::SeqCst)), (first, 1));
}

fn states(d: &Desk) -> Vec<(bool, bool)> { d.said.lock().unwrap().iter().filter(|(_, d)| d["type"] == "state").map(|(_, d)| (d["running"] == true, d["once"] == true)).collect() }
fn once(d: &Desk) -> bool { d.ask("runeshape-scan-status", json!({}))["once"] == true }

#[test]
fn a_single_look_turns_into_watching() {
    let d = desk(combos(), 6000);
    d.ask("runeshape-scan-start", json!({ "once": true }));
    wait("a reading", || d.count("reading") == 1);
    d.ask("runeshape-scan-start", json!({}));
    assert_eq!((states(&d), once(&d)), (vec![(true, true), (true, false)], false));
    // Neither a click nor what's read going ends it now.
    d.screen.input(Input::Down { button: 1, x: 50, y: 50 });
    d.show(blank());
    wait("the marks go", || d.count("clear") == 1);
    nap(250);
    assert_eq!(states(&d).len(), 2);
    // Watching, the read key only reads again: it stays watching.
    d.show(combos());
    wait("it back", || d.count("reading") == 2);
    d.ask("runeshape-scan-reread", json!({}));
    wait("read again", || d.count("reading") == 3);
    assert_eq!((states(&d).len(), once(&d)), (2, false));
}

/// The panel as it fades in: the first reward's start isn't there yet.
fn fading(d: &Desk) -> Image {
    let r = readings(d)[0]["rows"][0]["textRect"].clone();
    let n = |k: &str, by: f64| (r[k].as_f64().unwrap() * by) as i32;
    let (x, y, w, h) = (n("x", 1920.), n("y", 1080.), n("width", 1920.), n("height", 1080.));
    let (mut img, from) = (combos(), combos());
    img.fill(Rect { x, y: y - 2, w: w / 2, h: h + 4 }, Some((&from, x - w / 2 - 8, y - 2)));
    img
}
fn readings(d: &Desk) -> Vec<Value> { d.said.lock().unwrap().iter().filter(|(_, d)| d["type"] == "reading").map(|(_, d)| d["reading"]["data"].clone()).collect() }

#[test]
fn a_panel_that_was_fading_in_is_read_again() {
    // No faster than the app: the whole panel and our marks are there by the next look.
    let d = desk_with(combos(), 60_000, 1, model().into());
    d.ask("runeshape-scan-start", json!({}));
    wait("a reading", || d.count("reading") == 1);
    let whole = readings(&d)[0].clone();
    d.show(fading(&d));
    d.ask("runeshape-scan-stop", json!({}));
    d.ask("runeshape-scan-start", json!({}));
    wait("a reading", || d.count("reading") == 2);
    assert_ne!(readings(&d)[1]["rows"][0]["text"], whole["rows"][0]["text"]);
    // Our marks lie on it by then: they're taken off for that one look.
    let (_marks, hides) = mark(&d, vec![Rect { x: 400, y: 600, w: 40, h: 40 }]);
    d.show(combos());
    wait("the right one", || d.count("reading") == 3);
    assert_eq!((&readings(&d)[2], hides.load(Ordering::SeqCst)), (&whole, 1));
    // Once: what changes in it later is as it is with any panel.
    d.show(fading(&d));
    let shots = d.shots();
    wait("two more looks", || d.shots() >= shots + 2);
    nap(100);
    assert_eq!(d.count("reading"), 3);
}

#[test]
fn with_the_app_open_over_the_game_what_was_read_stays() {
    let d = desk(combos(), 60_000);
    d.ask("runeshape-scan-start", json!({}));
    wait("a reading", || d.count("reading") == 1);
    // The app's own window lies on the panel, and its Esc closes that.
    *d.game.focused.lock().unwrap() = false;
    d.show(blank());
    d.screen.input(Input::Key { key: Key::Esc, held: false });
    let shots = d.shots();
    nap(250);
    assert_eq!((d.count("reading"), d.count("clear"), d.shots() - shots <= 1), (1, 0, true));
    d.show(combos());
    *d.game.focused.lock().unwrap() = true;
    let shots = d.shots();
    wait("three more looks", || d.shots() >= shots + 3);
    assert_eq!((d.count("reading"), d.count("clear")), (1, 0));
    // Back in the game it's looked at as ever.
    d.show(blank());
    wait("the marks go", || d.count("clear") == 1);
}

/// The mark lies on the label's middle, as a pin does.
#[test]
fn a_label_that_moved_or_changed_under_its_mark_is_read_without_it() {
    let img = load("screens/essence-real-17.png");
    let d = desk(img.crop(Rect { x: 0, y: 0, w: img.w, h: img.h }), 60_000);
    let was = d.ask("essence-scan-once", json!({}));
    let at = &was["labels"][0]["at"];
    let (x, y) = ((at["x"].as_f64().unwrap() * img.w as f64) as i32, (at["y"].as_f64().unwrap() * img.h as f64) as i32);
    let pin = Rect { x: x - 130, y: y - 60, w: 260, h: 90 };
    let (marks, hides) = mark(&d, vec![pin]);
    assert_eq!((d.ask("essence-scan-once", json!({})), hides.swap(0, Ordering::SeqCst)), (was.clone(), 0));
    // Something moved elsewhere: what the mark covers is known.
    d.game.img.lock().unwrap().fill(Rect { x: 40, y: 1300, w: 30, h: 30 }, None);
    assert_eq!((d.ask("essence-scan-once", json!({})), hides.swap(0, Ordering::SeqCst)), (was.clone(), 0));
    // The whole game moved.
    let mut moved = img.crop(Rect { x: 0, y: 0, w: img.w, h: img.h });
    moved.fill(Rect { x: 0, y: 0, w: img.w - 25, h: img.h }, Some((&img, 25, 0)));
    let clean = moved.crop(Rect { x: 0, y: 0, w: img.w, h: img.h });
    moved.fill(pin, None);
    d.show(moved);
    marks.at(vec![pin]);
    let game = d.game.clone();
    let m = Arc::downgrade(&marks);
    let hid = hides.clone();
    marks.told(move |hide| if hide {
        hid.fetch_add(1, Ordering::SeqCst);
        game.img.lock().unwrap().fill(pin, Some((&clean, pin.x, pin.y)));
        if let Some(m) = m.upgrade() { m.at(vec![]) }
    });
    let is = d.ask("essence-scan-once", json!({}));
    assert_eq!((hides.load(Ordering::SeqCst), &is["labels"][0]["lines"]), (1, &was["labels"][0]["lines"]));
    assert!(is["labels"][0]["at"]["x"].as_f64() < at["x"].as_f64());
}

/// Pins as they're drawn on a 1440 screen, their shadows with them.
#[test]
fn pins_over_every_label_stay_while_the_dock_changes() {
    for name in ["18", "two"] {
        let d = desk(load(&format!("screens/essence-real-{name}.png")), 60_000);
        let was = d.ask("essence-scan-once", json!({}));
        let labels = was["labels"].as_array().unwrap().clone();
        assert!(!labels.is_empty(), "{name}");
        let mut img = d.game.img.lock().unwrap().crop(Rect { x: 0, y: 0, w: 2560, h: 1440 });
        let mut places = vec![];
        for l in labels.iter().filter(|l| l["lines"].to_string().contains("Essence of")) {
            let (x, y) = ((l["at"]["x"].as_f64().unwrap() * 2560.) as i32, (l["at"]["y"].as_f64().unwrap() * 1440.) as i32);
            let (pin, k) = (Rect { x: x - 140, y: y - 54, w: 280, h: 38 }, 40);
            let place = Rect { x: (pin.x - k).max(0), y: (pin.y - k).max(0), w: pin.w + 2 * k, h: pin.h + k + 53 };
            let mut data = img.data.to_vec();
            for y in place.y..place.bottom().min(1440) { for x in place.x..place.right().min(2560) {
                // Darker the nearer it is.
                let off = (pin.x - x).max(x - pin.right()).max(pin.y - y).max(y - pin.bottom()).max(0);
                let i = ((y * 2560 + x) * 4) as usize;
                for v in &mut data[i..i + 3] { *v = (*v as i32 * (100 + off) / 200).min(255) as u8 }
            } }
            img = Image { w: 2560, h: 1440, data: data.into() };
            img.fill(woke_screen::marks::overlap(pin, Rect { x: 0, y: 0, w: 2560, h: 1440 }).unwrap(), None);
            places.push(place);
        }
        assert!(!places.is_empty(), "{name}");
        img.fill(Rect { x: 1200, y: 1390, w: 90, h: 40 }, None);
        d.show(img);
        let marks = d.screen.marks();
        marks.at(places);
        let hides = Arc::new(AtomicUsize::new(0));
        let (m, h) = (Arc::downgrade(&marks), hides.clone());
        marks.told(move |hide| if hide { h.fetch_add(1, Ordering::SeqCst); if let Some(m) = m.upgrade() { m.at(vec![]) } });
        let is = d.ask("essence-scan-once", json!({}));
        assert_eq!((hides.load(Ordering::SeqCst), is), (0, was), "{name}");
    }
}

/// PoE 1's label stands in: there is no picture of one from PoE 2 yet.
#[test]
fn a_single_look_reads_essence_labels_when_no_panel_is_there() {
    let data = |d: &Desk| readings(d).last().cloned().unwrap_or_default();
    let d = desk(load("screens/essence-real-17.png"), 60_000);
    let start = |essences: bool| d.ask("runeshape-scan-start", json!({ "once": true, "essences": essences }));
    start(true);
    wait("the labels", || data(&d)["kind"] == "essences");
    let is = data(&d);
    let lines = is["labels"][0]["lines"].as_array().unwrap();
    assert!(lines.iter().any(|l| l["text"].as_str().unwrap().contains("Essence of") && l["rect"]["width"].as_f64().unwrap() > 0.03), "{is}");
    // They stay up while they're there, and go at a click.
    nap(400);
    assert_eq!((d.count("reading"), d.count("clear")), (1, 0));
    d.screen.input(Input::Down { button: 1, x: 50, y: 50 });
    assert_eq!(d.ask("runeshape-scan-status", json!({}))["running"], false);
    // Not with the setting off, and a panel comes first.
    start(false);
    nap(400);
    assert!(readings(&d).iter().skip(1).all(|r| r.is_null()), "{:?}", readings(&d));
    d.screen.input(Input::Down { button: 1, x: 50, y: 50 });
    d.show(combos());
    start(true);
    wait("the panel", || data(&d)["kind"] == "combos");
    // Watching reads them at the key alone, until the next click.
    d.screen.input(Input::Down { button: 1, x: 50, y: 50 });
    d.show(load("screens/essence-real-17.png"));
    d.ask("runeshape-scan-start", json!({}));
    nap(400);
    assert_eq!(data(&d)["kind"], "combos");
    d.ask("runeshape-scan-reread", json!({ "essences": true }));
    wait("the labels", || data(&d)["kind"] == "essences");
    let clears = d.count("clear");
    d.screen.input(Input::Down { button: 1, x: 50, y: 50 });
    assert_eq!((d.count("clear"), d.ask("runeshape-scan-status", json!({}))["running"] == true), (clears + 1, true));
}

/// Essence Dowsing on the atlas tree, from a player's screen at 1440p; smaller and larger as on other screens.
#[test]
fn a_single_look_reads_a_passives_options() {
    let png = std::fs::read(at("testing/fixtures/screens/atlas-options-essences-1440p.png")).unwrap();
    for (w, h) in [(2560, 1440), (1920, 1080), (3840, 2160)] {
        let mut img = image::load_from_memory(&png).unwrap().resize_exact(w, h, image::imageops::FilterType::Triangle).into_rgba8();
        for p in img.chunks_exact_mut(4) { p.swap(0, 2) }
        let d = desk(Image { w: w as i32, h: h as i32, data: img.into_raw().into() }, 60_000);
        d.ask("runeshape-scan-start", json!({ "once": true, "essences": true }));
        wait("the options", || readings(&d).last().is_some_and(|r| r["kind"] == "options"));
        let is = readings(&d).last().unwrap().clone();
        println!("{h}: {is:#}");
        assert_eq!(is["lines"].as_array().unwrap().len(), 8, "{is}");
        // They stay while they're there, read no more than once more, and go at a click.
        nap(400);
        assert!(d.count("reading") <= 2 && d.count("clear") == 0);
        d.screen.input(Input::Down { button: 1, x: 50, y: 50 });
        assert_eq!(d.ask("runeshape-scan-status", json!({}))["running"], false);
    }
}

/// A boss's place has no mods, and most have no Biome either: Guy's screenshots, as his screen has them, two of them smaller and larger too. The mouse is on the place.
#[test]
fn a_single_look_reads_a_boss_island() {
    for (name, mouse) in [
        ("sprawling jungle", (1290, 690)), ("the sanguar sanctuary", (1221, 540)), ("caer tarth", (1123, 428)), ("monastery of the keepers", (1121, 426)), ("the withered willow", (1124, 428)),
        ("ruins of kingsmarch", (1159, 418)), ("the origin tower", (1131, 422)), ("the burning monolith", (1120, 416)), ("the well of souls", (1162, 416)),
    ] { for (w, h) in &[(2560, 1440), (1920, 1080), (3840, 2160)][..if name.starts_with("the sang") || name.starts_with("mon") { 3 } else { 1 }] {
        let (w, h) = (*w, *h);
        let file = match name { "sprawling jungle" => "boss-island-1440p".into(), "the sanguar sanctuary" => "sanguar-sanctuary-1440p".into(), _ => name.replace(' ', "-") };
        let png = std::fs::read(at(&format!("testing/fixtures/screens/atlas-{file}.png"))).unwrap();
        let mut img = image::load_from_memory(&png).unwrap().into_rgba8();
        // Only the tooltip and what is around it: on a dark ground, where it was.
        if img.width() < 2560 {
            let mut all = image::RgbaImage::from_pixel(2560, 1440, image::Rgba([12, 12, 14, 255]));
            image::imageops::replace(&mut all, &img, 800, 400);
            img = all;
        }
        let mut img = image::DynamicImage::from(img).resize_exact(w, h, image::imageops::FilterType::Triangle).into_rgba8();
        for p in img.chunks_exact_mut(4) { p.swap(0, 2) }
        let d = desk(Image { w: w as i32, h: h as i32, data: img.into_raw().into() }, 60_000);
        *d.game.mouse.lock().unwrap() = (mouse.0 * w as i32 / 2560, mouse.1 * h as i32 / 1440);
        let from = Instant::now();
        d.ask("runeshape-scan-start", json!({ "once": true, "essences": true }));
        wait("the island", || readings(&d).last().is_some_and(|r| r["kind"] == "map"));
        let is = readings(&d).last().unwrap().clone();
        println!("{h}: {:?} {is}", from.elapsed());
        assert_eq!((is["title"].as_str().unwrap().to_lowercase().as_str(), is["mods"].is_null()), (name, true), "{is}");
    } }
}
