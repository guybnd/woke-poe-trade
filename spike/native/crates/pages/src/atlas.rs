//! The atlas tree's data for its window: kept here, and asked for again at GGG's own repository,
//! where it changes several times round a league's start (atlas/widget.ts). What is downloaded is
//! only kept once the window could read it, so a cut-off one never replaces one that works.
use crate::web::{Fetch, within};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;
use url::Url;
use woke_net::http::{HOSTS, Request};

/// Not asked for again before.
const FRESH: i64 = 6 * 60 * 60 * 1000;
const WAIT: Duration = Duration::from_secs(60);
const MOST: usize = 32 * 1024 * 1024;
/// Whose site opens a short link of its own.
const PLANNER: &str = "api.poeplanner.com";

pub struct Atlas {
    fetch: Fetch,
    file: PathBuf,
    /// Of which address it is, and when that was last sure.
    note: PathBuf,
    /// The last download, not kept yet.
    new: Mutex<Option<(String, Vec<u8>)>>,
}
impl Atlas {
    pub fn new(kept: &Path, fetch: Fetch) -> Atlas { Atlas { fetch, file: kept.join("atlas-tree.json"), note: kept.join("atlas-tree-from.json"), new: Mutex::new(None) } }
    pub fn answer(&self, op: &str, args: &Value) -> Option<Result<Value, String>> {
        let url = args["url"].as_str().unwrap_or("");
        Some(match op {
            "atlas-data-kept" => Ok(self.kept(url, woke_base::time::now_ms())),
            "atlas-data-download" => self.download(url),
            "atlas-data-keep" => self.keep(url).map(|()| Value::Null),
            "atlas-short-link" => self.short(args["id"].as_str().unwrap_or("")).map(Value::from),
            _ => return None,
        })
    }
    fn bytes(&self, url: &str) -> Option<Vec<u8>> {
        let note: Value = serde_json::from_slice(&std::fs::read(&self.note).ok()?).ok()?;
        if note["url"] != url { return None }
        std::fs::read(&self.file).ok()
    }
    /// Null: none of that address. A time to come (the clock was ahead) doesn't count.
    fn kept(&self, url: &str, now: i64) -> Value {
        let Some(data) = self.bytes(url).and_then(|b| serde_json::from_slice::<Value>(&b).ok()) else { return Value::Null };
        let at = std::fs::read(&self.note).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()).and_then(|n| n["at"].as_i64()).unwrap_or(0);
        json!({ "data": data, "fresh": at <= now && now - at < FRESH })
    }
    fn stamp(&self, url: &str) -> Result<(), String> { woke_base::file::cache(&self.note, json!({ "url": url, "at": woke_base::time::now_ms() }).to_string().as_bytes()).map_err(|e| e.to_string()) }
    /// Null: it's the one that's kept.
    fn download(&self, url: &str) -> Result<Value, String> {
        let got = self.get(url)?;
        if self.bytes(url).is_some_and(|b| b == got) { self.stamp(url)?; return Ok(Value::Null) }
        let data = serde_json::from_slice(&got).map_err(|_| "The atlas data isn't readable")?;
        *woke_base::lock(&self.new) = Some((url.into(), got));
        Ok(data)
    }
    fn keep(&self, url: &str) -> Result<(), String> {
        let Some((_, data)) = woke_base::lock(&self.new).take_if(|n| n.0 == url) else { return Ok(()) };
        // Whose it is comes last: half done, it's nobody's.
        let _ = std::fs::remove_file(&self.note);
        woke_base::file::cache(&self.file, &data).map_err(|e| e.to_string())?;
        self.stamp(url)
    }
    fn get(&self, url: &str) -> Result<Vec<u8>, String> {
        let page = Url::parse(url).map_err(|_| "The atlas data address isn't a web address")?;
        let host = page.host_str().unwrap_or("").to_string();
        if page.scheme() != "https" || !HOSTS.contains(&host.as_str()) { return Err(format!("The atlas data can't come from {host}: put it on raw.githubusercontent.com")) }
        let got = within(&self.fetch, Request::get(&host, &page[url::Position::BeforePath..url::Position::AfterQuery]), WAIT).ok_or(format!("{host} stopped answering"))??;
        if !got.ok() { return Err(format!("Atlas data download failed ({})", got.status)) }
        if got.body.len() > MOST { return Err("The atlas data is too large".into()) }
        Ok(got.body)
    }
    fn short(&self, id: &str) -> Result<String, String> {
        if id.is_empty() || id.len() > 32 || !id.bytes().all(|b| b.is_ascii_alphanumeric()) { return Err("Not a short link".into()) }
        let got = within(&self.fetch, Request::get(PLANNER, format!("/api/b/{id}")), Duration::from_secs(20)).ok_or("poeplanner stopped answering")??;
        if !got.ok() { return Err(format!("poeplanner answered {}", got.status)) }
        Ok(woke_base::text::trim(&String::from_utf8_lossy(&got.body)).into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use woke_net::http::Response;
    const URL: &str = "https://raw.githubusercontent.com/x/master/data.json";
    #[test]
    fn keeps_what_could_be_read() {
        let dir = std::env::temp_dir().join(format!("woke-atlas-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (site, asked) = (Arc::new(Mutex::new((200, "{\"a\":1}".to_string()))), Arc::new(Mutex::new(vec![])));
        let (says, heard) = (site.clone(), asked.clone());
        let a = Atlas::new(&dir, Arc::new(move |r: &Request| { heard.lock().unwrap().push(format!("{}{}", r.host, r.path)); let s = says.lock().unwrap(); Ok(Response { status: s.0, body: s.1.clone().into_bytes(), ..Response::default() }) }));
        let ask = |op: &str| a.answer(op, &json!({ "url": URL })).unwrap();
        assert_eq!(ask("atlas-data-kept"), Ok(Value::Null));
        assert_eq!(ask("atlas-data-download"), Ok(json!({ "a": 1 })));
        // Not before it was read.
        assert_eq!(ask("atlas-data-kept"), Ok(Value::Null));
        ask("atlas-data-keep").unwrap();
        assert_eq!(ask("atlas-data-kept"), Ok(json!({ "data": { "a": 1 }, "fresh": true })));
        assert_eq!(a.kept(URL, woke_base::time::now_ms() + FRESH + 1)["fresh"], false);
        assert_eq!(a.kept(URL, 5)["fresh"], false);
        assert_eq!(a.kept("https://other/data.json", 5), Value::Null);
        assert_eq!(ask("atlas-data-download"), Ok(Value::Null));
        *site.lock().unwrap() = (404, String::new());
        assert_eq!(ask("atlas-data-download"), Err("Atlas data download failed (404)".into()));
        *site.lock().unwrap() = (200, "{\"a\":".into());
        assert!(ask("atlas-data-download").is_err());
        ask("atlas-data-keep").unwrap();
        assert_eq!(ask("atlas-data-kept").unwrap()["data"], json!({ "a": 1 }));
        assert!(a.answer("atlas-data-download", &json!({ "url": "https://example.com/data.json" })).unwrap().unwrap_err().contains("example.com"));
        *site.lock().unwrap() = (200, " AAAA\n".into());
        assert_eq!(a.answer("atlas-short-link", &json!({ "id": "6ROH" })).unwrap(), Ok(json!("AAAA")));
        assert!(a.answer("atlas-short-link", &json!({ "id": "../x" })).unwrap().is_err());
        assert_eq!(asked.lock().unwrap().last().unwrap(), "api.poeplanner.com/api/b/6ROH");
        assert!(!asked.lock().unwrap().iter().any(|u| u.contains("example.com")));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
