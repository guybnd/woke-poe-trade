//! Sessions in a made-up app, with no window and no game: what lands in its files.
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};
use woke_core::GameData;
use woke_feature::log::Opened;
use woke_feature::{App, Asked, Features, Handle, Played, Sound, topics};
use woke_play::areas::Table;
use woke_clock::{day_key, local_date, time_of_day};
fn line_time(line: &str) -> Option<i64> { woke_clock::line_time(line) }
use woke_price::maps::poe2::WaystoneMods;
use woke_price::maps::settings::Rating;
use woke_sessions::feature::{Do, Outside, Sessions, State};
use woke_sessions::sales::Sold;
use woke_net::prices::book::PriceBook;
use woke_settings::Game;

fn public() -> std::path::PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public") }
struct Rest;
impl Outside for Rest {
    fn data(&self, game: Game) -> Option<Arc<GameData>> {
        static D: [OnceLock<Arc<GameData>>; 2] = [OnceLock::new(), OnceLock::new()];
        let (i, g) = if game == Game::Poe2 { (1, woke_core::Game::Poe2) } else { (0, woke_core::Game::Poe1) };
        Some(D[i].get_or_init(|| Arc::new(GameData::load(&public(), g).unwrap())).clone())
    }
    fn areas(&self) -> Option<Table> { Table::read(&std::fs::read(public().join("data/poe2/areas.json")).unwrap()).ok() }
    fn waystones(&self) -> Option<Arc<WaystoneMods>> { WaystoneMods::read(&std::fs::read(public().join("data/poe2/waystone-mods.json")).unwrap()).ok().map(Arc::new) }
    /// One an hour ago for a divine, and one without a price.
    fn sold(&self, _: &str, prices: &PriceBook, _: &dyn Fn(&str, &Value) -> Asked) -> Option<Vec<Sold>> { Some(vec![Sold { at: now() - 110 * MIN * 1000, chaos: prices.divine }, Sold { at: now() - 109 * MIN * 1000, chaos: None }]) }
}

