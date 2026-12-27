//! Your PoE 1 stash tabs, for Net worth. Ported from
//! main/src/woke/personal/stash-reader.ts.
use super::items::{jn, query, s};
use super::run::{AppRun, Shared};
use super::tabs::{Refused, api_id, chosen, is_remove_only, parse_api, parse_stash};
use super::{Fail, Reader, Reply, SIGNED_OUT, SITE, is_signed_out};
use crate::files::{Turns, league_name, read_file, read_strict, write_by};
use crate::game::Game;
use crate::json::{num, parse, string, text, there, utf8};
use serde::Deserialize;
use serde_json::value::RawValue;
use serde_json::{Map, Value, json};
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex};
use woke_net::http::Request;
use woke_net::js::encode_uri_component;
use woke_net::session::{Account, read_account};
use woke_base::sync::{Anyway, on_panic};

/// A section whose count stayed the same is read again after this anyway: one
/// map swapped for another keeps the count.
const SECTION_FRESH_MS: f64 = 24. * 3_600_000.;
/// A quiet read's tabs, the first call included.
const AUTO_TABS: usize = 12;
const AUTO_EVERY_MS: f64 = 10. * 60_000.;
/// Stop rather than wait longer between calls.
const MAX_WAIT_MS: f64 = 90_000.;
const OFF: &str = "The stash reader is off.";
const SLOW: &str = "pathofexile.com asked us to slow down. The rest is read later.";

/// What ends a read: said to the player, or something that went wrong.
enum End {
    Stop(Fail),
    Threw(String),
}

impl From<String> for End {
    fn from(e: String) -> Self {
        End::Threw(e)
    }
}

fn stop(kind: &'static str, message: &str) -> End {
    End::Stop(Fail::new(kind, message))
}

fn refused(r: &Reader, e: Refused) -> End {
    // 6: forbidden, so logged out, or another account's stash.
    if e.code == Some(6.) && !r.login.is_good() { stop("signed-out", SIGNED_OUT) } else { stop("failed", &e.text) }
}

#[derive(Clone, Default)]
struct Status {
    running: bool,
    progress: Option<(usize, usize)>,
    league: Option<String>,
    account: Option<String>,
    last_read: Option<f64>,
    waiting: usize,
    skipped: f64,
    listed: f64,
    chosen: usize,
    error: Option<Fail>,
}

impl Status {
    fn json(&self) -> Value {
        json!({
            "running": self.running, "progress": self.progress.map(|(done, total)| json!({ "done": done, "total": total })), "league": self.league,
            "account": self.account, "lastReadAt": self.last_read.map(jn), "waiting": self.waiting, "skipped": jn(self.skipped),
            "listed": jn(self.listed), "chosen": self.chosen, "error": self.error.as_ref().map(Fail::json),
        })
    }
}

#[derive(Default)]
struct State {
    status: Status,
    league: Option<String>,
    /// The app's Account name setting, for when the site doesn't say.
    fallback: Option<String>,
    account: Option<String>,
    /// A sign-out during a read isn't undone by that read ending.
    sign_outs: u64,
    running: bool,
    answer: Value,
}

pub struct Stash {
    dir: PathBuf,
    limiter: Shared,
    map_limiter: Shared,
    last_quiet: Arc<Mutex<f64>>,
    state: Mutex<State>,
    done: Condvar,
    writing: Turns,
}

/// The parts of a saved stash that don't need its items.
#[derive(Deserialize)]
struct Head<'a> {
    #[serde(borrow)]
    version: Option<&'a RawValue>,
    #[serde(borrow)]
    tabs: Option<Vec<HeadTab<'a>>>,
    #[serde(borrow)]
    skipped: Option<&'a RawValue>,
    #[serde(borrow)]
    listed: Option<&'a RawValue>,
}

#[derive(Deserialize)]
struct HeadTab<'a> {
    #[serde(borrow, rename = "readAt")]
    read_at: Option<&'a RawValue>,
}

impl Stash {
    pub fn new(dir: PathBuf, game: Game, run: &AppRun) -> Self {
        Stash {
            dir,
            limiter: run.stash.clone(),
            map_limiter: run.map_tab.clone(),
            last_quiet: run.times(game).stash.clone(),
            state: Mutex::default(),
            done: Condvar::new(),
            writing: Turns::default(),
        }
    }

