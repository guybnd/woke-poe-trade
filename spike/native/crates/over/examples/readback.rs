//! Whether our own marks change what the next look at the screen reads: the
//! real scans on test screenshots, with the marks the example `over` drew on
//! them up as soon as something was read, as in the game:
//! `readback <goldens/over's output> <that example's pictures> [raw]`.
//! `raw`: the reader isn't told of the marks, as in today's app.
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use woke_screen::marks::{Marks, overlap};
use woke_screen::{Game, Image, Rect, Screen, picture};

/// The game with a picture, and the marks over it while they're up.
struct Fake { clean: Mutex<Arc<Image>>, marked: Arc<Image>, places: Vec<Rect>, up: AtomicBool, mouse: Mutex<(i32, i32)>, hides: AtomicUsize }
impl Game for Fake {
    fn bounds(&self) -> Option<Rect> { let i = self.clean.lock().unwrap(); Some(Rect { x: 0, y: 0, w: i.w, h: i.h }) }
    fn active(&self) -> bool { true }
    fn focused(&self) -> bool { true }
    fn shot(&self, part: Rect) -> Result<Image, String> {
        let mut img = self.clean.lock().unwrap().crop(part);
        if self.up.load(Ordering::SeqCst) {
            for p in self.places.iter().filter_map(|p| overlap(*p, part)) { img.fill(Rect { x: p.x - part.x, y: p.y - part.y, ..p }, Some((&self.marked, p.x, p.y))) }
        }
        Ok(img)
    }
    fn cursor(&self) -> (i32, i32) { *self.mouse.lock().unwrap() }
}
impl Fake {
    fn show(&self, up: bool, marks: Option<&Marks>) {
        if up && let Some(m) = marks { m.at(self.places.clone()) }
        self.up.store(up, Ordering::SeqCst);
        if !up && let Some(m) = marks { m.at(vec![]) }
    }
}
fn repo(more: &str) -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..").join(more) }
fn load(p: PathBuf) -> Image { picture::decode(&std::fs::read(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display())), u64::MAX).unwrap() }
fn list(v: &Value) -> &[Value] { v.as_array().map_or(&[], |v| v) }

