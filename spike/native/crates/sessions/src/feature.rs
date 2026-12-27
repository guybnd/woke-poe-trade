//! Sessions as a part of the app: it follows the log, keeps play sessions, maps
//! and deaths in today's files, and says what its window and dock card draw.
use crate::after::{self, After};
use crate::deaths::{Deaths, Match};
use crate::desk::{Change, Desk, Shown};
use crate::glance::{Going, Here};
use crate::maps::{self, Character, MapRun};
use crate::modlist::{self, ModList};
use crate::night::{self, Came, Draft, GAP, Night};
use crate::recorder::{Out, Recorder, Seen};
use crate::rates::RateTime;
use crate::sales::Sold;
use crate::saved::rows;
use crate::spend::{self, Gain};
use crate::totals::{Range, Session};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::Duration;
use woke_core::GameData;
use woke_feature::{Asked, Cx, Doc, Feature, Kept, Lane, Line, Log, Played, topics};
use woke_net::prices::book::PriceBook;
use woke_play::areas::{Rules, Table};
use woke_search_rows::Ran;
use woke_price::maps::poe2::WaystoneMods;
use woke_price::maps::settings::Rating;
use woke_clock::day_key;
use woke_settings::Game;

pub const KIND: &str = "woke-session-analytics";
const HOUR: i64 = 3_600_000;
/// So far back the log is read: with nothing saved yet, and at most.
const FIRST_BACK: i64 = 24 * HOUR;
const MOST_BACK: i64 = 14 * 24 * HOUR;
/// Until the saved sessions are read nothing is counted: the log's old lines
/// would make a second copy of them. Not for ever: then what comes goes on top later.
const START_TRIES: usize = 20;
/// The first wait before what couldn't be read is tried again.
const AGAIN: Duration = Duration::from_secs(3);
const RETRY: i64 = 30_000;
/// Deaths close together are one write.
const DEATHS_WAIT: i64 = 1000;
/// The game's own mod list is read this long after a map is entered, and once
/// more: a tooltip can hide part of it.
const LOOKS: [u32; 2] = [3000, 5000];

/// What it needs of the rest of the app, asked on its own thread.
pub trait Outside: Send + Sync + 'static {
    /// The game's items and mods, to read a copied map with. Not kept here: they're big.
    fn data(&self, game: Game) -> Option<Arc<GameData>>;
    /// PoE 2's table of areas (data/poe2/areas.json).
    fn areas(&self) -> Option<Table>;
    /// The mods of PoE 2's waystones (data/poe2/waystone-mods.json), to rate them by.
    fn waystones(&self) -> Option<Arc<WaystoneMods>>;
    /// What you sold on PoE 2's trade site in this league, as Net worth keeps
    /// and prices it, without what you left out there. None: it can't be read now.
    /// `ask` gets it from the background.
    fn sold(&self, league: &str, prices: &PriceBook, ask: &dyn Fn(&str, &Value) -> Asked) -> Option<Vec<Sold>>;
}

/// A saved list. An entry that can't be read costs only itself.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(transparent)]
struct Rows<T>(Arc<Vec<T>>);
impl<T> Default for Rows<T> { fn default() -> Self { Rows(Arc::new(vec![])) } }
impl<'de, T: DeserializeOwned> Deserialize<'de> for Rows<T> { fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> { Ok(Rows(Arc::new(rows(Value::deserialize(d)?)))) } }
impl<T: Clone> Rows<T> { fn put(&mut self, keep: impl Fn(Vec<T>) -> Vec<T>) { self.0 = Arc::new(keep(self.0.to_vec())) } }

