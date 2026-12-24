//! The HTTP client: WinHTTP, which Windows ships. It brings TLS, the PC's proxy
//! settings, gzip and HTTP/2, and adds no crate of its own to the program.
use crate::cookies::Jar;

/// The only sites the app talks to, as today's proxy allows them.
pub const HOSTS: [&str; 19] =
    [crate::art::HOST, "www.pathofexile.com", "ru.pathofexile.com", "pathofexile.tw", "poe.kakaogames.com", "poe.ninja", "api.poeplanner.com",
    // Game data, the latest version, and the labyrinth of the day.
    "raw.githubusercontent.com", "api.github.com", "www.poelab.com", "poelab.com",
    // Where a pasted build link leads (woke_pob::HOSTS).
    "pobb.in", "pastebin.com", "pastebinp.com", "maxroll.gg", "api.pob.codes", "rentry.co", "poedb.tw", "poe2db.tw"];

/// What a page's fetch() says when there is no answer at all.
pub const FAILED: &str = "Failed to fetch";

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

    pub struct WinHttp {
        session: Handle,
        jar: Jar,
    }

    impl WinHttp {
        pub fn new(user_agent: &str) -> Result<Self, String> {
            let agent = wide(user_agent);
            unsafe {
                let session = handle(WinHttpOpen(agent.as_ptr(), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, null(), null(), 0))?;
                WinHttpSetTimeouts(session.0, 15_000, 15_000, 30_000, 60_000);
                // Both are extras: an older Windows just goes without.
                for (option, value) in [
                    (WINHTTP_OPTION_DECOMPRESSION, WINHTTP_DECOMPRESSION_FLAG_GZIP | WINHTTP_DECOMPRESSION_FLAG_DEFLATE),
                    (WINHTTP_OPTION_ENABLE_HTTP_PROTOCOL, WINHTTP_PROTOCOL_FLAG_HTTP2),
                ] {
                    WinHttpSetOption(session.0, option, (&raw const value).cast(), 4);
                }
                Ok(WinHttp { session, jar: Jar::default() })
            }
        }
    }

    impl Transport for WinHttp {
        fn jar(&self) -> Option<&Jar> {
            Some(&self.jar)
        }
        fn send(&self, req: &Request) -> Result<Response, String> {
            let mut answer = self.once(req)?;
            let mut at = req.clone();
            for _ in 0..5 {
                if req.stay || req.body.is_some() || !matches!(answer.status, 301 | 302 | 303 | 307 | 308) { break }
                let Some((host, path)) = answer.headers.get("location").and_then(|to| hop(&at.host, &to)) else { break };
                (at.host, at.path) = (host, path);
                answer = self.once(&at)?;
            }
            Ok(answer)
        }
    }

    impl WinHttp {
        fn once(&self, req: &Request) -> Result<Response, String> {
            if !HOSTS.contains(&req.host.as_str()) {
                return Err(FAILED.into());
            }
            let host = wide(&req.host);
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
                let conn = handle(WinHttpConnect(self.session.0, host.as_ptr(), INTERNET_DEFAULT_HTTPS_PORT, 0))?;
                let call =
                    handle(WinHttpOpenRequest(conn.0, verb.as_ptr(), path.as_ptr(), null(), null(), null(), WINHTTP_FLAG_SECURE | WINHTTP_FLAG_ESCAPE_DISABLE))?;
                // Its own cookies would go beside ours, and it would carry ours along on a redirect.
                let off = WINHTTP_DISABLE_COOKIES | WINHTTP_DISABLE_REDIRECTS;
                check(WinHttpSetOption(call.0, WINHTTP_OPTION_DISABLE_FEATURE, (&raw const off).cast(), 4))?;
                check(WinHttpSendRequest(call.0, head.as_ptr(), u32::MAX, body.as_ptr().cast(), body.len() as u32, body.len() as u32, 0))?;
                check(WinHttpReceiveResponse(call.0, null_mut()))?;
                let (status, mut headers) = read_headers(&call)?;
                for (_, set) in headers.0.iter().filter(|(k, _)| k == "set-cookie") {
                    self.jar.take_for(&req.host, set, turn);
                }
                // Nothing past here sees a cookie.
                headers.0.retain(|(k, _)| k != "set-cookie");
                Ok(Response { status, headers, body: read_body(&call)? })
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

    unsafe fn read_body(call: &Handle) -> Result<Vec<u8>, String> {
        let mut out = Vec::new();
        loop {
            let start = out.len();
            if start > MAX_BODY {
                return Err(FAILED.into());
            }
            out.resize(start + 64 * 1024, 0);
            let mut got = 0u32;
            check(unsafe { WinHttpReadData(call.0, out[start..].as_mut_ptr().cast(), 64 * 1024, &mut got) })?;
            out.truncate(start + got as usize);
            if got == 0 {
                return Ok(out);
            }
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
    fn header_lines() {
        assert_eq!(head(&Request::get("poe.ninja", "/")), "Accept: */*");
        let post = Request::post("poe.ninja", "/", "{}".into()).with("accept", "text/html").with("Origin", "https://poe.ninja");
        assert_eq!(head(&post), "Content-Type: application/json\r\naccept: text/html\r\nOrigin: https://poe.ninja");
    }
}
