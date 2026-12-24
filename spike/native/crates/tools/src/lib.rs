#![cfg(windows)]
//! The tools that aren't native yet, as today's own page in a browser window
//! over the game. This is what that page takes for the app: its files, its
//! settings, and the answers main gives today. No browser runs until a tool is
//! opened, and none once the last is closed.
mod docs;

use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use woke_net::http::{Request, Transport};
use woke_web::Own;
use woke_web::page::{Answer, Ask, SITE};

/// The other sites today's page may ask, through the app.
const SITES: [&str; 3] = ["www.pathofexile.com", "poe.ninja", "api.poeplanner.com"];

/// The tools that need nothing of the app beyond what is here.
pub const READY: [&str; 11] = ["woke-regex-library", "woke-trade-searches", "woke-lab-gems", "woke-boss-runs", "woke-disenchant", "woke-soul-cores",
    "woke-wickerman", "woke-scrying", "woke-challenges", "woke-map-mods", "woke-scarab-flip"];

pub struct Home {
    /// Today's page, built.
    pub page: PathBuf,
    /// This app's own folder.
    pub kept: PathBuf,
    pub poe2: bool,
    pub http: Option<Arc<dyn Transport>>,
    /// The key that opens and closes the overlay.
    pub key: Option<String>,
}
/// The settings as the page loads them.
pub type Contents = Arc<Mutex<String>>;

pub fn address() -> String { format!("{SITE}/index.html") }
pub fn own(home: Arc<Home>, contents: Contents) -> Own {
    let script = include_str!("shim.js").replace("/*key*/null", &json!(home.key).to_string());
    Own { desk: Arc::new(move |ask| home.answer(&ask, &contents)), script }
}

fn kind(path: &str) -> &'static str {
    match path.rsplit('.').next().unwrap_or("") {
        "html" => "text/html; charset=utf-8", "js" => "text/javascript", "css" => "text/css", "json" => "application/json", "svg" => "image/svg+xml",
        "png" => "image/png", "webp" => "image/webp", "jpg" => "image/jpeg", "ico" => "image/x-icon", "woff2" => "font/woff2", "woff" => "font/woff",
        "wasm" => "application/wasm", "mp3" => "audio/mpeg", "ogg" => "audio/ogg", "wav" => "audio/wav",
        _ => "application/octet-stream",
    }
}
/// A page's path as a file under `root`; none for one that leads out of it.
fn under(root: &Path, path: &str) -> Option<PathBuf> {
    let path = path.split(['?', '#']).next()?;
    let (mut bytes, mut rest) = (vec![], path.as_bytes());
    while let Some((&b, more)) = rest.split_first() {
        let hex = (b == b'%').then(|| more.get(..2)).flatten().and_then(|h| u8::from_str_radix(std::str::from_utf8(h).ok()?, 16).ok());
        rest = if hex.is_some() { &more[2..] } else { more };
        bytes.push(hex.unwrap_or(b));
    }
    let path = String::from_utf8(bytes).ok()?;
    let parts: Vec<&str> = path.split('/').filter(|p| !p.is_empty()).collect();
    if parts.iter().any(|p| p.contains(['\\', ':', '\0']) || p.chars().all(|c| c == '.')) { return None }
    Some(parts.iter().fold(root.to_path_buf(), |f, p| f.join(p)))
}
fn file(root: &Path, path: &str) -> Answer {
    match under(root, path).and_then(|f| std::fs::read(f).ok()) {
        Some(body) => Answer::new(200, kind(path.split(['?', '#']).next().unwrap_or("")), body),
        None => Answer::new(404, "text/plain", vec![]),
    }
}