/// For its window and card: cheap to make.
#[derive(Clone, Default)]
pub struct State {
    pub poe2: bool,
    /// The session going on.
    pub live: Option<Arc<Night>>,
    /// Those over, newest first.
    pub nights: Arc<Vec<Night>>,
    /// The last maps, without vaults, newest first.
    pub maps: Arc<Vec<MapRun>>,
    /// Every saved map, newest first, while Map history asks for them.
    pub all: Option<Arc<Vec<MapRun>>>,
    /// The same for the search, once `Do::Ran` asked for them.
    pub ran: Option<Arc<Vec<Ran>>>,
    pub deaths: Arc<Deaths>,
    /// The map you just left, until you are in one again.
    pub after: Option<Arc<After>>,
    /// The map you're in, unless you don't count it as one.
    pub here: Option<Arc<Here>>,
    pub going: Going,
    /// Why the files can't be read or written; empty when they can.
    pub nights_error: String,
    pub maps_error: String,
    pub deaths_error: String,
    /// What the window and the card need besides.
    pub desk: Shown,
}
pub enum Do {
    /// "Try again" on an error.
    Retry,
    /// Its window, at this place: from its card over the game.
    Show(Value),
    /// Map history is open, or was closed.
    History(bool),
    /// A search is open that goes by the maps you ran, or it was closed.
    Ran(bool),
    /// The window came up, or was put away.
    Open(bool),
    /// One of its own settings.
    Set(&'static str, Value),
    Range(Range),
    ListVaults(bool),
    /// For every tool.
    Per(RateTime),
    /// One of Farming's old sessions, by its id.
    Change(String, Change),
    /// One put back.
    Save(Box<Session>),
    Remove(String),
    /// These, into a file.
    Export(Vec<String>),
    /// The map whose deaths are unfolded, by its instance: its mods are wanted.
    Unfold(Option<String>),
    Rate { key: String, rating: Rating },
}

/// One game's: its files stay open to be written when you change to the other.
pub(crate) struct Book {
    poe2: bool,
    /// Where it's played, as long as this is the game: a session can end after you changed to the other.
    league: String,
    divine: Option<f64>,
    /// Saved before there were prices: they get today's rate once it's known.
    undated: Vec<i64>,
    pub(crate) rules: Arc<Rules>,
    rec: Recorder,
    nights: Doc<Rows<Night>>,
    recent: Doc<Rows<MapRun>>,
    draft: Doc<Option<Draft>>,
    /// Days with maps that aren't in their file yet.
    days: Vec<(String, Doc<Rows<MapRun>>)>,
    /// Lines wait until the saved ones are read: when to try again, and how often it was.
    begin: Option<(i64, usize)>,
    held: Vec<(Vec<Line>, bool)>,
    quiet: Option<i64>,
    draft_sig: String,
    live: Option<Arc<Night>>,
    live_sig: Option<String>,
    pub(crate) deaths: Arc<Deaths>,
    deaths_read: bool,
    deaths_error: String,
    /// To read them or to write them.
    deaths_at: Option<i64>,
    deaths_dirty: bool,
    /// Counts the looks at the game's mod list: an answer to an older one is dropped.
    look: u64,
    /// This PC can't read the screen: the maps you check still count.
    blind: bool,
    mods: Option<ModList>,
    /// Every saved map, while Map history or a search wants them.
    all: Option<Arc<Vec<MapRun>>>,
    all_error: String,
    all_for: [bool; 2],
    /// Their files are being read, so often; and the maps saved meanwhile, which those may not have.
    asking: usize,
    meanwhile: Vec<MapRun>,
    ran: Option<Arc<Vec<Ran>>>,
    after: Option<Arc<After>>,
    /// PoE 2's table of areas couldn't be read: when to try again.
    no_areas: Option<i64>,
}
/// Who wants every saved map.
const HISTORY: usize = 0;
const SEARCH: usize = 1;
const AREAS_RETRY: i64 = 60_000;
pub(crate) fn suffix(poe2: bool) -> &'static str { if poe2 { "-poe2" } else { "" } }

impl Book {
    fn new(poe2: bool, areas: Option<Table>) -> Book {
        let no_areas = (poe2 && areas.is_none()).then_some(0);
        let story = format!("session-story{}", suffix(poe2));
        Book {
            poe2, league: String::new(), divine: None, undated: vec![], rules: Arc::new(if poe2 { Rules::poe2(areas) } else { Rules::poe1() }), rec: Recorder::default(),
            nights: Doc::new(&story, "nights"), recent: Doc::new(&story, "recent-maps"), draft: Doc::new(&story, "tonight"), days: vec![],
            begin: Some((0, 0)), held: vec![], quiet: None, draft_sig: String::new(), live: None, live_sig: None,
            deaths: Arc::default(), deaths_read: false, deaths_error: String::new(), deaths_at: Some(0), deaths_dirty: false,
            look: 0, blind: false, mods: None, all: None, all_error: String::new(), all_for: [false; 2], asking: 0, meanwhile: vec![], ran: None, after: None, no_areas,
        }
    }
    /// When [`Book::wake`] has something to do.
    fn next(&self) -> Option<i64> { [self.begin.map(|b| b.0), self.quiet, self.deaths_at].into_iter().flatten().min() }
    fn wake(&mut self, x: &mut At<'_>) {
        if self.begin.is_some_and(|b| b.0 <= x.now) { self.begin(x) }
        if self.quiet.is_some_and(|q| q <= x.now) {
            self.quiet = None;
            self.tick(x);
        }
        if self.deaths_at.is_some_and(|d| d <= x.now) { self.sync_deaths(x) }
    }

