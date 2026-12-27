//! The server over a real port of this computer: who gets in, what it
//! answers, the line both ways, and that nothing stays when no tab is left.
use std::io::{Read, Write};
use std::net::{Shutdown, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use woke_tab::{Answer, App, Ask, Line, Listen, Options, Say, Server};

#[derive(Default)]
struct Seen { made: AtomicUsize, apps: AtomicUsize, lines: AtomicUsize, afar: AtomicBool, /** How long the app takes to let a line in, in ms. */ slow: AtomicUsize, asks: Mutex<Vec<Ask>>, says: Mutex<Vec<Say>> }
struct Page(Arc<Seen>);
struct Echo(Say, Arc<Seen>);
impl App for Page {
    fn ask(&self, ask: Ask) -> Answer {
        self.0.asks.lock().unwrap().push(ask);
        // As a site might answer a request that was passed on.
        Answer { status: 200, headers: ["content-type: text/plain", "Access-Control-Allow-Origin: *", "X-Frame-Options: ALLOWALL", "clear-site-data: \"*\"", "bad: a\r\nset-cookie: x=1"].map(Into::into).to_vec(), body: b"settings".to_vec() }
    }
    fn line(&self, say: Say, afar: bool) -> Box<dyn Line> {
        std::thread::sleep(Duration::from_millis(self.0.slow.load(SeqCst) as u64));
        self.0.lines.fetch_add(1, SeqCst);
        self.0.says.lock().unwrap().push(say.clone());
        self.0.afar.store(afar, SeqCst);
        say("hello".into());
        Box::new(Echo(say, self.0.clone()))
    }
}
impl Drop for Page { fn drop(&mut self) { self.0.apps.fetch_sub(1, SeqCst); } }
impl Line for Echo { fn hear(&mut self, words: &str) { (self.0)(format!("heard {words}")) } }
impl Drop for Echo { fn drop(&mut self) { self.1.lines.fetch_sub(1, SeqCst); } }

fn folder(name: &str) -> PathBuf {
    let f = std::env::temp_dir().join(format!("woke-tab-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&f);
    f
}
/// Always a port of its own: tests run side by side.
fn start(name: &str, listen: Option<&str>, idle: Duration) -> (Server, Arc<Seen>) {
    let seen: Arc<Seen> = Arc::default();
    let s = seen.clone();
    let listen = listen.map(|l| Listen { port: free(), ..Listen::of(&[format!("--listen={l}")]).unwrap().unwrap() });
    let make = move || { s.made.fetch_add(1, SeqCst); s.apps.fetch_add(1, SeqCst); Arc::new(Page(s.clone())) as Arc<dyn App> };
    (Server::start(Options { listen, key_file: folder(name).join("key"), make: Arc::new(make), idle }).unwrap(), seen)
}
fn free() -> u16 { std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port() }
const LONG: Duration = Duration::from_secs(60);

fn send(port: u16, text: &str) -> String {
    let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
    s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    s.write_all(text.replace('\n', "\r\n").as_bytes()).unwrap();
    let mut all = vec![];
    let _ = s.read_to_end(&mut all);
    String::from_utf8_lossy(&all).into_owned()
}
fn status(answer: &str) -> u16 { answer.split(' ').nth(1).and_then(|s| s.parse().ok()).unwrap_or(0) }
fn get(port: u16, path: &str, more: &str) -> String { send(port, &format!("GET {path} HTTP/1.1\nHost: 127.0.0.1:{port}\n{more}\n")) }
/// Through the link, as the browser does. The cookie it got.
fn enter(s: &Server) -> String {
    let link = s.link().unwrap();
    let path = link.strip_prefix(&format!("http://woke.localhost:{}", s.port())).unwrap();
    let a = get(s.port(), path, "Sec-Fetch-Site: none\n");
    assert_eq!(status(&a), 200, "{a}");
    assert!(a.contains("refresh: 0;url=/\r\n"));
    let cookie = a.lines().find_map(|l| l.strip_prefix("set-cookie: ")).unwrap();
    assert!(cookie.contains("; HttpOnly; SameSite=Strict"), "{cookie}");
    format!("Cookie: other=1; {}\n", cookie.split(';').next().unwrap())
}
fn until(what: impl Fn() -> bool) { let from = Instant::now(); while !what() { assert!(from.elapsed() < Duration::from_secs(5)); std::thread::sleep(Duration::from_millis(5)) } }

#[test]
fn a_tab_from_the_app_gets_everything() {
    let (s, seen) = start("in", None, LONG);
    assert_eq!(seen.made.load(SeqCst), 0, "nothing is made before a tab is let in");
    let (port, key) = (s.port(), enter(&s));
    assert_eq!(seen.made.load(SeqCst), 0);
    let a = get(port, "/config?x=1", &format!("{key}Sec-Fetch-Site: same-origin\n"));
    assert_eq!(status(&a), 200);
    assert!(a.ends_with("\r\n\r\nsettings"));
    let a = send(port, &format!("POST /proxy/x HTTP/1.1\nHost: localhost:{port}\nOrigin: http://localhost:{port}\n{key}Content-Length: 4\n\nbodyand more"));
    assert_eq!(status(&a), 200, "{a}");
    let asks = seen.asks.lock().unwrap();
    assert_eq!((asks[0].method.as_str(), asks[0].path.as_str()), ("GET", "/config?x=1"));
    assert_eq!((asks[1].method.as_str(), asks[1].body.as_slice()), ("POST", b"body".as_slice()));
    assert!(asks.iter().all(|a| a.headers.iter().all(|h| h.0 != "cookie")), "the key stays in the server");
    assert_eq!(seen.made.load(SeqCst), 1);
}
#[test]
fn no_answer_can_be_framed_read_elsewhere_or_carry_a_sites_own_rules() {
    let (s, _) = start("headers", None, LONG);
    let a = get(s.port(), "/", &enter(&s)).to_lowercase();
    for has in ["x-frame-options: deny\r\n", "x-content-type-options: nosniff", "cross-origin-resource-policy: same-origin", "cross-origin-opener-policy: same-origin", "cache-control: no-store", "referrer-policy: same-origin"] { assert!(a.contains(has), "{has}") }
    for not in ["access-control", "allowall", "clear-site-data", "set-cookie"] { assert!(!a.contains(not), "{not}") }
}
#[test]
fn everyone_else_is_kept_out() {
    let (s, seen) = start("out", None, LONG);
    let (p, key) = (s.port(), enter(&s));
    let to = |head: &str| status(&send(p, &format!("{head}\n\n").replace("PORT", &p.to_string()).replace("KEY\n", &key)));
    // Another program, or a page opened by hand: no key.
    assert!(get(p, "/config", "").contains("Right-click the Woke PoE Trade icon"));
    let name = key.trim().rsplit_once("; ").unwrap().1.split_once('=').unwrap().0.to_string();
    for (why, head) in [
        ("no key", "GET /config HTTP/1.1\nHost: 127.0.0.1:PORT".to_string()),
        ("a wrong key", format!("GET /config HTTP/1.1\nHost: 127.0.0.1:PORT\nCookie: {name}={}", "A".repeat(43))),
        ("an empty key", format!("GET /config HTTP/1.1\nHost: 127.0.0.1:PORT\nCookie: {name}=")),
        ("the key of another port", format!("GET /config HTTP/1.1\nHost: 127.0.0.1:PORT\n{}", key.trim().replace(&name, "woke-tab-1"))),
        ("a name under ours", "GET /config HTTP/1.1\nKEY\nHost: evil.localhost:PORT".into()),
        ("a name that leads here", "GET /config HTTP/1.1\nKEY\nHost: evil.example:PORT".into()),
        ("another port of this name", "GET /config HTTP/1.1\nKEY\nHost: 127.0.0.1:1".into()),
        ("no port", "GET /config HTTP/1.1\nKEY\nHost: 127.0.0.1".into()),
        ("no host", "GET /config HTTP/1.1\nKEY\nAccept: *".into()),
        ("two hosts", "GET /config HTTP/1.1\nKEY\nHost: 127.0.0.1:PORT\nHost: evil.example:PORT".into()),
        ("another site", "GET /config HTTP/1.1\nKEY\nHost: 127.0.0.1:PORT\nSec-Fetch-Site: cross-site".into()),
        ("another program's page", "GET /config HTTP/1.1\nKEY\nHost: 127.0.0.1:PORT\nSec-Fetch-Site: same-site".into()),
        ("another site's script", "GET /config HTTP/1.1\nKEY\nHost: 127.0.0.1:PORT\nOrigin: https://evil.example".into()),
        ("a sandboxed page", "GET /config HTTP/1.1\nKEY\nHost: 127.0.0.1:PORT\nOrigin: null".into()),
        ("a page on another port", "GET /config HTTP/1.1\nKEY\nHost: 127.0.0.1:PORT\nOrigin: http://127.0.0.1:3000".into()),
        ("another name for here", "GET /config HTTP/1.1\nKEY\nHost: 127.0.0.1:PORT\nOrigin: http://localhost:PORT".into()),
        ("two origins", "GET /config HTTP/1.1\nKEY\nHost: 127.0.0.1:PORT\nOrigin: http://127.0.0.1:PORT\nOrigin: https://evil.example".into()),
        ("a form that doesn't say where from", "POST /proxy/www.pathofexile.com/api/trade/whisper HTTP/1.1\nKEY\nHost: 127.0.0.1:PORT\nContent-Length: 0".into()),
        ("a line that doesn't say where from", "GET /events HTTP/1.1\nKEY\nHost: 127.0.0.1:PORT\nUpgrade: websocket\nSec-WebSocket-Version: 13\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==".into()),
        ("another site's line", "GET /events HTTP/1.1\nKEY\nHost: 127.0.0.1:PORT\nOrigin: https://evil.example\nUpgrade: websocket\nSec-WebSocket-Version: 13\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==".into()),
        ("a line without a key", "GET /events HTTP/1.1\nHost: 127.0.0.1:PORT\nOrigin: http://127.0.0.1:PORT\nUpgrade: websocket\nSec-WebSocket-Version: 13\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==".into()),
        ("a line elsewhere", "GET /config HTTP/1.1\nKEY\nHost: 127.0.0.1:PORT\nOrigin: http://127.0.0.1:PORT\nUpgrade: websocket\nSec-WebSocket-Version: 13\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==".into()),
        ("a wrong code", "GET /open?code=nope HTTP/1.1\nHost: 127.0.0.1:PORT".into()),
        ("no code", "GET /open?code= HTTP/1.1\nHost: 127.0.0.1:PORT".into()),
        ("a method nobody needs", "OPTIONS /config HTTP/1.1\nKEY\nHost: 127.0.0.1:PORT\nOrigin: http://127.0.0.1:PORT".into()),
    ] { assert_eq!(to(&head.replace("KEY\n", key.as_str())), 403, "{why}") }
    // Not even an answer.
    for (why, head) in [
        ("a proxy's request", "GET http://127.0.0.1:PORT/config HTTP/1.1\nKEY\nHost: 127.0.0.1:PORT"),
        ("an old browser", "GET /config HTTP/1.0\nKEY\nHost: 127.0.0.1:PORT"),
        ("a header over two lines", "GET /config HTTP/1.1\nKEY\nHost: 127.0.0.1:PORT\nA: b\n c"),
        ("a space before the colon", "GET /config HTTP/1.1\nKEY\nHost : 127.0.0.1:PORT"),
    ] { assert_eq!(to(&head.replace("KEY\n", key.as_str())), 0, "{why}") }
    for (status_, length) in [(413, "99999999"), (400, "-1"), (400, "1\nContent-Length: 2")] {
        assert_eq!(to(&format!("POST /proxy/x HTTP/1.1\n{key}Host: 127.0.0.1:PORT\nOrigin: http://127.0.0.1:PORT\nContent-Length: {length}")), status_);
    }
    assert_eq!(to(&format!("POST /proxy/x HTTP/1.1\n{key}Host: 127.0.0.1:PORT\nOrigin: http://127.0.0.1:PORT\nTransfer-Encoding: chunked")), 411);
    assert!(seen.asks.lock().unwrap().is_empty());
    assert_eq!((seen.made.load(SeqCst), seen.lines.load(SeqCst)), (0, 0));
}
#[test]
fn a_link_in_a_chat_opens_it_but_a_page_cant_use_one() {
    let (s, _) = start("link", None, LONG);
    let link = s.link().unwrap();
    let path = &link[link.find("/open").unwrap()..];
    assert_eq!(status(&get(s.port(), path, "Sec-Fetch-Site: cross-site\nSec-Fetch-Dest: document\n")), 200);
    assert_eq!(status(&get(s.port(), path, "Sec-Fetch-Site: cross-site\nSec-Fetch-Dest: iframe\n")), 403);
    assert_eq!(status(&get(s.port(), path, "Origin: https://evil.example\nSec-Fetch-Dest: document\n")), 403);
}

// ---- the line ----

struct Tab(TcpStream);
impl Tab {
    fn open(port: u16, key: &str) -> Tab {
        let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
        s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        s.write_all(format!("GET /events HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nOrigin: http://127.0.0.1:{port}\r\n{}\r\nConnection: Upgrade\r\nUpgrade: websocket\r\nSec-WebSocket-Version: 13\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\n\r\n", key.trim()).as_bytes()).unwrap();
        let mut head = vec![];
        while !head.ends_with(b"\r\n\r\n") { let mut b = [0]; s.read_exact(&mut b).unwrap(); head.push(b[0]) }
        let head = String::from_utf8(head).unwrap();
        assert!(head.starts_with("HTTP/1.1 101 ") && head.contains("s3pPLMBiTxaQ9kYGzzhZRbK+xOo="), "{head}");
        Tab(s)
    }
    fn put(&mut self, first: u8, words: &[u8]) {
        let mut f = vec![first];
        match words.len() { n @ ..126 => f.push(0x80 | n as u8), n @ 126..65536 => { f.push(0x80 | 126); f.extend((n as u16).to_be_bytes()) } n => { f.push(0x80 | 127); f.extend((n as u64).to_be_bytes()) } }
        let mask = [1, 2, 3, 250];
        f.extend(mask);
        f.extend(words.iter().zip(mask.iter().cycle()).map(|(w, m)| w ^ m));
        self.0.write_all(&f).unwrap();
    }
    fn read(&mut self) -> Option<(u8, Vec<u8>)> {
        let mut n = |n: usize| { let mut b = vec![0; n]; self.0.read_exact(&mut b).ok().map(|()| b) };
        let h = n(2)?;
        let long = match h[1] { 126 => u16::from_be_bytes(n(2)?.try_into().unwrap()) as usize, 127 => u64::from_be_bytes(n(8)?.try_into().unwrap()) as usize, l => l as usize };
        Some((h[0] & 15, n(long)?))
    }
    fn text(&mut self) -> String { let (kind, words) = loop { let r = self.read().unwrap(); if r.0 != 9 { break r } }; assert_eq!(kind, 1); String::from_utf8(words).unwrap() }
}

#[test]
fn words_go_both_ways_at_every_length() {
    let (s, seen) = start("line", None, LONG);
    let mut t = Tab::open(s.port(), &enter(&s));
    assert_eq!(t.text(), "hello");
    for long in [0, 125, 126, 65_535, 65_536] {
        let words = "é".repeat(long / 2);
        t.put(0x81, words.as_bytes());
        assert!(t.text() == format!("heard {words}"), "{long}");
    }
    // In parts, with a question between them, the letter cut in two.
    t.put(0x01, &[b'a', 0xc3]);
    t.put(0x89, b"there?");
    t.put(0x80, &[0xa9]);
    assert_eq!(t.read(), Some((10, b"there?".to_vec())));
    assert_eq!(t.text(), "heard aé");
    // From any thread.
    let say = seen.says.lock().unwrap()[0].clone();
    std::thread::spawn(move || say("later".into())).join().unwrap();
    assert_eq!(t.text(), "later");
    t.put(0x88, &1000u16.to_be_bytes());
    assert_eq!(t.read(), Some((8, 1000u16.to_be_bytes().to_vec())));
    until(|| seen.lines.load(SeqCst) == 0);
}
/// The page asks for the settings as soon as it's connected, and the app gives them to the line it knows.
#[test]
fn the_app_knows_a_line_before_its_page_does() {
    let (s, seen) = start("knows", None, LONG);
    seen.slow.store(150, SeqCst);
    let mut t = Tab::open(s.port(), &enter(&s));
    assert_eq!(seen.lines.load(SeqCst), 1);
    assert_eq!(t.text(), "hello");
}
#[test]
fn what_no_browser_sends_ends_the_line() {
    let (s, seen) = start("odd", None, LONG);
    let key = enter(&s);
    let ends = |code: u16, bytes: &[u8]| {
        let mut t = Tab::open(s.port(), &key);
        t.text();
        t.0.write_all(bytes).unwrap();
        assert_eq!(t.read(), Some((8, code.to_be_bytes().to_vec())), "{bytes:?}");
        assert_eq!(t.read(), None);
    };
    ends(1002, &[0x81, 1, b'a']);
    ends(1002, &[0xc1, 0x81, 0, 0, 0, 0, b'a']);
    ends(1002, &[0x80, 0x80, 0, 0, 0, 0]);
    ends(1002, &[0x09, 0x80, 0, 0, 0, 0]);
    ends(1003, &[0x82, 0x80, 0, 0, 0, 0]);
    ends(1007, &[0x81, 0x81, 0, 0, 0, 0, 0xff]);
    // Says it's endless: nothing is put aside for it.
    ends(1009, &[0x81, 0xff, 0x7f, 255, 255, 255, 255, 255, 255, 255, 0, 0, 0, 0]);
    until(|| seen.lines.load(SeqCst) == 0);
}

// ---- coming and going ----

#[test]
fn nothing_stays_when_no_tab_is_left() {
    let (s, seen) = start("idle", None, Duration::from_millis(300));
    let (port, key) = (s.port(), enter(&s));
    let mut t = Tab::open(port, &key);
    t.text();
    std::thread::sleep(Duration::from_millis(600));
    t.put(0x81, b"still here");
    assert_eq!(t.text(), "heard still here");
    assert!(!s.is_over());
    drop(t);
    until(|| s.is_over());
    until(|| seen.apps.load(SeqCst) == 0);
    until(|| TcpStream::connect(("127.0.0.1", port)).is_err());
    assert_eq!(s.link(), None);
}
#[test]
fn a_link_nobody_follows_lets_it_end_too_and_strangers_dont_keep_it() {
    let (s, _) = start("unused", None, Duration::from_millis(300));
    s.link().unwrap();
    let (port, from) = (s.port(), Instant::now());
    while !s.is_over() { assert!(from.elapsed() < Duration::from_secs(3)); if let Ok(mut c) = TcpStream::connect(("127.0.0.1", port)) { let _ = c.write_all(b"GET / HTTP/1.1\r\n\r\n"); } std::thread::sleep(Duration::from_millis(20)) }
}
#[test]
fn a_change_of_games_makes_all_anew_and_the_key_stays_good() {
    let (s, seen) = start("renew", None, LONG);
    let key = enter(&s);
    let mut t = Tab::open(s.port(), &key);
    t.text();
    s.renew();
    // Ended without a word, so the page comes back by itself.
    assert_eq!(t.read(), None);
    until(|| seen.apps.load(SeqCst) == 0);
    let mut t = Tab::open(s.port(), &key);
    assert_eq!(t.text(), "hello");
    assert_eq!(seen.made.load(SeqCst), 2);
    s.stop();
    assert_eq!(t.read(), None);
    until(|| seen.apps.load(SeqCst) == 0);
}
#[test]
fn those_without_the_key_fill_only_their_own_places_and_keep_nothing_up() {
    let (s, _) = start("many", None, Duration::from_millis(700));
    enter(&s);
    let all: Vec<_> = (0..32).map(|_| TcpStream::connect(("127.0.0.1", s.port())).unwrap()).collect();
    std::thread::sleep(Duration::from_millis(100));
    let mut one = TcpStream::connect(("127.0.0.1", s.port())).unwrap();
    one.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    assert!(matches!(one.read(&mut [0]), Ok(0) | Err(_)));
    let from = Instant::now();
    until(|| s.is_over());
    assert!(from.elapsed() < Duration::from_secs(2));
    for a in all { let _ = a.shutdown(Shutdown::Both); }
}
#[test]
fn a_tab_that_only_hears_is_still_asked_whether_it_is_there() {
    let (s, seen) = start("asked", None, LONG);
    let mut t = Tab::open(s.port(), &enter(&s));
    assert_eq!(t.text(), "hello");
    let say = seen.says.lock().unwrap()[0].clone();
    let go = Arc::new(AtomicBool::new(true));
    let on = go.clone();
    let talks = std::thread::spawn(move || while on.load(SeqCst) { say("news".into()); std::thread::sleep(Duration::from_millis(50)) });
    let from = Instant::now();
    while t.read().unwrap().0 != 9 { assert!(from.elapsed() < Duration::from_secs(4)) }
    go.store(false, SeqCst);
    talks.join().unwrap();
}
#[test]
fn this_computers_own_link_is_soon_used_up() {
    let seen: Arc<Seen> = Arc::default();
    let make = move || { seen.apps.fetch_add(1, SeqCst); Arc::new(Page(seen.clone())) as Arc<dyn App> };
    let s = Server::start_within(Options { listen: None, key_file: folder("used").join("key"), make: Arc::new(make), idle: LONG }, Duration::from_millis(500)).unwrap();
    let link = s.link().unwrap();
    let path = &link[link.find("/open").unwrap()..];
    assert_eq!(status(&get(s.port(), path, "")), 200);
    assert_eq!(status(&get(s.port(), path, "")), 200, "a browser may load it twice");
    std::thread::sleep(Duration::from_millis(600));
    assert_eq!(status(&get(s.port(), path, "")), 403);
}
#[test]
fn with_listen_it_stays_and_a_device_stays_in() {
    let (s, seen) = start("listen", Some("127.0.0.1"), Duration::from_millis(100));
    let key = enter(&s);
    assert_eq!(status(&get(s.port(), "/", &key)), 200);
    until(|| seen.apps.load(SeqCst) == 0);
    assert!(!s.is_over());
    assert_eq!(status(&get(s.port(), "/", &key)), 200);
    // Only this computer can reach it: no link for others.
    assert_eq!(s.link_from_afar(), None);
    // The app starts again, on the same port.
    let port = s.port();
    s.stop();
    let page = seen.clone();
    let make = move || { page.apps.fetch_add(1, SeqCst); Arc::new(Page(page.clone())) as Arc<dyn App> };
    let again = Server::start(Options { listen: Some(Listen { ip: "127.0.0.1".parse().unwrap(), port, name: None }), key_file: folder_of("listen"), make: Arc::new(make), idle: LONG }).unwrap();
    assert_eq!(status(&get(port, "/", &key)), 200);
    drop(again);
    std::fs::remove_dir_all(folder_of("listen").parent().unwrap()).unwrap();
}
fn folder_of(name: &str) -> PathBuf { std::env::temp_dir().join(format!("woke-tab-{name}-{}", std::process::id())).join("key") }
#[test]
fn on_every_address_only_the_one_that_was_asked_counts() {
    let (s, seen) = start("all", Some("0.0.0.0"), LONG);
    let (p, key) = (s.port(), enter(&s));
    let with = |host: &str| status(&send(p, &format!("GET / HTTP/1.1\nHost: {host}:{p}\n{key}\n")));
    assert_eq!(with("127.0.0.1"), 200);
    assert_eq!(with("localhost"), 200);
    assert_eq!(with("WOKE.localhost"), 200);
    assert_eq!(with("0.0.0.0"), 403);
    assert_eq!(with("192.168.1.5"), 403);
    // Its link for a phone says this computer's own address, and works there.
    if let Some(link) = s.link_from_afar() {
        let host = link.strip_prefix("http://").unwrap().split('/').next().unwrap();
        let mut c = TcpStream::connect(host).unwrap();
        c.write_all(format!("GET {} HTTP/1.1\r\nHost: {host}\r\n\r\n", &link[link.find("/open").unwrap()..]).as_bytes()).unwrap();
        let mut a = String::new();
        c.read_to_string(&mut a).unwrap();
        assert!(a.starts_with("HTTP/1.1 200") && a.contains("Max-Age="), "{a}");
        // It's this computer all the same, by whichever address.
        Tab::open(p, &key).text();
        assert!(!seen.afar.load(SeqCst));
    }
}
