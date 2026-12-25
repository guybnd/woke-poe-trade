//! All of the native side the pages talk to, with a made-up desktop, game and
//! network around it: lines of JSON on stdin and stdout. bridge.ts is the
//! other end. One process is one start of the app.
#[cfg(feature = "heap")]
mod heap;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, LazyLock, Mutex, OnceLock, RwLock};
use std::time::Duration;
use woke_background::{Background, Login, PcClock, SignIn, Signed, Tool, TradeKind};
use woke_net::client::{Client, ClientOptions, SystemClock, Trade, Watch};
use woke_net::http::{Headers, Request, Response, Transport};
use woke_net::session::{Account, read_account};
use woke_pages::desk::{Desk, Process};
use woke_pages::{Ask, Options, Pages, Part};
use woke_pob::Pob;
use woke_screen::{Image, Input, Key, Rect, Screen};
use woke_setup::Setup;

fn say(v: Value) { line(v.to_string()) }
fn line(text: String) {
    let mut out = std::io::stdout().lock();
    let _ = out.write_all(text.as_bytes()).and_then(|_| out.write_all(b"\n")).and_then(|_| out.flush());
}
fn page(text: String) { say(json!({ "say": text })) }
fn log(text: &str) { say(json!({ "log": text })) }
fn event(name: &str, payload: Value) { page(woke_pages::event(name, payload)) }
fn shell(op: &str, target: &str) { say(json!({ "shell": { "op": op, "target": target } })) }

// ---- the network: asked of the test ----

static ASKED: LazyLock<Mutex<(u64, HashMap<u64, Sender<Value>>)>> = LazyLock::new(Mutex::default);
/// `signed`: main's own calls in today's app, which carry the login.
struct Net { signed: bool }
impl Transport for Net {
    fn send(&self, req: &Request) -> Result<Response, String> {
        let (tell, reply) = channel();
        let id = {
            let mut a = ASKED.lock().unwrap();
            a.0 += 1;
            let id = a.0;
            a.1.insert(id, tell);
            id
        };
        say(json!({ "request": { "id": id, "signed": self.signed, "method": if req.body.is_some() { "POST" } else { "GET" }, "host": req.host, "path": req.path, "body": req.body } }));
        let r = reply.recv().map_err(|e| e.to_string())?;
        if let Some(e) = r["error"].as_str() { return Err(e.into()) }
        let headers = Headers::new(r["headers"].as_object().into_iter().flatten().map(|(k, v)| (k, v.as_str().unwrap_or(""))));
        Ok(Response { status: r["status"].as_u64().unwrap() as u16, headers, body: bytes(&r["body"]) })
    }
}
/// Bytes travel as text, a character each.
fn bytes(v: &Value) -> Vec<u8> { v.as_str().unwrap_or("").chars().map(|c| c as u32 as u8).collect() }

struct SignInWindow;
impl Login for SignInWindow {
    fn sign_in(&self) -> SignIn {
        match (Net { signed: true }).send(&Request::get("www.pathofexile.com", "/my-account")).map(|r| read_account(r.status, &String::from_utf8_lossy(&r.body))) {
            Ok(Account::In(name)) => SignIn::As(name),
            _ => SignIn::Closed,
        }
    }
    fn close(&self) {}
    fn sign_out(&self) {}
}

// ---- the desktop ----

struct Pc { home: PathBuf }
impl Desk for Pc {
    fn open_link(&self, url: &str) -> Result<(), String> { shell("openExternal", url); Ok(()) }
    fn open_folder(&self, folder: &Path) -> Result<(), String> { shell("openPath", &folder.to_string_lossy()); Ok(()) }
    fn copy(&self, text: &str) -> Result<(), String> { say(json!({ "copy": text })); Ok(()) }
    fn system(&self) -> String { "Windows 10.0.0 x64".into() }
    fn player(&self) -> (Option<String>, Option<String>) { (None, None) }
    fn processes(&self) -> Vec<Process> { vec![Process { kind: "App", id: std::process::id(), busy_ms: 10., memory: 50 << 20 }] }
}
impl woke_pob::launch::Desk for Pc {
    fn documents(&self) -> PathBuf { self.home.join("Documents") }
    fn programs(&self) -> Vec<PathBuf> { vec![self.home.join("appData")] }
    fn command(&self, _: &str) -> Option<String> { None }
    fn show(&self, file: &Path) { shell("showItemInFolder", &file.to_string_lossy()) }
    fn trash(&self, file: &Path) -> Result<(), String> { shell("trashItem", &file.to_string_lossy()); std::fs::remove_file(file).map_err(|e| e.to_string()) }
    fn start(&self, exe: &Path) -> Result<(), String> { shell("start", &exe.to_string_lossy()); Ok(()) }
}
static LOG: OnceLock<Arc<Background>> = OnceLock::new();
impl woke_setup::Desk for Pc {
    fn places(&self) -> woke_setup::Places { woke_setup::Places { documents: self.home.join("Documents"), home: self.home.join("home") } }
    fn game_log(&self) -> Option<String> { LOG.get()?.log_path() }
    fn open_setup(&self) -> bool { shell("setup", "open"); true }
    fn can_restart(&self) -> bool { true }
    fn restart(&self) { shell("app", "restart") }
    fn version(&self) -> String { "0.0.0-test".into() }
}
struct Page;
impl woke_setup::Events for Page {
    fn send(&self, name: &str, payload: Value) { event(name, payload) }
    fn log(&self, line: &str) { log(line) }
}
impl woke_background::Events for Page {
    fn send(&self, name: &str, payload: Value) { event(name, payload) }
    fn show_file(&self, file: &Path) { shell("showItemInFolder", &file.to_string_lossy()) }
    fn log(&self, line: &str) { log(line) }
}