    /// Saved sessions first, so that the log's old lines only add what came after.
    fn begin(&mut self, x: &mut At<'_>) {
        let Some((_, tries)) = self.begin else { return };
        let read = self.nights.load(x.cx) & self.recent.load(x.cx) & self.draft.load(x.cx);
        if !read && tries + 1 < START_TRIES { self.begin = Some((x.now + x.again, tries + 1)); return }
        self.begin = None;
        // One finished already isn't gone on with.
        let nights = &self.nights.get().0;
        let saved = self.draft.get().clone().filter(|d| !nights.iter().any(|n| n.started_at == d.started_at || n.ended_at >= d.last_at));
        self.rec.nights.resume(saved);
        // Who ran the last saved map, until the log names one.
        if let Some(m) = self.recent.get().0.first() && let (Some(name), Some(class), Some(level)) = (&m.char, &m.class_name, m.char_level) && !name.is_empty() && !class.is_empty() {
            self.rec.maps.char = Some(Character { name: name.clone(), class: Some(class.clone()), level: Some(level + m.levels_gained) });
        }
        let seen = self.seen();
        let from = if (seen.night, seen.maps) == (0, 0) { x.now - FIRST_BACK } else { 0 };
        for (mut lines, live) in std::mem::take(&mut self.held) {
            if !live { lines.retain(|l| l.at >= from) }
            self.lines(&lines, live, x)
        }
    }
    fn seen(&self) -> Seen {
        // The last one left, not the first listed: one gone back into is listed by its first visit.
        let nights = self.nights.get().0.first().map_or(0, |n| n.ended_at);
        Seen { night: nights.max(self.rec.nights.draft().map_or(0, |d| d.last_at)), maps: self.recent.get().0.iter().map(|m| m.left_at).fold(0, i64::max) }
    }
    fn lines(&mut self, lines: &[Line], live: bool, x: &mut At<'_>) {
        if self.begin.is_some() { self.held.push((lines.to_vec(), live)); return }
        let mut out = vec![];
        if live { self.rec.live(&self.rules, lines, &mut out) } else { self.rec.back(&self.rules, lines, self.seen(), &mut out) }
        self.take(out, live, x);
        if self.after.as_ref().is_some_and(|a| self.rec.maps.left().is_none_or(|m| m.key != a.run.key)) { self.after = None }
        // One that went quiet while the app was closed ends now.
        if !live { self.tick(x) }
        self.show(x);
        self.quiet = self.rec.nights.draft().map(|_| x.now + GAP + 1000);
    }
    fn priced(&mut self, x: &At<'_>) {
        if self.divine.is_none() || self.undated.is_empty() { return }
        let (divine, late) = (self.divine, std::mem::take(&mut self.undated));
        self.nights.update(x.cx, move |l| l.put(|mut l| { for n in l.iter_mut().filter(|n| late.contains(&n.started_at)) { n.divine = divine } l }));
    }
    fn tick(&mut self, x: &mut At<'_>) {
        let mut out = vec![];
        self.rec.tick(&self.rules, x.now, &mut out);
        self.take(out, false, x);
        self.show(x);
    }
    fn take(&mut self, out: Vec<Out>, live: bool, x: &mut At<'_>) {
        for o in out {
            match o {
                Out::Map(m) => self.save_map(m, x),
                Out::Left(m) => {
                    let recent = &self.recent.get().0;
                    if self.rules.is_skipped(&m.name) { self.after = None }
                    else if let Some(m) = maps::with_before(recent, m) { self.after = Some(Arc::new(after::after(&self.rules, m, recent, x.now))) }
                }
                Out::Night(d) => {
                    let n = self.with_stash(night::summarize(&self.rules, &d, d.last_at), x);
                    if n.divine.is_none() { self.undated.push(n.started_at) }
                    self.nights.update(x.cx, move |l| l.put(|l| night::keep(l, n.clone())));
                }
                Out::Death(d) => if Arc::make_mut(&mut self.deaths).died(d) { self.save_deaths(x) },
                Out::Entered(map) if live => {
                    if Arc::make_mut(&mut self.deaths).entered(&self.rules, &map) { self.save_deaths(x) }
                    self.look += 1;
                    // The game's own list is known for PoE 1's mods only.
                    if !self.poe2 && !self.blind && self.deaths.run(&map.key).is_none_or(|r| r.matched != Some(Match::Screen)) { x.look = Some((self.look, map)) }
                }
                Out::Entered(_) => {}
            }
        }
    }

