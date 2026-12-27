//! The Sessions window off screen, in both games, over a made-up week of maps:
//! `sessions_window <out folder>`. On Linux. It's worked as a player does, and a
//! step that does nothing fails it.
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
use gpui::{point, px};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, Weak};
use std::time::{Duration, Instant};
use woke_base::time::now_ms;
use woke_clock::{line_time, local_date, time_of_day};
use woke_core::GameData;
use woke_dock::play::{Play as Dock, Spot};
use woke_feature::log::Opened;
use woke_feature::*;
use woke_net::prices::book::{PriceBook, namespace_for_type};
use woke_play::areas::Table;
use woke_price::maps::poe2::WaystoneMods;
use woke_sessions::feature::{KIND, Outside, Sessions, State};
use woke_sessions::sales::Sold;
use woke_sessions::ui::{SessionsIcon, SessionsWindow};
use woke_settings::{Game, Settings};

fn repo() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..") }
fn public() -> PathBuf { repo().join("renderer/public") }
const MIN: i64 = 60_000;
const DAY: i64 = 24 * 60 * MIN;

struct Files;
impl Outside for Files {
    fn data(&self, game: Game) -> Option<Arc<GameData>> {
        static D: [OnceLock<Arc<GameData>>; 2] = [OnceLock::new(), OnceLock::new()];
        let (i, g) = if game == Game::Poe2 { (1, woke_core::Game::Poe2) } else { (0, woke_core::Game::Poe1) };
        Some(D[i].get_or_init(|| Arc::new(GameData::load(&public(), g).unwrap())).clone())
    }
    fn areas(&self) -> Option<Table> { Table::read(&std::fs::read(public().join("data/poe2/areas.json")).unwrap()).ok() }
    fn waystones(&self) -> Option<Arc<WaystoneMods>> { WaystoneMods::read(&std::fs::read(public().join("data/poe2/waystone-mods.json")).unwrap()).ok().map(Arc::new) }
    fn sold(&self, _: &str, _: &PriceBook, _: &dyn Fn(&str, &Value) -> Asked) -> Option<Vec<Sold>> { Some(vec![Sold { at: now_ms() - DAY - 60 * MIN, chaos: Some(900.) }, Sold { at: now_ms() - 5 * MIN, chaos: Some(40.) }]) }
}
#[derive(Default)]
struct Fake { settings: Mutex<Arc<Value>>, all: OnceLock<Weak<Features>>, docs: Mutex<HashMap<String, Value>>, old: Mutex<Vec<Value>>, file: Mutex<Vec<String>>, fault: Mutex<Option<String>>, opened: Mutex<Vec<(String, Value)>> }
impl App for Fake {
    fn settings(&self) -> Arc<Value> { self.settings.lock().unwrap().clone() }
    fn change(&self, f: &mut dyn FnMut(&mut Value)) {
        { let mut s = self.settings.lock().unwrap(); let mut v = (**s).clone(); f(&mut v); *s = Arc::new(v) }
        // As the app does, from another thread.
        let all = self.all.get().unwrap().clone();
        std::thread::spawn(move || if let Some(a) = all.upgrade() { a.settings(&|_| true) });
    }
    fn ask(&self, _: Option<Game>, op: &str, args: &Value) -> Asked {
        if self.fault.lock().unwrap().as_deref() == Some(op) { return Err("held by another program".into()) }
        let (mut docs, mut old) = (self.docs.lock().unwrap(), self.old.lock().unwrap());
        let at = format!("{}/{}", args["collection"].as_str().unwrap_or("deaths"), args["key"].as_str().unwrap_or(""));
        Ok(match op {
            "doc-get-strict" | "doc-get" => docs.get(&at).unwrap_or(&Value::Null).to_string(),
            "doc-put" => { docs.insert(at, args["value"].clone()); "true".into() }
            "doc-list" => { let c = format!("{}/", args["collection"].as_str().unwrap()); json!(docs.iter().filter(|(k, _)| k.starts_with(&c)).map(|d| d.1).collect::<Vec<_>>()).to_string() }
            "death-recap-read" => docs.get(&at).cloned().unwrap_or(json!({ "deaths": [], "runs": [] })).to_string(),
            "death-recap-write" => { docs.insert(at, json!({ "deaths": args["deaths"], "runs": args["runs"] })); "true".into() }
            "area-mods-read" => json!({ "lines": [] }).to_string(),
            "sessions-list" => json!(*old).to_string(),
            "deck-sessions-list" => json!(decks()).to_string(),
            "deck-sessions-save" | "deck-sessions-delete" => "true".into(),
            "sessions-save" => { let s = &args["session"]; old.retain(|o| o["id"] != s["id"]); old.push(s.clone()); "true".into() }
            "sessions-delete" => { old.retain(|o| o["id"] != args["id"]); "true".into() }
            "sessions-export" => json!(format!("C:\\x\\sessions-{}.csv", args["rows"].as_array().unwrap().len())).to_string(),
            _ => return Err(format!("nobody asked for {op}")),
        })
    }
    fn read_back(&self, _: &str, since: Option<i64>, from: u64, to: u64) -> Vec<(String, Option<i64>)> {
        self.file.lock().unwrap()[from as usize..to as usize].iter().map(|l| (l.clone(), line_time(l))).filter(|l| since.is_none_or(|s| l.1.is_some_and(|t| t >= s))).collect()
    }
    fn chat(&self, _: &str) -> u32 { 0 }
    fn search_stash(&self, _: &str) {}
    fn sound(&self, _: Sound) {}
    fn open(&self, kind: &str, to: Value) { self.opened.lock().unwrap().push((kind.into(), to)) }
    fn link(&self, _: &str) {}
    fn alert(&self, _: &str, _: &str) {}
    fn tell_page(&self, _: &str, _: Value) {}
    fn log(&self, line: &str) { panic!("log: {line}") }
}

