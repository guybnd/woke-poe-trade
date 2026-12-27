//! How long the Essence scan window takes from its key to a drawn answer, with the real
//! reader on test screenshots: `key_to_answer [times]`. On Linux. Today's app on the
//! same screenshots and machine: goldens/reads/key-to-answer.spec.ts.
#[cfg(not(target_os = "linux"))]
fn main() {}
#[cfg(target_os = "linux")]
#[path = "../../window/examples/stage/mod.rs"]
mod stage;
#[cfg(target_os = "linux")]
fn main() { linux::main() }
#[cfg(target_os = "linux")]
mod linux {
use super::stage::Run;
use gpui::{point, px};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, Weak};
use std::time::{Duration, Instant};
use woke_feature::*;
use woke_reads::essence::{Essences, KIND, Now};
use woke_reads::ui::EssenceWindow;
use woke_screen::image::{Image, Rect};
use woke_screen::ocr::Ocr;
use woke_screen::{Game as Window, Screen, picture};
use woke_settings::Game;
use woke_window::Body;

fn repo() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..") }
/// A window that shows one picture.
struct Still(Mutex<(Arc<Image>, (i32, i32))>);
impl Still { fn now(&self) -> (Arc<Image>, (i32, i32)) { self.0.lock().unwrap().clone() } }
impl Window for Still {
    fn bounds(&self) -> Option<Rect> { let i = self.now().0; Some(Rect { x: 0, y: 0, w: i.w, h: i.h }) }
    fn active(&self) -> bool { true }
    fn focused(&self) -> bool { true }
    fn shot(&self, part: Rect) -> Result<Image, String> { Ok(self.now().0.crop(part)) }
    fn cursor(&self) -> (i32, i32) { self.now().1 }
}
struct Fake { settings: Arc<Value>, screen: OnceLock<Screen> }
impl App for Fake {
    fn settings(&self) -> Arc<Value> { self.settings.clone() }
    fn change(&self, _: &mut dyn FnMut(&mut Value)) {}
    fn ask(&self, _: Option<Game>, op: &str, args: &Value) -> Asked { self.screen.get().and_then(|s| s.answer(op, args)).unwrap_or(Ok(Value::Null)).map(|v| v.to_string()) }
    fn read_back(&self, _: &str, _: Option<i64>, _: u64, _: u64) -> Vec<(String, Option<i64>)> { vec![] }
    fn chat(&self, _: &str) -> u32 { 0 }
    fn search_stash(&self, _: &str) {}
    fn sound(&self, _: Sound) {}
    fn open(&self, _: &str, _: Value) {}
    fn link(&self, _: &str) {}
    fn alert(&self, _: &str, _: &str) {}
    fn tell_page(&self, _: &str, _: Value) {}
    fn log(&self, line: &str) { println!("log: {line}") }
}

pub fn main() {
    let times: usize = std::env::args().nth(1).and_then(|n| n.parse().ok()).unwrap_or(5);
    let mut entry = EssenceWindow::first(false);
    for (k, v) in [("wmId", json!(3)), ("wmType", json!(KIND)), ("wmWants", json!("show"))] { entry[k] = v }
    let app = Arc::new(Fake { settings: Arc::new(json!({ "widgets": [entry] })), screen: OnceLock::new() });
    let all = Arc::new(Features::new(app.clone(), Played::new(Game::Poe1, "Mirage")));
    let still = Arc::new(Still(Mutex::new((Arc::new(Image { w: 0, h: 0, data: vec![].into() }), (0, 0)))));
    let to: Weak<Features> = Arc::downgrade(&all);
    let ocr = Ocr::new(repo().join("renderer/public/data/ocr/poe.traineddata"));
    let _ = app.screen.set(Screen::new(still.clone(), Arc::new(move |_: &str, e| if let (Some(a), Some(topic)) = (to.upgrade(), e["topic"].as_str()) { a.told(topic, &e["data"]) }), ocr, None));
    let h = all.add(Essences::default);
    all.settings(&|_| true);
    let window = h.clone();
    let mut r = Run::new(std::env::temp_dir(), "speed", false, (1280., 800.), vec![entry], move |a| a.add(move |at, w, cx| EssenceWindow::new(window.clone(), at, w, cx)));
    r.open(0, None);
    r.wait("toggle");
    let until = |what: &str, f: &dyn Fn() -> bool| { let end = Instant::now() + Duration::from_secs(20); while !f() { assert!(Instant::now() < end, "never {what}"); std::thread::sleep(Duration::from_micros(200)) } };
    for name in ["essence-real-25", "essence-real-17", "essence-real-20", "essence-real-22"] {
        let file = |end: &str| std::fs::read(repo().join("testing/fixtures/screens").join(format!("{name}.{end}"))).unwrap();
        let at: Value = serde_json::from_slice(&file("json")).unwrap();
        let mouse = |k: &str| at["cursor"][k].as_i64().unwrap() as i32;
        *still.0.lock().unwrap() = (Arc::new(picture::decode(&file("png"), u64::MAX).unwrap()), (mouse("x"), mouse("y")));
        let mut took = vec![];
        for _ in 0..=times {
            h.act(woke_reads::essence::Do::Clear);
            until("cleared", &|| h.state().is_some_and(|s| s.entries.is_empty() && s.now == Now::Off));
            r.settle();
            let from = Instant::now();
            assert!(all.key(&format!("{KIND}:3")));
            until("an answer", &|| h.state().is_some_and(|s| !s.entries.is_empty()));
            let read = from.elapsed();
            r.hover(point(px(5.), px(700.)));
            took.push((read.as_secs_f64() * 1000., from.elapsed().as_secs_f64() * 1000.));
            all.key(&format!("{KIND}:3"));
        }
        println!("{name}: {} | first read {:.0} ms, drawn {:.0}; later drawn {}", h.state().unwrap().entries.last().unwrap().label(), took[0].0, took[0].1, took[1..].iter().map(|t| format!("{:.0}", t.1)).collect::<Vec<_>>().join(" "));
    }
    std::process::exit(0);
}
}
