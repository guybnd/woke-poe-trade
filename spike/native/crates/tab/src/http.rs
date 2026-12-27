//! As much of HTTP as the page needs: one request a connection, headers of a
//! sane size, a body whose length is said.
use std::io::{ErrorKind, Read, Write};
use std::net::TcpStream;
use std::time::{Duration, Instant};

const HEAD_MOST: usize = 32 << 10;
const BODY_MOST: usize = 4 << 20;
/// For the whole head, and for the whole body: not for each byte.
const HEAD_WAIT: Duration = Duration::from_secs(5);
const BODY_WAIT: Duration = Duration::from_secs(30);
pub(crate) const WRITE_WAIT: Duration = Duration::from_secs(20);

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Head { pub method: String, /** With its query. */ pub path: String, /** Names in lower case. */ pub headers: Vec<(String, String)> }
impl Head {
    pub fn all<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a str> { self.headers.iter().filter(move |h| h.0 == name).map(|h| h.1.as_str()) }
    pub fn has(&self, name: &str) -> bool { self.all(name).next().is_some() }
    /// None also when it's there twice.
    pub fn one(&self, name: &str) -> Option<&str> { let mut all = self.headers.iter().filter(|h| h.0 == name); let first = all.next()?; all.next().is_none().then_some(first.1.as_str()) }
}
#[derive(Clone, Debug, Default)]
pub struct Ask { pub method: String, pub path: String, pub headers: Vec<(String, String)>, pub body: Vec<u8> }
#[derive(Clone, Debug, Default)]
pub struct Answer { pub status: u16, /** "name: value" lines. */ pub headers: Vec<String>, pub body: Vec<u8> }
impl Answer {
    pub(crate) fn empty(status: u16) -> Answer { Answer { status, headers: vec![], body: vec![] } }
    /// A page of our own words. Dark, as the app is.
    pub(crate) fn page(status: u16, title: &str, words: &str) -> Answer {
        let body = format!("<!doctype html><meta charset=utf-8><meta name=color-scheme content=dark><title>Woke PoE Trade</title><body style=\"background:#111;color:#ccc;font:16px system-ui;margin:3em\"><h1 style=\"font-size:20px\">{title}</h1><p>{words}</p>");
        Answer { status, headers: vec!["content-type: text/html; charset=utf-8".into(), "cache-control: no-store".into(), "referrer-policy: no-referrer".into()], body: body.into_bytes() }
    }
}
/// A request whose body may still be on its way.
pub(crate) struct Call { pub head: Head, /** What came behind the head already. */ pub rest: Vec<u8> }
impl Call {
    /// The key stays here: what answers has no use for it.
    pub fn into_ask(self) -> Ask { Ask { method: self.head.method, path: self.head.path, headers: self.head.headers.into_iter().filter(|h| h.0 != "cookie").collect(), body: self.rest } }
}