    /// What the stash reads in it say, or within the quiet time after, when the
    /// last map's loot lands. After a restart of the game the next one starts
    /// right away. A read counts for one session only.
    fn with_stash(&self, n: Night, x: &At<'_>) -> Night {
        let to = n.ended_at + if n.ended_by_opening { 0 } else { GAP };
        let mut out = Night { divine: self.divine, stash_to: Some(to), ..n };
        if self.league.is_empty() { return out }
        let before = self.nights.get().0.iter().find(|b| b.started_at < out.started_at).and_then(|b| b.stash_to).unwrap_or(0);
        let from = out.started_at.max(before + 1);
        let doc = |key: &str| -> Value { x.cx.ask("doc-get", &json!({ "collection": format!("net-worth{}", suffix(self.poe2)), "key": format!("{}-{key}", self.league) })).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default() };
        let sum = spend::between(&rows::<Gain>(doc("gains")), from, to);
        out.profit_chaos = (sum.reads > 0).then_some(sum.chaos);
        out.best = night::best_drop(&rows::<Came>(doc("ledger")["diffs"].take()), from, to);
        out
    }
    fn save_map(&mut self, mut m: MapRun, x: &At<'_>) {
        // Gone back into, it joins its first visit, on that visit's day.
        let first = self.recent.get().0.iter().find(|r| r.key == m.key).map_or(m.entered_at, |r| r.entered_at.min(m.entered_at));
        if !self.league.is_empty() { m.league = Some(self.league.clone()) }
        // Vaults go to their day only: the recent ones make your usual time.
        if !self.rules.is_skipped(&m.name) {
            let one = m.clone();
            self.recent.update(x.cx, move |l| l.put(|l| { let mut l = maps::keep(l, one.clone()); l.truncate(maps::RECENT); l }));
        }
        let day = day_key(first);
        let at = self.days.iter().position(|d| d.0 == day).unwrap_or_else(|| {
            self.days.push((day.clone(), Doc::new(&history(self.poe2), &day)));
            self.days.len() - 1
        });
        let one = m.clone();
        self.days[at].1.update(x.cx, move |l| l.put(|l| maps::keep(l, one.clone())));
        // As saved: with an earlier visit to the same map.
        let whole = self.days[at].1.get().0.iter().find(|r| r.key == m.key).cloned().unwrap_or(m);
        if self.asking > 0 { self.meanwhile.push(whole.clone()) }
        self.join_all(whole);
        self.show_ran();
        // Written: the file is read again for the next one, as others may write it.
        self.days.retain(|d| d.1.error().is_some());
    }

    fn join_all(&mut self, whole: MapRun) { if let Some(all) = &mut self.all { join(Arc::make_mut(all), whole) } }
    /// Every saved map, and the one you came out of, which is saved once the next begins.
    fn all_now(&self) -> Option<Arc<Vec<MapRun>>> {
        let mut all = self.all.clone()?;
        if let Some(m) = self.rec.maps.left() {
            let mut m = m.clone();
            if !self.league.is_empty() { m.league = Some(self.league.clone()) }
            if let Some(m) = maps::with_before(&all, m) { join(Arc::make_mut(&mut all), m) }
        }
        Some(all)
    }
    fn here(&self) -> Option<Arc<Here>> {
        let (run, since) = self.rec.maps.here().filter(|h| !self.rules.is_skipped(&h.0.name))?;
        Some(Arc::new(Here { usual: maps::usual_for(&self.rules, run, &self.recent.get().0), since, heard: self.rec.maps.last_at(), run: run.clone() }))
    }
    fn all_answer(&mut self, said: Asked) {
        self.asking -= 1;
        let meanwhile = if self.asking == 0 { std::mem::take(&mut self.meanwhile) } else { self.meanwhile.clone() };
        // Nobody wants them any more.
        if self.all_for == [false; 2] { return }
        match said {
            Ok(t) => {
                (self.all, self.all_error) = (Some(Arc::new(all_maps(serde_json::from_str(&t).unwrap_or_default()))), String::new());
                for m in meanwhile { self.join_all(m) }
            }
            Err(e) => self.all_error = e,
        }
        self.show_ran();
    }
    fn show_ran(&mut self) {
        // The key is the area and its seed: "MapRiverhold:12".
        let ran = |m: &MapRun| Ran { area: m.key.split(':').next().unwrap_or("").into(), name: m.name.clone(), level: m.area_level, at: m.entered_at as f64, league: m.league.clone() };
        self.ran = self.all.as_ref().filter(|_| self.all_for[SEARCH]).map(|all| Arc::new(all.iter().map(ran).collect()));
    }
    fn let_all_go(&mut self, whose: usize) {
        self.all_for[whose] = false;
        if self.all_for == [false; 2] { (self.all, self.all_error) = (None, String::new()) }
        self.show_ran();
    }