// ---- the game ----

#[derive(Default)]
struct World { bounds: Rect, focused: bool, cursor: (i32, i32), screen: Option<Image> }
static WORLD: LazyLock<RwLock<World>> = LazyLock::new(RwLock::default);
struct Game;
impl woke_screen::Game for Game {
    fn bounds(&self) -> Option<Rect> { Some(WORLD.read().unwrap().bounds).filter(|b| b.w > 0) }
    fn active(&self) -> bool { true }
    fn focused(&self) -> bool { WORLD.read().unwrap().focused }
    fn cursor(&self) -> (i32, i32) { WORLD.read().unwrap().cursor }
    fn shot(&self, part: Rect) -> Result<Image, String> {
        let w = WORLD.read().unwrap();
        Ok(match &w.screen { Some(s) => s.crop(part), None => Image { w: part.w, h: part.h, data: vec![0; (part.w * part.h * 4) as usize].into() } })
    }
}
fn picture(file: &str) -> Option<Image> {
    let img = image::open(file).ok()?.into_rgba8();
    let (w, h) = (img.width() as i32, img.height() as i32);
    let mut data = img.into_raw();
    for p in data.as_chunks_mut::<4>().0 { p.swap(0, 2) }
    Some(Image { w, h, data: data.into() })
}

// ---- the parts ----

struct Settings(Arc<Setup>);
impl Part for Settings {
    fn answer(&self, op: &str, args: &Value) -> Option<Result<Value, String>> { self.0.answer(op, args) }
    fn event(&self, name: &str, p: &Value) -> bool { self.0.event(name, p) }
    fn flush(&self, _: Duration) -> bool { self.0.store_flushed(); true }
}
struct Behind(Arc<Background>);
impl Part for Behind {
    fn answer(&self, op: &str, args: &Value) -> Option<Result<Value, String>> { self.0.answer(op, args) }
    fn answer_text(&self, op: &str, args: &Value) -> Option<Result<String, String>> { self.0.answer_text(op, args) }
    fn event(&self, name: &str, p: &Value) -> bool {
        if name == "CLIENT->MAIN::update-host-config" { self.0.config(p) }
        false
    }
    fn flush(&self, within: Duration) -> bool { self.0.flush(within) }
}
struct Builds(Pob);
impl Part for Builds { fn answer(&self, op: &str, args: &Value) -> Option<Result<Value, String>> { self.0.answer(op, args) } }
struct Eyes(Arc<Screen>);
impl Part for Eyes { fn answer(&self, op: &str, args: &Value) -> Option<Result<Value, String>> { self.0.answer(op, args) } }
struct Count(Arc<Background>);
impl Watch for Count {
    fn started(&self) -> u64 { self.0.trade_started() }
    fn ended(&self, token: u64, reply: Option<(Trade, u16, &Headers)>, price_check: bool, item: Option<&str>) {
        let kind = |t| match t { Trade::Search => TradeKind::Search, Trade::Fetch => TradeKind::Fetch, _ => TradeKind::Other };
        self.0.trade_ended(token, reply.map(|(t, s, h)| (kind(t), s, h)), if price_check { Tool::PriceCheck } else { Tool::Other }, item);
    }
}

/// `tool-memory.measure.ts` puts a name in the folder's file `ask`: who holds the memory goes to a
/// file of that name, and `ask` goes.
#[cfg(feature = "heap")]
fn holders() {
    let Some(dir) = std::env::var_os("WOKE_HEAP_OUT").map(PathBuf::from) else { return };
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_millis(100));
        let Ok(name) = std::fs::read_to_string(dir.join("ask")) else { continue };
        if name.is_empty() { continue }
        let _ = std::fs::write(dir.join(format!("{name}.txt")), heap::list(&name));
        let _ = std::fs::remove_file(dir.join("ask"));
    });
}

