//! Stacked Decks as a part of the app: it counts every card the game names,
//! with no window open, ends and saves the sessions, and tells of a big hit.
//! PoE 1 only: PoE 2 has no such deck.
use crate::decks::{self, Edits, Filter, Live, Luck, Own, Past, Prices, Record, Seen, Summary};
use serde_json::{Value, json};
use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;
use woke_feature::{Cx, Feature, Lane, Log, Played, Sound};
use woke_net::prices::units::{PriceUnit, Rates};
use woke_settings::Game;

pub const KIND: &str = "woke-stacked-decks";
/// Cards come several a second: what is kept is written so long after the last.
const SAVE_MS: i64 = 2000;
/// Without prices for so long after the start, a session is saved without them.
const PRICES_MS: i64 = 3 * 60_000;
/// One that couldn't be saved is tried again.
const AGAIN_MS: i64 = 60_000;
/// With no log at all by then, none is waited for.
const LOG_MS: i64 = 20_000;
/// A card is no news any more.
const NEWS_MS: i64 = 60_000;

/// The session that goes on.
#[derive(Clone, Debug, PartialEq)]
pub struct Now { pub id: Arc<str>, pub started_at: i64, pub decks: usize, /** Cards keep coming. */ pub glow: bool, /** In sight only. */ pub summary: Option<Arc<Summary>>, pub rates: Rates }
/// A saved one, opened.
#[derive(Clone, Debug, PartialEq)]
pub struct Opened { pub id: Arc<str>, pub started_at: i64, pub ended_at: i64, pub summary: Arc<Summary>, pub rates: Rates }
#[derive(Clone, Debug, PartialEq)]
pub enum Files { Reading, Read, Failed(String) }
/// A card worth a popup. Each has a number of its own.
#[derive(Clone, Debug, PartialEq)]
pub struct Hit { pub n: u32, pub name: String, /** The how manieth deck. */ pub deck: usize, pub price: String, /** The session's, with it. */ pub result: String, /** Stays, to be put in its place. */ pub sample: bool }

/// Which of the past sessions Sessions' own tab lists, and in what.
#[derive(Clone, Debug, PartialEq)]
pub struct View { /** None: every league's. */ pub league: Option<String>, /** Only of the last so many days. */ pub days: Option<i64>, /** In divines, else as the player picked. */ pub div: bool }
impl View { fn has(&self, r: &Record, now: i64) -> bool { self.league.as_ref().is_none_or(|l| r.league == *l) && self.days.is_none_or(|d| r.ended_at >= now - d * 86_400_000) } }
/// Where past sessions are listed: each place has its own list, and its own session open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place { Window, Sessions }
/// What that place shows.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shelf { pub past: Option<Arc<Past>>, pub open: Option<Opened> }

