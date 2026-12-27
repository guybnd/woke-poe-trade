//! Essence scan: the monoliths read since you started it, what each is worth, and
//! whether to corrupt it. The scan itself is crates/screen.
use crate::{value, word};
use serde_json::{Value, json};
use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;
use woke_feature::facts::Facts;
use woke_feature::zone::{Kind, Zone};
use woke_feature::{Asked, Cx, Feature, Lane, Log, Played, topics};
use woke_net::prices::units::{PriceUnit, Rates};
use woke_over::prices::Prices;
use woke_over::rules::essence::{MEDS, Rated, Verdict, parse, rate};

pub const KIND: &str = "woke-essence-scan";
/// Its keys over the game, by their names in the settings.
const SCAN: &str = "woke-essence-scan";
const ONCE: &str = "woke-essence-once";
/// So many are kept.
const MOST: usize = 50;
/// Nearer than this, in shares of the game's picture, it's the same monolith read again.
const SAME: f64 = 0.06;
/// How long the window says what one read of the screen found: as long as its pins stay.
const SAID: Duration = Duration::from_secs(10);
/// How old the saved prices get before they're looked at again, in ms.
const PRICES_KEEP: i64 = 120_000;
/// The map you're in was entered before the app started.
const BACK: i64 = 3_600_000;

#[derive(Clone, Debug, PartialEq)]
pub struct Entry { pub id: u32, at: (f64, f64), lines: Vec<String>, pub rated: Rated }
impl Entry {
    /// "Misery · Envy".
    pub fn label(&self) -> String { self.rated.rows.iter().map(|r| r.essence.kind).collect::<Vec<_>>().join(" · ") }
    /// All it holds, in chaos; none when none of it has a price.
    pub fn total(&self) -> Option<f64> { Some(self.rated.total_chaos).filter(|t| *t != 0.) }
}
/// The light and the word of the scan.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Now { #[default] Off, Scanning, /** Another scan has the screen. */ Paused }

/// For its window and card: cheap to make.
#[derive(Clone, Default)]
pub struct State {
    pub now: Now,
    /// Why it stopped, or didn't start.
    pub message: Option<String>,
    /// The reader can't work here.
    pub problem: Option<String>,
    /// How the last read of the whole screen went, for a moment.
    pub once: Option<String>,
    /// The last one read is last.
    pub entries: Arc<Vec<Entry>>,
    /// Worth corrupting, found since the card was last opened.
    pub unseen: u32,
    pub in_map: bool,
    pub flags: Vec<String>,
    pub auto_in_maps: bool,
    pub icon_when_off: bool,
    pub hotkey: Option<String>,
    pub once_hotkey: Option<String>,
    pub title: Option<String>,
    pub prices_at: Option<f64>,
    pub rates: Rates,
}
pub enum Do {
    /// Its window came into sight, or went.
    Open(bool),
    /// Starts it, or stops it; paused, it takes the screen back.
    Toggle,
    /// Reads every essence on the screen, once.
    Once,
    Clear,
    /// Undo of that.
    PutBack,
    /// The card was opened: what it lists is seen.
    Seen,
}

#[derive(Default)]
pub struct Essences {
    zone: Zone,
    tool: Value,
    unit: PriceUnit,
    open: bool,
    running: bool,
    paused: bool,
    /// It told how it stands: an answer to what we asked before is older.
    heard: bool,
    message: Option<String>,
    problem: Option<String>,
    once: Option<String>,
    entries: Arc<Vec<Entry>>,
    seen: HashSet<u32>,
    /// The list before it was cleared, and what of it was seen.
    before: Option<(Arc<Vec<Entry>>, HashSet<u32>)>,
    next: u32,
    prices: Prices,
    /// A divine now, which every window shows prices by.
    live: Option<f64>,
    /// When they were asked for.
    asked: Option<i64>,
    /// The map it was stopped in by hand: it stays off there, back through a portal too.
    stopped_in: Option<String>,
    /// The map it couldn't start in.
    failed_in: Option<String>,
    /// What the start in maps last went by.
    went_by: Option<(Option<Kind>, String, bool)>,
}
impl Essences {
    fn flags(&self) -> Vec<String> { self.tool["flagTypes"].as_array().map_or_else(|| MEDS.map(Into::into).to_vec(), |f| f.iter().filter_map(|t| t.as_str().map(Into::into)).collect()) }
    fn auto(&self) -> bool { self.tool["autoInMaps"] == true }
    fn rate(&self, lines: &[String]) -> Option<Rated> { Some(rate(&parse(lines)?, &self.flags(), &|n| self.prices.essence(n), self.prices.vaal())) }
    fn corrupt(&self) -> impl Iterator<Item = u32> + '_ { self.entries.iter().filter(|e| e.rated.verdict == Verdict::Corrupt).map(|e| e.id) }

