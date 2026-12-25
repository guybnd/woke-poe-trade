//! The native app behind one of today's pages, for testing/e2e/native-setup.spec.ts:
//! the real settings, setup and page calls, joined as crates/app/src/host.rs
//! joins them, with a made-up desk. Lines of JSON in and out; the test's browser
//! has the page. `native`: what the app's own parts read from the settings.
use serde_json::{Value, json};
use std::io::{BufRead, Write};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use woke_choices::{Choices, Ticks};
use woke_pages::{Pages, Part, Said, Watched};
use woke_setup::held::Held;
use woke_setup::{Desk, Events, Places, Setup, game};

fn out(v: Value) {
    let mut o = std::io::stdout().lock();
    let _ = writeln!(o, "{v}").and_then(|_| o.flush());
}
struct Page;
impl Events for Page {
    fn send(&self, name: &str, payload: Value) { out(json!({ "say": woke_pages::event(name, payload) })) }
    fn log(&self, line: &str) { out(json!({ "log": line })) }
}
struct Fake { kept: PathBuf, login: Mutex<bool> }
impl Desk for Fake {
    fn places(&self) -> Places { Places { documents: self.kept.join("Documents"), home: self.kept.join("home") } }
    fn open_setup(&self) -> bool { out(json!({ "desk": "open setup" })); true }
    fn close_setup(&self) { out(json!({ "desk": "close setup" })) }
    fn can_restart(&self) -> bool { true }
    fn restart(&self) { out(json!({ "desk": "restart" })) }
    fn opens_at_login(&self) -> Option<bool> { Some(*self.login.lock().unwrap()) }
    fn set_opens_at_login(&self, on: bool) { *self.login.lock().unwrap() = on; out(json!({ "desk": format!("start with Windows: {on}") })) }
    fn version(&self) -> String { "0.0.0-test".into() }
}
struct Settings(Arc<Setup>);
impl Part for Settings {
    fn answer(&self, op: &str, args: &Value) -> Option<Result<Value, String>> { self.0.answer(op, args) }
    fn event(&self, name: &str, payload: &Value) -> bool {
        if name == "CLIENT->MAIN::update-host-config" { self.0.event(name, payload); }
        false
    }
}
/// The logs crates/background would find on the disk.
struct Logs(Value);
impl Part for Logs {
    fn answer(&self, op: &str, args: &Value) -> Option<Result<Value, String>> { (op == "setup-game-logs").then(|| Ok(self.0[args["game"].as_str().unwrap_or("poe1")].clone())) }
}
struct Paper;
impl woke_pages::desk::Desk for Paper {
    fn open_link(&self, _: &str) -> Result<(), String> { Ok(()) }
    fn open_folder(&self, _: &std::path::Path) -> Result<(), String> { Ok(()) }
    fn copy(&self, _: &str) -> Result<(), String> { Ok(()) }
    fn system(&self) -> String { "test".into() }
    fn player(&self) -> (Option<String>, Option<String>) { (None, None) }
    fn processes(&self) -> Vec<woke_pages::desk::Process> { vec![woke_pages::desk::Process { kind: "App", id: 1, busy_ms: 10., memory: 50 << 20 }] }
}

/// What a check, the hotkeys and the prices go by.
fn native(setup: &Setup, looks: &Value) -> Value {
    let look = woke_ui::look::Look::read(|k| looks[k].as_str());
    let v = setup.settings();
    let seen = |poe2: bool| {
        let c = Choices::read(&v, poe2);
        let l = woke_choices::league(&v, poe2);
        let game = if poe2 { woke_settings::Game::Poe2 } else { woke_settings::Game::Poe1 };
        let keys: Vec<Value> = woke_settings::Settings::new(game, (*v).clone()).shortcuts().iter().map(|s| json!([s.shortcut, format!("{:?}", s.action)])).collect();
        json!({ "league": l.league_id, "listed": l.list, "account": c.account, "autoSearch": c.auto_search, "latency": c.latency, "unit": woke_choices::unit(&v, poe2), "ticks": format!("{:?}", Ticks::read(&v)), "keys": keys })
    };
    json!({ "poe1": seen(false), "poe2": seen(true), "restoreClipboard": v["restoreClipboard"], "logKeys": v["logKeys"], "setupDone": v["woke"]["setupDone"], "prefs": setup.prefs(), "value": *v,
        "look": { "ui": look.ui_size, "text": look.text, "panel": look.panel_size, "opacity": look.opacity, "compact": look.compact, "colors": look.colors.is_some(), "check": look.check_zoom(v["fontSize"].as_f64().unwrap_or(16.)) } })
}

