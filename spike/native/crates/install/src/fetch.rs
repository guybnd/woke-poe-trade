//! Downloads. WinHTTP on Windows: its TLS, its proxy settings, nothing added
//! to the program. Plain http is only for a server on this PC, in tests.
use crate::pack::Source;
use std::io::Read;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::Duration;

pub struct Reply { pub status: u16, /** Where a part of the file starts; None: the whole of it. */ pub from: Option<u64>, pub body: Box<dyn Read + Send> }
pub trait Web: Send + Sync {
    /// `range`: from, and up to, not including.
    fn get(&self, url: &str, range: Option<(u64, u64)>) -> Result<Reply, String>;
}

/// https anywhere; http on this PC only.
pub fn allowed(url: &str) -> bool {
    let local = |u: &str| ["http://127.0.0.1:", "http://localhost:"].iter().any(|p| u.strip_prefix(p).is_some_and(|r| r.split('/').next().is_some_and(|port| !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit()))));
    let host = url.strip_prefix("https://").and_then(|r| r.split(['/', '?', '#']).next());
    !url.chars().any(|c| c.is_control() || c == ' ' || c == '\\') && (local(url) || host.is_some_and(|h| !h.is_empty() && !h.contains('@')))
}

pub fn offline(e: impl std::fmt::Display) -> String { format!("Couldn't connect: {e}") }

/// The whole of a small file.
pub fn read(web: &dyn Web, url: &str, most: u64) -> Result<Vec<u8>, String> {
    let r = web.get(url, None)?;
    if r.status != 200 { return Err(format!("The server answered {}", r.status)) }
    let mut out = vec![];
    r.body.take(most + 1).read_to_end(&mut out).map_err(|e| format!("The download broke off: {e}"))?;
    if out.len() as u64 > most { return Err("The answer is too long".into()) }
    Ok(out)
}

/// A pack on a server. A break is waited out a few times, then given up; what
/// came so far stays on the disk for the next try.
pub struct Remote<'a> { pub web: &'a dyn Web, pub url: String, pub size: u64, pub stop: Option<Arc<AtomicBool>>, /** The first wait after a break; it doubles. */ pub wait: Duration, gone: bool }
impl<'a> Remote<'a> {
    pub fn new(web: &'a dyn Web, url: String, size: u64, stop: Option<Arc<AtomicBool>>) -> Self { Remote { web, url, size, stop, wait: Duration::from_secs(1), gone: false } }
}
impl Source for Remote<'_> {
    fn open(&mut self, from: u64, to: u64) -> Result<Box<dyn Read + '_>, String> {
        let r = self.web.get(&self.url, Some((from, to)))?;
        match (r.status, r.from) {
            (206, Some(at)) if at == from => Ok(Box::new(r.body.take(to - from))),
            // It gave the whole file: read past what isn't wanted.
            (200, _) => {
                let mut body = r.body;
                let skipped = std::io::copy(&mut (&mut body).take(from), &mut std::io::sink()).map_err(|e| format!("The download broke off: {e}"))?;
                if skipped != from { return Err("The download broke off".into()) }
                Ok(Box::new(body.take(to - from)))
            }
            (206, _) => Err("The server sent another part of the file".into()),
            (s, _) => { self.gone = (400..500).contains(&s) && !matches!(s, 408 | 425 | 429); Err(format!("The server answered {s}")) }
        }
    }
    fn again(&mut self, tries: u32) -> bool {
        if self.gone || tries > 5 { return false }
        let until = std::time::Instant::now() + self.wait * 2u32.pow(tries - 1);
        while std::time::Instant::now() < until {
            if self.stop.as_ref().is_some_and(|s| s.load(Relaxed)) { return true }
            std::thread::sleep(Duration::from_millis(20).min(self.wait));
        }
        true
    }
}

/// Where a Content-Range says the part starts: "bytes 5-9/100".
fn part_start(v: &str) -> Option<u64> { v.trim().strip_prefix("bytes ")?.split('-').next()?.trim().parse().ok() }

#[cfg(not(windows))]
pub use plain::Plain;
#[cfg(not(windows))]
mod plain {
    use super::*;
    use std::io::{BufRead, BufReader, Error, ErrorKind, Write};
    use std::net::TcpStream;

