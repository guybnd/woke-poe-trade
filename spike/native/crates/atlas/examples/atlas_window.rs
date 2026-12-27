//! The Atlas strategies window off screen, worked as a player does, on Linux:
//! `atlas_window <out folder>`. A step that does nothing fails it. PoE 1 only, as the tool is.
#[cfg(not(target_os = "linux"))]
fn main() {}
#[cfg(target_os = "linux")]
#[path = "../../window/examples/stage/mod.rs"]
mod stage;
#[cfg(target_os = "linux")]
fn main() { linux::main() }
#[cfg(target_os = "linux")]
mod linux {
use super::stage;
use gpui::{AppContext as _, Bounds, ClipboardItem, Image, ImageFormat, Pixels, Point, point, px};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use woke_atlas::feature::{Atlas, Do, How, Shown};
use woke_atlas::model::Model;
use woke_atlas::strategies::Edit;
use woke_atlas::ui::{AtlasIcon, AtlasWindow};
use woke_atlas::{KIND, tree};
use woke_dock::play::{Play as Dock, Spot};
use woke_feature::*;
use woke_net::prices::book::PriceBook;
use woke_settings::{Game, Settings};

type Answers = Box<dyn Fn(&str, &Value) -> Asked + Send + Sync>;
struct Fake { settings: Mutex<Arc<Value>>, answers: Answers, opened: Mutex<Vec<(String, Value)>>, faults: Mutex<Vec<String>> }
impl App for Fake {
    fn settings(&self) -> Arc<Value> { self.settings.lock().unwrap().clone() }
    fn change(&self, f: &mut dyn FnMut(&mut Value)) { let mut s = self.settings.lock().unwrap(); let mut v = (**s).clone(); f(&mut v); *s = Arc::new(v) }
    fn ask(&self, _: Option<Game>, op: &str, args: &Value) -> Asked { (self.answers)(op, args) }
    fn read_back(&self, _: &str, _: Option<i64>, _: u64, _: u64) -> Vec<(String, Option<i64>)> { vec![] }
    fn chat(&self, _: &str) -> u32 { panic!("chat") }
    fn search_stash(&self, t: &str) { self.opened.lock().unwrap().push(("stash".into(), t.into())) }
    fn sound(&self, _: Sound) {}
    fn open(&self, kind: &str, to: Value) { self.opened.lock().unwrap().push((kind.into(), to)) }
    fn link(&self, _: &str) {}
    fn alert(&self, _: &str, _: &str) {}
    fn tell_page(&self, _: &str, _: Value) {}
    fn log(&self, line: &str) { self.faults.lock().unwrap().push(line.into()) }
}
struct NoGame;
impl woke_screen::Game for NoGame {
    fn bounds(&self) -> Option<woke_screen::image::Rect> { None }
    fn active(&self) -> bool { false }
    fn focused(&self) -> bool { false }
    fn shot(&self, _: woke_screen::image::Rect) -> Result<woke_screen::Image, String> { Err("no game".into()) }
    fn cursor(&self) -> (i32, i32) { (0, 0) }
}
fn shipped() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public") }
fn screens() -> PathBuf { shipped().join("../../testing/fixtures/screens") }
fn data() -> Value { serde_json::from_reader(std::fs::File::open(shipped().join("spare-tree/data.json")).unwrap()).unwrap() }

/// Some prices, made up.
fn book() -> Arc<PriceBook> {
    let line = |(n, c): &(&str, f64)| json!({ "name": n, "chaos": c, "graph": [0, 0, 0, 0, 0, 0, 0] });
    let of = |kind: &str, all: &[(&str, f64)]| json!({ "type": kind, "lines": all.iter().map(line).collect::<Vec<_>>() });
    let all = json!({ "live": true, "overviews": [of("Currency", &[("Divine Orb", 150.), ("Orb of Alchemy", 0.3), ("Vaal Orb", 1.2), ("Exalted Orb", 12.), ("Orb of Scouring", 0.5)]), of("Thread", &[("Breach Thread", 4.5), ("Ritual Thread", 6.), ("Abyss Thread", 2.25)])] });
    Arc::new(PriceBook::read(all.to_string(), "Mirage", false, woke_base::time::now_ms() as f64).unwrap())
}
/// The ways to so many far passives, one after the other.
fn plan(m: &Model, ends: usize, most: usize) -> Vec<u64> {
    let mut far: Vec<u64> = m.p.nodes.values().filter(|n| m.takes(n.id) && matches!(n.kind, woke_builds::passives::Kind::Notable)).map(|n| n.id).collect();
    far.sort_by_key(|id| std::cmp::Reverse(m.path_to(&[], *id).len()));
    let mut all = vec![];
    for id in far.iter().step_by(far.len() / ends) { let mut way = m.path_to(&all, *id); way.reverse(); all.extend(way) }
    all.truncate(most);
    all
}
fn settings(m: &Model) -> Value {
    let (a, b) = (plan(m, 9, m.points - 6), plan(m, 4, 60));
    let one = |id: i64, name: &str, folder: &str, tree: String, more: Value| { let mut v = json!({ "id": id, "name": name, "folder": folder, "treeUrl": tree, "tags": [], "threads": [], "scarabs": "", "notes": "" }); for (k, x) in more.as_object().unwrap() { v[k] = x.clone() } v };
    json!({ "widgets": [
        { "wmId": 5, "wmType": KIND, "wmWants": "show", "selectedId": 1, "folders": ["Juicing", "League start"], "strategies": [
            one(1, "Breach rush", "Juicing", tree::encode(&a, &[]), json!({ "tags": ["fast", "solo"], "league": "Mirage", "threads": [{ "type": "Breach", "count": 5 }, { "type": "Ritual", "count": 3 }], "scarabs": "4x Orb of Alchemy\n1x Vaal Orb\n2x Something of my own", "device": "Fortune favours the brave", "notes": "Skip rare maps.\nRoll for pack size." })),
            one(2, "Abyss with a name so long that it can't fit into its row at all", "Juicing/Slow", tree::encode(&b, &[]), json!({ "threads": [{ "type": "Abyss", "count": 8 }] })),
            one(3, "White maps", "League start", tree::encode(&b[..20], &[]), json!({})),
            one(4, "Empty one", "", String::new(), json!({})),
        ] },
        { "wmId": 8, "wmType": "woke-regex-library", "entries": [
            { "id": 1, "name": "Map mods", "text": "\"!ins$|refl|o el\" \"m q.*(1[0-9].|[7-9].)%\"", "category": "Atlas strategies/Juicing/Breach rush", "tags": [] }, { "id": 2, "name": "Breach maps", "text": "\"breach\"", "category": "Atlas strategies/Juicing/Breach rush", "tags": [] } ] },
        { "wmId": 9, "wmType": "woke-net-worth" }
    ] })
}
fn runs() -> Value { json!({ "league": "Mirage", "rows": [{ "name": "Breach rush", "count": 3, "maps": 24, "fights": 0, "perHour": { "play": 812., "hub": 640., "all": 600. }, "perMapChaos": 61. }, { "name": "White maps", "count": 1, "maps": 4, "fights": 0, "perHour": { "play": -12., "hub": -12., "all": -12. }, "perMapChaos": -3. }] }) }
/// Net worth has the "late" runs once it's set.
static COME: AtomicBool = AtomicBool::new(false);
fn answers(net: &'static str) -> impl Fn(&str, &Value) -> Asked + Send + Sync + 'static {
    let screen = woke_screen::Screen::new(Arc::new(NoGame), Arc::new(|_: &str, _: Value| {}), woke_screen::Ocr::with(PathBuf::from("none"), 1), None);
    move |op, a| match op {
        "doc-get" => Ok(if net == "late" && !COME.load(Ordering::Relaxed) { "null".into() } else { runs().to_string() }),
        "atlas-short-link" => Err("404".into()),
        "atlas-data-kept" | "atlas-data-keep" => Ok("null".into()),
        "atlas-data-download" => { if net == "slow" { std::thread::sleep(Duration::from_secs(3)) } Err("No internet".into()) }
        op => screen.answer(op, a).unwrap_or_else(|| panic!("asked for {op}")).map(|v| v.to_string()),
    }
}

struct Play { r: stage::Run, app: Arc<Fake>, all: Features, h: Handle<Atlas> }
impl Play {
    fn new(out: &str, tag: &str, set: Value, net: &'static str) -> Play {
        let app = Arc::new(Fake { settings: Mutex::new(Arc::new(set)), answers: Box::new(answers(net)), opened: Mutex::default(), faults: Mutex::default() });
        let all = Features::new(app.clone(), Played::new(Game::Poe1, "Mirage"));
        let h = all.add(|| Atlas::new(shipped));
        all.settings(&|_| true);
        let mut entry = <AtlasWindow as woke_window::Body>::first(false);
        for (k, v) in json!({ "wmId": 5, "wmType": KIND, "wmWants": "show" }).as_object().unwrap() { entry[k] = v.clone() }
        let mine = h.clone();
        let mut r = stage::Run::new(out.into(), tag, false, (1900., 1050.), vec![entry], move |a| a.add(move |at, w, cx| { let h = mine.of(at.id); AtlasWindow::new(at, h, w, cx) }));
        all.prices(book());
        r.open(0, None);
        let mut p = Play { r, app, all, h };
        p.until("started", |_| true);
        p
    }
    #[track_caller]
    fn until(&mut self, what: &str, f: impl Fn(&Shown) -> bool) -> Arc<Shown> {
        let from = Instant::now();
        // Of the window's own entry, as it shows it.
        loop { if let Some(s) = self.h.state() && f(&s) { self.r.settle(); return s } assert!(from.elapsed() < Duration::from_secs(20), "{what}"); std::thread::sleep(Duration::from_millis(5)) }
    }
    fn drawn(&mut self) { for _ in 0..5 { std::thread::sleep(Duration::from_millis(60)); self.r.settle() } }
    /// Passives met by going over the tree, right of what lies over it. `f`: the one wanted.
    fn node(&mut self, f: impl Fn(&mut Self) -> bool) -> Point<Pixels> {
        let b: Bounds<Pixels> = self.r.at("tree-map");
        for y in 8..40 { for x in 16..40 {
            let p = b.origin + point(b.size.width * (x as f32 / 40.), b.size.height * (y as f32 / 40.));
            self.r.hover(p);
            if self.r.any("tree-node") && f(self) { return p }
        } }
        panic!("no such passive")
    }
    fn opened(&mut self, kind: &str) -> Value {
        let from = Instant::now();
        loop { { let mut all = self.app.opened.lock().unwrap(); if let Some(i) = all.iter().position(|o| o.0 == kind) { return all.remove(i).1 } } assert!(from.elapsed() < Duration::from_secs(5), "{kind} wasn't opened"); std::thread::sleep(Duration::from_millis(5)) }
    }
    fn end(self) { assert_eq!(*self.app.faults.lock().unwrap(), Vec::<String>::new()); std::mem::forget(self.r); assert!(self.all.stop(Duration::from_secs(5))) }
}
fn dirty(s: &Shown) -> bool { s.library.dirty().next().is_some() }

pub fn main() {
    let out = std::env::args().nth(1).expect("atlas_window <out folder>");
    let icons = shipped().join("../../testing/fixtures/icons");
    woke_ui::art::set_fetch(move |url| std::fs::read(icons.join(url.split_once("poecdn.com/")?.1)).ok());
    woke_panel::item_tip::set_data_root(shipped());
    woke_ui::parts::passive::set(woke_panel::item_tip::passive_tip);
    let core = Arc::new(woke_core::GameData::load(&shipped(), woke_core::Game::Poe1).unwrap());
    woke_ui::parts::item::set(Some(Rc::new(woke_panel::Names { data: core, league: "Mirage".into() })));
    let m = Model::read(&data(), "", &shipped()).unwrap();

    empty(&out);
    worked(&out, &m);
    results(&out, &m);
    imports(&out, &m);
    failed(&out, &m);
    icon(&out, &m);
    println!("all steps");
    std::process::exit(0);
}

fn empty(out: &str) {
    let mut p = Play::new(out, "none", json!({ "widgets": [{ "wmId": 5, "wmType": KIND, "wmWants": "show" }] }), "off");
    p.r.wait("empty-new");
    p.r.shot("empty");
    // The first one: its name is typed right away.
    p.r.click("empty-new");
    p.until("made", |s| s.library.all.len() == 1);
    p.r.wait("tree-map");
    p.drawn();
    p.r.shot("new");
    p.r.key("x");
    p.r.key("enter");
    let s = p.until("named", |s| s.library.all[0].name == "x");
    assert_eq!(s.library.selected, Some(s.library.all[0].id));
    // Its first passives: the way there comes along.
    let at = p.node(|_| true);
    p.r.left(at);
    p.until("taken", dirty);
    p.r.shot("first-points");
    p.end();
}

fn worked(out: &str, m: &Model) {
    let mut p = Play::new(out, "used", settings(m), "off");
    p.r.wait("tree-map");
    p.until("priced", |s| s.prices.is_some());
    p.drawn();
    p.r.shot("open");
    // A passive's tooltip, and it's refunded with what hangs on it.
    let node = p.node(|_| true);
    p.r.later(Duration::from_millis(600));
    p.r.shot("node");
    let was = p.h.state().unwrap().library.tree_of(p.h.state().unwrap().library.picked().unwrap()).to_string();
    p.r.left(node);
    p.until("changed", dirty);
    p.r.wait("dirty");
    p.r.hover(point(px(5.), px(5.)));
    p.drawn();
    p.r.shot("unsaved");
    // Back, and again: by the keys, then by the buttons.
    for (key, on) in [("ctrl-z", false), ("ctrl-y", true), ("ctrl-z", false), ("ctrl-shift-z", true)] { p.r.key(key); p.until(key, |s| dirty(s) == on); }
    p.r.click("tree-undo");
    p.until("undone", |s| !dirty(s));
    p.r.click("tree-redo");
    p.until("redone", dirty);
    p.r.wait("save-as");
    // Save as leaves this one as it was.
    p.r.click("save-as");
    p.r.wait("new-name");
    p.r.shot("save-as");
    p.r.click("save-as-no");
    // The X asks.
    p.r.click("close");
    p.r.wait("unsaved-question");
    p.r.shot("question-window");
    p.r.key("escape");
    p.r.gone("unsaved-question");
    p.r.click("tree-close");
    p.r.wait("unsaved-question");
    p.r.shot("question-tree");
    p.r.click("ask-drop");
    p.until("hidden", |s| s.library.tree_hidden);
    p.r.gone("tree-map");
    p.r.shot("no-tree");
    p.r.click("tree-toggle");
    p.r.wait("tree-map");
    p.r.key("ctrl-s");
    let s = p.h.state().unwrap();
    assert!(dirty(&s) || s.library.tree_of(s.library.picked().unwrap()) != was);
    p.h.act(Do::Edit(Edit::Discard(1)));
    p.until("as it was", |s| !dirty(s));

    // Step back.
    let bar = p.r.at("steps-1");
    p.r.left(point(bar.origin.x + bar.size.width * 0.4, bar.center().y));
    p.until("stepped", |s| s.library.points_of(1).is_some());
    p.drawn();
    p.r.shot("stepping");
    p.r.left(node);
    p.until("all", |s| s.library.points_of(1).is_none());
    // Mechanics, lit and only looked at.
    p.r.click("mechanic-0");
    p.until("lit", |s| s.library.lit.len() == 1);
    let third = p.r.at("mechanic-2").center();
    p.r.hover(third);
    p.drawn();
    p.r.shot("lit");
    p.r.click("mechanics-clear");
    p.until("none lit", |s| s.library.lit.is_empty());

    // The loadout.
    p.r.click("type");
    p.r.wait("pick-type-0");
    p.r.shot("types");
    p.r.click("pick-type-7");
    p.until("another type", |s| s.library.get(1).unwrap().threads[0].kind == "Blight" || s.library.get(1).unwrap().threads[1].kind == "Blight");
    p.r.click("more");
    p.until("one more", |s| s.library.get(1).unwrap().threads.iter().map(|t| t.count).sum::<u32>() == 9);
    p.r.click("add-thread");
    p.until("a third", |s| s.library.get(1).unwrap().threads.len() == 3);
    p.r.click("add-regex");
    p.r.wait("new-regex");
    p.r.shot("add-regex");
    assert!(p.r.back(5));
    p.r.gone("new-regex");
    p.r.click("edit");
    p.r.settle();
    p.r.shot("editing");
    assert!(p.r.back(5));
    p.r.click("regex-folder");
    assert!(p.opened("woke-regex-library")["folder"].is_string());
    p.r.click("runs");
    assert_eq!(p.opened("woke-net-worth")["tab"], "runs");
    let side = p.r.at("loadout");
    p.r.wheel(side.center(), -400.);
    p.r.settle();
    p.r.shot("loadout-end");
    // With WOKE_ARROWS the keys went up again.
    p.r.wheel(side.center(), -400.);
    p.r.settle();
    p.r.click("atlas-compare");
    p.r.settle();
    p.r.shot("compare-menu");
    p.r.click("White maps");
    p.r.settle();
    p.r.wheel(side.center(), -400.);
    p.drawn();
    assert!(p.r.find("compare-add").is_some() || p.r.find("compare-gone").is_some());
    p.r.shot("compared");

    // The list: a menu, a group, one taken out and had back.
    p.r.right("name");
    p.r.settle();
    p.r.shot("row-menu");
    p.r.key("escape");
    let n = p.h.state().unwrap().library.all.len();
    p.h.act(Do::Tree(vec![woke_tree::Change::Remove(vec![2])]));
    p.until("gone", |s| s.library.all.len() == n - 1 && s.note.is_some());
    p.r.shot("removed");
    p.h.act(Do::Undo(p.h.state().unwrap().note.as_ref().unwrap().n));
    p.until("back", |s| s.library.all.len() == n);
    // Nothing found.
    p.r.click("filter");
    for k in ["z", "z", "z"] { p.r.key(k) }
    p.r.settle();
    p.r.shot("no-match");
    p.end();
}

/// "Show me" what runs earned: to the one that has them, though its folder is shut and a filter hides it.
/// A player who types meanwhile keeps the keyboard.
fn results(out: &str, m: &Model) {
    let mut set = settings(m);
    let tool = &mut set["widgets"][0];
    (tool["selectedId"], tool["closedFolders"]) = (4.into(), json!(["Juicing"]));
    let mut p = Play::new(out, "results", set.clone(), "off");
    p.until("the runs", |s| !s.earned.is_empty());
    p.r.gone("saved-1");
    p.r.click("filter");
    for k in ["w", "h", "i"] { p.r.key(k) }
    p.r.gone("saved-4");
    p.r.open(0, Some(json!({ "spot": "results" })));
    p.until("the one with most runs", |s| s.library.selected == Some(1));
    p.r.wait("saved-1");
    p.r.wait("saved-4");
    p.r.shot("found");
    // The keyboard is on its row.
    p.r.key("f2");
    for k in ["q", "enter"] { p.r.key(k) }
    p.until("renamed", |s| s.library.get(1).unwrap().name == "q");
    p.end();

    // In the filter, in the import's box and in the loadout, before the runs are there.
    for (tag, at) in [("typing", "filter"), ("importing", "import"), ("noting", "edit")] {
        COME.store(false, Ordering::Relaxed);
        let mut p = Play::new(out, tag, set.clone(), "late");
        p.r.wait("tree-map");
        p.drawn();
        let asked = Instant::now();
        p.r.open(0, Some(json!({ "spot": "results" })));
        p.r.click(at);
        assert!(p.h.state().unwrap().earned.is_empty() && asked.elapsed() < Duration::from_secs(4), "it still waits for them");
        COME.store(true, Ordering::Relaxed);
        p.h.act(Do::Need { again: false });
        p.until("the runs", |s| !s.earned.is_empty());
        p.drawn();
        assert_eq!(p.h.state().unwrap().library.selected, Some(4), "{at}");
        p.r.gone("saved-1");
        if at == "filter" {
            for k in ["w", "h"] { p.r.key(k) }
            p.r.wait("saved-3");
            p.r.gone("saved-4");
        }
        p.end();
    }
}

fn imports(out: &str, m: &Model) {
    let mut p = Play::new(out, "import", settings(m), "off");
    p.r.click("import");
    p.r.wait("import-box");
    p.r.shot("box");
    for f in ["atlas-tree-website.png", "lab-layout.jpg", "atlas-tree-small-snip.png"] {
        let path = if f.ends_with("jpg") { screens().join("..").join(f) } else { screens().join(f) };
        let bytes = std::fs::read(&path).unwrap();
        let format = if f.ends_with("jpg") { ImageFormat::Jpeg } else { ImageFormat::Png };
        p.r.with(|_, _, cx| cx.write_to_clipboard(ClipboardItem::new_image(&Image::from_bytes(format, bytes))));
        p.r.key("ctrl-v");
    }
    let s = p.until("read", |s| s.import.shots.len() == 3 && s.import.shots.iter().all(|x| x.how != How::Reading));
    println!("read off pictures: {:?}", s.import.shots.iter().map(|x| (x.how, x.own, x.new)).collect::<Vec<_>>());
    assert!(s.import.passives > 50);
    p.drawn();
    p.r.shot("pictures");
    p.r.click("import-go");
    p.until("in", |s| s.import.done == 1);
    p.r.gone("import-box");
    p.drawn();
    p.r.shot("came-in");
    p.r.click("import");
    p.r.with(|_, _, cx| cx.write_to_clipboard(ClipboardItem::new_string("https://poeplanner.com/a/NOPE".into())));
    p.r.key("ctrl-v");
    p.r.click("import-go");
    p.r.wait("import-bad");
    p.r.shot("bad");
    p.end();
}

fn failed(out: &str, m: &Model) {
    let mut set = settings(m);
    set["widgets"][0]["dataUrl"] = "https://raw.githubusercontent.com/x/data.json".into();
    let mut p = Play::new(out, "slow", set, "slow");
    p.r.settle();
    p.r.shot("waiting");
    p.until("failed", |s| s.no_tree.is_some());
    p.r.shot("failed");
    p.end();
    let mut set = settings(m);
    set["widgets"][0]["strategies"][0]["treeUrl"] = "https://www.pathofexile.com/fullscreen-atlas-skill-tree/AAAA".into();
    let mut p = Play::new(out, "bad", set, "off");
    p.r.wait("bad-link");
    p.drawn();
    p.r.shot("link");
    p.end();
}

/// In the hideout: its card, its menu, and what they do.
fn icon(out: &str, m: &Model) {
    let mut p = Play::new(out, "icon", settings(m), "off");
    p.until("priced", |s| s.prices.is_some());
    p.r.with(|s, _, cx| { s.order = vec![]; cx.notify() });
    let mut set = Settings::new(Game::Poe1, json!({ "widgets": [{ "wmId": 5, "wmType": KIND }] }));
    let id = set.book().modules.iter().find(|m| m.widgets.iter().any(|w| w == KIND)).unwrap().id.clone();
    set.set_module(&id, true);
    let h = p.h.clone();
    let d = p.r.with(|s, _, cx| {
        let d = cx.new(|cx| { let mut d = Dock::new(Rc::new(std::cell::RefCell::new(set)), 0., cx); d.add(&h, |h, _| Some(Box::new(AtlasIcon::new(h))), cx); d.state(true, false, false, cx); d });
        s.over = Some(d.clone().into());
        d
    });
    let on = |p: &mut Play, all: &[Spot]| { let (d, all) = (d.clone(), all.iter().map(|s| s.number()).collect::<Vec<_>>()); p.r.with(|_, _, cx| d.update(cx, |d, cx| d.mouse_over(&all, cx))); p.r.settle() };
    let lines = ["2026/12/24 10:00:00 1 abc [DEBUG Client 1] Generating level 60 area \"HideoutLuxurious\" with seed 7", "2026/12/24 10:00:01 2 abc [INFO Client 1] : You have entered Luxurious Hideout."].map(String::from);
    p.r.with(|_, _, cx| d.update(cx, |d, cx| d.log(&lines, cx)));
    let look = |p: &mut Play| p.r.with(|_, _, cx| d.read(cx).core().look("atlas").map(|l| (l.title.clone(), l.menu.len())));
    p.r.settle();
    println!("the icon: {:?}", look(&mut p));
    on(&mut p, &[Spot::Icon("atlas")]);
    on(&mut p, &[Spot::Card("atlas")]);
    p.r.shot("card");
    p.r.with(|_, _, cx| d.update(cx, |d, cx| d.with(cx, |c| c.act("atlas", "search", "0"))));
    assert!(p.opened("stash").is_string());
    p.end();
}
}
