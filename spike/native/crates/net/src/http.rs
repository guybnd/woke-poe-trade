//! The HTTP client: WinHTTP, which Windows ships. It brings TLS, the PC's proxy
//! settings, gzip, HTTP/2 and a cookie store that lives as long as the client,
//! and adds no crate of its own to the program.

/// The only sites the app talks to, as today's proxy allows them.
pub const HOSTS: [&str; 7] =
    [crate::art::HOST, "www.pathofexile.com", "ru.pathofexile.com", "pathofexile.tw", "poe.kakaogames.com", "poe.ninja", "www.poeprices.info"];

/// What a page's fetch() says when there is no answer at all.
pub const FAILED: &str = "Failed to fetch";

#[derive(Clone, Debug, Default)]
pub struct Headers(Vec<(String, String)>);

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
}

impl Request {
    pub fn get(host: &str, path: impl Into<String>) -> Self {
        Request { host: host.into(), path: path.into(), body: None }
    }
    pub fn post(host: &str, path: impl Into<String>, body: String) -> Self {
        Request { host: host.into(), path: path.into(), body: Some(body) }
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
}

#[cfg(windows)]
pub use win::WinHttp;

#[cfg(windows)]
mod win {
    use super::*;
    use std::ffi::c_void;
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::Networking::WinHttp::*;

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
    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain([0]).collect()
    }

    pub struct WinHttp {
        session: Handle,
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
                Ok(WinHttp { session })
            }
        }
    }

    impl Transport for WinHttp {
        fn send(&self, req: &Request) -> Result<Response, String> {
            if !HOSTS.contains(&req.host.as_str()) {
                return Err(FAILED.into());
            }
            let host = wide(&req.host);
            let verb = wide(if req.body.is_some() { "POST" } else { "GET" });
            // Today's app hands the address to the browser, which encodes what it must.
            let path = wide(&escape_path(&req.path));
            let head = wide(if req.body.is_some() {
                "Accept: application/json\r\nContent-Type: application/json"
            } else {
                "Accept: */*"
            });
            let body = req.body.as_deref().unwrap_or("").as_bytes();
            unsafe {
                let conn = handle(WinHttpConnect(self.session.0, host.as_ptr(), INTERNET_DEFAULT_HTTPS_PORT, 0))?;
                let call =
                    handle(WinHttpOpenRequest(conn.0, verb.as_ptr(), path.as_ptr(), null(), null(), null(), WINHTTP_FLAG_SECURE | WINHTTP_FLAG_ESCAPE_DISABLE))?;
                check(WinHttpSendRequest(call.0, head.as_ptr(), u32::MAX, body.as_ptr().cast(), body.len() as u32, body.len() as u32, 0))?;
                check(WinHttpReceiveResponse(call.0, null_mut()))?;
                let (status, headers) = read_headers(&call)?;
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
