//! What today's pages have for a main process in the native app: their files,
//! settings and calls, all answered here or by the parts the app joins to it.
//! No browser in this crate's core, so it runs in tests on any PC. README.md
//! says how the app connects it.
pub mod desk;
mod docs;
pub use docs::answer as doc_answer;
pub mod hover;
pub mod issue;
mod lab;
pub mod atlas;
pub mod live_data;
pub mod log;
pub mod perf;
pub mod reports;
pub mod signed;
pub mod sites;
pub mod time;
mod updates;
pub mod web;
#[cfg(windows)]
pub mod windows;

use desk::Desk;
use log::Log;
use perf::Perf;
use reports::Reports;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Condvar, Mutex, RwLock};
use std::time::Duration;
use web::Fetch;
use woke_net::client::{Asker, Trade};
use woke_net::http::Request;
use woke_net::js;

/// A name no real site can have.
pub const SITE: &str = "https://woke.invalid";
/// The page of a browser that only shows other sites, in native windows (`sites.html`).
pub const SITES_PAGE: &str = "/sites.html";
const PROXIED: [&str; 3] = ["www.pathofexile.com", "poe.ninja", "api.poeplanner.com"];

/// Words to the page. Called from any thread; the page may not be there.
pub type Say = Arc<dyn Fn(String) + Send + Sync>;

/// One of the page's requests, and its answer. The same shape as woke-web's.
#[derive(Clone, Debug, Default)]
pub struct Ask { pub method: String, /** With its query. */ pub path: String, /** Names in lower case. */ pub headers: Vec<(String, String)>, pub body: Vec<u8> }
#[derive(Clone, Debug, Default)]
pub struct Answer { pub status: u16, /** "name: value" lines. */ pub headers: Vec<String>, pub body: Vec<u8> }
impl Answer {
    fn new(status: u16, kind: &str, body: Vec<u8>) -> Answer { Answer { status, headers: vec![format!("content-type: {kind}")], body } }
    fn json(status: u16, v: &Value) -> Answer { Answer::new(status, "application/json", v.to_string().into_bytes()) }
    fn none(status: u16) -> Answer { Answer::new(status, "text/plain", vec![]) }
}

/// Another crate that answers some of the page's calls: game log, builds,
/// screen reading, settings.
pub trait Part: Send + Sync {
    /// None: not one of its calls. Never on the window's thread; it may take long.
    fn answer(&self, op: &str, args: &Value) -> Option<Result<Value, String>>;
    /// The same as JSON text, for a part whose long answers are text already.
    fn answer_text(&self, op: &str, args: &Value) -> Option<Result<String, String>> { self.answer(op, args).map(|r| r.map(|v| v.to_string())) }
    /// A message with no answer ("CLIENT->MAIN::save-config"). True: it's seen
    /// to, and the app isn't told. On the thread that heard it: be quick.
    fn event(&self, _name: &str, _payload: &Value) -> bool { false }
    /// `flush` waits for this too.
    fn flush(&self, _within: Duration) -> bool { true }
}