#[derive(Default)]
struct Fake { settings: Mutex<Arc<Value>>, docs: Mutex<HashMap<String, Value>>, locked: AtomicBool, file: Mutex<Vec<String>>, screen: Mutex<Vec<String>>, looks: Mutex<Vec<Value>>, old: Mutex<Vec<Value>>, /** PoE 2's. */ old2: Mutex<Vec<Value>>, /** Each list of a folder waits so long, once read. */ slow: Mutex<Duration>, csv: Mutex<Value>, opened: Mutex<Vec<Value>> }
impl App for Fake {
    fn settings(&self) -> Arc<Value> { self.settings.lock().unwrap().clone() }
    fn change(&self, f: &mut dyn FnMut(&mut Value)) { let mut s = self.settings.lock().unwrap(); let mut v = (**s).clone(); f(&mut v); *s = Arc::new(v) }
    fn ask(&self, game: Option<Game>, op: &str, args: &Value) -> Asked {
        if op == "area-mods-read" {
            self.looks.lock().unwrap().push(args.clone());
            return Ok(json!({ "lines": *self.screen.lock().unwrap() }).to_string())
        }
        if self.locked.load(SeqCst) { return Err("held by another program".into()) }
        let mut old = if game == Some(Game::Poe2) { &self.old2 } else { &self.old }.lock().unwrap();
        match op {
            "sessions-list" => return Ok(json!(*old).to_string()),
            "sessions-save" => { old.retain(|o| o["id"] != args["session"]["id"]); old.push(args["session"].clone()); return Ok("true".into()) }
            "sessions-delete" => { old.retain(|o| o["id"] != args["id"]); return Ok("true".into()) }
            "sessions-export" => { *self.csv.lock().unwrap() = args["rows"].clone(); return Ok(json!("C:\\logs\\sessions.csv").to_string()) }
            _ => {}
        }
        let mut docs = self.docs.lock().unwrap();
        let at = format!("{}/{}", args["collection"].as_str().unwrap_or("deaths"), args["key"].as_str().unwrap_or(if game == Some(Game::Poe2) { "poe2" } else { "poe1" }));
        Ok(match op {
            "doc-get-strict" | "doc-get" => docs.get(&at).unwrap_or(&Value::Null).to_string(),
            "doc-put" => { docs.insert(at, args["value"].clone()); "true".into() }
            "doc-list" => { let c = format!("{}/", args["collection"].as_str().unwrap()); let said = json!(docs.iter().filter(|(k, _)| k.starts_with(&c)).map(|d| d.1).collect::<Vec<_>>()).to_string(); drop(docs); std::thread::sleep(*self.slow.lock().unwrap()); said }
            "death-recap-read" => docs.get(&at).cloned().unwrap_or(json!({ "deaths": [], "runs": [] })).to_string(),
            "death-recap-write" => { docs.insert(at, json!({ "deaths": args["deaths"], "runs": args["runs"] })); "true".into() }
            _ => return Err(format!("nobody asked for {op}")),
        })
    }
    /// Each line counts as one long.
    fn read_back(&self, _: &str, since: Option<i64>, from: u64, to: u64) -> Vec<(String, Option<i64>)> {
        self.file.lock().unwrap()[from as usize..to as usize].iter().map(|l| (l.clone(), line_time(l))).filter(|l| since.is_none_or(|s| l.1.is_some_and(|t| t >= s))).collect()
    }
    fn chat(&self, _: &str) -> u32 { 0 }
    fn search_stash(&self, _: &str) {}
    fn sound(&self, _: Sound) {}
    fn open(&self, _: &str, to: Value) { self.opened.lock().unwrap().push(to) }
    fn link(&self, _: &str) {}
    fn alert(&self, _: &str, _: &str) {}
    fn tell_page(&self, _: &str, _: Value) {}
    fn log(&self, line: &str) { panic!("{line}") }
}
impl Fake {
    fn doc(&self, at: &str) -> Value { self.docs.lock().unwrap().get(at).cloned().unwrap_or_default() }
    fn has(&self, at: &str, v: Value) { self.docs.lock().unwrap().insert(at.into(), v); }
}
fn prices(game: Game) -> Arc<PriceBook> {
    let text = json!({ "currencyOverviews": [{ "type": "Currency", "lines": [{ "name": "Divine Orb", "chaos": 150., "graph": [] }] }] }).to_string();
    Arc::new(PriceBook::read(text, if game == Game::Poe2 { "Dawn" } else { "Mirage" }, game == Game::Poe2, 1.).unwrap())
}
fn start(app: &Arc<Fake>, game: Game) -> (Features, Handle<Sessions>) {
    let all = Features::new(app.clone(), Played::new(game, "Mirage"));
    let h = all.add(|| Sessions::new(Arc::new(Rest)));
    all.settings(&|_| true);
    all.prices(prices(game));
    (all, h)
}
fn until(what: &str, h: &Handle<Sessions>, f: impl Fn(&State) -> bool) -> Arc<State> {
    let end = Instant::now() + Duration::from_secs(8);
    loop {
        if let Some(s) = h.state().filter(|s| f(s)) { return s }
        assert!(Instant::now() < end, "{what}");
        std::thread::sleep(Duration::from_millis(2));
    }
}
fn log(app: &Fake, path: &str, poe2: bool) -> Opened { Opened { path: path.into(), poe2, id: 1, at: app.file.lock().unwrap().len() as u64 } }
fn now() -> i64 { woke_base::time::now_ms() / 1000 * 1000 }
/// A line written so many seconds ago.
fn ago(s: i64, text: &str) -> String { line_at(now() - s * 1000, text) }
fn line_at(at: i64, text: &str) -> String {
    let ((y, m, d), (h, min)) = (local_date(at), time_of_day(at));
    format!("{y}/{m:02}/{d:02} {h:02}:{min:02}:{:02} 1 a [INFO Client 1] {text}", at / 1000 % 60)
}
fn area(id: &str, level: u32, seed: u32) -> String { format!("Generating level {level} area \"{id}\" with seed {seed}") }
const MIN: i64 = 60;

/// An evening from before the app was opened: two maps, a death, home, then quiet.
fn evening(poe2: bool) -> Vec<String> {
    let (one, two) = if poe2 { ("MapRiverhold", "MapSump") } else { ("MapWorldsStrand", "MapWorldsDunes") };
    let named = |n: &str| if poe2 { format!("[SCENE] Set Source [{n}]") } else { format!(": You have entered {n}.") };
    let names = if poe2 { ["Riverhold", "Sump"] } else { ["Strand", "Dunes"] };
    vec![
        ago(120 * MIN, &area(one, 75, 7)), ago(120 * MIN - 2, &named(names[0])), ago(117 * MIN, ": Zed has been slain."),
        ago(115 * MIN, &area("HideoutFelled", 60, 1)), ago(112 * MIN, &area(two, 75, 8)), ago(112 * MIN - 2, &named(names[1])), ago(106 * MIN, &area("HideoutFelled", 60, 1)), ago(105 * MIN, ": AFK mode is now OFF."),
    ]
}

