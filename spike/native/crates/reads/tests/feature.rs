//! The reads' features in a made-up app, with no window and no game.
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, Weak};
use std::time::{Duration, Instant};
use woke_feature::log::Opened;
use woke_feature::{App, Asked, Feature, Features, Handle, Played, Sound};
use woke_net::prices::book::PriceBook;
use woke_reads::essence::{self, Essences, Now};
use woke_reads::solver::{self, Light, Solver};
use woke_reads::soul_cores::{self, Found, SoulCores};
use woke_reads::wickerman::{self, Wickerman};
use woke_settings::Game;

fn at(file: &str) -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(file) }
fn golden() -> Value {
    let mut text = vec![];
    brotli_decompressor::Decompressor::new(std::fs::File::open(at("goldens/reads/reads.json.br")).unwrap(), 1 << 16).read_to_end(&mut text).unwrap();
    serde_json::from_slice(&text).unwrap()
}

#[derive(Default)]
struct Fake { settings: Mutex<Arc<Value>>, all: OnceLock<Weak<Features>>, answers: Mutex<BTreeMap<String, Asked>>, /** Ops, marks and windows, as they were asked for. */ asked: Mutex<Vec<String>>, /** What the game's log had before the start. */ log: Mutex<Vec<String>> }
impl Fake {
    fn say(&self, line: String) { self.asked.lock().unwrap().push(line) }
    fn answer(&self, op: &str, with: Result<Value, &str>) { self.answers.lock().unwrap().insert(op.into(), with.map(|v| v.to_string()).map_err(Into::into)); }
    /// What was asked since, but for what every start asks.
    fn asked(&self) -> Vec<String> { std::mem::take(&mut *self.asked.lock().unwrap()).into_iter().filter(|a| !["essence-scan-status", "runeshape-scan-status", "ocr-check", "market-latest"].contains(&a.as_str())).collect() }
    fn tool(&self) -> Value { self.settings()["widgets"][0].clone() }
}
impl App for Fake {
    fn settings(&self) -> Arc<Value> { self.settings.lock().unwrap().clone() }
    fn change(&self, f: &mut dyn FnMut(&mut Value)) {
        { let mut s = self.settings.lock().unwrap(); let mut v = (**s).clone(); f(&mut v); *s = Arc::new(v) }
        // As the app does, from another thread.
        let all = self.all.get().unwrap().clone();
        std::thread::spawn(move || if let Some(a) = all.upgrade() { a.settings(&|_| true) });
    }
    fn ask(&self, _: Option<Game>, op: &str, args: &Value) -> Asked {
        self.say(if op == "runeshape-scan-area" { format!("{op} {}", args["area"]) } else { op.into() });
        self.answers.lock().unwrap().get(op).cloned().unwrap_or(Ok("null".into()))
    }
    fn read_back(&self, _: &str, _: Option<i64>, _: u64, _: u64) -> Vec<(String, Option<i64>)> { self.log.lock().unwrap().iter().map(|l| (l.clone(), Some(woke_base::time::now_ms()))).collect() }
    fn chat(&self, _: &str) -> u32 { 0 }
    fn search_stash(&self, _: &str) {}
    fn sound(&self, _: Sound) {}
    fn open(&self, _: &str, _: Value) {}
    fn show(&self, kind: &str) { self.say(format!("show {kind}")) }
    fn marks(&self, target: &str) { self.say(format!("marks {target}")) }
    fn link(&self, _: &str) {}
    fn alert(&self, _: &str, _: &str) {}
    fn tell_page(&self, _: &str, _: Value) {}
    fn data_root(&self, _: Game) -> PathBuf { at("../../renderer/public") }
    fn log(&self, line: &str) { panic!("{line}") }
}

