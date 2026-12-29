//! A made-up app and trade site: the files in memory, with no game and no window.
use super::{data, public};
#[path = "../../../background/src/site/history.rs"]
mod history;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering::SeqCst};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};
use woke_core::GameData;
use woke_feature::{App, Asked, Features, Handle, Played, Sound, log::Opened};
use woke_net::client::{Client, ClientOptions, Clock};
use woke_net::http::{Request, Response, Transport};
use woke_net_worth::feature::{NetWorth, Outside, State};
use woke_play::areas::Table;
use woke_settings::Game;

#[derive(Default)]
pub struct Fake {
    pub settings: Mutex<Value>, pub docs: Mutex<HashMap<String, Value>>, pub locked: AtomicBool, pub now: AtomicI64, pub stash: Mutex<Value>, pub days: Mutex<Value>, pub sales: Mutex<Value>, pub log: Mutex<Vec<String>>, pub unids: Mutex<Value>, pub sync: Mutex<Value>, pub points: Mutex<Vec<Value>>,
    /// The answer to "stash-reader-read".
    pub read: Mutex<Option<Asked>>, pub opened: Mutex<Vec<Value>>, pub client: Mutex<Option<Client>>,
    /// What the background answers to the rest, and what it was asked.
    pub says: Mutex<HashMap<String, Value>>, pub asked: Mutex<Vec<(String, Value)>>, pub clocks: AtomicI64, pub asking: AtomicI64, pub slow: AtomicI64, pub held: Mutex<String>, pub fails: AtomicBool,
    /// What the features were told of each other.
    pub heard: Mutex<Vec<(String, Value)>>,
}
impl Fake {
    fn answer(&self, op: &str, args: &Value) -> Asked {
        let at = || format!("{}/{}", args["collection"].as_str().unwrap(), args["key"].as_str().unwrap());
        if self.locked.load(SeqCst) && op.starts_with("doc-") { return Err("held by another program".into()) }
        let held = self.held.lock().unwrap().clone();
        if !held.is_empty() && op.starts_with("doc-") && at().ends_with(&held) { return Err("held by another program".into()) }
        if op == "poe2-stash" && self.fails.load(SeqCst) { return Err("busy".into()) }
        // What it finds is what there is as it's asked, however late it says so.
        let found = (op == "poe2-stash").then(|| self.sync.lock().unwrap().to_string());
        if ["stash-cache", "poe2-stash"].contains(&op) { std::thread::sleep(Duration::from_millis(self.slow.load(SeqCst) as u64)) }
        Ok(match op {
            "doc-get-strict" | "doc-get" => self.docs.lock().unwrap().get(&at()).unwrap_or(&Value::Null).to_string(),
            "doc-put" => {
                self.docs.lock().unwrap().insert(at(), args["value"].clone());
                self.heard.lock().unwrap().push(("doc-changed".into(), json!({ "collection": args["collection"], "key": args["key"] })));
                "true".into()
            }
            "stash-cache" => self.stash.lock().unwrap().to_string(),
            "stash-reader-config" => json!({ "running": false }).to_string(),
            "stash-reader-read" => return self.read.lock().unwrap().clone().unwrap_or(Err("the reader is off".into())),
            "market-daily-prices" => self.days.lock().unwrap().to_string(),
            "trade-history" => json!({ "league": args["league"], "readAt": self.now.load(std::sync::atomic::Ordering::SeqCst).max(1), "sales": *self.sales.lock().unwrap(), "error": null }).to_string(),
            "poe2-stash" => found.unwrap(),
            "poe2-sync-exclusions" => {
                let mut says = self.says.lock().unwrap();
                let all = says.entry(op.into()).or_insert_with(|| json!({ "excluded": [], "options": [] }));
                if let Some(kind) = args["category"].as_str() {
                    self.asked.lock().unwrap().push((op.into(), args.clone()));
                    let out = all["excluded"].as_array_mut().unwrap();
                    out.retain(|k| k != kind);
                    if args["excluded"] == true { out.push(kind.into()) }
                }
                all.to_string()
            }
            "poe2-stash-tabs" => {
                if let Some(no) = self.says.lock().unwrap().get("no-tabs") { return Err(no.as_str().unwrap().into()) }
                self.asked.lock().unwrap().push((op.into(), args.clone()));
                let choice = json!({ "out": args["out"], "known": args["known"] });
                self.sync.lock().unwrap()["tabChoice"] = choice.clone();
                choice.to_string()
            }
            "poe2-stash-history" => {
                // Through the background's own code, as the file is kept.
                let mut p = self.points.lock().unwrap();
                let mut h = history::read(Some(json!({ "version": 1, "points": *p })), args["league"].as_str().unwrap());
                if let Some(new) = history::clean_point(&args["point"]) { h = history::add(h, args["league"].as_str().unwrap(), new); *p = h["points"].as_array().unwrap().clone(); }
                h.to_string()
            }
            "game-log-range" => {
                let (from, to) = (args["from"].as_i64().unwrap(), args["to"].as_i64().unwrap());
                json!({ "path": "Client.txt", "lines": self.log.lock().unwrap().iter().filter(|l| woke_clock::line_time(l.as_str()).is_some_and(|t| t >= from && t <= to)).collect::<Vec<_>>() }).to_string()
            }
            _ => {
                self.asked.lock().unwrap().push((op.into(), args.clone()));
                return self.says.lock().unwrap().get(op).map(Value::to_string).ok_or(format!("nobody asked for {op}"));
            }
        })
    }
}
impl App for Fake {
    fn settings(&self) -> Arc<Value> { Arc::new(self.settings.lock().unwrap().clone()) }
    fn change(&self, f: &mut dyn FnMut(&mut Value)) { f(&mut self.settings.lock().unwrap()) }
    fn ask(&self, _: Option<Game>, op: &str, args: &Value) -> Asked {
        self.asking.fetch_add(1, SeqCst);
        let said = self.answer(op, args);
        self.asking.fetch_sub(1, SeqCst);
        said
    }
    /// Whole: how far back is reckoned from this PC's own clock.
    fn read_back(&self, _: &str, _: Option<i64>, _: u64, _: u64) -> Vec<(String, Option<i64>)> {
        let now = self.now.load(SeqCst);
        self.log.lock().unwrap().iter().map(|l| (l.clone(), woke_clock::line_time(l))).filter(|l| l.1.is_some_and(|t| t <= now)).collect()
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
    pub fn files(&self) -> Value { let c = json!("net-worth/"); Value::Object(self.docs.lock().unwrap().iter().filter(|(k, _)| k.starts_with(c.as_str().unwrap())).map(|(k, v)| (k.clone(), v.clone())).collect()) }
    pub fn doc(&self, at: &str) -> Value { self.docs.lock().unwrap().get(at).cloned().unwrap_or_default() }
}
pub struct Rest(pub Arc<Fake>);
impl Outside for Rest {
    fn data(&self, game: Game) -> Option<Arc<GameData>> {
        static D: [OnceLock<Arc<GameData>>; 2] = [OnceLock::new(), OnceLock::new()];
        let two = game == Game::Poe2;
        // Reading it takes long on a busy PC, and asks nothing: `rests` has to know.
        self.0.asking.fetch_add(1, SeqCst);
        let d = D[two as usize].get_or_init(|| Arc::new(data(two))).clone();
        self.0.asking.fetch_sub(1, SeqCst);
        Some(d)
    }
    fn areas(&self) -> Option<Table> { Table::read(&std::fs::read(public().join("data/poe2/areas.json")).unwrap()).ok() }
    fn client(&self, _: Game) -> Option<Client> { self.0.client.lock().unwrap().clone() }
    fn unid(&self, name: &str, _: &str, _: Option<i64>) -> Option<f64> { self.0.unids.lock().unwrap()[name].as_f64() }
    fn now(&self) -> i64 { self.0.clocks.fetch_add(1, SeqCst); self.0.now.load(SeqCst) }
}
pub fn begin(app: &Arc<Fake>, game: Game, league: &str) -> (Features, Handle<NetWorth>) {
    let all = Features::new(app.clone(), Played::new(game, league));
    let rest = app.clone();
    let h = all.add(move || NetWorth::new(Arc::new(Rest(rest.clone()))));
    all.settings(&|_| true);
    if game == Game::Poe1 { all.log_opened(Opened { path: "Client.txt".into(), poe2: false, id: 1, at: 1 }) }
    (all, h)
}
pub fn until(what: &str, h: &Handle<NetWorth>, f: impl Fn(&State) -> bool) -> Arc<State> {
    let end = Instant::now() + Duration::from_secs(60);
    loop {
        if let Some(s) = h.state().filter(|s| f(s)) { return s }
        assert!(Instant::now() < end, "{what}: {:?}", h.state().map(|s| (s.note.clone(), s.listed_error.clone(), s.check_errors.clone(), s.listed.clone(), s.rows.len(), s.sync_on, s.points.len(), s.two.as_ref().map(|t| (t.lines.len(), t.chaos)), s.open)));
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// Two hundred times as quick, so the site's rules don't hold the tests up.
pub struct Fast(pub Instant);
impl Clock for Fast {
    fn now(&self) -> f64 { self.0.elapsed().as_secs_f64() * 200_000. }
    fn wall(&self) -> f64 { 1_797_854_400_000. + self.now() }
    fn sleep(&self, ms: f64) { std::thread::sleep(Duration::from_secs_f64(ms / 200_000.)) }
}
/// What is up on a made-up trade site: id, whose, base, price in chaos, and since when.
#[derive(Clone, Default)]
pub struct Site { pub up: Arc<Mutex<Vec<(&'static str, &'static str, &'static str, f64, i64)>>>, pub down: Arc<AtomicBool> }
impl Transport for Site {
    fn send(&self, req: &Request) -> Result<Response, String> {
        if self.down.load(SeqCst) { return Err("no answer".into()) }
        let up = self.up.lock().unwrap();
        let body = if req.path.contains("/search/") {
            let q: Value = serde_json::from_slice(req.body.as_deref().unwrap_or_default().as_bytes()).unwrap();
            let own = !q["query"]["filters"]["trade_filters"]["filters"]["account"].is_null();
            let ids: Vec<&str> = up.iter().filter(|l| !own || l.1 == "me#1").map(|l| l.0).collect();
            json!({ "id": "Q", "total": ids.len(), "result": ids })
        } else {
            let ids = req.path.split("/fetch/").nth(1).unwrap().split('?').next().unwrap().to_owned();
            json!({ "result": ids.split(',').filter_map(|id| up.iter().find(|l| l.0 == id)).map(|l| json!({ "id": l.0, "item": { "id": l.0, "name": "", "typeLine": l.2, "baseType": l.2, "frameType": 5, "icon": "", "ilvl": 0 }, "listing": {
                "indexed": woke_base::time::iso(l.4), "stash": { "name": "~price", "x": 1, "y": 2 }, "fee": 1, "price": { "type": "~price", "amount": l.3, "currency": "chaos" }, "account": { "name": l.1, "lastCharacterName": "c", "online": {} } } })).collect::<Vec<_>>() })
        };
        Ok(Response { status: 200, body: body.to_string().into_bytes(), ..Default::default() })
    }
}
pub fn asks(app: &Fake, site: &Site) { *app.client.lock().unwrap() = Some(Client::with(ClientOptions { account_name: "me#1".into(), ..Default::default() }, Box::new(site.clone()), Box::new(Fast(Instant::now())))) }
/// Waits until nothing is asked any more and the feature rests: a read that comes sooner than that is minutes away in the game.
pub fn rests(app: &Fake) {
    let (mut last, mut quiet) = (app.clocks.load(SeqCst), 0);
    let end = Instant::now() + Duration::from_secs(60);
    // Counted in turns this thread got, not in time: on a busy PC the feature waits for its turn as this does.
    while quiet < 25 {
        assert!(Instant::now() < end, "it never rests");
        std::thread::sleep(Duration::from_millis(1));
        std::thread::spawn(|| ()).join().unwrap();
        let now = app.clocks.load(SeqCst);
        if now != last || app.asking.load(SeqCst) > 0 { (last, quiet) = (now, 0) } else { quiet += 1 }
    }
}