#[test]
fn an_evening_with_the_app_closed_and_then_a_map() {
    for game in [Game::Poe1, Game::Poe2] {
        let two = game == Game::Poe2;
        let g = if two { "-poe2" } else { "" };
        let app = Arc::new(Fake::default());
        *app.file.lock().unwrap() = evening(two);
        // Net worth read the stash a minute after the last map.
        let read = now() - 104 * MIN * 1000;
        app.has(&format!("net-worth{g}/Mirage-gains"), json!([{ "at": read, "since": read - 1_000_000, "netChaos": 300, "netDivine": 2, "added": 300, "removed": 0 }]));
        app.has(&format!("net-worth{g}/Mirage-ledger"), json!({ "diffs": [{ "at": read, "added": [{ "name": "Mageblood", "count": 1, "chaos": 290 }] }] }));
        let (all, h) = start(&app, game);
        all.log_opened(log(&app, "a", two));
        let s = until("the evening", &h, |s| s.nights.len() == 1);
        let n = &s.nights[0];
        assert_eq!((n.maps.len(), n.deaths_at.len(), n.profit_chaos, n.divine), (2, 1, Some(300.), Some(150.)));
        assert_eq!(n.best.as_ref().map(|b| b.item()), Some("Mageblood"));
        assert_eq!((s.maps.len(), s.deaths.deaths.len(), s.live.is_none(), s.poe2), (2, 1, true, two));
        assert_eq!((s.maps[0].deaths, s.maps[1].deaths, s.maps[0].league.as_deref()), (0, 1, Some("Mirage")));

        // Now a map while it's open, checked before it was opened.
        let (text, tier) = checked_item(two);
        all.told(topics::ITEM, &json!({ "text": text }));
        let (id, name, level) = if two { ("MapRiverhold", "[SCENE] Set Source [Riverhold]", 64 + tier) } else { ("MapWorldsStrand", ": You have entered Strand.", 84) };
        all.log_lines("a", &[ago(0, &area(id, level, 99)), ago(0, name)], line_time, 10);
        let s = until("the live map", &h, |s| s.live.is_some() && s.deaths.runs.len() == 1);
        assert_eq!(s.live.as_ref().unwrap().maps.len(), 1);
        assert!(s.deaths.runs[0].by_tier || !two);
        // Every map saved comes in with the older ones while Map history is open.
        h.act(Do::History(true));
        until("the history", &h, |s| s.all.as_ref().is_some_and(|a| a.len() == 2));
        all.log_lines("a", &[ago(-1, &area("MapWorldsCemetery", 84, 100))], line_time, 12);
        until("one more in it", &h, |s| s.all.as_ref().is_some_and(|a| a.len() == 3));
        assert!(all.stop(Duration::from_secs(5)));
        // All of it is in the files, by the names today's app reads.
        assert_eq!(app.doc(&format!("session-story{g}/nights")).as_array().unwrap().len(), 1);
        assert_eq!(app.doc(&format!("session-story{g}/recent-maps")).as_array().unwrap().len(), 3);
        assert!(app.doc(&format!("session-story{g}/tonight"))["segs"].as_array().unwrap().len() >= 2);
        let days: usize = app.docs.lock().unwrap().iter().filter(|(k, _)| k.starts_with(&format!("map-history{g}/"))).map(|d| d.1.as_array().unwrap().len()).sum();
        assert_eq!(days, 3);
        assert!(!app.doc(&format!("map-history{g}/{}", day_key(now() - 120 * MIN * 1000))).is_null());
        let kept = app.doc(if two { "deaths/poe2" } else { "deaths/poe1" });
        assert_eq!((kept["deaths"].as_array().unwrap().len(), kept["runs"].as_array().unwrap().len()), (1, 1));
        // The screen is read in PoE 1 only.
        if two { assert!(app.looks.lock().unwrap().is_empty()) }

        // Opened again: nothing twice, and tonight goes on.
        let (all, h) = start(&app, game);
        app.file.lock().unwrap().extend([ago(0, &area("HideoutFelled", 60, 1))]);
        all.log_opened(log(&app, "a", two));
        let n = |s: &State| (s.nights.len(), s.maps.len(), s.deaths.deaths.len());
        until("the same again", &h, |s| s.live.is_some() && n(s) == (1, 3, 1));
        std::thread::sleep(Duration::from_millis(50));
        assert_eq!(n(&h.state().unwrap()), (1, 3, 1));
        assert!(all.stop(Duration::from_secs(5)));
    }
}
/// The summary of a map: as you come out of it, until you're in one again, and only of what happens now.
#[test]
fn a_map_you_just_left() {
    for game in [Game::Poe1, Game::Poe2] {
        // From one moment: these lines stay as far apart as they say, also when a second passes in between.
        let start_at = now();
        let ago = |s: i64, text: &str| line_at(start_at - s * 1000, text);
        let two = game == Game::Poe2;
        let app = Arc::new(Fake::default());
        *app.settings.lock().unwrap() = Arc::new(json!({ "widgets": [{ "wmId": 1, "wmType": "woke-session-analytics" }] }));
        *app.file.lock().unwrap() = evening(two);
        let (all, h) = start(&app, game);
        all.log_opened(log(&app, "a", two));
        h.act(Do::History(true));
        until("the evening", &h, |s| s.maps.len() == 2 && s.all.is_some());
        assert!(h.state().unwrap().after.is_none(), "read back: left long ago");
        let (id, name) = if two { ("MapRiverhold", "Riverhold") } else { ("MapWorldsStrand", "Strand") };
        let home = |s: i64| ago(s, &area("HideoutFelled", 60, 1));
        let say = |l: &[String]| all.log_lines("a", l, line_time, 9);
        say(&[ago(900, &area(id, 80, 50)), ago(899, &if two { format!("[SCENE] Set Source [{name}]") } else { format!(": You have entered {name}.") }), ago(850, ": Zed has been slain.")]);
        let s = until("in it", &h, |s| s.here.is_some());
        let here = s.here.as_ref().unwrap();
        assert!((here.run.name.as_str(), here.run.deaths, here.usual) == (name, 1, None) && here.since == Some(here.run.entered_at) && s.live.is_some());
        assert_eq!(here.ms(here.run.entered_at + 65_000), 65_000);
        assert!(h.state().unwrap().after.is_none());
        say(&[home(780)]);
        let s = until("left", &h, |s| s.after.is_some());
        assert!(s.here.is_none() && s.going.hub);
        let a = s.after.as_ref().unwrap();
        assert_eq!((a.run.name.as_str(), a.run.map_ms, a.run.deaths, a.usual, a.last.as_ref().map(|l| l.1)), (name, 120_000, 1, None, Some(6 * MIN * 1000)));
        // It isn't saved before the next one, and listed all the same.
        assert_eq!((s.maps.len(), s.all.as_ref().unwrap().len(), s.all.as_ref().unwrap()[0].entered_at, s.all.as_ref().unwrap()[0].league.as_deref()), (2, 3, a.run.entered_at, Some("Mirage")));
        // Back in through its portal, and out again: the whole of it.
        say(&[ago(700, &area(id, 80, 50))]);
        let s = until("back in", &h, |s| s.after.is_none());
        let here = s.here.as_ref().unwrap();
        assert_eq!(here.ms(here.since.unwrap() + 1_000), 121_000, "its time goes on where it was");
        // AFK it stands still.
        say(&[ago(660, ": AFK mode is now ON. Autoreply \"This player is AFK.\"")]);
        assert_eq!(until("AFK", &h, |s| s.going.afk).here.as_ref().unwrap().since, None);
        say(&[ago(660, ": AFK mode is now OFF.")]);
        until("back", &h, |s| !s.going.afk);
        say(&[home(640)]);
        assert_eq!(until("out again", &h, |s| s.after.is_some()).after.as_ref().unwrap().run.map_ms, 180_000);
        // From one straight into the next there is nothing to say; that one counts by now.
        say(&[ago(600, &area(id, 80, 51))]);
        until("the next", &h, |s| s.after.is_none() && s.maps.len() == 3);
        say(&[home(500)]);
        let s = until("its own", &h, |s| s.after.is_some());
        assert_eq!((s.after.as_ref().unwrap().runs.clone(), s.all.as_ref().unwrap().len()), (vec![180_000, 100_000], 4));
        // The game shut in a map is no leaving.
        say(&[ago(400, &area(id, 80, 52)), ago(300, "").replace("[INFO Client 1] ", "***** LOG FILE OPENING *****")]);
        until("shut", &h, |s| s.after.is_none() && s.maps.len() == 4);
        // Turned off.
        say(&[ago(200, &area(id, 80, 53)), home(100)]);
        until("once more", &h, |s| s.after.is_some());
        app.change(&mut |v| v["widgets"][0]["afterMap"] = false.into());
        all.settings(&|_| true);
        until("off", &h, |s| !s.desk.after);
        app.change(&mut |v| v["widgets"][0]["skipAreas"] = json!([name]));
        app.change(&mut |v| v["widgets"][0]["afterMap"] = true.into());
        all.settings(&|_| true);
        // A vault, or what you don't count as a map.
        say(&[ago(60, &area(id, 80, 54)), home(30)]);
        until("not counted", &h, |s| s.all.as_ref().unwrap().len() == 7);
        assert!(h.state().unwrap().after.is_none(), "{game:?}");
        say(&[ago(20, &area(id, 80, 55))]);
        until("in a vault", &h, |s| s.all.as_ref().unwrap().len() == 7 && !s.going.hub);
        assert!(h.state().unwrap().here.is_none(), "{game:?}");
        // Net worth's run, as it's written.
        let c = format!("net-worth{}", if two { "-poe2" } else { "" });
        app.has(&format!("{c}/Mirage-run-glance"), json!({ "league": "Mirage", "maps": 2, "profitChaos": 40, "startAt": 5, "at": 6 }));
        all.told(topics::DOC, &json!({ "collection": c, "key": "Mirage-run-glance" }));
        assert_eq!(until("a run", &h, |s| s.desk.run.is_some()).desk.run.as_ref().unwrap().profit, 40.);
        h.act(Do::Set("glancePos", json!({ "x": 0.2, "y": 0.1 })));
        until("moved", &h, |_| app.settings.lock().unwrap()["widgets"][0]["glancePos"]["x"] == 0.2);
        assert!(all.stop(Duration::from_secs(5)));
    }
}
/// A copied map of this game that its mods can be read of, and its tier.
fn checked_item(poe2: bool) -> (String, u32) {
    let mut text = String::new();
    std::io::Read::read_to_string(&mut flate2::read::GzDecoder::new(std::fs::File::open(concat!(env!("CARGO_MANIFEST_DIR"), "/../../goldens/sessions/mods.ndjson.gz")).unwrap()), &mut text).unwrap();
    text.lines().map(|l| serde_json::from_str::<Value>(l).unwrap()).find(|l| l["game"] == if poe2 { "poe2" } else { "poe1" } && l["check"]["tier"].as_i64() >= Some(if poe2 { 1 } else { 16 }))
        .map(|l| (l["text"].as_str().unwrap().to_string(), l["check"]["tier"].as_u64().unwrap() as u32)).unwrap()
}

