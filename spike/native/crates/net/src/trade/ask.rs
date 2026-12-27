//! One question to the trade site: waits for its turn under the site's rules,
//! sends it, and keeps the count the answer comes with. The site gets ten
//! seconds; from the fifth the player can ask once more, and whichever request
//! is answered first counts.
use crate::client::{Asker, Inner, Policy, Watch};
use crate::http::{Request, Response};
use crate::job::{CANCELLED, Cancel, lock};
use crate::trade::{allowance, ratelimit};
use serde_json::Value;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

pub const NO_ANSWER: &str = "Trade site didn't answer";

/// How long the site gets.
#[derive(Clone, Copy, Debug)]
pub struct Patience {
    /// A request this long without an answer can be asked again.
    pub again: Duration,
    /// From when a request is sent, the latest one: standing in our own line isn't in it.
    pub limit: Duration,
}
impl Default for Patience {
    fn default() -> Self {
        Patience { again: Duration::from_secs(5), limit: Duration::from_secs(10) }
    }
}

/// Where the first question without an answer is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stage {
    /// Nothing asked, or not for long.
    Early,
    /// It can be asked once more.
    Ready,
    AskedAgain,
}

type Again = Arc<dyn Fn() -> Result<(), String> + Send + Sync>;
struct Waiting {
    id: u64,
    ready: Instant,
    asked_again: bool,
    ask: Again,
}

/// The questions of one search that are waiting for an answer, first asked
/// first. Only the first counts: one press sends one request, once for each.
#[derive(Clone, Default)]
pub struct AskAgain(Arc<Mutex<Vec<Waiting>>>);
impl AskAgain {
    fn add(&self, after: Duration, ask: Again) -> u64 {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        lock(&self.0).push(Waiting { id, ready: Instant::now() + after, asked_again: false, ask });
        id
    }
    fn remove(&self, id: u64) {
        lock(&self.0).retain(|w| w.id != id);
    }
    pub fn stage(&self) -> Stage {
        match lock(&self.0).first() {
            Some(w) if w.asked_again => Stage::AskedAgain,
            Some(w) if Instant::now() >= w.ready => Stage::Ready,
            _ => Stage::Early,
        }
    }
    /// Sends it once more. Fails with the wait when the rate limit has no place for it now.
    pub fn press(&self) -> Result<(), String> {
        let (id, ask) = {
            let mut all = lock(&self.0);
            let Some(w) = all.first_mut().filter(|w| !w.asked_again && Instant::now() >= w.ready) else { return Ok(()) };
            w.asked_again = true;
            (w.id, w.ask.clone())
        };
        let sent = ask();
        if sent.is_err() && let Some(w) = lock(&self.0).iter_mut().find(|w| w.id == id) { w.asked_again = false }
        sent
    }
}

/// A request under way. What it comes to is noted once: one that's dropped keeps
/// its place under the rules, as the site may have counted it.
pub(crate) struct Sent {
    policy: Policy,
    turn: u64,
    who: Asker,
    watch: Option<(Arc<dyn Watch>, u64)>,
    noted: AtomicBool,
}

struct Question {
    state: Mutex<State>,
    changed: Condvar,
    /// Answered or given up: a second request still in line isn't sent.
    over: Cancel,
}
struct State {
    /// Requests that can still be answered.
    open: usize,
    ends: Instant,
    sent: Vec<Arc<Sent>>,
    answer: Option<Result<Value, String>>,
}

impl Inner {
    /// Before a request that has its turn goes out.
    pub(crate) fn sending(&self, policy: Policy, turn: u64, who: &Asker) -> Arc<Sent> {
        let watch = self.watcher().map(|w| { let token = w.started(); (w, token) });
        Arc::new(Sent { policy, turn, who: who.clone(), watch, noted: AtomicBool::new(false) })
    }
    /// Counts its answer; none when it failed or isn't waited for any longer.
    pub(crate) fn note(&self, sent: &Sent, answer: Option<&Response>) {
        if sent.noted.swap(true, Ordering::Relaxed) { return }
        if let Some((watch, token)) = &sent.watch {
            watch.ended(*token, answer.map(|a| (sent.policy.trade(), a.status, &a.headers)), sent.who.price_check, sent.who.item.as_deref());
        }
        let now = self.clock.now();
        let kind = match sent.policy { Policy::Search => Some(allowance::Kind::Search), Policy::Fetch => Some(allowance::Kind::Fetch), Policy::Exchange => None };
        if let (Some(kind), Some(a)) = (kind, answer) { self.record(sent.who.item.as_deref().unwrap_or(""), kind, a, now) }
        lock(self.limits(sent.policy)).answered(sent.turn, answer.map(|a| &a.headers), self.options().api_latency_seconds, now);
    }

