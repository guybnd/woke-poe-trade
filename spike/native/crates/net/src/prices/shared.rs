//! poe.ninja's price lists, asked for once for everybody. The native windows
//! and today's page, which stays loaded behind the game, each refresh prices by
//! the same rules; without this every refresh went out twice.

use crate::client::Inner;
use crate::http::{Request, Response};
use crate::job::lock;
use std::collections::HashMap;
use std::io::{Read as _, Write as _};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

/// How long an answer serves whoever else asks. Both sides look every four
/// minutes, so within this they are at the same refresh.
const SHARED_FOR_MS: f64 = 5.0 * 60_000.0;
/// One without any prices goes before the next look, which should ask again.
const EMPTY_FOR_MS: f64 = 3.5 * 60_000.0;
/// A download that takes this long is stuck; nobody waits for it any more.
const STUCK_MS: f64 = 2.0 * 60_000.0;

const POE1: &str = "/poe1/api/economy/current/dense/overviews?";
const POE2: [&str; 2] = ["/poe2/api/economy/exchange/current/overview?", "/poe2/api/economy/stash/current/item/overview?"];

/// Told of a list the page brought: its path, decoded.
type Heard = Box<dyn Fn(&str) + Send + Sync>;

struct Answer {
    asked: f64,
    until: f64,
    response: Arc<Packed>,
}
/// An answer with its body packed: PoE 1's list is some MB of text, kept all the
/// time and asked for again once or twice.
struct Packed(Response);
impl Packed {
    fn of(r: &Response) -> Option<Packed> {
        let mut to = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::fast());
        to.write_all(&r.body).ok()?;
        let mut body = to.finish().ok()?;
        body.shrink_to_fit();
        Some(Packed(Response { status: r.status, headers: r.headers.clone(), body }))
    }
    fn open(&self) -> Option<Response> {
        let mut body = Vec::new();
        flate2::read::DeflateDecoder::new(&self.0.body[..]).read_to_end(&mut body).ok()?;
        Some(Response { status: self.0.status, headers: self.0.headers.clone(), body })
    }
}

#[derive(Default)]
struct Held {
    answers: HashMap<String, Answer>,
    /// Being asked for, since when.
    asking: Vec<(String, f64)>,
}

#[derive(Default)]
pub(crate) struct Shared {
    held: Mutex<Held>,
    done: Condvar,
    heard: Mutex<Option<Heard>>,
}

/// Whether this is one of the lists `Prices` loads.
pub(crate) fn is_list(path: &str) -> bool {
    path.starts_with(POE1) || POE2.iter().any(|p| path.starts_with(p))
}

/// A browser writes some marks in a league's name another way.
pub(crate) fn decoded(path: &str) -> String {
    let b = path.as_bytes();
    let hex = |i: usize| b.get(i).and_then(|c| (*c as char).to_digit(16));
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match (b[i], hex(i + 1), hex(i + 2)) {
            (b'%', Some(h), Some(l)) => {
                out.push((h * 16 + l) as u8);
                i += 3;
            }
            (c, ..) => {
                out.push(c);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// How long the answer may serve others. None: an error page or a list cut
/// short, which the next one asks for again.
fn good_for(path: &str, answer: &Response) -> Option<f64> {
    let has = |part: &[u8]| answer.body.windows(part.len()).any(|w| w == part);
    if !answer.ok() || serde_json::from_slice::<serde::de::IgnoredAny>(&answer.body).is_err() {
        return None;
    }
    if path.starts_with(POE1) {
        return has(br#"{"name":"#).then_some(SHARED_FOR_MS);
    }
    Some(if has(br#""lines":[{"#) { SHARED_FOR_MS } else { EMPTY_FOR_MS })
}

/// Takes the request off the list of those under way, also when the call panics.
struct Asking<'a>(&'a Shared, (String, f64));
impl Drop for Asking<'_> {
    fn drop(&mut self) {
        lock(&self.0.held).asking.retain(|a| *a != self.1);
        self.0.done.notify_all();
    }
}

impl Shared {
    pub fn on_heard(&self, f: Heard) {
        *lock(&self.heard) = Some(f);
    }
    /// What is too old to serve anyone goes.
    pub fn tidy(&self, now: f64) {
        lock(&self.held).answers.retain(|_, a| now < a.until);
    }

    /// The list, and when it was asked for. A second asker waits for the first
    /// one's answer; only a good one is kept.
    pub fn get(&self, c: &Inner, req: &Request, page: bool) -> Result<(f64, Response), String> {
        let path = decoded(&req.path);
        let asked = {
            let mut held = lock(&self.held);
            loop {
                let now = c.clock.now();
                if let Some(a) = held.answers.get(&path).filter(|a| now < a.until) {
                    let (asked, response) = (a.asked, a.response.clone());
                    drop(held);
                    return response.open().map(|r| (asked, r)).ok_or_else(|| "a kept price list doesn't open".into());
                }
                if !held.asking.iter().any(|(p, at)| *p == path && now - at < STUCK_MS) {
                    held.asking.push((path.clone(), now));
                    break now;
                }
                held = self.done.wait_timeout(held, Duration::from_secs(5)).unwrap_or_else(|e| e.into_inner()).0;
            }
        };
        let asking = Asking(self, (path.clone(), asked));
        // The price download keeps its own time, and isn't held by the others' pause.
        let response = if is_list(&path) {
            let r = c.transport.send(req)?;
            if r.status == 429 { c.ninja().too_many(c.clock.now()) }
            r
        } else { c.ask_ninja(req)? };
        let good = good_for(&path, &response);
        if let Some(ms) = good && let Some(packed) = Packed::of(&response) {
            let kept = Answer { asked, until: asked + ms, response: Arc::new(packed) };
            lock(&self.held).answers.insert(path.clone(), kept);
        }
        drop(asking);
        if page && good.is_some() && let Some(f) = &*lock(&self.heard) {
            f(&path);
        }
        Ok((asked, response))
    }
}
