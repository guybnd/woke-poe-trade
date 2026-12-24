//! Saved answers in place of the internet, for long tests: the trade site is
//! never asked. `WOKE_SAVED_WEB` is today's `testing/fixtures`, whose `http`
//! folder has a file for each address.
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
        let post = if req.body.is_some() { ".post" } else { "" };
        [format!("{folder}{post}.json"), format!("{any}{post}.json")].iter().find_map(|f| self.read(f))
    }
}

impl Transport for Saved {
    fn send(&self, req: &Request) -> Result<Response, String> {
        // About as long as the site takes.
        std::thread::sleep(std::time::Duration::from_millis(60));
        let Some(answer) = self.answer(req) else { return Ok(Response { status: 404, ..Response::default() }) };
        let limit = [("content-type", "application/json"), ("x-rate-limit-rules", "Ip"), ("x-rate-limit-ip", "100:1:0"), ("x-rate-limit-ip-state", "1:1:0")];
        Ok(Response { status: 200, headers: Headers(limit.map(|(k, v)| (k.into(), v.into())).into()), body: answer.to_string().into_bytes() })
    }
}