    fn read(&mut self, reading: &Value) {
        let lines: Vec<String> = reading["lines"].as_array().into_iter().flatten().filter_map(|l| l.as_str().map(Into::into)).collect();
        let (Some(rated), Some(x), Some(y)) = (self.rate(&lines), reading["at"]["x"].as_f64(), reading["at"]["y"].as_f64()) else { return };
        let list = Arc::make_mut(&mut self.entries);
        let was = list.iter().position(|e| (e.at.0 - x).hypot(e.at.1 - y) < SAME).map(|i| list.remove(i));
        // It isn't counted anew while it's as it was.
        let id = was.filter(|w| w.rated.verdict == rated.verdict).map_or_else(|| { self.next += 1; self.next }, |w| w.id);
        list.push(Entry { id, at: (x, y), lines, rated });
        if list.len() > MOST { list.remove(0); }
    }
    /// The prices came after what they're for.
    fn rate_again(&mut self) {
        let again: Vec<Entry> = self.entries.iter().map(|e| Entry { rated: self.rate(&e.lines).unwrap_or_else(|| e.rated.clone()), ..e.clone() }).collect();
        self.entries = Arc::new(again);
    }
    /// The saved prices, as the marks have them, unless it just looked.
    fn want_prices(&mut self, cx: &mut Cx<Self>) {
        let now = cx.now();
        if self.asked.is_some_and(|a| now - a < PRICES_KEEP) || !(self.open || self.running || !self.entries.is_empty()) { return }
        self.asked = Some(now);
        let (played, book) = (cx.played().clone(), cx.prices().clone());
        let league = if book.league.is_empty() { played.league.to_string() } else { book.league.clone() };
        cx.ask_later(Lane::Aside, "market-latest", json!({ "league": league, "count": 1 }), move |said: Asked, me, cx| {
            if !cx.played().same_place(&played) { return }
            match Prices::newest(said.ok().and_then(|t| Prices::saved(&t)), Some(&book)) {
                Some(p) => { me.prices = p; me.rate_again(); cx.changed() }
                None => me.asked = None,
            }
        });
    }

    fn toggle(&mut self, cx: &mut Cx<Self>) {
        self.message = None;
        let stopping = self.running && !self.paused;
        self.stopped_in = (stopping && self.zone.kind == Some(Kind::Map)).then(|| self.zone.seed.clone());
        cx.changed();
        // What became of it comes as the scan's own event.
        cx.ask_later(Lane::Files, if stopping { "essence-scan-stop" } else { "essence-scan-start" }, Value::Null, move |said, me, cx| match value(said) {
            Ok(now) => if !stopping && now["running"] == true { cx.show(KIND) },
            Err(why) => me.failed(why, true, cx),
        });
    }
    /// `shown`: its window says so. In a map it started by itself in, only its icon does.
    fn failed(&mut self, why: String, shown: bool, cx: &mut Cx<Self>) {
        self.message = Some(why);
        cx.changed();
        if shown { cx.show(KIND) }
    }
    /// Starts and stops by itself, when the player wants that: on in a map, off in town. Only in one entered
    /// while the app runs, or the reader would be there before anybody asked for it.
    fn by_itself(&mut self, cx: &mut Cx<Self>) {
        let now = (self.zone.kind, self.zone.seed.clone(), self.auto());
        if cx.played().poe2() || self.went_by.as_ref() == Some(&now) { return }
        self.went_by = Some(now);
        let seed = Some(self.zone.seed.clone());
        match self.zone.kind {
            Some(Kind::Map) if self.auto() && self.zone.live && seed != self.stopped_in && seed != self.failed_in => {
                cx.ask_later(Lane::Files, "essence-scan-auto-start", Value::Null, move |said, me, cx| if let Err(why) = said { me.failed_in = seed; me.failed(why, false, cx) });
            }
            Some(Kind::Town | Kind::Hideout) if self.running => cx.ask_later(Lane::Files, "essence-scan-auto-stop", Value::Null, |_, _, _| ()),
            _ => {}
        }
    }
    fn look(&mut self, cx: &Cx<Self>) -> bool {
        let now = (cx.tool(KIND), woke_choices::unit(&cx.settings(), cx.played().poe2()));
        let other = now.0 != self.tool || now.1 != self.unit;
        (self.tool, self.unit) = now;
        other
    }
    fn heard(&mut self, d: &Value, cx: &mut Cx<Self>) {
        match d["type"].as_str() {
            Some("state") => {
                self.heard = true;
                (self.running, self.paused) = (d["running"] == true, d["paused"] == true);
                self.message = word(d, "message");
                self.want_prices(cx);
            }
            Some("reading") => { self.read(&d["reading"]); self.want_prices(cx) }
            Some("once") => {
                if let Some(why) = d["failed"].as_str() { self.once = None; return self.failed(why.into(), true, cx) }
                let Some(labels) = d["labels"].as_array() else { self.once = Some("Reading the screen…".into()); cx.no_tick(); return cx.changed() };
                let of = |l: &Value| self.rate(&l["lines"].as_array()?.iter().filter_map(|l| l.as_str().map(Into::into)).collect::<Vec<String>>());
                let found: Vec<Rated> = labels.iter().filter_map(of).collect();
                let corrupt = found.iter().filter(|r| r.verdict == Verdict::Corrupt).count();
                self.once = Some(if found.is_empty() { "No essence labels found on screen.".into() } else { format!("Found {} monolith{}, {corrupt} worth corrupting.", found.len(), if found.len() > 1 { "s" } else { "" }) });
                cx.tick_in(SAID);
            }
            _ => return,
        }
        cx.changed();
    }
}