#[derive(Clone, Debug, PartialEq)]
pub struct Shown {
    pub poe2: bool,
    pub rates: Rates,
    /// When the prices were loaded.
    pub at: Option<f64>,
    pub now: Option<Now>,
    pub files: Files,
    /// How many are saved.
    pub saved: usize,
    /// The window's own.
    pub past: Option<Arc<Past>>,
    pub open: Option<Opened>,
    /// Sessions' tab, while it's in sight.
    pub view: Option<View>,
    pub tab: Shelf,
    pub own: Option<Own>,
    /// A Stacked Deck, now.
    pub deck: Option<f64>,
    pub filter: Filter,
    pub popup: bool,
    /// The cheap cards' line is unfolded, in the window and on the card.
    pub cheap: bool,
    pub hit: Option<Arc<Hit>>,
    /// Something to say, by its number: a file couldn't be written.
    pub note: Option<(u32, String)>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Do {
    /// Its window came into sight, or went.
    Look(bool),
    /// Its dock card opened, or closed.
    Card(bool),
    /// The past sessions are the open tab, or not.
    Past(bool),
    /// Sessions' tab came into sight or lists others, or went.
    Tab(Option<View>),
    /// One of them, or back to the list.
    Open(Place, Option<Arc<str>>),
    /// The next card starts a new session.
    New,
    /// The player's price of a card, in a session that goes on or a saved one. None: poe.ninja's.
    Price(Arc<str>, Arc<str>, Option<f64>),
    Out(Arc<str>, Arc<str>, bool),
    /// Whether the cheap cards count.
    Count(bool),
    /// Undo: `Back`.
    Remove(Arc<str>),
    Back(Arc<str>),
    /// Reads the saved ones again.
    Read,
    /// The cheap cards' line unfolded, or folded.
    Cheap(bool),
    /// The popup's sample is up, or gone.
    Place(bool),
}

/// A card nobody was told of yet.
struct Fresh { name: String, deck: usize, at: i64 }

pub struct Decks {
    started: i64,
    look: bool,
    card: bool,
    past: bool,
    view: Option<View>,
    /// By place.
    open: [Option<Arc<str>>; 2],
    poe2: bool,
    tool: Value,
    rates: Rates,
    prices: Prices,
    session: Option<Live>,
    ended: Vec<Live>,
    seen: Seen,
    save_at: Option<i64>,
    /// The log from before was read.
    caught_up: bool,
    again_at: i64,
    /// Told of once that they couldn't be saved.
    failed: HashSet<String>,
    records: Vec<Record>,
    files: Option<Files>,
    /// Removed here, for Undo.
    gone: Vec<Record>,
    fresh: Vec<Fresh>,
    count: u32,
    hit: Option<Arc<Hit>>,
    note: Option<(u32, String)>,
    // ---- worked out for what is in sight ----
    summary: Option<Arc<Summary>>,
    luck: Option<((String, usize, u64, usize), Option<Luck>)>,
    shelves: [Shelf; 2],
    own: Option<Own>,
}
impl Default for Decks {
    fn default() -> Self {
        Decks {
            started: 0, look: false, card: false, past: false, view: None, open: [None, None], poe2: false, tool: Value::Null, rates: Rates::default(), prices: Prices::default(), session: None, ended: vec![], seen: Seen::default(), save_at: None, caught_up: false, again_at: 0,
            failed: HashSet::new(), records: vec![], files: None, gone: vec![], fresh: vec![], count: 0, hit: None, note: None, summary: None, luck: None, shelves: Default::default(), own: None,
        }
    }
}

impl Decks {
    fn read(&mut self, cx: &Cx<Self>) {
        self.tool = cx.tool(KIND);
        self.rates.pick = woke_choices::unit(&cx.settings(), self.poe2);
    }
    fn take_prices(&mut self, cx: &Cx<Self>) {
        let book = cx.prices();
        if book.updated_at.is_none() || self.poe2 { self.prices = Prices::default() } else if !self.prices.is(book) { self.prices = Prices::new(book) }
        self.rates.divine = self.prices.divine;
        self.luck = None;
    }
    fn soon(&mut self, cx: &Cx<Self>) { self.save_at = Some(cx.now() + SAVE_MS) }
    fn write(&mut self, cx: &Cx<Self>) {
        if self.save_at.take().is_none() { return }
        cx.change_tool(KIND, |w| {
            w["session"] = json!(self.session);
            w["seenUntil"] = json!(self.seen.until);
            w["seenLines"] = json!(self.seen.lines);
            w["ended"] = json!(self.ended);
        });
    }
    /// At this divine; with none known yet divines are the ones of now, when they're picked.
    fn rates_at(&self, divine: Option<f64>) -> Rates { Rates { divine: divine.or(self.rates.divine.filter(|_| self.rates.pick == PriceUnit::Divine)), ..self.rates } }
    fn say(&mut self, text: String) { self.count += 1; self.note = Some((self.count, text)) }

    // ---- the session ----