/// Reads some more, until a point in time.
fn more(mut stream: &TcpStream, into: &mut Vec<u8>, until: Instant) -> Option<()> {
    let left = until.checked_duration_since(Instant::now()).filter(|l| !l.is_zero())?;
    stream.set_read_timeout(Some(left)).ok()?;
    let mut b = [0; 8 << 10];
    loop {
        match stream.read(&mut b) {
            Ok(0) => return None,
            Ok(n) => { into.extend_from_slice(&b[..n]); return Some(()) }
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(_) => return None,
        }
    }
}
/// None: not one, or not in time. Then it gets no answer.
pub(crate) fn read_head(stream: &TcpStream) -> Option<Call> {
    let _ = (stream.set_nodelay(true), stream.set_write_timeout(Some(WRITE_WAIT)));
    let until = Instant::now() + HEAD_WAIT;
    let mut all = vec![];
    let end = loop {
        // Only what is new, and the three bytes the end may have begun in.
        let from = all.len().saturating_sub(3);
        more(stream, &mut all, until)?;
        if let Some(i) = all[from..].windows(4).position(|w| w == b"\r\n\r\n") { break from + i }
        if all.len() > HEAD_MOST { return None }
    };
    let head = parse(&all[..end])?;
    Some(Call { head, rest: all.split_off(end + 4) })
}
/// Strict: anything odd is refused rather than guessed at.
pub(crate) fn parse(head: &[u8]) -> Option<Head> {
    let head = std::str::from_utf8(head).ok()?;
    let mut lines = head.split("\r\n");
    let mut first = lines.next()?.split(' ');
    let (method, path, version) = (first.next()?, first.next()?, first.next()?);
    if first.next().is_some() || version != "HTTP/1.1" || !path.starts_with('/') || path.bytes().any(|b| !b.is_ascii_graphic()) { return None }
    if method.is_empty() || !method.bytes().all(|b| b.is_ascii_uppercase()) { return None }
    let mut headers = vec![];
    for l in lines {
        let (name, value) = l.split_once(':')?;
        if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_!#$%&'*+.^`|~".contains(&b)) { return None }
        let value = value.trim_matches([' ', '\t']);
        if value.bytes().any(|b| b < 32 && b != b'\t' || b == 127) { return None }
        headers.push((name.to_ascii_lowercase(), value.to_string()));
    }
    Some(Head { method: method.into(), path: path.into(), headers })
}
pub(crate) fn read_body(stream: &TcpStream, call: &mut Call) -> Result<(), u16> {
    if call.head.has("transfer-encoding") { return Err(411) }
    let long = match call.head.one("content-length") {
        Some(n) if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) => n.parse::<usize>().map_err(|_| 413u16)?,
        None if !call.head.has("content-length") => 0,
        _ => return Err(400),
    };
    if long > BODY_MOST { return Err(413) }
    let until = Instant::now() + BODY_WAIT;
    while call.rest.len() < long { more(stream, &mut call.rest, until).ok_or(400u16)? }
    call.rest.truncate(long);
    Ok(())
}

/// Nobody may frame it, take it into a page of theirs, or guess what it is.
const ALWAYS: &str = "x-content-type-options: nosniff\r\nx-frame-options: DENY\r\ncross-origin-resource-policy: same-origin\r\ncross-origin-opener-policy: same-origin\r\nconnection: close\r\n";
/// From a site a request was passed on to: about its own pages, not about ours.
const DROPPED: [&str; 7] = ["content-length", "transfer-encoding", "clear-site-data", "service-worker-allowed", "strict-transport-security", "alt-svc", "keep-alive"];
pub(crate) fn write(mut stream: &TcpStream, a: &Answer) {
    let has = |name: &str| a.headers.iter().any(|h| h.split_once(':').is_some_and(|(n, _)| n.eq_ignore_ascii_case(name)));
    let mut head = format!("HTTP/1.1 {} -\r\n{ALWAYS}content-length: {}\r\n", a.status, a.body.len());
    if !has("cache-control") { head.push_str("cache-control: no-store\r\n") }
    if !has("referrer-policy") { head.push_str("referrer-policy: same-origin\r\n") }
    for h in a.headers.iter().filter(|h| !h.contains(['\r', '\n'])) {
        // Ours are the ones that count.
        let name = h.split(':').next().unwrap_or("").trim().to_ascii_lowercase();
        if ALWAYS.contains(&format!("{name}:")) || DROPPED.contains(&name.as_str()) || name.starts_with("access-control-") { continue }
        head.push_str(h);
        head.push_str("\r\n");
    }
    head.push_str("\r\n");
    if stream.write_all(head.as_bytes()).and_then(|()| stream.write_all(&a.body)).is_err() { return }
    let _ = stream.shutdown(std::net::Shutdown::Write);
    hear_out(stream);
}
/// What it still sends is read before the end: Windows throws our last words away when some of it is left.
pub(crate) fn hear_out(stream: &TcpStream) {
    let (until, mut rest, mut all) = (Instant::now() + Duration::from_millis(500), vec![], 0);
    while more(stream, &mut rest, until).is_some() && all < BODY_MOST { all += rest.len(); rest.clear() }
}