/// poe.ninja's rows of a real day, from the tests' own files.
fn book(poe2: bool) -> Arc<PriceBook> {
    let read = |p: &str| serde_json::from_slice::<Value>(&std::fs::read(repo().join("testing/fixtures").join(p)).unwrap()).unwrap();
    let mut by_kind: BTreeMap<String, Vec<String>> = BTreeMap::new();
    // Written by hand: the reader looks for its words in this order.
    let mut row = |kind: &str, name: &str, variant: &str, chaos: f64, gaps: usize| {
        let variant = if variant.is_empty() { String::new() } else { format!("\"variant\":{},", json!(variant)) };
        let graph: Vec<Value> = (0..7).map(|i| if i < gaps { Value::Null } else { json!(0) }).collect();
        by_kind.entry(kind.into()).or_default().push(format!("{{\"name\":{},{variant}\"chaos\":{chaos},\"graph\":{}}}", json!(name), json!(graph)));
    };
    if poe2 {
        for (k, v) in read("price-readers/poe2.json").as_object().unwrap() {
            let (ns, name) = k.split_once(' ').unwrap();
            let Some(chaos) = v.as_f64().or(v["tip"].as_f64()) else { continue };
            row(match ns { "UNIQUE" => "UniqueArmours", "GEM" => "LineageSupportGems", _ => "Currency" }, name, "", chaos, 0);
        }
    } else {
        for i in read("drops/poe1-prices.json")["items"].as_array().unwrap() {
            row(i[0].as_str().unwrap(), i[1].as_str().unwrap(), i[2].as_str().unwrap(), i[3].as_f64().unwrap(), i[4].as_u64().unwrap() as usize)
        }
    }
    assert_eq!(namespace_for_type("UniqueArmours"), "UNIQUE");
    let all: Vec<String> = by_kind.iter().map(|(k, l)| format!("{{\"type\":\"{k}\",\"lines\":[{}]}}", l.join(","))).collect();
    Arc::new(PriceBook::read(format!("{{\"live\":true,\"overviews\":[{}]}}", all.join(",")), "Mirage", poe2, now_ms() as f64).unwrap())
}

