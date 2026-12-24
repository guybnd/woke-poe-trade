//! The HTTP client: WinHTTP, which Windows ships. It brings TLS, the PC's proxy
//! settings, gzip and HTTP/2, and adds no crate of its own to the program.
use crate::cookies::Jar;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::time::{Duration, Instant};

/// The only sites the app talks to, as today's proxy allows them.
pub const HOSTS: [&str; 19] =
    [crate::art::HOST, "www.pathofexile.com", "ru.pathofexile.com", "pathofexile.tw", "poe.kakaogames.com", "poe.ninja", "api.poeplanner.com",
    // Game data, the latest version, and the labyrinth of the day.
    "raw.githubusercontent.com", "api.github.com", "www.poelab.com", "poelab.com",
    // Where a pasted build link leads (woke_pob::HOSTS).
    "pobb.in", "pastebin.com", "pastebinp.com", "maxroll.gg", "api.pob.codes", "rentry.co", "poedb.tw", "poe2db.tw"];

/// What a page's fetch() says when there is no answer at all.
pub const FAILED: &str = "Failed to fetch";

/// What the game's site gets for one call, from connecting to the last byte of
/// the answer, redirects included. Today's app gives its signed-in calls this
/// (woke/personal/index.ts) and the others none. A trade search gives up
/// sooner by itself (trade/ask.rs).
pub const SITE_LIMIT: Duration = Duration::from_secs(30);

/// Other sites have only the usual limits of a connection.
pub fn limit_for(host: &str) -> Option<Duration> {
    matches!(host, "www.pathofexile.com" | "ru.pathofexile.com" | "pathofexile.tw" | "poe.kakaogames.com").then_some(SITE_LIMIT)
}
/// A site that ran out of time, as today's app words it.
pub fn no_answer(host: &str) -> String {
    format!("{} did not answer.", host.strip_prefix("www.").unwrap_or(host))
}

/// The time a call has.
pub struct Until {
    end: Option<Instant>,
    dropped: Arc<AtomicBool>,
}
impl Until {
    /// None: no limit.
    pub fn left(&self) -> Option<Duration> {
        self.end.map(|e| e.saturating_duration_since(Instant::now()))
    }
    /// Nobody waits for the answer any longer: nothing of it may count.
    pub fn over(&self) -> bool {
        self.dropped.load(SeqCst) || self.left().is_some_and(|l| l.is_zero())
    }
}