struct Desk<F: Feature> { app: Arc<Fake>, all: Arc<Features>, h: Handle<F>, line: u64 }
impl<F: Feature + Default> Desk<F> {
    fn new(kind: &str, game: Game, more: Value, answers: &[(&str, Value)]) -> Desk<F> { Desk::after(&[], kind, game, more, answers) }
    /// `log`: written before the app started.
    fn after(log: &[&str], kind: &str, game: Game, more: Value, answers: &[(&str, Value)]) -> Desk<F> {
        let mut tool = json!({ "wmId": 7, "wmType": kind, "wmWants": "hide" });
        for (k, v) in more.as_object().unwrap() { tool[k] = v.clone() }
        let app = Arc::new(Fake { settings: Mutex::new(Arc::new(json!({ "widgets": [tool] }))), ..Fake::default() });
        *app.log.lock().unwrap() = log.iter().map(|l| l.to_string()).collect();
        app.answer("ocr-check", Ok(json!({ "ok": true })));
        for (op, v) in answers { app.answer(op, Ok(v.clone())) }
        let all = Arc::new(Features::new(app.clone(), Played::new(game, "Mirage")));
        app.all.set(Arc::downgrade(&all)).unwrap();
        let h = all.add(F::default);
        all.settings(&|_| true);
        all.log_opened(Opened { path: "a".into(), poe2: game == Game::Poe2, id: 1, at: if log.is_empty() { 0 } else { 100 } });
        Desk { app, all, h, line: 0 }
    }
    fn until(&self, what: &str, f: impl Fn(&F::State) -> bool) -> Arc<F::State> {
        let end = Instant::now() + Duration::from_secs(5);
        loop {
            if let Some(s) = self.h.state().filter(|s| f(s)) { return s }
            assert!(Instant::now() < end, "never: {what}");
            std::thread::sleep(Duration::from_millis(3));
        }
    }
    /// Until all of these were asked for, in this order.
    fn asks(&self, want: &[&str]) {
        let end = Instant::now() + Duration::from_secs(5);
        let mut had = vec![];
        loop {
            had.extend(self.app.asked());
            if had == want { return }
            assert!(Instant::now() < end, "asked for {had:?}, not {want:?}");
            std::thread::sleep(Duration::from_millis(3));
        }
    }
    fn enter(&mut self, area: &str, level: u32, seed: u32) {
        self.line += 1;
        let line = format!("2026/11/04 21:40:{:02} {} cff94598 [DEBUG Client 21088] Generating level {level} area \"{area}\" with seed {seed}", self.line, self.line);
        self.all.log_lines("a", &[line], |_| Some(woke_base::time::now_ms()), self.line);
    }
}
fn saved(prices: &Value) -> Value { json!([{ "ts": 5, "divine": 200, "items": prices.as_object().unwrap().iter().map(|(n, c)| json!({ "type": "Essence", "name": n, "chaos": c })).collect::<Vec<_>>() }]) }
fn read(lines: &Value, x: f64) -> Value { json!({ "type": "reading", "reading": { "lines": lines, "at": { "x": x, "y": 0.5 } } }) }
fn listed(e: &essence::Entry) -> Value { json!([e.label(), format!("{:?}", e.rated.verdict).to_lowercase(), e.rated.total_chaos]) }

/// Every test screenshot with essences: the same picks as today's window lists.
#[test]
fn essences_of_the_screenshots() {
    let g = golden();
    let s = &g["screens"];
    let mut some = 0;
    for shot in s["one"].as_array().unwrap() {
        let d = Desk::<Essences>::new(essence::KIND, Game::Poe1, json!({}), &[("market-latest", saved(&s["prices"]))]);
        d.all.told("essence-scan", &json!({ "type": "state", "running": true }));
        d.all.told("essence-scan", &read(&shot[1], 0.5));
        d.all.told("essence-scan", &json!({ "type": "state", "running": true, "message": "read" }));
        let now = d.until("read and priced", |s| s.message.is_some() && s.prices_at.is_some());
        let got = now.entries.first().map_or(Value::Null, listed);
        let same = match (&got, &shot[2]) { (Value::Array(a), Value::Array(b)) => a[..2] == b[..2] && a[2].as_f64() == b[2].as_f64(), (a, b) => a == b };
        assert!(same, "{}: ours {got}, today {}", shot[0], shot[2]);
        some += usize::from(!got.is_null());
    }
    assert!(some >= 9, "{some}");
    for shot in s["all"].as_array().unwrap() {
        let d = Desk::<Essences>::new(essence::KIND, Game::Poe1, json!({}), &[]);
        let known: Vec<&Value> = shot[2].as_array().unwrap().iter().filter(|m| !m.is_null()).collect();
        let corrupt = known.iter().filter(|m| m[1] == "corrupt").count();
        d.all.told("essence-scan", &json!({ "type": "once", "labels": shot[1] }));
        let want = format!("Found {} monolith{}, {corrupt} worth corrupting.", known.len(), if known.len() > 1 { "s" } else { "" });
        d.until(&want, |s| s.once.as_ref() == Some(&want));
    }
}
/// Every panel of runes: those that need a name are the same.
#[test]
fn unnamed_runes_of_the_screenshots() {
    let g = golden();
    let (mut some, mut named) = (0, 0);
    for shot in g["screens"]["runes"].as_array().unwrap() {
        let d = Desk::<Solver>::new(solver::KIND, Game::Poe2, json!({}), &[]);
        d.all.told("runeshape-scan", &json!({ "type": "state", "running": true, "once": true }));
        d.all.told("runeshape-scan", &json!({ "type": "reading", "reading": { "data": { "kind": "combos", "rows": shot[1] } } }));
        // The table comes from its file, a moment later.
        let end = Instant::now() + Duration::from_secs(5);
        loop {
            let got = d.h.state().map_or(Value::Null, |s| json!(s.unnamed.iter().map(|u| json!([u.id, u.place])).collect::<Vec<_>>()));
            // Native names some that today's app can't (over/tests/rules.rs), and none is new.
            let today = shot[2].as_array().unwrap();
            if got.as_array().is_some_and(|g| g.iter().all(|u| today.contains(u))) { named += today.len() - got.as_array().unwrap().len(); break }
            assert!(Instant::now() < end, "{}\nours  {got}\ntoday {}", shot[0], shot[2]);
            std::thread::sleep(Duration::from_millis(3));
        }
        some += shot[2].as_array().unwrap().len();
    }
    println!("{some} unnamed today, {named} of them named here");
    assert!(some > 0 && named > 0);
}

