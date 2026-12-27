//! The four windows of the reads, their icons' cards and the scan area box, off
//! screen: `reads_window <out folder> [essence|soul|wickerman|solver]`. On Linux. They're worked as a player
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
use gpui::{AppContext as _, Entity, point, px};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Mutex, OnceLock, Weak};
use std::time::{Duration, Instant};
use woke_base::time::now_ms;
use woke_dock::play::{Id, Play as Dock, Spot, Tool};
use woke_feature::log::Opened;
use woke_feature::*;
use woke_net::prices::book::PriceBook;
use woke_reads::essence::Essences;
use woke_reads::solver::Solver;
use woke_reads::soul_cores::SoulCores;
use woke_reads::ui::*;
use woke_reads::wickerman::Wickerman;
use woke_settings::{Game, Settings};
use woke_window::{Body, Windows};

fn repo() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..") }
fn golden() -> Value {
    let mut text = vec![];
    brotli_decompressor::Decompressor::new(std::fs::File::open(repo().join("spike/native/goldens/reads/reads.json.br")).unwrap(), 1 << 16).read_to_end(&mut text).unwrap();
    serde_json::from_slice(&text).unwrap()
}

#[derive(Default)]
struct Fake { settings: Mutex<Arc<Value>>, all: OnceLock<Weak<Features>>, answers: Mutex<BTreeMap<String, Asked>>, asked: Mutex<Vec<String>> }
impl App for Fake {
    fn settings(&self) -> Arc<Value> { self.settings.lock().unwrap().clone() }
    fn change(&self, f: &mut dyn FnMut(&mut Value)) {
        { let mut s = self.settings.lock().unwrap(); let mut v = (**s).clone(); f(&mut v); *s = Arc::new(v) }
        // As the app does, from another thread.
        let all = self.all.get().unwrap().clone();
        std::thread::spawn(move || if let Some(a) = all.upgrade() { a.settings(&|_| true) });
    }
    fn ask(&self, _: Option<Game>, op: &str, _: &Value) -> Asked { self.asked.lock().unwrap().push(op.into()); self.answers.lock().unwrap().get(op).cloned().unwrap_or(Ok("null".into())) }
    fn read_back(&self, _: &str, _: Option<i64>, _: u64, _: u64) -> Vec<(String, Option<i64>)> { vec![] }
    fn chat(&self, _: &str) -> u32 { 0 }
    fn search_stash(&self, _: &str) {}
    fn sound(&self, _: Sound) {}
    fn open(&self, _: &str, _: Value) {}
    fn marks(&self, target: &str) { self.asked.lock().unwrap().push(target.into()) }
    fn link(&self, _: &str) {}
    fn alert(&self, _: &str, _: &str) {}
    fn tell_page(&self, _: &str, _: Value) {}
    fn data_root(&self, _: Game) -> PathBuf { repo().join("renderer/public") }
    fn log(&self, line: &str) { println!("log: {line}") }
}

