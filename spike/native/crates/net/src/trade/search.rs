//! One price check's search as the listing table runs it: the first pages, more
//! pages while too few rows show, and Load more and Pricier on a click.

use super::listing::{Grouped, Listing, SearchResult, fold_seller_listings, seller_runs};
use super::ask::{AskAgain, NO_ANSWER, Stage};
use super::ratelimit::wait_named;
use crate::client::{Client, Inner, Policy, Search, Wait};
use crate::job::{CANCELLED, Cancel, Job, lock};
use crate::table::currency::{CHAOS_HUNT_LIMIT, chaos_may_hide};
use serde_json::{Value, json};
use std::collections::HashSet;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};

const PAGE: usize = 10;
const API_FETCH_LIMIT: usize = 100;
/// Pages one Load more click adds.
pub const MORE_PAGES: usize = 2;
const MIN_NOT_GROUPED: usize = 7;
const MIN_GROUPED: usize = 10;

pub type SameStats = Arc<dyn Fn(&Listing, &Listing) -> bool + Send + Sync>;

/// What a search needs besides its body.
#[derive(Clone)]
pub struct ListingQuery {
    pub search: Search,
    /// Tells one checked item from another: a wait never brings back another item's listings.
    pub item: u64,
    /// The search's currency filter (filters.trade.currency).
    pub currency: Option<String>,
    pub collapse_merchant: bool,
    /// Prices count each seller once, so the opening fetch goes by how many sellers are in.
    pub sellers_once: bool,
    /// Whether two listings of one seller show the same stats.
    pub same: SameStats,
}

impl ListingQuery {
    fn text(&self) -> String {
        format!("{}|{}", self.search.league, self.search.body)
    }
}

/// What the table shows now.
#[derive(Clone, Default)]
pub struct View {
    pub fetching: bool,
    pub error: Option<String>,
    /// "Retry after N seconds": the last listings stay under a wait strip.
    pub limit_wait: Option<String>,
    /// The trade site never answered: loading stopped, and the player says when to ask again.
    pub no_answer: bool,
    /// The same for a later page, under the listings that did load.
    pub page_no_answer: bool,
    /// The listings kept under either came from an earlier search of this item.
    pub limit_old: bool,
    pub result: Option<Arc<SearchResult>>,
    pub listings: Vec<Listing>,
    pub more_pages: bool,
    /// Ids handed back but not loaded yet.
    pub left_to_load: usize,
    /// The search found more than the ids it handed back.
    pub source_capped: bool,
    /// Not of a search made now: put back as an earlier one found them, at this time.
    pub then: Option<f64>,
}

#[derive(Clone, Default)]
struct State {
    view: View,
    /// The search the next pages come from: Pricier puts its own here.
    source: Option<Arc<SearchResult>>,
    fetched: usize,
    page_loading: bool,
    item: u64,
    query: String,
    asked: Option<Asked>,
    /// The listings on screen before this search, until it has an answer: a newer search puts these back too.
    behind: Option<Box<State>>,
}

/// The parts of the query later pages need.
#[derive(Clone)]
struct Asked {
    collapse_merchant: bool,
    sellers_once: bool,
    same: SameStats,
}

impl State {
    fn can_fetch_more(&self) -> bool {
        self.source.as_ref().is_some_and(|s| self.fetched < s.result.len() && self.fetched < API_FETCH_LIMIT)
    }
    fn settle(&mut self) {
        self.view.fetching = false;
        if self.view.result.is_some() { self.behind = None }
        self.view.more_pages = self.can_fetch_more();
        self.view.left_to_load = self.source.as_ref().map_or(0, |s| s.result.len().min(API_FETCH_LIMIT).saturating_sub(self.fetched));
    }
    /// Said under the listings, unless the strip over them says it.
    fn say_no_answer(&mut self) {
        self.view.page_no_answer |= !self.view.no_answer;
    }
    fn grouped(&self) -> Vec<Grouped> {
        match &self.asked {
            Some(a) => fold_seller_listings(&self.view.listings, a.collapse_merchant, &*a.same),
            None => vec![],
        }
    }
}