impl Home {
    fn answer(&self, ask: &Ask, contents: &Contents) -> Answer {
        if ask.path == "/config" {
            let contents = contents.lock().unwrap_or_else(|e| e.into_inner()).clone();
            let state = json!({ "version": env!("CARGO_PKG_VERSION"), "updater": { "state": "initial" }, "contents": contents, "configNotice": null });
            return Answer::new(200, "application/json", state.to_string().into_bytes());
        }
        if let Some(to) = ask.path.strip_prefix("/proxy/") { return self.pass_on(to, ask) }
        if ask.method != "GET" { return Answer::new(405, "text/plain", vec![]) }
        match ask.path.strip_prefix("/live-data/") {
            Some(path) => file(&self.kept.join("live-data"), path),
            None => file(&self.page, if ask.path == "/" { "/index.html" } else { &ask.path }),
        }
    }
    fn pass_on(&self, to: &str, ask: &Ask) -> Answer {
        let (host, path) = to.split_at(to.find(['/', '?']).unwrap_or(to.len()));
        if !SITES.contains(&host) { return Answer::new(403, "text/plain", vec![]) }
        // The site counts every trade call of this PC together: only the price
        // check's own client, which keeps count, may make one.
        if path.starts_with("/api/trade") && path.contains(['?', '/']) && !path.contains("/data/") {
            return Answer::new(503, "application/json", json!({ "error": { "message": "Trade searches from this window aren't in the native app yet." } }).to_string().into_bytes());
        }
        let Some(http) = &self.http else { return Answer::new(503, "text/plain", vec![]) };
        let req = match ask.method.as_str() {
            "GET" => Request::get(host, path),
            "POST" => Request::post(host, path, String::from_utf8_lossy(&ask.body).into()),
            _ => return Answer::new(405, "text/plain", vec![]),
        };
        let Ok(got) = http.send(&req) else { return Answer::new(502, "text/plain", vec![]) };
        // Its cookies stay here, its body is already unpacked, and it can't run as a page of ours.
        let dropped = ["set-cookie", "content-encoding", "content-length", "transfer-encoding", "content-security-policy", "connection"];
        let mut headers: Vec<String> = got.headers.iter().filter(|(k, _)| !dropped.contains(k)).map(|(k, v)| format!("{k}: {}", v.replace(['\r', '\n'], " "))).collect();
        headers.push("content-security-policy: sandbox".into());
        Answer { status: got.status, headers, body: got.body }
    }

    /// What main answers a tool. An error is shown by the tool that asked.
    fn op(&self, op: &str, args: &Value) -> Result<Value, String> {
        if let Some(a) = docs::answer(&self.kept, op, args) { return a }
        let game = if self.poe2 { "poe2" } else { "poe1" };
        Ok(match op {
            "game" => json!({ "game": game, "choice": "auto" }),
            "draw-mode" => json!({ "gpu": true }),
            "personal-flag" => json!({ "on": false, "forced": false, "unlocked": false, "signedIn": false }),
            "hotkey-failures" => json!({ "failed": [] }),
            "game-binds" => json!([]),
            "live-data-cached" => Value::Null,
            "ui-trace" | "renderer-error" => json!({ "ok": true }),
            "path-stat" => {
                let at = args["path"].as_str().map(str::trim).filter(|p| !p.is_empty()).and_then(|p| std::fs::metadata(p).ok());
                let modified = at.as_ref().and_then(|m| m.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs_f64() * 1000.);
                json!({ "exists": at.is_some(), "isDir": at.is_some_and(|m| m.is_dir()), "modified": modified })
            }
            _ => return Err(format!("Not in the native app yet: {op}")),
        })
    }

    /// Reads one line from the page.
    pub fn hear(&self, words: &str) -> Said {
        if let Some(own) = words.strip_prefix('!') {
            let v: Value = serde_json::from_str(own).unwrap_or_default();
            if let Some(key) = v["panelKey"].as_str() { return Said::Answer(event("MAIN->OVERLAY::woke-panel-key", json!({ "key": key }))) }
            let list = |v: &Value| v.as_array().cloned().unwrap_or_default();
            return Said::Showing {
                kinds: list(&v["shown"]).iter().filter_map(|k| k.as_str().map(Into::into)).collect(),
                spots: v["spots"].as_array().map(|s| s.iter().map(|r| std::array::from_fn(|i| r[i].as_i64().unwrap_or(0) as i32)).collect()),
            };
        }
        let Ok(mut v) = serde_json::from_str::<Value>(words) else { return Said::Nothing };
        let p = v["payload"].take();
        match v["name"].as_str().unwrap_or("") {
            "CLIENT->MAIN::used-recently" => Said::Ready,
            "OVERLAY->MAIN::focus-game" => Said::ToGame,
            "CLIENT->MAIN::config-flushed" => Said::Flushed,
            "CLIENT->MAIN::save-config" => match p["contents"].as_str().and_then(|c| Some((serde_json::from_str(c).ok()?, c.to_string()))) {
                Some((value, text)) => Said::Save { value, text, temporary: p["isTemporary"] == true, quiet: p["quiet"] == true },
                None => Said::Nothing,
            },
            "CLIENT->MAIN::woke-request" => {
                let op = p["op"].as_str().unwrap_or("");
                let mut answer = match self.op(op, &p["args"]) {
                    Ok(data) => json!({ "ok": true, "data": data }),
                    Err(e) => json!({ "ok": false, "error": e }),
                };
                answer["id"] = p["id"].clone();
                Said::Answer(event("MAIN->CLIENT::woke-response", answer))
            }
            _ => Said::Nothing,
        }
    }
}

