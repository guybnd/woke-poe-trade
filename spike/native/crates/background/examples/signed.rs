//! This crate's side of the comparison for what pathofexile.com knows: on a
//! clock and a site of the comparison's own. No call leaves the PC.
//! goldens/background/signed-today.ts is the other side, signed.mjs runs both.
use serde_json::{Value, json};
use std::collections::HashMap;
use std::io::{BufRead, Write};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};
use woke_background::{Background, Clock, Events, Game, Login, SignIn, Signed, Stopped, Tool, TradeKind, parse};
use woke_net::http::{Headers, Request, Response, Transport};

fn say(line: String) {
    let mut out = std::io::stdout().lock();
    let _ = out.write_all(line.as_bytes()).and_then(|_| out.write_all(b"\n")).and_then(|_| out.flush());
}

struct Page;
impl Events for Page {
    fn send(&self, name: &str, payload: Value) {
        say(json!({ "name": name, "payload": payload }).to_string());
    }
    fn log(&self, line: &str) {
        say(json!({ "log": line }).to_string());
    }
}

/// The site, the time and the login, all the comparison's.
#[derive(Default)]
struct World {
    now: Mutex<f64>,
    /// No wait ends while an answer is being made: both apps make it at the same moment.
    held: Mutex<bool>,
    go: Condvar,
    waiting: Mutex<(u64, HashMap<u64, Sender<Value>>)>,
}

impl Clock for World {
    fn now(&self) -> f64 {
        *self.now.lock().unwrap()
    }
    fn sleep(&self, ms: f64, _: &Stopped) {
        drop(self.go.wait_while(self.held.lock().unwrap(), |held| *held).unwrap());
        *self.now.lock().unwrap() += ms;
    }
}

impl Login for World {
    fn sign_in(&self) -> SignIn {
        SignIn::Closed
    }
    fn close(&self) {}
    fn sign_out(&self) {
        say(json!({ "signOut": true }).to_string());
    }
}

impl Transport for World {
    fn send(&self, req: &Request) -> Result<Response, String> {
        let (tell, reply) = channel();
        let id = {
            let mut w = self.waiting.lock().unwrap();
            w.0 += 1;
            let id = w.0;
            w.1.insert(id, tell);
            id
        };
        let method = if req.body.is_some() { "POST" } else { "GET" };
        say(json!({ "request": { "id": id, "method": method, "url": format!("https://{}{}", req.host, req.path), "body": req.body } }).to_string());
        let r = reply.recv().map_err(|e| e.to_string())?;
        *self.now.lock().unwrap() += r["took"].as_f64().unwrap();
        if let Some(e) = r["error"].as_str() {
            return Err(e.into());
        }
        Ok(Response { status: r["status"].as_u64().unwrap() as u16, headers: headers(&r["headers"]), body: r["body"].as_str().unwrap().into() })
    }
}

fn headers(v: &Value) -> Headers {
    Headers::new(v.as_object().unwrap().iter().map(|(k, v)| (k, v.as_str().unwrap())))
}

/// Is a read of the site still going on, on a thread of its own?
#[cfg(target_os = "linux")]
fn reading() -> bool {
    let names = std::fs::read_dir("/proc/self/task").unwrap().flatten().filter_map(|t| std::fs::read_to_string(t.path().join("comm")).ok());
    names.into_iter().any(|n| ["character", "sales", "stash", "PoE 2 stash"].contains(&n.trim()))
}
#[cfg(not(target_os = "linux"))]
fn reading() -> bool {
    std::thread::sleep(Duration::from_millis(300));
    false
}

fn main() {
    let world = Arc::new(World::default());
    let mut app: Option<Arc<Background>> = None;
    let mut token = 0;
    for line in std::io::stdin().lock().lines() {
        let m: Value = parse(line.unwrap().as_bytes()).unwrap();
        if let Some(s) = m.get("start") {
            *world.now.lock().unwrap() = s["now"].as_f64().unwrap();
            let game = Game::from_id(s["game"].as_str().unwrap()).unwrap();
            let signed = Signed { transport: world.clone(), login: world.clone(), clock: world.clone() };
            app = Some(Arc::new(Background::new(s["kept"].as_str().unwrap().into(), game, Arc::new(Page)).signed(signed)));
            say(json!({ "name": "ready", "payload": null }).to_string());
            continue;
        }
        let app = app.clone().expect("started");
        if m.get("settle").is_some() {
            // No wait takes any time here: the page's side counts as done when it goes quiet.
            // Beside the replies, which a read waits for.
            std::thread::spawn(|| {
                while reading() {
                    std::thread::sleep(Duration::from_millis(5));
                }
                say(json!({ "settled": true }).to_string());
            });
        } else if let Some(on) = m["hold"].as_bool() {
            *world.held.lock().unwrap() = on;
            world.go.notify_all();
        } else if let Some(now) = m["now"].as_f64() {
            *world.now.lock().unwrap() = now;
        } else if let Some(r) = m.get("reply") {
            let to = world.waiting.lock().unwrap().1.remove(&r["id"].as_u64().unwrap());
            let _ = to.unwrap().send(r.clone());
        } else if let Some(lines) = m["lines"].as_array() {
            app.lines(&lines.iter().map(|l| l.as_str().unwrap().to_string()).collect::<Vec<_>>());
        } else if m.get("tradeStarts").is_some() {
            token = app.trade_started();
        } else if let Some(t) = m.get("tradeEnds") {
            let kind = match t["kind"].as_str() {
                Some("search") => TradeKind::Search,
                Some("fetch") => TradeKind::Fetch,
                _ => TradeKind::Other,
            };
            let tag = t["tag"].as_str().unwrap_or("");
            let (tool, item) = match tag.split_once(';') {
                Some(("price-check", item)) => (Tool::PriceCheck, Some(item)),
                _ => (Tool::Other, None),
            };
            match t["status"].as_u64() {
                Some(status) => app.trade_ended(token, Some((kind, status as u16, &headers(&t["headers"]))), tool, item),
                None => app.trade_ended(token, None, tool, item),
            }
        } else if let Some(ask) = m.get("ask") {
            let (id, op, args) = (ask["id"].clone(), ask["op"].as_str().unwrap().to_string(), ask["args"].clone());
            std::thread::spawn(move || {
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