/// A part as it is, but the app hears when `op` is asked (`None`), and looks at its answer before the page has it.
pub struct Watched<P, F> { pub part: P, pub op: &'static str, pub look: F }
impl<P: Part, F: Fn(Option<&Value>) + Send + Sync> Part for Watched<P, F> {
    fn answer(&self, op: &str, args: &Value) -> Option<Result<Value, String>> {
        if op == self.op { (self.look)(None) }
        let got = self.part.answer(op, args);
        if op == self.op && let Some(Ok(v)) = &got { (self.look)(Some(v)) }
        got
    }
    /// What the page is answered with: the watched call too, or nobody answers it.
    fn answer_text(&self, op: &str, args: &Value) -> Option<Result<String, String>> {
        if op == self.op { self.answer(op, args).map(|r| r.map(|v| v.to_string())) } else { self.part.answer_text(op, args) }
    }
    fn event(&self, name: &str, payload: &Value) -> bool { self.part.event(name, payload) }
    fn flush(&self, within: Duration) -> bool { self.part.flush(within) }
}

/// The alerts a page said were heard, for the next one: a browser that ended
/// takes its own storage along. The words are the page's (shared/heard.ts).
#[derive(Clone)]
pub struct Heard(Arc<Mutex<String>>);
impl Heard {
    /// The app starts now: what the game's log had before is no news.
    pub fn new() -> Heard {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis() as u64;
        // The log has whole seconds.
        Heard(Arc::new(Mutex::new(json!({ "from": now.div_ceil(1000) * 1000 }).to_string())))
    }
    fn keep(&self, words: &str) { *self.0.lock().unwrap_or_else(|e| e.into_inner()) = words.into() }
    fn words(&self) -> String { self.0.lock().unwrap_or_else(|e| e.into_inner()).clone() }
}
impl Default for Heard { fn default() -> Heard { Heard::new() } }

pub struct Options {
    /// Today's page, built.
    pub page: PathBuf,
    /// This app's own folder.
    pub kept: PathBuf,
    pub poe2: bool,
    pub version: String,
    /// The price check's own: trade calls of every window are counted together.
    pub http: Option<woke_net::Client>,
    pub desk: Arc<dyn Desk>,
    /// What `/config` answers: `Setup::host_state`, or `config`.
    pub config: Arc<dyn Fn() -> Value + Send + Sync>,
    /// "Ask about crashes" in Settings.
    pub ask_about_crashes: Box<dyn Fn() -> bool + Send + Sync>,
    /// The app's own log, so its lines and the pages' are one. None: the pages' alone.
    pub log: Option<Arc<Log>>,
    /// The app's own times and use of the PC, for Settings › Performance.
    pub perf: Option<Arc<Perf>>,
    /// One for every page of the app, whichever game or browser it's in.
    pub heard: Heard,
}
/// `/config` without the settings crate. `contents`: the settings file's text.
pub fn config(version: &str, contents: Option<&str>) -> Value { json!({ "version": version, "updater": updates::state(), "contents": contents, "configNotice": null }) }
/// The updater's part of `/config`, for `Setup::host_state`.
pub fn updater() -> Value { updates::state() }

/// What the app does about the page's words.
#[derive(Clone, Debug, PartialEq)]
pub enum Said {
    Nothing,
    /// It listens now.
    Ready,
    ToGame,
    /// A card's button needs the whole overlay.
    OpenOverlay,
    /// `seen`: the last of the app's settings that it had by then, by number (`tell::changed_after`); 0 for none.
    /// `had`: the settings that it was made from, of a page that has no such numbers (a browser tab).
    /// `from`: the same as that page held them before anyone changed something, if that's not the same text.
    Save { value: Value, text: String, temporary: bool, quiet: bool, seen: u32, had: Option<Value>, from: Option<Value> },
    Flushed,
    /// The tool windows on it, and where it draws at all, in real pixels; none while the mouse is held on it.
    Showing { kinds: Vec<String>, spots: Option<Vec<[i32; 4]>> },
    /// For the log: a tool's window has something in it.
    Filled { kind: String, took: String },
    /// It still has nothing after a while. `why`: what the page knows of it. `after`: the steps that didn't help.
    Empty { kind: String, took: String, why: String, after: String },
    /// This step filled it.
    Helped { kind: String, step: String },
    /// The page draws no frames, or thinks it's hidden, with a tool open: the browser window is to be shown again.
    ShowAgain { kind: String },
    /// Nothing the page can do fills it. `holds`: as of `Fresh`.
    Stuck { kind: String, holds: Option<String> },
    /// The page opened a tool: by a key or an item it was handed, a link, a scan.
    /// Said at once, also by a hidden page; its settings follow.
    Opened { id: i64, kind: String },
    /// The answer to [`tell::fresh`]: what the page holds that a new one couldn't know.
    Fresh { holds: Option<String> },
    /// A box to pick a file opens.
    PickedFile,
    /// A window the app draws itself, asked for on the page.
    OpenNative { kind: String, id: Option<i64>, /** At a place in it. */ to: Value },
    /// The Ctrl + Space search on these words. `typed`: the player began to type them.
    Search { text: String, typed: bool },
    /// The page of an item on another site, in Item info's window, which is the app's. `right`: the mouse was on that half.
    Lookup { site: String, item: Value, right: Option<bool> },
    /// What's new's Show me on such a window: the tab and the spot to show, if the line has them.
    ShowMe { kind: String, id: Option<i64>, tab: String, spot: String, /** One of the things saved in it, picked in Ctrl + Space. */ saved: Option<String> },
    /// Ctrl+Space's loot filter commands: stricter, looser or reload.
    FilterKey(String),
    /// Ctrl+Space's row for a hotkey of a tool that is all the app's, by the key's own name.
    ToolKey(String),
    /// Ctrl+Space in PoE 2: what the filter does with these items. Told as a
    /// "loot-filter-takes" event.
    FilterTakes(Value),
    /// An item to price in the native price check, at a place in real pixels
    /// from the page's corner. `item`: the page's own reading of it, for one
    /// that has no game text of its own.
    PriceCheck { clipboard: String, item: Value, at: [f64; 2], live: bool, /** The listing of yours it's for. */ listing: Option<String> },
    /// Types this in the stash's search box, with the game in front. Lost, it's told as a chat line is.
    StashSearch(String),
    /// Sends this in chat: at once, or after a pause in typing. Say
    /// `chat_dropped` when the game didn't have the keyboard.
    Chat { text: String, at_once: bool, /** The page's name for the line. */ id: Option<String>, /** The same text in another one is a line of its own, not a double click. */ version: Option<String> },
    Quit,
    /// Start the app again (an update, in today's app).
    Restart,
    /// The hotkeys and the few settings main acts on.
    HostConfig(Value),
    /// What the page keeps of its look, by name: as it starts, and on every change.
    /// With the number of the last look it was told of.
    Look(Value, u64),
    Site(sites::Site),
    /// What the dock's icons show while you play, and their cards.
    Dock(Value),
    /// A note of Windows' own, for a price alert: also with the game closed.
    Alert { title: String, body: String },
    /// A box of the page's own stands outside every tool (Report an issue, the scan's area), or the last one went.
    Box(bool),
    /// Keys the page wants also while a site inside a tool has the keyboard.
    PanelKeys(Vec<String>),
}

type Job = Box<dyn FnOnce() + Send>;
#[derive(Default)]
struct Busy { count: Mutex<usize>, idle: Condvar }

pub struct Pages {
    o: Options,
    say: Say,
    parts: RwLock<Vec<Arc<dyn Part>>>,
    pub log: Arc<Log>,
    pub reports: Arc<Reports>,
    pub perf: Arc<Perf>,
    live: live_data::LiveData,
    atlas: atlas::Atlas,
    fetch: Fetch,
    lanes: Mutex<HashMap<&'static str, Sender<Job>>>,
    busy: Arc<Busy>,
    /// Calls nobody answered, once each.
    missing: Mutex<Vec<String>>,
}

pub fn event(name: &str, payload: Value) -> String { json!({ "name": name, "payload": payload }).to_string() }

/// Calls that save and read the same files keep their order. A call that may
/// wait for the site isn't in a lane with others: `stash-tab-list`, a sync,
/// signing in or out. Turning the stash reader off signs out, so it waits only
/// for itself.
fn lane(op: &str) -> Option<&'static str> {
    [("doc-", "docs"), ("sessions-", "sessions"), ("deck-", "decks"), ("trades-", "trades"), ("offer-", "offers"), ("death-", "deaths"), ("market-", "market"), ("setup-prefs", "prefs"), ("crash-", "reports"),
        ("stash-reader-config", "stash"), ("stash-tab-choice", "stash"), ("stash-tab-set-", "stash"), ("experimental-set", "switches"), ("personal-set", "reader"),
        ("poe2-stash-sync-", "poe2"), ("poe2-sync-exclusions", "poe2"), ("poe2-stash-history", "poe2")]
        .into_iter().find(|(start, _)| op.starts_with(start)).map(|(_, lane)| lane)
}

impl Pages {
    pub fn new(o: Options, say: Say) -> Arc<Pages> {
        let log = o.log.clone().unwrap_or_else(|| { let say = say.clone(); Arc::new(Log::new(Arc::new(move |line, _| say(log::entry(line))))) });
        let ask = std::sync::Arc::new(o.ask_about_crashes);
        let reports = Arc::new(Reports::new(&o.kept, o.poe2, o.version.clone(), o.desk.clone(), log.clone(), Box::new(move || ask())));
        let http = o.http.clone();
        let fetch: Fetch = Arc::new(move |req| http.as_ref().ok_or("No connection".to_string())?.send(req));
        let live = live_data::LiveData::new(&o.kept, fetch.clone());
        let atlas = atlas::Atlas::new(&o.kept, fetch.clone());
        let o = Options { ask_about_crashes: Box::new(|| true), ..o };
        let perf = o.perf.clone().unwrap_or_default();
        Arc::new(Pages { o, say, parts: RwLock::default(), log, reports, perf, live, atlas, fetch, lanes: Mutex::default(), busy: Arc::default(), missing: Mutex::default() })
    }
    /// Its calls are asked before this crate's own.
    pub fn join(&self, part: Arc<dyn Part>) { self.parts.write().unwrap_or_else(|e| e.into_inner()).push(part) }
    fn parts(&self) -> Vec<Arc<dyn Part>> { self.parts.read().unwrap_or_else(|e| e.into_inner()).clone() }