/// Runs a call and stops waiting for it at its limit, whatever it hangs on. The
/// call itself is on a thread of its own, which ends when the connection does:
/// a WinHTTP call that waits can't safely be cut off from outside.
pub fn within(host: &str, limit: Option<Duration>, call: impl FnOnce(&Until) -> Result<Response, String> + Send + 'static) -> Result<Response, String> {
    let dropped = Arc::new(AtomicBool::new(false));
    let end = limit.map(|l| Instant::now() + l);
    let until = Until { end, dropped: dropped.clone() };
    let Some(limit) = limit else { return call(&until) };
    let (tell, answer) = channel();
    std::thread::Builder::new().name("woke-call".into()).spawn(move || { let _ = tell.send(call(&until)); }).map_err(|_| FAILED)?;
    match answer.recv_timeout(limit) {
        // The call saw that its time is up a moment before this did.
        Err(_) | Ok(Err(_)) if end.is_some_and(|e| Instant::now() >= e) => { dropped.store(true, SeqCst); Err(no_answer(host)) }
        Ok(answer) => answer,
        Err(why) => {
            dropped.store(true, SeqCst);
            Err(if why == RecvTimeoutError::Timeout { no_answer(host) } else { FAILED.into() })
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Headers(pub Vec<(String, String)>);

impl Headers {
    pub fn new<K: AsRef<str>, V: Into<String>>(pairs: impl IntoIterator<Item = (K, V)>) -> Self {
        Headers(pairs.into_iter().map(|(k, v)| (k.as_ref().to_ascii_lowercase(), v.into())).collect())
    }
    /// A header sent twice reads as one, joined with a comma.
    pub fn get(&self, name: &str) -> Option<String> {
        let found: Vec<&str> = self.0.iter().filter(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str()).collect();
        (!found.is_empty()).then(|| found.join(", "))
    }
    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        self.0.iter().map(|(k, v)| (k.as_str(), v.as_str()))
    }
}

#[derive(Clone, Debug)]
pub struct Request {
    /// Without "https://".
    pub host: String,
    /// Path and query.
    pub path: String,
    /// A JSON body makes it a POST.
    pub body: Option<String>,
    /// Beside the usual ones, or in place of one.
    pub headers: Vec<(&'static str, String)>,
    /// A redirect is the answer, not followed.
    pub stay: bool,
}

impl Request {
    pub fn get(host: &str, path: impl Into<String>) -> Self {
        Request { host: host.into(), path: path.into(), body: None, headers: vec![], stay: false }
    }
    pub fn post(host: &str, path: impl Into<String>, body: String) -> Self {
        Request { host: host.into(), path: path.into(), body: Some(body), headers: vec![], stay: false }
    }
    pub fn with(mut self, name: &'static str, value: impl Into<String>) -> Self {
        self.headers.push((name, value.into()));
        self
    }
    pub fn stay(mut self) -> Self {
        self.stay = true;
        self
    }
}

#[derive(Clone, Debug, Default)]
pub struct Response {
    pub status: u16,
    pub headers: Headers,
    pub body: Vec<u8>,
}

impl Response {
    pub fn ok(&self) -> bool {
        (200..300).contains(&self.status)
    }

    /// The body as JSON; the error reads as the browser's own.
    pub fn json<T: serde::de::DeserializeOwned>(&self) -> Result<T, String> {
        serde_json::from_slice(&self.body).map_err(|_| {
            let text = String::from_utf8_lossy(&self.body);
            let text = text.trim_start_matches('\u{feff}').trim_start();
            match text.chars().next() {
                None => "Unexpected end of JSON input".to_string(),
                Some(c) if !matches!(c, '{' | '[' | '"') => {
                    let head: String = text.chars().take(10).collect();
                    let more = if text.chars().count() > 10 { "..." } else { "" };
                    format!("Unexpected token '{c}', \"{head}\"{more} is not valid JSON")
                }
                Some(_) => "The answer could not be read".to_string(),
            }
        })
    }
}

/// Sends one request and reads the whole answer. Tests put their own in place.
pub trait Transport: Send + Sync {
    fn send(&self, req: &Request) -> Result<Response, String>;
    /// The cookies its calls go with.
    fn jar(&self) -> Option<&Jar> {
        None
    }
}

/// One connection for everyone who holds it.
impl<T: Transport + ?Sized> Transport for std::sync::Arc<T> {
    fn send(&self, req: &Request) -> Result<Response, String> {
        (**self).send(req)
    }
    fn jar(&self) -> Option<&Jar> {
        (**self).jar()
    }
}

/// Where a redirect leads: one of our sites and a path there, or nowhere we go.
#[cfg_attr(not(windows), allow(dead_code))]
fn hop(host: &str, to: &str) -> Option<(String, String)> {
    let to = to.split('#').next()?;
    if to.starts_with('/') && !to.starts_with("//") { return Some((host.into(), to.into())) }
    let rest = to.strip_prefix("https://")?;
    let (host, path) = rest.split_at(rest.find(['/', '?']).unwrap_or(rest.len()));
    let path = if path.starts_with('/') { path.into() } else { format!("/{path}") };
    HOSTS.contains(&host).then(|| (host.into(), path))
}

/// The header lines of a request, its cookies aside.
#[cfg_attr(not(windows), allow(dead_code))]
fn head(req: &Request) -> String {
    let usual: &[(&str, &str)] = if req.body.is_some() { &[("Accept", "application/json"), ("Content-Type", "application/json")] } else { &[("Accept", "*/*")] };
    let usual = usual.iter().filter(|(k, _)| !req.headers.iter().any(|(own, _)| own.eq_ignore_ascii_case(k))).copied();
    usual.chain(req.headers.iter().map(|(k, v)| (*k, v.as_str()))).map(|(k, v)| format!("{k}: {v}")).collect::<Vec<_>>().join("\r\n")
}

#[cfg(windows)]
pub use win::WinHttp;

#[cfg(windows)]
mod win {
    use super::*;
    use std::ffi::c_void;
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::Networking::WinHttp::*;
    use woke_base::text::wide;

    // Nothing the app reads comes near this.
    const MAX_BODY: usize = 128 * 1024 * 1024;

    struct Handle(*mut c_void);
    // WinHTTP handles may be used from any thread.
    unsafe impl Send for Handle {}
    unsafe impl Sync for Handle {}
    impl Drop for Handle {
        fn drop(&mut self) {
            unsafe { WinHttpCloseHandle(self.0) };
        }
    }
    fn handle(h: *mut c_void) -> Result<Handle, String> {
        if h.is_null() { Err(FAILED.into()) } else { Ok(Handle(h)) }
    }
    fn check(ok: i32) -> Result<(), String> {
        if ok == 0 { Err(FAILED.into()) } else { Ok(()) }
    }

    pub struct WinHttp(Arc<Line>);
    struct Line {
        session: Handle,
        jar: Jar,
        /// A made-up site on this PC, and what it gets.
        #[cfg(test)]
        made: Option<(u16, Duration)>,
    }
    /// Resolve, connect, send, and each read, in ms.
    const USUAL: [i32; 4] = [15_000, 15_000, 30_000, 60_000];

    impl WinHttp {
        pub fn new(user_agent: &str) -> Result<Self, String> {
            let agent = wide(user_agent);
            unsafe {
                let session = handle(WinHttpOpen(agent.as_ptr(), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, null(), null(), 0))?;
                WinHttpSetTimeouts(session.0, USUAL[0], USUAL[1], USUAL[2], USUAL[3]);
                // Both are extras: an older Windows just goes without.
                for (option, value) in [
                    (WINHTTP_OPTION_DECOMPRESSION, WINHTTP_DECOMPRESSION_FLAG_GZIP | WINHTTP_DECOMPRESSION_FLAG_DEFLATE),
                    (WINHTTP_OPTION_ENABLE_HTTP_PROTOCOL, WINHTTP_PROTOCOL_FLAG_HTTP2),
                ] {
                    WinHttpSetOption(session.0, option, (&raw const value).cast(), 4);
                }
                Ok(WinHttp(Arc::new(Line { session, jar: Jar::default(), #[cfg(test)] made: None })))
            }
        }
    }

    impl Transport for WinHttp {
        fn jar(&self) -> Option<&Jar> {
            Some(&self.0.jar)
        }
        fn send(&self, req: &Request) -> Result<Response, String> {
            let (line, ask) = (self.0.clone(), req.clone());
            within(&req.host, line.limit(&req.host), move |until| line.send(&ask, until))
        }
    }

    impl Line {
        fn limit(&self, host: &str) -> Option<Duration> {
            #[cfg(test)]
            if let Some((_, limit)) = self.made { return Some(limit) }
            limit_for(host)
        }
        /// Where a call goes: name, port, and the flag for https.
        fn place(&self, host: &str) -> (Vec<u16>, u16, u32) {
            #[cfg(test)]
            if let Some((port, _)) = self.made { return (wide("127.0.0.1"), port, 0) }
            (wide(host), INTERNET_DEFAULT_HTTPS_PORT, WINHTTP_FLAG_SECURE)
        }
        fn send(&self, req: &Request, until: &Until) -> Result<Response, String> {
            let mut answer = self.once(req, until)?;
            let mut at = req.clone();
            for _ in 0..5 {
                if req.stay || req.body.is_some() || !matches!(answer.status, 301 | 302 | 303 | 307 | 308) { break }
                let Some((host, path)) = answer.headers.get("location").and_then(|to| hop(&at.host, &to)) else { break };
                (at.host, at.path) = (host, path);
                answer = self.once(&at, until)?;
            }
            Ok(answer)
        }
        fn once(&self, req: &Request, until: &Until) -> Result<Response, String> {
            if until.over() || !HOSTS.contains(&req.host.as_str()) {
                return Err(FAILED.into());
            }
            let (host, port, secure) = self.place(&req.host);
            let verb = wide(if req.body.is_some() { "POST" } else { "GET" });
            // Today's app hands the address to the browser, which encodes what it must.
            let path = escape_path(&req.path);
            let mut head = head(req);
            let (cookies, turn) = self.jar.header_now(&req.host, &path);
            if let Some(cookies) = cookies {
                head += &format!("\r\nCookie: {cookies}");
            }
            let (path, head) = (wide(&path), wide(&head));
            let body = req.body.as_deref().unwrap_or("").as_bytes();
            unsafe {
                let conn = handle(WinHttpConnect(self.session.0, host.as_ptr(), port, 0))?;
                let call =
                    handle(WinHttpOpenRequest(conn.0, verb.as_ptr(), path.as_ptr(), null(), null(), null(), secure | WINHTTP_FLAG_ESCAPE_DISABLE))?;
                // Its own cookies would go beside ours, and it would carry ours along on a redirect.
                let off = WINHTTP_DISABLE_COOKIES | WINHTTP_DISABLE_REDIRECTS;
                check(WinHttpSetOption(call.0, WINHTTP_OPTION_DISABLE_FEATURE, (&raw const off).cast(), 4))?;
                if let Some(left) = until.left() {
                    // So that the thread doesn't stay behind for long. A second more than
                    // the call has: that it ran out of time is for `within` to say.
                    let ms = left.as_millis() as i32 + 1000;
                    let [a, b, c, d] = USUAL.map(|usual| usual.min(ms));
                    WinHttpSetTimeouts(call.0, a, b, c, d);
                    WinHttpSetOption(call.0, WINHTTP_OPTION_RECEIVE_RESPONSE_TIMEOUT, (&raw const ms).cast(), 4);
                }
                check(WinHttpSendRequest(call.0, head.as_ptr(), u32::MAX, body.as_ptr().cast(), body.len() as u32, body.len() as u32, 0))?;
                check(WinHttpReceiveResponse(call.0, null_mut()))?;
                let (status, mut headers) = read_headers(&call)?;
                if until.over() { return Err(FAILED.into()) }
                for (_, set) in headers.0.iter().filter(|(k, _)| k == "set-cookie") {
                    self.jar.take_for(&req.host, set, turn);
                }
                // Nothing past here sees a cookie.
                headers.0.retain(|(k, _)| k != "set-cookie");
                Ok(Response { status, headers, body: read_body(&call, until)? })
            }
        }
    }

    fn escape_path(path: &str) -> String {
        let mut out = String::with_capacity(path.len());
        for b in path.bytes() {
            if b <= b' ' || b >= 0x7f || b"\"<>`{}^|\\".contains(&b) {
                out.push_str(&format!("%{b:02X}"));
            } else {
                out.push(b as char);
            }
        }
        out
    }

    unsafe fn read_headers(call: &Handle) -> Result<(u16, Headers), String> {
        let mut bytes = 0u32;
        unsafe {
            WinHttpQueryHeaders(call.0, WINHTTP_QUERY_RAW_HEADERS_CRLF, null(), null_mut(), &mut bytes, null_mut());
            let mut buf = vec![0u16; bytes as usize / 2 + 1];
            bytes = (buf.len() * 2) as u32;
            check(WinHttpQueryHeaders(call.0, WINHTTP_QUERY_RAW_HEADERS_CRLF, null(), buf.as_mut_ptr().cast(), &mut bytes, null_mut()))?;
            let text = String::from_utf16_lossy(&buf[..bytes as usize / 2]);
            let mut lines = text.split("\r\n");
            let status = lines.next().and_then(|l| l.split(' ').nth(1)).and_then(|s| s.parse().ok()).ok_or(FAILED)?;
            Ok((status, Headers::new(lines.filter_map(|l| l.split_once(':')).map(|(k, v)| (k, v.trim().to_string())))))
        }
    }

    unsafe fn read_body(call: &Handle, until: &Until) -> Result<Vec<u8>, String> {
        let mut out = Vec::new();
        loop {
            let start = out.len();
            if start > MAX_BODY || until.over() {
                return Err(FAILED.into());
            }
            let mut most = 64 * 1024;
            if until.left().is_some() {
                // Only what is there: a full buffer could take an answer that trickles in for ever.
                let mut there = 0u32;
                check(unsafe { WinHttpQueryDataAvailable(call.0, &mut there) })?;
                if there > 0 { most = most.min(there) }
            }
            out.resize(start + most as usize, 0);
            let mut got = 0u32;
            check(unsafe { WinHttpReadData(call.0, out[start..].as_mut_ptr().cast(), most, &mut got) })?;
            out.truncate(start + got as usize);
            if got == 0 {
                return Ok(out);
            }
        }
    }

    /// The real connection against a made-up site on this PC, which stalls in every way.
    #[cfg(test)]
    mod tests {
        use super::*;
        use crate::cookies::Secret;
        use std::io::{Read, Write};
        use std::net::{TcpListener, TcpStream};
        use std::sync::atomic::AtomicUsize;

        const LIMIT: Duration = Duration::from_millis(600);
        const HOST: &str = "www.pathofexile.com";

        /// Counts the connections the site still holds.
        fn site() -> (u16, Arc<AtomicUsize>) {
            let (server, open) = (TcpListener::bind("127.0.0.1:0").unwrap(), Arc::new(AtomicUsize::new(0)));
            let (port, count) = (server.local_addr().unwrap().port(), open.clone());
            std::thread::spawn(move || for s in server.incoming().flatten() {
                let count = count.clone();
                count.fetch_add(1, SeqCst);
                std::thread::spawn(move || { serve(s); count.fetch_sub(1, SeqCst) });
            });
            (port, open)
        }
        fn serve(mut s: TcpStream) {
            let mut got = vec![];
            while !got.windows(4).any(|w| w == b"\r\n\r\n") {
                let mut b = [0; 1024];
                match s.read(&mut b) { Ok(n) if n > 0 => got.extend(&b[..n]), _ => return }
            }
            let path = String::from_utf8_lossy(&got).split(' ').nth(1).unwrap().to_string();
            // Until the app hangs up.
            let hold = |s: &mut TcpStream| while matches!(s.read(&mut [0; 64]), Ok(n) if n > 0) {};
            let drip = |s: &mut TcpStream, what: &[u8]| while s.write_all(what).is_ok() { std::thread::sleep(Duration::from_millis(50)) };
            let set = "Set-Cookie: POESESSID=made-up-late; domain=.pathofexile.com; path=/";
            let _ = match path.as_str() {
                "/silent" => { hold(&mut s); Ok(()) }
                "/headers" => { let r = write!(s, "HTTP/1.1 200 OK\r\nContent-Length: 10\r\n\r\n"); hold(&mut s); r }
                "/half" => { let r = write!(s, "HTTP/1.1 200 OK\r\nContent-Length: 10\r\n\r\nhalf"); hold(&mut s); r }
                "/trickle" => { let r = write!(s, "HTTP/1.1 200 OK\r\nContent-Length: 1000000\r\n\r\n"); drip(&mut s, b"x"); r }
                "/trickled-headers" => { let r = write!(s, "HTTP/1.1 200 OK\r\n"); drip(&mut s, b"X-A: b\r\n"); r }
                "/round" => { std::thread::sleep(Duration::from_millis(250)); write!(s, "HTTP/1.1 302 Found\r\nLocation: /round\r\nContent-Length: 0\r\nConnection: close\r\n\r\n") }
                "/late" => { std::thread::sleep(LIMIT + Duration::from_millis(150)); write!(s, "HTTP/1.1 302 Found\r\nLocation: /login\r\n{set}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n") }
                "/cut" => write!(s, "HTTP/1.1 200 OK\r\nContent-Length: 10\r\nConnection: close\r\n\r\nhalf"),
                "/slow" => (0..4).try_for_each(|i| { std::thread::sleep(Duration::from_millis(60)); if i == 0 { write!(s, "HTTP/1.1 200 OK\r\nContent-Length: 300000\r\nConnection: close\r\n\r\n") } else { s.write_all(&[b'a'; 100_000]) } }),
                _ => write!(s, "HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok"),
            };
        }
        fn line(port: u16) -> WinHttp {
            let mut http = WinHttp::new("made-up").unwrap();
            Arc::get_mut(&mut http.0).unwrap().made = Some((port, LIMIT));
            http
        }

        #[test]
        fn a_site_that_stalls_gets_its_time_and_no_more() {
            let (port, open) = site();
            let http = line(port);
            assert_eq!(http.send(&Request::get(HOST, "/")).unwrap().body, b"ok");
            assert_eq!(http.send(&Request::get(HOST, "/slow")).unwrap().body.len(), 300_000);
            let settles = || {
                let end = Instant::now() + LIMIT * 10;
                while open.load(SeqCst) > 0 { assert!(Instant::now() < end, "{} still open", open.load(SeqCst)); std::thread::sleep(Duration::from_millis(20)) }
            };
            for path in ["/silent", "/headers", "/half", "/trickle", "/round", "/trickled-headers"] {
                // The connections before don't stay behind. The last one's would under Wine,
                // which has no limit on all of the headers together, so it isn't asked.
                settles();
                for req in [Request::get(HOST, path), Request::post(HOST, path, "{}".into())] {
                    if path == "/round" && req.body.is_some() { continue }
                    let from = Instant::now();
                    assert_eq!(http.send(&req).map(|r| r.status), Err("pathofexile.com did not answer.".into()), "{path}");
                    let took = from.elapsed();
                    assert!(took >= LIMIT && took < LIMIT * 2, "{path} {took:?}");
                }
            }
            assert_eq!(http.send(&Request::get(HOST, "/")).unwrap().body, b"ok");
        }
        #[test]
        fn a_broken_answer_is_no_wait() {
            let http = line(site().0);
            let from = Instant::now();
            // Windows says it broke; Wine hands over what came.
            let got = http.send(&Request::get(HOST, "/cut")).map(|r| r.body);
            assert!(got == Err(FAILED.into()) || got == Ok(b"half".to_vec()), "{got:?}");
            assert!(from.elapsed() < LIMIT);
        }
        #[test]
        fn nothing_of_a_late_answer_counts() {
            let http = line(site().0);
            http.0.jar.set_session(Secret::new("made-up").as_ref());
            assert!(http.send(&Request::get(HOST, "/late")).is_err());
            std::thread::sleep(LIMIT);
            assert!(!http.0.jar.has_offer() && http.0.jar.session().is_some_and(|s| s.expose() == "made-up"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redirects_stay_on_our_sites() {
        let to = |s: &str| hop("www.pathofexile.com", s).map(|(h, p)| h + &p);
        assert_eq!(to("/login?x=1#top").as_deref(), Some("www.pathofexile.com/login?x=1"));
        assert_eq!(to("https://poe.ninja").as_deref(), Some("poe.ninja/"));
        for bad in ["//evil.example/x", "http://www.pathofexile.com/", "https://evil.example/", "https://www.pathofexile.com.evil.example/", "https://www.pathofexile.com@evil.example/"] {
            assert_eq!(to(bad), None, "{bad}");
        }
    }
    #[test]
    fn a_call_has_one_limit() {
        for host in ["www.pathofexile.com", "ru.pathofexile.com"] { assert_eq!(limit_for(host), Some(Duration::from_secs(30))) }
        for host in ["poe.ninja", "api.github.com", crate::art::HOST] { assert_eq!(limit_for(host), None) }
        let ms = Duration::from_millis;
        let from = Instant::now();
        assert_eq!(within("www.pathofexile.com", Some(ms(50)), move |_| { std::thread::sleep(ms(400)); Err("late".into()) }).unwrap_err(), "pathofexile.com did not answer.");
        assert!(from.elapsed() < ms(300));
        assert_eq!(within("x", Some(ms(5000)), |u| { assert!(!u.over()); Err("its own".into()) }).unwrap_err(), "its own");
        assert_eq!(within("x", None, |u| { assert!(u.left().is_none() && !u.over()); Err("its own".into()) }).unwrap_err(), "its own");
    }
    #[test]
    fn header_lines() {
        assert_eq!(head(&Request::get("poe.ninja", "/")), "Accept: */*");
        let post = Request::post("poe.ninja", "/", "{}".into()).with("accept", "text/html").with("Origin", "https://poe.ninja");
        assert_eq!(head(&post), "Content-Type: application/json\r\naccept: text/html\r\nOrigin: https://poe.ninja");
    }
}
