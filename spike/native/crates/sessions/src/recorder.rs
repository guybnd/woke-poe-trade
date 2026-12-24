//! The one recorder: play sessions, maps and deaths from one read of the log,
//! with no window open. Ported from session-story/record.ts and store.ts,
//! death-recap/record.ts and store.ts and shared/doc-store.ts, which were three
//! readers in a page.
//!
//! It lives on one thread, which may wait for the disk: whoever holds it calls
//! in, takes [`Recorder::state`] for the windows, and calls [`Recorder::wake`]
//! at the time [`Recorder::next`] says. It starts no thread and reads no clock.
use crate::deaths::{self, Check, Deaths, Entry, Event, Mod};
use crate::maps::{self, Character, MapLog, MapRun};
use crate::night::{self, Came, Draft, GAP, Night};
use crate::saved::rows;
use crate::spend::{self, Gain};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use std::sync::Arc;
use woke_play::areas::Rules;
use woke_play::clock::{day_key, line_time};
use woke_play::line;

/// Asks for one of today's file ops ("doc-get-strict", "death-recap-read").
pub type Ask = Box<dyn Fn(&str, &Value) -> Result<Value, String> + Send>;

/// A file that couldn't be read or written is tried again after this.
const RETRY: i64 = 60_000;
const RETRY_DEATHS: i64 = 30_000;
/// Deaths and checks close together are one write.
const DEATHS_WAIT: i64 = 1000;
/// Until the saved ones are read nothing is counted, as the log's tail would
/// make a second copy of them. Not for ever: then what comes goes on top later.
const START_TRIES: usize = 20;
const START_RETRY: i64 = 3000;

/// A saved list. Each change goes on top of what the file holds at that moment;
/// while it can't be read or written, changes wait, and show all the same.
struct List<T> { collection: String, key: String, keep: fn(Vec<T>, T) -> Vec<T>, shown: Arc<Vec<T>>, waiting: Vec<T>, error: String, retry: Option<i64> }
impl<T: Clone + PartialEq + Serialize + DeserializeOwned> List<T> {
    fn new(collection: &str, key: impl Into<String>, keep: fn(Vec<T>, T) -> Vec<T>) -> List<T> { List { collection: collection.into(), key: key.into(), keep, shown: Arc::default(), waiting: vec![], error: String::new(), retry: None } }
    /// Reads it, and writes what waits. False: not now.
    fn sync(&mut self, ask: &Ask, now: i64) -> bool {
        self.retry = None;
        let done = self.try_sync(ask);
        if !done { self.retry = Some(now + RETRY) }
        done
    }
    fn try_sync(&mut self, ask: &Ask) -> bool {
        let file: Vec<T> = match ask("doc-get-strict", &json!({ "collection": self.collection, "key": self.key })) {
            Ok(v) => rows(v),
            Err(e) => { self.error = e; return false }
        };
        self.error.clear();
        let next = self.waiting.iter().cloned().fold(file.clone(), self.keep);
        let same = next == file;
        self.shown = Arc::new(next);
        if !same && ask("doc-put", &json!({ "collection": self.collection, "key": self.key, "value": *self.shown })).is_err() { return false }
        self.waiting.clear();
        true
    }
    fn add(&mut self, one: T, ask: &Ask, now: i64) -> bool {
        self.shown = Arc::new((self.keep)(self.shown.to_vec(), one.clone()));
        self.waiting.push(one);
        self.sync(ask, now)
    }
    fn due(&mut self, ask: &Ask, now: i64) -> bool { self.retry.is_some_and(|r| r <= now) && self.sync(ask, now) }
}
fn keep_recent(list: Vec<MapRun>, run: MapRun) -> Vec<MapRun> {
    let mut l = maps::keep(list, run);
    l.truncate(maps::RECENT);
    l
}

/// What a session's money comes from.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Economy { pub league: Option<String>, /** Chaos for a divine. */ pub divine: Option<f64> }