    /// For tests off Windows: a server on this PC.
    pub struct Plain;
    struct Counted { from: BufReader<TcpStream>, left: u64 }
    impl Read for Counted {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            if self.left == 0 { return Ok(0) }
            let most = buf.len().min(self.left as usize);
            let got = self.from.read(&mut buf[..most])?;
            if got == 0 { return Err(Error::new(ErrorKind::UnexpectedEof, "cut off")) }
            self.left -= got as u64;
            Ok(got)
        }
    }
    impl Web for Plain {
        fn get(&self, url: &str, range: Option<(u64, u64)>) -> Result<Reply, String> {
            if !allowed(url) { return Err("Not an address to download from".into()) }
            let rest = url.strip_prefix("http://").ok_or("Only a server on this PC")?;
            let (host, path) = rest.split_at(rest.find('/').unwrap_or(rest.len()));
            let mut s = TcpStream::connect(host).map_err(offline)?;
            s.set_read_timeout(Some(Duration::from_secs(5))).map_err(offline)?;
            let range = range.map_or(String::new(), |(a, b)| format!("Range: bytes={a}-{}\r\n", b - 1));
            write!(s, "GET {path} HTTP/1.1\r\nHost: {host}\r\n{range}Connection: close\r\n\r\n").map_err(offline)?;
            let mut r = BufReader::new(s);
            let mut line = String::new();
            r.read_line(&mut line).map_err(offline)?;
            let status = line.split(' ').nth(1).and_then(|s| s.parse().ok()).ok_or_else(|| offline("no answer"))?;
            let (mut from, mut left) = (None, u64::MAX);
            loop {
                line.clear();
                if r.read_line(&mut line).map_err(offline)? == 0 || line.trim().is_empty() { break }
                let Some((k, v)) = line.split_once(':') else { continue };
                match k.to_ascii_lowercase().as_str() { "content-range" => from = part_start(v), "content-length" => left = v.trim().parse().unwrap_or(0), _ => {} }
            }
            Ok(Reply { status, from, body: Box::new(Counted { from: r, left }) })
        }
    }
}

#[cfg(windows)]
pub use win::WinHttp;
#[cfg(windows)]
mod win {
    use super::*;
    use std::ffi::c_void;
    use windows::Win32::Networking::WinHttp::*;
    use windows::core::{HSTRING, PCWSTR, PWSTR, w};

    struct Handle(*mut c_void);
    // WinHTTP handles may be used from any thread.
    unsafe impl Send for Handle {}
    unsafe impl Sync for Handle {}
    impl Drop for Handle { fn drop(&mut self) { let _ = unsafe { WinHttpCloseHandle(self.0) }; } }
    fn handle(h: *mut c_void) -> Result<Handle, String> { if h.is_null() { Err(offline(windows::core::Error::from_thread().message())) } else { Ok(Handle(h)) } }