#[test]
fn the_mods_on_the_screen() {
    let app = Arc::new(Fake::default());
    *app.screen.lock().unwrap() = vec!["Monsters are Hexproof".into(), "Players are Cursed with Enfeeble".into(), "Area is corrupted".into()];
    let (all, h) = start(&app, Game::Poe1);
    all.log_opened(log(&app, "a", false));
    all.log_lines("a", &[ago(0, &area("MapWorldsStrand", 84, 99)), ago(0, ": You have entered Strand.")], line_time, 2);
    let s = until("the list", &h, |s| s.deaths.runs.len() == 1);
    assert!(s.deaths.runs[0].mods.iter().any(|m| m.matcher == "Monsters are Hexproof"));
    until("both looks", &h, |_| app.looks.lock().unwrap().len() == 2);
    assert_eq!(*app.looks.lock().unwrap(), [json!({ "delayMs": 3000 }), json!({ "delayMs": 5000 })]);
    assert!(all.stop(Duration::from_secs(5)));
}

#[test]
fn a_held_file_loses_nothing_and_counts_nothing_twice() {
    let app = Arc::new(Fake::default());
    *app.file.lock().unwrap() = evening(false);
    let (all, h) = start(&app, Game::Poe1);
    all.log_opened(log(&app, "a", false));
    // Stopped before, the deaths would come from the log with the next start.
    until("saved", &h, |s| s.nights.len() == 1 && !app.doc("deaths/poe1").is_null());
    assert!(all.stop(Duration::from_secs(5)));
    let before = app.docs.lock().unwrap().clone();

    app.locked.store(true, SeqCst);
    let (all, h) = start(&app, Game::Poe1);
    all.log_opened(log(&app, "a", false));
    let s = until("the error", &h, |s| !s.nights_error.is_empty() && !s.deaths_error.is_empty());
    assert!(s.nights.is_empty() && s.live.is_none());
    app.locked.store(false, SeqCst);
    // It's tried again after three seconds.
    let s = until("read", &h, |s| s.nights.len() == 1 && s.nights_error.is_empty());
    assert_eq!(s.maps.len(), 2);
    h.act(Do::Retry);
    until("the deaths", &h, |s| s.deaths.deaths.len() == 1 && s.deaths_error.is_empty());
    assert!(all.stop(Duration::from_secs(5)));
    let after = app.docs.lock().unwrap().clone();
    for (k, v) in &after { assert_eq!(before.get(k), Some(v), "{k}") }
    assert_eq!(before.len(), after.len());
}