/// For the windows: cheap to clone.
#[derive(Clone, Default)]
pub struct State {
    pub live: Option<Arc<Night>>,
    /// Finished, newest first.
    pub nights: Arc<Vec<Night>>,
    /// The last maps, without vaults, newest first.
    pub maps: Arc<Vec<MapRun>>,
    /// The newest one saved, vaults too, and how many were: an open Map history adds it.
    pub saved: (usize, Option<Arc<MapRun>>),
    pub deaths: Arc<Deaths>,
    /// Why the files can't be read; empty when they can.
    pub nights_error: String,
    pub maps_error: String,
    pub deaths_error: String,
}

pub struct Recorder {
    rules: Rules,
    ask: Ask,
    economy: Economy,
    /// "", or "-poe2".
    game: &'static str,
    nights: List<Night>,
    recent: List<MapRun>,
    /// Days with maps that aren't in their file yet.
    days: Vec<List<MapRun>>,
    saved: (usize, Option<Arc<MapRun>>),
    tracker: night::Tracker,
    map_log: MapLog,
    live: Option<Arc<Night>>,
    /// What it was made from.
    live_sig: Option<String>,
    draft_sig: String,
    /// The saved draft has been read: a write first would wipe it.
    draft_read: bool,
    quiet: Option<i64>,
    /// Not begun: when to try, and how often it was. Then what the log said meanwhile.
    begin: Option<(i64, usize)>,
    held: Vec<(Vec<String>, Option<i64>)>,
    deaths: Arc<Deaths>,
    death_log: deaths::Tracker,
    deaths_loaded: bool,
    deaths_error: String,
    /// To read them or to write them.
    deaths_at: Option<i64>,
    deaths_dirty: bool,
    entered: Option<Entry>,
}

impl Recorder {
    pub fn new(rules: Rules, ask: Ask, now: i64) -> Recorder {
        let game = if rules.in_poe2() { "-poe2" } else { "" };
        let story = format!("session-story{game}");
        Recorder {
            nights: List::new(&story, "nights", night::keep), recent: List::new(&story, "recent-maps", keep_recent), days: vec![], saved: (0, None),
            rules, ask, economy: Economy::default(), game, tracker: night::Tracker::default(), map_log: MapLog::default(), live: None, live_sig: None, draft_sig: String::new(),
            draft_read: false, quiet: None, begin: Some((now, 0)), held: vec![], deaths: Arc::default(), death_log: deaths::Tracker::default(), deaths_loaded: false, deaths_error: String::new(),
            deaths_at: Some(now), deaths_dirty: false, entered: None,
        }
    }
    pub fn rules(&self) -> &Rules { &self.rules }
    /// The areas that aren't counted as maps, from Sessions' settings. Tonight's follow at once.
    pub fn skip(&mut self, list: Option<&[String]>) {
        self.rules.skip(list);
        self.live_sig = None;
        self.show();
    }
    pub fn economy(&mut self, e: Economy) { self.economy = e }

    /// When [`Recorder::wake`] has something to do.
    pub fn next(&self) -> Option<i64> {
        let days = self.days.iter().filter_map(|d| d.retry);
        days.chain([self.begin.map(|b| b.0), self.quiet, self.nights.retry, self.recent.retry, self.deaths_at].into_iter().flatten()).min()
    }
    pub fn wake(&mut self, now: i64) {
        if self.begin.is_some_and(|b| b.0 <= now) { self.begin(now) }
        if self.quiet.is_some_and(|q| q <= now) {
            self.quiet = None;
            self.tick(now);
        }
        self.nights.due(&self.ask, now);
        self.recent.due(&self.ask, now);
        self.save_days(now, false);
        if self.deaths_at.is_some_and(|d| d <= now) { self.sync_deaths(now) }
    }
    /// "Try again" on a window's error.
    pub fn retry(&mut self, now: i64) {
        self.nights.sync(&self.ask, now);
        self.recent.sync(&self.ask, now);
        self.save_days(now, true);
        if !self.deaths_error.is_empty() { self.sync_deaths(now) }
    }

