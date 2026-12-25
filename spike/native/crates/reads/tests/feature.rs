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
struct Fake { settings: Mutex<Arc<Value>>, all: OnceLock<Weak<Features>>, answers: Mutex<BTreeMap<String, Asked>>, /** Ops, marks and windows, as they were asked for. */ asked: Mutex<Vec<String>> }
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
    fn read_back(&self, _: &str, _: Option<i64>, _: u64, _: u64) -> Vec<(String, Option<i64>)> { vec![] }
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
    fn new(kind: &str, game: Game, more: Value, answers: &[(&str, Value)]) -> Desk<F> {
        let mut tool = json!({ "wmId": 7, "wmType": kind, "wmWants": "hide" });
        for (k, v) in more.as_object().unwrap() { tool[k] = v.clone() }
        let app = Arc::new(Fake { settings: Mutex::new(Arc::new(json!({ "widgets": [tool] }))), ..Fake::default() });
        app.answer("ocr-check", Ok(json!({ "ok": true })));
        for (op, v) in answers { app.answer(op, Ok(v.clone())) }
        let all = Arc::new(Features::new(app.clone(), Played::new(game, "Mirage")));
        app.all.set(Arc::downgrade(&all)).unwrap();
        let h = all.add(F::default);
        all.settings(&|_| true);
        all.log_opened(Opened { path: "a".into(), poe2: game == Game::Poe2, id: 1, at: 0 });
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
