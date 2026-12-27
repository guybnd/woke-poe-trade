//! Scrying inside a made-up app, with no window open.
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use woke_feature::*;
use woke_net::prices::book::PriceBook;
use woke_scrying::KIND;
use woke_scrying::feature::{Do, Outside, Scrying, State, first};
use woke_scrying::scry::{Quote, Sort};
use woke_settings::Game;

#[derive(Default)]
struct Fake { settings: Mutex<Arc<Value>>, links: Mutex<Vec<String>> }
impl App for Fake {
    fn settings(&self) -> Arc<Value> { self.settings.lock().unwrap().clone() }
    fn change(&self, f: &mut dyn FnMut(&mut Value)) { let mut s = self.settings.lock().unwrap(); let mut v = (**s).clone(); f(&mut v); *s = Arc::new(v) }
    fn ask(&self, _: Option<Game>, op: &str, _: &Value) -> Asked { panic!("asked for {op}") }
    fn data_root(&self, _: Game) -> PathBuf { concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../renderer/public").into() }
    fn read_back(&self, _: &str, _: Option<i64>, _: u64, _: u64) -> Vec<(String, Option<i64>)> { vec![] }
    fn chat(&self, _: &str) -> u32 { panic!("chat") }
    fn search_stash(&self, _: &str) {}
    fn sound(&self, _: Sound) {}
    fn open(&self, _: &str, _: Value) {}
    fn link(&self, url: &str) { self.links.lock().unwrap().push(url.into()) }
    fn alert(&self, _: &str, _: &str) {}
    fn tell_page(&self, _: &str, _: Value) {}
    fn log(&self, line: &str) { panic!("{line}") }
}
/// The trade site: what was asked for waits until the test says what it found.
#[derive(Default)]
struct Site { found: Mutex<HashMap<String, Quote>>, none: Mutex<HashSet<String>>, asked: Mutex<Vec<String>>, stops: Mutex<u32> }
impl Outside for Site {
    fn areas(&self, p: &Played, names: &[String]) -> Option<HashMap<String, String>> { assert!(!p.poe2()); Some(names.iter().filter(|n| *n != "Vaal Temple").map(|n| (n.clone(), format!("id-{n}"))).collect()) }
    fn quote(&self, _: &Played, map: &str) -> Option<Quote> { self.found.lock().unwrap().get(map).copied() }
    fn is_none_listed(&self, _: &Played, map: &str) -> bool { self.none.lock().unwrap().contains(map) }
    fn is_asked(&self, map: &str) -> bool { self.asked.lock().unwrap().iter().any(|m| m == map) }
    fn look_up(&self, _: &Played, maps: &[String]) { *self.asked.lock().unwrap() = maps.to_vec() }
    fn ask(&self, _: &Played, map: &str) { self.asked.lock().unwrap().insert(0, map.into()) }
    fn stop(&self) { self.asked.lock().unwrap().clear(); *self.stops.lock().unwrap() += 1 }
    fn page(&self, p: &Played, area: &str) -> Option<String> { Some(format!("https://trade/{}/{area}", p.league)) }
}
fn book() -> Arc<PriceBook> {
    let drops: Value = serde_json::from_slice(&std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../renderer/public/data/card-drops.json")).unwrap()).unwrap();
    let cards = drops["cards"].as_object().unwrap().keys().enumerate().map(|(i, n)| (n, (i * 37 % 100) as f64 + 1.));
    let line = |n: &str, c: f64| json!({ "name": n, "chaos": c, "graph": [0, 0, 0, 0, 0, 0, 0] }).to_string();
    let of = |kind: &str, l: Vec<String>| format!("{{\"type\":\"{kind}\",\"lines\":[{}]}}", l.join(","));
    let all = [of("Currency", vec![line("Divine Orb", 200.)]), of("DivinationCard", cards.map(|(n, c)| line(n, c)).collect()), of("ScryingOrb", vec![line("Spider Forest", 12.)])];
    Arc::new(PriceBook::read(format!("{{\"live\":true,\"overviews\":[{}]}}", all.join(",")), "Mirage", false, 1e12).unwrap())
}
struct Run { app: Arc<Fake>, all: Features, h: Handle<Scrying>, site: Arc<Site> }
fn run(game: Game, more: Value) -> Run {
    let app = Arc::<Fake>::default();
    let mut entry = first();
    for (k, v) in json!({ "wmId": 5, "wmType": KIND, "later": "kept", "wmWants": "show" }).as_object().unwrap().iter().chain(more.as_object().unwrap()) { entry[k] = v.clone() }
    *app.settings.lock().unwrap() = Arc::new(json!({ "widgets": [{ "wmId": 1, "wmType": "price-check" }, entry] }));
    let all = Features::new(app.clone(), Played::new(game, "Mirage"));
    let site = Arc::<Site>::default();
    let to = site.clone();
    let h = all.add(move || Scrying::new(to.clone()));
    all.settings(&|k| k == KIND);
    all.prices(book());
    Run { app, all, h, site }
}
impl Run {
    fn until(&self, what: &str, f: impl Fn(&State) -> bool) -> Arc<State> {
        let end = Instant::now() + Duration::from_secs(60);
        loop {
            if let Some(s) = self.h.state() && f(&s) { return s }
            assert!(Instant::now() < end, "{what}");
            std::thread::sleep(Duration::from_millis(1));
        }
    }
    fn act(&self, what: Do, says: &str, f: impl Fn(&State) -> bool) -> Arc<State> { self.h.act(what); self.all.settings(&|k| k == KIND); self.until(says, f) }
    fn entry(&self) -> Value { self.app.settings()["widgets"][1].clone() }
}
fn open(s: &State) -> &str { &s.rows[s.open.unwrap()].map }

#[test]
fn the_maps_are_worked_out_while_somebody_looks() {
    let r = run(Game::Poe1, json!({ "wokeSizes": { "scrying": { "w": 1000.0, "h": 600.0 } }, "fromMap": "Vaal Temple Map", "cardsPerMap": 3 }));
    let s = r.until("started", |s| s.kept);
    assert!(s.rows.is_empty() && !s.ready);
    assert_eq!(r.entry()["wokeSizes"], json!({ "main": { "w": 1000.0, "h": 600.0 } }));
    let s = r.act(Do::Open(true), "rows", |s| !s.rows.is_empty());
    // One that can't be scried is neither in the list nor yours.
    assert!(s.from.is_none() && !s.all.contains(&"Vaal Temple Map".to_string()) && s.all.len() == s.rows.len() && s.baseline == Some(0.));
    assert_eq!(open(&s), s.rows[s.ranked.good[0]].map);
    let forest = s.rows.iter().find(|r| r.map == "Spider Forest Map").unwrap();
    assert!(forest.orb.is_some_and(|o| o.ninja && o.chaos == 12.) && s.trades);
    // Yours leaves the list, and every gain is over it.
    let best = open(&s).to_string();
    let was = s.rows[s.ranked.good[0]].gain.unwrap();
    let s = r.act(Do::From(Some("Spider Forest Map".into())), "mine", |s| s.from.is_some());
    assert!(s.rows.iter().all(|r| r.map != "Spider Forest Map"));
    let now = s.rows.iter().find(|r| r.map == best).unwrap().gain.unwrap();
    assert!((was - now - s.baseline.unwrap()).abs() < 1e-6);
    r.act(Do::PerMap(2.5), "fewer", |s| s.per_map == 2.5);
    r.act(Do::PerMap(4.), "more", |s| s.per_map == 4.);
    r.act(Do::Sort(Sort::Payback), "sorted", |s| s.sort == Sort::Payback);
    let s = r.act(Do::Pick("Mesa Map".into()), "picked", |s| s.open.is_some() && open(s) == "Mesa Map");
    let e = r.entry();
    assert_eq!((&e["fromMap"], &e["cardsPerMap"], &e["sort"], &e["selected"], &e["later"]), (&json!("Spider Forest Map"), &json!(4), &json!("payback"), &json!("Mesa Map"), &json!("kept")));
    assert_eq!(s.per_map, 4.);
    // Shut, nothing is kept worked out.
    r.act(Do::Open(false), "shut", |s| s.rows.is_empty());
}
#[test]
fn orbs_are_looked_up_on_a_click() {
    let r = run(Game::Poe1, json!({}));
    let s = r.act(Do::Open(true), "rows", |s| !s.rows.is_empty());
    let all = s.to_price(0.).unwrap();
    assert!(all.len() == 8 && all[0] == open(&s) && !all.contains(&"Spider Forest Map".into()));
    let s = r.act(Do::Price(all.clone()), "asked", |s| s.asked.len() == 8);
    // One is found, for another nothing is for sale.
    r.site.asked.lock().unwrap().retain(|m| !all[..2].contains(m));
    r.site.found.lock().unwrap().insert(all[0].clone(), Quote { chaos: 40., listings: 7., ninja: false, at: 1e6 });
    r.site.none.lock().unwrap().insert(all[1].clone());
    let s2 = r.act(Do::Quoted, "found", |s| s.asked.len() == 6);
    let row = s2.rows.iter().find(|r| r.map == all[0]).unwrap();
    assert_eq!((row.payback, s.rows.len()), (Some((40. / row.gain.unwrap()).ceil()), s2.rows.len()));
    assert!(s2.none_listed.contains(&all[1]));
    // All of them looked up: not again within the hour, but then they are.
    r.site.asked.lock().unwrap().clear();
    r.site.none.lock().unwrap().extend(all[1..].iter().cloned());
    let s = r.act(Do::Quoted, "all", |s| s.asked.is_empty());
    assert_eq!(s.to_price(2e6), Err("Looked up within the hour"));
    assert_eq!(s.to_price(1e6 + 3_600_001.).unwrap(), all);
    // Back to the game with the window left open the list goes on; shut, it stops.
    let before = *r.site.stops.lock().unwrap();
    r.act(Do::Price(all.clone()), "again", |s| !s.asked.is_empty());
    r.act(Do::Open(false), "out of sight", |s| s.rows.is_empty());
    r.act(Do::Open(true), "back", |s| !s.asked.is_empty());
    r.app.change(&mut |s| s["widgets"][1]["wmWants"] = "hide".into());
    r.act(Do::Quoted, "stopped", |s| s.asked.is_empty());
    assert_eq!(*r.site.stops.lock().unwrap(), before + 1);
    r.h.act(Do::Buy("Mesa Map".into()));
    let end = Instant::now() + Duration::from_secs(60);
    while r.app.links.lock().unwrap().is_empty() { assert!(Instant::now() < end); std::thread::sleep(Duration::from_millis(1)) }
    assert_eq!(*r.app.links.lock().unwrap(), ["https://trade/Mirage/id-Mesa"]);
}
#[test]
fn not_in_poe_2_until_poe_1_is_played() {
    let r = run(Game::Poe2, json!({}));
    r.act(Do::Open(true), "open", |s| s.looked_at);
    std::thread::sleep(Duration::from_millis(50));
    assert!(!r.h.state().unwrap().ready);
    r.all.played(Played::new(Game::Poe1, "Mirage"));
    r.all.prices(book());
    r.until("rows", |s| !s.rows.is_empty());
    r.all.played(Played::new(Game::Poe2, "Dawn"));
    r.until("gone", |s| s.rows.is_empty());
}
