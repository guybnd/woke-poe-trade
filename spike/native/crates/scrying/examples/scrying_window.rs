//! The Scrying window off screen, with prices of a real day: `scrying_window <out folder>`.
//! On Linux. It's worked as a player does, and a step that does nothing fails it.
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
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, Weak};
use std::time::{Duration, Instant};
use woke_base::time::now_ms;
use woke_core::{GameData, Namespace};
use woke_feature::*;
use woke_net::prices::book::PriceBook;
use woke_scrying::KIND;
use woke_scrying::feature::{Outside, Scrying, State};
use woke_scrying::scry::Quote;
use woke_scrying::ui::ScryingWindow;
use woke_settings::Game;

fn repo() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..") }

#[derive(Default)]
struct Fake { settings: Mutex<Arc<Value>>, all: OnceLock<Weak<Features>>, links: Mutex<Vec<String>> }
impl App for Fake {
    fn settings(&self) -> Arc<Value> { self.settings.lock().unwrap().clone() }
    fn change(&self, f: &mut dyn FnMut(&mut Value)) {
        { let mut s = self.settings.lock().unwrap(); let mut v = (**s).clone(); f(&mut v); *s = Arc::new(v) }
        let all = self.all.get().unwrap().clone();
        std::thread::spawn(move || if let Some(a) = all.upgrade() { a.settings(&|_| true) });
    }
    fn data_root(&self, _: Game) -> PathBuf { repo().join("renderer/public") }
    fn ask(&self, _: Option<Game>, op: &str, _: &Value) -> Asked { panic!("{op}") }
    fn read_back(&self, _: &str, _: Option<i64>, _: u64, _: u64) -> Vec<(String, Option<i64>)> { vec![] }
    fn chat(&self, _: &str) -> u32 { 0 }
    fn search_stash(&self, _: &str) {}
    fn sound(&self, _: Sound) {}
    fn open(&self, _: &str, _: Value) {}
    fn link(&self, u: &str) { self.links.lock().unwrap().push(u.into()) }
    fn alert(&self, _: &str, _: &str) {}
    fn tell_page(&self, _: &str, _: Value) {}
    fn log(&self, line: &str) { panic!("{line}") }
}
/// The trade site, with the game's real items.
struct Site { data: Arc<GameData>, asked: Mutex<Vec<String>>, found: Mutex<HashMap<String, Quote>>, none: Mutex<HashSet<String>> }
impl Outside for Site {
    fn areas(&self, _: &Played, names: &[String]) -> Option<HashMap<String, String>> { Some(names.iter().filter_map(|n| Some((n.clone(), self.data.items_by_ref(Namespace::Area, n)?.first()?.trade_disc.clone()?))).collect()) }
    fn quote(&self, _: &Played, map: &str) -> Option<Quote> { self.found.lock().unwrap().get(map).copied() }
    fn is_none_listed(&self, _: &Played, map: &str) -> bool { self.none.lock().unwrap().contains(map) }
    fn is_asked(&self, map: &str) -> bool { self.asked.lock().unwrap().iter().any(|m| m == map) }
    fn look_up(&self, _: &Played, maps: &[String]) { *self.asked.lock().unwrap() = maps.to_vec() }
    fn ask(&self, _: &Played, map: &str) { self.asked.lock().unwrap().insert(0, map.into()) }
    fn stop(&self) { self.asked.lock().unwrap().clear() }
    fn page(&self, _: &Played, area: &str) -> Option<String> { Some(format!("https://trade/{area}")) }
}
/// poe.ninja's rows of a real day, and orbs of some maps.
fn book() -> Arc<PriceBook> {
    let all: Value = serde_json::from_slice(&std::fs::read(repo().join("testing/fixtures/drops/poe1-prices.json")).unwrap()).unwrap();
    let mut by_kind: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut row = |kind: &str, name: &str, chaos: f64| by_kind.entry(kind.into()).or_default().push(format!("{{\"name\":{},\"chaos\":{chaos},\"graph\":[0,1,2,3,4,5,6]}}", json!(name)));
    for i in all["items"].as_array().unwrap() { if i[2] == "" && i[0] != "ScryingOrb" { row(i[0].as_str().unwrap(), i[1].as_str().unwrap(), i[3].as_f64().unwrap()) } }
    // The fixture has few cards: enough of them to tell maps apart.
    for (n, c) in [("The Doctor", 1100.), ("The Nurse", 140.), ("The Fiend", 4200.), ("House of Mirrors", 31_000.), ("Unrequited Love", 9000.), ("The Patient", 18.), ("Rain of Chaos", 0.4), ("The Union", 1.2), ("The Enlightened", 60.), ("Brother's Stash", 500.), ("The Wolf's Legacy", 0.6), ("The Hoarder", 0.9)] { row("DivinationCard", n, c) }
    for (n, c) in [("Spider Forest", 12.), ("Cemetery", 350.), ("Tower", 1.)] { row("ScryingOrb", n, c) }
    let all: Vec<String> = by_kind.iter().map(|(k, l)| format!("{{\"type\":\"{k}\",\"lines\":[{}]}}", l.join(","))).collect();
    Arc::new(PriceBook::read(format!("{{\"live\":true,\"overviews\":[{}]}}", all.join(",")), "Mirage", false, now_ms() as f64).unwrap())
}
struct Play { r: Run, app: Arc<Fake>, all: Arc<Features>, h: Handle<Scrying>, site: Arc<Site> }
impl Play {
    fn new(out: PathBuf, tag: &str, data: Arc<GameData>, more: Value, prices: bool, to: Option<Value>) -> Play {
        let app = Arc::<Fake>::default();
        let mut entry = <ScryingWindow as woke_window::Body>::first(false);
        for (k, v) in json!({ "wmId": 4, "wmType": KIND, "wmWants": "show" }).as_object().unwrap().iter().chain(more.as_object().unwrap()) { entry[k] = v.clone() }
        *app.settings.lock().unwrap() = Arc::new(json!({ "widgets": [entry] }));
        let all = Arc::new(Features::new(app.clone(), Played::new(Game::Poe1, "Mirage")));
        app.all.set(Arc::downgrade(&all)).unwrap();
        let site = Arc::new(Site { data, asked: Default::default(), found: Default::default(), none: Default::default() });
        let mine = site.clone();
        let h = all.add(move || Scrying::new(mine.clone()));
        all.settings(&|_| true);
        if prices { all.prices(book()) }
        let of = h.clone();
        let mut r = Run::new(out, tag, false, (1920., 1080.), vec![entry], move |a| a.add(move |at, w, cx| ScryingWindow::new(of.clone(), at, w, cx)));
        r.open(0, to);
        Play { r, app, all, h, site }
    }
    fn until(&mut self, what: &str, f: impl Fn(&State, &Value) -> bool) {
        let end = Instant::now() + Duration::from_secs(8);
        while !self.h.state().is_some_and(|s| f(&s, &self.app.settings()["widgets"][0])) { assert!(Instant::now() < end, "{}: {what}", self.r.tag); self.r.settle() }
        self.r.settle();
    }
    fn open(&self) -> String { let s = self.h.state().unwrap(); s.rows[s.open.unwrap()].map.clone() }
}