fn main() {
    #[cfg(feature = "heap")]
    holders();
    let mut lines = std::io::stdin().lock().lines().map(|l| woke_background::parse(l.unwrap().as_bytes()).unwrap());
    let start = lines.next().expect("the start");
    let text = |k: &str| start[k].as_str().unwrap().to_string();
    let poe2 = start["poe2"] == true;
    let kept = PathBuf::from(text("kept"));
    let desk = Arc::new(Pc { home: kept.clone() });

    let setup = Setup::new(&kept, desk.clone(), Arc::new(Page));
    setup.start(&[if poe2 { woke_setup::Game::Poe2 } else { woke_setup::Game::Poe1 }]);
    let options = ClientOptions::default();
    let http = Client::with(options, Box::new(Net { signed: false }), Box::new(SystemClock::default()));
    let behind = Arc::new(Background::new(kept.clone(), if poe2 { woke_background::Game::Poe2 } else { woke_background::Game::Poe1 }, Arc::new(Page))
        .signed(Signed { transport: Arc::new(Net { signed: true }), login: Arc::new(SignInWindow), clock: Arc::new(PcClock) }));
    let _ = LOG.set(behind.clone());
    behind.start();
    http.watch(Arc::new(Count(behind.clone())));
    let icons = |url: &str| {
        let url = url.strip_prefix("https://").ok_or("Not a web address")?;
        let (host, path) = url.split_at(url.find('/').unwrap_or(url.len()));
        (Net { signed: true }).send(&Request::get(host, path)).map(|r| r.body)
    };
    let screen = Arc::new(Screen::new(Arc::new(Game), Arc::new(event), text("model"), Some(Arc::new(icons))));
    let state = setup.clone();
    let pages = Pages::new(Options {
        page: text("page").into(), kept: kept.clone(), poe2, version: "0.0.0-test".into(), http: Some(http), desk: desk.clone(),
        config: Arc::new(move || state.host_state(woke_pages::updater())), ask_about_crashes: Box::new(|| true), log: None, perf: None, heard: Default::default(),
    }, Arc::new(page));
    pages.join(Arc::new(Settings(setup.clone())));
    pages.join(Arc::new(Behind(behind.clone())));
    pages.join(Arc::new(Builds(Pob::new(poe2, desk, Some(Arc::new(Net { signed: true }))))));
    pages.join(Arc::new(Eyes(screen.clone())));
    say(json!({ "ready": true, "script": pages.script(start["key"].as_str(), &[], &[]) }));

    for m in lines {
        if let Some(words) = m["hear"].as_str() {
            let said = pages.hear(words);
            if said != woke_pages::Said::Nothing { say(json!({ "said": format!("{said:?}").chars().take(300).collect::<String>() })) }
        } else if let Some(r) = m.get("reply") {
            if let Some(tell) = ASKED.lock().unwrap().1.remove(&r["id"].as_u64().unwrap()) { let _ = tell.send(r.clone()); }
        } else if let Some(a) = m.get("ask") {
            let (a, pages) = (a.clone(), pages.clone());
            std::thread::spawn(move || {
                let headers = a["headers"].as_object().into_iter().flatten().map(|(k, v)| (k.clone(), v.as_str().unwrap_or("").to_string())).collect();
                let got = pages.ask(&Ask { method: a["method"].as_str().unwrap().into(), path: a["path"].as_str().unwrap().into(), headers, body: bytes(&a["body"]) });
                say(json!({ "answer": { "id": a["id"], "status": got.status, "headers": got.headers, "body": got.body.iter().map(|b| *b as char).collect::<String>() } }));
            });
        } else if let Some(w) = m.get("world") {
            let mut world = WORLD.write().unwrap();
            let n = |k: &str| w[k].as_i64().unwrap() as i32;
            world.bounds = Rect { x: n("x"), y: n("y"), w: n("w"), h: n("h") };
            world.focused = w["focused"] == true;
            world.cursor = (n("cx"), n("cy"));
            if let Some(f) = w["screen"].as_str() { world.screen = picture(f) }
        } else if let Some(i) = m.get("input") {
            let (x, y, button) = (i["x"].as_i64().unwrap_or(0) as i32, i["y"].as_i64().unwrap_or(0) as i32, i["button"].as_u64().unwrap_or(0) as u8);
            WORLD.write().unwrap().cursor = (x, y);
            screen.input(match i["kind"].as_str().unwrap() { "down" => Input::Down { button, x, y }, "up" => Input::Up { button, x, y }, "esc" => Input::Key { key: Key::Esc, held: false }, "key" => Input::Key { key: Key::Other, held: false }, _ => Input::Move { x, y } });
        } else if m.get("flush").is_some() {
            let done = pages.flush(Duration::from_secs(10));
            say(json!({ "flushed": done, "missing": pages.missing() }));
        }
    }
    pages.flush(Duration::from_secs(5));
}