    /// The draft to its file, and the live one for the window.
    fn show(&mut self, x: &At<'_>) {
        self.save_draft(false, x);
        let d = self.rec.nights.draft();
        // Once a minute at most while nothing changes.
        let sig = d.map(|d| format!("{:?}:{}:{}:{}:{}:{}:{}:{:?}", self.divine, d.started_at, d.segs.len(), d.deaths.len(), d.levels.len(), d.segs.last().map_or("", |s| &s.name), d.last_at / 60_000, d.afk_at)).unwrap_or_default();
        if self.live_sig.as_ref() == Some(&sig) { return }
        self.live = d.filter(|d| d.has_play(&self.rules)).map(|d| Arc::new(Night { divine: self.divine, ..night::summarize(&self.rules, d, d.last_at) }));
        self.live_sig = Some(sig);
    }
    /// On a new area, and at most once a minute otherwise.
    fn save_draft(&mut self, end: bool, x: &At<'_>) {
        // A session that ended while its file couldn't be written lives only here.
        if self.begin.is_some() || self.nights.error().is_some() { return }
        let d = self.rec.nights.draft();
        let sig = d.map(|d| format!("{}:{}:{}", d.started_at, d.segs.len(), if end { d.last_at } else { d.last_at / 60_000 })).unwrap_or_default();
        if sig == self.draft_sig { return }
        self.draft_sig = sig;
        let new = d.filter(|d| d.has_play(&self.rules)).cloned();
        if new.is_none() && self.draft.get().is_none() { return }
        self.draft.update(x.cx, move |d| *d = new.clone());
    }