pub fn main() {
    let out = PathBuf::from(std::env::args().nth(1).expect("scrying_window <out folder>"));
    let public = repo().join("renderer/public");
    let icons = repo().join("testing/fixtures/icons");
    woke_ui::art::set_fetch(move |url| std::fs::read(icons.join(url.split_once("poecdn.com/")?.1)).ok());
    woke_panel::item_tip::set_data_root(public.clone());
    let data = Arc::new(GameData::load(&public, woke_core::Game::Poe1).unwrap());
    woke_ui::parts::item::set(Some(std::rc::Rc::new(woke_panel::Names { data: data.clone(), league: "Mirage".into() })));

    let mut p = Play::new(out.clone(), "poe1", data.clone(), json!({}), false, None);
    p.until("the maps", |s, _| s.ready);
    p.r.shot("no-prices");
    std::mem::forget(p);

    // From the search: at its map.
    let mut p = Play::new(out.clone(), "poe1", data.clone(), json!({}), true, Some(json!({ "saved": "Tower Map" })));
    p.until("the map asked for", |s, e| s.open.is_some_and(|i| s.rows[i].map == "Tower Map") && e["selected"] == "Tower Map");
    std::mem::forget(p);

    let mut p = Play::new(out, "poe1", data, json!({}), true, None);
    p.until("rows", |s, _| !s.rows.is_empty());
    let best = p.open();
    p.r.wait(&format!("map-{best}"));
    p.r.shot("first");
    // Your map: the gains go down.
    p.r.click("from");
    p.r.shot("maps-menu");
    p.r.key("escape");
    p.app.change(&mut |s| s["widgets"][0]["fromMap"] = "Spider Forest Map".into());
    p.until("your map", |s, _| s.from.is_some());
    p.r.click("cards");
    p.r.shot("cards-menu");
    p.r.key("escape");
    // Its orb alone, then the rest.
    p.r.click("orb-price");
    p.until("asked", |s, _| s.asked.len() == 1);
    p.r.wait("orb-asked");
    p.site.asked.lock().unwrap().clear();
    p.site.found.lock().unwrap().insert(best.clone(), Quote { chaos: 420., listings: 1234., ninja: false, at: now_ms() as f64 });
    p.h.act(woke_scrying::feature::Do::Quoted);
    p.until("priced", |s, _| s.rows[s.open.unwrap()].orb.is_some());
    p.r.wait("orb");
    p.r.wait("on-trade");
    p.r.click("price-orbs");
    p.until("the list", |s, _| s.asked.len() > 1);
    p.r.shot("asked");
    let all = std::mem::take(&mut *p.site.asked.lock().unwrap());
    p.site.none.lock().unwrap().extend(all.iter().filter(|m| **m != best).cloned());
    p.h.act(woke_scrying::feature::Do::Quoted);
    p.until("none listed", |s, _| s.asked.is_empty() && s.none_listed.len() > 1);
    p.r.click("price-orbs");
    p.r.shot("within-the-hour");
    p.r.click(&format!("map-{}", all[1]));
    p.until("another", |_, e| e["selected"] == all[1].as_str());
    p.r.wait("orb-none");
    p.r.click("buy");
    p.until("the site", |_, _| true);
    let end = Instant::now() + Duration::from_secs(5);
    while p.app.links.lock().unwrap().is_empty() { assert!(Instant::now() < end); p.r.settle() }
    let sort = p.r.at("sort");
    p.r.left(gpui::point(sort.right() - gpui::px(20.), sort.center().y));
    p.until("sorted", |_, e| e["sort"] == "payback");
    // A map none of whose cards has a price as yours.
    let none = { let s = p.h.state().unwrap(); s.ranked.no_data.first().map(|i| s.rows[*i].map.clone()) };
    if let Some(m) = none { p.app.change(&mut |s| s["widgets"][0]["fromMap"] = m.as_str().into()); p.until("no baseline", |s, _| s.baseline.is_none()); p.r.wait("unpriced"); }
    let map = p.r.at(&format!("map-{}", p.open()));
    p.r.hover(gpui::point(map.left() + gpui::px(50.), map.top() + gpui::px(14.)));
    p.r.later(Duration::from_secs(1));
    p.r.shot("map-tip");
    p.all.played(Played::new(Game::Poe2, "Dawn"));
    println!("poe1: all steps");
    std::mem::forget(p);
    std::process::exit(0);
}
}