    pub fn league(&self) -> Option<String> {
        self.state.lock().anyway().league.clone()
    }
    /// Who the site says is signed in.
    pub fn account(&self) -> Option<String> {
        self.state.lock().anyway().account.clone()
    }
    pub fn any_account(&self) -> Option<String> {
        let st = self.state.lock().anyway();
        st.account.clone().or_else(|| st.fallback.clone())
    }
    pub fn set_fallback(&self, name: Option<String>) {
        self.state.lock().anyway().fallback = name;
    }
    pub fn status(&self) -> Value {
        self.state.lock().anyway().status.json()
    }

    fn set(&self, r: &Reader, change: impl FnOnce(&mut Status)) {
        let shown = {
            let mut st = self.state.lock().anyway();
            change(&mut st.status);
            st.status.json()
        };
        r.site.event("stash-reader", shown);
    }

    fn file(&self, league: &str) -> PathBuf {
        self.dir.join(format!("{}.json", league_name(&league.into())))
    }

    /// A league's last read, as the file has it.
    pub fn cache(&self, league: &str) -> Option<String> {
        // Looked through once: megabytes.
        let file = utf8(std::fs::read(self.file(league)).ok()?);
        let ours = self.head(&file).is_some();
        ours.then_some(file)
    }

    fn head<'a>(&self, file: &'a str) -> Option<Head<'a>> {
        serde_json::from_str::<Head>(file).ok().filter(|h| h.version.is_some_and(|v| v.get() == "1") && h.tabs.is_some())
    }

    pub fn set_league(&self, r: &Reader, league: Option<String>) {
        {
            let mut st = self.state.lock().anyway();
            if st.league == league {
                return;
            }
            st.league = league.clone();
        }
        let file = league.as_deref().and_then(|l| self.cache(l));
        let head = file.as_deref().and_then(|f| self.head(f));
        let tabs = head.as_ref().and_then(|h| h.tabs.as_deref()).unwrap_or(&[]);
        let last = tabs.iter().filter_map(|t| crate::json::num(t.read_at)).reduce(f64::max);
        let n = |v: Option<&RawValue>| crate::json::num(v).unwrap_or(0.);
        let (skipped, listed) = head.as_ref().map_or((0., 0.), |h| (n(h.skipped), n(h.listed)));
        self.set(r, |s| {
            (s.league, s.last_read, s.waiting, s.skipped, s.listed, s.chosen, s.error) = (league, last, 0, skipped, listed, tabs.len(), None);
        });
    }

    /// The saved account, before the site has said.
    pub fn restore(&self, r: &Reader, account: String) {
        {
            let mut st = self.state.lock().anyway();
            if st.account.is_some() {
                return;
            }
            st.account = Some(account.clone());
        }
        self.set(r, |s| s.account = Some(account));
    }

    pub fn signed_out(&self, r: &Reader) {
        {
            let mut st = self.state.lock().anyway();
            st.account = None;
            st.sign_outs += 1;
        }
        self.set(r, |s| (s.account, s.error) = (None, Some(Fail::new("signed-out", SIGNED_OUT))));
    }

    /// Who it is, before anybody hears of it: `signed_in` tells.
    pub fn name(&self, account: &str) {
        self.state.lock().anyway().account = Some(account.into());
    }

    pub fn signed_in(&self, r: &Reader, account: &str) {
        if !r.site.live() {
            return;
        }
        self.state.lock().anyway().account = Some(account.into());
        self.set(r, |s| {
            s.account = Some(account.into());
            s.error = s.error.take().filter(|e| e.kind != "signed-out");
        });
    }

    /// A login is there, though not known whose: it may be read again.
    pub fn may_be_in(&self, r: &Reader) {
        if self.error().is_some_and(|e| e.kind == "signed-out") { self.set(r, |s| s.error = s.error.take().filter(|e| e.kind != "signed-out")) }
    }
    /// The login ended before we heard whose it was.
    pub fn is_out(&self, r: &Reader) {
        if self.error().is_none_or(|e| e.kind != "signed-out") { self.signed_out(r) }
    }

    /// Waits for the limit, then asks. `map`: /api/stash, where a 403 refuses
    /// that tab and not the login.
    fn get(&self, r: &Reader, path: String, map: bool) -> Result<Reply, End> {
        let limiter = if map { &self.map_limiter } else { &self.limiter };
        let on = || if r.site.live() { Ok(()) } else { Err(stop("failed", OFF)) };
        on()?;
        let wait = limiter.lock().anyway().delay(r.site.now());
        if wait > MAX_WAIT_MS {
            return Err(End::Stop(Fail::new("rate-limited", SLOW).until(r.site.now() + wait)));
        }
        r.site.sleep(wait);
        on()?;
        limiter.lock().anyway().record(r.site.now());
        let reply = r.site.send(Request::get(SITE, path))?;
        let blocked = {
            let mut l = limiter.lock().anyway();
            l.update(reply.status, &reply.headers, r.site.now());
            l.blocked_until
        };
        if reply.status == 429 {
            return Err(End::Stop(Fail::new("rate-limited", SLOW).until(blocked)));
        }
        if is_signed_out(&reply) && !(map && reply.status == 403) {
            return Err(stop("signed-out", SIGNED_OUT));
        }
        if reply.status != 200 {
            return Err(stop("failed", &format!("pathofexile.com answered {}.", reply.status)));
        }
        Ok(reply)
    }

    fn tab(&self, r: &Reader, league: &str, account: &str, index: f64, list: bool) -> Result<(Option<Vec<Value>>, Vec<String>), End> {
        let q = query(&[("league", league), ("realm", "pc"), ("accountName", account), ("tabIndex", &woke_net::js::num(index)), ("tabs", if list { "1" } else { "0" })]);
        parse_stash(&self.get(r, format!("/character-window/get-stash-items?{q}"), false)?.body).map_err(|e| refused(r, e))
    }

    fn map(&self, r: &Reader, league: &str, id: &str, section: Option<&str>) -> Result<(Vec<Value>, Vec<Value>), End> {
        let parts: Vec<String> = [Some(league), Some(id), section].into_iter().flatten().map(encode_uri_component).collect();
        parse_api(&self.get(r, format!("/api/stash/{}", parts.join("/")), true)?.body).map_err(|e| refused(r, e))
    }

    /// A map tab comes back empty the usual way, so: one call for its
    /// sections, then each special map one whose count changed. What was read
    /// before a stop is kept, and the next read goes on from there.
    fn read_map(&self, r: &Reader, league: &str, tab: &mut Tab) -> Result<(), End> {
        let Some(id) = api_id(s(&tab.info["id"])) else { return Err(stop("failed", &format!("Can't read the map tab \"{}\".", s(&tab.info["name"])))) };
        let (all, _) = self.map(r, league, &id, None)?;
        let mut old = tab.sections.take().unwrap_or_default();
        let now = r.site.now();
        let (mut sections, mut todo) = (vec![], vec![]);
        for c in all.iter().filter(|c| c["section"] == json!("special")) {
            let before = old.iter_mut().rev().find(|o| o["id"] == c["id"]);
            let count = c["count"].as_f64();
            let mut section = c.clone();
            if count == Some(0.) {
                (section["items"], section["readAt"]) = (json!([]), jn(now));
            } else if let Some(b) = before.filter(|b| b["count"].as_f64() == count && b["readAt"].as_f64().is_some_and(|at| now - at < SECTION_FRESH_MS)) {
                (section["items"], section["readAt"]) = (b["items"].clone(), b["readAt"].clone());
            } else {
                // Until it's read: what we had, marked so that it's read next time.
                let had = old.iter().rev().find(|o| o["id"] == c["id"]).map(|b| b["items"].clone()).filter(Value::is_array);
                (section["count"], section["items"]) = (json!(-1), had.unwrap_or(json!([])));
                todo.push((sections.len(), c["count"].clone()));
            }
            sections.push(section);
        }
        let read = || {
            for (at, count) in todo {
                let (_, items) = self.map(r, league, &id, Some(s(&sections[at]["id"])))?;
                let section = &mut sections[at];
                (section["count"], section["items"], section["readAt"]) = (count, items.into(), jn(r.site.now()));
            }
            Ok(())
        };
        let end = read();
        tab.items = vec![text(&sections.iter().flat_map(|c| c["items"].as_array().into_iter().flatten()).collect::<Vec<_>>())];
        tab.sections = Some(sections);
        end
    }

    /// Who is signed in, asked when we don't know.
    fn who(&self, r: &Reader, sign_outs: u64) -> Result<String, End> {
        let mut account = self.account();
        if account.is_none() {
            let reply = r.site.ask_account()?;
            self.limiter.lock().anyway().update(reply.status, &reply.headers, r.site.now());
            let said = read_account(reply.status, &reply.body);
            // The lock a sign-out needs too: it can't come between.
            let one = r.saving.lock().anyway();
            {
                let mut st = self.state.lock().anyway();
                if st.sign_outs != sign_outs {
                    return Err(stop("signed-out", SIGNED_OUT));
                }
                if let Account::In(name) = &said {
                    st.account = Some(name.clone());
                }
            }
            if let Account::In(name) = &said {
                self.set(r, |s| {
                    s.account = Some(name.clone());
                    s.error = s.error.take().filter(|e| e.kind != "signed-out");
                });
            }
            drop(one);
            if let Account::In(name) = said {
                account = Some(name);
            } else if self.state.lock().anyway().fallback.is_none() && r.login.is_good() {
                // The site was busy, and never said it is over.
                let blocked = self.limiter.lock().anyway().blocked_until;
                return Err(if reply.status == 429 { End::Stop(Fail::new("rate-limited", SLOW).until(blocked)) } else { stop("failed", super::NO_ANSWER) });
            }
        }
        account.or_else(|| self.state.lock().anyway().fallback.clone()).ok_or_else(|| stop("signed-out", SIGNED_OUT))
    }

    /// The league's tabs, remove-only ones aside, in one call. Inside: why not.
    pub fn list_tabs(&self, r: &Reader) -> Result<Result<(String, Vec<Value>), String>, String> {
        let (league, sign_outs) = {
            let st = self.state.lock().anyway();
            (st.league.clone(), st.sign_outs)
        };
        let Some(league) = league else { return Ok(Err("No league set.".into())) };
        if !r.site.live() {
            return Ok(Err(OFF.into()));
        }
        let account = match self.who(r, sign_outs) {
            Ok(a) => a,
            Err(End::Threw(e)) => return Err(e),
            Err(End::Stop(e)) => return Ok(Err(e.message)),
        };
        match self.tab(r, &league, &account, 0., true) {
            Ok((tabs, _)) => Ok(Ok((league, tabs.unwrap_or_default().into_iter().filter(|t| !is_remove_only(t)).collect()))),
            Err(End::Threw(e)) => Err(e),
            Err(End::Stop(e)) => {
                if e.kind == "signed-out" {
                    self.signed_out(r);
                    r.login.tell_again();
                }
                Ok(Err(match e.retry_at.filter(|_| e.kind == "rate-limited") {
                    Some(at) => format!("pathofexile.com asked us to slow down. Try again in {} min.", ((at - r.site.now()) / 60_000.).ceil().max(1.)),
                    None => e.message,
                }))
            }
        }
    }

    /// Entering the hideout: a quiet read when one is due.
    pub fn quiet_due(&self, now: f64) -> bool {
        let st = self.state.lock().anyway();
        let error = st.status.error.as_ref();
        if st.league.is_none() || st.running || error.is_some_and(|e| e.kind == "signed-out" || e.retry_at.is_some_and(|at| at > now)) {
            return false;
        }
        let mut last = self.last_quiet.lock().anyway();
        if now - st.status.last_read.unwrap_or(0.).max(*last) < AUTO_EVERY_MS {
            return false;
        }
        *last = now;
        true
    }

    /// Reads every chosen tab, or, quietly, those read longest ago. One under
    /// way answers for this one too.
    pub fn read(&self, r: &Reader, quiet: bool) -> Value {
        {
            let mut st = self.state.lock().anyway();
            if !r.site.live() {
                return st.status.json();
            }
            if st.running {
                st = self.done.wait_while(st, |st| st.running).anyway();
                return st.answer.clone();
            }
            st.running = true;
        }
        let ended = on_panic(|| {
            let mut st = self.state.lock().anyway();
            (st.status.running, st.status.progress, st.status.error) = (false, None, Some(Fail::new("failed", super::BROKE)));
            let shown = st.status.json();
            (st.answer, st.running) = (shown.clone(), false);
            drop(st);
            self.done.notify_all();
            r.site.event("stash-reader", shown);
        });
        self.run(r, quiet);
        drop(ended);
        let answer = {
            let mut st = self.state.lock().anyway();
            st.answer = st.status.json();
            st.running = false;
            st.answer.clone()
        };
        self.done.notify_all();
        answer
    }

    /// The last read's error, for the log.
    pub fn error(&self) -> Option<Fail> {
        self.state.lock().anyway().status.error.clone()
    }

    fn run(&self, r: &Reader, quiet: bool) {
        let (league, sign_outs) = {
            let st = self.state.lock().anyway();
            (st.league.clone(), st.sign_outs)
        };
        let Some(league) = league else {
            return self.set(r, |s| s.error = Some(Fail::new("failed", "No league set.")));
        };
        self.set(r, |s| (s.running, s.progress, s.error) = (true, None, None));
        let mut run = Run { stash: self, r, league: &league, sign_outs, cache: None, listed_at: 0., waiting: 0 };
        let end = run.read(quiet);
        let done_at = r.site.now();
        // Written before the windows hear of the end: they read the file then.
        let saved = run.save();
        let (waiting, any) = (run.waiting, run.any_read());
        let error = match end.and(saved.map_err(End::Threw)) {
            Ok(()) => None,
            Err(End::Stop(f)) => Some(f),
            Err(End::Threw(e)) => Some(Fail::new("failed", &e)),
        };
        if error.as_ref().is_some_and(|e| e.kind == "signed-out") {
            let mut st = self.state.lock().anyway();
            if st.sign_outs == sign_outs {
                st.account = None;
            }
            drop(st);
            // Should they have signed in again while the file was written.
            r.login.tell_again();
        }
        // A sign-out comes before this or after it, or its error would go.
        let _one = r.saving.lock().anyway();
        let account = self.account();
        let stale = run.stale();
        self.set(r, |s| {
            (s.running, s.progress) = (false, None);
            // Another league, or signed out meanwhile: this one's end isn't news.
            if stale {
                return;
            }
            s.waiting = waiting;
            if error.is_none() {
                s.last_read = Some(done_at);
            } else {
                s.account = account;
                if any {
                    s.last_read = Some(r.site.now());
                }
            }
            s.error = error;
        });
    }
}