    /// The script the page starts with. `key` opens and closes the overlay;
    /// `native`: the windows the app draws itself, by type; `alone`: those of them that hide all others.
    /// `looks`: the names in the page's storage that `Said::Look` tells.
    pub fn script(&self, key: Option<&str>, native: &[&str], alone: &[&str], looks: &[&str]) -> String {
        include_str!("shim.js").replacen("/*setup*/{ key: null, native: [], alone: [] }", &json!({ "key": key, "native": native, "alone": alone }).to_string(), 1)
            .replacen("/*looks*/[]", &json!(looks).to_string(), 1).replacen("/*unsaved*/", include_str!("unsaved.js"), 1).replacen("/*holds*/", include_str!("holds.js"), 1)
            .replacen("/*heard*/undefined", &json!(self.o.heard.words()).to_string(), 1)
    }

    // ---- requests ----

    /// Answers one request. It may take its time: not on the window's thread.
    pub fn ask(&self, ask: &Ask) -> Answer {
        let path = ask.path.split(['?', '#']).next().unwrap_or("");
        if path == "/config" { return Answer::json(200, &(self.o.config)()) }
        if let Some(to) = ask.path.strip_prefix("/proxy/") { return self.pass_on(to, ask) }
        if ask.method != "GET" { return Answer::none(405) }
        if path == SITES_PAGE { return sites_page() }
        let got = match path.strip_prefix("/live-data/") {
            Some(path) => file(self.live.root(), path),
            None => file(&self.o.page, if path == "/" { "/index.html" } else { path }),
        };
        if got.status != 200 { self.log.write(&format!("pages: no file for {path}")) }
        got
    }

    fn pass_on(&self, to: &str, ask: &Ask) -> Answer {
        let (host, path) = to.split_at(to.find(['/', '?']).unwrap_or(to.len()));
        if !PROXIED.contains(&host) { return Answer::none(403) }
        let Some(http) = &self.o.http else { return Answer::none(503) };
        let header = |name: &str| ask.headers.iter().find(|h| h.0.eq_ignore_ascii_case(name)).map(|h| h.1.as_str());
        let mut req = match ask.method.as_str() {
            "GET" => Request::get(host, path),
            "POST" => Request::post(host, path, String::from_utf8_lossy(&ask.body).into()),
            _ => return Answer::none(405),
        };
        for name in ["Accept", "Content-Type", "X-Requested-With"] {
            if let Some(v) = header(name).filter(|v| !v.contains(['\r', '\n'])) { req = req.with(name, v) }
        }
        let bare = path.split('?').next().unwrap_or("");
        let site = host == "www.pathofexile.com";
        // The site travels to a hideout only for its own page.
        if site && ask.method == "POST" && matches!(bare, "/api/trade/whisper" | "/api/trade2/whisper") {
            req = req.with("Origin", format!("https://{host}")).with("Referer", format!("https://{host}/trade"));
        }
        let got = match Trade::of(bare).filter(|_| site) {
            Some(trade) => http.pass(trade, &req, &asker(header("x-woke-trade"))),
            None => http.send(&req),
        };
        let got = match got {
            Ok(got) => got,
            Err(e) => {
                self.log.write(&format!("error [cors-proxy] {e} ({host})"));
                return Answer::none(502);
            }
        };
        // Its cookies stay here, its body is already unpacked, and it can't run as a page of ours.
        let dropped = ["set-cookie", "content-encoding", "content-length", "transfer-encoding", "content-security-policy", "connection"];
        let mut headers: Vec<String> = got.headers.iter().filter(|(k, _)| !dropped.contains(&k.to_ascii_lowercase().as_str())).map(|(k, v)| format!("{k}: {}", v.replace(['\r', '\n'], " "))).collect();
        headers.push("content-security-policy: sandbox".into());
        Answer { status: got.status, headers, body: got.body }
    }

    // ---- words ----

