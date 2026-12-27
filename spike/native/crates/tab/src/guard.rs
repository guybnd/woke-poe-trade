//! Who is let in. A port on this computer is open to every program on it and
//! to every page its browser shows, so being local proves nothing. Each request
//! has to pass all of these:
//!
//! 1. Its Host is this very address and port. A site that points its own name
//!    here (DNS rebinding) says its own name.
//! 2. The browser doesn't say it comes from another page: Sec-Fetch-Site and
//!    Origin. What changes something always has an Origin, or it's refused.
//! 3. It has the key, as a cookie no page can read. Only the app hands it out,
//!    through a link with a code that is good for a few minutes.
use crate::http::Head;
use base64::Engine;
use base64::prelude::BASE64_URL_SAFE_NO_PAD;
use std::io::{self, Write};
use std::net::{IpAddr, SocketAddr};
use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// This computer, under a name of our own: browsers take every name that ends
/// in .localhost for it. A cookie goes to all ports of a name, so under
/// 127.0.0.1 any other server here that you visit would be handed the key.
pub const NAME: &str = "woke.localhost";
/// How long a link lets in: long enough to pass one on to a phone.
const CODE_LASTS: Duration = Duration::from_secs(600);
/// How long this computer's own link still does once it was used: a browser may load it twice.
pub(crate) const CODE_USED: Duration = Duration::from_secs(10);
const OPEN: &str = "/open?code=";

/// 256 bits, in letters a cookie and an address may have.
fn secret() -> io::Result<String> {
    let mut b = [0u8; 32];
    getrandom::fill(&mut b).map_err(|e| io::Error::other(e.to_string()))?;
    Ok(BASE64_URL_SAFE_NO_PAD.encode(b))
}
/// Takes as long for any wrong one.
fn same(a: &str, b: &str) -> bool { a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0, |d, (a, b)| std::hint::black_box(d | (a ^ b))) == 0 }

pub struct Keys { key: String, keeps: bool, codes: Mutex<Vec<Code>>, used: Duration }
/// `near`: for this computer, so it's used at once and by one browser. A chat may look at a link before you do.
struct Code { code: String, until: Instant, near: bool }
impl Keys {
    /// `file`: the key is kept there, for devices that come back. None: a new one each time.
    /// `used`: `CODE_USED`, or less in a test.
    pub fn new(file: Option<&Path>, used: Duration) -> io::Result<Keys> {
        let key = match file {
            None => secret()?,
            Some(f) => match std::fs::read_to_string(f).ok().filter(|k| k.len() == 43 && BASE64_URL_SAFE_NO_PAD.decode(k).is_ok()) {
                Some(k) => k,
                None => {
                    let k = secret()?;
                    if let Some(dir) = f.parent() { std::fs::create_dir_all(dir)? }
                    std::fs::File::create(f)?.write_all(k.as_bytes())?;
                    k
                }
            },
        };
        Ok(Keys { key, keeps: file.is_some(), codes: Mutex::default(), used })
    }
    pub(crate) fn link(&self, host: &str, near: bool) -> String {
        // Without random numbers no link lets anyone in.
        let code = secret().unwrap_or_default();
        let mut codes = crate::lock(&self.codes);
        codes.retain(|c| Instant::now() < c.until);
        if !code.is_empty() { codes.push(Code { code: code.clone(), until: Instant::now() + CODE_LASTS, near }) }
        format!("http://{host}{OPEN}{code}")
    }
    fn lets_in(&self, code: &str) -> bool {
        let now = Instant::now();
        let mut codes = crate::lock(&self.codes);
        let Some(c) = codes.iter_mut().find(|c| now < c.until && same(&c.code, code)) else { return false };
        if c.near { c.until = c.until.min(now + self.used) }
        true
    }
    /// A cookie goes to every port of an address: its name says which one it is.
    fn name(port: u16) -> String { format!("woke-tab-{port}") }
    fn cookie(&self, port: u16) -> String {
        let lasts = if self.keeps { "; Max-Age=31536000" } else { "" };
        format!("{}={}; Path=/; HttpOnly; SameSite=Strict{lasts}", Keys::name(port), self.key)
    }
    fn has(&self, cookies: &str, port: u16) -> bool {
        let name = Keys::name(port);
        cookies.split(';').filter_map(|c| c.trim().split_once('=')).any(|(n, v)| n == name && same(v, &self.key))
    }
}

/// Where it came in.
pub struct Seen<'a> { pub at: SocketAddr, /** The name given to `--listen`. */ pub name: Option<&'a str> }
impl Seen<'_> {
    fn is_host(&self, host: &str) -> bool {
        // Port 80 is left out of an address. The colons in [::1] aren't for a port.
        let (name, port) = host.rsplit_once(':').filter(|_| !host.ends_with(']')).unwrap_or((host, "80"));
        if port != self.at.port().to_string() { return false }
        let name = name.to_ascii_lowercase();
        if self.name == Some(name.as_str()) { return true }
        // One that listens on both kinds sees the older as ::ffff:127.0.0.1.
        let ip = self.at.ip().to_canonical();
        if ip.is_loopback() && (name == NAME || name == "localhost") { return true }
        let said = match name.strip_prefix('[').and_then(|n| n.strip_suffix(']')) { Some(v6) => v6.parse().ok().map(IpAddr::V6), None => name.parse().ok().map(IpAddr::V4) };
        said == Some(ip)
    }
}

pub enum Verdict {
    /// Not even told why.
    No,
    /// The right address without the key: told where to get it.
    Ask,
    /// With the cookie that lets it in from here on.
    LetIn(String),
    Yes,
    /// The page's line to the app.
    Line,
}

pub fn check(head: &Head, seen: &Seen, keys: &Keys) -> Verdict {
    let Some(host) = head.one("host").filter(|h| seen.is_host(h)) else { return Verdict::No };
    let port = seen.at.port();
    let from = head.one("sec-fetch-site");
    // Said twice is said wrong.
    if from.is_none() && head.has("sec-fetch-site") || head.one("origin").is_none() && head.has("origin") { return Verdict::No }
    let own = matches!(from, None | Some("same-origin" | "none")) && head.one("origin").is_none_or(|o| o == format!("http://{host}"));
    if head.method == "GET" && let Some(code) = head.path.strip_prefix(OPEN) {
        // The code is the key here: a link in a chat or a mail may lead to it, as a page of its own.
        let as_page = own || head.one("sec-fetch-dest") == Some("document") && !head.has("origin");
        return if as_page && keys.lets_in(code) { Verdict::LetIn(keys.cookie(port)) } else if as_page { Verdict::Ask } else { Verdict::No }
    }
    if !own { return Verdict::No }
    if !head.all("cookie").any(|c| keys.has(c, port)) { return Verdict::Ask }
    let line = head.has("upgrade");
    if (line || head.method != "GET") && !head.has("origin") { return Verdict::No }
    match (line, head.method.as_str(), head.path.as_str()) {
        (true, "GET", "/events" | "/events?role=setup") => Verdict::Line,
        (true, ..) => Verdict::No,
        (false, "GET" | "POST", _) => Verdict::Yes,
        _ => Verdict::No,
    }
}
