//! The Map mods window and its card off screen with a made-up game, in both
//! games: `map_mods_window <out folder>`. On Linux. It's worked as a player
//! does, and a step that does nothing fails it.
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
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use woke_feature::*;
use woke_map_mods::feature::{CARD, KIND, MapMods, Shown};
use woke_map_mods::ui::{MapCheckWindow, MapModsWindow};
use woke_settings::Game;

fn public() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public") }
#[derive(Default)]
struct Fake { settings: Mutex<Arc<Value>>, did: Mutex<Vec<String>> }
impl Fake {
    fn did(&self, what: String) { self.did.lock().unwrap().push(what) }
    fn entry(&self, kind: &str) -> Value { self.settings()["widgets"].as_array().unwrap().iter().find(|w| w["wmType"] == kind).cloned().unwrap_or(Value::Null) }
}
impl App for Fake {
    fn settings(&self) -> Arc<Value> { self.settings.lock().unwrap().clone() }
    fn change(&self, f: &mut dyn FnMut(&mut Value)) { let mut s = self.settings.lock().unwrap(); let mut v = (**s).clone(); f(&mut v); *s = Arc::new(v) }
    fn ask(&self, _: Option<Game>, op: &str, _: &Value) -> Asked { panic!("{op}") }
    fn read_back(&self, _: &str, _: Option<i64>, _: u64, _: u64) -> Vec<(String, Option<i64>)> { vec![] }
    fn chat(&self, _: &str) -> u32 { 0 }
    fn search_stash(&self, t: &str) { self.did(format!("stash {t}")) }
    fn sound(&self, _: Sound) {}
    fn open(&self, kind: &str, to: Value) { self.did(format!("open {kind} {to}")) }
    fn link(&self, url: &str) { self.did(format!("link {url}")) }
    fn alert(&self, _: &str, _: &str) {}
    fn tell_page(&self, _: &str, _: Value) {}
    fn data_root(&self, _: Game) -> PathBuf { public() }
    fn log(&self, line: &str) { println!("log: {line}") }
}
struct Play { out: PathBuf, h: Handle<MapMods>, r: Run, app: Arc<Fake>, all: Features }
impl Play {
    fn new(out: PathBuf, game: Game, tag: &str, more: Value) -> Play {
        let poe2 = game == Game::Poe2;
        let app = Arc::new(Fake::default());
        let mut tool = <MapModsWindow as woke_window::Body>::first(poe2);
        for (k, v) in json!({ "wmId": 3, "wmType": KIND, "wmWants": "show", "hotkey": "Alt + M", "regexHotkey": "Alt + R" }).as_object().unwrap().iter().chain(more.as_object().unwrap()) { tool[k] = v.clone() }
        let mut card = <MapCheckWindow as woke_window::Body>::first(poe2);
        for (k, v) in json!({ "wmId": 4, "wmType": CARD, "wmWants": "show" }).as_object().unwrap() { card[k] = v.clone() }
        let entries = vec![tool, card];
        *app.settings.lock().unwrap() = Arc::new(json!({ "widgets": entries, "woke": { "off": [] } }));
        let all = Features::new(app.clone(), Played::new(game, "Mirage"));
        let h = all.add(MapMods::new);
        let r = Run::new(out.clone(), tag, poe2, (1280., 1080.), entries, { let h = h.clone(); move |a| { let c = h.clone(); a.add(move |at, w, cx| MapModsWindow::new(at, h.clone(), w, cx)); a.add(move |at, w, cx| MapCheckWindow::new(at, c.clone(), w, cx)) } });
        let mut p = Play { out, h, r, app, all };
        p.told();
        p
    }
    /// A picture, and beside it what a Windows test would be told of it.
    fn shot(&mut self, name: &str) {
        self.r.shot(name);
        let [areas, words] = self.r.places();
        std::fs::write(self.out.join(format!("{name}-{}.json", self.r.tag)), json!({ "areas": areas, "words": words }).to_string()).unwrap();
    }
    /// Typed into the box over the list, looked at, and taken out again.
    fn find(&mut self, what: &'static str, name: &str) {
        self.r.click("find");
        for i in 0..what.len() { self.r.key(&what[i..=i]) }
        self.shot(name);
        self.r.click("clear");
    }
    fn told(&mut self) { self.all.settings(&|k| k == KIND || k == CARD); self.r.settle() }
    fn until(&mut self, what: &str, f: impl Fn(&Shown, &Fake) -> bool) {
        let end = Instant::now() + Duration::from_secs(10);
        loop { self.r.settle(); if let Some(s) = self.h.state() && f(&s, &self.app) { return } assert!(Instant::now() < end, "{}: {what}: {:?}", self.r.tag, self.app.did.lock().unwrap()) }
    }
    fn is(&mut self, what: &str, at: &str, f: impl Fn(&Value) -> bool) { let at = at.to_owned(); self.until(what, |_, a| f(a.entry(KIND).pointer(&at).unwrap_or(&Value::Null))) }
    /// One of the buttons side by side.
    fn side(&mut self, group: &str, i: usize) { let g = self.r.at(group); let b = self.r.all(&i.to_string()).into_iter().find(|b| g.contains(&b.center())).expect(group); self.r.left(b.center()); self.told() }
    fn copy(&mut self, text: &str) { self.all.told(topics::ITEM, &json!({ "target": KIND, "text": text, "position": { "x": 900, "y": 300 }, "screen": { "w": 1280, "h": 1080 } })); self.until("card", |s, _| s.card.is_some()) }
}
const MAP: &str = include_str!("../../../../../testing/fixtures/items/map-rare-t16.txt");
const WAYSTONE: &str = "Item Class: Waystones\nRarity: Rare\nGrim Route\nWaystone (Tier 15)\n--------\nRevives Available: 2 (augmented)\nItem Rarity: +56% (augmented)\nWaystone Drop Chance: +95% (augmented)\n--------\nItem Level: 80\n--------\n{ Suffix Modifier \"y\" }\n-5(-6--4)% maximum Player Resistances\n--------\nCan be used in a Map Device.";
const LOGBOOK: &str = "Item Class: Expedition Logbooks\nRarity: Normal\nExpedition Logbook\n--------\nItem Level: 80";