pub fn event(name: &str, payload: Value) -> String { json!({ "name": name, "payload": payload }).to_string() }
pub fn focus(overlay: bool) -> String { event("MAIN->OVERLAY::focus-change", json!({ "game": !overlay, "overlay": overlay, "usingHotkey": false })) }
pub fn changed(contents: &str) -> String { event("MAIN->CLIENT::config-changed", json!({ "contents": contents })) }
/// Asks for the settings as the page has them; `Flushed` follows the save.
pub fn flush() -> String { event("MAIN->CLIENT::config-flush", Value::Null) }

pub enum Said {
    /// Goes straight back to the page.
    Answer(String),
    /// It listens now.
    Ready,
    Save { value: Value, text: String, temporary: bool, quiet: bool },
    Flushed,
    ToGame,
    /// The tool windows on it, and where it draws at all, in real pixels; none while the mouse is held on it.
    Showing { kinds: Vec<String>, spots: Option<Vec<[i32; 4]>> },
    Nothing,
}

#[cfg(test)]
mod tests {
    use super::*;
    use woke_net::http::Response;

    struct Site;
    impl Transport for Site {
        fn send(&self, req: &Request) -> Result<Response, String> {
            let headers = woke_net::http::Headers::new([("Set-Cookie", "POESESSID=x"), ("Content-Type", "application/json")]);
            Ok(Response { status: 200, headers, body: format!("{}{}", req.host, req.path).into_bytes() })
        }
    }
    fn home() -> Home { Home { page: "C:/page".into(), kept: "C:/none".into(), poe2: true, http: Some(Arc::new(Site)), key: None } }
    fn ask(path: &str) -> Answer { home().answer(&Ask { method: "GET".into(), path: path.into(), headers: vec![], body: vec![] }, &Arc::new(Mutex::new("{}".into()))) }

    #[test]
    fn files_stay_in_their_folder() {
        let at = |p: &str| under(Path::new("C:/page"), p);
        assert_eq!(at("/images/a%20b.png?x=../y"), Some(PathBuf::from("C:/page").join("images").join("a b.png")));
        for bad in ["/../secret", "/a/%2e%2e/b", "/..%5Cb", "/C:/x", "/a%5C..%5Cb"] { assert_eq!(at(bad), None, "{bad}") }
    }
    #[test]
    fn only_known_sites_and_no_trade_calls() {
        let a = ask("/proxy/poe.ninja/api/data?x=1");
        assert_eq!((a.status, a.body), (200, b"poe.ninja/api/data?x=1".to_vec()));
        assert!(!a.headers.iter().any(|h| h.contains("POESESSID")) && a.headers.iter().any(|h| h.ends_with("sandbox")));
        assert_eq!(ask("/proxy/example.com/").status, 403);
        for trade in ["/api/trade/search/Mirage", "/api/trade2/search/poe2/X", "/api/trade/fetch/a?query=b", "/api/trade/whisper"] {
            assert_eq!(ask(&format!("/proxy/www.pathofexile.com{trade}")).status, 503, "{trade}");
        }
        assert_eq!(ask("/proxy/www.pathofexile.com/api/trade/data/leagues").status, 200);
    }
    #[test]
    fn answers_as_main_does() {
        let hear = |v: Value| home().hear(&v.to_string());
        let Said::Answer(a) = hear(json!({ "name": "CLIENT->MAIN::woke-request", "payload": { "id": 7, "op": "game", "args": {} } })) else { panic!() };
        assert_eq!(serde_json::from_str::<Value>(&a).unwrap(), json!({ "name": "MAIN->CLIENT::woke-response", "payload": { "ok": true, "data": { "game": "poe2", "choice": "auto" }, "id": 7 } }));
        assert!(matches!(hear(json!({ "name": "CLIENT->MAIN::save-config", "payload": { "contents": "{\"a\":1}", "isTemporary": false } })), Said::Save { value, temporary: false, quiet: false, .. } if value["a"] == 1));
        assert!(matches!(home().hear("!{\"shown\":[\"x\"],\"spots\":[[1,2,3,4]]}"), Said::Showing { kinds, spots: Some(s) } if kinds == ["x"] && s == [[1, 2, 3, 4]]));
    }
}