    /// Reads one line from the page. Returns at once: a call's answer goes to
    /// the page by itself, from another thread.
    pub fn hear(self: &Arc<Self>, words: &str) -> Said {
        if let Some(own) = words.strip_prefix('!') { return self.shim_said(&serde_json::from_str(own).unwrap_or_default()) }
        let Some(mut v) = js::parse(words.as_bytes()).ok().filter(Value::is_object) else {
            self.log.write("warn [server] Ignored a message it couldn't read.");
            return Said::Nothing;
        };
        let p = v["payload"].take();
        let name = v["name"].as_str().unwrap_or("");
        if name == "CLIENT->MAIN::woke-request" {
            self.request(p);
            return Said::Nothing;
        }
        // Each hears it: a part may only look (the log's path in the host config).
        let taken = self.parts().iter().fold(false, |t, part| part.event(name, &p) || t);
        if taken { return Said::Nothing }
        match name {
            "CLIENT->MAIN::used-recently" => Said::Ready,
            "OVERLAY->MAIN::focus-game" => Said::ToGame,
            "OVERLAY->MAIN::woke-open-overlay" => Said::OpenOverlay,
            // Its places for the mouse during play: the dock has its own here.
            "OVERLAY->MAIN::woke-hover-zones" => Said::Nothing,
            "OVERLAY->MAIN::woke-dock" => Said::Dock(p),
            "OVERLAY->MAIN::woke-panel-keys" => Said::PanelKeys(p["keys"].as_array().into_iter().flatten().filter_map(|k| k.as_str().map(Into::into)).collect()),
            "CLIENT->MAIN::config-flushed" => Said::Flushed,
            "CLIENT->MAIN::update-host-config" => Said::HostConfig(p),
            "CLIENT->MAIN::save-config" => match p["contents"].as_str().and_then(whole).filter(|w| settings_shaped(&w.0)) {
                Some((value, text)) => Said::Save { value, text, temporary: p["isTemporary"] == true, quiet: p["quiet"] == true, seen: p["seen"].as_u64().unwrap_or(0) as u32, had: settings_in(&p["had"]), from: settings_in(&p["from"]) },
                None => Said::Nothing,
            },
            "CLIENT->MAIN::user-action" => {
                let text = || p["text"].as_str().unwrap_or("").to_string();
                match p["action"].as_str().unwrap_or("") {
                    "stash-search" => Said::StashSearch(text()),
                    "paste-in-chat" => Said::Chat { text: text(), at_once: p["immediate"] == true, id: p["id"].as_str().map(String::from), version: p["version"].as_str().map(String::from) },
                    "quit" => Said::Quit,
                    "update-and-restart" => Said::Restart,
                    _ => Said::Nothing,
                }
            }
            _ => Said::Nothing,
        }
    }
    fn shim_said(&self, v: &Value) -> Said {
        if let Some(key) = v["panelKey"].as_str() {
            (self.say)(event("MAIN->OVERLAY::woke-panel-key", json!({ "key": key })));
            return Said::Nothing;
        }
        if v["line"] == true {
            // Only a window of the app has the script that asks this: a tab gets its past lines from tab.rs.
            (self.say)(self.log.so_far(log::Goes::ScreenOnly));
            return Said::Nothing;
        }
        if let Some(text) = v["copy"].as_str() {
            if let Err(e) = self.o.desk.copy(text) { self.log.write(&format!("warn [copy] {e}")) }
            return Said::Nothing;
        }
        if let Some(site) = v.get("site") { return sites::read(site).map_or(Said::Nothing, Said::Site) }
        if let Some(words) = v["heard"].as_str() { self.o.heard.keep(words); return Said::Nothing }
        if v["pickedFile"] == true { return Said::PickedFile }
        if v["fresh"] == true { return Said::Fresh { holds: v["holds"].as_str().map(Into::into) } }
        if let Some(all) = v.get("look") { return Said::Look(all.clone(), v["heard"].as_u64().unwrap_or(0)) }
        if let Some(o) = v.get("opened") { return Said::Opened { id: o["id"].as_i64().unwrap_or(0), kind: o["kind"].as_str().unwrap_or("").into() } }
        if let Some(on) = v["box"].as_bool() { return Said::Box(on) }
        if let Some(title) = v["alert"].as_str() { return Said::Alert { title: title.into(), body: v["body"].as_str().unwrap_or("").into() } }
        if let Some(kind) = v["showMe"].as_str() { return Said::ShowMe { kind: kind.into(), id: v["id"].as_i64(), tab: v["tab"].as_str().unwrap_or("").into(), spot: v["spot"].as_str().unwrap_or("").into(), saved: v["saved"].as_str().map(Into::into) } }
        if let Some(text) = v["search"].as_str() { return Said::Search { text: text.into(), typed: v["typed"] == true } }
        if let Some(what) = v["filterKey"].as_str() { return Said::FilterKey(what.into()) }
        if let Some(target) = v["toolKey"].as_str() { return Said::ToolKey(target.into()) }
        if let Some(items) = v.get("filterTakes") { return Said::FilterTakes(items.clone()) }
        if let Some(site) = v["lookup"].as_str() { return Said::Lookup { site: site.into(), item: v["item"].clone(), right: v["right"].as_bool() } }
        if let Some(kind) = v["open"].as_str() { return Said::OpenNative { kind: kind.into(), id: v["id"].as_i64(), to: v["to"].clone() } }
        if let Some(p) = v.get("priceCheck") {
            let at = |k: &str| p["px"][k].as_f64().unwrap_or(0.);
            return Said::PriceCheck { clipboard: p["clipboard"].as_str().unwrap_or("").into(), item: p["item"].clone(), at: [at("x"), at("y")], live: p["live"] == true, listing: p["listing"].as_str().map(Into::into) };
        }
        let list = |v: &Value| v.as_array().cloned().unwrap_or_default();
        let text = |name: &str| v[name].as_str().unwrap_or("").to_string();
        if let Some(kind) = v["came"].as_str() { return Said::Filled { kind: kind.into(), took: text("took") } }
        if let Some(kind) = v["empty"].as_str() { return Said::Empty { kind: kind.into(), took: text("took"), why: text("why"), after: text("after") } }
        if let Some(kind) = v["helped"].as_str() { return Said::Helped { kind: kind.into(), step: text("step") } }
        if let Some(kind) = v["showAgain"].as_str() { return Said::ShowAgain { kind: kind.into() } }
        if let Some(kind) = v["stuck"].as_str() { return Said::Stuck { kind: kind.into(), holds: v["holds"].as_str().map(Into::into) } }
        if v.get("shown").is_none() { return Said::Nothing }
        Said::Showing {
            kinds: list(&v["shown"]).iter().filter_map(|k| k.as_str().map(Into::into)).collect(),
            spots: v["spots"].as_array().map(|s| s.iter().map(|r| std::array::from_fn(|i| r[i].as_i64().unwrap_or(0) as i32)).collect()),
        }
    }

    fn request(self: &Arc<Self>, p: Value) {
        *self.busy.count.lock().unwrap_or_else(|e| e.into_inner()) += 1;
        /// Counted down also when the call panics.
        struct Done(Arc<Busy>);
        impl Drop for Done {
            fn drop(&mut self) { *self.0.count.lock().unwrap_or_else(|e| e.into_inner()) -= 1; self.0.idle.notify_all(); }
        }
        let done = Done(self.busy.clone());
        let this = self.clone();
        let op = p["op"].as_str().unwrap_or("").to_string();
        let lane = lane(&op);
        let job: Job = Box::new(move || {
            let _done = done;
            // A page that is never answered waits for good.
            let answer = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| this.answer(&op, &p["args"])))
                .unwrap_or_else(|_| { this.log.write(&format!("error [pages] {op} failed")); Err(format!("{op} failed. The app's log says why.")) });
            let words = match answer {
                Ok(data) => format!(r#"{{"name":"MAIN->CLIENT::woke-response","payload":{{"id":{},"ok":true,"data":{data}}}}}"#, p["id"]),
                Err(e) => event("MAIN->CLIENT::woke-response", json!({ "id": p["id"], "ok": false, "error": e })),
            };
            (this.say)(words);
        });
        let Some(lane) = lane else { woke_base::spawn("page call", job); return };
        let mut lanes = self.lanes.lock().unwrap_or_else(|e| e.into_inner());
        let to = lanes.entry(lane).or_insert_with(|| {
            let (to, jobs) = channel::<Job>();
            let _ = std::thread::Builder::new().name(lane.into()).spawn(move || for job in jobs { let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(job)); });
            to
        });
        let _ = to.send(job);
    }

    /// One call, answered as JSON text on this thread.
    pub fn answer(&self, op: &str, args: &Value) -> Result<String, String> {
        for part in self.parts() { if let Some(a) = part.answer_text(op, args) { return a } }
        if let Some(a) = self.own(op, args) { return a.map(|v| v.to_string()) }
        let mut missing = self.missing.lock().unwrap_or_else(|e| e.into_inner());
        if !missing.iter().any(|m| m == op) {
            missing.push(op.into());
            self.log.write(&format!("warn [pages] Nobody answers {op}"));
        }
        Err(format!("Not in the native app yet: {op}"))
    }
    /// The calls nobody answered so far.
    pub fn missing(&self) -> Vec<String> { self.missing.lock().unwrap_or_else(|e| e.into_inner()).clone() }

    fn own(&self, op: &str, args: &Value) -> Option<Result<Value, String>> {
        if let Some(a) = docs::answer(&self.o.kept, op, args).or_else(|| self.live.answer(op, args)).or_else(|| self.reports.answer(op, args)).or_else(|| self.atlas.answer(op, args)) { return Some(a) }
        Some(Ok(match op {
            "lab-layout-image" => return Some(lab::picture(&self.fetch, args["url"].as_str().unwrap_or("")).map(|p| json!(p))),
            "update-check" => updates::check(&self.fetch, &self.o.version),
            "rollback-state" | "rollback-start" | "rollback-cancel" | "rollback-undo-skip" => updates::rollback(&self.o.version),
            "perf-stats" => { desk::changed(); self.perf.snapshot() }
            "game-filter" => {
                let files = self.parts().iter().find_map(|p| p.answer("game-files", &Value::Null)).and_then(Result::ok).unwrap_or_default();
                game_filter(files["config"].as_str().and_then(|f| std::fs::read(f).ok()).map(|b| String::from_utf8_lossy(&b).into_owned()).as_deref())
            }
            // Until the crate that owns them is joined: what a page can start with.
            "game" => json!({ "game": if self.o.poe2 { "poe2" } else { "poe1" }, "choice": "auto" }),
            "draw-mode" => json!({ "gpu": true }),
            "personal-flag" => json!({ "on": false, "forced": false, "unlocked": false, "signedIn": false }),
            "hotkey-failures" => json!({ "failed": [] }),
            "game-binds" => json!([]),
            "path-stat" => {
                let at = args["path"].as_str().map(str::trim).filter(|p| !p.is_empty() && woke_made_up::may(std::path::Path::new(p))).and_then(|p| std::fs::metadata(p).ok());
                let modified = at.as_ref().and_then(|m| m.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs_f64() * 1000.);
                json!({ "exists": at.is_some(), "isDir": at.is_some_and(|m| m.is_dir()), "modified": modified })
            }
            _ => return None,
        }))
    }

    /// Waits for the answers under way, so quitting cuts no save short. False:
    /// they took longer than this.
    pub fn flush(&self, within: Duration) -> bool {
        let until = std::time::Instant::now() + within;
        let count = self.busy.count.lock().unwrap_or_else(|e| e.into_inner());
        let (count, late) = self.busy.idle.wait_timeout_while(count, within, |n| *n > 0).unwrap_or_else(|e| e.into_inner());
        drop(count);
        self.parts().iter().fold(!late.timed_out(), |ok, p| p.flush(until.saturating_duration_since(std::time::Instant::now())) && ok)
    }
}