/// The price unit, as the app keeps it.
struct Unit { app: Arc<Fake>, poe2: bool }
impl woke_ui::parts::price::Units for Unit {
    fn now(&self) -> &'static str { woke_choices::unit(&self.app.settings(), self.poe2).coin(self.poe2) }
    fn poe2(&self) -> bool { self.poe2 }
    fn pick(&self, unit: &'static str, _: &mut gpui::App) { self.app.change(&mut |s| { woke_choices::keep_unit(s, self.poe2, woke_net::prices::units::PriceUnit::of_coin(unit)); }) }
}

/// A line of the game's log.
fn at(t: i64, text: &str) -> String {
    let ((y, m, d), (h, min)) = (local_date(t), time_of_day(t));
    format!("{y}/{m:02}/{d:02} {h:02}:{min:02}:{:02} 1 a [INFO Client 1] {text}", t / 1000 % 60)
}
fn area(id: &str, level: u32, seed: i64) -> String { format!("Generating level {level} area \"{id}\" with seed {seed}") }
/// An evening's maps from then on: home in between, a mechanic met, and now and then a death.
fn evening(poe2: bool, from: i64, maps: usize, seed: i64) -> Vec<String> {
    let all: &[(&str, &str)] = if poe2 { &[("MapRiverhold", "Riverhold"), ("MapSump", "Sump"), ("MapBloomingField", "Blooming Field")] } else { &[("MapWorldsStrand", "Strand"), ("MapWorldsDunes", "Dunes"), ("MapWorldsCemetery", "Cemetery")] };
    let (mut out, mut t) = (vec![], from);
    for i in 0..maps {
        let (id, name) = all[i % all.len()];
        out.push(at(t, &area(id, if poe2 { 79 } else { 83 }, seed * 100 + i as i64)));
        out.push(at(t + 1000, &if poe2 { format!("[SCENE] Set Source [{name}]") } else { format!(": You have entered {name}.") }));
        if i % 3 == 0 { out.push(at(t + 20_000, if poe2 { "Alva: We're not alone." } else { "Einhar, Beastmaster: Ha! You are captured, stupid beast." })) }
        if i % 4 == 1 { out.push(at(t + 60_000, "Sister Cassia: Watch out!")); out.push(at(t + 65_000, ": Zed has been slain.")) }
        if i == 2 { out.push(at(t + 90_000, ": Zed (Slayer) is now level 90")) }
        t += 3 * MIN + (i as i64 % 3) * 40_000;
        out.push(at(t, &area("HideoutFelled", 60, 1)));
        t += 50_000;
    }
    out.push(at(t + MIN, ": AFK mode is now OFF."));
    out
}
/// Farming's old ones as its file has them.
fn farming(poe2: bool) -> Vec<Value> {
    let drop = |kind: &str, name: &str, qty: f64, chaos: Value| json!({ "type": kind, "name": name, "variant": "", "qty": qty, "chaos": chaos });
    let unique = if poe2 { ("UniqueArmours", "Morior Invictus") } else { ("UniqueArmours", "Mageblood") };
    let run = |name: &str, i: i64, loot: Vec<Value>| json!({ "name": name, "at": now_ms() - 2 * DAY + i * 5 * MIN, "mapMs": 200_000 + i * 9000, "otherMs": 40_000 + i * 15_000, "loot": loot });
    let league = "Mirage";
    vec![
        json!({ "id": "one", "league": league, "strategy": "Shrines", "startedAt": now_ms() - 2 * DAY, "endedAt": now_ms() - 2 * DAY + 20 * MIN, "durationMs": 20 * MIN, "maps": 3, "costPerMapChaos": 12, "divine": 150, "extraChaos": 0, "loot": [drop("Currency", "Chaos Orb", 20., json!(1))], "kept": "as it was",
            "runs": [run("Strand", 0, vec![drop("Currency", "Exalted Orb", 2., json!(14)), drop(unique.0, unique.1, 1., json!(9000))]), run("Dunes", 1, vec![drop("Currency", "Chaos Orb", 5., json!(1))]), run("Strand", 2, vec![drop("DivinationCard", "The Doctor", 1., Value::Null)])] }),
        json!({ "id": "two", "league": league, "strategy": "", "startedAt": now_ms() - 4 * DAY, "endedAt": now_ms() - 4 * DAY + 60 * MIN, "durationMs": 60 * MIN, "maps": 8, "costPerMapChaos": 30, "divine": 140, "extraChaos": 0, "loot": [], "runs": [] }),
        json!({ "id": "three", "league": "Older", "strategy": "Shrines", "startedAt": now_ms() - 90 * DAY, "endedAt": now_ms() - 90 * DAY + 60 * MIN, "durationMs": 60 * MIN, "maps": 10, "costPerMapChaos": 0, "divine": 120, "extraChaos": 0, "loot": [], "runs": [], "imported": { "costChaos": 100, "lootChaos": 900 } }),
    ]
}
/// A map copied in the game, that its mods can be read of.
fn checked(poe2: bool) -> (String, u32) {
    let mut text = String::new();
    std::io::Read::read_to_string(&mut flate2::read::GzDecoder::new(std::fs::File::open(repo().join("spike/native/goldens/sessions/mods.ndjson.gz")).unwrap()), &mut text).unwrap();
    text.lines().map(|l| serde_json::from_str::<Value>(l).unwrap()).find(|l| l["game"] == if poe2 { "poe2" } else { "poe1" } && l["check"]["tier"].as_i64() >= Some(if poe2 { 1 } else { 16 }))
        .map(|l| (l["text"].as_str().unwrap().to_string(), l["check"]["tier"].as_u64().unwrap() as u32)).unwrap()
}

/// Stacked Deck sessions as their files have them: a lucky one, an unlucky one and one of an older league.
fn decks() -> Vec<Value> {
    let one = |id: &str, league: &str, days: i64, draws: &[(&str, usize, f64)]| {
        let all: Vec<&str> = draws.iter().flat_map(|d| std::iter::repeat_n(d.0, d.1)).collect();
        json!({ "id": id, "league": league, "startedAt": now_ms() - days * DAY, "endedAt": now_ms() - days * DAY + 40 * MIN, "decks": all.len(), "deckChaos": 3, "divine": 180, "cards": draws.iter().map(|d| json!({ "name": d.0, "qty": d.1, "chaos": d.2 })).collect::<Vec<_>>(), "draws": all })
    };
    vec![one("deck-1", "Mirage", 1, &[("The Apothecary", 1, 1800.), ("Rain of Chaos", 40, 0.5), ("The Hoarder", 6, 8.)]), one("deck-2", "Mirage", 3, &[("Rain of Chaos", 90, 0.5), ("Emperor's Luck", 22, 1.)]), one("deck-3", "Older", 80, &[("The Nurse", 1, 300.), ("Rain of Chaos", 20, 0.5)])]
}
struct Off;
impl woke_net::http::Transport for Off { fn send(&self, req: &woke_net::http::Request) -> Result<woke_net::http::Response, String> {
    // PoE 1's saved price list, for the tooltips.
    if !req.path.contains("/dense/overviews") { return Err("off".into()) }
    let body = std::fs::read(repo().join("testing/fixtures/http/poe.ninja/poe1/api/economy/current/dense/overviews.json")).unwrap();
    Ok(woke_net::http::Response { status: 200, body, ..Default::default() })
} }
struct Clock(Instant);
impl woke_net::client::Clock for Clock { fn now(&self) -> f64 { self.0.elapsed().as_secs_f64() * 1000. } fn wall(&self) -> f64 { now_ms() as f64 } fn sleep(&self, ms: f64) { std::thread::sleep(Duration::from_secs_f64(ms / 1000.)) } }

struct Play { r: Run, app: Arc<Fake>, all: Arc<Features>, h: Handle<Sessions>, poe2: bool }
impl Play {
    fn new(out: PathBuf, poe2: bool, lines: Vec<String>, old: Vec<Value>, more: Value) -> Play { Play::on((1280., 900.), out, poe2, lines, old, more) }
    fn on(screen: (f32, f32), out: PathBuf, poe2: bool, lines: Vec<String>, old: Vec<Value>, more: Value) -> Play {
        let app = Arc::new(Fake::default());
        let mut entry = <SessionsWindow as woke_window::Body>::first(poe2);
        for (k, v) in json!({ "wmId": 3, "wmType": KIND, "wmWants": "show", "unit": "div" }).as_object().unwrap().iter().chain(more.as_object().unwrap()) { entry[k] = v.clone() }
        let mods = json!({ "wmId": 4, "wmType": "woke-map-mods", "wmWants": "hide", "wmFlags": [], "activeProfile": 1, "profiles": [{ "id": 1, "name": "My build", "ratings": {} }], "poe2": { "waystone": { "ratings": {} } } });
        *app.settings.lock().unwrap() = Arc::new(json!({ "widgets": [entry, mods], "woke": { "priceUnit": { "poe1": "div", "poe2": "div" } } }));
        let (from, live) = (now_ms(), lines.len() as u64);
        *app.file.lock().unwrap() = lines;
        *app.old.lock().unwrap() = old;
        let g = if poe2 { "-poe2" } else { "" };
        // Of an older version, with no hideout time: a log is read back only as far as was seen.
        if live > 0 {
            let (at, name) = (from - 6 * DAY, if poe2 { "Riverhold" } else { "Strand" });
            let key = format!("{}:9", if poe2 { "MapRiverhold" } else { "MapWorldsStrand" });
            app.docs.lock().unwrap().insert(format!("session-story{g}/nights"), json!([{ "id": at.to_string(), "startedAt": at, "endedAt": at + 10 * MIN, "maps": [{ "name": name, "level": 80, "enteredAt": at, "mapMs": 5 * MIN, "deaths": 0 }], "strip": [{ "ms": 5 * MIN, "map": 0 }, { "ms": 5 * MIN, "map": null }], "mapMs": 5 * MIN, "otherMs": 5 * MIN, "deathsAt": [], "profitChaos": -40, "divine": 150, "best": null }]));
            app.docs.lock().unwrap().insert(format!("session-story{g}/recent-maps"), json!([{ "key": key, "name": name, "areaLevel": 80, "enteredAt": at, "leftAt": at + 5 * MIN, "mapMs": 5 * MIN, "deaths": 0, "npcs": [], "char": "Zed", "className": null, "charLevel": null, "levelsGained": 0 }]));
        }
        // Net worth read the stash after yesterday's maps.
        let read = from - DAY - 50 * MIN;
        app.docs.lock().unwrap().insert(format!("net-worth{g}/Mirage-gains"), json!([{ "at": read, "since": read - 40 * MIN, "netChaos": 700, "netDivine": 4.2, "added": 800, "removed": 100 }]));
        app.docs.lock().unwrap().insert(format!("net-worth{g}/Mirage-ledger"), json!({ "diffs": [{ "at": read, "added": [{ "name": if poe2 { "Morior Invictus" } else { "Mageblood" }, "count": 1, "chaos": 650 }] }] }));
        let all = Arc::new(Features::new(app.clone(), Played::new(if poe2 { Game::Poe2 } else { Game::Poe1 }, "Mirage")));
        app.all.set(Arc::downgrade(&all)).unwrap();
        let h = all.add(|| Sessions::new(Arc::new(Files)));
        let decks = all.add(woke_market::deck_tool::Decks::default);
        all.settings(&|_| true);
        all.prices(book(poe2));
        all.log_opened(Opened { path: "a".into(), poe2, id: 1, at: live });
        let mine = h.clone();
        woke_ui::parts::price::set_units(Some(std::rc::Rc::new(Unit { app: app.clone(), poe2 })));
        let mut r = Run::new(out, if poe2 { "poe2" } else { "poe1" }, poe2, screen, vec![entry], move |a| a.add(move |at, w, cx| SessionsWindow::new(h.clone(), decks.clone(), at, w, cx)));
        let client = woke_net::Client::with(woke_net::client::ClientOptions { poe2, ..Default::default() }, Box::new(Off), Box::new(Clock(Instant::now())));
        let prices = Arc::new(woke_net::prices::store::Prices::new(&client, std::env::temp_dir().join("woke-sessions-window"), public().join("data"), || {}));
        if !poe2 {
            prices.play(&woke_settings::played::Played::new(woke_settings::Game::Poe1, "Mirage"));
            while prices.book().is_empty() { std::thread::sleep(Duration::from_millis(10)) }
        }
        r.with(|_, _, cx| cx.set_global(woke_panel::ties::Ties { market: Some(woke_panel::Market { client, prices }), ..Default::default() }));
        r.open(0, None);
        Play { r, app, all, h: mine, poe2 }
    }
    fn until(&mut self, what: &str, f: impl Fn(&State, &Fake) -> bool) {
        let end = Instant::now() + Duration::from_secs(8);
        while !self.h.state().is_some_and(|s| f(&s, &self.app)) { self.r.settle(); assert!(Instant::now() < end, "{}: {what}: {}", self.r.tag, self.h.state().map_or("nothing".into(), |s| format!("{} sessions, live {}, {} maps, all {:?}, old {:?}, errors {:?}", s.nights.len(), s.live.is_some(), s.maps.len(), s.all.as_ref().map(|a| a.len()), s.desk.farming.as_ref().map(|f| f.len()), [&s.nights_error, &s.maps_error, &s.deaths_error, &s.desk.farming_error]))) }
        self.r.settle();
    }
    /// The old session as its file has it now.
    fn kept(&mut self, what: &str, id: &'static str, f: impl Fn(&Value) -> bool) { self.until(what, |_, a| a.old.lock().unwrap().iter().find(|s| s["id"] == id).is_some_and(&f)) }
    fn write(&mut self, text: &str) { for c in text.chars() { self.r.key(Box::leak(c.to_string().into_boxed_str())) } }
}

pub fn main() {
    let out = PathBuf::from(std::env::args().nth(1).expect("sessions_window <out folder>"));
    let icons = repo().join("testing/fixtures/icons");
    woke_ui::art::set_fetch(move |url| std::fs::read(icons.join(url.split_once("poecdn.com/")?.1)).ok());
    woke_panel::item_tip::set_data_root(public());
    for poe2 in [false, true] {
        let data = Files.data(if poe2 { Game::Poe2 } else { Game::Poe1 }).unwrap();
        woke_ui::parts::item::set(Some(std::rc::Rc::new(woke_panel::Names { data, league: "Mirage".into() })));
        // New: nothing yet, and no old tabs.
        let mut p = Play::new(out.clone(), poe2, vec![], vec![], json!({}));
        p.until("read", |s, _| s.all.is_some() && s.desk.farming.is_some());
        assert!(p.r.find("tab-Maps").is_none());
        p.r.shot("empty");
        p.r.click("tab-Play sessions");
        p.r.shot("empty-sessions");
        std::mem::forget(p);
        let mut lines = vec![];
        for d in (1..=4).rev() { lines.extend(evening(poe2, now_ms() - d * DAY - 90 * MIN, 5 + d as usize, d)) }
        let mut p = Play::new(out.clone(), poe2, lines, farming(poe2), json!({}));
        steps(&mut p);
        icon(&mut p);
        std::mem::forget(p);
        let mut p = Play::on((1920., 1080.), out.clone(), poe2, vec![], vec![], json!({}));
        after(&mut p);
        println!("{}: all steps", p.r.tag);
        std::mem::forget(p);
    }
    std::process::exit(0);
}

fn steps(p: &mut Play) {
    p.r.shot("begin");
    p.until("the week", |s, _| s.nights.len() == 5 && s.desk.farming.is_some() && s.all.is_some());
    p.r.shot("history");
    // A map now, checked before it was opened, and a death in it.
    let (text, tier) = checked(p.poe2);
    p.all.told(topics::ITEM, &json!({ "text": text }));
    let (id, name, level) = if p.poe2 { ("MapRiverhold", "[SCENE] Set Source [Riverhold]", 64 + tier) } else { ("MapWorldsStrand", ": You have entered Strand.", 84) };
    let now = now_ms();
    p.all.log_lines("a", &evening(p.poe2, now - 21 * MIN, 4, 9), |l| line_time(l), 5);
    p.all.log_lines("a", &[at(now, &area(id, level, 7)), at(now, name), at(now, "Sister Cassia: Watch out!"), at(now, ": Zed has been slain."), at(now, &area("HideoutFelled", 60, 1)), at(now, &area(if p.poe2 { "MapSump" } else { "MapWorldsDunes" }, level, 8))], |l| line_time(l), 6);
    p.until("tonight", |s, _| s.live.as_ref().is_some_and(|n| n.maps.len() == 6) && s.deaths.deaths.len() >= 6);
    p.r.at("This session");
    p.r.shot("tonight");
    // The map in the strip: its row, unfolded.
    let map = format!("map-{}", p.h.state().unwrap().live.as_ref().unwrap().maps[4].entered_at);
    let strip = p.r.at("night-strip");
    let first = p.h.state().unwrap().live.as_ref().unwrap().maps[0].entered_at;
    p.r.left(point(strip.left() + px(12.), strip.center().y));
    p.r.wait(&format!("map-{first}"));
    p.r.shot("from-strip");
    p.r.click(&map);
    p.until("its mods", |s, _| s.desk.mods.as_ref().is_some_and(|m| !m.rated.is_empty() && m.can_rate));
    p.r.shot("fate");
    // A rating by a click, then from its menu.
    p.r.click("rate-0");
    p.until("rated", |s, _| s.desk.mods.as_ref().unwrap().rated.iter().any(|r| r.rating != woke_price::maps::settings::Rating::Ok));
    p.r.shot("rated");
    p.r.right("rate-0");
    p.r.shot("rate-menu");
    p.r.click("Not rated");
    p.until("not rated", |s, _| s.desk.mods.as_ref().unwrap().rated.iter().all(|r| r.rating == woke_price::maps::settings::Rating::Ok));
    let m = p.r.at("mod-0");
    p.r.hover(m.center());
    p.r.later(Duration::from_millis(900));
    p.r.shot("mod-tip");
    // Its row again shuts it.
    p.r.click(&map);
    p.r.gone("fate");
    let row = p.r.at(&map);
    p.r.hover(point(row.left() + px(100.), row.center().y));
    p.r.later(Duration::from_millis(900));
    p.r.shot("map-tip");
    p.r.click("history-filter");
    p.r.shot("filter");
    let met = if p.poe2 { "Alva" } else { "Einhar" };
    let all = p.h.state().unwrap().all.as_ref().unwrap().iter().filter(|m| m.npcs.iter().any(|n| n == met)).count();
    p.r.click(&format!("{met} ({all})"));
    p.r.at(&format!("Only {met}"));
    p.r.shot("filtered");
    p.r.click("history-filter");
    p.r.click("All maps");
    p.r.click("7 days");
    p.until("the range", |_, a| a.settings()["widgets"][0]["range"] == "7d" || a.settings()["widgets"][0]["poe2"]["range"] == "7d");
    p.r.key("shift-right");
    p.until("the range by key", |s, _| s.desk.range == woke_sessions::totals::Range::League);

    // Play sessions: one of before on top, and a map of it.
    p.r.click("tab-Play sessions");
    p.r.shot("sessions");
    p.r.click("row-2");
    p.r.settle();
    let title = { let s = p.h.state().unwrap(); format!("Session of {}", say(s.nights[1].started_at)) };
    p.r.at(&title);
    p.r.shot("session-picked");
    p.r.key("up");
    p.r.key("enter");
    p.r.settle();

    // The Stacked decks tool's, PoE 1 only: by the window's range, and one opened.
    assert_eq!(p.r.find("tab-Stacked decks").is_none(), p.poe2);
    if !p.poe2 {
        p.r.click("tab-Stacked decks");
        p.r.wait("best");
        assert_eq!(p.r.all("best").len(), 2, "this league's");
        p.r.shot("decks");
        let (range, all) = (p.r.at("range"), p.r.all("All"));
        p.r.left(all.iter().map(|b| b.center()).find(|c| range.contains(c)).unwrap());
        p.until("all of them", |s, _| s.desk.range == woke_sessions::totals::Range::All);
        let end = Instant::now() + Duration::from_secs(5);
        while p.r.all("best").len() != 3 { p.r.settle(); assert!(Instant::now() < end, "the older league's too") }
        p.r.key("shift-left");
        p.until("the league again", |s, _| s.desk.range == woke_sessions::totals::Range::League);
        p.r.key("down");
        p.r.key("enter");
        p.r.wait("back");
        p.r.shot("decks-open");
        assert!(p.r.back(3), "Escape goes back to the list");
        p.r.wait("best");
        p.r.key("down");
        p.r.key("delete");
        p.r.wait("note-undo");
        assert_eq!(p.r.all("best").len(), 1);
        p.r.click("note-undo");
        let end = Instant::now() + Duration::from_secs(5);
        while p.r.all("best").len() != 2 { p.r.settle(); assert!(Instant::now() < end, "back") }
    }

    // Farming's.
    p.r.click("tab-Sessions");
    p.r.at("Shrines");
    p.r.shot("old");
    // Per hour has an All too.
    let (range, all) = (p.r.at("range"), p.r.all("All"));
    p.r.left(all.iter().map(|b| b.center()).find(|c| range.contains(c)).unwrap());
    p.until("all", |s, _| s.desk.range == woke_sessions::totals::Range::All);
    p.r.shot("old-all");
    p.r.right("row-0");
    p.r.click("Only \"Shrines\"");
    p.r.at("only");
    assert!(p.r.find("row-2").is_none(), "two of that strategy");
    p.r.shot("old-only");
    p.r.click("export");
    p.until("the file", |s, _| s.desk.exported.starts_with("Saved sessions-"));
    let said = p.h.state().unwrap().desk.exported.clone();
    p.r.at(&said);
    p.r.click("only");
    p.r.gone("only");
    p.r.key("down");
    p.r.key("delete");
    p.until("removed", |_, a| a.old.lock().unwrap().len() == 2);
    p.r.click("note-undo");
    p.until("back", |_, a| a.old.lock().unwrap().len() == 3);
    p.r.click("row-0");
    p.r.at("run-0");
    p.r.shot("open");
    let unique = p.r.at("loot-0-1");
    p.r.hover(unique.center());
    p.r.later(Duration::from_millis(900));
    p.r.shot("loot-tip");
    // Your price, dropped with Escape, then kept.
    p.r.right("loot-0-1");
    p.r.shot("loot-menu");
    p.r.click("Set my price\u{2026}");
    p.r.at("my-price");
    p.write("7");
    assert!(p.r.back(3) && p.r.find("my-price").is_none());
    p.r.right("loot-0-1");
    p.r.click("Set my price\u{2026}");
    p.write("2");
    p.r.shot("typing");
    p.r.key("enter");
    p.kept("my price", "one", |s| s["runs"][0]["loot"][1]["read"] == 9000 && s["runs"][0]["loot"][1]["chaos"] != 9000 && s["kept"] == "as it was");
    p.r.shot("my-price");
    p.r.right("loot-0-1");
    p.r.click("Back to poe.ninja's price");
    p.kept("poe.ninja's", "one", |s| s["runs"][0]["loot"][1]["chaos"] == 9000);
    p.r.right("loot-0-1");
    p.r.click("Leave out");
    p.kept("left out", "one", |s| s["runs"][0]["loot"][1]["out"] == true);
    p.r.shot("left-out");
    // To another map, then its Undo finds it there.
    p.r.click("loot-0-1");
    p.r.shot("moving");
    p.r.click("here-1");
    p.kept("moved", "one", |s| s["runs"][0]["loot"].as_array().unwrap().len() == 1 && s["runs"][1]["loot"].as_array().unwrap().len() == 2);
    p.r.click("note-undo");
    p.kept("counts again", "one", |s| s["runs"][1]["loot"].as_array().unwrap().iter().all(|l| l["out"] != true));
    let r = p.r.at("run-1");
    p.r.hover(r.center());
    p.r.click("leave-1");
    p.kept("a map out", "one", |s| s["runs"][1]["excluded"] == true);
    p.r.shot("map-out");
    p.r.click("note-undo");
    p.kept("a map back", "one", |s| s["runs"][1]["excluded"] != true);
    let b = p.r.at("adder").center();
    p.r.left(b);
    p.write("Ritual");
    p.r.shot("renaming");
    p.r.key("enter");
    p.kept("renamed", "one", |s| s["strategy"] == "Ritual");
    p.r.click("note-undo");
    p.kept("its name again", "one", |s| s["strategy"] == "Shrines");
    assert!(p.r.back(3) && p.r.find("run-0").is_none(), "Escape leaves the open one");
    p.r.click("tab-Maps");
    p.r.at("Strand");
    p.r.shot("maps");

    // A file that can't be read, and Try again.
    *p.app.fault.lock().unwrap() = Some("sessions-save".into());
    p.r.click("tab-Sessions");
    p.r.click("row-0");
    p.r.right("run-0");
    p.r.click("Leave out");
    p.r.wait("again-Farming sessions");
    p.r.shot("fault");
    *p.app.fault.lock().unwrap() = None;
    p.r.click("again-Farming sessions");
    p.r.gone("again-Farming sessions");
    p.kept("what couldn't be saved", "one", |s| s["runs"][0]["excluded"] == true);
    // From the card or a search: that map.
    let last = p.h.state().unwrap().nights[0].maps[1].entered_at;
    p.r.open(0, Some(json!({ "tab": format!("map:{last}") })));
    p.r.settle();
    p.r.shot("went-to");
    p.r.wait(&format!("map-{last}"));
    p.r.wait("fate");
    p.r.shot("went-to");
}
fn say(t: i64) -> String {
    let (y, m, d) = local_date(t);
    let day = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"][woke_base::time::days_from_civil(y, m, d).rem_euclid(7) as usize];
    format!("{day} {d} {}", ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"][(m - 1) as usize])
}

/// The game behind the icons: a real picture of it where there is one (PoE 1).
/// `opened`: a window you opened since, and how often it was clicked.
struct Behind { game: Option<Arc<gpui::RenderImage>>, dock: gpui::Entity<Dock>, opened: std::rc::Rc<std::cell::Cell<Option<usize>>> }
impl gpui::Render for Behind {
    fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        use gpui::prelude::*;
        let opened = self.opened.clone();
        gpui::div().absolute().inset_0().bg(gpui::rgb(0x20242a)).children(self.game.clone().map(|g| gpui::img(g).absolute().top_0().left_0().size_full())).child(self.dock.clone())
            .children(opened.get().map(|n| gpui::div().id("opened").occlude().absolute().left(px(1200.)).top(px(80.)).size(px(520.)).bg(gpui::rgb(0x40302a)).on_click(move |_, _, _| opened.set(Some(n + 1)))))
    }
}
/// The bar while you're in a map, and its summary as you come out of it: drawn, clear of what you play by, put elsewhere and dismissed.
fn after(p: &mut Play) {
    use gpui::AppContext as _;
    let (id, name, other) = if p.poe2 { ("MapRiverhold", "Riverhold", ("MapSump", "Sump")) } else { ("MapWorldsStrand", "Strand", ("MapWorldsDunes", "Dunes")) };
    let level = if p.poe2 { 79 } else { 83 };
    let entered = |n: &str| if p.poe2 { format!("[SCENE] Set Source [{n}]") } else { format!(": You have entered {n}.") };
    // The last of them goes on for three minutes now.
    let from = now_ms() / 1000 * 1000 - 1640 * 1000;
    let (mut lines, mut t) = (vec![], from);
    for (i, secs) in [231, 198, 305, 187, 244].into_iter().enumerate() {
        let (id, name) = if i == 4 { other } else { (id, name) };
        lines.extend([at(t, &area(id, level, 40 + i as i64)), at(t + 1000, &entered(name)), at(t + secs * 1000, &area("HideoutFelled", 60, 1))]);
        t += secs * 1000 + 60_000;
    }
    let more = if p.poe2 { vec!["Alva: We're not alone."] } else { vec!["Einhar, Beastmaster: Ha! You are captured, stupid beast.", "Sister Cassia: Watch out!"] };
    lines.extend([at(t, &area(id, level, 60)), at(t + 1000, &entered(name))]);
    lines.extend(more.iter().map(|m| at(t + 20_000, m)));
    lines.extend([at(t + 60_000, ": Zed (Slayer) is now level 90"), at(t + 90_000, ": Zed has been slain.")]);
    p.all.log_lines("a", &lines, |l| line_time(l), 5);
    p.until("in the map", |s, _| s.maps.len() == 5 && s.after.is_none());

    let h = p.h.clone();
    let game = (!p.poe2).then(|| {
        let mut g = image::open(repo().join("testing/fixtures/screens/frames/hideout.jpg")).unwrap().into_rgba8();
        for p in g.chunks_exact_mut(4) { p.swap(0, 2) }
        Arc::new(gpui::RenderImage::new(vec![image::Frame::new(g)]))
    });
    let set = Settings::new(if p.poe2 { Game::Poe2 } else { Game::Poe1 }, json!({ "widgets": [{ "wmId": 3, "wmType": KIND }] }));
    let opened = std::rc::Rc::new(std::cell::Cell::new(None));
    let d = p.r.with(|s, _, cx| {
        s.order.clear();
        let d = cx.new(|cx| { let mut d = Dock::new(std::rc::Rc::new(std::cell::RefCell::new(set)), 0., cx); d.add(&h, |h, _| Some(Box::new(SessionsIcon::new(h))), cx); d.state(true, false, false, cx); d });
        s.over = Some(cx.new(|_| Behind { game, dock: d.clone(), opened: opened.clone() }).into());
        d
    });
    p.r.settle();
    assert!(p.r.find("summary").is_none());
    let look = |p: &mut Play| { p.r.with(|_, _, cx| d.update(cx, |d, cx| d.with(cx, |c| c.tick(now_ms() as f64)))); p.r.settle(); p.r.names().into_iter().find(|n| n.starts_with("tool-bar")) };
    let set = |p: &mut Play, k: &str, v: Value| p.app.change(&mut |s| s["widgets"][0][k] = v.clone());
    let bar = look(p).expect("no bar in a map");
    // The words of it that can be asked for: the map and the session's maps are on it, and the time counts.
    let time = |p: &mut Play| { look(p); p.r.names().into_iter().find(|n| n.len() == 4 && n.as_bytes()[1] == b':').expect("no time on the bar") };
    let first = time(p);
    assert!(p.r.find(name).is_some() && p.r.find("6 maps").is_some(), "{:?}", p.r.names());
    std::thread::sleep(Duration::from_millis(1100));
    assert!(time(p) > first, "{first}: it stands still");
    let b = p.r.at(&bar);
    assert!((f32::from(b.center().x) - 960.).abs() < 1. && b.bottom() < px(100.), "{b:?}");
    p.r.shot("bar");
    set(p, "glanceFields", json!(["map", "time", "deaths", "mechanics", "maps", "profit", "perHour", "total", "avg", "last"]));
    p.until("all on it", |s, _| s.desk.glance.has(woke_sessions::glance::Field::Deaths));
    look(p);
    p.r.shot("bar-all");
    // Net worth's strategy run stands there instead of the session.
    let c = format!("net-worth{}", if p.poe2 { "-poe2" } else { "" });
    p.app.docs.lock().unwrap().insert(format!("{c}/Mirage-run-glance"), json!({ "league": "Mirage", "maps": 4, "profitChaos": 1260, "divine": 180, "startAt": from, "at": t - 1000, "timeTo": t - 1000, "time": { "map": 1_165_000, "play": 0, "hub": 300_000, "off": 0 } }));
    p.all.told(topics::DOC, &json!({ "collection": c, "key": "Mirage-run-glance" }));
    p.until("a run", |s, _| s.desk.run.is_some());
    look(p);
    p.r.shot("bar-run");
    // With the overlay open it's put elsewhere, and its cog opens its settings.
    let state = |p: &mut Play, active: bool| { p.r.with(|_, _, cx| d.update(cx, |d, cx| d.state(true, active, false, cx))); p.r.settle() };
    state(p, true);
    let b = p.r.at(&bar);
    p.r.hover(b.center());
    p.r.shot("bar-open");
    p.r.drag(b.center(), b.center() + point(px(-300.), px(60.)));
    p.until("the bar moved", |s, _| s.desk.glance.at.is_some());
    let now = p.r.at(&bar);
    assert!((f32::from(now.center().x) - 660.).abs() < 2. && (f32::from(now.top() - b.top()) - 60.).abs() < 2., "{b:?} {now:?}");
    state(p, false);
    set(p, "glance", json!(false));
    p.until("turned off", |s, _| !s.desk.glance.on);
    assert!(look(p).is_none(), "{}: a bar that is off", p.r.tag);
    p.all.log_lines("a", &[at(t + 172_000, &area("HideoutFelled", 60, 1))], |l| line_time(l), 1);
    p.until("left", |s, _| s.after.is_some());
    let a = p.h.state().unwrap().after.clone().unwrap();
    assert_eq!((a.runs.len(), a.run.map_ms, a.run.deaths, a.run.levels_gained, a.last.as_ref().unwrap().0.as_str()), (5, 172_000, 1, 1, other.1));
    let b = p.r.wait("summary");
    p.r.shot("after");
    // In the middle, and nowhere near what is at the foot of the screen or at its edges.
    assert!((f32::from(b.center().x) - 960.).abs() < 1. && b.top() > px(200.) && b.bottom() < px(1080. * 0.72) && b.size.width == px(400.), "{b:?}");
    let on = |p: &mut Play, over: bool| { let d = d.clone(); p.r.with(|_, _, cx| d.update(cx, |d, cx| d.mouse_over(&over.then_some(Spot::Pop.number()).into_iter().collect::<Vec<_>>(), cx))); p.r.settle() };
    // The mouse came a while after it, and rests: a bar says which run it was.
    std::thread::sleep(Duration::from_millis(450));
    on(p, true);
    std::thread::sleep(Duration::from_millis(300));
    p.r.with(|_, _, cx| d.update(cx, |d, cx| d.with(cx, |c| { let now = c.world.now; c.tick(now) })));
    for i in [1, 2] { let b = p.r.at(&format!("after-bar-{i}")).center(); p.r.hover(b); p.r.settle() }
    p.r.shot("after-bar");
    // Dragged, it stays up and stands there from then on.
    let (b, grip) = (p.r.at("summary"), p.r.at("summary-title").center());
    p.r.drag(grip, grip + point(px(500.), px(-200.)));
    p.until("the summary moved", |s, a| s.desk.after_at.is_some() && a.settings()["widgets"][0]["chipPos"]["x"].is_number());
    let now = p.r.at("summary");
    assert!((f32::from(now.left() - b.left()) - 500.).abs() < 2. && (f32::from(now.top() - b.top()) + 200.).abs() < 2., "{b:?} {now:?}");
    p.r.shot("after-moved");
    // Its corner makes it bigger, from the middle, and it stays so.
    let (b, grip) = (now, p.r.at("summary-grip").center());
    p.r.drag(grip, grip + point(px(60.), px(80.)));
    p.until("the size kept", |s, a| s.desk.after_size.is_some() && a.settings()["widgets"][0]["chipSize"]["h"].is_number());
    let now = p.r.at("summary");
    assert!((f32::from(now.size.width - b.size.width) - 120.).abs() < 2. && (f32::from(now.size.height - b.size.height) - 80.).abs() < 2. && (now.center().x - b.center().x).abs() < px(2.), "{b:?} {now:?}");
    p.r.shot("after-big");
    // Sideways only, its height stays; back up to what is in it, that is its height.
    let grip = p.r.at("summary-grip").center();
    p.r.drag(grip, grip + point(px(-60.), px(4.)));
    p.until("narrower", |s, _| s.desk.after_size.is_some_and(|z| (z.wide - f32::from(b.size.width)).abs() < 2.));
    assert!((p.r.at("summary").size.height - now.size.height).abs() < px(2.));
    let grip = p.r.at("summary-grip").center();
    p.r.drag(grip, grip + point(px(0.), px(-150.)));
    p.until("lower", |s, _| s.desk.after_size.is_some_and(|z| z.tall.is_some_and(|t| t < 200.)));
    assert!((p.r.at("summary").size.height - b.size.height).abs() < px(2.));
    // Its cog says what can be done with it. Turned off there, Undo brings it back.
    let shown = |s: &Value| s["widgets"][0]["afterMap"] != false;
    p.r.click("summary-cog");
    p.r.wait("pop-off");
    p.r.shot("after-cog");
    p.r.click("pop-off");
    p.until("turned off", |s, a| !s.desk.after && !shown(&a.settings()));
    p.r.gone("summary");
    p.r.shot("after-off");
    p.r.click("button undo");
    p.until("on again", |s, a| s.desk.after && shown(&a.settings()));
    // Its settings.
    let said: std::rc::Rc<std::cell::RefCell<Vec<String>>> = Default::default();
    let hear = said.clone();
    p.r.with(|_, _, cx| cx.subscribe(&d, move |_, _, e: &woke_dock::play::PlayEvent, _| if let woke_dock::play::PlayEvent::Settings(to) = e { hear.borrow_mut().push(to.clone()) }).detach());
    let again = |p: &mut Play| { on(p, false); p.r.with(|_, _, cx| d.update(cx, |d, cx| d.with(cx, |c| { c.world.pop("session-analytics", 60_000.); c.act("session-analytics", "bar-left", "") }))); p.r.wait("summary"); state(p, true) };
    again(p);
    assert!(p.r.find("pop-off").is_none());
    p.r.click("summary-cog");
    p.r.wait("pop-settings");
    p.r.click("pop-settings");
    p.r.gone("summary");
    assert_eq!(*said.borrow(), [KIND]);
    state(p, false);
    again(p);
    // What you open while it is up lies over it, and has the clicks there.
    opened.set(Some(0));
    p.r.with(|_, _, cx| cx.refresh_windows());
    p.r.settle();
    p.r.shot("after-opened");
    p.r.click("summary");
    assert_eq!(opened.get(), Some(1));
    p.r.wait("summary");
    opened.set(None);
    p.r.with(|_, _, cx| cx.refresh_windows());
    p.r.settle();
    // A click takes it away and opens nothing.
    p.r.click("summary");
    p.r.gone("summary");
    assert!(p.app.opened.lock().unwrap().is_empty());
}

/// Over the game: the icon while a session goes on, and its card.
fn icon(p: &mut Play) {
    let h = p.h.clone();
    let mut set = Settings::new(if p.poe2 { Game::Poe2 } else { Game::Poe1 }, json!({ "widgets": [{ "wmId": 3, "wmType": KIND }] }));
    let id = set.book().modules.iter().find(|m| m.widgets.iter().any(|w| w == KIND)).unwrap().id.clone();
    set.set_module(&id, true);
    let d = p.r.with(|s, _, cx| {
        use gpui::AppContext as _;
        let d = cx.new(|cx| { let mut d = Dock::new(std::rc::Rc::new(std::cell::RefCell::new(set)), 0., cx); d.add(&h, |h, _| Some(Box::new(SessionsIcon::new(h))), cx); d.state(true, false, false, cx); d });
        s.over = Some(d.clone().into());
        d
    });
    p.r.settle();
    let look = p.r.with(|_, _, cx| d.read(cx).core().look("session-analytics").map(|l| l.show));
    assert_eq!(look, Some(true), "{}: no icon while a session goes on", p.r.tag);
    let on = |p: &mut Play, s: Spot| { let (d, n) = (d.clone(), s.number()); p.r.with(|_, _, cx| d.update(cx, |d, cx| d.mouse_over(&[n], cx))); p.r.settle() };
    on(p, Spot::Icon("session-analytics"));
    p.r.settle();
    on(p, Spot::Card("session-analytics"));
    p.r.shot("card");
    let act = |p: &mut Play, act: &'static str| { let d = d.clone(); p.r.with(|_, _, cx| d.update(cx, |d, cx| d.with(cx, |c| c.act("session-analytics", act, "")))) };
    act(p, "activate");
    act(p, "nights");
    p.until("its window", |_, a| *a.opened.lock().unwrap() == [(KIND.to_string(), json!({ "tab": "history" })), (KIND.to_string(), json!({ "tab": "nights" }))]);
}
}