/// One loader at a time: a click waits for the pages already on their way.
struct Gate {
    busy: Mutex<bool>,
    free: Condvar,
}
impl Gate {
    fn enter(&self) {
        let mut busy = lock(&self.busy);
        while *busy {
            busy = self.free.wait(busy).unwrap_or_else(|e| e.into_inner());
        }
        *busy = true;
    }
}
/// Leaves the gate when dropped, whatever happened inside.
struct Inside(Arc<Gate>);
impl Drop for Inside {
    fn drop(&mut self) {
        *lock(&self.0.busy) = false;
        self.0.free.notify_one();
    }
}

struct Run {
    id: Cancel,
    gate: Arc<Gate>,
    /// Each search has its own: a press never asks again for an item moved on from.
    again: AskAgain,
}

struct Shared {
    state: Mutex<State>,
    run: Mutex<Run>,
    /// Requests the site never answered. More pages asked for before one of those
    /// aren't sent after it: the player presses again.
    given_up: AtomicUsize,
    changed: Box<dyn Fn() + Send + Sync>,
}

/// Dropped with the window or the item it was for: pages still waiting their turn aren't sent.
pub struct ListingSearch {
    client: Client,
    shared: Arc<Shared>,
}

/// One search's own view of the shared state: it stops writing once replaced.
struct Pager<'a> {
    client: &'a Arc<Inner>,
    shared: &'a Shared,
    run: &'a Cancel,
    again: &'a AskAgain,
}