    /// `sent` is called once the first request has its turn.
    pub(crate) fn ask_site(self: &Arc<Self>, policy: Policy, req: Request, cancel: &Cancel, again: Option<&AskAgain>, sent: impl FnOnce()) -> Result<Value, String> {
        let turn = self.take_turn(policy, cancel)?;
        sent();
        let patience = self.patience();
        let q = Arc::new(Question {
            state: Mutex::new(State { open: 1, ends: Instant::now() + patience.limit, sent: vec![], answer: None }),
            changed: Condvar::new(), over: Cancel::default(),
        });
        self.send_for(&q, policy, Some(turn), &req);
        let waiting = again.map(|a| {
            let (inner, q) = (Arc::downgrade(self), Arc::downgrade(&q));
            (a, a.add(patience.again, Arc::new(move || {
                let (Some(inner), Some(q)) = (inner.upgrade(), q.upgrade()) else { return Ok(()) };
                // Nothing is sent when there's no place for it now.
                inner.prevent_queue(&[policy])?;
                {
                    let mut state = lock(&q.state);
                    if q.over.is_cancelled() || state.answer.is_some() { return Ok(()) }
                    state.open += 1;
                    state.ends = Instant::now() + patience.limit;
                }
                inner.send_for(&q, policy, None, &req);
                Ok(())
            })))
        });
        let (answer, dropped) = {
            let mut state = lock(&q.state);
            loop {
                let left = state.ends.saturating_duration_since(Instant::now());
                if state.answer.is_some() || left.is_zero() { break }
                state = q.changed.wait_timeout(state, left).unwrap_or_else(|e| e.into_inner()).0;
            }
            q.over.cancel();
            (state.answer.take().unwrap_or_else(|| Err(NO_ANSWER.into())), std::mem::take(&mut state.sent))
        };
        if let Some((again, id)) = waiting { again.remove(id) }
        for sent in dropped { self.note(&sent, None) }
        answer
    }

    /// One request of a question, on a thread of its own: a site that says
    /// nothing holds it long after the question is over.
    fn send_for(self: &Arc<Self>, q: &Arc<Question>, policy: Policy, turn: Option<u64>, req: &Request) {
        let (inner, theirs, req) = (self.clone(), q.clone(), req.clone());
        let started = std::thread::Builder::new().name("woke-ask".into()).spawn(move || {
            let answer = inner.one_request(&theirs, policy, turn, &req);
            theirs.end(answer);
        });
        if started.is_err() { q.end(Err("The request failed".into())) }
    }
    fn one_request(&self, q: &Question, policy: Policy, turn: Option<u64>, req: &Request) -> Result<Value, String> {
        let again = turn.is_none();
        let turn = match turn { Some(turn) => turn, None => self.take_turn(policy, &q.over)? };
        let sent = self.sending(policy, turn, &self.asker());
        {
            let mut state = lock(&q.state);
            if q.over.is_cancelled() {
                drop(state);
                self.note(&sent, None);
                return Err(CANCELLED.into());
            }
            state.sent.push(sent.clone());
            if again { state.ends = Instant::now() + self.patience().limit }
        }
        let answer = self.transport.send(req);
        // Dropped meanwhile: what it says now is about a question nobody waits for.
        if q.over.is_cancelled() { return Err(CANCELLED.into()) }
        self.note(&sent, answer.as_ref().ok());
        let answer = answer?;
        lock(self.limits(policy)).check_answer(&answer, self.clock.now())?;
        let data: Value = answer.json()?;
        crate::client::site_error(&data)?;
        Ok(data)
    }
}

impl Question {
    /// The first answer counts. A failure only does once no other request can be answered.
    fn end(&self, answer: Result<Value, String>) {
        let mut state = lock(&self.state);
        state.open -= 1;
        if state.answer.is_none() && (answer.is_ok() || state.open == 0) {
            state.answer = Some(answer);
            self.changed.notify_all();
        }
    }
}

/// The wait `press` failed with, for the button's countdown.
pub fn refused_for(error: &str) -> Duration {
    Duration::from_secs_f64(ratelimit::wait_named(error).unwrap_or(1.))
}