    /// Saved sessions first, so that the log's tail only adds what came after.
    fn begin(&mut self, now: i64) {
        let (_, tries) = self.begin.unwrap_or_default();
        let read = self.nights.sync(&self.ask, now) & self.recent.sync(&self.ask, now) & self.read_draft();
        if !read && tries + 1 < START_TRIES { self.begin = Some((now + START_RETRY, tries + 1)); return }
        self.begin = None;
        // Who ran the last saved map, until the log names one.
        if let Some(m) = self.recent.shown.first() && let (Some(name), Some(class), Some(level)) = (&m.char, &m.class_name, m.char_level) && !name.is_empty() && !class.is_empty() {
            self.map_log.char = Some(Character { name: name.clone(), class: Some(class.clone()), level: Some(level + m.levels_gained) });
        }
        for (lines, live) in std::mem::take(&mut self.held) { match live { Some(at) => self.lines(&lines, at), None => self.tail(&lines, now) } }
    }
    fn read_draft(&mut self) -> bool {
        if self.draft_read { return true }
        let Ok(v) = (self.ask)("doc-get-strict", &json!({ "collection": self.nights.collection, "key": "tonight" })) else { return false };
        self.draft_read = true;
        // One finished already isn't gone on with.
        let saved = serde_json::from_value::<Draft>(v).ok().filter(|d| !self.nights.shown.iter().any(|n| n.started_at == d.started_at || n.ended_at >= d.last_at));
        if self.tracker.draft().is_none() { self.tracker.resume(saved) }
        true
    }

    /// The end of a log that was just opened, up to now. Lines read before are passed over.
    pub fn tail(&mut self, lines: &[String], now: i64) {
        // Deaths need no saved ones: each is known by its own time.
        if self.begin.is_some() { self.held.push((lines.to_vec(), None)); return }
        let last = self.nights.shown.first().map_or(0, |n| n.ended_at).max(self.tracker.draft().map_or(0, |d| d.last_at));
        // The last one left, not the first listed: one gone back into is listed by
        // its first visit. That second too, as the next one's line can be in it.
        let maps_end = self.recent.shown.iter().map(|m| m.left_at).fold(0, i64::max);
        let maps_read = self.map_log.last_at();
        for text in lines {
            let time = line_time(text);
            let said = line::read(text, self.rules.in_poe2());
            self.death_line(text, time.unwrap_or(now), said.as_ref(), false, now);
            let Some(at) = time else { continue };
            if at > last { self.night_line(text, at, said.as_ref(), now) }
            if at >= maps_end && at > maps_read { self.map_line(text, at, said.as_ref(), now) }
        }
        // One that went quiet while the app was closed ends now.
        self.tick(now);
        self.arm(now);
    }
    /// As they are written.
    pub fn lines(&mut self, lines: &[String], now: i64) {
        if self.begin.is_some() { self.held.push((lines.to_vec(), Some(now))); return }
        for text in lines {
            let at = line_time(text).unwrap_or(now);
            let said = line::read(text, self.rules.in_poe2());
            self.death_line(text, at, said.as_ref(), true, now);
            self.night_line(text, at, said.as_ref(), now);
            self.map_line(text, at, said.as_ref(), now);
        }
        self.show();
        self.arm(now);
    }
    fn arm(&mut self, now: i64) { self.quiet = self.tracker.draft().map(|_| now + GAP + 1000) }
    fn tick(&mut self, now: i64) {
        if let Some(d) = self.tracker.tick(&self.rules, now) { self.finished(d, now) }
        self.show();
    }
    fn night_line(&mut self, text: &str, at: i64, said: Option<&line::Said>, now: i64) {
        if let Some(d) = self.tracker.feed(&self.rules, text, at, said) { self.finished(d, now) }
    }
    fn map_line(&mut self, text: &str, at: i64, said: Option<&line::Said>, now: i64) {
        for m in self.map_log.feed(&self.rules, text, at, said) { self.save_map(m, now) }
    }