    fn finish(&mut self, cx: &mut Cx<Self>) {
        if let Some(s) = self.session.take().filter(|s| !s.draws.is_empty()) { self.ended.push(s) }
        self.fresh.clear();
        self.soon(cx);
        self.save_ended(cx);
    }
    /// Into the past ones, once the prices and the league are known.
    fn save_ended(&mut self, cx: &mut Cx<Self>) {
        let now = cx.now();
        if self.ended.is_empty() || self.poe2 || now < self.again_at { return }
        let league = cx.played().league.clone();
        if (!self.prices.ready() || league.is_empty()) && now - self.started < PRICES_MS { return }
        self.soon(cx);
        for s in std::mem::take(&mut self.ended) {
            // In the list since it failed, and maybe changed or removed there.
            let known = self.records.iter().find(|r| r.id == s.id).cloned();
            if known.is_none() && self.failed.contains(&s.id) { continue }
            let r = known.unwrap_or_else(|| s.record(&league, &self.prices));
            self.keep(cx, r, move |e, me, cx| {
                me.again_at = cx.now() + AGAIN_MS;
                if me.failed.insert(s.id.clone()) { me.say(format!("Couldn't save the deck session: {e}")) }
                me.ended.push(s);
                me.soon(cx);
            });
        }
    }
    /// In the list at once, then in its file. PoE 1's, whatever is played by then.
    fn keep(&mut self, cx: &mut Cx<Self>, r: Record, failed: impl FnOnce(String, &mut Self, &mut Cx<Self>) + Send + 'static) {
        self.gone.retain(|g| g.id != r.id);
        self.records.retain(|o| o.id != r.id);
        let file = json!({ "session": r });
        let at = self.records.partition_point(|o| o.ended_at >= r.ended_at);
        self.records.insert(at, r);
        cx.ask_later_in(Game::Poe1, Lane::Files, "deck-sessions-save", file, |said, me, cx| if let Err(e) = said { failed(e, me, cx); me.look_again(cx) });
    }
    fn load(&mut self, cx: &mut Cx<Self>) {
        if self.poe2 || !matches!(self.files, None | Some(Files::Failed(_))) { return }
        self.files = Some(Files::Reading);
        cx.ask_later_in(Game::Poe1, Lane::Files, "deck-sessions-list", json!({}), |said, me, cx| {
            me.files = Some(match said.and_then(|t| decks::records(&t)) {
                Ok(l) => {
                    // What was saved or removed meanwhile is newer.
                    let here: HashSet<String> = me.records.iter().chain(&me.gone).map(|r| r.id.clone()).collect();
                    me.records.extend(l.into_iter().filter(|r| !here.contains(&r.id)));
                    me.records.sort_by_key(|r| std::cmp::Reverse(r.ended_at));
                    Files::Read
                }
                Err(e) => Files::Failed(e),
            });
            me.luck = None;
            me.look_again(cx);
        });
    }
    /// Of the session that goes on, or of a saved one.
    fn edit(&mut self, cx: &mut Cx<Self>, id: &str, f: impl FnOnce(&mut Edits)) {
        if let Some(s) = self.session.as_mut().filter(|s| s.id == id) { f(&mut s.edits); self.soon(cx) }
        else if let Some(mut r) = self.records.iter().find(|r| r.id == id).cloned() { f(&mut r.edits); self.keep(cx, r, |e, me, _| me.say(format!("Couldn't save it: {e}"))) }
    }

    // ---- big hits ----

