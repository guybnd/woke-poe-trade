//! This crate's side of the comparison with today's app: commands come in on
//! stdin as JSON lines, and every message for the page goes out on stdout.
//! goldens/background/today.ts is the other side, compare.mjs runs both.
use serde_json::{Value, json};
use std::io::{BufRead, Write};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Instant;
use woke_background::{Background, Events, Game, parse};

fn say(line: String) {
    let mut out = std::io::stdout().lock();
    let _ = out.write_all(line.as_bytes()).and_then(|_| out.write_all(b"\n")).and_then(|_| out.flush());
}

struct Page;
impl Events for Page {
    fn send(&self, name: &str, payload: Value) {
        say(json!({ "name": name, "payload": payload }).to_string());
    }
    /// No window opens for a comparison.
    fn show_file(&self, _: &Path) {}
}

/// Threads kept for the next question, as an app would: a new one's first
/// memory costs 0.1 ms.
#[derive(Default)]
struct Workers(Arc<Mutex<Vec<std::sync::mpsc::Sender<Job>>>>);
type Job = Box<dyn FnOnce() + Send>;

impl Workers {
    fn run(&self, job: impl FnOnce() + Send + 'static) {
        let idle = self.0.lock().unwrap().pop();
        let to = idle.unwrap_or_else(|| {
            let (tell, jobs) = std::sync::mpsc::channel::<Job>();
            let (me, all) = (tell.clone(), self.0.clone());
            std::thread::spawn(move || {
                for job in jobs {
                    job();
                    all.lock().unwrap().push(me.clone());
                }
            });
            tell
        });
        let _ = to.send(Box::new(job));
    }
}

fn main() {
    let workers = Workers::default();
    let mut app: Option<Arc<Background>> = None;
    for line in std::io::stdin().lock().lines() {
        let m: Value = parse(line.unwrap().as_bytes()).unwrap();
        if let Some(s) = m.get("start") {
            let game = Game::from_id(s["game"].as_str().unwrap()).unwrap();
            app = Some(Arc::new(Background::new(s["kept"].as_str().unwrap().into(), game, Arc::new(Page))));
            say(json!({ "name": "ready", "payload": null }).to_string());
            continue;
        }
        let app = app.clone().expect("started");
        if let Some(cfg) = m.get("config") {
            app.config(cfg);
        } else if m.get("gameStarted").is_some() {
            app.game_started();
        } else if let Some(now) = m.get("trim") {
            say(json!({ "name": "trimmed", "payload": app.trim_prices(now.as_i64().unwrap()) }).to_string());
        } else if let Some(ask) = m.get("ask") {
            let (id, op, args) = (ask["id"].clone(), ask["op"].as_str().unwrap().to_string(), ask["args"].clone());
            workers.run(move || {
                let from = Instant::now();
                let payload = match app.answer_text(&op, &args) {
                    None => json!({ "id": id, "ok": false, "error": format!("Unknown op: {op}") }).to_string(),
                    Some(Ok(data)) => format!("{{\"id\":{id},\"ok\":true,\"data\":{data}}}"),
                    Some(Err(e)) => json!({ "id": id, "ok": false, "error": e }).to_string(),
                };
                let ms = from.elapsed().as_secs_f64() * 1000.;
                say(format!("{{\"name\":\"MAIN->CLIENT::woke-response\",\"payload\":{payload},\"ms\":{ms}}}"));
            });
        }
    }
}