struct Play { r: Run, app: Arc<Fake>, all: Arc<Features>, kind: &'static str, poe2: bool, line: u64 }
impl Play {
    fn new<F: Feature + Default, W: Body>(out: &Path, tag: &str, poe2: bool, more: Value, answers: &[(&str, Value)], window: impl Fn(Handle<F>, woke_window::At, &mut gpui::Window, &mut gpui::Context<W>) -> W + 'static) -> (Play, Handle<F>) {
        let app = Arc::new(Fake::default());
        let mut entry = W::first(poe2);
        for (k, v) in json!({ "wmId": 3, "wmType": W::KIND, "wmWants": "show" }).as_object().unwrap().iter().chain(more.as_object().unwrap()) { entry[k] = v.clone() }
        *app.settings.lock().unwrap() = Arc::new(json!({ "widgets": [entry] }));
        for (op, v) in answers.iter().chain(&[("ocr-check", json!({ "ok": true }))]) { app.answers.lock().unwrap().insert((*op).into(), Ok(v.to_string())); }
        let all = Arc::new(Features::new(app.clone(), Played::new(if poe2 { Game::Poe2 } else { Game::Poe1 }, "Mirage")));
        app.all.set(Arc::downgrade(&all)).unwrap();
        let h = all.add(F::default);
        all.settings(&|_| true);
        all.log_opened(Opened { path: "a".into(), poe2, id: 1, at: 0 });
        let mine = h.clone();
        let r = Run::new(out.into(), tag, poe2, (1280., 800.), vec![entry], move |a: &mut Windows| a.add(move |at, w, cx| window(h.clone(), at, w, cx)));
        (Play { r, app, all, kind: W::KIND, poe2, line: 0 }, mine)
    }
    fn until(&mut self, what: &str, f: impl Fn(&Play) -> bool) {
        let end = Instant::now() + Duration::from_secs(5);
        while !f(self) { self.r.settle(); assert!(Instant::now() < end, "{}: {what}", self.r.tag) }
        self.r.settle();
    }
    /// Until the app was asked for it, since the last look.
    fn asks(&mut self, op: &str) { let op = op.to_string(); self.until(&op, |p| { let mut a = p.app.asked.lock().unwrap(); let had = a.contains(&op); if had { a.clear() } had }) }
    fn saved(&mut self, what: &str, f: impl Fn(&Value) -> bool) { self.until(what, |p| f(&p.app.settings()["widgets"][0])) }
    fn enter(&mut self, area: &str, name: &str, level: u32) {
        self.line += 1;
        let line = format!("2026/11/04 21:40:{:02} {} cff94598 [DEBUG Client 21088] Generating level {level} area \"{area}\" with seed 5", self.line, self.line);
        let said = format!("2026/11/04 21:40:{:02} {} cff94598 [INFO Client 21088] : You have entered {name}.", self.line, self.line);
        self.all.log_lines("a", &[line, said], |_| Some(now_ms()), self.line);
        self.r.settle();
    }
    /// Its icon over the game, with the card of a mouse on it.
    fn dock<F: Feature, T: Tool + 'static>(&mut self, id: Id, h: &Handle<F>, icon: fn(Handle<F>) -> T) -> Entity<Dock> {
        let mut set = Settings::new(if self.poe2 { Game::Poe2 } else { Game::Poe1 }, json!({ "widgets": [{ "wmId": 3, "wmType": self.kind }] }));
        let module = set.book().modules.iter().find(|m| m.widgets.iter().any(|w| w == self.kind)).unwrap().id.clone();
        set.set_module(&module, true);
        let h = h.clone();
        let d = self.r.with(move |s, _, cx| {
            s.over = None;
            let d = cx.new(|cx| { let mut d = Dock::new(Rc::new(std::cell::RefCell::new(set)), 0., cx); d.add(&h, move |h, _| Some(Box::new(icon(h))), cx); d.state(true, false, false, cx); d });
            s.over = Some(d.clone().into());
            d
        });
        let look = |p: &mut Play| { let d = d.clone(); p.r.with(|_, _, cx| d.read(cx).core().look(id).is_some_and(|l| l.show)) };
        let end = Instant::now() + Duration::from_secs(5);
        while !look(self) { self.r.settle(); assert!(Instant::now() < end, "no icon of {id}") }
        self.over(&d, Spot::Icon(id));
        d
    }
    fn over(&mut self, d: &Entity<Dock>, on: Spot) { let (d, n) = (d.clone(), on.number()); self.r.with(|_, _, cx| d.update(cx, |d, cx| d.mouse_over(&[n], cx))); self.r.settle() }
}

pub fn main() {
    let out = PathBuf::from(std::env::args().nth(1).expect("reads_window <out folder>"));
    let public = repo().join("renderer/public");
    let icons = repo().join("testing/fixtures/icons");
    woke_ui::art::set_fetch(move |url| std::fs::read(icons.join(url.split_once("poecdn.com/")?.1)).ok());
    woke_panel::item_tip::set_data_root(public.clone());
    let names = |poe2: bool| {
        let data = Arc::new(woke_core::data::GameData::load(&public, if poe2 { woke_core::Game::Poe2 } else { woke_core::Game::Poe1 }).unwrap());
        woke_ui::parts::item::set(Some(Rc::new(woke_panel::Names { data, league: "Mirage".into() })));
    };
    let g = golden();
    names(false);
    let only = std::env::args().nth(2);
    for (name, steps) in [("essence", essence as fn(&Path, &Value)), ("soul", soul_cores), ("wickerman", wickerman), ("solver", solver)] {
        if only.as_ref().is_some_and(|o| o != name) { continue }
        if name == "solver" { names(true) }
        steps(&out, &g);
    }
    println!("all steps");
    std::process::exit(0);
}
fn book(g: &Value) -> Arc<PriceBook> { Arc::new(PriceBook::read(g["feed"].to_string(), "Mirage", false, now_ms() as f64).unwrap()) }