impl Pager<'_> {
    /// Changes the state and tells the window, unless a newer search owns it.
    fn update<T>(&self, change: impl FnOnce(&mut State) -> T) -> Result<T, String> {
        let out = {
            // Cancelled under the state's lock, so an old search never writes late.
            let mut state = lock(&self.shared.state);
            if self.run.is_cancelled() {
                return Err(CANCELLED.into());
            }
            change(&mut state)
        };
        (self.shared.changed)();
        Ok(out)
    }

    fn page(&self, query: &str, ids: &[String], wait: Wait, sent: impl FnOnce()) -> Result<Vec<Listing>, String> {
        let page = self.client.page(query, ids, false, wait, self.run, Some(self.again), sent);
        if matches!(&page, Err(e) if e == NO_ANSWER) { self.gave_up() }
        page
    }
    fn gave_up(&self) {
        if !self.run.is_cancelled() { self.shared.given_up.fetch_add(1, Ordering::Relaxed); }
    }

    fn next_page(&self) -> Result<(), String> {
        let (source, ids) = self.update(|s| {
            let source = s.source.clone().ok_or(CANCELLED)?;
            let ids: Vec<String> = source.result.iter().skip(s.fetched).take(PAGE).cloned().collect();
            s.fetched += PAGE;
            s.page_loading = true;
            Ok::<_, String>((source, ids))
        })??;
        let page = self.page(&source.id, &ids, Wait::Next, || {});
        self.update(|s| {
            s.page_loading = false;
            match page {
                Ok(rows) => {
                    s.view.page_no_answer = false;
                    // Under older listings the strip stays: it's the newer search that got no answer.
                    if s.view.listings.is_empty() { s.view.no_answer = false }
                    s.view.listings.extend(rows);
                    Ok(())
                }
                Err(e) => {
                    // A failed page can be asked for again.
                    s.fetched -= PAGE;
                    Err(e)
                }
            }
        })?
    }

    fn state<T>(&self, read: impl FnOnce(&State) -> T) -> T {
        read(&lock(&self.shared.state))
    }

    /// `one_by_one`: the second page waits for the first, so a site that doesn't answer is asked once.
    fn open(&self, q: &ListingQuery, one_by_one: bool) -> Result<(), String> {
        let found = self.client.search(&q.search, self.run, Some(self.again))?;
        self.update(|s| {
            s.view.result = Some(found.clone());
            s.view.source_capped = found.total > found.result.len() as f64;
            s.source = Some(found.clone());
            s.item = q.item;
            s.query = q.text();
            s.asked = Some(Asked { collapse_merchant: q.collapse_merchant, sellers_once: q.sellers_once, same: q.same.clone() });
            s.fetched = 2 * PAGE;
            s.page_loading = true;
        })?;

        // The first two pages go out together, the rest on demand.
        let pages: Vec<&[String]> = found.result.chunks(PAGE).take(2).collect();
        let first_two = std::thread::scope(|scope| {
            let mut second = None;
            let first = match pages.first() {
                None => Ok(()),
                Some(ids) => self
                    .page(&found.id, ids, Wait::First, || {
                        if let Some(ids) = pages.get(1).filter(|_| !one_by_one) {
                            second = Some(scope.spawn(|| self.page(&found.id, ids, Wait::Next, || {})));
                        }
                    })
                    .and_then(|rows| self.update(|s| s.view.listings.extend(rows))),
            };
            if one_by_one && let (Ok(()), Some(ids)) = (&first, pages.get(1)) {
                let rows = self.page(&found.id, ids, Wait::Next, || {})?;
                return self.update(|s| s.view.listings.extend(rows));
            }
            let second = second.map(|t| t.join().unwrap_or_else(|_| Err("The request failed".into())));
            first?;
            match second {
                Some(rows) => self.update(|s| rows.map(|rows| s.view.listings.extend(rows)))?,
                None => Ok(()),
            }
        });
        self.update(|s| s.page_loading = false)?;
        if let Err(e) = first_two {
            // Loading further pages would leave a hole in the prices, so it
            // stops here; Load more asks for the failed one again.
            return self.update(|s| {
                if s.view.listings.is_empty() {
                    s.fetched = 0;
                    return Err(e);
                }
                s.fetched = PAGE;
                s.view.page_no_answer = e == NO_ANSWER;
                Ok(())
            })?;
        }

        loop {
            let more = self.state(|s| {
                if s.asked.as_ref().is_some_and(|a| a.sellers_once) {
                    let sellers: HashSet<&str> = s.view.listings.iter().map(|l| l.account_name.as_str()).collect();
                    return sellers.len() < MIN_GROUPED && s.can_fetch_more();
                }
                let runs = seller_runs(&s.grouped());
                let single = runs.iter().filter(|copies| **copies <= 2).count();
                (single < MIN_NOT_GROUPED || runs.len() < MIN_GROUPED) && s.can_fetch_more()
            });
            if !more {
                break;
            }
            if let Err(e) = self.next_page() {
                // What already loaded stays, and the opening fetch ends.
                return self.update(|s| {
                    if s.view.listings.is_empty() { return Err(e) }
                    s.view.page_no_answer = e == NO_ANSWER;
                    Ok(())
                })?;
            }
        }
        // No chaos listing yet: cheaper ones may sort behind the divines. Only
        // while the fetch limit has room; a refused page just ends the hunt.
        let poe2 = self.client.options().poe2;
        while self.state(|s| s.fetched < CHAOS_HUNT_LIMIT && s.can_fetch_more() && chaos_may_hide(&s.view.listings, q.currency.as_deref(), poe2)) {
            if let Err(e) = self.client.prevent_queue(&[Policy::Fetch]).and_then(|()| self.next_page()) {
                self.update(|s| s.view.page_no_answer = e == NO_ANSWER)?;
                break;
            }
        }
        Ok(())
    }

    /// Further pages until `enough`, `max` are in or the search runs out.
    fn more(&self, enough: &dyn Fn(&View) -> bool, max: usize) -> Result<(), String> {
        for _ in 0..max {
            if self.run.is_cancelled() || self.state(|s| enough(&s.view) || !s.can_fetch_more()) {
                break;
            }
            self.client.prevent_queue(&[Policy::Fetch])?;
            self.next_page()?;
        }
        Ok(())
    }

    fn pricier(&self, q: &ListingQuery, min: f64) -> Result<Option<String>, String> {
        let mut search = q.search.clone();
        set_price_floor(&mut search.body, min);
        let found = self.client.search(&search, self.run, Some(self.again)).inspect_err(|e| if e == NO_ANSWER { self.gave_up() })?;
        let any = self.update(|s| {
            s.view.page_no_answer = false;
            let fresh: Vec<String> = found.result.iter().filter(|id| !s.view.listings.iter().any(|l| l.id == **id)).cloned().collect();
            let any = !fresh.is_empty();
            s.view.source_capped = found.total > found.result.len() as f64;
            s.source = Some(Arc::new(SearchResult { result: fresh, ..(*found).clone() }));
            s.fetched = 0;
            any
        })?;
        if !any {
            return Ok(Some("none".into()));
        }
        self.more(&|_| false, 2).map(|()| None)
    }
}

