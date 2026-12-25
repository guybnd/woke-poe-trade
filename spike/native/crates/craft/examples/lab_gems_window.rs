//! The Lab gems window and its part of the Labyrinth's card off screen, with a day's real prices:
//! `lab_gems_window <out folder>`. On Linux. A step that does nothing fails it.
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
use std::io::Read;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock, Weak};
use std::time::{Duration, Instant};
use woke_craft::gems::Mode;
use woke_craft::lab_gems::{KIND, LabGems, Shown};
use woke_craft::ui::{LabGemsIcon, LabGemsWindow};
use woke_dock::play::Play as Dock;
use woke_dock::play::Spot;
use woke_feature::*;
use woke_net::prices::book::PriceBook;
use woke_settings::{Game, Settings};

fn repo() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../..") }

#[derive(Default)]
struct Fake { settings: Mutex<Arc<Value>>, all: OnceLock<Weak<Features>> }
impl App for Fake {
    fn settings(&self) -> Arc<Value> { self.settings.lock().unwrap().clone() }
    fn change(&self, f: &mut dyn FnMut(&mut Value)) {
        { let mut s = self.settings.lock().unwrap(); let mut v = (**s).clone(); f(&mut v); *s = Arc::new(v) }
        // As the app does, from another thread.
        let all = self.all.get().unwrap().clone();
        std::thread::spawn(move || if let Some(a) = all.upgrade() { a.settings(&|_| true) });
    }
    fn ask(&self, _: Option<Game>, op: &str, _: &Value) -> Asked { Err(format!("nobody asked for {op}")) }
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
/// A real day's gems, from the rules' own test.
fn book() -> Arc<PriceBook> {
    let mut text = String::new();
    flate2::read::GzDecoder::new(std::fs::File::open(repo().join("spike/native/goldens/craft/lab-gems.ndjson.gz")).unwrap()).read_to_string(&mut text).unwrap();
    let day: Value = serde_json::from_str(text.lines().next().unwrap()).unwrap();
    // Written by hand: the reader looks for its words in this order.
    let gems: Vec<String> = day["items"].as_array().unwrap().iter().map(|i| {
        let graph: Vec<Value> = (0..7).map(|n| if n < i[4].as_u64().unwrap() { Value::Null } else { json!(0) }).collect();
        format!("{{\"name\":{},\"variant\":{},\"chaos\":{},\"graph\":{}}}", i[1], i[2], i[3], json!(graph))
    }).collect();
    let coins = "{\"name\":\"Divine Orb\",\"chaos\":180,\"graph\":[0]},{\"name\":\"Offering to the Goddess\",\"chaos\":30,\"graph\":[0]}";
    Arc::new(PriceBook::read(format!("{{\"live\":true,\"overviews\":[{{\"type\":\"Currency\",\"lines\":[{coins}]}},{{\"type\":\"SkillGem\",\"lines\":[{}]}}]}}", gems.join(",")), "Mirage", false, woke_base::time::now_ms() as f64).unwrap())
}

struct Play { r: Run, h: Handle<LabGems>, app: Arc<Fake>, all: Arc<Features> }
impl Play {
    fn until(&mut self, what: &str, f: impl Fn(&Shown) -> bool) -> Arc<Shown> {
        let end = Instant::now() + Duration::from_secs(5);
        loop {
            if let Some(s) = self.h.state().filter(|s| f(s)) { self.r.settle(); return s }
            assert!(Instant::now() < end, "{what}");
            std::thread::sleep(Duration::from_millis(2));
        }
    }
    fn saved(&self) -> Value { self.app.settings()["widgets"][0].clone() }
    fn sum(&mut self) -> Arc<woke_craft::lab_gems::Sums> { self.until("sums", |s| s.sums.is_some()).sums.clone().unwrap() }
}

pub fn main() {
    let out = PathBuf::from(std::env::args().nth(1).expect("lab_gems_window <out folder>"));
    let (public, icons) = (repo().join("renderer/public"), repo().join("testing/fixtures/icons"));
    woke_ui::art::set_fetch(move |url| std::fs::read(icons.join(url.split_once("poecdn.com/")?.1)).ok());
    woke_panel::item_tip::set_data_root(public.clone());
    let data = Arc::new(woke_core::data::GameData::load(&public, woke_core::Game::Poe1).unwrap());
    woke_ui::parts::item::set(Some(std::rc::Rc::new(woke_panel::Names { data, league: "Mirage".into() })));

    let app = Arc::new(Fake::default());
    let mut entry = <LabGemsWindow as woke_window::Body>::first(false);
    for (k, v) in json!({ "wmId": 3, "wmType": KIND, "wmWants": "show" }).as_object().unwrap() { entry[k] = v.clone() }
    *app.settings.lock().unwrap() = Arc::new(json!({ "widgets": [entry] }));
    let all = Arc::new(Features::new(app.clone(), Played::new(Game::Poe1, "Mirage")));
    app.all.set(Arc::downgrade(&all)).ok().unwrap();
    let h = all.add(LabGems::default);
    all.settings(&|_| true);
    let mine = h.clone();
    let mut r = Run::new(out, "poe1", false, (1280., 900.), vec![entry], move |a| a.add(move |at, w, cx| LabGemsWindow::new(at, h.clone(), w, cx)));
    r.open(0, None);
    r.shot("lab-gems-no-prices");
    let mut p = Play { r, h: mine, app, all };
    p.all.prices(book());
    let s = p.sum();
    p.r.wait("pool-Red");
    p.r.shot("lab-gems");
    // Another gem to bring, by its row and by the list.
    p.r.click("state-1");
    p.until("the row", |s| s.set.state == "1");
    assert_eq!(p.saved()["gemState"], "1");
    p.r.click("gem-state");
    p.r.shot("lab-gems-states");
    p.r.click("20 / 20%");
    p.until("the list", |s| s.set.state == "20/20");
    // A gem's tooltip.
    let top = s.rolls[0].top[0].name.clone();
    let at = p.r.at(&format!("gem-{top}")).center();
    p.r.hover(at);
    p.r.later(Duration::from_millis(900));
    p.r.shot("lab-gems-tip");
    // Thin gems left out, and a run.
    p.r.click("skip-thin");
    let floor = p.until("skips", |s| s.set.skip_thin).sums.clone().unwrap();
    assert!(floor.best_roll() <= s.best_roll());
    p.r.click("runner");
    p.until("runs", |s| s.sums.as_ref().is_some_and(|x| x.ran.is_some()));
    p.r.wait("run-profit");
    p.r.shot("lab-gems-runner");
    p.r.click("skip-thin");
    p.until("counts them", |s| !s.set.skip_thin);
    // The bases of single gems.
    p.r.at("ev-Red");
    p.r.at("state-20/20");
    p.r.click("tab-Specific gem");
    let one = p.until("bases", |s| s.set.one_gem).sums.clone().unwrap();
    assert_eq!(p.saved()["view"], "specific");
    let base = one.picks[0].pick.base.clone();
    p.r.click(&format!("base-{base}"));
    p.r.wait("versions");
    p.r.click("gem-mode");
    p.r.click("I pick the version");
    p.until("chosen", |s| s.set.mode == Mode::Choose);
    let first = p.sum().picks[0].pick.base.clone();
    if first != base { p.r.click(&format!("base-{first}")) }
    p.r.wait("best-version");
    p.r.shot("lab-gems-bases");
    // A least profit, typed.
    let least = p.sum().picks[3].profit.floor();
    p.r.click("min-profit");
    p.r.key("ctrl-a");
    for c in least.to_string().chars() { p.r.key(Box::leak(c.to_string().into_boxed_str())) }
    p.r.key("enter");
    let few = p.until("least", |s| s.set.min_profit == least).sums.clone().unwrap();
    assert_eq!(few.picks.len(), 4);
    p.r.shot("lab-gems-least");
    icon(&mut p);
    println!("done");
    std::process::exit(0);
}

/// In the lab: the icon, on its own here, for the Labyrinth's isn't there.
fn icon(p: &mut Play) {
    let h = p.h.clone();
    let mut set = Settings::new(Game::Poe1, json!({ "widgets": [{ "wmId": 3, "wmType": KIND }] }));
    set.set_module("lab-gems", true);
    let d = p.r.with(|s, _, cx| {
        use gpui::AppContext as _;
        let d = cx.new(|cx| { let mut d = Dock::new(std::rc::Rc::new(std::cell::RefCell::new(set)), 0., cx); d.add(&h, |h, _| Some(Box::new(LabGemsIcon::new(h))), cx); d.state(true, false, false, cx); d });
        s.over = Some(d.clone().into());
        d
    });
    let line = |t: &str, n: u32| format!("2026/11/04 21:40:0{n} {n} cff94598 [DEBUG Client 21088] {t}");
    let shows = |p: &mut Play| { let d = d.clone(); p.r.with(|_, _, cx| d.read(cx).core().look("lab-gems").is_some_and(|l| l.show)) };
    assert!(!shows(p));
    let lines = [line("Generating level 75 area \"EndGame_Labyrinth_boss_2_ladder\" with seed 5", 1), line("Generating level 75 area \"EndGame_Labyrinth_branch_1\" with seed 5", 2)];
    let to = d.clone();
    p.r.with(move |_, _, cx| to.update(cx, |d, cx| d.log(&lines, cx)));
    p.r.settle();
    assert!(shows(p), "no icon in the lab");
    let on = |p: &mut Play, s: Spot| { let (d, n) = (d.clone(), s.number()); p.r.with(|_, _, cx| d.update(cx, |d, cx| d.mouse_over(&[n], cx))); p.r.settle() };
    on(p, Spot::Icon("lab-gems"));
    p.r.wait("lab-ev-Red");
    on(p, Spot::Card("lab-gems"));
    p.r.shot("lab-gems-card");
    let [a, b] = ["Red", "Green"].map(|c| p.r.at(&format!("lab-ev-{c}")).center().y);
    println!("a card row is {} high", (a - b).abs());
}
}