/// A tab as it is saved. Its items stay text: there may be thousands, and
/// nothing here looks at them.
struct Tab {
    /// As the site lists it.
    info: Map<String, Value>,
    read_at: Value,
    /// A JSON list, in pieces.
    items: Vec<String>,
    /// A map tab's.
    sections: Option<Vec<Value>>,
}

struct Cache {
    account: String,
    tabs: Vec<Tab>,
    skipped: f64,
    listed: f64,
}

/// A saved stash.
#[derive(Deserialize)]
struct Kept<'a> {
    #[serde(borrow)]
    version: Option<&'a RawValue>,
    #[serde(borrow)]
    account: Option<&'a RawValue>,
    #[serde(borrow)]
    skipped: Option<&'a RawValue>,
    #[serde(borrow)]
    listed: Option<&'a RawValue>,
    #[serde(borrow)]
    tabs: Vec<KeptTab<'a>>,
}

#[derive(Deserialize)]
struct KeptTab<'a> {
    #[serde(borrow, default, deserialize_with = "there")]
    id: Option<&'a RawValue>,
    #[serde(borrow, default, deserialize_with = "there")]
    index: Option<&'a RawValue>,
    #[serde(borrow, default, deserialize_with = "there")]
    name: Option<&'a RawValue>,
    #[serde(borrow, default, deserialize_with = "there", rename = "type")]
    kind: Option<&'a RawValue>,
    #[serde(borrow, default, deserialize_with = "there")]
    colour: Option<&'a RawValue>,
    #[serde(borrow, default, deserialize_with = "there")]
    hidden: Option<&'a RawValue>,
    #[serde(borrow, rename = "readAt")]
    read_at: Option<&'a RawValue>,
    #[serde(borrow)]
    items: Option<&'a RawValue>,
    #[serde(borrow)]
    sections: Option<&'a RawValue>,
}

