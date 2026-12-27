//! Looking for updates, fetching them beside the version in use, and going
//! back. Answers the same calls as today's app (`update-check`, `rollback-*`)
//! and says the same `updater-state`, so its settings page works unchanged.
//!
//! Installing is not a step the app waits for: a fetched version is marked
//! ready, and the next start uses it. All this decides is when to start again.
use crate::fetch::{Remote, Web, read};
use crate::identity::Identity;
use crate::layout::{FRESH, Note, Ready, Root, State};
use crate::pack::{Fail, LIST, LIST_MOST, Manifest, Watch, given_to, stage};
use crate::rules::{self, Closed, Playing, Verdict};
use crate::{Version, now_ms};
use serde_json::{Value, json};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

const EVERY: Duration = Duration::from_secs(6 * 3600);

/// What the app does for the updater. Called on its thread, never on the one that draws.
pub trait App: Send + Sync {
    /// To every page: "updater-state" as `MAIN->CLIENT::updater-state`, "rollback-state" as a `woke-event` topic.
    fn tell(&self, what: &'static str, state: Value);
    /// A Windows notification.
    fn notify(&self, _title: &str, _body: &str) {}
    fn log(&self, line: &str);
    /// `%APPDATA%`, where the app before this one keeps its files. None: there is none to go back to.
    fn app_data(&self) -> Option<std::path::PathBuf> { None }
    /// None: Windows couldn't say.
    fn game_runs(&self) -> Option<bool>;
    /// The overlay has the mouse or the keyboard, or an app window is in front.
    fn in_use(&self) -> bool;
    /// Since a hotkey, the dock or a window was last used; None: not in this run.
    fn unused_for(&self) -> Option<Duration>;
    /// Save and quit; the starter opens the app again.
    fn restart(&self);
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Phase { Idle, Downloading, Ready, Installing, Failed }
impl Phase { fn id(self) -> &'static str { match self { Phase::Idle => "idle", Phase::Downloading => "downloading", Phase::Ready => "ready", Phase::Installing => "installing", Phase::Failed => "failed" } } }

struct Now {
    auto: bool,
    while_playing: bool,
    info: Value,
    /// Fetched, and the next start uses it.
    downloaded: Option<Version>,
    /// Found, but not fetched: automatic updates are off.
    found: Option<Version>,
    fetching: bool,
    checking: bool,
    checked: Option<Instant>,
    /// Fetched because the switch was just turned on: that mustn't restart the app a minute later.
    waits_for_start: Option<Version>,
    /// See `State::lost`.
    lost: Option<Version>,
    phase: Phase,
    target: Option<Version>,
    /// Going back leads to the app before this one, not to an earlier version of this one.
    leaves: bool,
    progress: Option<f64>,
    error: Option<String>,
    told: Instant,
    restarting: bool,
    game_seen: Instant,
    verdict: Option<Verdict>,
    stop: Arc<AtomicBool>,
}
enum Job { Check, Fetch(Version), Go(Version), Back, Try, End }

pub struct Updater {
    root: Root,
    app: Arc<dyn App>,
    web: Arc<dyn Web>,
    who: Identity,
    current: Version,
    started: Instant,
    /// Opened again after a crash: the player may be in the middle of a map.
    reopened: bool,
    now: Mutex<Now>,
    turn: Condvar,
    jobs: Mutex<Sender<Job>>,
    /// The first wait after a broken download.
    pub(crate) wait: Duration,
    /// `FRESH`. Before the app restarts for an update, an answer older than this is
    /// asked for again: the release may have been stopped since.
    fresh: Duration,
}

/// The note over the game, from the state the pages get: the version that waits,
/// and when it goes in, in today's words. None: nothing waits, or going back comes first.
pub fn waiting(state: &Value) -> Option<(String, &'static str)> {
    if state["state"] != "update-downloaded" || state["blocked"] == true { return None }
    let when = if state["whenIdle"] == true { "when you leave the overlay alone a few minutes" } else if state["whenClosed"] == true { "when Path of Exile is closed" } else { "when you quit" };
    Some((state["version"].as_str()?.into(), when))
}

/// An update being downloaded, from the same state: its version, and how much of it is here (0 to 1), once that is known.
pub fn fetching(state: &Value) -> Option<(String, Option<f64>)> {
    if state["state"] != "update-available" || !state["noDownloadReason"].is_null() { return None }
    Some((state["version"].as_str()?.into(), state["progress"].as_f64()))
}

/// The line over a price check, from the same state: the version there is, and what becomes of it.
pub fn there_is(state: &Value) -> Option<(String, &'static str)> {
    let then = match (state["state"].as_str()?, state["noDownloadReason"].as_str()) {
        ("update-downloaded", _) if state["blocked"] == true => return None,
        ("update-downloaded", _) if state["whenIdle"] == true => "Installs when you leave the overlay alone a few minutes, or when you quit",
        ("update-downloaded", _) if state["whenClosed"] == true => "Installs when Path of Exile is closed, or when you quit",
        ("update-downloaded", _) => "Installs when you quit",
        ("update-available", Some("not-supported")) => "You can download it from GitHub",
        ("update-available", Some(_)) => "You have disabled automatic updates download",
        _ => return None,
    };
    Some((format!("Update available: {}", state["version"].as_str()?), then))
}

/// Before a start, by the starter: a version that is ready was fetched a while ago, and may have been
/// stopped since. So the feed is asked once more, for `most` at the longest. True: it can't be asked,
/// and what is ready waits. One that isn't offered to this player any more is dropped, also for a
/// newer one: the app fetches that.
pub fn waits(root: &Root, who: &Identity, web: Result<Arc<dyn Web>, String>, most: Duration) -> bool {
    let s = root.state();
    let Some(v) = s.ready.filter(|r| !r.back).map(|r| r.version) else { return false };
    if s.may_go(v, now_ms(), FRESH) { return false }
    let (tell, told) = channel();
    if let Ok(web) = web {
        let from = who.latest.clone();
        std::thread::spawn(move || { let _ = tell.send(offered(&*web, &from)); });
    }
    match told.recv_timeout(most) {
        Ok(Ok((m, share))) => {
            let given = m.version == v && root.is_given(share);
            let _ = root.change(|s| if given { s.was_told(v, now_ms()) } else { (s.ready, s.unasked) = (None, None) });
            false
        }
        _ => root.change(|s| { s.was_not_told(now_ms()); !s.may_go(v, now_ms(), FRESH) }).unwrap_or(true),
    }
}
fn offered(web: &dyn Web, from: &str) -> Result<(Manifest, f64), String> { read(web, from, LIST_MOST).and_then(|t| Ok((Manifest::read(&t)?, given_to(&t)?))) }

impl Updater {
    /// `auto`, `while_playing`: the player's two switches (`AppPrefs`). Starts nothing by itself: see `begin`.
    pub fn new(root: Root, who: Identity, current: Version, web: Arc<dyn Web>, app: Arc<dyn App>, auto: bool, while_playing: bool) -> Arc<Updater> { Self::with_wait(root, who, current, web, app, auto, while_playing, Duration::from_secs(1)) }
    #[allow(clippy::too_many_arguments)]
    #[doc(hidden)]
    pub fn with_wait(root: Root, who: Identity, current: Version, web: Arc<dyn Web>, app: Arc<dyn App>, auto: bool, while_playing: bool, wait: Duration) -> Arc<Updater> {
        let (send, jobs) = channel();
        // Every start takes the version that is ready. One still there couldn't be taken (nothing
        // can be written): restarting for it would do so forever. Not one that only waits for the feed.
        let s = root.state();
        let stuck = s.ready.filter(|r| !r.back && s.unasked.is_none()).map(|r| r.version);
        let now = Now {
            auto, while_playing, info: json!({ "state": "initial" }), downloaded: None, found: None, fetching: false, checking: false, checked: None, waits_for_start: None, lost: stuck, phase: Phase::Idle, target: None, leaves: false,
            progress: None, error: None, told: Instant::now(), restarting: false, game_seen: Instant::now(), verdict: None, stop: Arc::default(),
        };
        let this = Arc::new(Updater { root, app, web, who, current, started: Instant::now(), reopened: crate::guard::join().is_some_and(|h| h.reopened), now: Mutex::new(now), turn: Condvar::new(), jobs: Mutex::new(send), wait, fresh: wait * 600 });
        let weak = Arc::downgrade(&this);
        let work = std::thread::Builder::new().name("woke-update".into()).spawn(move || {
            let mut due = Instant::now() + EVERY;
            loop {
                let job = match jobs.recv_timeout(rules::RECHECK.min(due.saturating_duration_since(Instant::now()))) { Ok(j) => j, Err(RecvTimeoutError::Timeout) => Job::Try, Err(_) => return };
                let Some(this) = weak.upgrade() else { return };
                match job {
                    Job::Check => this.check(),
                    Job::Fetch(v) => this.fetch_known(v),
                    Job::Go(v) => this.go(v),
                    Job::Back => this.go_back(),
                    Job::Try => {}
                    Job::End => return,
                }
                if Instant::now() >= due { this.check(); due = Instant::now() + EVERY; }
                this.try_install();
            }
        });
        if let Err(e) = work { this.app.log(&format!("error [Updater] Couldn't start: {e}")) }
        this
    }
    fn now(&self) -> MutexGuard<'_, Now> { self.now.lock().unwrap_or_else(|e| e.into_inner()) }
    fn send(&self, j: Job) { let _ = self.jobs.lock().unwrap_or_else(|e| e.into_inner()).send(j); }
    fn log(&self, line: impl AsRef<str>) { self.app.log(line.as_ref()) }

    /// Once the app is up: says what changed since the last run, and looks for an update.
    pub fn begin(&self) {
        match self.root.change(|s| s.note.take()) {
            Ok(Some(Note::Updated { version })) if version == self.current => self.app.notify(&format!("Updated to {version}"), "Release notes are in Settings › About."),
            Ok(Some(Note::WentBack { from, to })) => {
                self.log(format!("error [Updater] {from} didn't start {} times: back on {to}. {from} is skipped.", crate::layout::TRIES));
                self.app.notify(&format!("Back on {to}"), &format!("{from} didn't start on this PC. The next version will be tried when it's out."));
            }
            Ok(_) => {}
            Err(e) => self.log(format!("warn [Updater] {e}")),
        }
        let s = self.root.state();
        if let (Some(r), Some(_)) = (s.ready, s.unasked) { self.log(format!("info [Updater] {} waits: it couldn't be asked whether it is still offered.", r.version)) }
        self.send(Job::Check);
    }
    /// The app is closing: a download stops, and goes on at the next start.
    pub fn end(&self) {
        self.now().stop.store(true, Relaxed);
        self.send(Job::End);
    }

    // ---------- What the pages see ----------

    pub fn state(&self) -> Value { self.now().info.clone() }
    fn set(&self, info: Value) {
        self.now().info = info.clone();
        self.app.tell("updater-state", info);
    }
    fn downloaded_info(&self, n: &Now, v: Version) -> Value {
        let own = n.auto && n.lost != Some(v) && n.waits_for_start.is_none_or(|w| w != v || n.while_playing);
        json!({ "state": "update-downloaded", "version": v, "whenClosed": own, "whenIdle": own && n.while_playing, "blocked": self.goes_back(n) })
    }
    fn goes_back(&self, n: &Now) -> bool { matches!(n.phase, Phase::Downloading | Phase::Ready | Phase::Installing) }
    /// The version going back leads to: the one on the disk, or the release before this one.
    fn before(&self) -> Option<Version> {
        let s = self.root.state();
        s.previous.filter(|p| *p < self.current && Some(*p) != s.skip && self.root.is_usable(*p)).or_else(|| Manifest::at(&self.root.version(self.current)).ok()?.before.filter(|b| *b < self.current && Some(*b) != s.skip))
    }
    /// The app this one took the place of.
    fn today(&self) -> Option<Version> { crate::before::offered(&self.root, &self.who, self.app.app_data().as_deref()) }
    pub fn rollback_state(&self) -> Value {
        let (before, skip, today) = (self.before(), self.root.state().skip, self.today());
        let n = self.now();
        let skip = if n.phase == Phase::Ready { skip.max(Some(self.current)) } else { skip };
        // Looked up here, as the app before may be put away or fetched at any time.
        json!({ "offered": true, "current": self.current, "previous": before, "today": today, "leaves": n.leaves, "phase": n.phase.id(), "target": n.target, "progress": n.progress, "error": n.error, "skip": skip })
    }
    fn tell_back(&self) {
        let info = { let n = self.now(); n.downloaded.filter(|_| n.info["state"] == "update-downloaded").map(|v| self.downloaded_info(&n, v)) };
        if let Some(i) = info { self.set(i) }
        self.app.tell("rollback-state", self.rollback_state());
    }

    /// The pages' calls. None: not one of these. Waits for the check, so never on a thread that draws.
    pub fn answer(&self, op: &str, _args: &Value) -> Option<Result<Value, String>> {
        Some(Ok(match op {
            "update-check" => self.check_now(),
            "rollback-state" => self.rollback_state(),
            "rollback-start" => self.start_back(false),
            "rollback-today" => self.start_back(true),
            "rollback-cancel" => self.cancel_back(),
            "rollback-undo-skip" => self.undo_skip(),
            _ => return None,
        }))
    }
    /// `CLIENT->MAIN::user-action`. True: it was one of these.
    pub fn action(&self, action: &str) -> bool {
        match action {
            "check-for-update" => self.send(Job::Check),
            "update-and-restart" => {
                let go = { let n = self.now(); n.downloaded.filter(|_| !self.goes_back(&n)) };
                if let Some(v) = go { if self.root.state().may_go(v, now_ms(), self.fresh) { self.go_in(v) } else { self.send(Job::Go(v)) } }
            }
            _ => return false,
        }
        true
    }
    /// The player flipped "Install updates automatically".
    pub fn set_auto(&self, on: bool) {
        let mut n = self.now();
        if n.auto == on { return }
        n.auto = on;
        let found = n.found.filter(|_| on);
        if let Some(v) = found { n.waits_for_start = Some(v) }
        let info = n.downloaded.filter(|_| n.info["state"] == "update-downloaded").map(|v| self.downloaded_info(&n, v));
        drop(n);
        if let Some(i) = info { self.set(i) }
        if let Some(v) = found { self.send(Job::Fetch(v)) }
    }
    /// The player flipped "Restart to update while playing".
    pub fn set_while_playing(&self, on: bool) {
        let mut n = self.now();
        n.while_playing = on;
        let info = n.downloaded.filter(|_| n.info["state"] == "update-downloaded").map(|v| self.downloaded_info(&n, v));
        drop(n);
        if let Some(i) = info { self.set(i) }
        self.send(Job::Try);
    }
    /// The game's window came or went: the quick sign, beside asking for its process.
    pub fn game_seen(&self) { self.now().game_seen = Instant::now() }

    // ---------- Updates ----------

    fn check_now(&self) -> Value {
        let asked = Instant::now();
        self.send(Job::Check);
        let done = |n: &Now| n.checked.is_some_and(|c| c >= asked) || n.fetching;
        let n = self.turn.wait_timeout_while(self.now(), Duration::from_secs(20), |n| !done(n)).unwrap_or_else(|e| e.into_inner()).0;
        let cur = self.current;
        let error = |m: &str| json!({ "kind": "error", "current": cur, "message": m });
        match n.info["state"].as_str().unwrap_or("") {
            "update-available" if n.info["noDownloadReason"].is_null() => json!({ "kind": "downloading", "current": cur, "version": n.info["version"] }),
            "update-available" => json!({ "kind": "available", "current": cur, "version": n.info["version"], "url": self.page(n.info["version"].as_str().unwrap_or("")) }),
            "update-downloaded" if n.info["blocked"] == true => json!({ "kind": "downloaded", "current": cur, "version": n.info["version"], "whenClosed": false, "blocked": true }),
            "update-downloaded" => json!({ "kind": "downloaded", "current": cur, "version": n.info["version"], "whenClosed": n.info["whenClosed"] }),
            "update-not-available" => match n.info["skipped"].as_str() { Some(s) => json!({ "kind": "up-to-date", "current": cur, "skipped": s }), None => json!({ "kind": "up-to-date", "current": cur }) },
            "error" => error(n.info["why"].as_str().unwrap_or("The update check failed. Try again later.")),
            _ => error("No answer yet. Try again in a moment."),
        }
    }
    fn page(&self, v: &str) -> String { self.who.releases.replace("{version}", v).replace("/releases/download/", "/releases/tag/").trim_end_matches('/').into() }

    fn check(&self) {
        {
            let mut n = self.now();
            n.checking = true;
            if n.downloaded.is_none() { drop(n); self.set(json!({ "state": "checking-for-update" })) }
        }
        let found = offered(&*self.web, &self.who.latest);
        let given = match &found { Ok((m, share)) if m.version > self.current => self.root.is_given(*share), _ => true };
        let _ = self.root.change(|s| match &found {
            Ok((m, _)) if given && m.version > self.current => s.was_told(m.version, now_ms()),
            Ok(_) => s.unasked = None,
            Err(_) if s.ready.is_some_and(|r| !r.back) => s.was_not_told(now_ms()),
            Err(_) => {}
        });
        let found = found.map(|(m, _)| m);
        let skip = self.root.state().skip;
        let (mut info, mut fetch) = (None, None);
        {
            let mut n = self.now();
            n.checking = false;
            match &found {
                Err(e) => {
                    self.app.log(&format!("error [Updater] Update failed while checking for updates ({}): {e}", self.current));
                    // An update already here still goes in.
                    if n.downloaded.is_none() { info = Some(json!({ "state": "error", "checkedAt": now_ms(), "why": if e.starts_with("Couldn't connect") { "Couldn't reach GitHub. Check the connection and try again." } else { e } })) }
                }
                Ok(m) if m.version <= self.current || Some(m.version) <= skip || !given => {
                    n.found = None;
                    // A release that was pulled or stopped doesn't go in.
                    let pulled = n.downloaded.take();
                    let skipped = (m.version > self.current && Some(m.version) <= skip).then_some(m.version);
                    let mut i = json!({ "state": "update-not-available", "checkedAt": now_ms() });
                    if let Some(s) = skipped { i["skipped"] = json!(s) }
                    info = Some(i);
                    drop(n);
                    if let Some(v) = pulled {
                        self.log(format!("info [Updater] {v} no longer waits to install."));
                        let _ = self.root.change(|s| if s.ready.is_some_and(|r| !r.back) { s.ready = None });
                    }
                }
                Ok(m) if n.downloaded == Some(m.version) => {}
                Ok(m) => {
                    n.found = Some(m.version);
                    if n.auto { n.fetching = true; fetch = Some(m) }
                    info = Some(json!({ "state": "update-available", "version": m.version, "noDownloadReason": if n.auto { Value::Null } else { json!("disabled-by-flag") } }));
                }
            }
        }
        if let Some(i) = info { self.set(i) }
        self.now().checked = Some(Instant::now());
        self.turn.notify_all();
        if let Some(m) = fetch { self.fetch(m) }
    }
    fn fetch_known(&self, v: Version) {
        if self.now().downloaded == Some(v) { return }
        self.set(json!({ "state": "update-available", "version": v, "noDownloadReason": null }));
        match self.list_of(v) {
            Ok(m) => self.fetch(&m),
            Err(e) => self.failed(v, e),
        }
    }
    fn release(&self, v: Version, file: &str) -> String { format!("{}/{file}", self.who.releases.replace("{version}", &v.to_string()).trim_end_matches('/')) }
    fn list_of(&self, v: Version) -> Result<Manifest, String> {
        let m = Manifest::read(&read(&*self.web, &self.release(v, LIST), LIST_MOST)?)?;
        if m.version == v { Ok(m) } else { Err(format!("The release's list is for {}, not {v}", m.version)) }
    }
    fn failed(&self, v: Version, e: String) {
        self.log(format!("error [Updater] Update failed while downloading ({} -> {v}): {e}", self.current));
        self.now().fetching = false;
        self.set(json!({ "state": "error", "checkedAt": now_ms(), "why": e }));
        self.turn.notify_all();
    }
    /// Fetches what this version doesn't have, checks all of it, and puts it in place beside this one.
    /// `then` marks it in the state while nobody can tidy it away.
    fn bring(&self, m: &Manifest, stop: &Arc<AtomicBool>, told: &(dyn Fn(u64, u64) + Sync), then: impl FnOnce(&mut State)) -> Result<(), Fail> {
        let _held = self.root.hold_files().map_err(Fail::Disk)?.ok_or_else(|| Fail::Other("Another copy is installing an update".into()))?;
        if self.root.is_usable(m.version) && Manifest::at(&self.root.version(m.version)).is_ok_and(|h| h == *m && h.is_right(&self.root.version(m.version))) { return self.root.change(then).map_err(Fail::Disk) }
        let mut from = Remote::new(&*self.web, self.release(m.version, &m.pack.name), m.pack.size, Some(stop.clone()));
        from.wait = self.wait;
        let into = self.root.incoming(m.version);
        let done = stage(m, &into, &[self.root.version(self.current), self.root.version(m.version)], &mut from, &Watch { stop: Some(stop), told: Some(told) }).and_then(|_| self.root.settle(m).map_err(Fail::Disk));
        // Not on a full disk, and not over bytes that don't add up.
        if let Err(Fail::Disk(_) | Fail::Damaged(_)) = done { let _ = std::fs::remove_dir_all(&into); }
        done.and_then(|_| self.root.change(then).map_err(Fail::Disk))
    }
    fn fetch(&self, m: &Manifest) {
        let v = m.version;
        self.log(format!("info [Updater] Downloading {v}."));
        let stop = {
            let mut n = self.now();
            // Going back comes first; the next check finds this again.
            if self.goes_back(&n) { n.fetching = false; return }
            n.fetching = true;
            n.stop = Arc::default();
            n.stop.clone()
        };
        let told = |got: u64, all: u64| {
            let mut n = self.now();
            if fetching(&n.info).is_none() { return }
            // Whole percents: more would only draw the same again.
            let part = if all == 0 { 1. } else { (got as f64 / all as f64 * 100.).floor() / 100. };
            if n.info["progress"] == json!(part) { return }
            n.info["progress"] = json!(part);
            if part < 1. && n.told.elapsed() < Duration::from_millis(250) { return }
            n.told = Instant::now();
            let info = n.info.clone();
            drop(n);
            self.app.tell("updater-state", info);
        };
        let got = self.bring(m, &stop, &told, |s| {
            // Going back was asked for meanwhile: that comes first.
            if !s.leave && s.ready.is_none_or(|r| !r.back) && Some(v) > s.skip { s.ready = Some(Ready { version: v, back: false }) }
        });
        if got == Err(Fail::Stopped) {
            self.now().fetching = false;
            return self.set(json!({ "state": "initial" }));
        }
        if let Err(e) = got { return self.failed(v, e.to_string()) }
        let lost = self.root.state().lost;
        let info = {
            let mut n = self.now();
            n.lost = lost.or(n.lost);
            (n.fetching, n.found, n.downloaded) = (false, None, Some(v));
            self.downloaded_info(&n, v)
        };
        self.log(format!("info [Updater] {v} downloaded and checked."));
        self.set(info);
        self.turn.notify_all();
    }

    fn try_install(&self) {
        let (back, what, own) = {
            let n = self.now();
            if n.restarting { return }
            match (n.phase, n.downloaded) {
                (Phase::Ready, _) => (true, n.target, true),
                (Phase::Idle | Phase::Failed, Some(v)) => (false, Some(v), n.lost != Some(v) && (n.waits_for_start != Some(v) || n.while_playing)),
                _ => return,
            }
        };
        let (Some(what), true) = (what, own) else { return };
        let (auto, while_playing, seen) = { let n = self.now(); (n.auto, n.while_playing, n.game_seen) };
        if !back && !(self.reopened && !while_playing) && let Some(why) = rules::also_playing(Playing { game: self.app.game_runs(), auto, while_playing, in_use: self.app.in_use(), up: self.started.elapsed(), unused: self.app.unused_for() }) {
            if !self.may_go(what) { return }
            self.app.notify(&format!("Updating to {what}"), "The overlay closes and starts again.");
            return self.restart(&format!("Installing {what}: {why}"));
        }
        let game = self.app.game_runs();
        if game != Some(false) { self.now().game_seen = Instant::now() }
        let since = if game == Some(false) { seen.elapsed() } else { Duration::ZERO };
        let verdict = rules::when_closed(Closed { auto: auto || back, game, since, in_use: self.app.in_use() });
        let words = if back { format!("Going back to {what}") } else { format!("{what} downloaded") };
        if self.now().verdict.replace(verdict) != Some(verdict) { self.log(format!("info [Updater] {words}: {}.", verdict.words())) }
        if verdict == Verdict::Install && !back && !self.may_go(what) { return }
        // Once more, right before: the game may have started in the meantime.
        if verdict != Verdict::Install || self.app.game_runs() != Some(false) { return }
        self.restart(&if back { format!("Going back to {what}: Path of Exile is closed") } else { format!("Installing {what}: Path of Exile is closed") });
    }
    /// The feed gave it to this player just now. With an older answer it is asked again, and the next
    /// turn decides. When it can't be asked the update waits, `WAITS` at the longest.
    fn may_go(&self, v: Version) -> bool {
        if self.root.state().may_go(v, now_ms(), self.fresh) { return true }
        if self.now().checked.is_none_or(|c| c.elapsed() >= self.fresh) { self.check(); self.send(Job::Try) }
        false
    }
    /// The player wants it now, and the last answer is old.
    fn go(&self, v: Version) {
        self.check();
        let there = { let n = self.now(); n.downloaded == Some(v) && !self.goes_back(&n) };
        if there && self.root.state().may_go(v, now_ms(), self.fresh) { return self.go_in(v) }
        if there { self.app.notify(&format!("{v} waits"), "Couldn't check it's still offered. It installs once that works.") } else { self.app.notify(&format!("{v} isn't offered any more"), "The version you have stays.") }
    }
    fn go_in(&self, v: Version) { self.restart(&format!("Installing {v}: asked from the overlay")) }
    fn restart(&self, why: &str) {
        {
            let mut n = self.now();
            if std::mem::replace(&mut n.restarting, true) { return }
            if n.phase == Phase::Ready { n.phase = Phase::Installing }
        }
        self.log(format!("info [Updater] {why}."));
        self.app.restart();
    }

    // ---------- Going back ----------

    /// For the tray: "Go back to X" or "Stop going back to X", and the call it makes.
    pub fn tray(&self) -> Vec<(String, &'static str)> {
        let (phase, target) = { let n = self.now(); (n.phase, n.target) };
        match phase {
            Phase::Downloading | Phase::Ready => vec![(format!("Stop going back to {}", target.map_or(String::new(), |t| t.to_string())), "rollback-cancel")],
            Phase::Installing => vec![],
            _ => self.before().map(|v| (format!("Go back to {v}"), "rollback-start")).into_iter().chain(self.today().map(|v| (format!("Go back to {v}, the app before this one"), "rollback-today"))).collect(),
        }
    }
    /// `today`: to the app before this one.
    fn start_back(&self, today: bool) -> Value {
        let target = if today { self.today() } else { self.before() };
        {
            let mut n = self.now();
            if !self.goes_back(&n) {
                (n.phase, n.target, n.leaves, n.progress, n.error, n.verdict) = (Phase::Downloading, target, today, None, None, None);
                // An update on its way waits: this goes first.
                n.stop.store(true, Relaxed);
                n.stop = Arc::default();
                self.send(Job::Back);
            }
        }
        self.tell_back();
        self.rollback_state()
    }
    fn go_back(&self) {
        let (stop, target, leaves) = {
            let n = self.now();
            if n.phase != Phase::Downloading || n.stop.load(Relaxed) { return }
            (n.stop.clone(), n.target, n.leaves)
        };
        let told = |got: u64, all: u64| {
            let mut n = self.now();
            n.progress = Some(if all == 0 { 1. } else { got as f64 / all as f64 });
            if n.told.elapsed() < Duration::from_millis(500) { return }
            n.told = Instant::now();
            drop(n);
            self.app.tell("rollback-state", self.rollback_state());
        };
        let done = (|| {
            let v = target.ok_or_else(|| Fail::Other("no earlier release found".into()))?;
            if leaves {
                let local = self.root.0.parent().and_then(|p| p.parent()).ok_or_else(|| Fail::Other("The app isn't in its usual folder".into()))?;
                crate::before::prepare(&self.root, &self.who, local, &*self.web, &stop, &told)?;
                if stop.load(Relaxed) { return Err(Fail::Stopped) }
                self.root.change(|s| (s.leave, s.ready) = (true, None)).map_err(Fail::Disk)?;
                return Ok(v);
            }
            let dir = self.root.version(v);
            // Its bytes too: files are shared, so damage in this version may be in that one.
            if !Manifest::at(&dir).is_ok_and(|m| m.is_right(&dir)) {
                self.log(format!("info [Rollback] Going back to {v}: downloading."));
                // With no connection its own list does: what is missing may be in this version.
                let m = self.list_of(v).or_else(|e| Manifest::at(&dir).map_err(|_| Fail::Other(e)))?;
                self.bring(&m, &stop, &told, |s| s.ready = Some(Ready { version: v, back: true }))?;
            }
            if stop.load(Relaxed) { return Err(Fail::Stopped) }
            self.root.change(|s| s.ready = Some(Ready { version: v, back: true })).map_err(Fail::Disk)?;
            Ok(v)
        })();
        let mut undo = false;
        {
            let mut n = self.now();
            match &done {
                // Stopped meanwhile, and maybe asked for again: that is another turn's.
                _ if stop.load(Relaxed) => undo = true,
                Ok(_) => (n.phase, n.progress) = (Phase::Ready, Some(1.)),
                Err(e) => (n.phase, n.progress, n.error) = (Phase::Failed, None, Some(e.to_string())),
            }
        }
        if undo { self.drop_back() }
        match &done {
            Ok(v) if !undo && leaves => self.log(format!("info [Rollback] {v}, the app before this one, is here. It takes this one's place once Path of Exile is closed.")),
            Ok(v) if !undo => self.log(format!("info [Rollback] {v} is here and checked. {} is skipped from then on.", self.current)),
            Err(e) if *e != Fail::Stopped => {
                self.log(format!("error [Rollback] Couldn't go back: {e}"));
                self.app.notify(&format!("Couldn't go back to {}", target.map_or("the previous version".into(), |t| t.to_string())), &e.to_string());
            }
            _ => {}
        }
        self.tell_back();
    }
    /// The next start stays on this version, or takes the update that was waiting.
    fn drop_back(&self) {
        let update = self.now().downloaded;
        if let Err(e) = self.root.change(|s| if s.leave || s.ready.is_some_and(|r| r.back) { s.leave = false; s.ready = update.map(|version| Ready { version, back: false }) }) { self.log(format!("error [Rollback] {e}")) }
    }
    fn cancel_back(&self) -> Value {
        let was = {
            let mut n = self.now();
            let was = n.phase;
            if matches!(was, Phase::Downloading | Phase::Ready | Phase::Failed) {
                n.stop.store(true, Relaxed);
                (n.phase, n.target, n.leaves, n.progress, n.error, n.verdict) = (Phase::Idle, None, false, None, None, None);
            }
            was
        };
        if was == Phase::Ready { self.drop_back() }
        // An update found or stopped meanwhile was left alone: on with it.
        if self.now().downloaded.is_none() { self.send(Job::Check) }
        if matches!(was, Phase::Downloading | Phase::Ready) { self.log("info [Rollback] Not going back.") }
        self.tell_back();
        self.rollback_state()
    }
    fn undo_skip(&self) -> Value {
        // Not while going back: the version left would come straight back.
        if !self.goes_back(&self.now()) {
            if let Err(e) = self.root.change(|s| s.skip = None) { self.log(format!("error [Rollback] {e}")) }
            self.send(Job::Check);
        }
        self.tell_back();
        self.rollback_state()
    }
}