impl Feature for Essences {
    const KINDS: &'static [&'static str] = &[KIND];
    type State = State;
    type Do = Do;

    fn state(&self) -> State {
        State {
            now: if self.paused { Now::Paused } else if self.running { Now::Scanning } else { Now::Off },
            message: self.message.clone(), problem: self.problem.clone(), once: self.once.clone(), entries: self.entries.clone(),
            unseen: self.corrupt().filter(|id| !self.seen.contains(id)).count() as u32,
            in_map: self.zone.kind == Some(Kind::Map),
            flags: self.flags(), auto_in_maps: self.auto(), icon_when_off: self.tool["iconWhenOff"] != false,
            hotkey: word(&self.tool, "hotkey"), once_hotkey: word(&self.tool, "onceHotkey"), title: word(&self.tool, "wmTitle"),
            prices_at: self.prices.saved, rates: self.prices.rates(self.live, self.unit),
        }
    }
    fn start(&mut self, cx: &mut Cx<Self>) {
        self.look(cx);
        cx.changed();
        cx.ask_later(Lane::Files, "essence-scan-status", Value::Null, |said, me, cx| if let Ok(now) = value(said) {
            if !me.heard { (me.running, me.paused) = (now["running"] == true, now["paused"] == true) }
            me.want_prices(cx);
            cx.changed();
        });
        cx.ask_later(Lane::Files, "ocr-check", Value::Null, |said, me, cx| if let Ok(now) = value(said) {
            me.problem = if now["ok"] == true { None } else { word(&now, "message") };
            cx.changed();
        });
    }
    fn act(&mut self, what: Do, cx: &mut Cx<Self>) {
        cx.changed();
        match what {
            Do::Open(on) => { self.open = on; if on { self.want_prices(cx) } }
            Do::Toggle => self.toggle(cx),
            Do::Once => cx.marks(&format!("{ONCE}:{}", self.tool["wmId"])),
            Do::Clear => {
                self.before = Some((std::mem::take(&mut self.entries), std::mem::take(&mut self.seen)));
                // What is under the mouse now is read anew.
                cx.ask_later(Lane::Files, "essence-scan-reread", Value::Null, |_, _, _| ());
            }
            Do::PutBack => if let Some((entries, seen)) = self.before.take() { (self.entries, self.seen) = (entries, seen) },
            Do::Seen => self.seen = self.corrupt().collect(),
        }
    }
    fn back_to(&self, cx: &Cx<Self>) -> Option<i64> { Some(cx.now() - BACK) }
    fn log(&mut self, log: Log<'_>, cx: &mut Cx<Self>) {
        let facts = Facts::of(cx.played().game);
        let moved = log.lines().iter().filter_map(|l| l.said.as_ref()).fold(false, |m, s| self.zone.hear(facts, s, log.live()) | m);
        if moved { self.by_itself(cx); cx.changed() }
    }
    fn played(&mut self, was: &Played, cx: &mut Cx<Self>) {
        if was.game != cx.played().game { *self = Essences { open: self.open, problem: self.problem.take(), next: self.next, ..Essences::default() } }
        if !was.same_place(cx.played()) { (self.asked, self.prices) = (None, Prices::default()); self.look(cx); self.want_prices(cx); cx.changed() }
    }
    fn prices(&mut self, cx: &mut Cx<Self>) {
        self.live = cx.prices().divine;
        self.asked = None;
        self.want_prices(cx);
        cx.changed();
    }
    fn settings(&mut self, cx: &mut Cx<Self>) { if self.look(cx) { self.by_itself(cx); cx.changed() } }
    fn key(&mut self, _: &str, _: i64, what: &str, cx: &mut Cx<Self>) { if what == SCAN { self.toggle(cx) } }
    fn told(&mut self, topic: &str, d: &Value, cx: &mut Cx<Self>) { if topic == topics::ESSENCE { self.heard(d, cx) } }
    fn tick(&mut self, cx: &mut Cx<Self>) { self.once = None; cx.changed() }
    /// Its key is gone too: nothing else could stop it.
    fn stop(&mut self, cx: &mut Cx<Self>) { if self.running { let _ = cx.ask("essence-scan-stop", &Value::Null); } }
}
