//! Saved answers in place of the internet, for long tests: the trade site is
//! never asked. `WOKE_SAVED_WEB` is today's `testing/fixtures`, whose `http`
//! folder has a file for each address. `WOKE_SAVED_ART`: a file that names one
//! on this PC for each picture's path.
use crate::http::{Headers, Request, Response, Transport};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

pub struct Saved(PathBuf);

/// Searches so far: each gets listings of its own, as real ones do, so that
/// nothing kept by id is found again.
static SEARCHES: AtomicU32 = AtomicU32::new(0);

impl Saved {
    pub fn wanted() -> Option<Saved> { std::env::var_os("WOKE_SAVED_WEB").map(|d| Saved(d.into())) }
    /// `fixtures`: as `WOKE_SAVED_WEB` has it.
    pub fn at(fixtures: impl Into<PathBuf>) -> Saved { Saved(fixtures.into()) }

    fn read(&self, file: &str) -> Option<Value> { serde_json::from_slice(&std::fs::read(self.0.join(file)).ok()?).ok() }

    fn answer(&self, req: &Request) -> Option<Value> {
        let path = req.path.split('?').next()?;
        let (poe2, api) = match (path.strip_prefix("/api/trade2/"), path.strip_prefix("/api/trade/")) { (Some(p), _) => (true, p), (_, Some(p)) => (false, p), _ => (false, "") };
        if api.starts_with("search/") && req.body.is_some() {
            let n = SEARCHES.fetch_add(1, Ordering::Relaxed);
            let ids: Vec<String> = (0..40).map(|i| format!("{n}x{i}")).collect();
            return Some(json!({ "id": format!("s{n}"), "complexity": 8, "result": ids, "total": 40 }));
        }
        if let Some(ids) = api.strip_prefix("fetch/") {
            let had = self.read(if poe2 { "poe2-trade2/fetch-gold-rings.json" } else { "http/www.pathofexile.com/api/trade/fetch/_any.json" })?;
            let had = had["result"].as_array()?;
            let rows: Vec<Value> = ids.split(',').enumerate().map(|(i, id)| { let mut r = had[i % had.len()].clone(); r["id"] = id.into(); r }).collect();
            return Some(json!({ "result": rows }));
        }
        let folder = format!("http/{}{path}", req.host);
        let any = format!("{}/_any", folder.rsplit_once('/')?.0);
        // PoE 2's price lists are one address, told apart by their type alone.
        let kind = req.path.split_once('?').and_then(|q| q.1.split('&').find_map(|p| p.strip_prefix("type="))).filter(|t| t.bytes().all(|b| b.is_ascii_alphanumeric()));
        if let Some(had) = kind.and_then(|t| self.read(&format!("{folder}/{t}.json"))) { return Some(had) }
        let post = if req.body.is_some() { ".post" } else { "" };
        [format!("{folder}{post}.json"), format!("{any}{post}.json")].iter().find_map(|f| self.read(f))
    }
}

/// A connection of its own for what never has the login: pictures, links to builds.
#[cfg(windows)]
pub fn plain() -> Result<std::sync::Arc<dyn Transport>, String> {
    Ok(match Saved::wanted() { Some(saved) => std::sync::Arc::new(saved), None => std::sync::Arc::new(crate::http::WinHttp::new(crate::client::USER_AGENT)?) })
}

fn art(path: &str) -> Option<Vec<u8>> {
    let named: Value = serde_json::from_slice(&std::fs::read(std::env::var_os("WOKE_SAVED_ART")?).ok()?).ok()?;
    std::fs::read(named[path].as_str()?).ok()
}

impl Transport for Saved {
    fn send(&self, req: &Request) -> Result<Response, String> {
        // About as long as the site takes.
        std::thread::sleep(std::time::Duration::from_millis(60));
        if req.host == "web.poecdn.com" && let Some(body) = art(&req.path) { return Ok(Response { status: 200, headers: Headers(vec![("content-type".into(), "image/png".into())]), body }) }
        let Some(answer) = self.answer(req) else { return Ok(Response { status: 404, ..Response::default() }) };
        let limit = [("content-type", "application/json"), ("x-rate-limit-rules", "Ip"), ("x-rate-limit-ip", "100:1:0"), ("x-rate-limit-ip-state", "1:1:0")];
        Ok(Response { status: 200, headers: Headers(limit.map(|(k, v)| (k.into(), v.into())).into()), body: answer.to_string().into_bytes() })
    }
}

#[cfg(test)]
#[test]
fn a_price_list_by_its_type_comes_first() {
    let dir = std::env::temp_dir().join(format!("woke-saved-{}", std::process::id()));
    let at = dir.join("http/poe.ninja/poe2/api/economy/exchange/current/overview");
    std::fs::create_dir_all(&at).unwrap();
    std::fs::write(at.join("Runes.json"), "2").unwrap();
    let get = |s: &Saved, t: &str| s.answer(&Request::get("poe.ninja", format!("/poe2/api/economy/exchange/current/overview?league=X&type={t}")));
    let s = Saved(dir.clone());
    assert_eq!((get(&s, "Runes"), get(&s, "Currency"), get(&s, "../../x")), (Some(json!(2)), None, None));
    std::fs::write(at.with_extension("json"), "1").unwrap();
    assert_eq!((get(&s, "Runes"), get(&s, "Currency")), (Some(json!(2)), Some(json!(1))));
    std::fs::remove_dir_all(dir).unwrap();
}