fn main() {
    let mut now: Option<(Arc<Setup>, Arc<Pages>)> = None;
    // What the setup window holds, as crates/app/src/host.rs keeps it.
    let held = Arc::new(Mutex::new(Held::new(Arc::default())));
    let (mut looks, mut setup_window) = (Value::Null, false);
    for line in std::io::stdin().lock().lines() {
        let m: Value = serde_json::from_str(&line.unwrap()).unwrap();
        if let Some(s) = m.get("start") {
            let kept = PathBuf::from(s["kept"].as_str().unwrap());
            let setup = Setup::new(&kept, Arc::new(Fake { kept: kept.clone(), login: Mutex::default() }), Arc::new(Page));
            let game = game::of_id(s["game"].as_str().unwrap()).unwrap();
            setup.playing(game);
            let config = setup.clone();
            let pages = Pages::new(woke_pages::Options {
                page: s["page"].as_str().unwrap().into(), kept, poe2: game == woke_setup::Game::Poe2, version: "0.0.0-test".into(), http: None, desk: Arc::new(Paper),
                config: Arc::new(move || json!({ "version": "0.0.0-test", "updater": woke_pages::updater(), "contents": config.settings().to_string(), "configNotice": config.notice() })),
                ask_about_crashes: Box::new(|| true), log: None, perf: None, heard: Default::default(),
            }, Arc::new(|words| out(json!({ "say": words }))));
            *held.lock().unwrap() = Held::new(setup.settings());
            let has = held.clone();
            pages.join(Arc::new(Watched { part: Settings(setup.clone()), op: "config-fresh", look: move |v: Option<&Value>| has.lock().unwrap().begins(v) }));
            pages.join(Arc::new(Logs(s["logs"].clone())));
            pages.perf.watch(Arc::new(Paper));
            pages.perf.mark("overlay window created");
            let script = format!("{}\n{}", setup.page_script().unwrap_or_default(), pages.script(None, &["menu", "price-check", "woke-loot-filter", "notices"], &[], &woke_ui::look::KEYS));
            out(json!({ "ready": { "script": script, "wantsSetup": setup.wants_setup(false) } }));
            now = Some((setup, pages));
            continue;
        }
        let (setup, pages) = now.clone().expect("started");
        if let Some(words) = m["hear"].as_str() {
            match pages.hear(words) {
                Said::Save { value, text, temporary: false, quiet, .. } if setup_window => {
                    if let Some(back) = held.lock().unwrap().saved(&setup, value, &text, quiet) { out(json!({ "say": woke_pages::tell::changed(&back) })) }
                }
                Said::Save { text, temporary, quiet, .. } => { setup.replace(&text, temporary, quiet); }
                Said::Flushed => { setup.event("CLIENT->MAIN::config-flushed", &Value::Null); }
                Said::Ready => out(json!({ "desk": "page ready" })),
                Said::Look(all, _) => looks = all,
                Said::Restart => out(json!({ "desk": "restart" })),
                _ => {}
            }
        } else if m.get("ask").is_some() {
            std::thread::spawn(move || {
                let text = |k: &str| m["ask"][k].as_str().unwrap_or("").to_string();
                let got = pages.ask(&woke_pages::Ask { method: text("method"), path: text("path"), headers: vec![], body: text("body").into_bytes() });
                out(json!({ "reply": { "id": m["ask"]["id"], "status": got.status, "headers": got.headers, "body": String::from_utf8_lossy(&got.body) } }));
            });
        } else if let Some(size) = m.get("overlaySaves") {
            // The native windows save something of their own beside the setup window.
            setup.save_with(|now| { let mut v = (**now).clone(); v["fontSize"] = size.clone(); v });
            if let Some(news) = held.lock().unwrap().news(&setup.settings()) { out(json!({ "say": woke_pages::tell::changed(&news) })) }
        } else if m.get("native").is_some() {
            out(json!({ "native": native(&setup, &looks) }));
        } else if m.get("open").is_some() {
            setup_window = true;
            setup.open_setup();
        } else if m.get("closed").is_some() {
            setup.setup_closed(false);
            out(json!({ "desk": "setup closed" }));
        } else if m.get("quit").is_some() {
            std::thread::spawn(move || { setup.before_quit(); std::process::exit(0) });
        }
    }
}