#[test]
fn changing_games_keeps_each_ones_own() {
    let app = Arc::new(Fake::default());
    let (all, h) = start(&app, Game::Poe1);
    all.log_opened(log(&app, "a", false));
    all.log_lines("a", &[ago(1, &area("MapWorldsStrand", 84, 5)), ago(1, ": Zed has been slain.")], line_time, 2);
    until("one", &h, |s| s.live.is_some() && s.deaths.deaths.len() == 1);
    // At once, before the death was written.
    all.played(Played::new(Game::Poe2, "Dawn"));
    all.log_opened(Opened { path: "b".into(), poe2: true, id: 2, at: 0 });
    all.log_lines("b", &[ago(0, &area("MapRiverhold", 80, 6)), ago(0, "[SCENE] Set Source [Riverhold]")], line_time, 2);
    let s = until("the other", &h, |s| s.poe2 && s.live.is_some());
    assert!(s.deaths.deaths.is_empty());
    assert!(all.stop(Duration::from_secs(5)));
    assert_eq!(app.doc("deaths/poe1")["deaths"].as_array().unwrap().len(), 1);
    assert!(app.doc("deaths/poe2").is_null());
    assert_eq!(app.doc("session-story/tonight")["segs"].as_array().unwrap().len(), 1);
    assert_eq!(app.doc("session-story-poe2/tonight")["segs"].as_array().unwrap().len(), 1);
}