fn essence(out: &Path, g: &Value) {
    let prices = json!([{ "ts": now_ms() - 60_000, "divine": 80, "items": g["screens"]["prices"].as_object().unwrap().iter().map(|(n, c)| json!({ "type": "Essence", "name": n, "chaos": c })).collect::<Vec<_>>() }]);
    let (mut p, h) = Play::new::<Essences, _>(out, "essence", false, json!({}), &[("market-latest", prices)], EssenceWindow::new);
    p.r.open(0, None);
    p.r.wait("toggle");
    p.r.shot("empty");
    p.r.click("read-once");
    p.asks("woke-essence-once:3");
    p.r.click("toggle");
    p.asks("essence-scan-start");
    p.all.told("essence-scan", &json!({ "type": "state", "running": true }));
    for (i, shot) in g["screens"]["one"].as_array().unwrap().iter().filter(|s| !s[2].is_null()).enumerate() {
        p.all.told("essence-scan", &json!({ "type": "reading", "reading": { "lines": shot[1], "at": { "x": 0.08 * i as f64, "y": 0.5 } } }));
    }
    p.r.wait("clear");
    p.r.shot("list");
    let verdict = p.r.at("verdict-Misery · Rage · Scorn");
    p.r.hover(verdict.center());
    p.r.later(Duration::from_millis(700));
    p.r.shot("why");
    p.r.click("clear");
    p.r.gone("clear");
    p.r.click("note-undo");
    p.r.wait("clear");
    p.all.told("essence-scan", &json!({ "type": "state", "running": false, "message": "Game window not found." }));
    p.r.settle();
    p.r.shot("trouble");
    p.all.told("essence-scan", &json!({ "type": "state", "running": true, "paused": true }));
    p.r.settle();
    let d = p.dock("essence-scan", &h, EssenceIcon::new);
    p.r.wait("state");
    p.over(&d, Spot::Card("essence-scan"));
    p.r.shot("card");
    std::mem::forget(p);
}

fn soul_cores(out: &Path, g: &Value) {
    let page = json!({ "page": { "lines": g["soul"]["lines"] } });
    let (mut p, h) = Play::new::<SoulCores, _>(out, "soul-cores", false, json!({}), &[(woke_net::prices::overview::OP, page)], SoulCoresWindow::new);
    let _keep = h;
    p.all.prices(book(g));
    p.r.open(0, None);
    p.r.wait("count");
    p.r.shot("list");
    let best = g["soul"]["ranked"][0][0][0].as_str().unwrap().to_string();
    let row = p.r.at(&format!("gem-{best}"));
    p.r.hover(row.center());
    p.r.later(Duration::from_millis(700));
    p.r.shot("hover");
    p.r.left(row.center());
    p.r.settle();
    p.r.shot("rolls");
    p.r.click("pays-only");
    p.r.settle();
    p.r.shot("pays");
    let core = p.r.all("core-Finesse").pop().expect("Finesse");
    p.r.left(core.center());
    p.saved("the core", |s| s["core"] == "finesse");
    p.r.shot("finesse");
    std::mem::forget(p);
}

fn wickerman(out: &Path, g: &Value) {
    let (mut p, h) = Play::new::<Wickerman, _>(out, "wickerman", false, json!({}), &[], WickermanWindow::new);
    p.r.open(0, None);
    p.r.wait("viscera-Adherent's Crown");
    p.r.shot("no-prices");
    p.all.prices(book(g));
    p.r.settle();
    p.r.shot("plain");
    let row = p.r.at("viscera-Adherent's Crown");
    p.r.hover(row.center());
    p.r.later(Duration::from_millis(700));
    p.r.shot("hover");
    p.r.left(row.center());
    p.r.settle();
    p.r.shot("open");
    let at = p.r.at("versions");
    p.r.hover(at.center());
    p.r.later(Duration::from_millis(700));
    p.r.shot("versions");
    p.r.click("slot");
    p.r.wait("Torso");
    p.r.shot("slots");
    p.r.click("Torso");
    p.r.gone("viscera-Adherent's Crown");
    p.r.shot("torso");
    // A click so soon after the pick would count as the one that shut the list.
    std::thread::sleep(Duration::from_millis(400));
    p.r.click("slot");
    p.r.wait("All slots");
    p.r.click("All slots");
    p.r.wait("viscera-Adherent's Crown");
    p.r.left(point(at.right(), at.bottom() + px(18.)));
    for c in "life".chars() { p.r.key(Box::leak(c.to_string().into_boxed_str())) }
    p.r.settle();
    p.r.shot("search");
    // A zone that drops several: its icon comes up.
    p.enter("MapWorldsTropicalIsland", "Tropical Island", 83);
    p.r.shot("in-a-zone");
    let d = p.dock("wickerman", &h, WickermanIcon::new);
    p.over(&d, Spot::Card("wickerman"));
    p.r.shot("card");
    std::mem::forget(p);
}

