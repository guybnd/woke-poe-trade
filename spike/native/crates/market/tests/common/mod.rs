//! A made-up app for the features, and today's answers.
#![allow(dead_code)]
use serde_json::{Value, json};
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use woke_feature::*;
use woke_market::KIND;
use woke_net::prices::book::PriceBook;
use woke_settings::{Game, Settings};

pub fn lines(name: &str) -> Vec<Value> {
    let file = std::fs::File::open(Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../goldens/market/{name}.ndjson.gz"))).expect("goldens");
    BufReader::new(flate2::read::GzDecoder::new(file)).lines().map(|l| serde_json::from_str(&l.unwrap()).unwrap()).collect()
}
/// 1 and 1.0 are the same to today's app.
pub fn even(v: &Value) -> Value {
    match v {
        Value::Number(n) => json!(n.as_f64().unwrap() + 0.),
        Value::Array(l) => l.iter().map(even).collect(),
        Value::Object(o) => o.iter().map(|(k, v)| (k.clone(), even(v))).collect(),
        v => v.clone(),
    }
}
pub fn same(what: &str, got: Value, want: &Value) {
    let (got, want) = (even(&got), even(want));
    if got == want { return }
    if let (Some(g), Some(w)) = (got.as_array(), want.as_array()) && g.len() == w.len() {
        for (i, (g, w)) in g.iter().zip(w).enumerate() { assert_eq!(g, w, "{what}[{i}]") }
    }
    panic!("{what}\n got {got}\nwant {want}")
}

type Files = dyn Fn(Option<Game>, &str, &Value) -> Asked + Send + Sync;
/// The app's files are `files`; everything it was asked to do is kept.
pub struct Fake { pub settings: Mutex<Arc<Value>>, pub files: Box<Files>, pub asked: Mutex<Vec<(Game, String, Value)>>, pub told: Mutex<Vec<(String, String)>>, pub logged: Mutex<Vec<String>>, pub saves: Mutex<u32>, /** The game's log from before. */ pub old: Mutex<Vec<(String, Option<i64>)>>, pub sounds: Mutex<Vec<Sound>>, /** Shown over the game, and told to the pages. */ pub shown: Mutex<Vec<Value>> }
impl Fake {
    pub fn new(tool: Value, woke: Value, files: impl Fn(Option<Game>, &str, &Value) -> Asked + Send + Sync + 'static) -> Arc<Fake> {
        Arc::new(Fake { settings: Mutex::new(Arc::new(json!({ "widgets": [tool], "woke": woke }))), files: Box::new(files), asked: Mutex::default(), told: Mutex::default(), logged: Mutex::default(), saves: Mutex::default(), old: Mutex::default(), sounds: Mutex::default(), shown: Mutex::default() })
    }
    pub fn tool(&self) -> Value { self.settings.lock().unwrap()["widgets"][0].clone() }
    pub fn ops(&self) -> Vec<String> { self.asked.lock().unwrap().iter().map(|a| a.1.clone()).collect() }
}
impl App for Fake {
    fn settings(&self) -> Arc<Value> { self.settings.lock().unwrap().clone() }
    fn change(&self, f: &mut dyn FnMut(&mut Value)) { let mut s = self.settings.lock().unwrap(); let mut v = (**s).clone(); f(&mut v); if v != **s { *self.saves.lock().unwrap() += 1; *s = Arc::new(v) } }
    fn ask(&self, game: Option<Game>, op: &str, args: &Value) -> Asked { self.asked.lock().unwrap().push((game.expect("a game's files"), op.into(), args.clone())); (self.files)(game, op, args) }
    fn read_back(&self, _: &str, since: Option<i64>, _: u64, _: u64) -> Vec<(String, Option<i64>)> { self.old.lock().unwrap().iter().filter(|l| since.is_some_and(|s| l.1.is_some_and(|t| t >= s))).cloned().collect() }
    fn chat(&self, _: &str) -> u32 { 0 }
    fn search_stash(&self, _: &str) {}
    fn sound(&self, sound: Sound) { self.sounds.lock().unwrap().push(sound) }
    fn open(&self, kind: &str, to: Value) { self.shown.lock().unwrap().push(json!(["open", kind, to])) }
    fn link(&self, _: &str) {}
    fn alert(&self, title: &str, body: &str) { self.told.lock().unwrap().push((title.into(), body.into())) }
    fn over(&self, what: Value) { self.shown.lock().unwrap().push(what) }
    fn tell_page(&self, topic: &str, data: Value) { self.shown.lock().unwrap().push(json!([topic, data])) }
    fn data_root(&self, _: Game) -> std::path::PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public") }
    fn log(&self, line: &str) { self.logged.lock().unwrap().push(line.into()) }
}
pub fn game(poe2: bool) -> Game { if poe2 { Game::Poe2 } else { Game::Poe1 } }
pub fn on(kind: &'static str) -> impl Fn(&str) -> bool {
    // It's a tool of both games as the settings know them.
    let _ = Settings::new(Game::Poe1, json!({}));
    move |k| k == kind
}
pub fn book(text: &str, league: &str, poe2: bool, at: f64) -> Arc<PriceBook> { Arc::new(PriceBook::read(text.into(), league, poe2, at).unwrap()) }
pub fn until<T>(what: &str, f: impl Fn() -> Option<T>) -> T {
    let end = Instant::now() + Duration::from_secs(60);
    loop {
        if let Some(t) = f() { return t }
        assert!(Instant::now() < end, "never: {what}");
        std::thread::sleep(Duration::from_millis(1));
    }
}
/// What it says once nothing has changed for a while.
pub fn settled<T>(f: impl Fn() -> Arc<T>) -> Arc<T> {
    let (mut had, mut since) = (f(), Instant::now());
    while since.elapsed() < Duration::from_millis(50) {
        std::thread::sleep(Duration::from_millis(2));
        let now = f();
        if !Arc::ptr_eq(&now, &had) { (had, since) = (now, Instant::now()) }
    }
    had
}
pub fn end(all: &Features, app: &Fake) { assert!(all.stop(Duration::from_secs(60))); assert_eq!(*app.logged.lock().unwrap(), Vec::<String>::new()); }
pub const MARKET: &str = KIND;
