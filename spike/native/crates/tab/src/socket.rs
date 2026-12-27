//! The page's line to the app: a WebSocket (RFC 6455), text both ways.
use crate::http::{self, Answer, Call};
use crate::{Open, Say, Shared, lock};
use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use sha1::{Digest, Sha1};
use std::io::{ErrorKind, Read, Write};
use std::net::{Shutdown, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::mpsc::{RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// The settings are about 1 MB; a loot filter's history can be several.
const MOST: usize = 32 << 20;
/// What a tab that stopped listening may leave waiting here.
const WAITING_MOST: usize = 64 << 20;
/// A phone that went away says nothing: it's asked now and then.
const ASK: Duration = Duration::from_secs(if cfg!(debug_assertions) { 1 } else { 30 });
const GONE: Duration = Duration::from_secs(90);

const TEXT: u8 = 1;
const CLOSE: u8 = 8;
const PING: u8 = 9;
const PONG: u8 = 10;

pub(crate) fn run(shared: &Arc<Shared>, stream: TcpStream, call: Call, open: &Open, afar: bool) {
    let key = call.head.one("sec-websocket-key").filter(|k| BASE64_STANDARD.decode(k).is_ok_and(|k| k.len() == 16));
    let asked = call.head.one("upgrade").is_some_and(|u| u.eq_ignore_ascii_case("websocket")) && call.head.one("sec-websocket-version") == Some("13");
    let Some(key) = key.filter(|_| asked) else { return http::write(&stream, &Answer::empty(400)) };
    let hello = format!("HTTP/1.1 101 -\r\nupgrade: websocket\r\nconnection: Upgrade\r\nsec-websocket-accept: {}\r\n\r\n", accept(key));
    if stream.set_read_timeout(Some(GONE)).is_err() { return }
    let Ok(id) = shared.line_opened(&stream) else { return };
    /// Also when reading its words panics.
    struct Gone<'a>(&'a Shared, &'a TcpStream, usize);
    impl Drop for Gone<'_> { fn drop(&mut self) { let _ = self.1.shutdown(Shutdown::Both); self.0.line_gone(self.2) } }
    let _gone = Gone(shared, &stream, id);
    let _ = talk(shared, &stream, &hello, call.rest, open, afar);
}
fn accept(key: &str) -> String { BASE64_STANDARD.encode(Sha1::new().chain_update(key).chain_update("258EAFA5-E914-47DA-95CA-C5AB0DC85B11").finalize()) }

fn talk(shared: &Shared, stream: &TcpStream, hello: &str, rest: Vec<u8>, open: &Open, afar: bool) -> Option<()> {
    let (tell, words) = channel::<(u8, Vec<u8>)>();
    let waiting = Arc::new(AtomicUsize::new(0));
    let (to, stops) = (Mutex::new(tell.clone()), stream.try_clone().ok()?);
    let count = waiting.clone();
    let say: Say = Arc::new(move |words: String| {
        // It hasn't read for a long time: it connects anew if it's still there.
        if count.fetch_add(words.len(), Relaxed) > WAITING_MOST { let _ = stops.shutdown(Shutdown::Both); return }
        let _ = lock(&to).send((TEXT, words.into_bytes()));
    });
    // Before the page hears that it's connected: it asks for the settings at once, and those
    // are only its own once the app knows its line.
    let mut line = open.app().line(say, afar);
    // Stopped, or made anew, while it was being let in.
    if shared.stop.load(Relaxed) { return None }
    (&mut &*stream).write_all(hello.as_bytes()).ok()?;
    let (writes, counted) = (stream.try_clone().ok()?, waiting.clone());
    std::thread::Builder::new().name("browser tab hears".into()).stack_size(256 << 10).spawn(move || {
        let mut asked = Instant::now();
        loop {
            // Also while there's much to say: only its answer shows that it's there.
            let left = ASK.saturating_sub(asked.elapsed());
            if left.is_zero() {
                asked = Instant::now();
                if (&writes).write_all(&frame(PING, &[])).is_err() { break }
                continue
            }
            let (kind, words) = match words.recv_timeout(left) { Ok(w) => w, Err(RecvTimeoutError::Timeout) => continue, Err(RecvTimeoutError::Disconnected) => break };
            counted.fetch_sub(words.len(), Relaxed);
            if (&writes).write_all(&frame(kind, &words)).is_err() { break }
            // The rest is up to `end`.
            if kind == CLOSE { let _ = writes.shutdown(Shutdown::Write); return }
        }
        let _ = writes.shutdown(Shutdown::Both);
    }).ok()?;
    listen(stream, rest, &waiting, &tell, &mut *line)
}

fn listen(stream: &TcpStream, rest: Vec<u8>, waiting: &AtomicUsize, tell: &Sender<(u8, Vec<u8>)>, line: &mut dyn crate::Line) -> Option<()> {
    let back = |kind: u8, words: Vec<u8>| { waiting.fetch_add(words.len(), Relaxed); let _ = tell.send((kind, words)); };
    // Ended with a reason, so the page knows whether to come back.
    let end = |code: u16| { back(CLOSE, code.to_be_bytes().to_vec()); http::hear_out(stream); None };
    let mut from = std::io::Cursor::new(rest).chain(stream);
    let mut so_far: Option<Vec<u8>> = None;
    loop {
        let mut h = [0; 2];
        fill(&mut from, &mut h)?;
        let (last, kind, masked, short) = (h[0] & 0x80 != 0, h[0] & 15, h[1] & 0x80 != 0, h[1] & 127);
        // A browser always masks, and nothing was agreed on for the other bits.
        if !masked || h[0] & 0x70 != 0 { return end(1002) }
        let long = match short {
            126 => { let mut b = [0; 2]; fill(&mut from, &mut b)?; u64::from(u16::from_be_bytes(b)) }
            127 => { let mut b = [0; 8]; fill(&mut from, &mut b)?; u64::from_be_bytes(b) }
            n => u64::from(n),
        };
        if kind >= 8 && (long > 125 || !last) { return end(1002) }
        if long > MOST as u64 || so_far.as_ref().map_or(0, Vec::len) as u64 + long > MOST as u64 { return end(1009) }
        let mut mask = [0; 4];
        fill(&mut from, &mut mask)?;
        // Room is made as it comes, not as it's said.
        let mut words = Vec::with_capacity((long as usize).min(64 << 10));
        if (&mut from).take(long).read_to_end(&mut words).ok()? as u64 != long { return None }
        for (b, m) in words.iter_mut().zip(mask.iter().cycle()) { *b ^= m }
        match (kind, &mut so_far) {
            (TEXT, None) => so_far = Some(words),
            (0, Some(all)) => all.extend_from_slice(&words),
            (PING, _) => { back(PONG, words); continue }
            (PONG, _) => continue,
            (CLOSE, _) => return end(1000),
            // Nothing here speaks in bytes.
            (2, None) => return end(1003),
            _ => return end(1002),
        }
        if !last { continue }
        match String::from_utf8(so_far.take().unwrap_or_default()) { Ok(words) => line.hear(&words), Err(_) => return end(1007) }
    }
}
fn fill(from: &mut impl Read, to: &mut [u8]) -> Option<()> {
    match from.read_exact(to) { Ok(()) => Some(()), Err(e) => { debug_assert!(e.kind() != ErrorKind::InvalidInput); None } }
}
/// One whole message to the page.
fn frame(kind: u8, words: &[u8]) -> Vec<u8> {
    let mut f = Vec::with_capacity(words.len() + 10);
    f.push(0x80 | kind);
    match words.len() {
        n @ ..126 => f.push(n as u8),
        n @ 126..65536 => { f.push(126); f.extend_from_slice(&(n as u16).to_be_bytes()) }
        n => { f.push(127); f.extend_from_slice(&(n as u64).to_be_bytes()) }
    }
    f.extend_from_slice(words);
    f
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_standards_own_example() { assert_eq!(accept("dGhlIHNhbXBsZSBub25jZQ=="), "s3pPLMBiTxaQ9kYGzzhZRbK+xOo=") }
}