    fn save_deaths(&mut self, x: &At<'_>) {
        self.deaths_dirty = true;
        // Until the saved ones are in, a write would replace them.
        if self.deaths_read { self.deaths_at.get_or_insert(x.now + DEATHS_WAIT); }
    }
    fn sync_deaths(&mut self, x: &mut At<'_>) {
        self.deaths_at = None;
        if !self.deaths_read { x.deaths.push(("death-recap-read", Value::Null)); return }
        if !std::mem::take(&mut self.deaths_dirty) { return }
        x.deaths.push(("death-recap-write", json!({ "deaths": self.deaths.deaths, "runs": self.deaths.runs })));
    }
    fn deaths_answer(&mut self, op: &str, said: Asked, now: i64) {
        let read = op == "death-recap-read";
        match said {
            Ok(t) if read && !self.deaths_read => {
                Arc::make_mut(&mut self.deaths).load(serde_json::from_str(&t).unwrap_or_default());
                (self.deaths_read, self.deaths_error) = (true, String::new());
                if self.deaths_dirty { self.deaths_at = Some(now) }
            }
            Ok(_) => {}
            Err(e) if read => (self.deaths_error, self.deaths_at) = (e, Some(now + RETRY)),
            Err(_) => (self.deaths_dirty, self.deaths_at) = (true, Some(now + RETRY)),
        }
    }
}
/// In place of what is there of the same map.
fn join(all: &mut Vec<MapRun>, whole: MapRun) {
    all.retain(|r| r.key != whole.key);
    all.insert(all.partition_point(|r| r.entered_at > whole.entered_at), whole);
}
fn history(poe2: bool) -> String { format!("map-history{}", suffix(poe2)) }

/// The moment something is heard.
struct At<'a> { cx: &'a Cx<Sessions>, now: i64, again: i64, /** A map whose mods can be read off the screen. */ look: Option<(u64, crate::deaths::Entry)>, /** To ask of the deaths' file. */ deaths: Vec<(&'static str, Value)> }
impl<'a> At<'a> { fn new(cx: &'a Cx<Sessions>, again: Duration) -> At<'a> { At { cx, now: cx.now(), again: again.as_millis() as i64, look: None, deaths: vec![] } } }
/// In the files' lane, and of the game the deaths are of: another may be played by then.
fn ask_deaths(cx: &mut Cx<Sessions>, poe2: bool, asks: Vec<(&'static str, Value)>) {
    for (op, args) in asks {
        cx.ask_later_in(if poe2 { Game::Poe2 } else { Game::Poe1 }, Lane::Files, op, args, move |said, me, cx| {
            if let Some(b) = &mut me.books[usize::from(poe2)] { b.deaths_answer(op, said, cx.now()) }
            if op == "death-recap-read" && me.poe2 == poe2 { me.mods_follow(cx) }
            me.arm(cx);
            cx.changed();
        });
    }
}

pub struct Sessions { pub(crate) out: Arc<dyn Outside>, books: [Option<Book>; 2], pub(crate) poe2: bool, skip: Option<Vec<String>>, pub(crate) desk: Desk, /** The first wait before what couldn't be read is tried again: a test has a shorter one. */ pub again: Duration }
impl Sessions {
    pub fn new(out: Arc<dyn Outside>) -> Sessions { Sessions { out, books: [None, None], poe2: false, skip: None, desk: Desk::default(), again: AGAIN } }
    pub(crate) fn book(&mut self) -> &mut Book {
        let (out, skip, poe2) = (&self.out, &self.skip, self.poe2);
        self.books[usize::from(poe2)].get_or_insert_with(|| {
            let mut b = Book::new(poe2, if poe2 { out.areas() } else { None });
            Arc::make_mut(&mut b.rules).skip(skip.as_deref());
            b
        })
    }
    /// PoE 2's areas couldn't be read: until they are, its areas go by their ids.
    fn areas_again(&mut self, now: i64) {
        if self.book().no_areas.is_none_or(|at| at > now) { return }
        let (areas, skip) = (self.out.areas(), self.skip.clone());
        let b = self.book();
        b.no_areas = areas.is_none().then_some(now + AREAS_RETRY);
        if areas.is_none() { return }
        let mut rules = Rules::poe2(areas);
        rules.skip(skip.as_deref());
        (b.rules, b.live_sig) = (Arc::new(rules), None);
    }
    /// Lets this game's book hear something, then sees to the clock and the screen.
    fn hear(&mut self, cx: &mut Cx<Self>, f: impl FnOnce(&mut Book, &mut At<'_>)) {
        self.poe2 = cx.played().poe2();
        let poe2 = self.poe2;
        let mut x = At::new(cx, self.again);
        self.areas_again(x.now);
        let b = self.book();
        let league = &*x.cx.played().league;
        if *b.league != *league { (b.league, b.divine, b.undated) = (league.into(), None, vec![]) }
        b.divine = x.cx.prices().worth("Divine Orb").or(b.divine);
        // Held, so that any change makes another.
        let was = b.deaths.clone();
        f(b, &mut x);
        let died = !Arc::ptr_eq(&was, &b.deaths);
        let At { look, deaths, .. } = x;
        ask_deaths(cx, poe2, deaths);
        if let Some((n, map)) = look { read_mods(cx, self.poe2, n, map, 0) }
        self.arm(cx);
        cx.changed();
        // The mods of the map you're in may just have been read.
        if died { self.mods_follow(cx) }
    }
    /// Of this game; let go, also of the one you changed from.
    fn want_all(&mut self, whose: usize, on: bool, cx: &mut Cx<Self>) {
        cx.changed();
        if !on { for b in self.books.iter_mut().flatten() { b.let_all_go(whose) } return }
        self.book().all_for[whose] = true;
        self.read_all(cx);
    }
    fn read_all(&mut self, cx: &mut Cx<Self>) {
        let poe2 = self.poe2;
        self.book().asking += 1;
        cx.ask_later(Lane::Files, "doc-list", json!({ "collection": history(poe2) }), move |said, me, cx| {
            if let Some(b) = &mut me.books[usize::from(poe2)] { b.all_answer(said) }
            cx.changed();
        });
    }
    fn arm(&self, cx: &mut Cx<Self>) {
        match self.books.iter().flatten().filter_map(Book::next).min() {
            Some(at) => cx.tick_in(Duration::from_millis((at - cx.now()).max(0) as u64)),
            None => cx.no_tick(),
        }
    }
    fn read_skip(&mut self, cx: &Cx<Self>) {
        let list = serde_json::from_value(cx.tool(KIND)["skipAreas"].clone()).ok();
        if list == self.skip && self.books.iter().any(Option::is_some) { return }
        self.skip = list;
        for b in self.books.iter_mut().flatten() {
            Arc::make_mut(&mut b.rules).skip(self.skip.as_deref());
            // The live one follows at once.
            b.live_sig = None;
        }
    }
}
fn read_mods(cx: &mut Cx<Sessions>, poe2: bool, n: u64, map: crate::deaths::Entry, i: usize) {
    cx.ask_later(Lane::Aside, "area-mods-read", json!({ "delayMs": LOOKS[i] }), move |said, me, cx| {
        let Some(b) = me.books[usize::from(poe2)].as_mut().filter(|b| cx.played().poe2() == poe2 && b.look == n && b.rec.deaths.here() == map.key) else { return };
        let read: Value = said.ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        if read["ocrMissing"] == true { b.blind = true; return }
        if let Some(lines) = read["lines"].as_array() {
            let lines: Vec<String> = lines.iter().filter_map(|l| l.as_str().map(Into::into)).collect();
            if b.mods.is_none() { b.mods = me.out.data(if poe2 { Game::Poe2 } else { Game::Poe1 }).map(|d| ModList::new(modlist::wordings(&d))) }
            let (mods, weak) = b.mods.as_mut().map(|m| m.parse(&lines)).unwrap_or_default();
            if !(mods.is_empty() && weak.is_empty()) { me.hear(cx, |b, x| if Arc::make_mut(&mut b.deaths).on_screen(&map, mods, weak) { b.save_deaths(x) }) }
        }
        if i + 1 < LOOKS.len() { read_mods(cx, poe2, n, map, i + 1) }
    });
}

impl Feature for Sessions {
    const KINDS: &'static [&'static str] = &[KIND];
    type State = State;
    type Do = Do;

    fn state(&self) -> State {
        let Some(b) = &self.books[usize::from(self.poe2)] else { return State { poe2: self.poe2, desk: self.desk.shown.clone(), ..State::default() } };
        let day = b.days.iter().find_map(|d| d.1.error());
        State {
            poe2: b.poe2, live: b.live.clone(), nights: b.nights.get().0.clone(), maps: b.recent.get().0.clone(), all: b.all_now(), after: b.after.clone(), here: b.here(), going: b.rec.maps.going(), ran: b.ran.clone(), deaths: b.deaths.clone(),
            nights_error: b.nights.error().unwrap_or_default().into(),
            maps_error: b.recent.error().or(day).unwrap_or(&b.all_error).into(),
            deaths_error: b.deaths_error.clone(), desk: self.desk.shown.clone(),
        }
    }
    fn start(&mut self, cx: &mut Cx<Self>) {
        self.read_skip(cx);
        self.turned(cx);
        self.hear(cx, |b, x| b.wake(x));
    }
    fn act(&mut self, what: Do, cx: &mut Cx<Self>) {
        match what {
            Do::Retry => {
                self.hear(cx, |b, x| {
                    if b.nights.error().is_some() { b.nights.update(x.cx, |_| {}); }
                    if b.recent.error().is_some() { b.recent.update(x.cx, |_| {}); }
                    for d in &mut b.days { d.1.update(x.cx, |_| {}); }
                    if !b.deaths_error.is_empty() { b.sync_deaths(x) }
                });
                if !self.book().all_error.is_empty() { self.read_all(cx) }
                if !self.desk.shown.farming_error.is_empty() { self.farming_again(cx) }
            }
            Do::Open(on) => self.open(on, cx),
            // The settings come back changed.
            Do::Range(r) => cx.change_tool(KIND, |w| w["range"] = r.id().into()),
            Do::Set(name, v) => cx.change_tool(KIND, |w| w[name] = v),
            Do::Show(to) => cx.open(KIND, to),
            Do::ListVaults(on) => cx.change_tool(KIND, |w| w["historySkipped"] = on.into()),
            Do::Per(t) => cx.change(|s| { if !s["woke"].is_object() { s["woke"] = json!({}) } s["woke"]["rateTime"] = t.id().into() }),
            Do::Change(id, how) => self.change(&id, how, cx),
            Do::Save(s) => self.save(*s, cx),
            Do::Remove(id) => self.remove(&id, cx),
            Do::Export(ids) => self.export(&ids, cx),
            Do::Unfold(of) => self.unfold(of, cx),
            Do::Rate { key, rating } => self.rate(&key, rating, cx),
            Do::History(on) => self.want_all(HISTORY, on, cx),
            Do::Ran(on) => self.want_all(SEARCH, on, cx),
        }
    }
    fn back_to(&self, cx: &Cx<Self>) -> Option<i64> {
        let seen = self.books[usize::from(cx.played().poe2())].as_ref().map(Book::seen).unwrap_or_default();
        // The saved ones can't be read yet, so how far back isn't known: their lines wait, and `begin` drops what is too old.
        if self.books[usize::from(cx.played().poe2())].as_ref().is_some_and(|b| b.begin.is_some()) { return Some(cx.now() - MOST_BACK) }
        let first = [seen.night, seen.maps].into_iter().filter(|t| *t > 0).min();
        // An hour more says where you were then. Played long ago, or never seen: a few days, or one.
        Some(first.map_or(cx.now() - FIRST_BACK, |t| (t - HOUR).max(cx.now() - MOST_BACK)))
    }
    fn log(&mut self, log: Log<'_>, cx: &mut Cx<Self>) { self.hear(cx, |b, x| b.lines(log.lines(), log.live(), x)) }
    fn played(&mut self, was: &Played, cx: &mut Cx<Self>) {
        if was.same_place(cx.played()) { return }
        if was.game == cx.played().game { return self.turned(cx) }
        let x = At::new(cx, self.again);
        if let Some(b) = &mut self.books[usize::from(was.poe2())] { b.save_draft(true, &x) }
        self.turned(cx);
        // The other game's: read before its log comes.
        self.hear(cx, |b, x| b.wake(x));
    }
    fn prices(&mut self, cx: &mut Cx<Self>) {
        self.look(cx);
        self.read_sold(cx);
        self.hear(cx, |b, x| b.priced(x));
    }
    fn settings(&mut self, cx: &mut Cx<Self>) {
        self.read_skip(cx);
        self.look(cx);
        if self.desk.shown.mods.is_some() { self.work_mods(cx) }
        self.hear(cx, |b, x| b.show(x));
    }
    fn told(&mut self, topic: &str, data: &Value, cx: &mut Cx<Self>) {
        match topic {
            "trade-history" => return self.read_sold(cx),
            topics::DOC => return self.wrote(data["collection"].as_str().unwrap_or(""), data["key"].as_str().unwrap_or(""), cx),
            topics::ITEM => {}
            _ => return,
        }
        let poe2 = cx.played().poe2();
        let Some(text) = data["text"].as_str().filter(|t| t.starts_with(if poe2 { "Item Class: Waystones" } else { "Item Class: Maps" })) else { return };
        let at = &data["position"];
        let position = at["x"].as_f64().zip(at["y"].as_f64());
        let (now, out) = (cx.now(), self.out.clone());
        self.poe2 = poe2;
        let b = self.book();
        let Some(mut c) = out.data(if poe2 { Game::Poe2 } else { Game::Poe1 }).as_deref().and_then(|d| modlist::of_item(d, text, now, position)) else { return };
        if poe2 { for u in &mut c.unknown { *u = crate::deaths::clean(u) } }
        Arc::make_mut(&mut b.deaths).check(c);
    }
    fn tick(&mut self, cx: &mut Cx<Self>) {
        // Also a session of the game you changed from.
        let other = !cx.played().poe2();
        let mut x = At::new(cx, self.again);
        if let Some(b) = &mut self.books[usize::from(other)] { b.wake(&mut x) }
        let deaths = x.deaths;
        ask_deaths(cx, other, deaths);
        self.hear(cx, |b, x| b.wake(x));
    }
    fn docs(&mut self) -> Vec<&mut dyn Kept> {
        self.books.iter_mut().flatten().flat_map(|b| {
            let mut all: Vec<&mut dyn Kept> = vec![&mut b.nights, &mut b.recent, &mut b.draft];
            all.extend(b.days.iter_mut().map(|d| &mut d.1 as &mut dyn Kept));
            all
        }).collect()
    }
    /// The map you're in isn't ended here: its lines are read again next time.
    fn stop(&mut self, cx: &mut Cx<Self>) {
        self.last_try(cx);
        for i in 0..self.books.len() {
            let mut x = At::new(cx, self.again);
            if let Some(b) = &mut self.books[i] {
                b.save_draft(true, &x);
                if b.deaths_dirty && !b.deaths_read {
                    // The saved ones never came: read, joined and saved in one go, as nobody hears an answer any more.
                    let (ask, mut all) = (x.cx.asker(if i == 1 { Game::Poe2 } else { Game::Poe1 }), b.deaths.clone());
                    cx.later(Lane::Files, move || if let Ok(t) = ask("death-recap-read", &Value::Null) {
                        let d = Arc::make_mut(&mut all);
                        d.load(serde_json::from_str(&t).unwrap_or_default());
                        let _ = ask("death-recap-write", &json!({ "deaths": d.deaths, "runs": d.runs }));
                    }, |_, _, _| {});
                    continue
                }
                if b.deaths_dirty { b.sync_deaths(&mut x) }
            }
            let deaths = x.deaths;
            ask_deaths(cx, i == 1, deaths);
        }
    }
}
/// Every saved map, newest first, from the days' files.
pub fn all_maps(days: Value) -> Vec<MapRun> {
    let mut all: Vec<MapRun> = match days { Value::Array(days) => days.into_iter().flat_map(rows).collect(), _ => vec![] };
    all.sort_by_key(|m| std::cmp::Reverse(m.entered_at));
    all
}