fn one(out: PathBuf) {
    let mut p = Play::new(out.clone(), Game::Poe1, "poe1", json!({}));
    let start = Instant::now();
    p.r.open(0, None);
    p.r.wait("rate-1");
    println!("first list {} ms", start.elapsed().as_millis());
    p.shot("maps");
    p.find("temporal", "found");
    // A click rates, and the row stays where it is.
    let was = p.r.all("rate-10");
    p.r.click("rate-10");
    p.is("rated", "/profiles/0/ratings", |v| v.as_object().is_some_and(|o| o.len() == 7));
    assert_eq!(p.r.all("rate-10"), was);
    p.r.right("rate-11");
    p.shot("rating-menu");
    p.r.click("Bad");
    p.is("bad", "/profiles/0/ratings", |v| v.as_object().is_some_and(|o| o.len() == 8));
    p.r.click("presets");
    p.is("unfolded", "/presetsOpen", |v| v == true);
    p.r.wait("preset-no-leech");
    p.r.click("preset-no-leech");
    p.is("preset", "/profiles/0/ratings", |v| v.as_object().is_some_and(|o| o.len() != 8));
    p.shot("maps-rated");
    p.side("filter", 1);
    p.shot("maps-only-rated");
    p.side("filter", 0);
    p.r.click("weight-rarity-4");
    p.is("weight", "/weights/rarity", |v| v == 2.);
    p.r.click("copy");
    p.r.click("paste");
    p.until("pasted", |_, a| a.did.lock().unwrap().iter().any(|d| d.starts_with("stash ")));
    p.r.click("save");
    p.r.wait("save-box");
    p.shot("save");
    p.r.click("save-it");
    p.until("saved", |_, a| a.entry("woke-regex-library").is_object());
    p.shot("saved");
    // Saved again it only gets another name; another search of that name overwrites it.
    p.r.click("save");
    p.r.wait("save-box");
    p.shot("rename");
    p.r.click("cancel");
    // A rating given in the price check shows here: it's the same settings.
    p.app.change(&mut |v| for w in v["widgets"].as_array_mut().unwrap() { if w["wmType"] == KIND { w["profiles"][0]["ratings"]["Monsters are Hexproof"] = "deadly".into() } });
    p.told();
    p.until("told", |s, _| s.entry.as_ref().is_some_and(|e| e.set.profile().ratings(woke_price::maps::settings::Mode::Maps).get("Monsters are Hexproof").is_some()));
    // Typed, and a mod is found; Escape clears it first.
    p.r.click("min-quantity");
    for k in ["8", "0"] { p.r.key(k) } // As it is typed, with no Enter.
    p.is("minimum", "/profiles/0/mins/quantity", |v| v == 80.);
    p.r.click("t17-mods");
    p.is("no T17", "/profiles/0/hideT17", |v| v == true);
    p.shot("no-t17");
    p.r.click("t17-mods");
    p.is("T17", "/profiles/0/hideT17", |v| v != true);
    p.r.click("sort");
    p.shot("sort-menu");
    p.r.click("More currency");
    p.r.wait("want-all");
    p.shot("sorted");
    let row = p.r.at("mod-1").center();
    p.r.hover(row);
    p.r.later(Duration::from_millis(900));
    p.shot("mod-tooltip");
    p.r.click("want-all");
    p.is("wanted", "/profiles/0/ratings", |v| v.as_object().is_some_and(|o| o.values().filter(|r| *r == "good").count() > 5));
    p.r.click("sort");
    p.r.click("Rated first");
    p.shot("wanted");
    for t in ["Heist", "Charts", "Planner"] { p.r.click(t); p.r.settle(); p.shot(&t.to_lowercase()) }
    p.r.wait("search-trade");
    p.r.click("plan-1");
    p.r.click("goal-More currency");
    p.shot("planner-currency");
    p.r.click("search-trade");
    p.until("trade", |_, a| a.did.lock().unwrap().iter().any(|d| d.contains("trade")));
    p.copy(MAP);
    p.r.open(1, None);
    p.r.wait("verdict");
    p.shot("card");
    // Folded it's its title bar alone, and whole again when another map is checked.
    let whole = p.r.at("verdict");
    p.r.click("small");
    p.shot("card-folded");
    assert!(p.r.all("verdict").is_empty() && p.r.all("close-card").is_empty());
    p.r.open(1, None);
    p.r.wait("verdict");
    assert_eq!(p.r.at("verdict"), whole);
    assert!(p.r.at("close-card").top() > p.r.at("card").bottom());
    p.copy("Item Class: Belts\nRarity: Normal\nLeather Belt\n--------\nItem Level: 80");
    p.shot("card-not-a-map");
    p.r.open(0, Some(json!({ "rewards": true })));
    p.shot("edit-rewards");
    println!("{:?}", p.app.did.lock().unwrap());
    std::mem::forget(p);
}
fn two(out: PathBuf) {
    let mut p = Play::new(out.clone(), Game::Poe2, "poe2", json!({}));
    p.r.open(0, None);
    p.r.wait("rate-1");
    p.shot("waystones");
    p.find("penetrates", "found");
    let n = p.app.entry(KIND)["poe2"]["waystone"]["ratings"].as_object().unwrap().len();
    p.r.click("rate-8");
    p.is("rated", "/poe2/waystone/ratings", |v| v.as_object().is_some_and(|o| o.len() == n + 1));
    p.side("highlight", 1);
    p.shot("waystones-skip");
    p.side("highlight", 0);
    for (t, key) in [("Tablets", "tablet"), ("Planner", "planner"), ("Juice", "juice"), ("Trials", "trials"), ("Expedition", "expedition")] {
        p.r.click(t);
        p.is(t, "/poe2/tab", |v| v == key);
        p.told();
        p.shot(key);
    }
    p.r.click("rate-1");
    p.is("remnant", "/poe2/expedition/ratings", |v| v.as_object().is_some_and(|o| o.len() == 1));
    p.copy(WAYSTONE);
    p.r.open(1, None);
    p.r.wait("verdict");
    p.shot("card");
    p.copy(LOGBOOK);
    p.r.settle();
    p.shot("card-logbook");
    std::mem::forget(p);
}
pub fn main() {
    let out = PathBuf::from(std::env::args().nth(1).expect("map_mods_window <out folder>"));
    let icons = public().join("../../testing/fixtures/icons");
    woke_ui::art::set_fetch(move |url| std::fs::read(icons.join(url.split_once("poecdn.com/")?.1)).ok());
    woke_panel::item_tip::set_data_root(public());
    for game in [Game::Poe1, Game::Poe2] {
        let data = Arc::new(woke_core::data::GameData::load(&public(), if game == Game::Poe2 { woke_core::Game::Poe2 } else { woke_core::Game::Poe1 }).unwrap());
        woke_ui::parts::item::set(Some(std::rc::Rc::new(woke_panel::Names { data, league: "Mirage".into() })));
        if game == Game::Poe1 { one(out.clone()) } else { two(out.clone()) }
    }
}
}
