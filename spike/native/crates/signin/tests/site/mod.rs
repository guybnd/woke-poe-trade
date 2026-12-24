//! A made-up pathofexile.com on this PC, and a connection to it that handles
//! cookies as the app's own does. Every login in it is made up.
#![allow(dead_code)]
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};
use woke_net::cookies::{Jar, SESSION};
use woke_net::http::{Headers, Request, Response, SITE_LIMIT, Transport, Until, within};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mood { Fine, Limited, Challenge, Blocked, Down, Maintenance }

/// How an answer never comes to its end: not a byte, its headers only, or its
/// headers and then a byte now and then.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stall { Silent, Headers, Trickle }
pub const STALLS: [Stall; 3] = [Stall::Silent, Stall::Headers, Stall::Trickle];

#[derive(Clone, Debug)]
pub struct Asked { pub host: String, pub path: String, pub cookie: Option<String> }

pub struct World {
    pub mood: Mood,
    /// Only the account page is in this mood.
    pub account_mood: Option<Mood>,
    /// Cookie to account; none is a visitor.
    pub sessions: HashMap<String, Option<String>>,
    pub private: bool,
    /// The account page has no answer about this cookie.
    pub busy_for: Option<String>,
    /// Sets this cookie with its next answer to a path that has this in it.
    pub gives: Option<(String, String)>,
    /// An answer to a path that has this in it waits.
    pub holds: Option<String>,
    pub held: usize,
    /// An answer to a path that has this in it stalls, for as long as this is set.
    pub stalls: Option<(String, Stall)>,
    pub asked: Vec<Asked>,
}

#[derive(Clone)]
pub struct Site(pub Arc<(Mutex<World>, Condvar)>, pub u16);

impl Site {
    pub fn new() -> Site {
        let world = World { mood: Mood::Fine, account_mood: None, sessions: HashMap::new(), private: false, busy_for: None, gives: None, holds: None, held: 0, stalls: None, asked: vec![] };
        let server = TcpListener::bind("127.0.0.1:0").unwrap();
        let site = Site(Arc::new((Mutex::new(world), Condvar::new())), server.local_addr().unwrap().port());
        let it = site.clone();
        std::thread::spawn(move || for s in server.incoming().flatten() {
            let it = it.clone();
            std::thread::spawn(move || it.serve(s));
        });
        site
    }
    pub fn set(&self, f: impl FnOnce(&mut World)) {
        f(&mut self.0.0.lock().unwrap());
        self.0.1.notify_all();
    }
    pub fn session(&self, cookie: &str, account: Option<&str>) { self.set(|w| { w.sessions.insert(cookie.into(), account.map(Into::into)); }) }
    pub fn end(&self, cookie: &str) { self.set(|w| { w.sessions.remove(cookie); }) }
    pub fn asked(&self, part: &str) -> Vec<Asked> { self.0.0.lock().unwrap().asked.iter().filter(|a| a.path.contains(part)).cloned().collect() }
    pub fn wire(&self) -> Arc<Wire> { self.wire_for(SITE_LIMIT) }
    /// `limit`: what a call gets, in place of the app's own.
    pub fn wire_for(&self, limit: Duration) -> Arc<Wire> { Arc::new(Wire { port: self.1, jar: Arc::default(), limit }) }
    pub fn until_held(&self) { until("a held call", || self.0.0.lock().unwrap().held > 0) }

    fn serve(&self, mut s: TcpStream) {
        let _ = s.set_read_timeout(Some(Duration::from_secs(5)));
        let mut from = BufReader::new(s.try_clone().unwrap());
        let mut line = String::new();
        if from.read_line(&mut line).unwrap_or(0) == 0 { return }
        let mut words = line.split(' ');
        let (method, path) = (words.next().unwrap().to_string(), words.next().unwrap_or("/").to_string());
        let (mut host, mut cookie, mut length) = (String::new(), None, 0);
        loop {
            let mut h = String::new();
            if from.read_line(&mut h).unwrap_or(0) == 0 || h == "\r\n" { break }
            let Some((k, v)) = h.trim_end().split_once(": ") else { continue };
            match k.to_ascii_lowercase().as_str() {
                "host" => host = v.into(),
                "cookie" => cookie = v.split("; ").find_map(|c| c.strip_prefix(&format!("{SESSION}="))).map(String::from),
                "content-length" => length = v.parse().unwrap(),
                _ => {}
            }
        }
        let mut body = vec![0; length];
        let _ = from.read_exact(&mut body);

        let mut w = self.0.0.lock().unwrap();
        w.asked.push(Asked { host, path: path.clone(), cookie: cookie.clone() });
        // As it was when the call came in, however late the answer.
        let (status, mut headers, body) = answer(&w, &method, &path, cookie.as_deref(), &String::from_utf8_lossy(&body));
        if let Some((_, c)) = w.gives.take_if(|(part, _)| path.contains(part.as_str())) {
            headers.push(format!("Set-Cookie: {SESSION}={c}; path=/; domain=.pathofexile.com; secure; HttpOnly"));
        }
        if w.holds.as_ref().is_some_and(|part| path.contains(part.as_str())) {
            w.held += 1;
            w = self.0.1.wait_while(w, |w| w.holds.is_some()).unwrap();
            w.held -= 1;
        }
        if let Some((_, how)) = w.stalls.clone().filter(|(part, _)| path.contains(part.as_str())) {
            w.held += 1;
            drop(w);
            // More is promised than ever comes, and what did come reads as a refusal.
            if how != Stall::Silent { let _ = write!(s, "HTTP/1.1 401 X\r\nContent-Length: 1000000\r\n\r\n"); }
            while self.0.0.lock().unwrap().stalls.is_some() {
                if how == Stall::Trickle && s.write_all(b" ").is_err() { break }
                std::thread::sleep(Duration::from_millis(10));
            }
            self.0.0.lock().unwrap().held -= 1;
            return;
        }
        drop(w);
        let _ = write!(s, "HTTP/1.1 {status} X\r\n{}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", headers.join("\r\n"), body.len());
    }
}