    fn check_fresh(&mut self, cx: &mut Cx<Self>) {
        let now = cx.now();
        self.fresh.retain(|f| now - f.at < NEWS_MS);
        if !self.prices.ready() { return }
        let Some(s) = &self.session else { return };
        let (divine, least) = (s.divine.or(self.prices.divine), self.tool["hitDiv"].as_f64().unwrap_or(0.));
        let mut best: Option<(Fresh, f64)> = None;
        for f in self.fresh.drain(..) {
            let price = self.prices.price(&f.name);
            if let Some(c) = price.filter(|_| decks::big(price, divine, least)) && best.as_ref().is_none_or(|b| c > b.1) { best = Some((f, c)) }
        }
        let Some((f, chaos)) = best else { return };
        let deck = s.deck_chaos.or(self.prices.deck);
        let result = decks::totals(&s.draws, &self.prices, deck, Some(Filter::read(&self.tool)), &|_| false, &s.edits).result;
        let rates = self.rates_at(divine);
        if self.tool["hitPopup"] == true { self.show(Some((f.name, f.deck, rates.price(chaos), result.map_or("—".into(), |r| decks::signed(r, |c| rates.price(c))), false)), cx) }
        else if self.hit.as_ref().is_some_and(|h| h.sample) { self.show(None, cx) }
        if self.tool["hitSound"] == true { cx.sound(Sound::BigCard) }
    }
    fn show(&mut self, hit: Option<(String, usize, String, String, bool)>, cx: &Cx<Self>) {
        self.count += 1;
        let n = self.count;
        self.hit = hit.map(|(name, deck, price, result, sample)| Arc::new(Hit { n, name, deck, price, result, sample }));
        cx.over(json!({ "kind": "deck-hit", "hit": self.hit.as_ref().map(|h| json!({ "name": h.name, "deck": h.deck, "chaosText": h.price, "resultText": h.result, "sample": h.sample })) }));
    }

    // ---- what is in sight ----

    fn look_again(&mut self, cx: &mut Cx<Self>) {
        cx.changed();
        (self.summary, self.shelves, self.own) = (None, Default::default(), None);
        self.wake(cx);
        if self.poe2 || !(self.look || self.card || self.view.is_some()) { return }
        let filter = Filter::read(&self.tool);
        if let Some(s) = self.session.as_ref().filter(|_| self.card || self.look && !self.past) {
            let luck = if self.look {
                let got = decks::totals(&s.draws, &self.prices, None, None, &|_| false, &s.edits).got;
                let key = (s.id.clone(), s.draws.len(), got.to_bits(), self.records.len());
                if self.luck.as_ref().is_none_or(|l| l.0 != key) { self.luck = Some((key, decks::luck(s.draws.len(), got, &s.id, |n| self.prices.price(n), decks::own(self.records.iter().filter(|r| r.id != s.id), |n| self.prices.price(n))))) }
                self.luck.as_ref().and_then(|l| l.1)
            } else { None };
            let rates = self.rates_at(s.divine.or(self.prices.divine));
            self.summary = Some(Arc::new(decks::summary(&s.draws, &self.prices, s.deck_chaos.or(self.prices.deck), filter, &s.edits, luck, &|c| rates.price(c))));
        }
        let (all, now) = (View { league: None, days: None, div: false }, cx.now());
        let views = [Some(&all).filter(|_| self.look && self.past), self.view.as_ref()];
        for (i, view) in views.into_iter().enumerate() {
            let Some(view) = view else { continue };
            if let Some(r) = self.open[i].as_ref().and_then(|id| self.records.iter().find(|r| *r.id == **id)) {
                let rates = self.rates_at(r.divine);
                self.shelves[i].open = Some(Opened { id: r.id.as_str().into(), started_at: r.started_at, ended_at: r.ended_at, summary: Arc::new(decks::opened(r, &self.records, &self.prices, filter, &|c| rates.price(c))), rates });
            } else {
                self.shelves[i].past = Some(Arc::new(decks::past(self.records.iter().filter(|r| view.has(r, now)), &self.prices, filter, &self.rates, view.div)));
                if self.own.is_none() { self.own = decks::own(self.records.iter(), |n| self.prices.price(n)) }
            }
        }
    }
    /// The one time something is to be done next.
    fn wake(&mut self, cx: &mut Cx<Self>) {
        cx.no_tick();
        let now = cx.now();
        let mut at: Vec<i64> = self.save_at.into_iter().collect();
        if !self.poe2 {
            if let Some(s) = &self.session {
                if now - s.last_at < decks::GLOW_MS { at.push(s.last_at + decks::GLOW_MS) }
                at.push((s.last_at + decks::QUIET_MS).max(if self.caught_up { 0 } else { self.started + LOG_MS }));
            }
            if !self.ended.is_empty() { at.push(if self.prices.ready() && !cx.played().league.is_empty() { self.again_at } else { self.again_at.max(self.started + PRICES_MS) }) }
        }
        if let Some(next) = at.into_iter().min() { cx.tick_in(Duration::from_millis((next - now).max(0) as u64 + 1)) }
    }
}

impl Feature for Decks {
    const KINDS: &'static [&'static str] = &[KIND];
    type State = Shown;
    type Do = Do;