/// What its window does: a rating, the range, and Farming's old sessions.
#[test]
fn what_the_window_asks_for() {
    for game in [Game::Poe1, Game::Poe2] {
        let two = game == Game::Poe2;
        let app = Arc::new(Fake::default());
        *app.settings.lock().unwrap() = Arc::new(json!({ "widgets": [
            { "wmId": 1, "wmType": "woke-session-analytics", "range": "league" },
            { "wmId": 2, "wmType": "woke-map-mods", "wmFlags": [], "activeProfile": 1, "profiles": [{ "id": 1, "name": "Mine", "ratings": {} }] },
        ] }));
        let old = || if two { &app.old2 } else { &app.old }.lock().unwrap();
        *old() = vec![
            json!({ "id": "a", "league": "Mirage", "strategy": "Old", "startedAt": 5, "endedAt": 9, "durationMs": 4, "maps": 1, "kept": 1, "loot": [], "runs": [{ "name": "Strand", "at": 5, "mapMs": 4, "loot": [{ "type": "Currency", "name": "Divine Orb", "qty": 1, "chaos": 150 }] }] }),
            json!({ "id": "b", "league": "Mirage", "startedAt": 15, "endedAt": 19, "durationMs": 4, "maps": 1 }),
        ];
        let (all, h) = start(&app, game);
        // Its settings go round, as the app sends them.
        let turn = || all.settings(&|_| true);
        h.act(Do::Open(true));
        let s = until("the old ones", &h, |s| s.desk.farming.as_ref().is_some_and(|f| f.len() == 2));
        assert!(s.desk.open && s.desk.farming.as_ref().unwrap()[0].id == "b");
        // Two changes at once: the second is made to what the first left.
        h.act(Do::Change("a".into(), Box::new(|s| s.strategy = "New".into())));
        h.act(Do::Change("a".into(), Box::new(|s| s.runs[0].loot[0].set_price(Some(99.)))));
        h.act(Do::Change("gone".into(), Box::new(|_| panic!("not there"))));
        until("both", &h, |_| { let o = old(); let a = o.iter().find(|s| s["id"] == "a").unwrap(); a["strategy"] == "New" && a["runs"][0]["loot"][0]["chaos"] == 99 && a["runs"][0]["loot"][0]["read"] == 150 && a["kept"] == 1 });
        // A list asked for before a change doesn't take it back, and what can't be saved stays, also when the window is opened anew.
        app.locked.store(true, SeqCst);
        h.act(Do::Change("a".into(), Box::new(|s| s.strategy = "Newer".into())));
        until("not saved", &h, |s| !s.desk.farming_error.is_empty());
        app.locked.store(false, SeqCst);
        (h.act(Do::Open(false)), h.act(Do::Open(true)));
        let named = |s: &State| s.desk.farming.as_ref().and_then(|f| f.iter().find(|s| s.id == "a").map(|s| s.strategy == "Newer"));
        until("still there", &h, |s| named(s) == Some(true) && !s.desk.farming_error.is_empty());
        h.act(Do::Retry);
        until("saved now", &h, |s| s.desk.farming_error.is_empty() && old().iter().any(|s| s["strategy"] == "Newer"));
        for n in 0..20 {
            (h.act(Do::Open(true)), h.act(Do::Change("a".into(), Box::new(move |s| s.strategy = format!("{n}")))));
        }
        until("the last one", &h, |s| s.desk.farming.as_ref().is_some_and(|f| f.iter().any(|s| s.strategy == "19")) && old().iter().any(|s| s["strategy"] == "19"));
        std::thread::sleep(Duration::from_millis(50));
        let one = h.state().unwrap().desk.farming.as_ref().unwrap().iter().find(|s| s.id == "a").unwrap().clone();
        assert_eq!((one.strategy.as_str(), one.runs[0].loot[0].chaos), ("19", Some(99.)));
        h.act(Do::Remove("a".into()));
        until("removed", &h, |s| s.desk.farming.as_ref().unwrap().len() == 1 && old().len() == 1);
        h.act(Do::Save(Box::new(one)));
        until("back", &h, |s| s.desk.farming.as_ref().unwrap().len() == 2 && old().len() == 2);
        h.act(Do::Export(vec!["a".into()]));
        until("the file", &h, |s| s.desk.exported == "Saved sessions.csv");
        assert!(app.csv.lock().unwrap().as_array().is_some_and(|r| !r.is_empty()));

        h.act(Do::Range(woke_sessions::totals::Range::Week));
        h.act(Do::ListVaults(true));
        until("saved", &h, |_| { turn(); let s = app.settings(); s["widgets"][0].to_string().contains("\"7d\"") && s["widgets"][0].to_string().contains("\"historySkipped\":true") });
        until("shown", &h, |s| { turn(); s.desk.vaults && s.desk.range == woke_sessions::totals::Range::Week });

        // A map checked, then opened: its mods, and a rating of one.
        all.log_opened(log(&app, "a", two));
        let (text, tier) = checked_item(two);
        all.told(topics::ITEM, &json!({ "text": text }));
        let (id, name, level) = if two { ("MapRiverhold", "[SCENE] Set Source [Riverhold]", 64 + tier) } else { ("MapWorldsStrand", ": You have entered Strand.", 84) };
        all.log_lines("a", &[ago(0, &area(id, level, 99)), ago(0, name), ago(0, ": Zed has been slain.")], line_time, 3);
        let s = until("the map", &h, |s| s.deaths.runs.len() == 1);
        h.act(Do::Unfold(Some(s.deaths.runs[0].key.clone())));
        let s = until("its mods", &h, |s| s.desk.mods.as_ref().is_some_and(|m| m.can_rate && !m.rated.is_empty()));
        let of = s.desk.mods.as_ref().unwrap().rated.iter().find_map(|r| r.key.clone()).unwrap().0;
        h.act(Do::Rate { key: of.clone(), rating: Rating::Deadly });
        until("rated", &h, |s| { turn(); s.desk.mods.as_ref().unwrap().rated[0].rating == Rating::Deadly && s.desk.mods.as_ref().unwrap().rated[0].key.as_ref().unwrap().0 == of });
        let mods = app.settings()["widgets"][1].clone();
        let kept = if two { &mods["poe2"]["waystone"]["ratings"][&of] } else { &mods["profiles"][0]["ratings"][&of] };
        assert_eq!(*kept, "deadly", "{mods}");
        h.act(Do::Show(json!({ "tab": "nights" })));
        until("its window", &h, |_| *app.opened.lock().unwrap() == [json!({ "tab": "nights" })]);
        // Shut: the big lists go.
        h.act(Do::Open(false));
        until("let go", &h, |s| s.desk.farming.is_none() && s.desk.mods.is_none() && !s.desk.open);
        assert!(all.stop(Duration::from_secs(5)));
    }
}