    fn finished(&mut self, d: Draft, now: i64) {
        if let Some(m) = self.map_log.finish(d.last_at) { self.save_map(m, now) }
        let night = self.with_stash(night::summarize(&self.rules, &d, d.last_at));
        self.nights.add(night, &self.ask, now);
    }
    /// What the stash reads in it say, or within the quiet time after, when the
    /// last map's loot lands. After a restart of the game the next one starts
    /// right away. A read counts for one session only.
    fn with_stash(&self, n: Night) -> Night {
        let to = n.ended_at + if n.ended_by_opening { 0 } else { GAP };
        let mut out = Night { divine: self.economy.divine, stash_to: Some(to), ..n };
        let Some(league) = self.economy.league.as_deref().filter(|l| !l.is_empty()) else { return out };
        let before = self.nights.shown.iter().find(|x| x.started_at < out.started_at).and_then(|x| x.stash_to).unwrap_or(0);
        let from = out.started_at.max(before + 1);
        let doc = |key: &str| (self.ask)("doc-get", &json!({ "collection": format!("net-worth{}", self.game), "key": format!("{league}-{key}") })).unwrap_or_default();
        let sum = spend::between(&rows::<Gain>(doc("gains")), from, to);
        out.profit_chaos = (sum.reads > 0).then_some(sum.chaos);
        out.best = night::best_drop(&rows::<Came>(doc("ledger")["diffs"].take()), from, to);
        out
    }

    fn save_map(&mut self, mut m: MapRun, now: i64) {
        // Gone back into, it joins its first visit, on that visit's day.
        let first = self.recent.shown.iter().find(|x| x.key == m.key).map_or(m.entered_at, |x| x.entered_at.min(m.entered_at));
        if let Some(l) = self.economy.league.clone().filter(|l| !l.is_empty()) { m.league = Some(l) }
        // Vaults go to their day only: the recent ones make your usual time.
        if !self.rules.is_skipped(&m.name) { self.recent.add(m.clone(), &self.ask, now); }
        let day = day_key(first);
        let at = self.days.iter().position(|d| d.key == day).unwrap_or_else(|| {
            self.days.push(List::new(&format!("map-history{}", self.game), day, maps::keep));
            self.days.len() - 1
        });
        self.days[at].waiting.push(m);
        self.save_days(now, true);
    }
    fn save_days(&mut self, now: i64, all: bool) {
        let mut saved = vec![];
        let ask = &self.ask;
        self.days.retain_mut(|d| {
            if !all && d.retry.is_none_or(|r| r > now) { return true }
            let keys: Vec<String> = d.waiting.iter().map(|m| m.key.clone()).collect();
            if !d.sync(ask, now) { return true }
            // As saved: with an earlier visit to the same map.
            saved.extend(keys.iter().filter_map(|k| d.shown.iter().find(|m| m.key == *k).cloned()));
            false
        });
        for m in saved { self.saved = (self.saved.0 + 1, Some(Arc::new(m))) }
    }

    /// The draft to its file, and the live one for the windows.
    fn show(&mut self) {
        self.save_draft(false);
        let d = self.tracker.draft();
        // Once a minute at most while nothing changes.
        let sig = d.map(|d| format!("{}:{}:{}:{}:{}:{}:{:?}", d.started_at, d.segs.len(), d.deaths.len(), d.levels.len(), d.segs.last().map_or("", |s| &s.name), d.last_at / 60_000, d.afk_at)).unwrap_or_default();
        if self.live_sig.as_ref() == Some(&sig) { return }
        self.live = d.filter(|d| d.has_play(&self.rules)).map(|d| Arc::new(night::summarize(&self.rules, d, d.last_at)));
        self.live_sig = Some(sig);
    }
    /// On a new area, and at most once a minute otherwise.
    fn save_draft(&mut self, now: bool) {
        // One that ended while its file couldn't be written lives only here.
        if !self.draft_read || !self.nights.waiting.is_empty() || !self.nights.error.is_empty() { return }
        let d = self.tracker.draft();
        let sig = d.map(|d| format!("{}:{}:{}", d.started_at, d.segs.len(), if now { d.last_at } else { d.last_at / 60_000 })).unwrap_or_default();
        if sig == self.draft_sig { return }
        let value = d.filter(|d| d.has_play(&self.rules)).map_or(Value::Null, |d| json!(d));
        if (self.ask)("doc-put", &json!({ "collection": self.nights.collection, "key": "tonight", "value": value })).is_ok() { self.draft_sig = sig }
    }

    // ---- deaths ----

