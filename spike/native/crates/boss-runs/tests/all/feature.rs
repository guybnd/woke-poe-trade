//! Boss runs in a made-up app, with no window and no game.
use serde_json::{Value, json};
use std::collections::HashSet;
use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock, Weak};
use std::time::{Duration, Instant};
use woke_base::time::now_ms;
use woke_boss_runs::calc::PriceFrom;
use woke_boss_runs::feature::{BossRuns, Do, KIND, Outside, State};
use woke_boss_runs::prefs::{Edit, Got, Kill, Mode, Prefs, Shown, Sort, change};
use woke_boss_runs::prices::Quote;
use woke_feature::log::Opened;
use woke_feature::{App, Asked, Features, Handle, Played, Sound};
use woke_net::prices::book::PriceBook;
use woke_settings::Game;

#[derive(Default)]
struct Trade { asked: Mutex<HashSet<String>>, found: Mutex<HashSet<String>>, stopped: Mutex<usize> }
impl Outside for Trade {
    fn uniques(&self) -> Option<Vec<u8>> { std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public/data/poe2/uniques.json")).ok() }
    fn quote(&self, _: &Played, name: &str) -> Option<Quote> { self.found.lock().unwrap().contains(name).then_some(Quote { chaos: 700., listings: 12., at: now_ms() as f64 }) }
    fn too_few(&self, _: &Played, _: &str) -> Option<f64> { None }
    fn check(&self, _: &Played, name: &str) { self.asked.lock().unwrap().insert(name.into()); }
    fn is_asked(&self, name: &str) -> bool { self.asked.lock().unwrap().contains(name) }
    fn look_up(&self, _: &Played, names: &[String]) { *self.asked.lock().unwrap() = names.iter().cloned().collect() }
    fn unid_page(&self, _: &Played, name: &str) -> Option<String> { Some(format!("https://example.test/{name}")) }
    fn stop(&self) { *self.stopped.lock().unwrap() += 1 }
}
struct Fake { settings: Mutex<Arc<Value>>, all: OnceLock<Weak<Features>>, file: Vec<String> }
impl App for Fake {
    fn settings(&self) -> Arc<Value> { self.settings.lock().unwrap().clone() }
    fn change(&self, f: &mut dyn FnMut(&mut Value)) {
        let mut v = (*self.settings()).clone();
        f(&mut v);
        *self.settings.lock().unwrap() = Arc::new(v);
        // As the app does, from another thread.
        let all = self.all.get().unwrap().clone();
        std::thread::spawn(move || if let Some(a) = all.upgrade() { a.settings(&|_| true) });
    }
    fn ask(&self, _: Option<Game>, op: &str, _: &Value) -> Asked { Err(format!("nobody asked for {op}")) }
    fn read_back(&self, _: &str, _: Option<i64>, from: u64, to: u64) -> Vec<(String, Option<i64>)> { self.file[from as usize..to as usize].iter().map(|l| (l.clone(), None)).collect() }
    fn chat(&self, _: &str) -> u32 { 0 }
    fn search_stash(&self, _: &str) {}
    fn sound(&self, _: Sound) {}
    fn open(&self, _: &str, _: Value) {}
    fn link(&self, _: &str) {}
    fn alert(&self, _: &str, _: &str) {}
    fn tell_page(&self, _: &str, _: Value) {}
    fn log(&self, line: &str) { panic!("{line}") }
}
fn book(poe2: bool, rows: &[(&str, f64)]) -> Arc<PriceBook> {
    let lines: Vec<Value> = rows.iter().map(|(n, c)| json!({ "name": n, "chaos": c, "graph": [0, 0, 0, 0, 0, 0, 0] })).collect();
    // Written by hand: the reader looks for its words in this order.
    let lines: Vec<String> = lines.iter().map(|l| format!("{{\"name\":{},\"chaos\":{},\"graph\":{}}}", l["name"], l["chaos"], l["graph"])).collect();
    Arc::new(PriceBook::read(format!("{{\"live\":true,\"overviews\":[{{\"type\":\"Currency\",\"lines\":[{}]}}]}}", lines.join(",")), "Mirage", poe2, 1.).unwrap())
}
fn start(tool: Value, game: Game, file: Vec<String>) -> (Arc<Fake>, Arc<Trade>, Arc<Features>, Handle<BossRuns>) {
    let app = Arc::new(Fake { settings: Mutex::new(Arc::new(json!({ "widgets": [tool] }))), all: OnceLock::new(), file });
    let all = Arc::new(Features::new(app.clone(), Played::new(game, "Mirage")));
    app.all.set(Arc::downgrade(&all)).unwrap();
    let trade = Arc::new(Trade::default());
    let out = trade.clone();
    let h = all.add(move || BossRuns::new(out.clone()));
    all.settings(&|_| true);
    (app, trade, all, h)
}
fn until(what: &str, h: &Handle<BossRuns>, f: impl Fn(&State) -> bool) -> Arc<State> {
    let end = Instant::now() + Duration::from_secs(60);
    loop {
        if let Some(s) = h.state().filter(|s| f(s)) { return s }
        assert!(Instant::now() < end, "{what}");
        std::thread::sleep(Duration::from_millis(2));
    }
}
fn ids(s: &State) -> Vec<&str> { s.here.iter().map(|w| &*w.worth.boss.id).collect() }

#[test]
fn an_evening_at_a_boss_in_poe1() {
    let line = |t: &str| format!("2026/12/24 20:00:00 1 abc [DEBUG Client 1] {t}");
    let file = vec![line("Generating level 85 area \"MapWorldsPrimordialBoss3\" with seed 5")];
    let tool = json!({ "wmId": 1, "wmType": KIND, "selected": "uber-maven", "sort": "run", "tier": "pinnacle", "runSeconds": {}, "rates": {}, "extraDrops": {}, "kills": {}, "ownEntry": false });
    let (app, trade, all, h) = start(tool, Game::Poe1, file);
    all.prices(book(false, &[("Divine Orb", 150.), ("Blazing Fragment", 100.), ("The Celestial Brace", 2000.)]));
    all.log_opened(Opened { path: "a".into(), poe2: false, id: 1, at: 1 });
    // The card has the uber fight only, by the area's level; the window is shut.
    let s = until("the arena", &h, |s| !s.here.is_empty() && s.shop.is_some());
    assert_eq!((ids(&s), s.bosses.len(), s.here[0].worth.entry), (vec!["uber-exarch"], 0, 400.));

    h.act(Do::OpenHere);
    h.act(Do::Open(true));
    let s = until("its boss", &h, |s| s.prefs.selected == "uber-exarch" && s.shown == Shown::All && !s.bosses.is_empty());
    assert_eq!(s.bosses[s.open].worth.boss.id, "uber-exarch");
    // A rolled jewel counts once its trade price is looked up.
    assert!(s.to_look_up.iter().any(|n| n == "Forbidden Flame") && s.bosses[s.open].worth.varies.contains(&"Forbidden Flame".into()));
    h.act(Do::LookUp { all: false });
    until("asked", &h, |s| s.asked.contains("Forbidden Flame"));
    trade.asked.lock().unwrap().clear();
    trade.found.lock().unwrap().insert("Forbidden Flame".into());
    h.act(Do::Quoted);
    let s = until("found", &h, |s| s.bosses.get(s.open).is_some_and(|w| w.worth.drops.iter().any(|d| d.price.from == Some(PriceFrom::Trade))));
    assert!(s.asked.is_empty() && !s.bosses[s.open].worth.varies.contains(&"Forbidden Flame".into()));

    h.act(Do::LogKill { boss: "uber-exarch".into(), drops: vec![Got { name: "The Celestial Brace".into(), variant: None, qty: 1. }] });
    let s = until("the kill", &h, |s| s.kill_values.len() == 1);
    assert_eq!((s.kill_values[0], s.bosses[s.open].worth.my_loot), (2000., Some(2000.)));
    let saved = app.settings();
    let k = &saved["widgets"][0]["kills"]["uber-exarch"][0];
    assert_eq!((&k["league"], &k["drops"], &saved["widgets"][0]["sort"]), (&json!("Mirage"), &json!([{ "name": "The Celestial Brace", "qty": 1 }]), &json!("run")));

    // Put away and back home: nothing is kept worked out.
    h.act(Do::Open(false));
    let s = until("minimized", &h, |s| s.bosses.is_empty() && !s.looked_at);
    assert_eq!((s.here.len(), *trade.stopped.lock().unwrap()), (1, 0));
    h.act(Do::Away);
    all.log_lines("a", &[line("Generating level 60 area \"HideoutLuxurious\" with seed 1")], |_| None, 2);
    let s = until("home", &h, |s| s.here.is_empty() && s.bosses.is_empty() && s.shop.is_none());
    assert_eq!((s.sort, *trade.stopped.lock().unwrap()), (Sort::Run, 1));
    assert!(all.stop(Duration::from_secs(60)));
}

#[test]
fn poe2_has_its_own() {
    // Kept by the first version of this window: PoE 1's only.
    let tool = json!({ "wmId": 1, "wmType": KIND, "selected": "maven", "tier": "uber", "kills": { "maven": [{ "ts": 1, "drops": [] }] } });
    let (app, _, all, h) = start(tool, Game::Poe2, vec![]);
    all.prices(book(true, &[("Divine Orb", 150.), ("Breachlord Sac", 30.)]));
    all.log_opened(Opened { path: "b".into(), poe2: true, id: 1, at: 0 });
    let line = |t: &str| format!("2026/12/24 20:00:00 1 abc [INFO Client 1] {t}");
    all.log_lines("b", &[line("Generating level 82 area \"BreachDomain_01\" with seed 5")], |_| None, 1);
    let s = until("the arena", &h, |s| !s.here.is_empty() && s.shop.is_some());
    assert_eq!((ids(&s), s.here[0].worth.entry, s.here[0].worth.ready), (vec!["poe2-xesht"], 30., false));
    h.act(Do::Open(true));
    h.act(Do::LogKill { boss: "poe2-xesht".into(), drops: vec![] });
    let s = until("the kill", &h, |s| s.here[0].worth.kills == 1);
    assert_eq!((s.bosses.len(), s.no_table), (35, false));
    let saved = app.settings();
    let w = &saved["widgets"][0];
    assert_eq!((w["kills"]["maven"].as_array().unwrap().len(), w["kills"].as_object().unwrap().len(), w["selected"].as_str()), (1, 1, Some("maven")));
    // Whole, as today's app wants it.
    assert_eq!((w["poe2"]["kills"]["poe2-xesht"].as_array().unwrap().len(), &w["poe2"]["customPrices"], &w["poe2"]["plannedRuns"]), (1, &json!({}), &json!(0)));
    // PoE 1 again: its own kills.
    all.played(Played::new(Game::Poe1, "Mirage"));
    let s = until("the other", &h, |s| !s.poe2 && !s.bosses.is_empty());
    assert!(s.here.is_empty() && s.bosses.iter().find(|w| w.worth.boss.id == "maven").is_none_or(|w| w.worth.kills == 1));
    assert!(all.stop(Duration::from_secs(60)));
}

#[test]
fn a_change_touches_only_its_own() {
    let mut w = json!({ "wmId": 9, "kills": { "a": [{ "ts": 5, "drops": [{ "name": "x", "qty": 2, "new": 1 }] }] }, "extraDrops": null, "priceModes": { "x": "unid" }, "mine": 1 });
    let s = String::from;
    let mut go = |e: Edit| { change(&mut w, false, e); w.clone() };
    let kill = Kill { ts: 7., drops: vec![], league: None, saved: Value::Null };
    assert_eq!(go(Edit::Kill { boss: s("a"), kill: kill.clone(), at: Some(0) })["kills"]["a"], json!([{ "ts": 7, "drops": [] }, { "ts": 5, "drops": [{ "name": "x", "qty": 2, "new": 1 }] }]));
    // It moved since it was drawn: still the one meant.
    assert_eq!(go(Edit::Unkill { boss: s("a"), at: 1, ts: 7. })["kills"]["a"].as_array().unwrap().len(), 1);
    // Undo puts back all of it, what this app doesn't know too.
    let old = Prefs::read(&go(Edit::OwnEntry(false)), false).kills_of("a")[0].clone();
    go(Edit::Unkill { boss: s("a"), at: 0, ts: 5. });
    assert_eq!(go(Edit::Kill { boss: s("a"), kill: old, at: Some(0) })["kills"]["a"], json!([{ "ts": 5, "drops": [{ "name": "x", "qty": 2, "new": 1 }] }]));
    assert_eq!(go(Edit::Unkill { boss: s("a"), at: 0, ts: 99. })["kills"]["a"].as_array().unwrap().len(), 1);
    let d = Got { name: s("y"), variant: Some(s("20")), qty: 1. };
    go(Edit::AddDrop { boss: s("a"), drop: d.clone(), at: None });
    assert_eq!(go(Edit::AddDrop { boss: s("a"), drop: d, at: None })["extraDrops"]["a"], json!([{ "name": "y", "variant": "20" }]));
    assert_eq!(go(Edit::RemoveDrop { boss: s("a"), drop: s("y") })["extraDrops"]["a"], json!([]));
    let v = go(Edit::Price { drop: s("x"), chaos: Some(12.5), rolled: true });
    assert_eq!((&v["priceModes"]["x"], &v["customPrices"]["x"]), (&json!("custom"), &json!(12.5)));
    let v = go(Edit::Price { drop: s("x"), chaos: None, rolled: true });
    assert_eq!((&v["priceModes"]["x"], &v["customPrices"]), (&json!("median"), &json!({})));
    assert_eq!(go(Edit::Mode { drop: s("x"), mode: Mode::Unid })["priceModes"]["x"], "unid");
    assert_eq!(go(Edit::Rate { boss: s("a"), drop: s("x"), chance: Some(3.) })["rates"]["a"]["x"], 1);
    assert_eq!(go(Edit::Rate { boss: s("a"), drop: s("x"), chance: None })["rates"]["a"], json!({}));
    assert_eq!(go(Edit::Counts { boss: s("a"), drop: s("x"), on: Some(false) })["dropToggles"]["a"]["x"], false);
    let v = go(Edit::RunSeconds { boss: s("a"), seconds: 95. });
    assert_eq!((&v["runSeconds"]["a"], &v["mine"], &v["wmId"]), (&json!(95), &json!(1), &json!(9)));
    // What can't be read costs only itself.
    let p = Prefs::read(&json!({ "kills": { "a": [{ "ts": 1 }, { "ts": 2, "drops": [{ "name": "x" }] }], "b": "?" }, "customPrices": { "x": "?", "y": 3 }, "runSeconds": [], "priceModes": { "x": "later", "y": "min" } }), false);
    assert_eq!((p.kills_of("a").len(), p.kills_of("a")[0].drops[0].qty, p.kills_of("b").len(), p.custom.len(), p.modes.get("y")), (1, 1., 0, 1, Some(&Mode::Min)));
}

#[test]
fn poe2_counts_with_what_players_counted() {
    let (_, trade, all, h) = start(json!({ "wmId": 1, "wmType": KIND }), Game::Poe2, vec![]);
    all.prices(book(true, &[("Divine Orb", 150.), ("Exalted Orb", 1.), ("Ancient Crisis Fragment", 10.), ("Faded Crisis Fragment", 10.), ("Weathered Crisis Fragment", 10.), ("Morior Invictus", 1000.)]));
    h.act(Do::Open(true));
    let s = until("the bosses", &h, |s| !s.bosses.is_empty() && s.shop.is_some());
    let w = &s.bosses.iter().find(|w| w.worth.boss.id == "poe2-arbiter-of-ash").unwrap().worth;
    // Its roll sets its worth, so poe.ninja's 1,000 isn't what a drop is worth.
    assert_eq!((w.ready, w.loot, &w.varies[..]), (false, 0., &["Morior Invictus".to_string(), "Prism of Belief".into()][..]));
    // One from its row, then all.
    h.act(Do::Check("Morior Invictus".into()));
    until("the one question", &h, |s| s.asked.len() == 1 && s.asked.contains("Morior Invictus"));
    h.act(Do::LookUp { all: true });
    until("the question", &h, |s| s.asked.len() > 1 && s.asked.contains("Morior Invictus"));
    trade.found.lock().unwrap().insert("Morior Invictus".into());
    h.act(Do::Quoted);
    let s = until("its price", &h, |s| s.bosses.iter().any(|w| w.worth.boss.id == "poe2-arbiter-of-ash" && w.worth.loot > 0.));
    let w = &s.bosses.iter().find(|w| w.worth.boss.id == "poe2-arbiter-of-ash").unwrap().worth;
    // 41% of 700, less the three fragments.
    assert_eq!((w.ready, w.entry, w.loot.round(), w.profit.round()), (true, 30., 287., 257.));
    // A price typed before they were priced unidentified still counts.
    let typed = |poe2| woke_boss_runs::prefs::Prefs::read(&json!({ "customPrices": { "Morior Invictus": 300 }, "poe2": { "customPrices": { "Morior Invictus": 300 } } }), poe2).modes.len();
    assert_eq!((typed(true), typed(false)), (1, 0));
    let places = woke_boss_runs::calc::by_place(&s.bosses, s.sort);
    assert_eq!((places.iter().map(|(_, l)| l.len()).sum::<usize>(), places[0].0), (35, "Anomaly Maps"));
    // The best of its place first.
    let atlas = &places.iter().find(|(p, _)| *p == "Atlas").unwrap().1;
    assert_eq!(s.bosses[atlas[0]].worth.boss.id, "poe2-arbiter-of-ash");
    assert!(all.stop(Duration::from_secs(60)));
}