#[test]
fn a_monolith_read_again_is_the_same_one() {
    let d = Desk::<Essences>::new(essence::KIND, Game::Poe1, json!({}), &[]);
    let tell = |v: &Value| d.all.told("essence-scan", v);
    tell(&json!({ "type": "state", "running": true }));
    tell(&read(&json!(["Screaming Essence of Misery"]), 0.5));
    let one = d.until("one", |s| s.entries.len() == 1);
    assert_eq!((one.now, one.unseen, one.entries[0].total()), (Now::Scanning, 1, None));
    d.h.act(essence::Do::Seen);
    d.until("seen", |s| s.unseen == 0);
    // A bit to the side, with one more on it: the same, and nothing new.
    tell(&read(&json!(["Screaming Essence of Misery", "Screaming Essence of Greed"]), 0.52));
    let again = d.until("both", |s| s.entries.last().is_some_and(|e| e.label() == "Misery · Greed"));
    assert_eq!((again.entries.len(), again.unseen, again.entries[0].id), (1, 0, one.entries[0].id));
    // Corrupted meanwhile, and another beside it.
    tell(&read(&json!(["Screaming Essence of Misery", "Corrupted"]), 0.5));
    tell(&read(&json!(["Screaming Essence of Envy"]), 0.8));
    let two = d.until("two", |s| s.entries.len() == 2 && s.unseen == 1);
    d.h.act(essence::Do::Clear);
    d.until("cleared", |s| s.entries.is_empty() && s.unseen == 0);
    d.asks(&["essence-scan-reread"]);
    d.h.act(essence::Do::PutBack);
    let back = d.until("back", |s| !s.entries.is_empty());
    assert_eq!((back.entries.as_ref(), back.unseen), (two.entries.as_ref(), 1));
}
/// The prices come after what they're for, and other flags judge anew.
#[test]
fn late_prices_count() {
    let mut book = saved(&json!({ "Screaming Essence of Misery": 3, "Screaming Essence of Greed": 4 }));
    let d = Desk::<Essences>::new(essence::KIND, Game::Poe1, json!({}), &[]);
    d.app.answer("market-latest", Err("not yet"));
    d.all.told("essence-scan", &json!({ "type": "state", "running": true }));
    d.all.told("essence-scan", &read(&json!(["Screaming Essence of Misery", "Screaming Essence of Greed"]), 0.5));
    d.until("unpriced", |s| s.entries.last().is_some_and(|e| e.total().is_none()));
    book[0]["ts"] = json!(9);
    d.app.answer("market-latest", Ok(book));
    d.all.prices(Arc::new(PriceBook::default()));
    d.until("priced", |s| s.entries.last().is_some_and(|e| e.total() == Some(7.)) && s.prices_at == Some(9.));
}
#[test]
fn it_starts_in_maps_when_asked_to() {
    let mut d = Desk::<Essences>::new(essence::KIND, Game::Poe1, json!({ "autoInMaps": true }), &[("essence-scan-stop", json!({ "running": false }))]);
    let run = |d: &Desk<Essences>, on: bool| d.all.told("essence-scan", &json!({ "type": "state", "running": on }));
    d.until("there", |_| true);
    d.enter("HideoutLuxurious", 60, 1);
    d.enter("MapWorldsBeach", 83, 5);
    d.asks(&["essence-scan-auto-start"]);
    run(&d, true);
    d.until("runs", |s| s.now == Now::Scanning && s.in_map);
    // By hand: it stays off in that map, back through a portal too.
    assert!(d.all.key("woke-essence-scan:7"));
    d.asks(&["essence-scan-stop"]);
    run(&d, false);
    d.enter("HideoutLuxurious", 60, 1);
    d.until("home", |s| !s.in_map);
    d.enter("MapWorldsBeach", 83, 5);
    d.until("back", |s| s.in_map);
    d.enter("MapWorldsBeach", 83, 6);
    d.asks(&["essence-scan-auto-start"]);
    run(&d, true);
    d.until("runs", |s| s.now == Now::Scanning);
    d.enter("HideoutLuxurious", 60, 1);
    d.asks(&["essence-scan-auto-stop"]);
}
#[test]
fn a_scan_that_fails_says_why() {
    let d = Desk::<Essences>::new(essence::KIND, Game::Poe1, json!({}), &[]);
    d.app.answer("essence-scan-start", Err("Game window not found."));
    d.h.act(essence::Do::Toggle);
    d.until("why", |s| s.message.as_deref() == Some("Game window not found."));
    d.asks(&["essence-scan-start", "show woke-essence-scan"]);
    d.h.act(essence::Do::Once);
    d.asks(&["marks woke-essence-once:7"]);
    d.all.told("essence-scan", &json!({ "type": "once", "failed": "No game." }));
    d.until("why", |s| s.message.as_deref() == Some("No game.") && s.once.is_none());
    let d = Desk::<Solver>::new(solver::KIND, Game::Poe2, json!({}), &[("ocr-check", json!({ "ok": false, "message": "The reader is missing." }))]);
    d.until("the problem", |s| s.problem.as_deref() == Some("The reader is missing."));
}