/// What was asked for while files were held, slow or another game was played.
#[test]
fn nothing_is_lost_on_the_way() {
    let app = Arc::new(Fake::default());
    *app.old.lock().unwrap() = vec![json!({ "id": "a", "league": "Mirage", "strategy": "Old", "startedAt": 5, "endedAt": 9, "durationMs": 4, "maps": 1 })];
    let named = |n: &str| app.old.lock().unwrap().iter().any(|s| s["strategy"] == n);
    let (all, h) = start(&app, Game::Poe1);
    h.act(Do::Open(true));
    until("the old one", &h, |s| s.desk.farming.as_ref().is_some_and(|f| f.len() == 1));
    // A change that can't be saved outlives a change of league, and one of game: it goes to its own game's files.
    app.locked.store(true, SeqCst);
    h.act(Do::Change("a".into(), Box::new(|s| s.strategy = "New".into())));
    until("not saved", &h, |s| !s.desk.farming_error.is_empty());
    all.played(Played::new(Game::Poe1, "Standard"));
    until("still said", &h, |s| s.desk.league == "Standard" && !s.desk.farming_error.is_empty());
    app.locked.store(false, SeqCst);
    all.played(Played::new(Game::Poe2, "Dawn"));
    until("PoE 2's own list", &h, |s| s.poe2 && s.desk.farming.as_ref().is_some_and(|f| f.is_empty()) && s.desk.farming_error.is_empty());
    h.act(Do::Retry);
    all.played(Played::new(Game::Poe1, "Mirage"));
    let s = until("back", &h, |s| !s.poe2 && s.desk.farming.as_ref().is_some_and(|f| f.len() == 1));
    assert_eq!(s.desk.farming.as_ref().unwrap()[0].strategy, "New");
    assert!(!named("New") && app.old2.lock().unwrap().is_empty());
    // Closed without Try again, it's tried once more.
    assert!(all.stop(Duration::from_secs(5)));
    assert!(named("New") && app.old2.lock().unwrap().is_empty());

    // Neither read nor saved: Try again does both.
    app.locked.store(true, SeqCst);
    let (all, h) = start(&app, Game::Poe1);
    h.act(Do::Open(true));
    until("not read", &h, |s| !s.desk.farming_error.is_empty() && s.desk.farming.is_none());
    h.act(Do::Save(Box::new(woke_sessions::totals::Session { id: "b".into(), strategy: "Put back".into(), ..Default::default() })));
    std::thread::sleep(Duration::from_millis(30));
    app.locked.store(false, SeqCst);
    h.act(Do::Retry);
    until("read and saved", &h, |s| s.desk.farming.as_ref().is_some_and(|f| f.len() == 2) && s.desk.farming_error.is_empty());
    assert!(named("Put back"));

    // A map saved while every map is being read is among them, and stays when they can't be read again.
    all.log_opened(log(&app, "a", false));
    *app.slow.lock().unwrap() = Duration::from_millis(400);
    h.act(Do::History(true));
    std::thread::sleep(Duration::from_millis(100));
    all.log_lines("a", &[ago(200, &area("MapWorldsStrand", 84, 5)), ago(200, ": You have entered Strand."), ago(1, &area("MapWorldsDunes", 84, 6))], line_time, 3);
    until("the one saved meanwhile", &h, |s| s.all.as_ref().is_some_and(|a| a.len() == 1 && a[0].name == "Strand"));
    *app.slow.lock().unwrap() = Duration::ZERO;
    app.locked.store(true, SeqCst);
    h.act(Do::History(true));
    until("not read again", &h, |s| s.all.is_some() && !s.maps_error.is_empty());
    app.locked.store(false, SeqCst);
    h.act(Do::Retry);
    until("read again", &h, |s| s.all.as_ref().is_some_and(|a| a.len() == 1) && s.maps_error.is_empty());
    // A search wants them too, and each lets go of its own.
    h.act(Do::Ran(true));
    let s = until("for a search", &h, |s| s.ran.is_some());
    let r = &s.ran.as_ref().unwrap()[0];
    assert_eq!((&*r.area, &*r.name, r.level, r.league.as_deref()), ("MapWorldsStrand", "Strand", 84, Some("Mirage")));
    h.act(Do::History(false));
    until("the search still has them", &h, |s| s.all.is_some() && s.ran.is_some());
    h.act(Do::Ran(false));
    until("let go", &h, |s| s.all.is_none() && s.ran.is_none());
    assert!(all.stop(Duration::from_secs(5)));
}
/// The files can't be read as the app starts: an evening of days ago, played with the app closed, still comes in.
#[test]
fn an_older_evening_behind_a_held_file() {
    for saved in [true, false] {
        let app = Arc::new(Fake::default());
        *app.file.lock().unwrap() = vec![ago(50 * 60 * MIN, &area("MapWorldsStrand", 84, 5)), ago(50 * 60 * MIN - 5, ": You have entered Strand."), ago(50 * 60 * MIN - 600, &area("HideoutFelled", 60, 1))];
        // The last thing saved is of three days ago; or nothing was ever, and then a day is enough.
        let at = now() - 72 * 60 * MIN * 1000;
        if saved { app.has("session-story/nights", json!([{ "id": "s", "startedAt": at, "endedAt": at + 1000, "maps": [], "strip": [] }])) }
        app.locked.store(true, SeqCst);
        let (all, h) = start(&app, Game::Poe1);
        all.log_opened(log(&app, "a", false));
        until("the error", &h, |s| !s.nights_error.is_empty());
        std::thread::sleep(Duration::from_millis(100));
        app.locked.store(false, SeqCst);
        let s = until("read", &h, |s| s.nights_error.is_empty() && (!saved || s.nights.len() == 2));
        std::thread::sleep(Duration::from_millis(50));
        assert_eq!((s.nights.len(), h.state().unwrap().maps.len()), if saved { (2, 1) } else { (0, 0) });
        assert!(all.stop(Duration::from_secs(5)));
    }
}
/// Saved by a newer app, or by hand: what isn't known stays, what is odd costs only itself.
#[test]
fn odd_records_stay_whole() {
    use woke_sessions::{maps::MapRun, night::Night};
    let m: MapRun = serde_json::from_value(json!({ "key": "MapWorldsStrand:1", "enteredAt": 5, "mapMs": 6, "npcs": ["Einhar", 7] })).unwrap();
    assert_eq!(m.npcs, ["Einhar"]);
    assert!(serde_json::from_value::<MapRun>(json!({ "key": "MapWorldsStrand:1", "enteredAt": 5, "mapMs": 6 })).is_ok());
    let n: Night = serde_json::from_value(json!({ "id": "a", "startedAt": 5, "maps": [{ "name": "Strand", "new": 1 }], "strip": [{ "ms": 5, "map": 0, "new": 2 }] })).unwrap();
    let back = serde_json::to_value(n).unwrap();
    assert_eq!((&back["maps"][0]["new"], &back["strip"][0]["new"]), (&json!(1), &json!(2)));
}

