//! The League mechanics window and its icon off screen, in both games, with
//! prices of a real day: `mechanics_window <out folder>`. On Linux. It's worked
//! as a player does, and a step that does nothing fails it.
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
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, Weak};
use std::time::{Duration, Instant};
use woke_base::time::now_ms;
use woke_dock::play::{Play as Dock, Spot};
use woke_feature::log::Opened;
use woke_feature::*;
use woke_mechanics::feature::{KIND, Mechanics};
use woke_mechanics::ui::{MechanicsIcon, MechanicsWindow};
use woke_net::prices::book::PriceBook;
use woke_settings::{Game, Settings};

fn repo() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..") }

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

/// poe.ninja's rows of a real day, from the tests' own files.
fn book(poe2: bool) -> Arc<PriceBook> {
    let read = |p: &str| serde_json::from_slice::<Value>(&std::fs::read(repo().join(p)).unwrap()).unwrap();
    let mut by_kind: BTreeMap<String, Vec<String>> = BTreeMap::new();
    // Written by hand: the reader looks for its words in this order.
    let mut row = |kind: &str, name: &str, variant: &str, chaos: f64, gaps: usize, at: usize| {
        let variant = if variant.is_empty() { String::new() } else { format!("\"variant\":{},", json!(variant)) };
        let graph: Vec<Value> = (0..7).map(|i| if i < gaps { Value::Null } else { json!((i * (at % 9)) as i64 - 12) }).collect();
        let vol = if poe2 { format!(",\"vol\":{}", if at % 7 == 3 { 0.03 } else { 40. }) } else { String::new() };
        by_kind.entry(kind.into()).or_default().push(format!("{{\"name\":{},{variant}\"chaos\":{chaos},\"graph\":{}{vol}}}", json!(name), json!(graph)));
    };
    if poe2 {
        for (i, (k, v)) in read("testing/fixtures/price-readers/poe2.json").as_object().unwrap().iter().enumerate() {
            let (ns, name) = k.split_once(' ').unwrap();
            let Some(chaos) = v.as_f64().or(v["tip"].as_f64()) else { continue };
            row(match ns { "UNIQUE" => "UniqueArmours", "GEM" => "LineageSupportGems", _ => "Currency" }, name, "", chaos, 0, i);
        }
        for (i, name) in ["Sanguine Iron", "Sovereign Iron", "Sanguar Resin", "Eternal Gold", "Bloodvial of the Lost Men"].iter().enumerate() { row("Forgemarks", name, "", 4.5 * (i + 1) as f64, 0, i) }
    } else {
        for (n, i) in read("testing/fixtures/drops/poe1-prices.json")["items"].as_array().unwrap().iter().enumerate() {
            row(i[0].as_str().unwrap(), i[1].as_str().unwrap(), i[2].as_str().unwrap(), i[3].as_f64().unwrap(), i[4].as_u64().unwrap() as usize, n)
        }
        for (i, name) in ["Expedition Scarab", "Expedition Scarab of Runefinding", "Expedition Scarab of Archaeology"].iter().enumerate() { row("Scarab", name, "", 0.7 * (i + 1) as f64, 0, i) }
    }
    let mut all: Vec<String> = by_kind.iter().map(|(k, l)| format!("{{\"type\":\"{k}\",\"lines\":[{}]}}", l.join(","))).collect();
    // Not priced yet this league: an older league's price stands in.
    if poe2 { all.push("{\"type\":\"Verisium\",\"est\":1,\"lines\":[{\"name\":\"Uhtred's Crest of the Sun\",\"chaos\":90,\"graph\":[]},{\"name\":\"Thaumaturgic Flux (Level 7)\",\"chaos\":3,\"graph\":[]}]}".into()) }
    Arc::new(PriceBook::read(format!("{{\"live\":true,\"overviews\":[{}]}}", all.join(",")), "Mirage", poe2, now_ms() as f64).unwrap())
}

