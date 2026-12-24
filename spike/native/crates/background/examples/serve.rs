//! This crate's side of the comparison with today's app: commands come in on
//! stdin as JSON lines, and every message for the page goes out on stdout.
//! goldens/background/today.ts is the other side, compare.mjs runs both.
use serde_json::{Value, json};
use std::io::{BufRead, Write};
use std::sync::Arc;
use std::time::Instant;
use woke_background::{Background, Game};

fn say(line: String) {
    let mut out = std::io::stdout().lock();
    let _ = out.write_all(line.as_bytes()).and_then(|_| out.write_all(b"\n")).and_then(|_| out.flush());
}

fn main() {
    let mut app: Option<Arc<Background>> = None;
    for line in std::io::stdin().lock().lines() {
        let m: Value = serde_json::from_str(&line.unwrap()).unwrap();
        if let Some(s) = m.get("start") {
            let game = Game::from_id(s["game"].as_str().unwrap()).unwrap();
            let events = |name: &str, payload: Value| say(json!({ "name": name, "payload": payload }).to_string());
            app = Some(Arc::new(Background::new(s["kept"].as_str().unwrap().into(), game, Arc::new(events))));
            say(json!({ "name": "ready", "payload": null }).to_string());
            continue;
        }
        let app = app.clone().expect("started");
        if let Some(cfg) = m.get("config") {
            app.config(cfg);
        } else if m.get("gameStarted").is_some() {
            app.game_started();
        } else if let Some(ask) = m.get("ask") {
            let (id, op, args) = (ask["id"].clone(), ask["op"].as_str().unwrap().to_string(), ask["args"].clone());
            std::thread::spawn(move || {
                let from = Instant::now();
                let payload = match app.answer(&op, &args) {
                    None => json!({ "id": id, "ok": false, "error": format!("Unknown op: {op}") }),
                    Some(Ok(data)) => json!({ "id": id, "ok": true, "data": data }),
                    Some(Err(e)) => json!({ "id": id, "ok": false, "error": e }),
                }
                .to_string();
                let ms = from.elapsed().as_secs_f64() * 1000.;
                say(format!("{{\"name\":\"MAIN->CLIENT::woke-response\",\"payload\":{payload},\"ms\":{ms}}}"));
            });
        }
    }
}
