//! What Sessions answers in the Ctrl + Space search, against today's
//! (goldens/search, with the session and maps of renderer/test/helpers/palette.ts).
#[path = "../../../search/tests/common/mod.rs"]
mod answers;
use answers::App;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use woke_core::GameData;
use woke_feature::{App as Host, Asked, Features, Handle, Played, Sound};
use woke_net::prices::book::PriceBook;
use woke_play::areas::Table;
use woke_price::maps::poe2::WaystoneMods;
use woke_search_rows::{Card, Cx};
use woke_sessions::feature::{Do, KIND, Outside, Sessions, State};
use woke_sessions::offers;
use woke_sessions::sales::Sold;
use woke_settings::Game;

const HOUR: i64 = 3_600_000;
struct Rest(Vec<Sold>);
impl Outside for Rest {
    fn data(&self, _: Game) -> Option<Arc<GameData>> { None }
    fn areas(&self) -> Option<Table> { Table::read(&std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../renderer/public/data/poe2/areas.json")).unwrap()).ok() }
    fn waystones(&self) -> Option<Arc<WaystoneMods>> { None }
    fn sold(&self, _: &str, _: &PriceBook, _: &dyn Fn(&str, &Value) -> Asked) -> Option<Vec<Sold>> { Some(self.0.clone()) }
}
#[derive(Default)]
struct Files(Mutex<HashMap<String, Value>>);
impl Host for Files {
    fn settings(&self) -> Arc<Value> { Arc::default() }
    fn change(&self, _: &mut dyn FnMut(&mut Value)) {}
    fn ask(&self, _: Option<Game>, op: &str, args: &Value) -> Asked {
        let files = self.0.lock().unwrap();
        let at = |k: &str| args[k].as_str().unwrap_or("").to_string();
        Ok(match op {
            "doc-get" | "doc-get-strict" => files.get(&format!("{}/{}", at("collection"), at("key"))).unwrap_or(&Value::Null).to_string(),
            "doc-list" => { let c = format!("{}/", at("collection")); json!(files.iter().filter(|f| f.0.starts_with(&c)).map(|f| f.1).collect::<Vec<_>>()).to_string() }
            "death-recap-read" => files.get("deaths").cloned().unwrap_or(json!({ "deaths": [], "runs": [] })).to_string(),
            _ => "[]".into(),
        })
    }
    fn read_back(&self, _: &str, _: Option<i64>, _: u64, _: u64) -> Vec<(String, Option<i64>)> { vec![] }
    fn chat(&self, _: &str) -> u32 { 0 }
    fn search_stash(&self, _: &str) {}
    fn sound(&self, _: Sound) {}
    fn open(&self, _: &str, _: Value) {}
    fn link(&self, _: &str) {}
    fn alert(&self, _: &str, _: &str) {}
    fn tell_page(&self, _: &str, _: Value) {}
    fn log(&self, line: &str) { panic!("{line}") }
}
fn ready(files: HashMap<String, Value>, sold: Vec<Sold>, poe2: bool, is: impl Fn(&State) -> bool) -> (Features, Handle<Sessions>) {
    let all = Features::new(Arc::new(Files(Mutex::new(files))), Played::new(if poe2 { Game::Poe2 } else { Game::Poe1 }, "Mirage"));
    let h = all.add(move || Sessions::new(Arc::new(Rest(sold.clone()))));
    all.settings(&|_| true);
    let end = Instant::now() + Duration::from_secs(60);
    while !h.state().is_some_and(|s| is(&s)) { assert!(Instant::now() < end, "never read"); std::thread::sleep(Duration::from_millis(2)) }
    (all, h)
}
fn ask(app: &App, h: &Handle<Sessions>, typed: &str, on: bool) -> Vec<Card> {
    app.ask(|a| {
        let cx = Cx { on: &|k| on && k == KIND, rates: a.cx.rates.clone(), ..a.cx };
        offers::all(h.clone()).iter().flat_map(|o| o.look_up(typed, &cx)).collect()
    })
}
fn suffix(poe2: bool) -> &'static str { if poe2 { "-poe2" } else { "" } }

#[test]
fn as_today() {
    for game in ["poe1", "poe2"] {
        let app = App::new(game);
        let (poe2, now) = (app.poe2, app.now as i64);
        let map = |name: &str, ago: i64| json!({ "key": format!("{name}:1"), "name": name, "areaLevel": 83, "enteredAt": now - ago * HOUR, "leftAt": now - ago * HOUR + 300_000, "mapMs": 300_000, "deaths": 1, "npcs": ["Einhar"], "char": "Tester", "className": "Deadeye", "charLevel": 92, "levelsGained": 0 });
        // Its price and its rate say "5 div" whatever that was.
        let night = json!([{ "id": "s", "startedAt": now - 4 * HOUR, "endedAt": now - HOUR, "maps": [{ "name": "Strand", "level": 83, "enteredAt": now - 4 * HOUR, "mapMs": 2 * HOUR, "otherMs": HOUR, "deaths": 1 }], "strip": [], "mapMs": 2 * HOUR, "otherMs": HOUR, "deathsAt": [now - 3 * HOUR], "profitChaos": 1000, "divine": 200, "best": { "name": "Divine Orb", "chaos": 200 } }]);
        let story = format!("session-story{}", suffix(poe2));
        let files = HashMap::from([(format!("{story}/nights"), night), (format!("{story}/recent-maps"), json!([map("Strand", 2), map("Dunes", 3)]))]);
        let (all, h) = ready(files, vec![], poe2, |s| s.nights.len() == 1 && s.maps.len() == 2);
        let (mut wrong, mut seen) = (vec![], 0);
        // Those with an answer of Sessions, and some without.
        let typed = app.searches.of(if poe2 { &["this session", "last maps", "maps", "map", "death", "session profit", "the"] } else { &["this session", "last maps", "runs", "strand map", "the"] });
        for l in &typed {
            let q = l["q"].as_str().unwrap();
            let mine = |c: &Value| ["answer:session-story", "answer:map-history", "answer:session-profit", "poe2-death-last"].iter().any(|id| c["id"] == **id);
            // The day is written "Mon 14 Dec" here, as in the window, and is this PC's: the goldens' was another's.
            let even = |mut c: Value| { if c["name"].as_str().is_some_and(|n| n.starts_with("Session of ")) { c["name"] = "Session of".into() } c };
            let today: Vec<Value> = l["found"].as_array().unwrap().iter().flat_map(|s| s["entries"].as_array().unwrap()).map(|e| &e["card"]).filter(|c| mine(c)).map(|c| even(c.clone())).collect();
            let ours: Vec<Value> = ask(&app, &h, q, true).iter().map(|c| even(serde_json::to_value(c).unwrap())).collect();
            seen += today.len();
            if ours != today { wrong.push(format!("{q:?}\n  ours  {ours:?}\n  today {today:?}")) }
        }
        println!("{game}: {seen} answers in {} searches", typed.len());
        assert!(seen >= 2);
        assert!(wrong.is_empty(), "{} differ\n{}", wrong.len(), wrong.iter().take(4).cloned().collect::<Vec<_>>().join("\n"));
        assert_eq!(ask(&app, &h, "tonight", true)[0].name, format!("Session of {}", woke_sessions::ui::date(h.state().unwrap().nights[0].started_at)));
        assert!(ask(&app, &h, "this session", false).is_empty() && ask(&app, &h, "last maps", false).is_empty());
        assert!(all.stop(Duration::from_secs(60)));
        if poe2 { continue }
        // PoE 1 has no answer from sales, and none about the last death.
        let files = HashMap::from([("session-story/nights".to_string(), json!([{ "id": "s", "startedAt": 5, "endedAt": 9, "maps": [], "strip": [] }])), ("deaths".into(), json!({ "deaths": [{ "id": "a", "at": 5, "name": "Strand", "nth": 1 }], "runs": [] }))]);
        let (all, h) = ready(files, vec![], false, |s| s.nights.len() == 1 && s.deaths.deaths.len() == 1);
        assert!(ask(&app, &h, "profit", true).is_empty() && ask(&app, &h, "death", true).is_empty());
        assert_eq!(ask(&app, &h, "tonight", true).len(), 1);
        // Every map asked for by a search, and let go.
        h.act(Do::Ran(true));
        assert!(all.stop(Duration::from_secs(60)));
    }
}

#[test]
fn what_was_sold_and_the_last_death() {
    let app = App::new("poe2");
    let now = app.now as i64;
    let start = now - 4 * HOUR;
    let night = json!([{ "id": "s", "startedAt": start, "endedAt": start + 2 * HOUR, "maps": [{ "name": "Riverhold", "level": 80, "enteredAt": start }, { "name": "Sump", "level": 80, "enteredAt": start + HOUR }], "strip": [], "mapMs": HOUR, "otherMs": HOUR, "hubMs": HOUR }]);
    let death = |at: i64, name: &str, nth: i64, run: bool| json!({ "id": at.to_string(), "at": at, "character": "Zed", "areaId": "MapSump", "key": "MapSump:2", "runKey": if run { json!("MapSump:2") } else { Value::Null }, "name": name, "level": 80, "nth": nth, "sinceEnterMs": 117_000, "returned": true, "voice": { "name": "Doryani", "msBefore": 5000 } });
    let deaths = json!({ "deaths": [death(now - 60_000, "Sump", 2, true), death(now - 30 * HOUR, "Clearfell", 1, false)], "runs": [{ "key": "MapSump:2", "name": "Sump", "level": 80, "at": now - 200_000, "tier": 15, "mods": [{ "matcher": "#% increased Monster Damage", "roll": 20 }], "unknown": ["Something new"], "match": "likely", "candidates": 3, "byTier": true }] });
    let files = |sold: bool| HashMap::from([("session-story-poe2/nights".to_string(), night.clone()), ("deaths".into(), if sold { deaths.clone() } else { json!({ "deaths": [], "runs": [] }) })]);
    let sold = vec![Sold { at: start + 5, chaos: Some(100.) }, Sold { at: start + HOUR, chaos: Some(20.) }, Sold { at: start + HOUR, chaos: None }, Sold { at: start - 5, chaos: Some(999.) }];
    let (all, h) = ready(files(true), sold, true, |s| s.nights.len() == 1 && s.deaths.deaths.len() == 2 && s.desk.sold.is_some());
    let card = |q: &str| ask(&app, &h, q, true).into_iter().next().unwrap_or_else(|| panic!("nothing for {q}"));
    let c = card("per map");
    assert_eq!((&*c.id, &*c.name), ("answer:session-profit", "Last session: profit"));
    let rows: Vec<_> = c.sections[0].rows.iter().map(|r| (&*r.label, r.chaos, r.note.as_deref().or(r.value.as_deref()))).collect();
    // The hour in the hideout isn't counted.
    assert_eq!(rows, [("Sold", Some(120.), Some("2 sales")), ("Per hour", Some(120.), None), ("Per map", Some(60.), None), ("Without a price", None, Some("1 left out")), ("Played", None, Some("2h 00m")), ("Maps", None, Some("2"))]);
    assert!(c.sub.contains(" sold · ") && c.sub.contains("/h · ") && c.sub.ends_with(" per map"), "{}", c.sub);
    assert!(ask(&app, &h, "pro", true).is_empty());

    let c = card("Death ");
    assert_eq!((&*c.id, &*c.name, c.title.as_deref()), ("poe2-death-last", "Last death: Sump", Some("Sump")));
    assert!(c.sub.contains(':'));
    let rows: Vec<_> = c.sections[0].rows.iter().map(|r| (&*r.label, r.value.as_deref().unwrap())).collect();
    assert_eq!(rows, [("Death", "2nd in this map"), ("After coming back", "1:57"), ("Character", "Zed"), ("Waystone", "Tier 15"), ("Last voice", "Doryani, 5s before")]);
    assert_eq!(c.sections[1].label.as_deref(), Some("Waystone mods (likely: the last of 3 waystones of this tier you checked)"));
    assert_eq!(c.sections[1].rows.iter().map(|r| (&*r.label, r.dim)).collect::<Vec<_>>(), [("20% increased Monster Damage", false), ("Something new", true)]);
    assert_eq!((c.sections[2].label.as_deref(), &*c.sections[2].rows[0].label, c.sections[2].rows[0].value.as_deref()), (Some("Earlier deaths"), "Clearfell", Some("1st death")));
    assert!(ask(&app, &h, "deathly", true).is_empty() && ask(&app, &h, "death", false).is_empty());
    assert!(all.stop(Duration::from_secs(60)));

    let (all, h) = ready(files(false), vec![], true, |s| s.nights.len() == 1 && s.desk.sold.is_some());
    let c = &ask(&app, &h, "profit", true)[0];
    assert_eq!((&*c.sub, c.sections[0].rows[0].value.as_deref()), ("Nothing sold yet", Some("nothing yet")));
    assert!(ask(&app, &h, "death", true).is_empty());
    assert!(all.stop(Duration::from_secs(60)));
}