/// The loot filter the game itself has selected, from its settings file, and
/// whether it loaded: null when it doesn't say.
fn game_filter(ini: Option<&str>) -> Value {
    let mut section = "";
    let (mut name, mut raw) = (None, None);
    for l in ini.unwrap_or("").trim_start_matches('\u{feff}').lines().map(str::trim) {
        if let Some(s) = l.strip_prefix('[').and_then(|s| s.strip_suffix(']')) { section = s; continue }
        let Some((k, v)) = l.split_once('=').filter(|_| section == "UI") else { continue };
        let v = v.trim().trim_matches('"');
        match k.trim() { "item_filter" => name = Some(v).filter(|v| !v.is_empty()), "item_filter_loaded_successfully" => raw = Some(v), _ => {} }
    }
    // It may write the name with or without its ending, in another case.
    let stem = |s: &str| { let s = s.to_lowercase(); s.strip_suffix(".filter").map(str::to_string).unwrap_or(s) };
    let loaded = raw.map(|r| r == "true" || !r.is_empty() && name.is_some_and(|n| stem(n) == stem(r)));
    json!({ "name": name, "loaded": loaded })
}

/// The page's X-Woke-Trade: "price-check;<item type>" or "other".
/// It runs what is in it and asks the app, and nothing else.
fn sites_page() -> Answer {
    let mut page = Answer::new(200, "text/html; charset=utf-8", include_str!("sites.html").into());
    page.headers.push("Content-Security-Policy: default-src 'none'; script-src 'unsafe-inline'; connect-src 'self'".into());
    page
}
fn asker(tag: Option<&str>) -> Asker {
    let (tool, kind) = tag.unwrap_or("").split_once(';').unwrap_or((tag.unwrap_or(""), ""));
    Asker { price_check: tool == "price-check", item: plain(kind).filter(|k| !k.is_empty()).map(|k| k.chars().take(60).collect()) }
}
/// "%20" and the like read; none when it isn't text.
fn plain(path: &str) -> Option<String> {
    let (mut bytes, mut rest) = (vec![], path.as_bytes());
    while let Some((&b, more)) = rest.split_first() {
        let hex = (b == b'%').then(|| more.get(..2)).flatten().and_then(|h| u8::from_str_radix(std::str::from_utf8(h).ok()?, 16).ok());
        rest = if hex.is_some() { &more[2..] } else { more };
        bytes.push(hex.unwrap_or(b));
    }
    String::from_utf8(bytes).ok()
}
/// A page's path as a file under `root`; none for one that leads out of it.
fn under(root: &Path, path: &str) -> Option<PathBuf> {
    let path = plain(path)?;
    let parts: Vec<&str> = path.split('/').filter(|p| !p.is_empty()).collect();
    if parts.iter().any(|p| p.contains(['\\', ':', '\0']) || p.chars().all(|c| c == '.')) { return None }
    Some(parts.iter().fold(root.to_path_buf(), |f, p| f.join(p)))
}
/// Settings as the page wrote them, and their text. Half an emoji (a name cut
/// at so many letters) goes out of the text too: others read it more strictly.
fn whole(text: &str) -> Option<(Value, String)> {
    if let Ok(v) = serde_json::from_str(text) { return Some((v, text.into())) }
    let text = js::halves_out(text);
    Some((serde_json::from_str(&text).ok()?, text))
}
fn file(root: &Path, path: &str) -> Answer {
    let kind = match path.rsplit('.').next().unwrap_or("") {
        "html" => "text/html; charset=utf-8", "js" => "text/javascript", "css" => "text/css", "json" => "application/json", "svg" => "image/svg+xml",
        "png" => "image/png", "webp" => "image/webp", "jpg" => "image/jpeg", "ico" => "image/x-icon", "woff2" => "font/woff2", "woff" => "font/woff",
        "wasm" => "application/wasm", "txt" => "text/plain; charset=utf-8", "mp3" => "audio/mpeg", "ogg" => "audio/ogg", "wav" => "audio/wav",
        _ => "application/octet-stream",
    };
    under(root, path).and_then(|f| std::fs::read(f).ok()).map_or_else(|| Answer::none(404), |body| Answer::new(200, kind, body))
}