struct Play { r: Run, app: Arc<Fake>, all: Arc<Features>, h: Handle<Mechanics>, poe2: bool }
impl Play {
    fn new(out: PathBuf, poe2: bool, more: Value, prices: bool) -> Play {
        let app = Arc::new(Fake::default());
        let mut entry = <MechanicsWindow as woke_window::Body>::first(poe2);
        for (k, v) in json!({ "wmId": 3, "wmType": KIND, "wmWants": "show" }).as_object().unwrap().iter().chain(more.as_object().unwrap()) { entry[k] = v.clone() }
        *app.settings.lock().unwrap() = Arc::new(json!({ "widgets": [entry] }));
        let all = Arc::new(Features::new(app.clone(), Played::new(if poe2 { Game::Poe2 } else { Game::Poe1 }, "Mirage")));
        app.all.set(Arc::downgrade(&all)).unwrap();
        let h = all.add(Mechanics::default);
        all.settings(&|_| true);
        if prices { all.prices(book(poe2)) }
        let mine = h.clone();
        let mut r = Run::new(out, if poe2 { "poe2" } else { "poe1" }, poe2, (1280., 800.), vec![entry], move |a| a.add(move |at, w, cx| MechanicsWindow::new(h.clone(), at, w, cx)));
        r.open(0, None);
        Play { r, app, all, h: mine, poe2 }
    }
    /// What is saved, once it's as wanted: 5 s at most.
    fn saved(&mut self, what: &str, f: impl Fn(&Value) -> bool) {
        let end = Instant::now() + Duration::from_secs(5);
        while !f(&self.app.settings()["widgets"][0]) { self.r.settle(); assert!(Instant::now() < end, "{}: {what}: {}", self.r.tag, self.app.settings()["widgets"][0]) }
        self.r.settle();
    }
    fn pick(&mut self, id: &str) {
        // Down the list to it, as the wheel goes.
        let list = self.r.at("mechanics");
        for by in [30., -4., -4., -4., -4.] {
            if self.r.find(&format!("mechanic-{id}")).is_some_and(|b| list.contains(&b.center()) && b.bottom() < list.bottom()) { break }
            self.r.wheel(list.center(), by);
            self.r.settle();
        }
        self.r.click(&format!("mechanic-{id}")); let id = id.to_string(); self.saved("picked", |s| s["tab"] == *id);
    }
    fn line(&self, text: &str, n: u32) { self.all.log_lines("a", &[format!("2026/11/04 21:40:0{n} {n} cff94598 [DEBUG Client 21088] {text}")], |_| Some(now_ms()), n as u64) }
}

pub fn main() {
    let out = PathBuf::from(std::env::args().nth(1).expect("mechanics_window <out folder>"));
    let public = repo().join("renderer/public");
    let icons = repo().join("testing/fixtures/icons");
    woke_ui::art::set_fetch(move |url| std::fs::read(icons.join(url.split_once("poecdn.com/")?.1)).ok());
    woke_panel::item_tip::set_data_root(public.clone());
    for poe2 in [false, true] {
        let data = Arc::new(woke_core::data::GameData::load(&public, if poe2 { woke_core::Game::Poe2 } else { woke_core::Game::Poe1 }).unwrap());
        woke_ui::parts::item::set(Some(std::rc::Rc::new(woke_panel::Names { data, league: "Mirage".into() })));
        let mut p = Play::new(out.clone(), poe2, json!({ "tab": "expedition" }), false);
        p.r.shot("no-prices");
        std::mem::forget(p);
        let mut p = Play::new(out.clone(), poe2, json!({}), true);
        window(&mut p);
        icon(&mut p);
        println!("{}: all steps", p.r.tag);
        std::mem::forget(p);
    }
    std::process::exit(0);
}
fn window(p: &mut Play) {
    // A new window: never the league's own first.
    p.r.wait("skip-thin");
    p.r.shot("first");
    p.pick("expedition");
    p.r.shot("expedition");
    p.r.click("skip-thin");
    p.saved("thin ones too", |s| s["skipThin"] == false);
    p.r.shot("thin");
    p.r.click("tips");
    p.saved("unfolded", |s| s["tipsOpen"] == true);
    p.r.at("tips-list");
    p.r.shot("tips");
    p.r.click("names");
    p.saved("with names", |s| s["railNames"] == true);
    p.r.shot("names");
    if p.poe2 {
        for id in ["breach", "ritual", "ultimatum"] { p.pick(id); p.r.shot(id) }
    } else {
        for id in ["harvest", "covens", "settlers", "bestiary"] { p.pick(id); p.r.shot(id) }
        // One family of beasts, and all again.
        let kind = p.r.at("kind-The Wilds");
        p.r.left(kind.center());
        let end = Instant::now() + Duration::from_secs(5);
        while p.h.state().unwrap().open.as_ref().unwrap().groups[0].picked.is_none() { p.r.settle(); assert!(Instant::now() < end, "no kind picked") }
        p.r.settle();
        p.r.shot("one-kind");
        syndicate(p);
    }
    // Opened at a mechanic, one that was hidden.
    let id = if p.poe2 { "citadels" } else { "settlers" };
    let key = if p.poe2 { "poe2Hidden" } else { "hidden" };
    p.app.change(&mut |s| s["widgets"][0][key] = json!([id]));
    p.r.gone(&format!("mechanic-{id}"));
    p.r.open(0, Some(json!({ "tab": id })));
    p.saved("shown again", |s| s["tab"] == id && s[key] == json!([]));
    p.r.at(&format!("mechanic-{id}"));
}
fn syndicate(p: &mut Play) {
    p.pick("betrayal");
    p.r.shot("betrayal");
    p.r.click("star");
    p.saved("starred", |s| s["betrayalStars"].as_array().unwrap().len() == 1);
    p.r.click("board");
    p.r.at("board-cells");
    p.r.click("cell-Aisling|0");
    p.saved("starred on the board", |s| s["betrayalStars"].as_array().unwrap().iter().any(|k| k == "Aisling|0"));
    p.r.shot("board");
    // A plain wheel goes along to the last members; their divisions stay in sight.
    let (cells, was) = (p.r.at("board-cells"), p.r.at("cell-Aisling|1"));
    p.r.wheel(cells.center(), -9.);
    p.r.settle();
    assert!(p.r.find("cell-Aisling|1").is_none_or(|b| b.left() < was.left() - gpui::px(100.)), "the board stays where it was");
    p.r.shot("board-end");
    p.r.click("at-Aisling-0");
    p.saved("in place", |s| s["betrayalAt"]["Aisling"] == 0);
    p.r.shot("goals");
    assert!(p.r.back(3) && p.r.find("board-cells").is_none());
}

