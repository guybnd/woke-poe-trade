//! Saved answers in place of the internet, for long tests: the trade site is
//! never asked. `WOKE_SAVED_WEB` is today's `testing/fixtures`, whose `http`
//! folder has a file for each address. `WOKE_SAVED_ART`: a file that names one
//! on this PC for each picture's path. poe.ninja has the same prices in every league, but for one
//! with a folder of its own, `leagues/<league as the address has it>`: only what is in there.
use crate::http::{Headers, Request, Response, Transport};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Instant;

pub struct Saved(PathBuf);

/// Searches so far: each gets listings of its own, as real ones do, so that
/// nothing kept by id is found again.
static SEARCHES: AtomicU32 = AtomicU32::new(0);

impl Saved {
    pub fn wanted() -> Option<Saved> { std::env::var_os("WOKE_SAVED_WEB").map(|d| Saved(d.into())) }
    /// `fixtures`: as `WOKE_SAVED_WEB` has it.
    pub fn at(fixtures: impl Into<PathBuf>) -> Saved { Saved(fixtures.into()) }

    fn read(&self, file: &str) -> Option<Value> { serde_json::from_slice(&std::fs::read(self.0.join(file)).ok()?).ok() }

    /// The league's own answers, where it has any.
    fn of_league(&self, req: &Request) -> Option<Saved> {
        let league = req.path.split_once('?')?.1.split('&').find_map(|p| p.strip_prefix("league="))?;
        if req.host != "poe.ninja" || league.is_empty() || !league.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'%') { return None }
        Some(Saved(self.0.join("leagues").join(league))).filter(|s| s.0.is_dir())
    }

    /// poe.ninja's price lists as they are in the file: the reader needs their own order.
    fn prices(&self, req: &Request) -> Option<Vec<u8>> {
        if req.host != "poe.ninja" { return None }
        if req.path.contains("/dense/overviews") { return std::fs::read(self.0.join("native/overviews.json")).ok() }
        if !req.path.starts_with("/poe2/") { return None }
        let kind = req.path.split("type=").nth(1)?.split('&').next()?;
        std::fs::read(self.0.join(format!("poe2-ninja/{kind}.json"))).ok()
    }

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
            let rows: Vec<Value> = ids.split(',').enumerate().map(|(i, id)| {
                // By its place in the whole search, so that a longer file has other listings on each page.
                let at = id.rsplit('x').next().and_then(|n| n.parse().ok()).unwrap_or(i);
                let mut r = had[at % had.len()].clone();
                r["id"] = id.into();
                if r["listing"]["whisper"].is_null() { r["listing"]["whisper"] = format!("@SellerChar{i} Hi, a made-up whisper").into() }
                r
            }).collect();
            return Some(json!({ "result": rows }));
        }
        if poe2 && api == "data/leagues" { return self.read("native/leagues-poe2.json") }
        // Both games' bulk exchange answers alike.
        if api.starts_with("exchange/") {
            let mut all = self.read("http/www.pathofexile.com/api/trade/exchange/_any.post.json")?;
            // The saved ones came without what to say to the seller.
            for r in all["result"].as_object_mut()?.values_mut() {
                r["listing"]["whisper"] = "@SellerChar Hi, I want to buy your {0} for my {1}, a made-up whisper".into();
                for o in r["listing"]["offers"].as_array_mut().into_iter().flatten() { for side in ["item", "exchange"] { o[side]["whisper"] = format!("{{0}} {}", o[side]["currency"].as_str().unwrap_or_default()).into() } }
            }
            return Some(all);
        }
        if let Some(id) = req.path.split("/details?").nth(1).and_then(|q| q.split('&').find_map(|a| a.strip_prefix("id="))) {
            return self.read(&format!("ninja-history/{}-{id}.json", if path.starts_with("/poe2") { "poe2-forbidden-rites" } else { "covens" }));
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
    Ok(match Saved::wanted() { Some(saved) => std::sync::Arc::new(saved), None => std::sync::Arc::new(crate::http::WinHttp::new(&crate::client::user_agent())?) })
}

fn art(path: &str) -> Option<Vec<u8>> {
    let named: Value = serde_json::from_slice(&std::fs::read(std::env::var_os("WOKE_SAVED_ART")?).ok()?).ok()?;
    std::fs::read(named[path].as_str()?).ok()
}

/// `WOKE_SAVED_REAL=www.poelab.com`: sites by name that are really asked, for a test somebody said may do that.
/// Never the game's own.
#[cfg(any(windows, test))]
fn may_ask(named: &str, host: &str) -> bool { !host.contains("pathofexile") && named.split(',').any(|h| h.trim() == host) }
#[cfg(windows)]
fn real(req: &Request) -> Option<Result<Response, String>> {
    static LINE: std::sync::OnceLock<Result<crate::http::WinHttp, String>> = std::sync::OnceLock::new();
    if !may_ask(&std::env::var("WOKE_SAVED_REAL").ok()?, &req.host) { return None }
    Some(match LINE.get_or_init(|| crate::http::WinHttp::new(&crate::client::user_agent())) { Ok(line) => line.send(req), Err(e) => Err(e.clone()) })
}