/// The same search from `min` up: the currency it asked for stays.
pub fn set_price_floor(body: &mut Value, min: f64) {
    let whole = min.fract() == 0.0 && min.abs() < 1e15;
    let min = if whole { json!(min as i64) } else { json!(min) };
    let mut at = body;
    for key in ["query", "filters", "trade_filters", "filters", "price"] {
        if !at.get(key).is_some_and(Value::is_object) {
            if !at.is_object() {
                return;
            }
            at[key] = json!({});
        }
        at = &mut at[key];
    }
    at["min"] = min;
}

impl ListingSearch {
    /// `changed` is called from a worker thread after every change: read `view` then.
    pub fn new(client: &Client, changed: impl Fn() + Send + Sync + 'static) -> Self {
        let gate = Arc::new(Gate { busy: Mutex::new(false), free: Condvar::new() });
        ListingSearch {
            client: client.clone(),
            shared: Arc::new(Shared { state: Mutex::default(), run: Mutex::new(Run { id: Cancel::default(), gate, again: AskAgain::default() }), given_up: AtomicUsize::new(0), changed: Box::new(changed) }),
        }
    }

    pub fn view(&self) -> View {
        lock(&self.shared.state).view.clone()
    }

    /// The listings with each seller's copies folded together.
    pub fn grouped(&self) -> Vec<Grouped> {
        lock(&self.shared.state).grouped()
    }

    /// Starts a new search; the one before stops where it is.
    pub fn search(&self, q: ListingQuery) {
        self.start(q, false)
    }
    /// After no answer: asks for what's missing. A search answered in the last
    /// few minutes isn't sent again, and its pages go one by one.
    pub fn try_again(&self, q: ListingQuery) {
        self.start(q, true)
    }
    /// What this search found another day, at `then`. Asks the trade site nothing, now or for more of it.
    pub fn put_back(&self, q: &ListingQuery, found: SearchResult, listings: Vec<Listing>, then: f64) {
        {
            let mut state = lock(&self.shared.state);
            lock(&self.shared.run).id.cancel();
            *state = State {
                view: View { result: Some(Arc::new(found)), listings, then: Some(then), ..View::default() },
                item: q.item, query: q.text(), asked: Some(Asked { collapse_merchant: q.collapse_merchant, sellers_once: q.sellers_once, same: q.same.clone() }),
                ..State::default()
            };
        }
        (self.shared.changed)();
    }
    /// Whether what the search waits for can be asked once more.
    pub fn stage(&self) -> Stage {
        self.again().stage()
    }
    /// Asks it once more; fails with the wait when the rate limit has no place for it.
    pub fn ask_again(&self) -> Result<(), String> {
        self.again().press()
    }
    fn again(&self) -> AskAgain {
        lock(&self.shared.run).again.clone()
    }
    fn start(&self, q: ListingQuery, one_by_one: bool) {
        let run = Cancel::default();
        let again = AskAgain::default();
        let gate = Arc::new(Gate { busy: Mutex::new(true), free: Condvar::new() });
        let kept = {
            let mut state = lock(&self.shared.state);
            {
                let mut now = lock(&self.shared.run);
                now.id.cancel();
                *now = Run { id: run.clone(), gate: gate.clone(), again: again.clone() };
            }
            // Put back if the trade site refuses this search for now. A page
            // still loading won't arrive, so it doesn't count.
            let mut kept = std::mem::take(&mut *state);
            if kept.page_loading {
                kept.fetched = kept.fetched.saturating_sub(PAGE);
                kept.page_loading = false;
            }
            // Replaced before its listings came: those before it are the ones to put back.
            let behind = kept.behind.take();
            if kept.view.listings.is_empty() && let Some(b) = behind { kept = *b }
            if !kept.view.listings.is_empty() { state.behind = Some(Box::new(kept.clone())) }
            state.view.fetching = true;
            kept
        };
        (self.shared.changed)();
        let (inner, shared) = (self.client.0.clone(), self.shared.clone());
        let _ = std::thread::Builder::new().name("woke-search".into()).spawn(move || {
            let _inside = Inside(gate);
            let pager = Pager { client: &inner, shared: &shared, run: &run, again: &again };
            let end = pager.open(&q, one_by_one);
            let _ = pager.update(|s| {
                if let Err(e) = end {
                    let silent = e == NO_ANSWER;
                    if silent { pager.gave_up() }
                    if silent || wait_named(&e).is_some() {
                        if kept.view.result.is_some() && !kept.view.listings.is_empty() && s.view.listings.is_empty() && kept.item == q.item {
                            let old = kept.query != q.text();
                            *s = kept;
                            (s.view.error, s.view.limit_wait, s.view.page_no_answer) = (None, None, false);
                            s.view.limit_old = old;
                        }
                        s.view.no_answer = silent;
                        if !silent { s.view.limit_wait = Some(e) }
                    } else {
                        s.view.error = Some(e);
                    }
                }
                s.settle();
            });
        });
    }