fn answer(w: &World, method: &str, path: &str, cookie: Option<&str>, body: &str) -> (u16, Vec<String>, String) {
    let json = |status, body: String| (status, vec!["Content-Type: application/json".to_string(), "X-Rate-Limit-Rules: Ip".into(), "X-Rate-Limit-Ip: 100:10:60".into(), "X-Rate-Limit-Ip-State: 1:10:0".into()], body);
    let page = |status, extra: &str, body: &str| (status, if extra.is_empty() { vec!["Content-Type: text/html".to_string()] } else { vec!["Content-Type: text/html".into(), extra.to_string()] }, body.to_string());
    let forbidden = || json(403, r#"{"error":{"code":6,"message":"Forbidden"}}"#.into());
    let account = cookie.and_then(|c| w.sessions.get(c)).cloned().flatten();
    match w.account_mood.filter(|_| path == "/my-account").unwrap_or(w.mood) {
        Mood::Fine => {}
        Mood::Limited => return page(429, "Retry-After: 1", r#"{"error":{"code":3,"message":"Rate limit exceeded"}}"#),
        Mood::Challenge => return page(403, "cf-mitigated: challenge", "<!DOCTYPE html><title>Just a moment...</title>"),
        Mood::Blocked => return page(403, "", "error code: 1020"),
        Mood::Down => return page(503, "", "<html>Down for maintenance"),
        Mood::Maintenance => return page(302, "Location: /maintenance", ""),
    }
    if path == "/my-account" && cookie.is_some() && cookie == w.busy_for.as_deref() { return page(503, "", "busy") }
    let route = path.split('?').next().unwrap();
    match route {
        "/my-account" => match account {
            Some(name) => page(200, "", &format!("<html><head><title>View Profile - Path of Exile - {name}</title></head><body style='background:#123'>{name}")),
            None => page(302, "Location: /login", ""),
        },
        "/login" => page(200, "", "<title>Log in</title><a href=/signed>Sign in</a><script>setTimeout(()=>location='/signed',300)</script>"),
        // Only the real window comes here (examples/window.rs).
        "/signed" => page(200, "Set-Cookie: POESESSID=made-up-login; Path=/; HttpOnly; Max-Age=86400", "<title>Signed in</title>Signed in"),
        "/visits" => page(200, "Set-Cookie: POESESSID=made-up-visitor; Path=/; HttpOnly; Max-Age=86400", "<title>A visit</title>A visit"),
        // The trade site's own pages, for the real browser (examples/tool.rs).
        _ if route.starts_with("/trade/") || route.starts_with("/trade2/") => page(200, "", &trade_page(path, account.as_deref())),
        "/elsewhere" => page(200, "", "<title>elsewhere</title><script>fetch('/read?'+encodeURIComponent(document.cookie))</script>Another site"),
        "/frames" => page(200, "", &format!("<title>frames</title><iframe src='{}'></iframe>", path.split_once("?of=").map_or("", |p| p.1))),
        _ if route.contains("/search/") => json(200, r#"{"id":"Q","total":1,"result":["i0"]}"#.into()),
        _ if route.contains("/fetch/") => {
            // The pass only comes to those signed in.
            let pass = if account.is_some() { r#","hideout_token":"made.up.pass""# } else { "" };
            json(200, format!(r#"{{"result":[{{"id":"i0","item":{{"ilvl":80}},"listing":{{"indexed":"2026-12-21T11:00:00Z","fee":1,"price":{{"amount":1,"currency":"chaos"}},"account":{{"name":"Seller#0001"}}{pass}}}}}]}}"#))
        }
        _ if route.ends_with("/whisper") => if account.is_some() && method == "POST" && body.contains("token") { json(200, r#"{"success":true}"#.into()) } else { json(401, r#"{"error":{"code":8,"message":"Unauthorized"}}"#.into()) },
        _ if route.starts_with("/character-window/") || route.starts_with("/api/stash/") => match account {
            Some(_) if !w.private => json(200, if route.contains("stash") { r#"{"numTabs":0,"tabs":[],"items":[]}"#.into() } else { "[]".to_string() }),
            _ => forbidden(),
        },
        _ if route.contains("/history/") => if account.is_some() { json(200, r#"{"result":[]}"#.into()) } else { json(401, r#"{"error":{"code":8,"message":"Unauthorized"}}"#.into()) },
        _ => json(404, r#"{"error":{"code":1,"message":"Resource not found"}}"#.into()),
    }
}

/// Says who is signed in, has two results, and does what its address says after
/// `do=`: `to=` goes there, `pop=` opens a window on it.
fn trade_page(path: &str, account: Option<&str>) -> String {
    let who = account.map_or("visitor".into(), |a| format!("in as {a}"));
    let does = if let Some((_, url)) = path.split_once("?to=") { format!("setTimeout(()=>location='{url}',500)") }
        else if let Some((_, url)) = path.split_once("?pop=") { format!("window.open('{url}')") }
        // Long, says how far it is scrolled, and scrolls by itself on the first visit only.
        else if path.contains("?tall") { "const t=document.title;document.body.style.height='5000px';onscroll=()=>document.title=t+', at '+Math.round(scrollY);if(!localStorage.tall)setTimeout(()=>{localStorage.tall=1;scrollTo(0,900)},700)".into() } else { String::new() };
    format!("<title>{who}</title><body style='margin:0;background:#1e90b4'><div class=resultset><div class=row data-id=1>a</div><div class=row data-id=2>b</div></div><script>{does}</script>")
}

/// `WinHttp` in small: plain HTTP to the made-up site, whatever host is asked
/// for, with the app's own limit on a call.
pub struct Wire { port: u16, jar: Arc<Jar>, limit: Duration }
impl Transport for Wire {
    fn jar(&self) -> Option<&Jar> { Some(&self.jar) }
    fn send(&self, req: &Request) -> Result<Response, String> {
        let (port, jar, ask) = (self.port, self.jar.clone(), req.clone());
        within(&req.host, Some(self.limit), move |until| call(port, &jar, &ask, until))
    }
}
fn call(port: u16, jar: &Jar, req: &Request, until: &Until) -> Result<Response, String> {
    let no = |e: std::io::Error| format!("Failed to fetch: {e}");
    let (cookies, turn) = jar.header_now(&req.host, &req.path);
    let mut s = TcpStream::connect(("127.0.0.1", port)).map_err(no)?;
    let body = req.body.clone().unwrap_or_default();
    let mut head = format!("{} {} HTTP/1.1\r\nHost: {}\r\nContent-Length: {}\r\n", if req.body.is_some() { "POST" } else { "GET" }, req.path, req.host, body.len());
    if let Some(c) = cookies { head += &format!("Cookie: {c}\r\n") }
    s.write_all(format!("{head}\r\n{body}").as_bytes()).map_err(no)?;
    let mut all = vec![];
    s.set_read_timeout(Some(Duration::from_millis(20))).map_err(no)?;
    let mut some = [0; 4096];
    loop {
        if until.over() { return Err("Failed to fetch".into()) }
        match s.read(&mut some) {
            Ok(0) => break,
            Ok(n) => all.extend(&some[..n]),
            Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {}
            Err(e) => return Err(no(e)),
        }
    }
    let at = all.windows(4).position(|w| w == b"\r\n\r\n").ok_or("Failed to fetch")?;
    let head = String::from_utf8_lossy(&all[..at]).into_owned();
    let mut lines = head.split("\r\n");
    let status = lines.next().unwrap().split(' ').nth(1).unwrap().parse().unwrap();
    let mut headers = Headers::new(lines.filter_map(|l| l.split_once(": ")));
    for (_, set) in headers.0.iter().filter(|(k, _)| k == "set-cookie") { jar.take_for(&req.host, set, turn) }
    headers.0.retain(|(k, _)| k != "set-cookie");
    Ok(Response { status, headers, body: all[at + 4..].to_vec() })
}

/// No site at all.
pub struct Offline(pub Jar);
impl Transport for Offline {
    fn jar(&self) -> Option<&Jar> { Some(&self.0) }
    fn send(&self, _: &Request) -> Result<Response, String> { Err("Failed to fetch".into()) }
}

pub fn until(what: &str, ok: impl Fn() -> bool) {
    let end = Instant::now() + Duration::from_secs(10);
    while !ok() {
        assert!(Instant::now() < end, "never: {what}");
        std::thread::sleep(Duration::from_millis(2));
    }
}