fn value(r: &RawValue) -> Value {
    parse(r.get().as_bytes()).unwrap_or_default()
}

impl KeptTab<'_> {
    fn info(&self) -> Value {
        let parts = [("id", self.id), ("index", self.index), ("name", self.name), ("type", self.kind), ("colour", self.colour), ("hidden", self.hidden)];
        Value::Object(parts.into_iter().filter_map(|(k, v)| Some((k.to_string(), value(v?)))).collect())
    }
}

struct Run<'a> {
    stash: &'a Stash,
    r: &'a Reader,
    league: &'a str,
    sign_outs: u64,
    /// What gets saved, once the first call came back.
    cache: Option<Cache>,
    listed_at: f64,
    waiting: usize,
}

impl Run<'_> {
    fn stale(&self) -> bool {
        let st = self.stash.state.lock().anyway();
        st.league.as_deref() != Some(self.league) || st.sign_outs != self.sign_outs
    }

    fn tabs(&mut self) -> &mut Vec<Tab> {
        &mut self.cache.as_mut().expect("the tabs are listed").tabs
    }

    fn any_read(&self) -> bool {
        self.cache.iter().flat_map(|c| &c.tabs).any(|t| t.read_at.as_f64().is_some_and(|at| at >= self.listed_at))
    }

    fn save(&self) -> Result<(), String> {
        let Some(cache) = self.cache.as_ref().filter(|_| self.r.site.live()) else { return Ok(()) };
        let _one = self.stash.writing.wait();
        write_by(&self.stash.file(self.league), |f| {
            write!(f, "{{\"version\":1,\"league\":{},\"account\":{},\"listedAt\":{},\"tabs\":[", text(&self.league), text(&cache.account), text(&jn(self.listed_at)))?;
            for (i, t) in cache.tabs.iter().enumerate() {
                // Behind what the site says of it.
                let info = text(&t.info);
                write!(f, "{}{},\"readAt\":{},\"items\":", if i > 0 { "," } else { "" }, &info[..info.len() - 1], text(&t.read_at))?;
                t.items.iter().try_for_each(|p| f.write_all(p.as_bytes()))?;
                if let Some(sections) = &t.sections {
                    write!(f, ",\"sections\":{}", text(sections))?;
                }
                f.write_all(b"}")?;
            }
            write!(f, "],\"skipped\":{},\"listed\":{}}}", text(&jn(cache.skipped)), text(&jn(cache.listed)))
        })
    }

    fn read(&mut self, quiet: bool) -> Result<(), End> {
        let (stash, r, league) = (self.stash, self.r, self.league);
        let choice = r.tabs.read(league)["choice"].take();
        if choice.is_null() {
            // No call at all.
            return Err(stop("pick-tabs", "Choose which tabs to read first."));
        }
        let account = stash.who(r, self.sign_outs)?;
        // Tabs this read doesn't get to keep what the file has, so one that
        // can't be read right now stops it.
        let file = stash.file(league);
        let cant = |_| "Couldn't read your saved stash. Try again in a moment.".to_string();
        let old = String::from_utf8(read_file(&file).map_err(cant)?.unwrap_or_default()).unwrap_or_default();
        let careful;
        let kept = match serde_json::from_str::<Kept>(&old) {
            Ok(k) => Some(k),
            // Missing, damaged, or odd: with all care.
            Err(_) => {
                careful = read_strict(&file).map_err(cant)?.map(|v| text(&v)).unwrap_or_default();
                serde_json::from_str(&careful).ok()
            }
        };
        let kept = kept.filter(|o| num(o.version) == Some(1.) && string(o.account).is_some_and(|a| a == *account));
        self.listed_at = r.site.now();

        let (list, items) = stash.tab(r, league, &account, 0., true)?;
        let told = list.is_some();
        let (had_skipped, had_listed) = kept.as_ref().map_or((None, None), |k| (num(k.skipped), num(k.listed)));
        let before = kept.map(|k| k.tabs).unwrap_or_default();
        // No list in the reply: the one we had.
        let all = list.unwrap_or_else(|| before.iter().map(KeptTab::info).collect());
        let count = all.len();
        let listed_tabs: Vec<Value> = all.into_iter().filter(|t| !is_remove_only(t)).collect();
        let skipped = (count - listed_tabs.len()) as f64 + if told { 0. } else { had_skipped.unwrap_or(0.) };
        let listed = had_listed.filter(|_| !told).unwrap_or(listed_tabs.len() as f64);
        let tab = |t: &Value| {
            let was = before.iter().rev().find(|b| string(b.id).is_some_and(|id| id == s(&t["id"])));
            let list = |r: Option<&'_ RawValue>| r.filter(|r| r.get().starts_with('[')).map(|r| r.get().to_string());
            Tab {
                info: t.as_object().cloned().unwrap_or_default(),
                read_at: was.and_then(|w| w.read_at).map(value).unwrap_or_default(),
                items: vec![was.and_then(|w| list(w.items)).unwrap_or_else(|| "[]".into())],
                sections: was.and_then(|w| list(w.sections)).and_then(|l| parse(l.as_bytes()).ok()?.as_array().cloned()),
            }
        };
        let tabs: Vec<Tab> = chosen(&choice, &listed_tabs).into_iter().map(tab).collect();
        let chosen = tabs.len();
        self.cache = Some(Cache { account: account.clone(), tabs, skipped, listed });
        if !self.stale() {
            stash.set(r, |s| (s.skipped, s.listed, s.chosen) = (skipped, listed, chosen));
        }
        // The first call also brings tab 0's items, but never a map tab's.
        let is_map = |t: &Tab| t.info.get("type").map_or("", s) == "MapStash";
        let zero = self.tabs().iter().position(|t| t.info.get("index").and_then(Value::as_f64) == Some(0.) && !is_map(t));
        if let Some(i) = zero {
            let t = &mut self.tabs()[i];
            (t.items, t.read_at) = (items, jn(r.site.now()));
        }

        let mut todo: Vec<usize> = (0..chosen).filter(|i| Some(*i) != zero).collect();
        if quiet {
            let tabs = self.tabs();
            todo.sort_by(|a, b| tabs[*a].read_at.as_f64().unwrap_or(0.).total_cmp(&tabs[*b].read_at.as_f64().unwrap_or(0.)));
            self.waiting = todo.len().saturating_sub(AUTO_TABS - 1);
            todo.truncate(AUTO_TABS - 1);
        }
        let total = todo.len() + 1;
        stash.set(r, |s| s.progress = Some((1, total)));
        let mut refused = vec![];
        let mut end = Ok(());
        for (n, &i) in todo.iter().enumerate() {
            let map = is_map(&self.tabs()[i]);
            if let Err(e) = if map { self.map_tab(i, &mut refused) } else { self.plain_tab(i, &account) } {
                self.waiting += todo.len() - n;
                end = Err(e);
                break;
            }
            if !self.stale() {
                stash.set(r, |s| s.progress = Some((n + 2, total)));
            }
        }
        // Never read and refused: left out, as if not chosen, so that a later
        // read doesn't book its maps as a gain.
        let mut at = 0;
        self.tabs().retain(|_| {
            at += 1;
            !refused.contains(&(at - 1))
        });
        end
    }

    fn plain_tab(&mut self, i: usize, account: &str) -> Result<(), End> {
        let (stash, r, league) = (self.stash, self.r, self.league);
        let index = self.tabs()[i].info.get("index").and_then(Value::as_f64).unwrap_or(0.);
        let (_, items) = stash.tab(r, league, account, index, false)?;
        let t = &mut self.tabs()[i];
        (t.items, t.read_at) = (items, jn(r.site.now()));
        Ok(())
    }

    /// Has a limit of its own: one that is slowed down or refused doesn't stop
    /// the other tabs. Signed out or turned off does.
    fn map_tab(&mut self, i: usize, refused: &mut Vec<usize>) -> Result<(), End> {
        let (stash, r, league) = (self.stash, self.r, self.league);
        let tab = &mut self.cache.as_mut().expect("the tabs are listed").tabs[i];
        let end = stash.read_map(r, league, tab);
        let read_before = tab.read_at.is_number();
        let slowed = matches!(&end, Err(End::Stop(f)) if f.kind == "rate-limited");
        let over = !r.site.live() || matches!(&end, Err(End::Stop(f)) if f.kind == "signed-out");
        if end.is_ok() || !slowed && !over && read_before {
            tab.read_at = jn(r.site.now());
        }
        match end {
            Err(e) if over => return Err(e),
            Err(_) if slowed => self.waiting += 1,
            Err(_) if !read_before => refused.push(i),
            _ => {}
        }
        Ok(())
    }
}

/// The saved account, one for both games.
pub fn saved_account(file: &std::path::Path) -> Option<String> {
    let v = parse(&std::fs::read(file).ok()?).ok()?;
    v["account"].as_str().filter(|a| !a.is_empty()).map(str::to_string)
}