    /// Runs `work` once the pages on their way are in, for the search shown now.
    fn after(&self, work: impl FnOnce(&Pager) -> Result<Option<String>, String> + Send + 'static) -> Job<Option<String>> {
        let (run, gate, again) = {
            let r = lock(&self.shared.run);
            (r.id.clone(), r.gate.clone(), r.again.clone())
        };
        let before = self.shared.given_up.load(Ordering::Relaxed);
        let (inner, shared) = (self.client.0.clone(), self.shared.clone());
        Job::spawn(move |_| {
            gate.enter();
            let _inside = Inside(gate);
            let pager = Pager { client: &inner, shared: &shared, run: &run, again: &again };
            let ready = pager.update(|s| {
                let ready = s.source.is_some() && s.view.error.is_none();
                if ready && shared.given_up.load(Ordering::Relaxed) != before {
                    s.say_no_answer();
                    return Some(false);
                }
                s.view.fetching |= ready;
                ready.then_some(true)
            });
            match ready {
                Ok(Some(true)) => {}
                Ok(Some(false)) => return Ok(Some(NO_ANSWER.into())),
                _ => return Ok(None),
            }
            let note = work(&pager).unwrap_or_else(Some);
            if note.as_deref() == Some(NO_ANSWER) { let _ = pager.update(State::say_no_answer); }
            let replaced = pager.update(State::settle).is_err();
            Ok(if replaced { None } else { note })
        })
    }

    /// On a click only: more pages of the same search. Answers with a note when
    /// the trade site stopped it.
    pub fn load_more(&self, max_pages: usize, enough: impl Fn(&View) -> bool + Send + 'static) -> Job<Option<String>> {
        self.after(move |p| p.more(&enough, max_pages).map(|()| None))
    }

    /// On a click only: the same search again from `min` up, added after the
    /// listings loaded. Answers "none" when it found nothing new.
    pub fn load_pricier(&self, q: ListingQuery, min: f64) -> Job<Option<String>> {
        self.after(move |p| p.pricier(&q, min))
    }

}
impl Drop for ListingSearch {
    fn drop(&mut self) {
        let _state = lock(&self.shared.state);
        lock(&self.shared.run).id.cancel();
    }
}