    pub struct WinHttp(Handle);
    impl WinHttp {
        pub fn new() -> Result<WinHttp, String> {
            unsafe {
                let s = handle(WinHttpOpen(w!("woke-poe-trade (update)"), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, PCWSTR::null(), PCWSTR::null(), 0))?;
                WinHttpSetTimeouts(s.0, 15_000, 15_000, 30_000, 30_000).map_err(offline)?;
                Ok(WinHttp(s))
            }
        }
    }
    struct Body { call: Handle, _line: Handle, left: Option<u64> }
    impl Read for Body {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            if buf.is_empty() || self.left == Some(0) { return Ok(0) }
            let mut got = 0;
            unsafe { WinHttpReadData(self.call.0, buf.as_mut_ptr().cast(), buf.len().min(1 << 20) as u32, &mut got) }.map_err(std::io::Error::other)?;
            // WinHTTP may end a cut off answer without an error.
            if let Some(left) = &mut self.left {
                if got == 0 { return Err(std::io::Error::new(std::io::ErrorKind::UnexpectedEof, "cut off")) }
                *left = left.saturating_sub(got as u64);
            }
            Ok(got as usize)
        }
    }
    unsafe fn header(call: &Handle, what: u32) -> Option<String> {
        let mut buf = [0u16; 128];
        let mut n = size_of_val(&buf) as u32;
        unsafe { WinHttpQueryHeaders(call.0, what, PCWSTR::null(), Some(buf.as_mut_ptr().cast()), &mut n, std::ptr::null_mut()) }.ok()?;
        Some(String::from_utf16_lossy(&buf[..n as usize / 2]))
    }
    impl Web for WinHttp {
        fn get(&self, url: &str, range: Option<(u64, u64)>) -> Result<Reply, String> {
            if !allowed(url) { return Err("Not an address to download from".into()) }
            let wide: Vec<u16> = url.encode_utf16().collect();
            let mut u = URL_COMPONENTS { dwStructSize: size_of::<URL_COMPONENTS>() as u32, dwHostNameLength: u32::MAX, dwUrlPathLength: u32::MAX, dwExtraInfoLength: u32::MAX, ..Default::default() };
            unsafe {
                WinHttpCrackUrl(&wide, 0, &mut u).map_err(offline)?;
                let text = |p: PWSTR, n: u32| if n == 0 { String::new() } else { String::from_utf16_lossy(std::slice::from_raw_parts(p.0, n as usize)) };
                let (host, path) = (HSTRING::from(text(u.lpszHostName, u.dwHostNameLength)), HSTRING::from(text(u.lpszUrlPath, u.dwUrlPathLength) + &text(u.lpszExtraInfo, u.dwExtraInfoLength)));
                let safe = if url.starts_with("https:") { WINHTTP_FLAG_SECURE } else { WINHTTP_OPEN_REQUEST_FLAGS(0) };
                let line = handle(WinHttpConnect(self.0.0, &host, u.nPort, 0))?;
                let call = handle(WinHttpOpenRequest(line.0, w!("GET"), &path, PCWSTR::null(), PCWSTR::null(), std::ptr::null(), safe))?;
                // Never from https to plain http, which is also WinHTTP's own rule.
                let policy = WINHTTP_OPTION_REDIRECT_POLICY_DISALLOW_HTTPS_TO_HTTP.to_ne_bytes();
                let _ = WinHttpSetOption(Some(call.0), WINHTTP_OPTION_REDIRECT_POLICY, Some(&policy));
                let mut head = "Cache-Control: no-cache\r\n".to_string();
                if let Some((a, b)) = range { head += &format!("Range: bytes={a}-{}\r\n", b - 1) }
                let head: Vec<u16> = head.encode_utf16().collect();
                WinHttpSendRequest(call.0, Some(&head), None, 0, 0, 0).map_err(|e| offline(e.message()))?;
                WinHttpReceiveResponse(call.0, std::ptr::null_mut()).map_err(|e| offline(e.message()))?;
                let status = header(&call, WINHTTP_QUERY_STATUS_CODE).and_then(|s| s.parse().ok()).ok_or_else(|| offline("no answer"))?;
                let from = header(&call, WINHTTP_QUERY_CONTENT_RANGE).and_then(|v| part_start(&v));
                let left = header(&call, WINHTTP_QUERY_CONTENT_LENGTH).and_then(|v| v.trim().parse().ok());
                Ok(Reply { status, from, body: Box::new(Body { call, _line: line, left }) })
            }
        }
    }
}

/// The one for this PC.
pub fn web() -> Result<Arc<dyn Web>, String> {
    #[cfg(windows)]
    return Ok(Arc::new(WinHttp::new()?));
    #[cfg(not(windows))]
    Ok(Arc::new(Plain))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn where_from() {
        for yes in ["https://github.com/x/y", "http://127.0.0.1:8080/a", "http://localhost:1/"] { assert!(allowed(yes), "{yes}") }
        for no in ["http://github.com/x", "http://127.0.0.1.evil.example/", "http://127.0.0.1:80@evil.example/", "file:///c:/x", "https://", "https://a@b/", "https://x/a b", "https://x/\r\n"] { assert!(!allowed(no), "{no}") }
        assert_eq!(part_start(" bytes 5-9/100"), Some(5));
        assert_eq!(part_start("bytes */100"), None);
    }
}