/// Sales as a file says, which can be locked.
struct Saved;
impl Outside for Saved {
    fn data(&self, _: Game) -> Option<Arc<GameData>> { None }
    fn areas(&self) -> Option<Table> { Rest.areas() }
    fn waystones(&self) -> Option<Arc<WaystoneMods>> { None }
    fn sold(&self, league: &str, _: &PriceBook, ask: &dyn Fn(&str, &Value) -> Asked) -> Option<Vec<Sold>> {
        let v: Value = serde_json::from_str(&ask("doc-get-strict", &json!({ "collection": "sales", "key": league })).ok()?).ok()?;
        Some(v.as_array()?.iter().map(|c| Sold { at: 5, chaos: c.as_f64() }).collect())
    }
}
#[test]
fn sales_come_by_themselves_and_go_when_left_out() {
    let app = Arc::new(Fake::default());
    app.has("sales/Mirage", json!([40., 60.]));
    let all = Features::new(app.clone(), Played::new(Game::Poe2, "Mirage"));
    let h = all.add(|| Sessions::new(Arc::new(Saved)));
    app.locked.store(true, SeqCst);
    all.settings(&|_| true);
    all.prices(prices(Game::Poe2));
    let n = |s: &State| s.desk.sold.as_ref().map(|s| s.len());
    until("none yet", &h, |s| n(s) == Some(0));
    // Nothing else is asked of it: it looks again.
    app.locked.store(false, SeqCst);
    until("read after all", &h, |s| n(s) == Some(2));
    app.has("sales/Mirage", json!([40.]));
    all.told(topics::DOC, &json!({ "collection": "net-worth-poe2", "key": "line-out:Mirage" }));
    until("one left out", &h, |s| n(s) == Some(1));
    // Locked: what is shown stays.
    app.locked.store(true, SeqCst);
    all.told("trade-history", &json!({}));
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(n(&h.state().unwrap()), Some(1));
}