/// Over the game: the icon and its card.
fn icon(p: &mut Play) {
    let h = p.h.clone();
    let mut set = Settings::new(if p.poe2 { Game::Poe2 } else { Game::Poe1 }, json!({ "widgets": [{ "wmId": 3, "wmType": KIND }, { "wmId": 4, "wmType": "woke-runeshape-scan", "scanHotkey": "Ctrl + F6" }] }));
    for id in ["runeshape-scan".to_string(), set.book().modules.iter().find(|m| m.widgets.iter().any(|w| w == KIND)).unwrap().id.clone()] { set.set_module(&id, true) }
    let d = p.r.with(|s, _, cx| {
        use gpui::AppContext as _;
        let d = cx.new(|cx| { let mut d = Dock::new(std::rc::Rc::new(std::cell::RefCell::new(set)), 0., cx); d.add(&h, |h, _| Some(Box::new(MechanicsIcon::new(h))), cx); d.state(true, false, false, cx); d });
        s.over = Some(d.clone().into());
        d
    });
    let look = |p: &mut Play| { let d = d.clone(); p.r.with(|_, _, cx| d.read(cx).core().look("mechanics").map(|l| (l.title.clone(), l.show))) };
    let until = |p: &mut Play, title: &str, show: bool| { let end = Instant::now() + Duration::from_secs(5); while look(p).filter(|l| l.1).map(|l| l.0) != show.then(|| title.to_string()) { p.r.settle(); assert!(Instant::now() < end, "{title}: {:?}", look(p)) } };
    let on = |p: &mut Play, s: Spot| { let (d, n) = (d.clone(), s.number()); p.r.with(|_, _, cx| d.update(cx, |d, cx| d.mouse_over(&[n], cx))); p.r.settle() };
    let act = |p: &mut Play, act: &'static str, arg: String| { let d = d.clone(); p.r.with(|_, _, cx| d.update(cx, |d, cx| d.with(cx, |c| c.act("mechanics", act, &arg)))); p.r.settle() };
    p.all.log_opened(Opened { path: "a".into(), poe2: p.poe2, id: 1, at: 0 });
    p.line("Generating level 65 area \"HideoutLuxurious\" with seed 1", 1);
    until(p, "", false);
    p.line(if p.poe2 { "Generating level 80 area \"ExpeditionLogBook_Swamp\" with seed 5" } else { "Generating level 83 area \"ExpeditionLogBook_Coast\" with seed 5" }, 2);
    until(p, "Expedition", true);
    p.saved("along with the place", |s| s["tab"] == "expedition");
    p.r.at("here");
    on(p, Spot::Icon("mechanics"));
    p.r.wait("group-0");
    on(p, Spot::Card("mechanics"));
    p.r.shot("card");
    if !p.poe2 {
        p.line("Tujen, the Haggler: Fancy a wager?", 3);
        p.r.wait("vendor-here");
        p.r.shot("card-vendor");
        p.line("Generating level 83 area \"BetrayalSafeHouse1\" with seed 6", 4);
        until(p, "Betrayal", true);
        on(p, Spot::Card("mechanics"));
        p.r.shot("card-goals");
    } else {
        p.r.at("key-tip");
        woke_mechanics::ui::key_used("woke-runeshape-read:4");
        p.r.gone("key-tip");
        p.line("Generating level 80 area \"BreachDomain_01\" with seed 6", 4);
        until(p, "Breach", true);
        p.r.shot("card-breach");
    }
    let (key, id) = if p.poe2 { ("poe2Hidden", "breach") } else { ("hidden", "betrayal") };
    act(p, "hide", String::new());
    p.saved("hidden", |s| s[key] == json!([id]));
    until(p, "", false);
    act(p, "undo", id.into());
    p.saved("back", |s| s[key] == json!([]));
    act(p, "follow", "off".into());
    p.saved("stays", |s| s["autoSwitch"] == false);
    p.line("Generating level 80 area \"ExpeditionLogBook_Swamp\" with seed 7", 5);
    until(p, "Expedition", true);
    assert_eq!(p.app.settings()["widgets"][0]["tab"], id);
    act(p, "activate", String::new());
    p.saved("opens where you are", |s| s["tab"] == "expedition");
}
}
