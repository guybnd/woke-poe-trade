//! This crate's side of the comparison with today's app: commands come in on
//! stdin as JSON lines; answers, messages for the page, log lines and what was
//! asked of the desktop go out on stdout. goldens/setup/today.ts is the other side.
use serde_json::{Value, json};
use std::collections::VecDeque;
use std::io::{BufRead, Write};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use woke_setup::{Ask, Desk, Events, Places, Setup, What, files, game};

fn say(name: &str, payload: Value) {
    let line = json!({ "name": name, "payload": payload }).to_string();
    let mut out = std::io::stdout().lock();
    let _ = out.write_all(line.as_bytes()).and_then(|_| out.write_all(b"\n")).and_then(|_| out.flush());
}

struct Page;
impl Events for Page {
    fn send(&self, name: &str, payload: Value) {
        say(name, payload);
    }
    fn log(&self, line: &str) {
        say("log", line.into());
    }
}

struct Fake {
    kept: PathBuf,
    packaged: bool,
    answers: Mutex<VecDeque<Value>>,
    login: Mutex<bool>,
    open: Mutex<bool>,
}
impl Desk for Fake {
    fn pick(&self, ask: &Ask) -> Option<PathBuf> {
        let what = match ask.what {
            What::File => "file",
            What::Folder => "folder",
            What::Save => "save",
        };
        say("desk", json!({ "pick": what, "title": ask.title, "start": ask.start, "kinds": ask.kinds }));
        self.answers.lock().unwrap().pop_front()?.as_str().map(PathBuf::from)
    }
    fn places(&self) -> Places {
        Places { documents: self.kept.join("Documents"), home: self.kept.join("home") }
    }
    fn open_setup(&self) -> bool {
        let new = !std::mem::replace(&mut *self.open.lock().unwrap(), true);
        say("desk", if new { "open setup".into() } else { "focus setup".into() });
        new
    }
    fn close_setup(&self) {
        *self.open.lock().unwrap() = false;
        say("desk", "close setup".into());
    }
    fn can_restart(&self) -> bool {
        self.packaged
    }
    fn restart(&self) {
        say("desk", "restart".into());
    }
    fn auto_update(&self, on: bool) {
        say("desk", json!({ "autoUpdate": on }));
    }
    fn update_while_playing(&self, _: bool) {
        say("desk", "refresh update".into());
    }
    fn opens_at_login(&self) -> Option<bool> {
        // Today's app can only on Windows.
        (self.packaged && cfg!(windows)).then(|| *self.login.lock().unwrap())
    }
    fn set_opens_at_login(&self, on: bool) {
        *self.login.lock().unwrap() = on;
        say("desk", json!({ "openAtLogin": on }));
    }
    fn can_update(&self) -> bool {
        self.packaged
    }
    fn version(&self) -> String {
        "0.0.0-test".into()
    }
}

fn main() {
    let mut now: Option<(Arc<Setup>, Arc<Fake>)> = None;
    for line in std::io::stdin().lock().lines() {
        let m = files::parse(&line.unwrap()).unwrap();
        if let Some(s) = m.get("start") {
            let kept = PathBuf::from(s["kept"].as_str().unwrap());
            let desk = Arc::new(Fake { kept: kept.clone(), packaged: s["packaged"] == true, answers: Mutex::default(), login: Mutex::default(), open: Mutex::default() });
            let app = Setup::new(&kept, desk.clone(), Arc::new(Page));
            app.wait_for_prefs();
            let running: Vec<_> = s["running"].as_array().unwrap().iter().filter_map(|g| game::of_id(g.as_str()?)).collect();
            let game = app.start(&running);
            now = Some((app, desk));
            say("ready", game::id(game).into());
            continue;
        }
        let (app, desk) = now.clone().expect("started");
        if let Some(a) = m.get("answers") {
            *desk.answers.lock().unwrap() = a.as_array().unwrap().iter().cloned().collect();
        } else if let Some(e) = m.get("event") {
            app.event(e["name"].as_str().unwrap(), &e["payload"]);
        } else if m.get("config").is_some() {
            say("config", app.host_state(json!({ "state": "initial" })));
        } else if m.get("flushed").is_some() {
            app.store_flushed();
            say("flushed", Value::Null);
        } else if m.get("settled").is_some() {
            say("settled", Value::Null);
        } else if m.get("prefs").is_some() {
            say("prefs", serde_json::to_value(app.prefs()).unwrap());
        } else if let Some(p) = m.get("setPrefs") {
            say("prefs", serde_json::to_value(app.change_prefs(p).unwrap()).unwrap());
        } else if m.get("gameStarted").is_some() {
            app.game_started();
            let c = app.game_config();
            say("game", json!({ "binds": c.binds(), "path": c.path(), "showMods": c.show_mods_key(), "fullscreen": c.is_exclusive_fullscreen() }));
        } else if let Some(f) = m.get("maybeSetup") {
            if app.wants_setup(f["forced"] == true) {
                app.open_setup();
            }
            say("maybe", Value::Null);
        } else if let Some(f) = m.get("setupClosed") {
            *desk.open.lock().unwrap() = false;
            app.setup_closed(f["quitting"] == true);
            say("closed", Value::Null);
        } else if let Some(keys) = m.get("hotkeys") {
            app.hotkeys_failed(keys.as_array().unwrap().iter().filter_map(|k| k.as_str().map(str::to_string)).collect());
        } else if m.get("quit").is_some() {
            std::thread::spawn(move || {
                app.before_quit();
                say("quit", Value::Null);
            });
        } else if let Some(ask) = m.get("ask") {
            let (id, op, args) = (ask["id"].clone(), ask["op"].as_str().unwrap().to_string(), ask["args"].clone());
            std::thread::spawn(move || {
                say("answer", match app.answer(&op, &args) {
                    None => json!({ "id": id, "ok": false, "error": format!("Unknown op: {op}") }),
                    Some(Ok(data)) => json!({ "id": id, "ok": true, "data": data }),
                    Some(Err(e)) => json!({ "id": id, "ok": false, "error": e }),
                });
            });
        }
    }
}