/// Main's own messages, as the page expects them.
pub mod tell {
    use super::event;
    use serde_json::{Value, json};
    pub fn focus(overlay: bool, game: bool, by_key: bool) -> String { event("MAIN->OVERLAY::focus-change", json!({ "game": game, "overlay": overlay, "usingHotkey": by_key })) }
    pub fn changed(contents: &str) -> String { event("MAIN->CLIENT::config-changed", json!({ "contents": contents })) }
    /// Those of the app that the page works with beside it (app/src/held.rs). `had`: how many of
    /// the page's saves are in them; it puts back what the app hadn't heard. `nth`: it says when it
    /// has them. `from`: what it loaded with, for the first ones it gets.
    pub fn changed_after(contents: &str, had: u32, nth: u32, from: Option<&str>) -> String {
        let mut p = json!({ "contents": contents, "had": had, "nth": nth });
        if let Some(from) = from { p["from"] = from.into() }
        event("MAIN->CLIENT::config-changed", p)
    }
    /// Its own save, back to it.
    pub fn echo(contents: &str, had: u32) -> String { event("MAIN->CLIENT::config-changed", json!({ "contents": contents, "had": had })) }
    /// The app has this many of its saves.
    pub fn has(saves: u32) -> String { format!("!{{\"has\":{saves}}}") }
    /// May a new page take this one's place? `Said::Fresh` answers.
    pub fn fresh() -> String { r#"!{"fresh":true}"#.into() }
    /// Settings › Look, changed in the app: by name, null for one put back (setup/src/looks.rs).
    pub fn look(all: &Value) -> String { format!("!{all}") }
    /// Asks for the settings as the page has them; `Said::Flushed` follows the save.
    pub fn flush() -> String { event("MAIN->CLIENT::config-flush", Value::Null) }
    pub fn attached() -> String { event("MAIN->OVERLAY::overlay-attached", Value::Null) }
    /// False hides everything the page shows over the game (a loading screen).
    pub fn visible(on: bool) -> String { event("MAIN->OVERLAY::visibility", json!({ "isVisible": on })) }
    /// A hotkey of type trigger-event, or a tool's own.
    /// `focus`: with the overlay up, so a tool it opens gets the keyboard.
    pub fn action(target: &str, focus: bool) -> String { event("MAIN->CLIENT::widget-action", json!({ "target": target, "focusOverlay": focus })) }
    /// A hotkey of type copy-item, with the item under the mouse. `at`: the
    /// mouse in real pixels from the page's corner; `pressed_ms`: since the key.
    pub fn item(target: &str, clipboard: &str, at: [f64; 2], focus: bool, pressed_ms: f64) -> String {
        event("MAIN->CLIENT::item-text", json!({ "target": target, "clipboard": clipboard, "px": { "x": at[0], "y": at[1] }, "focusOverlay": focus, "pressedMs": pressed_ms }))
    }
    /// A line of the page's own that the game never got. `what`: "stash search" or
    /// "chat command". `busy`: the game was in front, but too many were waiting.
    /// `id`: the page's own name for it. One without gets a note there too, so the app never tells of it.
    pub fn chat_dropped(what: &str, text: &str, id: &str, busy: bool) -> String { event("MAIN->CLIENT::woke-event", json!({ "topic": "chat-dropped", "data": { "what": what, "text": text, "id": id, "busy": busy } })) }
    pub fn hide_exclusive() -> String { event("MAIN->OVERLAY::hide-exclusive-widget", Value::Null) }
}

fn settings_in(text: &Value) -> Option<Value> { text.as_str().and_then(whole).map(|w| w.0).filter(settings_shaped) }
/// The app writes into these, which only an object takes.
fn settings_shaped(v: &Value) -> bool { v.is_object() && v.get("woke").is_none_or(|w| w.is_object() || w.is_null()) }

#[cfg(test)]
mod tests {
    use super::*;
    struct NoDesk;
    impl Desk for NoDesk {
        fn open_link(&self, _: &str) -> Result<(), String> { Ok(()) }
        fn open_folder(&self, _: &std::path::Path) -> Result<(), String> { Ok(()) }
        fn copy(&self, _: &str) -> Result<(), String> { Ok(()) }
        fn system(&self) -> String { String::new() }
        fn player(&self) -> (Option<String>, Option<String>) { (None, None) }
        fn processes(&self) -> Vec<desk::Process> { vec![] }
    }
    /// The first calls take longest. "site" is a call that waits for the site.
    #[derive(Default)]
    struct Slow { done: Mutex<Vec<(String, u64)>>, site: Mutex<()> }
    impl Part for Slow {
        fn answer(&self, op: &str, args: &Value) -> Option<Result<Value, String>> {
            let n = args["n"].as_u64()?;
            if args["site"] == true { drop(self.site.lock().unwrap()) }
            std::thread::sleep(Duration::from_millis(20 - 2 * n.min(9)));
            self.done.lock().unwrap().push((op.into(), n));
            Some(Ok(Value::Null))
        }
    }
    #[test]
    fn saves_from_the_page_keep_their_order_and_none_waits_for_the_site() {
        const QUICK: [&str; 9] = ["stash-reader-config", "stash-tab-choice", "stash-tab-set-save", "stash-tab-set-delete", "experimental-set", "poe2-stash-sync-set", "poe2-stash-sync-pause", "poe2-sync-exclusions", "poe2-stash-history"];
        const SITE: [&str; 9] = ["personal-set", "stash-sign-in", "stash-sign-out", "stash-auth-status", "stash-reader-read", "stash-tab-list", "trade-history", "character-sync", "poe2-stash"];
        for poe2 in [false, true] {
            let kept = std::env::temp_dir().join(format!("woke-pages-lanes-{poe2}-{}", std::process::id()));
            let pages = Pages::new(Options {
                page: kept.clone(), kept, poe2, version: "0".into(), http: None, desk: Arc::new(NoDesk),
                config: Arc::new(|| Value::Null), ask_about_crashes: Box::new(|| false), log: None, perf: None, heard: Default::default(),
            }, Arc::new(|_| ()));
            let slow = Arc::new(Slow::default());
            pages.join(slow.clone());
            let ask = |op: &str, args: Value| { pages.hear(&json!({ "name": "CLIENT->MAIN::woke-request", "payload": { "id": 1, "op": op, "args": args } }).to_string()); };
            let waits = slow.site.lock().unwrap();
            for op in SITE { ask(op, json!({ "n": 0, "site": true })) }
            for n in 0..8 { for op in QUICK { ask(op, json!({ "n": n })) } }
            let until = std::time::Instant::now() + Duration::from_secs(10);
            while slow.done.lock().unwrap().len() < 8 * QUICK.len() {
                assert!(std::time::Instant::now() < until, "a quick call waits for the site");
                std::thread::sleep(Duration::from_millis(5));
            }
            drop(waits);
            assert!(pages.flush(Duration::from_secs(10)));
            let done = slow.done.lock().unwrap();
            for op in QUICK { assert_eq!(done.iter().filter(|d| d.0 == op).map(|d| d.1).collect::<Vec<_>>(), (0..8).collect::<Vec<_>>(), "{op}") }
            // One set chosen, then another tab picked: also between them.
            let stash: Vec<_> = done.iter().filter(|d| lane(&d.0) == Some("stash")).map(|d| d.1).collect();
            assert!(stash.is_sorted());
        }
        // Off, on: in that order too.
        assert_eq!(lane("personal-set"), Some("reader"));
        for op in &SITE[1..] { assert_eq!(lane(op), None, "{op}") }
    }
    #[test]
    fn the_next_page_knows_what_was_heard() {
        let kept = std::env::temp_dir().join(format!("woke-pages-heard-{}", std::process::id()));
        let heard = Heard::new();
        let page = |poe2| Pages::new(Options {
            page: kept.clone(), kept: kept.clone(), poe2, version: "0".into(), http: None, desk: Arc::new(NoDesk),
            config: Arc::new(|| Value::Null), ask_about_crashes: Box::new(|| false), log: None, perf: None, heard: heard.clone(),
        }, Arc::new(|_| ()));
        let gets = |p: &Pages| {
            let script = p.script(None, &[], &[], &[]);
            let words = script.split("window.wokeHeard = ").nth(1).unwrap().lines().next().unwrap().to_string();
            serde_json::from_str::<String>(&words).unwrap()
        };
        let first = page(false);
        assert!(serde_json::from_str::<Value>(&gets(&first)).unwrap()["from"].as_u64().unwrap() > 1_700_000_000_000);
        // What a buyer writes stays text, also when it looks like a place in the script.
        let words = json!({ "from": 5, "lines": [["@From \"x\": /*unsaved*/ /*looks*/[] </script>", 7]], "cards": [] }).to_string();
        assert_eq!(first.hear(&format!("!{}", json!({ "heard": words }))), Said::Nothing);
        for poe2 in [false, true] { assert_eq!(gets(&page(poe2)), words) }
    }
    #[test]
    fn a_window_that_stays_empty_is_told_with_its_cause() {
        let k = || "woke-map-mods".to_string();
        let kept = std::env::temp_dir().join("woke-pages-empty");
        let page = Pages::new(Options {
            page: kept.clone(), kept: kept.clone(), poe2: false, version: "0".into(), http: None, desk: Arc::new(NoDesk),
            config: Arc::new(|| Value::Null), ask_about_crashes: Box::new(|| false), log: None, perf: None, heard: Heard::new(),
        }, Arc::new(|_| ()));
        let said = |v: Value| page.hear(&format!("!{v}"));
        assert_eq!(said(json!({ "came": k(), "took": "t" })), Said::Filled { kind: k(), took: "t".into() });
        assert_eq!(said(json!({ "empty": k(), "took": "t", "why": "no frames" })), Said::Empty { kind: k(), took: "t".into(), why: "no frames".into(), after: String::new() });
        assert_eq!(said(json!({ "helped": k(), "step": "s" })), Said::Helped { kind: k(), step: "s".into() });
        assert_eq!(said(json!({ "showAgain": k() })), Said::ShowAgain { kind: k() });
        assert_eq!(said(json!({ "stuck": k(), "holds": null })), Said::Stuck { kind: k(), holds: None });
        assert_eq!(said(json!({ "search": "mirror", "typed": true })), Said::Search { text: "mirror".into(), typed: true });
        assert_eq!(said(json!({ "search": "" })), Said::Search { text: String::new(), typed: false });
        assert_eq!(said(json!({ "stuck": k(), "holds": "a site" })), Said::Stuck { kind: k(), holds: Some("a site".into()) });
    }
    #[test]
    fn files_stay_in_their_folder() {
        let at = |p: &str| under(Path::new("C:/page"), p);
        assert_eq!(at("/images/a%20b.png"), Some(PathBuf::from("C:/page").join("images").join("a b.png")));
        for bad in ["/../secret", "/a/%2e%2e/b", "/..%5Cb", "/C:/x", "/a%5C..%5Cb"] { assert_eq!(at(bad), None, "{bad}") }
    }
    #[test]
    fn only_known_sites_and_no_cookies() {
        use woke_net::http::{Headers, Response, Transport};
        struct Site;
        impl Transport for Site {
            fn send(&self, req: &Request) -> Result<Response, String> {
                Ok(Response { status: 200, headers: Headers::new([("Set-Cookie", "POESESSID=x"), ("Content-Type", "application/json")]), body: format!("{}{}", req.host, req.path).into_bytes() })
            }
        }
        let kept = std::env::temp_dir().join(format!("woke-pages-sites-{}", std::process::id()));
        let pages = Pages::new(Options {
            page: kept.clone(), kept, poe2: true, version: "0".into(), http: Some(woke_net::Client::on(Default::default(), Arc::new(Site), Default::default())), desk: Arc::new(NoDesk),
            config: Arc::new(|| Value::Null), ask_about_crashes: Box::new(|| false), log: None, perf: None, heard: Default::default(),
        }, Arc::new(|_| ()));
        let ask = |path: &str| pages.ask(&Ask { method: "GET".into(), path: path.into(), ..Ask::default() });
        let a = ask("/proxy/poe.ninja/api/data?x=1");
        assert_eq!((a.status, a.body), (200, b"poe.ninja/api/data?x=1".to_vec()));
        assert!(!a.headers.iter().any(|h| h.contains("POESESSID")) && a.headers.iter().any(|h| h.ends_with("sandbox")));
        assert_eq!((ask("/proxy/example.com/").status, ask("/proxy/www.pathofexile.com/api/trade/data/leagues").status), (403, 200));
    }
    #[test]
    fn a_line_for_the_game_as_the_page_asks_for_it() {
        let kept = std::env::temp_dir().join(format!("woke-pages-lines-{}", std::process::id()));
        let pages = Pages::new(Options {
            page: kept.clone(), kept, poe2: false, version: "0".into(), http: None, desk: Arc::new(NoDesk),
            config: Arc::new(|| Value::Null), ask_about_crashes: Box::new(|| false), log: None, perf: None, heard: Default::default(),
        }, Arc::new(|_| ()));
        let said = |p: Value| pages.hear(&json!({ "name": "CLIENT->MAIN::user-action", "payload": p }).to_string());
        let Said::Chat { text, at_once, id, version } = said(json!({ "action": "paste-in-chat", "text": "/itemfilter woke", "immediate": true, "id": "filter-reload", "version": "1a" })) else { panic!() };
        assert_eq!((text.as_str(), at_once, id.as_deref(), version.as_deref()), ("/itemfilter woke", true, Some("filter-reload"), Some("1a")));
        assert!(matches!(said(json!({ "action": "paste-in-chat", "text": "/hideout" })), Said::Chat { at_once: false, id: None, version: None, .. }));
        assert!(matches!(said(json!({ "action": "stash-search", "text": "life" })), Said::StashSearch(t) if t == "life"));
        // The page cuts a name between the two halves of an emoji.
        assert!(matches!(pages.hear(r#"{"name":"CLIENT->MAIN::user-action","payload":{"action":"stash-search","text":"a\ud83d"}}"#), Said::StashSearch(t) if t == "a\u{fffd}"));
        let Said::Save { value, text, .. } = pages.hear(r#"{"name":"CLIENT->MAIN::save-config","payload":{"contents":"{\"a\":\"b\\ud83d\"}"}}"#) else { panic!("not saved") };
        let seen = |more: &str| match pages.hear(&format!(r#"{{"name":"CLIENT->MAIN::save-config","payload":{{"contents":"{{}}"{more}}}}}"#)) { Said::Save { seen, .. } => seen, _ => panic!("not saved") };
        assert_eq!((seen(""), seen(r#","quiet":true,"seen":3"#)), (0, 3));
        let had = |more: &str| match pages.hear(&format!(r#"{{"name":"CLIENT->MAIN::save-config","payload":{{"contents":"{{}}"{more}}}}}"#)) { Said::Save { had, .. } => had, _ => panic!("not saved") };
        assert_eq!([had(""), had(r#","had":null"#), had(r#","had":"[]""#), had(r#","had":"{\"a\":1}""#)], [None, None, None, Some(json!({ "a": 1 }))]);
        assert_eq!((value, text.as_str()), (json!({ "a": "b\u{fffd}" }), r#"{"a":"b\ufffd"}"#));
    }
    /// A page's words, whatever they are: nothing done, and nothing breaks.
    #[test]
    fn words_that_make_no_sense() {
        let kept = std::env::temp_dir().join(format!("woke-pages-words-{}", std::process::id()));
        let pages = Pages::new(Options {
            page: kept.clone(), kept, poe2: false, version: "0".into(), http: None, desk: Arc::new(NoDesk),
            config: Arc::new(|| Value::Null), ask_about_crashes: Box::new(|| false), log: None, perf: None, heard: Default::default(),
        }, Arc::new(|_| ()));
        // As the settings, too: the app writes into those.
        let save = |c: &str| pages.hear(&json!({ "name": "CLIENT->MAIN::save-config", "payload": { "contents": c } }).to_string());
        for odd in ["[]", r#"["payload"]"#, "1", "1.5", r#""x""#, "true", "null", "{}", "", "{", r#"{"name":1,"payload":[]}"#] {
            assert!(matches!(pages.hear(odd), Said::Nothing), "{odd}");
            assert!(matches!(pages.hear(&format!("!{odd}")), Said::Nothing), "!{odd}");
            assert!(matches!(pages.hear(&format!(r#"!{{"site":{odd}}}"#)), Said::Nothing), "site {odd}");
            if !odd.starts_with('{') { assert!(matches!(save(odd), Said::Nothing), "save {odd}") }
        }
        assert!(matches!(save(r#"{"woke":"x"}"#), Said::Nothing));
        for good in ["{}", r#"{"woke":{}}"#, r#"{"woke":null}"#] { assert!(matches!(save(good), Said::Save { .. }), "{good}") }
    }
    /// What it says, and what it is told: testing/e2e/native-sites-page.spec.ts.
    #[test]
    fn the_page_for_sites_is_served_and_understood() {
        let kept = std::env::temp_dir().join(format!("woke-pages-sites-{}", std::process::id()));
        let pages = Pages::new(Options {
            page: kept.clone(), kept, poe2: false, version: "0".into(), http: None, desk: Arc::new(NoDesk),
            config: Arc::new(|| Value::Null), ask_about_crashes: Box::new(|| false), log: None, perf: None, heard: Default::default(),
        }, Arc::new(|_| ()));
        let ask = |method: &str, path: &str| pages.ask(&Ask { method: method.into(), path: path.into(), headers: vec![], body: vec![] });
        let page = ask("GET", SITES_PAGE);
        assert_eq!((page.status, page.body.as_slice()), (200, include_bytes!("sites.html").as_slice()));
        assert!(page.headers.iter().any(|h| h.starts_with("Content-Security-Policy: default-src 'none';")), "{:?}", page.headers);
        assert_eq!(ask("POST", SITES_PAGE).status, 405);
        assert!(matches!(pages.hear(r#"{"name":"CLIENT->MAIN::used-recently","payload":null}"#), Said::Ready));
        assert!(matches!(pages.hear(r#"{"name":"CLIENT->MAIN::config-flushed","payload":null}"#), Said::Flushed));
        assert!(matches!(pages.hear(r#"!{"fresh":true,"holds":null}"#), Said::Fresh { holds: None }));
        assert_eq!((tell::flush().as_str(), tell::fresh().as_str()), (r#"{"name":"MAIN->CLIENT::config-flush","payload":null}"#, r#"!{"fresh":true}"#));
    }
    /// The setup window's saves begin with a call the app watches: with no answer to it
    /// none was made, and Finish left the window open.
    #[test]
    fn a_watched_call_is_answered() {
        struct Two;
        impl Part for Two {
            fn answer(&self, op: &str, _: &Value) -> Option<Result<Value, String>> { matches!(op, "one" | "two").then(|| Ok(json!(op))) }
            fn answer_text(&self, op: &str, _: &Value) -> Option<Result<String, String>> { (op == "two").then(|| Ok("as text".into())) }
        }
        let kept = std::env::temp_dir().join(format!("woke-pages-watched-{}", std::process::id()));
        let pages = Pages::new(Options {
            page: kept.clone(), kept, poe2: false, version: "0".into(), http: None, desk: Arc::new(NoDesk),
            config: Arc::new(|| Value::Null), ask_about_crashes: Box::new(|| false), log: None, perf: None, heard: Default::default(),
        }, Arc::new(|_| ()));
        let (seen, saw) = std::sync::mpsc::channel();
        pages.join(Arc::new(Watched { part: Two, op: "one", look: move |v: Option<&Value>| seen.send(v.cloned()).unwrap() }));
        assert_eq!(pages.answer("one", &Value::Null), Ok(r#""one""#.into()));
        assert_eq!(pages.answer("two", &Value::Null), Ok("as text".into()));
        assert!(pages.answer("three", &Value::Null).is_err());
        assert_eq!(saw.try_iter().collect::<Vec<_>>(), [None, Some(json!("one"))]);
    }
    #[test]
    fn the_games_own_filter() {
        let of = |s: &str| game_filter(Some(s));
        assert_eq!(of("\u{feff}[UI]\r\nitem_filter=Mine.filter\r\nitem_filter_loaded_successfully=mine\r\n"), json!({ "name": "Mine.filter", "loaded": true }));
        assert_eq!(of("[UI]\nitem_filter=Mine\nitem_filter_loaded_successfully=true"), json!({ "name": "Mine", "loaded": true }));
        assert_eq!(of("[UI]\nitem_filter=Mine\nitem_filter_loaded_successfully="), json!({ "name": "Mine", "loaded": false }));
        assert_eq!(of("[DISPLAY]\nitem_filter=Mine"), json!({ "name": null, "loaded": null }));
        assert_eq!(game_filter(None), json!({ "name": null, "loaded": null }));
    }
}