fn solver(out: &Path, g: &Value) {
    let (mut p, h) = Play::new::<Solver, _>(out, "solver", true, json!({}), &[], SolverWindow::new);
    p.r.open(0, None);
    p.r.wait("read");
    p.r.shot("empty");
    p.r.click("scan-area");
    p.asks("woke-runeshape-area:3");
    p.r.click("read");
    p.asks("woke-runeshape-read:3");
    p.all.told("runeshape-scan", &json!({ "type": "state", "running": true, "once": true }));
    let shot = g["screens"]["runes"].as_array().unwrap().iter().max_by_key(|s| s[2].as_array().unwrap().len()).unwrap();
    p.all.told("runeshape-scan", &json!({ "type": "reading", "reading": { "data": { "kind": "combos", "rows": shot[1] } } }));
    p.r.wait("name-0");
    p.r.shot("names");
    p.r.click("name-0");
    p.r.settle();
    p.r.shot("naming");
    p.r.click("Arcane Rune");
    p.saved("the name", |s| s["glyphs"][0][2] == "arcane");
    for rune in ["power", "moon", "arcane", "tidal"] { h.act(woke_reads::solver::Do::Carry(rune.into())) }
    p.saved("carried", |s| s["carried"].as_array().unwrap().len() == 4);
    p.r.shot("carried");
    // One of each colour, and one that stays without a name. What it is shows at once.
    let was = h.state().unwrap().carried.iter().map(|c| c.id.clone()).collect::<Vec<_>>();
    for rune in ["opulent", "wisdom", "glyph:ab339b9bd5535353"] { h.act(woke_reads::solver::Do::Carry(rune.into())) }
    p.saved("each colour", |s| s["carried"].as_array().unwrap().len() == was.len() + 3);
    p.r.settle();
    p.r.shot("colours");
    let at = p.r.at("rune-glyph:ab339b9bd5535353");
    p.r.hover(at.center());
    p.r.later(Duration::from_millis(50));
    p.r.shot("no-name");
    for rune in ["opulent", "wisdom", "glyph:ab339b9bd5535353"] { h.act(woke_reads::solver::Do::Carry(rune.into())) }
    p.saved("those off again", |s| s["carried"].as_array().unwrap().len() == was.len());
    p.r.click("rune-moon");
    p.saved("one less", |s| s["carried"].as_array().unwrap().len() == 3);
    p.r.click("clear");
    p.saved("none", |s| s["carried"].as_array().unwrap().is_empty());
    p.r.click("note-undo");
    p.saved("back", |s| s["carried"].as_array().unwrap().len() == 3);
    p.all.told("runeshape-scan", &json!({ "type": "state", "running": true, "once": false }));
    p.r.settle();
    let d = p.dock("runeshape-scan", &h, SolverIcon::new);
    p.over(&d, Spot::Card("runeshape-scan"));
    p.r.shot("card");
    // The instructions go for good, and the ? has them back.
    let closed = |p: &mut Play| { let d = d.clone(); p.r.with(|_, _, cx| { let s = d.read(cx).core().world.settings.clone(); let s = s.borrow().value["woke"]["dock"]["closedTips"].clone(); s }) };
    p.r.click("help-close");
    p.over(&d, Spot::Card("runeshape-scan"));
    assert_eq!(closed(&mut p), json!(["scan-steps"]));
    p.r.shot("card-short");
    p.all.told("runeshape-scan", &json!({ "type": "state", "running": false }));
    p.r.settle();
    p.r.shot("card-short-passive");
    p.r.click("help-open");
    p.over(&d, Spot::Card("runeshape-scan"));
    assert_eq!(closed(&mut p), json!([]));
    p.r.at("legend");
    // The runes over the game, in the map they were taken in: as they come, with the mouse on one, and named.
    p.enter("MapSteppe", "Steppe", 79);
    for rune in ["opulent", "wisdom", "glyph:ab339b9bd5535353"] { h.act(woke_reads::solver::Do::Carry(rune.into())) }
    p.until("the bar", |_| h.state().is_some_and(|s| s.bar && s.carried.len() == 6));
    let set = Settings::new(Game::Poe2, json!({ "widgets": [] }));
    let of = h.clone();
    let bar = p.r.with(move |s, _, cx| {
        let bar = cx.new(|cx| { let mut b = Bar::new(of, Rc::new(std::cell::RefCell::new(set)), Rc::new(|_| false), cx); b.state(true, false, cx); b });
        s.order.clear();
        s.over = Some(bar.clone().into());
        bar
    });
    p.r.settle();
    p.r.at("carried-bar");
    p.r.shot("bar");
    let b = bar.clone();
    p.r.with(|_, _, cx| b.update(cx, |b, cx| b.mouse_over(&[0x5000_0001], cx)));
    p.r.shot("bar-tip");
    h.act(woke_reads::solver::Do::Names(true));
    p.saved("names", |s| s["barNames"] == true);
    p.r.with(|_, _, cx| bar.update(cx, |b, cx| b.state(true, true, cx)));
    p.r.settle();
    let at = p.r.at("rune-opulent");
    p.r.hover(at.center());
    p.r.shot("bar-names");
    std::mem::forget(p);
}
}