#[test]
fn the_solver_takes_runes_along() {
    let d = Desk::<Solver>::new(solver::KIND, Game::Poe2, json!({ "carried": ["tidal", "glyph:ab"], "area": { "x": 0.1, "y": 0.1, "width": 0.3, "height": 0.4 }, "scanHotkey": "Alt + Q" }), &[]);
    let s = d.until("listed", |s| s.carried.len() == 2);
    assert_eq!((s.carried[1].letter.as_str(), s.area, s.read_key.as_deref(), s.watch_key.as_deref()), ("?", true, Some("Alt + Q"), None));
    // The reader is told where to look, once.
    d.asks(&[r#"runeshape-scan-area {"x":0.1,"y":0.1,"width":0.3,"height":0.4}"#]);
    d.h.act(solver::Do::Name { of: solver::Unnamed { id: "glyph:ab".into(), hash: "ab".into(), hue: 3, place: String::new() }, rune: "tidal".into() });
    d.until("named", |s| s.carried.len() == 1);
    assert_eq!((d.app.tool()["carried"].clone(), d.app.tool()["glyphs"].clone()), (json!(["tidal"]), json!([["ab", 3, "tidal"]])));
    d.h.act(solver::Do::Carry("moon".into()));
    d.until("two", |s| s.carried.len() == 2);
    d.h.act(solver::Do::Clear);
    d.until("none", |s| s.carried.is_empty());
    d.h.act(solver::Do::PutBack);
    d.until("back", |s| s.carried.iter().map(|c| c.id.as_str()).collect::<Vec<_>>() == ["tidal", "moon"]);
    d.asks(&[]);
}
#[test]
fn the_solver_watches() {
    let d = Desk::<Solver>::new(solver::KIND, Game::Poe2, json!({}), &[]);
    let tell = |v: Value| d.all.told("runeshape-scan", &v);
    d.until("there", |_| true);
    d.h.act(solver::Do::Watch);
    d.asks(&["runeshape-scan-start"]);
    tell(json!({ "type": "state", "running": true, "once": false }));
    d.until("on", |s| (s.read, s.watch, s.woken, s.icon_on) == (Light::Off, Light::On, 1, true));
    d.asks(&["show woke-runeshape-scan"]);
    tell(json!({ "type": "state", "running": true, "paused": true, "once": false }));
    d.until("paused", |s| s.watch == Light::Paused && s.paused());
    // It takes the screen back.
    assert!(d.all.key("woke-runeshape-scan:7"));
    d.asks(&["runeshape-scan-start"]);
    tell(json!({ "type": "state", "running": true, "once": false }));
    d.until("on again", |s| s.watch == Light::On && s.woken == 1);
    d.h.act(solver::Do::Watch);
    d.asks(&["runeshape-scan-stop"]);
    tell(json!({ "type": "state", "running": false }));
    // Its icon stays until it's put away.
    d.until("off", |s| s.watch == Light::Off && s.icon_on);
    d.h.act(solver::Do::Gone);
    d.until("gone", |s| !s.icon_on);
    // Read once lights the other one, and doesn't keep the icon.
    d.h.act(solver::Do::Read);
    tell(json!({ "type": "state", "running": true, "once": true }));
    d.until("read", |s| (s.read, s.watch, s.icon_on) == (Light::On, Light::Off, false));
}

#[test]
fn wickerman_knows_the_zone() {
    let feed = golden()["feed"].to_string();
    let mut d = Desk::<Wickerman>::new(wickerman::KIND, Game::Poe1, json!({}), &[]);
    d.all.prices(Arc::new(PriceBook::read(feed, "Mirage", false, 9.).unwrap()));
    let s = d.until("the table", |s| s.table.is_some());
    assert!(s.here.is_empty() && s.level.is_none());
    d.enter("1_1_5", 5, 1);
    d.until("a level", |s| s.level == Some(5));
    d.enter("HideoutLuxurious", 60, 1);
    d.until("home", |s| s.here.is_empty() && s.level == Some(5));
    // Its boss drops one: the icon shows it. Not at home.
    d.enter("MapWorldsTropicalIsland", 83, 1);
    let line = "2026/11/04 21:41:00 9 cff94598 [INFO Client 21088] : You have entered Tropical Island.".to_string();
    d.all.log_lines("a", &[line], |_| Some(woke_base::time::now_ms()), 9);
    d.until("a boss's", |s| s.here.len() == 1 && s.zone == "Tropical Island" && s.level == Some(83));
    // Prices for a window alone.
    d.h.act(wickerman::Do::Open(true));
    let s = d.until("priced", |s| s.looked_at);
    let all = s.table.clone().unwrap();
    assert!(all.all().iter().filter(|v| s.price(v, 0).is_some()).count() > 50);
    d.h.act(wickerman::Do::Slot(Some("Head".into())));
    d.until("heads", |s| s.slot.as_deref() == Some("Head"));
}
#[test]
fn soul_cores_ask_only_for_a_window() {
    let g = golden();
    let d = Desk::<SoulCores>::new(soul_cores::KIND, Game::Poe1, json!({ "core": "might" }), &[(woke_net::prices::overview::OP, json!({ "page": { "lines": g["soul"]["lines"] } }))]);
    d.all.prices(Arc::new(PriceBook::read(g["feed"].to_string(), "Mirage", false, 9.).unwrap()));
    d.until("there", |s| s.core == 1);
    d.asks(&[]);
    d.h.act(soul_cores::Do::Open(true));
    let s = d.until("ranked", |s| matches!(s.found, Found::Ranked { .. }));
    let Found::Ranked { list, known } = &s.found else { unreachable!() };
    let today = &g["soul"]["ranked"][1];
    assert_eq!((list.len(), json!(list[0].skill)), (today.as_array().unwrap().len(), today[0][0].clone()));
    assert!(!known.rolls(1, &list[0].skill).is_empty());
    // Another core needs no new prices.
    d.h.act(soul_cores::Do::Core(2));
    d.until("finesse", |s| s.core == 2 && matches!(&s.found, Found::Ranked { list, .. } if json!(list[0].skill) == g["soul"]["ranked"][2][0][0]));
    d.asks(&[woke_net::prices::overview::OP]);
}

const STEPPE: &str = "MapSteppe";
const RAVINE: &str = "MapRavine";
fn took(d: &Desk<Solver>, rune: &str) { let had = d.until("there", |_| true).carried.len(); d.h.act(solver::Do::Carry(rune.into())); d.until("taken", |s| s.carried.len() == had + 1); }
fn made(area: &str, seed: u32) -> String { format!("2026/11/04 21:30:00 1 cff94598 [DEBUG Client 21088] Generating level 79 area \"{area}\" with seed {seed}") }

/// The runes show in the map they were taken in, wait at home, and go in the next map.
#[test]
fn carried_runes_belong_to_their_map() {
    let mut d = Desk::<Solver>::new(solver::KIND, Game::Poe2, json!({ "carried": [] }), &[]);
    d.enter(STEPPE, 79, 11);
    took(&d, "tidal");
    d.until("shown", |s| s.bar);
    d.enter("HideoutFelled", 65, 1);
    d.until("not at home", |s| !s.bar && s.carried.len() == 1);
    d.enter(STEPPE, 79, 11);
    d.until("back", |s| s.bar);
    // What a map leads to isn't another one.
    for aside in ["Abyss_Depths1", "ExpeditionSubArea_Cavern", "Abyss_Boss1", "G1_town"] {
        d.enter(aside, 79, 5);
        d.until(aside, |s| !s.bar);
        d.enter(STEPPE, 79, 11);
        d.until("back", |s| s.bar);
    }
    took(&d, "moon");
    d.asks(&[]);
    // Nothing carried: nothing to show, and the next map has nothing to clear.
    d.h.act(solver::Do::Off("moon".into()));
    d.h.act(solver::Do::Off("moon".into()));
    d.until("one", |s| s.carried.len() == 1 && s.bar);
    // The same map run once more is another visit.
    d.enter("HideoutFelled", 65, 1);
    d.enter(STEPPE, 79, 12);
    d.asks(&["marks woke-runeshape-reset:7"]);
    d.until("not there", |s| !s.bar);
    // As the marks do it, with their Undo: they're for this map then.
    let set = |v: Value| d.app.change(&mut |s: &mut Value| s["widgets"][0]["carried"] = v.clone());
    set(json!([]));
    d.until("cleared", |s| s.carried.is_empty() && !s.bar);
    set(json!(["tidal"]));
    d.until("undone", |s| s.bar);
    d.enter("ExpeditionLogBook_Atoll", 79, 3);
    d.asks(&["marks woke-runeshape-reset:7"]);
}
#[test]
fn carried_runes_outlive_a_restart() {
    let start = |log: &[String], from: Value| Desk::<Solver>::after(&log.iter().map(String::as_str).collect::<Vec<_>>(), solver::KIND, Game::Poe2, json!({ "carried": ["tidal"], "carriedIn": from }), &[]);
    let here = json!({ "area": STEPPE, "seed": "11" });
    // In the middle of the map, with the ones before it in the log too.
    let d = start(&[made(RAVINE, 4), made("HideoutFelled", 1), made(STEPPE, 11)], here.clone());
    d.until("still there", |s| s.bar);
    d.asks(&[]);
    // At home when it started: they wait.
    let mut d = start(&[made(STEPPE, 11), made("HideoutFelled", 1)], here.clone());
    d.until("read", |s| !s.bar && s.carried.len() == 1);
    d.enter(STEPPE, 79, 11);
    d.until("back", |s| s.bar);
    d.asks(&[]);
    // Another map while the app was shut.
    let d = start(&[made(STEPPE, 11), made(RAVINE, 4)], here.clone());
    d.asks(&["marks woke-runeshape-reset:7"]);
    // From a version that didn't know the map: this one's, till the next.
    let mut d = start(&[made(STEPPE, 11)], Value::Null);
    d.until("taken for this one's", |s| s.bar);
    d.enter(RAVINE, 79, 4);
    d.asks(&["marks woke-runeshape-reset:7"]);
    // The game was started again: nobody is anywhere yet.
    let d = start(&[made(STEPPE, 11), "2026/11/04 22:00:00 ***** LOG FILE OPENING *****".into()], here);
    std::thread::sleep(Duration::from_millis(100));
    d.until("nowhere", |s| !s.bar);
}
/// In the campaign there is no map to clear them: a rune taken in the next area ends the last one's.
#[test]
fn carried_runes_of_the_campaign() {
    let mut d = Desk::<Solver>::new(solver::KIND, Game::Poe2, json!({ "carried": [] }), &[]);
    d.enter("G1_5", 9, 1);
    took(&d, "tidal");
    d.until("shown", |s| s.bar);
    d.enter("G1_6", 10, 2);
    d.until("not there", |s| !s.bar && s.carried.len() == 1);
    d.enter("G1_5", 9, 1);
    d.until("back", |s| s.bar);
    d.enter("G1_6", 10, 2);
    d.h.act(solver::Do::Carry("moon".into()));
    d.until("only the new one", |s| s.bar && s.carried.len() == 1 && s.carried[0].id == "moon");
    d.asks(&[]);
}
#[test]
fn no_carried_runes_in_poe1() {
    let mut d = Desk::<Solver>::new(solver::KIND, Game::Poe1, json!({ "carried": ["tidal"] }), &[]);
    d.until("there", |s| s.carried.len() == 1);
    d.enter("MapWorldsStrand", 83, 1);
    d.enter("MapWorldsBeach", 83, 2);
    std::thread::sleep(Duration::from_millis(100));
    assert!(!d.h.state().unwrap().bar && d.app.tool()["carriedIn"].is_null());
    d.asks(&[]);
}

mod bar {
    use super::*;
    use gpui::{AppContext as _, Bounds, Context, DevicePixels, Entity, IntoElement, Modifiers, MouseButton, ParentElement as _, Render, Styled as _, TestAppContext, VisualTestContext, Window, div, point, px};
    use std::cell::{Cell, RefCell};
    use std::prelude::v1::test;
    use std::rc::Rc;
    use woke_reads::ui::{Bar, BarEvent};
    use woke_settings::Settings;

    struct Screen { bar: Entity<Bar> }
    impl Render for Screen { fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { div().size_full().child(woke_ui::look::window(1.5, self.bar.clone())) } }
    struct Game2<'a> { d: Desk<Solver>, bar: Entity<Bar>, said: Rc<RefCell<Vec<BarEvent>>>, away: Rc<Cell<bool>>, cx: &'a mut VisualTestContext }
    impl Game2<'_> {
        fn new<'a>(cx: &'a mut TestAppContext, runes: Value) -> Game2<'a> {
            let mut d = Desk::<Solver>::new(solver::KIND, Game::Poe2, json!({ "carried": runes, "carriedIn": { "area": STEPPE, "seed": "11" }, "carryHotkey": "Alt + X" }), &[]);
            d.enter(STEPPE, 79, 11);
            d.until("shown", |s| s.bar);
            let (h, away) = (d.h.clone(), Rc::new(Cell::new(false)));
            let gone = away.clone();
            let settings = Rc::new(RefCell::new(Settings::new(Game::Poe2, json!({ "widgets": [] }))));
            cx.executor().allow_parking();
            let (screen, cx) = cx.add_window_view(|_, cx| Screen { bar: cx.new(|cx| Bar::new(h, settings, Rc::new(move |_| gone.get()), cx)) });
            let bar = screen.read_with(cx, |s, _| s.bar.clone());
            let said = Rc::new(RefCell::new(vec![]));
            let all = said.clone();
            cx.update(|_, cx| cx.subscribe(&bar, move |_, e: &BarEvent, _| all.borrow_mut().push(e.clone())).detach());
            Game2 { d, bar, said, away, cx }
        }
        fn state(&mut self, free: bool, open: bool) { self.bar.update(self.cx, |b, cx| b.state(free, open, cx)); self.settle() }
        fn settle(&mut self) { for _ in 0..4 { self.cx.update(|w, _| w.refresh()); self.cx.run_until_parked() } }
        fn runes(&self) -> Vec<(u32, Bounds<DevicePixels>)> { self.said.borrow().iter().rev().find_map(|e| if let BarEvent::At(_, r) = e { Some(r.iter().map(|r| (r.id, r.at)).collect()) } else { None }).unwrap_or_default() }
        fn mouse(&mut self, ids: &[u32]) { self.bar.update(self.cx, |b, cx| b.mouse_over(ids, cx)); self.settle() }
        fn tip(&mut self) -> bool { self.cx.debug_bounds("rune-tip").is_some() }
        fn until(&mut self, what: &str, f: impl Fn(&solver::State) -> bool) { self.d.until(what, f); std::thread::sleep(Duration::from_millis(20)); self.settle() }
        fn middle(&self, i: usize) -> gpui::Point<gpui::Pixels> { let r = self.runes()[i].1; let z = 2.; point(px((r.origin.x.0 as f32 + r.size.width.0 as f32 / 2.) / z), px((r.origin.y.0 as f32 + r.size.height.0 as f32 / 2.) / z)) }
    }

    #[gpui::test]
    fn the_game_keeps_its_clicks_and_the_key_takes_a_rune_off(cx: &mut TestAppContext) {
        let mut g = Game2::new(cx, json!(["tidal", "moon", "power"]));
        assert!(g.said.borrow().is_empty(), "nothing before the game is there");
        g.state(true, false);
        assert_eq!(g.said.borrow()[0], BarEvent::Shows(true));
        let at = g.runes();
        assert_eq!(at.len(), 3);
        assert!(at.windows(2).all(|w| w[0].1.right() < w[1].1.left()), "{at:?}");
        assert!(!g.tip());
        // Nothing under the mouse: the key is the marks'.
        assert!(!g.bar.update(g.cx, |b, cx| b.take_off(cx)));
        g.mouse(&[at[1].0]);
        assert!(g.tip(), "at once");
        // With the mouse there its places stay while Alt is held (touch.rs, KEPT).
        let held = g.runes();
        assert!(held.iter().all(|r| r.0 >= 0x7000_0000) && at.iter().all(|r| r.0 < 0x7000_0000));
        g.mouse(&[held[1].0]);
        assert!(g.tip() && g.runes() == held);
        // The tooltip is told of too, for a scan that reads there.
        assert!(matches!(g.said.borrow().last(), Some(BarEvent::At(all, _)) if all.len() == 2 && all[1].bottom() > all[0].top()));
        // An icon's card over it has the mouse.
        g.mouse(&[held[1].0, 201]);
        assert!(!g.tip());
        g.mouse(&[held[1].0]);
        assert!(g.bar.update(g.cx, |b, cx| b.take_off(cx)));
        g.until("off", |s| s.carried.iter().map(|c| c.id.as_str()).collect::<Vec<_>>() == ["tidal", "power"]);
        assert_eq!(g.runes().len(), 2);
        // While the screen is read it isn't drawn, and its places stay.
        let was = g.said.borrow().len();
        g.away.set(true);
        g.settle();
        assert!(!g.tip() && g.said.borrow().len() == was);
        g.away.set(false);
        g.settle();
        g.mouse(&[]);
        // Something else has the screen, or the game is gone.
        g.state(false, false);
        assert_eq!(g.said.borrow().iter().rev().take(2).collect::<Vec<_>>(), [&BarEvent::Shows(false), &BarEvent::At(vec![], vec![])]);
        // The last rune gone: no bar.
        g.state(true, false);
        for id in ["tidal", "power"] { g.d.h.act(solver::Do::Off(id.into())) }
        g.until("none", |s| s.carried.is_empty());
        assert_eq!(g.said.borrow().last(), Some(&BarEvent::Shows(false)));
    }
    #[gpui::test]
    fn an_open_overlay_moves_it_and_takes_clicks(cx: &mut TestAppContext) {
        let mut g = Game2::new(cx, json!(["tidal", "moon", "power"]));
        g.state(true, true);
        g.cx.update(|w, _| assert_eq!(w.scale_factor(), 2.));
        let from = g.middle(1);
        // A press that moves is a drag: no rune goes.
        g.cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
        g.settle();
        g.cx.simulate_mouse_move(point(from.x - px(60.), from.y - px(200.)), Some(MouseButton::Left), Modifiers::none());
        g.settle();
        g.cx.simulate_mouse_up(point(from.x - px(60.), from.y - px(200.)), MouseButton::Left, Modifiers::none());
        g.until("moved", |s| s.bar_at.is_some() && s.carried.len() == 3);
        let to = g.middle(1);
        assert!((f32::from(from.x - to.x) - 60.).abs() < 2. && (f32::from(from.y - to.y) - 200.).abs() < 2., "{from:?} {to:?}");
        // It stays there over the game.
        g.state(true, false);
        assert_eq!(g.middle(1), to);
        g.state(true, true);
        g.cx.simulate_mouse_move(to, None, Modifiers::none());
        g.settle();
        assert!(g.tip());
        g.cx.simulate_click(to, Modifiers::none());
        g.until("off", |s| s.carried.iter().map(|c| c.id.as_str()).collect::<Vec<_>>() == ["tidal", "power"]);
        // Shut with the mouse on a rune: what was said of it meanwhile counts, and isn't said again.
        let id = g.runes()[0].0;
        g.mouse(&[id]);
        g.state(true, false);
        assert!(g.tip());
        g.mouse(&[]);
        // Shut in the middle of a drag: it stays where it got to.
        g.state(true, true);
        let was = g.d.h.state().unwrap().bar_at;
        let from = g.middle(0);
        g.cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
        g.settle();
        g.cx.simulate_mouse_move(point(from.x + px(90.), from.y), Some(MouseButton::Left), Modifiers::none());
        g.settle();
        g.state(true, false);
        g.until("kept", |s| s.bar_at != was && s.carried.len() == 2);
    }
    #[gpui::test]
    fn names_are_a_choice(cx: &mut TestAppContext) {
        let mut g = Game2::new(cx, json!(["tidal", "glyph:ab"]));
        g.state(true, false);
        let was = g.runes();
        g.d.h.act(solver::Do::Names(true));
        g.until("named", |s| s.names);
        let now = g.runes();
        assert!(now[0].1.size.width.0 > was[0].1.size.width.0 * 3 / 2 && now[1].1.size == was[1].1.size, "{was:?} {now:?}");
    }
}