struct Shot { name: String, /** The scan that reads it. */ op: &'static str, card: bool, mouse: (i32, i32), clean: Arc<Image>, marked: Arc<Image>, places: Vec<Rect> }
struct Run { game: Arc<Fake>, screen: Arc<Screen>, said: Arc<Mutex<Vec<Value>>>, marks: Option<Arc<Marks>> }
impl Run {
    fn new(s: &Shot, raw: bool) -> Run {
        let game = Arc::new(Fake { clean: Mutex::new(s.clean.clone()), marked: s.marked.clone(), places: s.places.clone(), up: AtomicBool::new(false), mouse: Mutex::new(s.mouse), hides: AtomicUsize::new(0) });
        let said = Arc::new(Mutex::new(vec![]));
        let to = said.clone();
        let (g, m) = (game.clone(), Arc::new(Mutex::new(None::<std::sync::Weak<Marks>>)));
        let marks_of = m.clone();
        let screen = Arc::new(Screen::new(game.clone(), Arc::new(move |_: &str, v: Value| {
            // The card goes at a clear.
            if v["data"]["type"] == "clear" {
                let (g, m) = (g.clone(), m.lock().unwrap().as_ref().and_then(|m| m.upgrade()));
                std::thread::spawn(move || { std::thread::sleep(Duration::from_millis(30)); g.show(false, m.as_deref()) });
            }
            to.lock().unwrap().push(v["data"].clone())
        }), repo("renderer/public/data/ocr/poe.traineddata"), None));
        let marks = (!raw).then(|| screen.marks());
        if let Some(m) = &marks {
            *marks_of.lock().unwrap() = Some(Arc::downgrade(m));
            let (g, m2) = (game.clone(), Arc::downgrade(m));
            // Off and on again a drawing or two later, as the overlay's window does it.
            m.told(move |hide| {
                let (g, m) = (g.clone(), m2.clone());
                if hide { g.hides.fetch_add(1, Ordering::SeqCst); }
                std::thread::spawn(move || { std::thread::sleep(Duration::from_millis(30)); if let Some(m) = m.upgrade() { g.show(!hide, Some(&m)) } });
            });
        }
        Run { game, screen, said, marks }
    }
    fn ask(&self, op: &str) -> Value { self.screen.answer(op, &json!({})).unwrap().unwrap() }
    fn show(&self, up: bool) { self.game.show(up, self.marks.as_deref()) }
    fn readings(&self) -> Vec<Value> { self.said.lock().unwrap().iter().filter(|d| d["type"] == "reading").map(|d| if d["reading"]["data"].is_null() { d["reading"]["lines"].clone() } else { d["reading"]["data"].clone() }).collect() }
    fn first(&self, op: &str) -> Option<Value> {
        self.ask(&format!("{op}-start"));
        let from = Instant::now();
        while from.elapsed() < Duration::from_secs(4) { if let Some(r) = self.readings().pop() { return Some(r) } std::thread::sleep(Duration::from_millis(5)) }
        None
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (today, drawn, raw) = (PathBuf::from(&args[1]), PathBuf::from(&args[2]), args.get(3).is_some_and(|a| a == "raw"));
    let had: Value = serde_json::from_slice(&std::fs::read(today.join("essence.json")).unwrap()).unwrap();
    let rects = |file: String| -> Vec<Rect> {
        let places: Value = serde_json::from_slice(&std::fs::read(drawn.join(file)).unwrap()).unwrap();
        list(&places).iter().map(|r| { let n = |i: usize| r[i].as_i64().unwrap() as i32; Rect { x: n(0), y: n(1), w: n(2), h: n(3) } }).collect()
    };
    let screen = |name: &str| Arc::new(load(repo("testing/fixtures/screens").join(format!("{name}.png"))));
    let mut shots: Vec<Shot> = list(&had["shots"]).iter().map(|s| {
        let (name, kind) = (s["name"].as_str().unwrap(), s["kind"].as_str().unwrap());
        let n = |k: &str| s["cursor"][k].as_f64().unwrap_or(5.) as i32;
        let places = rects(format!("{name}-{kind}.json"));
        Shot { name: name.into(), op: "essence-scan", card: kind == "card", mouse: (n("x"), n("y")), clean: screen(name), marked: Arc::new(load(drawn.join(format!("{name}-{kind}.png")))), places }
    }).collect();
    for (name, file, mouse) in [("combos-1080p", "runeshape-combos-1080p", (1400, 900)), ("combos-1440p", "runeshape-combos-1440p-orbs", (1900, 1200)), ("island", "runeshape-island-panel-1440p", (684, 961)), ("rumours", "runeshape-rumours", (1300, 800)), ("map", "runeshape-map-tooltip", (1010, 250))] {
        shots.push(Shot { name: name.into(), op: "runeshape-scan", card: true, mouse, clean: screen(file), marked: Arc::new(load(drawn.join(format!("{name}-plain.png")))), places: rects(format!("{name}-plain.json")) });
    }
    let mut wrong = [0; 4];
    for (i, s) in shots.iter().enumerate() {
        // The key again while the marks are up.
        if s.op == "essence-scan" {
        let r = Run::new(s, raw);
        let was = r.ask("essence-scan-once")["labels"].clone();
        r.show(true);
        let is = r.ask("essence-scan-once")["labels"].clone();
        let once = was == is;
        wrong[0] += !once as i32;
        if !once { println!("{}: read once\n  was {was}\n  is  {is}", s.name) }
        }
        if !s.card { continue }
        // The scan goes on with its card up, and nothing changes.
        let r = Run::new(s, raw);
        let Some(first) = r.first(s.op) else { println!("{}: never read", s.name); continue };
        r.show(true);
        std::thread::sleep(Duration::from_millis(if s.op == "essence-scan" { 1500 } else { 2500 }));
        let more = r.readings()[1..].to_vec();
        let hides = r.game.hides.load(Ordering::SeqCst);
        wrong[1] += !more.is_empty() as i32;
        wrong[2] += hides as i32;
        // Another label comes under the card.
        let next = (1..shots.len()).map(|n| &shots[(i + n) % shots.len()]).find(|n| n.op == s.op && n.card && (n.clean.w, n.clean.h) == (s.clean.w, s.clean.h));
        let Some(next) = next else { println!("{}: card up: {} read again, hidden {hides}x", s.name, more.len()); continue };
        let clean = Run::new(next, raw).first(s.op);
        *r.game.clean.lock().unwrap() = next.clean.clone();
        *r.game.mouse.lock().unwrap() = next.mouse;
        std::thread::sleep(Duration::from_millis(if s.op == "essence-scan" { 1800 } else { 3000 }));
        let then = r.readings().pop();
        let ok = then == clean;
        wrong[3] += !ok as i32;
        println!("{}: card up: {} read again, hidden {hides}x; then {}: {}", s.name, more.len(), next.name, if ok { "right" } else { "WRONG" });
        for m in more { println!("  was {first}\n  is  {m}") }
        if !ok { println!("  was {clean:?}\n  is  {then:?}") }
    }
    println!("read once wrong: {}, read again with nothing changed: {}, hidden for nothing: {}, next label wrong: {}", wrong[0], wrong[1], wrong[2], wrong[3]);
}
