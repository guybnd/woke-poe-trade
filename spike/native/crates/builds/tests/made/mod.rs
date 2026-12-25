//! A made-up app with a builds folder of its own, for the tests and the pictures: the
//! files are real ones, changed by crates/pob as in the app.
#![allow(dead_code)]
pub mod build;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use woke_builds::feature::{Builds, Do, KIND, Outside, Shown};
use woke_core::GameData;
use woke_feature::*;
use woke_pob::Pob;
use woke_pob::launch::Desk;
use woke_settings::Game;

pub fn public() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public") }
fn golden(name: &str) -> Value { serde_json::from_reader(flate2::read::GzDecoder::new(std::fs::File::open(public().join("../../spike/native/goldens").join(name)).unwrap())).unwrap() }
/// The first is one with stages; the rest by their number in the golden, one further.
pub fn xmls(g: Game) -> Vec<String> {
    let mut all: Vec<String> = golden(if two(g) { "loot/build-poe2.json.gz" } else { "loot/build-poe1.json.gz" })["xmls"].as_array().unwrap().iter().map(|x| x.as_str().unwrap().into()).collect();
    let staged = if two(g) { all[1].clone() } else { build::poe1(&woke_builds::passives::Passives::load(&public(), false).unwrap()) };
    all.insert(0, staged);
    all
}
/// Reads of a character, as pathofexile.com's reader gives them.
pub fn reads() -> Vec<Value> { golden("builds/character-poe1.json.gz")["cases"].as_array().unwrap().iter().map(|c| c["s"].clone()).collect() }
pub fn two(g: Game) -> bool { g == Game::Poe2 }

/// Its Recycle Bin is a list, and its programs are none.
pub struct Desktop { dir: PathBuf, pub bin: Mutex<Vec<PathBuf>>, pub shown: Mutex<Vec<PathBuf>> }
impl Desk for Desktop {
    fn documents(&self) -> PathBuf { self.dir.join("documents") }
    fn programs(&self) -> Vec<PathBuf> { vec![] }
    fn command(&self, _: &str) -> Option<String> { None }
    fn show(&self, file: &Path) { self.shown.lock().unwrap().push(file.into()) }
    fn trash(&self, file: &Path) -> Result<(), String> { self.bin.lock().unwrap().push(file.into()); std::fs::remove_file(file).map_err(|e| e.to_string()) }
    fn start(&self, _: &Path) -> Result<(), String> { Err("not in a test".into()) }
}
pub struct Fake { settings: Mutex<Arc<Value>>, pub dir: PathBuf, pobs: [Pob; 2], pub desk: Arc<Desktop>, pub asked: Mutex<Vec<(String, Value)>>, /** What the character reader says. */ pub character: Mutex<Value>, pub signed: Mutex<bool>, pub faults: Mutex<Vec<String>>, pub opened: Mutex<Vec<(String, Value)>>, /** What is on the game's screen, for what is read off it. */ pub screen: Mutex<Option<Arc<woke_screen::Screen>>> }
impl App for Fake {
    fn settings(&self) -> Arc<Value> { self.settings.lock().unwrap().clone() }
    fn change(&self, f: &mut dyn FnMut(&mut Value)) { let mut s = self.settings.lock().unwrap(); let mut v = (**s).clone(); f(&mut v); *s = Arc::new(v) }
    fn ask(&self, game: Option<Game>, op: &str, args: &Value) -> Asked {
        if op.starts_with("tree-overlay") { return self.screen.lock().unwrap().clone().ok_or("no game")?.answer(op, args).unwrap().map(|v| v.to_string()) }
        if op != "pob-xml" { self.asked.lock().unwrap().push((op.into(), args.clone())) }
        Ok(match op {
            "personal-flag" => json!({ "on": true, "signedIn": *self.signed.lock().unwrap() }).to_string(),
            "character-sync" => self.character.lock().unwrap().to_string(),
            _ => self.pobs[two(game.unwrap()) as usize].answer(op, args).unwrap_or_else(|| panic!("asked for {op}"))?.to_string(),
        })
    }
    fn read_back(&self, _: &str, _: Option<i64>, _: u64, _: u64) -> Vec<(String, Option<i64>)> { vec![] }
    fn chat(&self, _: &str) -> u32 { panic!("chat") }
    fn search_stash(&self, t: &str) { self.opened.lock().unwrap().push(("stash".into(), t.into())) }
    fn sound(&self, _: Sound) {}
    fn open(&self, kind: &str, to: Value) { self.opened.lock().unwrap().push((kind.into(), to)) }
    fn link(&self, url: &str) { self.opened.lock().unwrap().push(("link".into(), url.into())) }
    fn alert(&self, _: &str, _: &str) {}
    fn tell_page(&self, topic: &str, data: Value) { self.opened.lock().unwrap().push((topic.into(), data)) }
    fn data_root(&self, _: Game) -> PathBuf { public() }
    fn log(&self, line: &str) { self.faults.lock().unwrap().push(line.into()) }
}
pub struct Data;
impl Outside for Data {
    fn data(&self, g: Game) -> Option<Arc<GameData>> { GameData::load(&public(), if two(g) { woke_core::Game::Poe2 } else { woke_core::Game::Poe1 }).ok().map(Arc::new) }
    fn pictures(&self) -> PathBuf { public() }
}