impl Transport for Saved {
    fn send(&self, req: &Request) -> Result<Response, String> {
        #[cfg(windows)]
        if let Some(said) = real(req) { return said }
        // About as long as the site takes.
        std::thread::sleep(std::time::Duration::from_millis(60));
        if req.host == "web.poecdn.com" && let Some(body) = art(&req.path) { return Ok(Response { status: 200, headers: Headers(vec![("content-type".into(), "image/png".into())]), body }) }
        // What was asked for, for the test that is watching: it never leaves this PC.
        println!("asked: {}{}{}", req.host, req.path, req.body.as_ref().map(|b| format!(" {b}")).unwrap_or_default());
        // `WOKE_SAVED_SILENT=/search/`: a site that never answers those.
        if std::env::var("WOKE_SAVED_SILENT").is_ok_and(|k| req.path.contains(&k)) { std::thread::sleep(std::time::Duration::from_secs(90)); return Err("no answer".into()) }
        let own = self.of_league(req);
        let from = own.as_ref().unwrap_or(self);
        let Some(body) = from.prices(req).or_else(|| from.answer(req).map(|v| v.to_string().into_bytes())) else { return Ok(Response { status: 404, ..Response::default() }) };
        // `WOKE_SAVED_LIMIT=12:60:60` for a tight one: calls, in seconds, then shut for seconds.
        // Only for the trade site's searches; the state it answers with counts them, as the site does.
        let search = counts(req);
        let rule = std::env::var("WOKE_SAVED_LIMIT").ok().filter(|_| search).unwrap_or_else(|| "100:1:0".into());
        let span: u64 = rule.split(':').nth(1).and_then(|s| s.parse().ok()).unwrap_or(1);
        let used = if search {
            static TIMES: Mutex<Vec<Instant>> = Mutex::new(vec![]);
            let mut t = TIMES.lock().unwrap_or_else(|e| e.into_inner());
            t.retain(|t| t.elapsed().as_secs() < span);
            t.push(Instant::now());
            t.len()
        } else { 1 };
        let state = format!("{used}:{span}:0");
        let limit = [("content-type", "application/json"), ("x-rate-limit-rules", "Ip"), ("x-rate-limit-ip", &rule), ("x-rate-limit-ip-state", &state)];
        Ok(Response { status: 200, headers: Headers(limit.map(|(k, v)| (k.into(), v.into())).into()), body })
    }
}

/// Whether the trade site's limit on searches counts it: poe.ninja's price lists have "/exchange/" in their address too.
fn counts(req: &Request) -> bool { req.host == "www.pathofexile.com" && ["/search/", "/exchange/"].iter().any(|k| req.path.contains(k)) }

#[cfg(test)]
#[test]
fn only_the_trade_sites_searches_count() {
    let ask = |host: &str, path: &str| counts(&Request { host: host.into(), path: path.into(), body: None, headers: vec![], stay: false });
    for path in ["/api/trade/search/Mirage", "/api/trade2/search/poe2/Forbidden%20Rites", "/api/trade/exchange/Mirage"] { assert!(ask("www.pathofexile.com", path), "{path}") }
    assert!(!ask("www.pathofexile.com", "/api/trade2/fetch/1x0?query=s1"));
    for path in ["/poe2/api/economy/exchange/current/overview?league=Forbidden%20Rites&type=Runes", "/poe1/api/economy/exchange/current/overview?type=Currency"] { assert!(!ask("poe.ninja", path), "{path}") }
}

#[cfg(test)]
#[test]
fn only_a_named_site_is_really_asked() {
    let ask = |h: &str| may_ask("www.poelab.com, www.pathofexile.com", h);
    assert!(ask("www.poelab.com"));
    for no in ["poelab.com", "evil.www.poelab.com", "www.pathofexile.com", "poe.ninja", ""] { assert!(!ask(no), "{no}") }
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

#[cfg(test)]
#[test]
fn a_league_with_a_folder_has_only_its_own_prices() {
    let dir = std::env::temp_dir().join(format!("woke-saved-leagues-{}", std::process::id()));
    for (at, what) in [("native", "1"), ("leagues/Standard/native", "2")] {
        std::fs::create_dir_all(dir.join(at)).unwrap();
        std::fs::write(dir.join(at).join("overviews.json"), what).unwrap();
    }
    std::fs::create_dir_all(dir.join("leagues/Hardcore%20Test")).unwrap();
    let get = |league: &str| Saved(dir.clone()).send(&Request::get("poe.ninja", format!("/poe1/api/economy/current/dense/overviews?league={league}&language=en"))).map(|r| (r.status, r.body)).unwrap();
    assert_eq!((get("Test"), get("Standard"), get("Hardcore%20Test").0, get("../native")), ((200, b"1".to_vec()), (200, b"2".to_vec()), 404, (200, b"1".to_vec())));
    std::fs::remove_dir_all(dir).unwrap();
}

#[cfg(test)]
#[test]
fn poe_1_never_gets_poe_2s_prices() {
    let dir = std::env::temp_dir().join(format!("woke-saved-games-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("poe2-ninja")).unwrap();
    std::fs::write(dir.join("poe2-ninja/Currency.json"), "2").unwrap();
    let get = |game: &str| Saved(dir.clone()).prices(&Request::get("poe.ninja", format!("/{game}/api/economy/exchange/current/overview?league=X&type=Currency")));
    assert_eq!((get("poe2"), get("poe1")), (Some(b"2".to_vec()), None));
    std::fs::remove_dir_all(dir).unwrap();
}