    fn death_line(&mut self, text: &str, at: i64, said: Option<&line::Said>, live: bool, now: i64) {
        match self.death_log.feed(&self.rules, text, at, said) {
            Some(Event::Death(d)) => if Arc::make_mut(&mut self.deaths).died(d) { self.save_deaths(now) },
            Some(Event::Map(map)) if live => {
                if Arc::make_mut(&mut self.deaths).entered(&self.rules, &map) { self.save_deaths(now) }
                // The game's own list is known for PoE 1's mods only.
                if !self.rules.in_poe2() && self.deaths.run(&map.key).is_none_or(|r| r.matched != Some(deaths::Match::Screen)) { self.entered = Some(map) }
            }
            _ => {}
        }
    }
    /// A map just entered whose mods can be read off the screen: 3 s from now,
    /// and again 5 s after that, as a tooltip can hide part of them. Once.
    pub fn to_read(&mut self) -> Option<Entry> { self.entered.take() }
    /// Whether you're still in it.
    pub fn is_in(&self, map: &Entry) -> bool { self.death_log.here() == map.key }
    pub fn on_screen(&mut self, map: &Entry, mods: Vec<Mod>, unknown: Vec<String>, now: i64) {
        if self.is_in(map) && !(mods.is_empty() && unknown.is_empty()) && Arc::make_mut(&mut self.deaths).on_screen(map, mods, unknown) { self.save_deaths(now) }
    }
    /// A map or waystone was copied, for whatever reason.
    pub fn check(&mut self, mut c: Check) {
        if self.rules.in_poe2() { for u in &mut c.unknown { *u = deaths::clean(u) } }
        Arc::make_mut(&mut self.deaths).check(c);
    }
    fn save_deaths(&mut self, now: i64) {
        self.deaths_dirty = true;
        // Until the saved ones are in, a write would replace them.
        if self.deaths_loaded && self.deaths_at.is_none() { self.deaths_at = Some(now + DEATHS_WAIT) }
    }
    fn sync_deaths(&mut self, now: i64) {
        self.deaths_at = None;
        if !self.deaths_loaded {
            match (self.ask)("death-recap-read", &json!({})) {
                Ok(v) => {
                    Arc::make_mut(&mut self.deaths).load(serde_json::from_value(v).unwrap_or_default());
                    (self.deaths_loaded, self.deaths_error) = (true, String::new());
                }
                Err(e) => { self.deaths_error = e; self.deaths_at = Some(now + RETRY_DEATHS); return }
            }
        }
        if !self.deaths_dirty { return }
        match (self.ask)("death-recap-write", &json!(*self.deaths)) { Ok(_) => self.deaths_dirty = false, Err(_) => self.deaths_at = Some(now + RETRY_DEATHS) }
    }

    /// The app quits: what waits is written now. The log is read again from there next time.
    pub fn quit(&mut self, now: i64) {
        self.save_draft(true);
        if !self.nights.waiting.is_empty() { self.nights.sync(&self.ask, now); }
        if !self.recent.waiting.is_empty() { self.recent.sync(&self.ask, now); }
        self.save_days(now, true);
        if self.deaths_loaded && self.deaths_dirty { self.sync_deaths(now) }
    }
    /// Sessions is switched off: the map you're in is saved as it stands.
    pub fn stop(&mut self, now: i64) {
        if let Some(m) = self.map_log.finish(now) { self.save_map(m, now) }
        self.quit(now);
    }

    pub fn state(&self) -> State {
        let days = self.days.iter().map(|d| d.error.as_str()).find(|e| !e.is_empty()).unwrap_or_default();
        State {
            live: self.live.clone(), nights: self.nights.shown.clone(), maps: self.recent.shown.clone(), saved: self.saved.clone(), deaths: self.deaths.clone(),
            nights_error: self.nights.error.clone(), maps_error: if self.recent.error.is_empty() { days.into() } else { self.recent.error.clone() }, deaths_error: self.deaths_error.clone(),
        }
    }
}
/// Every saved map, newest first, for the open Map history: `docs` is the answer to
/// "doc-list" of [`history_collection`].
pub fn all_maps(docs: Value) -> Vec<MapRun> {
    let mut all: Vec<MapRun> = match docs { Value::Array(days) => days.into_iter().flat_map(rows).collect(), _ => vec![] };
    all.sort_by_key(|m| std::cmp::Reverse(m.entered_at));
    all
}
pub fn history_collection(poe2: bool) -> &'static str { if poe2 { "map-history-poe2" } else { "map-history" } }
