//! The handle the window uses. One per app: every call shares its rate limits,
//! cookies and caches.

use crate::http::{Headers, Request, Response, Transport};
use crate::job::{CANCELLED, Cancel, Job, lock};
use crate::js;
use crate::trade::allowance::{self, Allowance, Ledger};
use crate::trade::ask::{AskAgain, Patience};
use crate::trade::bulk::{self, BulkQuery, BulkSearch};
use crate::trade::cache::{Cache, key_of};
use crate::trade::leagues::{self, League};
use crate::trade::listing::{Listing, RawListing, SearchResult, raw_listings, read_listing};
use crate::trade::poe2::{self, Kind};
use crate::trade::ratelimit::{Limits, prevent_queue, prevent_wait};
use serde_json::{Value, json};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};

/// Whose requests these are, for the sites that are asked.
pub fn user_agent() -> String { VERSION.get().map_or("woke-poe-trade".into(), |v| format!("woke-poe-trade/{v}")) }
static VERSION: std::sync::OnceLock<String> = std::sync::OnceLock::new();
/// The app's own version, said once before the first request.
pub fn app_version(v: String) { let _ = VERSION.set(v); }

/// Time, so tests can move it.
pub trait Clock: Send + Sync {
    /// Milliseconds on a clock that only runs forward.
    fn now(&self) -> f64;
    /// The PC's time, milliseconds since 1970.
    fn wall(&self) -> f64;
    fn sleep(&self, ms: f64);
}

#[derive(Clone, Copy)]
pub struct SystemClock(Instant);
impl Default for SystemClock {
    fn default() -> Self {
        SystemClock(Instant::now())
    }
}
impl Clock for SystemClock {
    fn now(&self) -> f64 {
        self.0.elapsed().as_secs_f64() * 1000.0
    }
    fn wall(&self) -> f64 {
        woke_base::time::now_ms() as f64
    }
    fn sleep(&self, ms: f64) {
        std::thread::sleep(Duration::from_secs_f64(ms.max(0.0) / 1000.0));
    }
}

/// The settings the calls read. Change them any time with `Client::set_options`.
#[derive(Clone, Debug)]
pub struct ClientOptions {
    pub poe2: bool,
    /// The trade site's host. PoE 2 always uses the international one.
    pub trade_host: String,
    /// Seconds added to each rate limit window.
    pub api_latency_seconds: f64,
    /// Your account, to know your own listings.
    pub account_name: String,
}

impl Default for ClientOptions {
    fn default() -> Self {
        ClientOptions { poe2: false, trade_host: poe2::INTL_SITE.into(), api_latency_seconds: 2.0, account_name: String::new() }
    }
}