/// Both games have settings and a folder of builds; the other's must never change.
pub struct Run { pub app: Arc<Fake>, pub all: Features, pub h: Handle<Builds>, pub game: Game }
/// `files`: a build's path in the folder, and its number of `xmls`. `mine`: this game's part of the settings.
pub fn run(tag: &str, game: Game, files: &[(&str, usize)], mine: Value, me: Value) -> Run {
    let dir = std::env::temp_dir().join(format!("woke-builds-{tag}-{}-{}", if two(game) { 2 } else { 1 }, std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let (all, folder) = (xmls(game), dir.join("builds"));
    for (i, (rel, n)) in files.iter().enumerate() {
        let to = folder.join(rel);
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::write(&to, &all[*n]).unwrap();
        std::fs::File::options().append(true).open(&to).unwrap().set_modified(std::time::UNIX_EPOCH + Duration::from_secs(1_760_000_000 + i as u64 * 100_000)).unwrap();
    }
    std::fs::create_dir_all(&folder).unwrap();
    let (here, there) = if two(game) { ("poe2", "poe1") } else { ("poe1", "poe2") };
    let mut w = json!({ "wmId": 5, "wmType": KIND, "fieldsGame": here, "anchor": { "x": 3 }, "byGame": { there: { "activeBuild": "theirs.xml", "buildsDir": dir.join("theirs") } }, "buildsDir": folder, "pinned": [], "activeBuild": null, "followChars": {}, "followOff": [], "loadouts": {} });
    for (k, v) in mine.as_object().unwrap() { w[k] = v.clone() }
    let campaign = if two(game) { json!({ "wmType": "woke-campaign", "poe2": { "state": me } }) } else { json!({ "wmType": "woke-campaign", "state": me }) };
    let regexes = json!({ "wmType": "woke-regex-library", "entries": [{ "id": 1, "name": "Flasks", "text": "life flask", "category": "PoB builds/a" }], "poe2": { "entries": [{ "id": 1, "name": "Runes", "text": "rune", "category": "PoB builds/a" }] } });
    let filter = json!({ "wmType": "woke-loot-filter", "editorHotkey": "Alt + F", "buildRules": { "gems": true, "links": true, "uniques": true, "bases": false, "hideWeapons": false }, "byGame": { "poe2": { "buildRules": { "uniques": true, "bases": false, "hideWeapons": false } } } });
    let one = |id: i64, name: &str, folder: &str| json!({ "id": id, "name": name, "url": format!("https://www.pathofexile.com/{}/Standard/abc{id}", if two(game) { "trade2/search/poe2" } else { "trade/search" }), "category": folder, "openCount": 0 });
    let list = json!({ "folders": [{ "name": "Karui" }], "entries": [one(1, "Rare boots: life, speed", "Karui"), one(2, "", "Karui/Rings"), one(3, "Else", "Other")] });
    let mut searches = json!({ "wmId": 9, "wmType": "woke-trade-searches" });
    if two(game) { searches["poe2"] = list } else { for (k, v) in list.as_object().unwrap() { searches[k] = v.clone() } }
    let settings = json!({ "woke": {}, "widgets": [w, campaign, regexes, filter, searches] });
    let desk = Arc::new(Desktop { dir: dir.clone(), bin: Mutex::default(), shown: Mutex::default() });
    let app = Arc::new(Fake { settings: Mutex::new(Arc::new(settings)), pobs: [false, true].map(|two| Pob::new(two, desk.clone(), None)), dir, desk, asked: Mutex::default(), character: Mutex::new(json!({})), signed: Mutex::new(false), faults: Mutex::default(), opened: Mutex::default(), screen: Mutex::default() });
    let all = Features::new(app.clone(), Played::new(game, "Mirage"));
    let h = all.add(|| Builds::new(Arc::new(Data)));
    all.settings(&|k| k == KIND);
    Run { app, all, h, game }
}
impl Run {
    #[track_caller]
    pub fn until(&self, what: &str, f: impl Fn(&Shown) -> bool) -> Arc<Shown> {
        let end = Instant::now() + Duration::from_secs(20);
        loop {
            if let Some(s) = self.h.state() && f(&s) { return s }
            if Instant::now() > end { panic!("{what}: {:?}", self.h.state().map(|s| (s.builds.iter().map(|b| b.e.rel_path.clone()).collect::<Vec<_>>(), s.picked.as_ref().map(|p| p.0.clone()), s.note.clone(), s.error.clone(), s.mine().clone()))) }
            std::thread::sleep(Duration::from_millis(2));
        }
    }
    pub fn act(&self, what: Do) { self.h.act(what) }
    pub fn id(&self, rel: &str) -> i64 { self.h.state().unwrap().at(rel).unwrap_or_else(|| panic!("no {rel}")).id }
    #[track_caller]
    pub fn said(&self, text: &str) -> Arc<Shown> { self.until(text, |s| s.note.as_ref().is_some_and(|n| n.text == text)) }
    /// Undo what was just said.
    pub fn undo(&self) { self.act(Do::Undo(self.h.state().unwrap().note.as_ref().unwrap().n)) }
    pub fn set(&self, f: impl Fn(&mut Value)) { self.app.change(&mut |s| f(s)); self.all.settings(&|k| k == KIND) }
    pub fn tool(&self) -> Value { self.app.settings()["widgets"][0].clone() }
    pub fn regexes(&self) -> Value { self.app.settings()["widgets"][2].clone() }
    pub fn files(&self) -> Vec<String> {
        fn walk(d: &Path, root: &Path, out: &mut Vec<String>) { for e in std::fs::read_dir(d).into_iter().flatten().flatten() { let p = e.path(); if p.is_dir() { walk(&p, root, out) } else { out.push(p.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/")) } } }
        let (root, mut out) = (self.app.dir.join("builds"), vec![]);
        walk(&root, &root, &mut out);
        out.sort();
        out
    }
}
impl Drop for Run { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.app.dir); } }

/// The game's window: one picture, that can be another one next.
pub struct Still(pub Mutex<Arc<woke_screen::Image>>);
impl woke_screen::Game for Still {
    fn bounds(&self) -> Option<woke_screen::image::Rect> { let i = self.0.lock().unwrap(); Some(woke_screen::image::Rect { x: 0, y: 0, w: i.w, h: i.h }) }
    fn active(&self) -> bool { true }
    fn focused(&self) -> bool { true }
    fn shot(&self, part: woke_screen::image::Rect) -> Result<woke_screen::Image, String> { Ok(self.0.lock().unwrap().crop(part)) }
    fn cursor(&self) -> (i32, i32) { (5, 5) }
}
pub fn shot(name: &str) -> Arc<woke_screen::Image> {
    let mut i = image::open(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../testing/fixtures/screens").join(name)).unwrap().into_rgba8();
    for p in i.chunks_exact_mut(4) { p.swap(0, 2) }
    Arc::new(woke_screen::Image { w: i.width() as i32, h: i.height() as i32, data: i.into_raw().into() })
}
/// What the app reads of it.
pub fn screen(name: &str) -> Arc<woke_screen::Screen> { Arc::new(woke_screen::Screen::new(Arc::new(Still(Mutex::new(shot(name)))), Arc::new(|_: &str, _: Value| {}), woke_screen::Ocr::with(PathBuf::from("none"), 1), None)) }