    fn state(&self) -> Shown {
        let glow = |s: &Live| woke_base::time::now_ms() - s.last_at < decks::GLOW_MS;
        Shown {
            poe2: self.poe2, rates: self.rates, at: self.prices.at(), files: self.files.clone().unwrap_or(Files::Reading), saved: self.records.len(), past: self.shelves[0].past.clone(), open: self.shelves[0].open.clone(), view: self.view.clone(), tab: self.shelves[1].clone(), own: self.own, deck: self.prices.deck,
            now: self.session.as_ref().filter(|_| !self.poe2).map(|s| Now { id: s.id.as_str().into(), started_at: s.started_at, decks: s.draws.len(), glow: glow(s), summary: self.summary.clone(), rates: self.rates_at(s.divine.or(self.prices.divine)) }),
            filter: Filter::read(&self.tool), popup: self.tool["hitPopup"] == true, cheap: self.tool["cheapOpen"] == true, hit: self.hit.clone(), note: self.note.clone(),
        }
    }
    fn start(&mut self, cx: &mut Cx<Self>) {
        self.started = cx.now();
        self.poe2 = cx.played().poe2();
        self.read(cx);
        self.session = serde_json::from_value(self.tool["session"].clone()).ok();
        self.ended = self.tool["ended"].as_array().into_iter().flatten().filter_map(|s| serde_json::from_value(s.clone()).ok()).collect();
        self.seen = Seen::read(&self.tool);
        // What the log has from before the tool was there isn't counted.
        if self.seen.until.is_none() { self.seen.until = Some(self.started); self.soon(cx) }
        self.take_prices(cx);
        self.look_again(cx);
    }
    fn back_to(&self, cx: &Cx<Self>) -> Option<i64> { self.seen.back_to(cx.now()).filter(|_| !self.poe2) }
    fn log(&mut self, log: Log<'_>, cx: &mut Cx<Self>) {
        if self.poe2 { return }
        let first = !log.live() && !std::mem::replace(&mut self.caught_up, true);
        let (now, mut any) = (cx.now(), false);
        for l in log.lines() {
            let Some(name) = decks::card(&l.text) else { continue };
            if !self.seen.count(&l.text, l.written.unwrap_or(l.at), log.live()) { continue }
            if self.session.as_ref().is_some_and(|s| s.over(l.at)) { self.finish(cx) }
            let (deck, divine) = (self.prices.deck, self.prices.divine);
            let s = self.session.get_or_insert_with(|| Live::begin(l.at, &cx.played().league, deck, divine));
            s.draws.push(name.into());
            s.last_at = s.last_at.max(l.at);
            any = true;
            // One read back is news when it was just written: the app was only starting anew.
            if log.live() || l.at >= self.started && now - l.at < NEWS_MS { self.fresh.push(Fresh { name: name.into(), deck: s.draws.len(), at: now }) }
        }
        if any { self.soon(cx); self.check_fresh(cx) }
        if any || first { self.tick(cx) }
    }
    fn played(&mut self, _: &Played, cx: &mut Cx<Self>) {
        self.write(cx);
        let poe2 = cx.played().poe2();
        // The other game's log says nothing of this one's: what was drawn meanwhile is read back.
        if poe2 != self.poe2 { self.caught_up = false; self.started = cx.now(); self.fresh.clear() }
        self.poe2 = poe2;
        self.read(cx);
        self.take_prices(cx);
        self.load_if_seen(cx);
        self.look_again(cx);
    }
    fn prices(&mut self, cx: &mut Cx<Self>) {
        self.take_prices(cx);
        // They came after the session began: they're its prices.
        if let Some(s) = self.session.as_mut().filter(|s| s.deck_chaos.is_none() && self.prices.deck.is_some() || s.divine.is_none() && self.prices.divine.is_some()) {
            s.deck_chaos = s.deck_chaos.or(self.prices.deck);
            s.divine = s.divine.or(self.prices.divine);
            self.soon(cx);
        }
        self.check_fresh(cx);
        self.tick(cx);
    }
    fn settings(&mut self, cx: &mut Cx<Self>) {
        let was = (Filter::read(&self.tool), self.rates.pick, self.tool["hitPopup"].clone());
        self.read(cx);
        if was != (Filter::read(&self.tool), self.rates.pick, self.tool["hitPopup"].clone()) { self.look_again(cx) }
    }
    fn act(&mut self, what: Do, cx: &mut Cx<Self>) {
        match what {
            Do::Look(on) => {
                self.look = on;
                self.load_if_seen(cx)
            }
            Do::Card(on) => self.card = on,
            Do::Past(on) => self.past = on,
            Do::Tab(view) => {
                self.view = view;
                self.load_if_seen(cx)
            }
            Do::Open(place, id) => self.open[place as usize] = id,
            Do::New => { self.finish(cx); self.write(cx) }
            Do::Price(id, name, each) => self.edit(cx, &id, |e| decks::edit(e, &name, |e| e.each = each)),
            Do::Out(id, name, out) => self.edit(cx, &id, |e| decks::edit(e, &name, |e| e.out = out)),
            Do::Count(on) => { self.tool["countCheap"] = on.into(); cx.change_tool(KIND, |w| w["countCheap"] = on.into()) }
            Do::Cheap(on) => { self.tool["cheapOpen"] = on.into(); cx.change_tool(KIND, |w| w["cheapOpen"] = on.into()) }
            Do::Remove(id) => if let Some(at) = self.records.iter().position(|r| *r.id == *id) {
                for open in &mut self.open { if open.as_ref() == Some(&id) { *open = None } }
                self.gone.push(self.records.remove(at));
                cx.ask_later_in(Game::Poe1, Lane::Files, "deck-sessions-delete", json!({ "id": &*id }), |said, me, cx| if let Err(e) = said { me.say(format!("Couldn't delete it: {e}")); cx.changed() });
            },
            Do::Back(id) => if let Some(r) = self.gone.iter().find(|r| *r.id == *id).cloned() { self.keep(cx, r, |e, me, _| me.say(format!("Couldn't save it: {e}"))) },
            Do::Read => self.load(cx),
            Do::Place(true) => { let rates = self.rates_at(self.session.as_ref().and_then(|s| s.divine).or(self.prices.divine)); self.show(Some(("The Doctor".into(), 1, rates.price(900.), "—".into(), true)), cx) }
            Do::Place(false) => if self.hit.as_ref().is_some_and(|h| h.sample) { self.show(None, cx) },
        }
        self.look_again(cx);
    }
    fn tick(&mut self, cx: &mut Cx<Self>) {
        let now = cx.now();
        if !self.poe2 {
            if (self.caught_up || now - self.started >= LOG_MS) && self.session.as_ref().is_some_and(|s| s.over(now)) { self.finish(cx) }
            self.save_ended(cx);
        }
        if self.save_at.is_some_and(|at| at <= now) { self.write(cx) }
        self.look_again(cx);
    }
    fn stop(&mut self, cx: &mut Cx<Self>) {
        if self.hit.as_ref().is_some_and(|h| h.sample) { self.show(None, cx) }
        self.write(cx)
    }
}
impl Decks {
    fn load_if_seen(&mut self, cx: &mut Cx<Self>) { if (self.look || self.view.is_some()) && self.files.is_none() { self.load(cx) } }
}