impl ClientOptions {
    pub fn host(&self) -> &str {
        if self.poe2 { poe2::INTL_SITE } else { &self.trade_host }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Policy {
    Search,
    Exchange,
    Fetch,
}

/// Told of every trade call, before it goes out and when it is over: the PoE 2
/// stash sync gives way to them and reads what they say of the allowance.
pub trait Watch: Send + Sync {
    /// The number comes back in `ended`.
    fn started(&self) -> u64;
    /// `reply`: none when no answer came. `item`: what kind of item it was for, as the
    /// allowance's card names it.
    fn ended(&self, token: u64, reply: Option<(Trade, u16, &Headers)>, price_check: bool, item: Option<&str>);
}
/// What a trade call asks for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Trade { Search, Exchange, Fetch }
impl Trade {
    /// By the path of the site's API; none for one that isn't counted.
    pub fn of(path: &str) -> Option<Trade> {
        let rest = path.strip_prefix("/api/trade")?;
        let rest = rest.strip_prefix('2').unwrap_or(rest).strip_prefix('/')?;
        [("search/", Trade::Search), ("exchange/", Trade::Exchange), ("fetch/", Trade::Fetch)].into_iter().find(|(start, _)| rest.starts_with(start)).map(|(_, t)| t)
    }
    fn policy(self) -> Policy {
        match self { Trade::Search => Policy::Search, Trade::Exchange => Policy::Exchange, Trade::Fetch => Policy::Fetch }
    }
}
impl Policy {
    pub(crate) fn trade(self) -> Trade {
        match self { Policy::Search => Trade::Search, Policy::Exchange => Trade::Exchange, Policy::Fetch => Trade::Fetch }
    }
}
/// Who asks, for the allowance's card and `Watch`.
#[derive(Clone, Debug, Default)]
pub struct Asker { pub price_check: bool, pub item: Option<String> }

/// Longer than this a page's trade call isn't kept waiting for its turn.
const PASS_WAIT_MS: f64 = 10_000.0;

/// What the trade site last said of its limits, for every client of a run: a
/// game started again, or the other game, still has to wait what it was told.
#[derive(Clone, Default)]
pub struct Owed(Arc<Said>);
#[derive(Default)]
struct Said {
    /// The one its times are on.
    clock: SystemClock,
    search: Mutex<Limits>,
    exchange: Mutex<Limits>,
    fetch: Mutex<Limits>,
    ledger: Mutex<Ledger>,
    ninja: crate::prices::overview::Pause,
}

pub(crate) struct Inner {
    watch: RwLock<Option<Arc<dyn Watch>>>,
    pub transport: Box<dyn Transport>,
    pub clock: Box<dyn Clock>,
    options: RwLock<ClientOptions>,
    patience: Mutex<Patience>,
    owed: Owed,
    searches: Mutex<Cache<SearchResult>>,
    pages: Mutex<Cache<Vec<RawListing>>>,
    bulks: Mutex<Cache<Value>>,
    last_search: Mutex<f64>,
    pub trips: crate::travel::Trips,
    pub lists: crate::prices::shared::Shared,
    /// Pages standing in line for their turn.
    in_line: AtomicU32,
    /// The same of each kind, as `rules` lists them: searches, the exchange, item reads.
    waiting: [AtomicU32; 3],
}

/// How long a page of listings may stand in line. The first says its wait at
/// once, on the strip. Later ones wait under listings already shown; any
/// longer and Load more asks for them.
#[derive(Clone, Copy, PartialEq)]
pub enum Wait { Any, First, Next }

#[derive(Clone)]
pub struct Client(pub(crate) Arc<Inner>);

/// A trade search: `body` in PoE 1's layout (what crates/price builds), laid
/// out for PoE 2 here unless `as_is`.
#[derive(Clone, Debug, Default)]
pub struct Search {
    pub body: Value,
    pub league: String,
    /// Skips the cache.
    pub fresh: bool,
    pub as_is: bool,
}

/// The site answers an error as JSON with its own text.
pub(crate) fn site_error(answer: &Value) -> Result<(), String> {
    match answer.get("error").filter(|e| !e.is_null()) {
        Some(e) => Err(e.get("message").and_then(Value::as_str).unwrap_or("Unknown error").to_string()),
        None => Ok(()),
    }
}

fn too_soon(wait: &str) -> Response {
    let seconds = crate::trade::ratelimit::wait_named(wait).unwrap_or(60.0).max(1.0);
    Response {
        status: 429,
        headers: Headers::new([("content-type", "application/json".to_string()), ("retry-after", js::num(seconds))]),
        body: json!({ "error": { "code": 3, "message": "Rate limit exceeded" } }).to_string().into_bytes(),
    }
}

impl Inner {
    pub(crate) fn ninja(&self) -> &crate::prices::overview::Pause { &self.owed.0.ninja }
    pub fn options(&self) -> ClientOptions {
        self.options.read().unwrap_or_else(|e| e.into_inner()).clone()
    }

    pub fn limits(&self, policy: Policy) -> &Mutex<Limits> {
        match policy {
            Policy::Search => &self.owed.0.search,
            Policy::Exchange => &self.owed.0.exchange,
            Policy::Fetch => &self.owed.0.fetch,
        }
    }

    /// Fails, naming the wait, if one more request of these kinds would queue.
    pub fn prevent_queue(&self, policies: &[Policy]) -> Result<(), String> {
        let now = self.clock.now();
        let mut held: Vec<_> = policies.iter().map(|p| lock(self.limits(*p))).collect();
        let mut targets: Vec<(u32, &mut Limits)> = held.iter_mut().map(|l| (1, &mut **l)).collect();
        prevent_queue(&mut targets, now)
    }

    /// Waits for a slot under every rule and takes it. A penalty can start
    /// meanwhile: then nothing may be sent.
    pub(crate) fn take_turn(&self, policy: Policy, cancel: &Cancel) -> Result<u64, String> {
        let mut waits = false;
        let turn = loop {
            if cancel.is_cancelled() {
                break Err(CANCELLED.into());
            }
            let mut limits = lock(self.limits(policy));
            match limits.ask(self.clock.now()) {
                Ok(turn) => break turn,
                Err(wait) => {
                    drop(limits);
                    if !waits && policy == Policy::Fetch { self.in_line.fetch_add(1, Ordering::Relaxed); }
                    if !waits { self.waiting[policy as usize].fetch_add(1, Ordering::Relaxed); }
                    waits = true;
                    // In short steps: new limits and a cancel are seen soon.
                    self.clock.sleep(wait.min(100.0));
                }
            }
        };
        if waits { self.waiting[policy as usize].fetch_sub(1, Ordering::Relaxed); }
        if waits && policy == Policy::Fetch { self.in_line.fetch_sub(1, Ordering::Relaxed); }
        turn
    }

    pub(crate) fn patience(&self) -> Patience {
        *lock(&self.patience)
    }
    pub(crate) fn watcher(&self) -> Option<Arc<dyn Watch>> {
        self.watch.read().unwrap_or_else(|e| e.into_inner()).clone()
    }
    pub(crate) fn asker(&self) -> Asker {
        Asker { price_check: true, item: Some(lock(&self.owed.0.ledger).about.clone()).filter(|a| !a.is_empty()) }
    }
    pub(crate) fn record(&self, item: &str, kind: allowance::Kind, answer: &Response, now: f64) {
        lock(&self.owed.0.ledger).record_for(item, kind, answer.status, &answer.headers, now);
    }

    /// One trade call that has its turn: the answer as it came, counted.
    fn send(&self, policy: Policy, turn: u64, req: &Request, who: &Asker) -> Result<Response, String> {
        let sent = self.sending(policy, turn, who);
        let answer = self.transport.send(req);
        self.note(&sent, answer.as_ref().ok());
        answer
    }

    /// A trade call as a page of today's app words it, on the same count as
    /// everything else. When its turn is too far off nothing is sent, and the
    /// answer is the site's own way of saying how long to wait.
    pub fn pass(&self, trade: Trade, req: &Request, who: &Asker) -> Result<Response, String> {
        let policy = trade.policy();
        if let Err(wait) = self.prevent(policy, PASS_WAIT_MS) { return Ok(too_soon(&wait)) }
        match self.take_turn(policy, &Cancel::default()) {
            Ok(turn) => self.send(policy, turn, req, who),
            Err(wait) => Ok(too_soon(&wait)),
        }
    }
    fn prevent(&self, policy: Policy, most: f64) -> Result<(), String> {
        let now = self.clock.now();
        prevent_wait(&mut [(1, &mut *lock(self.limits(policy)))], most, now)
    }

    /// `again`: lets the player ask once more while the answer is awaited.
    pub fn search(self: &Arc<Self>, s: &Search, cancel: &Cancel, again: Option<&AskAgain>) -> Result<Arc<SearchResult>, String> {
        let opts = self.options();
        let key = key_of(&json!([s.body, s.league, opts.poe2, opts.host()]));
        if !s.fresh
            && let Some(hit) = lock(&self.searches).get(&key, self.clock.now())
        {
            return Ok(hit);
        }
        *lock(&self.last_search) = self.clock.wall();
        self.prevent_queue(&[Policy::Search, Policy::Fetch])?;
        let body = if s.as_is { s.body.clone() } else { poe2::for_game(&s.body, opts.poe2) };
        let req = Request::post(opts.host(), poe2::api_path(Kind::Search, &s.league, opts.poe2), body.to_string());
        let data = self.ask_site(Policy::Search, req, cancel, again, || {})?;
        let data: Arc<SearchResult> = Arc::new(serde_json::from_value(data).map_err(|_| "The answer could not be read".to_string())?);
        lock(&self.searches).set(key, data.clone(), self.clock.now());
        Ok(data)
    }

    /// Ten listings at most. `sent` is called once the request has its slot,
    /// so a page asked for right after can't overtake it.
    pub fn fetch(self: &Arc<Self>, query_id: &str, ids: &[String], fresh: bool, cancel: &Cancel, sent: impl FnOnce()) -> Result<Vec<Listing>, String> {
        self.page(query_id, ids, fresh, Wait::Any, cancel, None, sent)
    }

    /// `fetch`, failing with the wait where it would be longer than `wait` allows.
    #[allow(clippy::too_many_arguments)]
    pub fn page(self: &Arc<Self>, query_id: &str, ids: &[String], fresh: bool, wait: Wait, cancel: &Cancel, again: Option<&AskAgain>, sent: impl FnOnce()) -> Result<Vec<Listing>, String> {
        let opts = self.options();
        let key = ids.join(",");
        let hit = if fresh { None } else { lock(&self.pages).get(&key, self.clock.now()) };
        let raw = match hit {
            Some(raw) => {
                sent();
                raw
            }
            None => {
                {
                    let now = self.clock.now();
                    let mut limits = lock(self.limits(Policy::Fetch));
                    match wait {
                        Wait::Any => limits.check_restricted(now)?,
                        Wait::First => prevent_wait(&mut [(1, &mut *limits)], 1500.0, now)?,
                        Wait::Next => prevent_wait(&mut [(1 + self.in_line.load(Ordering::Relaxed), &mut *limits)], 15_000.0, now)?,
                    }
                }
                let mut data = self.ask_site(Policy::Fetch, Request::get(opts.host(), poe2::fetch_path(ids, query_id, opts.poe2)), cancel, again, sent)?;
                let raw = Arc::new(raw_listings(data.get_mut("result").map(Value::take).unwrap_or_default()));
                lock(&self.pages).set(key, raw.clone(), self.clock.now());
                raw
            }
        };
        let now = self.clock.wall();
        Ok(raw.iter().map(|r| read_listing(r, &opts.account_name, now)).collect())
    }

    /// `wait`: a search the app makes by itself takes its turn instead of failing.
    pub fn bulk(self: &Arc<Self>, q: &BulkQuery, wait: bool, cancel: &Cancel, again: Option<&AskAgain>) -> Result<Vec<Option<BulkSearch>>, String> {
        let opts = self.options();
        let body = q.body();
        let key = key_of(&json!([body, q.league, opts.poe2, opts.host()]));
        let hit = lock(&self.bulks).get(&key, self.clock.now());
        let data = match hit {
            Some(data) => data,
            None => {
                if !wait {
                    self.prevent_queue(&[Policy::Exchange])?;
                }
                let req = Request::post(opts.host(), poe2::api_path(Kind::Exchange, &q.league, opts.poe2), body.to_string());
                let data = self.ask_site(Policy::Exchange, req, cancel, again, || {}).map_err(|e| if e == CANCELLED { bulk::STALE.into() } else { e })?;
                let data = Arc::new(data);
                lock(&self.bulks).set(key, data.clone(), self.clock.now());
                data
            }
        };
        Ok(bulk::split_answer(&data, &q.have, &opts.account_name, self.clock.wall()))
    }

    pub fn leagues(&self) -> Result<Vec<League>, String> {
        let opts = self.options();
        let path = if opts.poe2 { "/api/trade2/data/leagues" } else { "/api/leagues?type=main&realm=pc" };
        let answer = self.transport.send(&Request::get(opts.host(), path))?;
        if !answer.ok() {
            // Today's app shows the answer's headers as the error.
            let headers: serde_json::Map<String, Value> = answer.headers.iter().map(|(k, v)| (k.to_string(), v.into())).collect();
            return Err(Value::Object(headers).to_string());
        }
        let data: Value = answer.json()?;
        let list = if opts.poe2 { leagues::poe2_listed(&data) } else { leagues::poe1_listed(&data) };
        // An empty answer would leave no league at all.
        if list.is_empty() { Err("The league list came back empty".into()) } else { Ok(list) }
    }
}

impl Client {
    #[cfg(windows)]
    pub fn new(options: ClientOptions) -> Result<Self, String> {
        if let Some(saved) = crate::saved::Saved::wanted() { return Ok(Self::with(options, Box::new(saved), Box::new(SystemClock::default()))) }
        Ok(Self::with(options, Box::new(crate::http::WinHttp::new(&user_agent())?), Box::new(SystemClock::default())))
    }

    /// On a connection others use too, such as the one with the login.
    pub fn on(options: ClientOptions, transport: Arc<dyn Transport>, owed: Owed) -> Self {
        let clock = owed.0.clock;
        Self::owing(options, Box::new(transport), Box::new(clock), owed)
    }

    pub fn with(options: ClientOptions, transport: Box<dyn Transport>, clock: Box<dyn Clock>) -> Self {
        Self::owing(options, transport, clock, Owed::default())
    }

    /// `clock`: the same one for every client that shares `owed`.
    pub fn owing(options: ClientOptions, transport: Box<dyn Transport>, clock: Box<dyn Clock>, owed: Owed) -> Self {
        Client(Arc::new(Inner {
            watch: RwLock::default(),
            transport,
            clock,
            options: RwLock::new(options),
            patience: Mutex::default(),
            owed,
            searches: Mutex::default(),
            pages: Mutex::default(),
            bulks: Mutex::default(),
            last_search: Mutex::new(0.0),
            trips: Default::default(),
            lists: Default::default(),
            in_line: AtomicU32::new(0),
            waiting: Default::default(),
        }))
    }

    pub fn options(&self) -> ClientOptions {
        self.0.options()
    }
    pub fn set_options(&self, options: ClientOptions) {
        *self.0.options.write().unwrap_or_else(|e| e.into_inner()) = options;
    }

    /// Told of every trade call from here on, this client's own and those passed on.
    pub fn watch(&self, watch: Arc<dyn Watch>) {
        *self.0.watch.write().unwrap_or_else(|e| e.into_inner()) = Some(watch);
    }
    /// A page's own trade call, on this client's count. Waits for its turn, so
    /// not for the window's thread.
    pub fn pass(&self, trade: Trade, req: &Request, who: &Asker) -> Result<Response, String> {
        self.0.pass(trade, req, who)
    }
    /// Anything else on the same connection and cookies.
    pub fn send(&self, req: &Request) -> Result<Response, String> {
        // The page loads the same price lists as the native windows.
        if req.host == "poe.ninja" && req.body.is_none() && crate::prices::shared::is_list(&req.path) {
            return self.0.lists.get(&self.0, req, true).map(|a| a.1);
        }
        let answer = self.0.transport.send(req);
        // The page's own reading of poe.ninja: said to one is said to all.
        if req.host == "poe.ninja" && answer.as_ref().is_ok_and(|a| a.status == 429) { self.0.ninja().too_many(self.0.clock.now()) }
        answer
    }

    /// Forgets kept searches and listings.
    pub fn clear_trade_cache(&self) {
        lock(&self.0.searches).clear();
        lock(&self.0.pages).clear();
    }

    /// Runs `work` with this client on a thread of its own.
    pub(crate) fn job<T: Send + 'static>(&self, work: impl FnOnce(&Arc<Inner>, &Cancel) -> Result<T, String> + Send + 'static) -> Job<T> {
        let inner = self.0.clone();
        Job::spawn(move |cancel| work(&inner, cancel))
    }

    pub fn search(&self, s: Search) -> Job<Arc<SearchResult>> {
        self.job(move |c, cancel| c.search(&s, cancel, None))
    }

    /// Ten listing ids at most.
    pub fn fetch(&self, query_id: String, ids: Vec<String>, fresh: bool) -> Job<Vec<Listing>> {
        self.job(move |c, cancel| c.fetch(&query_id, &ids, fresh, cancel, || {}))
    }

    /// One answer for each currency in `q.have`, in that order. Dropping the
    /// job before its turn comes sends nothing.
    pub fn bulk(&self, q: BulkQuery, wait: bool) -> Job<Vec<Option<BulkSearch>>> {
        self.job(move |c, cancel| c.bulk(&q, wait, cancel, None))
    }
    /// The same, where the player can ask once more while it waits.
    pub fn bulk_asked(&self, q: BulkQuery, again: AskAgain) -> Job<Vec<Option<BulkSearch>>> {
        self.job(move |c, cancel| c.bulk(&q, false, cancel, Some(&again)))
    }
    /// Fails, naming the wait, while a search and its first listings would have to queue.
    pub fn may_search(&self) -> Result<(), String> { self.0.prevent_queue(&[Policy::Search, Policy::Fetch]) }
    /// How long the trade site gets, for tests and pictures.
    pub fn set_patience(&self, patience: Patience) {
        *lock(&self.0.patience) = patience;
    }

    pub fn leagues(&self) -> Job<Vec<League>> {
        self.job(|c, _| c.leagues())
    }

    /// When the last trade search went out, whoever asked (milliseconds): what reads by itself makes way for it.
    pub fn last_search(&self) -> f64 { *lock(&self.0.last_search) }

    /// How long until one more search and its listings could go out, in ms.
    pub fn search_wait(&self) -> f64 {
        let now = self.0.clock.now();
        [Policy::Search, Policy::Fetch]
            .iter()
            .map(|p| {
                let mut l = lock(self.0.limits(*p));
                l.release(now);
                l.restricted_ms(now).max(l.estimate(1, now, false))
            })
            .fold(0.0, f64::max)
    }

    pub fn now(&self) -> f64 {
        self.0.clock.wall()
    }

    /// How much of the trade site's allowance is used, by its last answers.
    pub fn allowance(&self) -> Allowance {
        lock(&self.0.owed.0.ledger).snapshot(self.0.clock.now())
    }
    /// Who used it, of this app's price checks.
    pub fn traffic(&self) -> allowance::Traffic {
        lock(&self.0.owed.0.ledger).traffic(self.0.clock.now())
    }
    /// What the calls from here on count under in the allowance's card.
    pub fn count_as(&self, about: String) {
        lock(&self.0.owed.0.ledger).about = about;
    }
    /// Each policy's rules as the limiter has them, (used, max, seconds), and how many calls wait for their turn.
    pub fn rules(&self) -> [(&'static str, Vec<(usize, f64, f64)>, u32); 3] {
        let now = self.0.clock.now();
        [("Searches", Policy::Search), ("Exchange", Policy::Exchange), ("Item reads", Policy::Fetch)].map(|(label, p)| {
            let mut l = lock(self.0.limits(p));
            l.release(now);
            (label, l.rules.iter().map(|r| (r.stack.len(), r.max, r.window)).collect(), self.0.waiting[p as usize].load(Ordering::Relaxed))
        })
    }
}

/// A trade link's query for a league and body, and the site's page for a search already run.
pub fn trade_link(opts: &ClientOptions, league: &str, body: &Value, result_id: Option<&str>) -> String {
    match result_id {
        Some(id) => poe2::result_url(opts.host(), league, id, opts.poe2),
        None => poe2::search_url(opts.host(), league, &poe2::for_game(body, opts.poe2), opts.poe2),
    }
}

/// `num` for callers that print a price as today's app does.
pub fn number_text(x: f64) -> String {
    js::num(x)
}
