//! Map mods as a part of the app that works with no window open (SHARED.md): it
//! fills in and changes its settings, keeps the text the paste key types, and
//! reads the map you copied for its card. Everything the window shows is in `Shown`.
use crate::bonus::Bonuses;
use crate::card::{self, MapCard, WaystoneCard};
use crate::entry::{self, Entry, Old, options_at, ratings_at};
use crate::library;
use crate::lists::Lists;
use crate::plan::{self, Counts, Texts, Ticked};
use crate::poe2::plan as plan2;
use crate::poe2::trials::{self, Danger, Trials};
use crate::search::{Ground, Number, of_profile, of_waystones};
use crate::tablets::{Level, Light, of_tablets};
use crate::token::{Min, Search};
use serde_json::{Value, json};
use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;
use woke_core::{Game, GameData};
use woke_feature::{Cx, Feature, Played, topics};
use woke_price::maps::check::{self, heist_rows, is_map_like};
use woke_price::maps::poe2::{Facts, Remnants, Tab, WaystoneMods, expedition, is_expedition};
use woke_price::maps::settings::{Mode, Rating};
use woke_price::maps::shared;
use woke_settings::Settings;

pub const KIND: &str = shared::KIND;
/// The card of the map you copied: a window of its own.
pub const CARD: &str = "woke-map-check";
/// Nobody looked for so long: the lists go, and are read again when they're needed.
const REST: Duration = Duration::from_secs(60);
/// The first look at the paste key's text, once the app has started: newer data can have changed it.
const FIRST: Duration = Duration::from_secs(8);

/// A game's lists, as long as they are needed.
pub struct Book { pub data: GameData, pub of: Of }
pub enum Of { One(Box<One>), Two(Box<Two>) }
pub struct One { pub lists: Lists, ground: Ground, /** None: the file couldn't be read. */ pub bonuses: Option<Bonuses>, universe: Vec<String> }
pub struct Two { pub mods: Option<WaystoneMods>, pub remnants: Option<Remnants>, pub trials: Option<Trials> }
impl Book {
    pub fn read(public: &std::path::Path, poe2: bool) -> Result<Book, String> {
        let data = GameData::load(public, if poe2 { Game::Poe2 } else { Game::Poe1 }).map_err(|e| e.to_string())?;
        let file = |name: &str| std::fs::read(public.join("data").join(name)).ok();
        let of = if poe2 {
            Of::Two(Box::new(Two { mods: file("poe2/waystone-mods.json").and_then(|f| WaystoneMods::read(&f).ok()), remnants: file("poe2/expedition-mods.json").and_then(|f| Remnants::read(&f).ok()), trials: file("poe2/trials.json").and_then(|f| Trials::read(&f).ok()) }))
        } else {
            let lists = Lists::new(&data);
            let bonuses = file("map-bonuses.json").and_then(|f| Bonuses::read(&f).ok());
            Of::One(Box::new(One { ground: Ground::new(&lists), universe: bonuses.as_ref().map(|b| plan::universe(b, &lists)).unwrap_or_default(), lists, bonuses }))
        };
        Ok(Book { data, of })
    }
    pub fn poe2(&self) -> bool { matches!(self.of, Of::Two(_)) }
    pub fn one(&self) -> Option<&One> { if let Of::One(b) = &self.of { Some(b) } else { None } }
    pub fn two(&self) -> Option<&Two> { if let Of::Two(b) = &self.of { Some(b) } else { None } }
    fn whole(&self) -> bool { match &self.of { Of::One(b) => b.bonuses.is_some(), Of::Two(b) => b.mods.is_some() && b.remnants.is_some() && b.trials.is_some() } }
}

/// A tab with a stash search of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum List { Maps, Heist, Charts, Waystones, Tablets }
impl List {
    pub const POE1: [List; 3] = [List::Maps, List::Heist, List::Charts];
    pub const POE2: [List; 2] = [List::Waystones, List::Tablets];
    pub fn mode(self) -> Mode { match self { List::Heist => Mode::Heist, List::Charts => Mode::Charts, _ => Mode::Maps } }
    /// PoE 2's, as the settings name it.
    fn key(self) -> &'static str { if self == List::Tablets { "tablet" } else { "waystone" } }
    pub fn poe2(self) -> bool { matches!(self, List::Waystones | List::Tablets) }
}
/// The Planner's tab, worked out.
#[derive(Clone, Debug, PartialEq)]
pub struct Planned {
    pub rows: Vec<plan::Row>, pub ticked: Ticked,
    /// PoE 2: neither counted nor avoided until they're ticked or unticked.
    pub left: HashSet<String>,
    pub counts: Counts, pub total: f64, /** PoE 2's lowest tier. */ pub tier: f64,
    pub goal: Goal,
    pub problem: Option<String>, pub search: plan::Search,
    /// What the trade site is asked, and the ticked mods it has no filter for.
    pub trade: Option<Value>, pub no_stat: Vec<String>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Goal { One(plan::Goal), Two(crate::poe2::Reward) }

#[derive(Clone, Debug)]
pub enum Card { Map(MapCard), Waystone(WaystoneCard), Expedition { name: String, facts: Facts }, /** Why there is nothing to show. */ Nothing(&'static str) }
#[derive(Clone, Debug, PartialEq)]
pub struct Note { pub n: u32, pub text: String }

pub struct Shown {
    pub poe2: bool,
    /// None: never set up.
    pub entry: Option<Arc<Entry>>,
    /// None while it's read.
    pub book: Option<Arc<Book>>,
    /// It couldn't be read, not even in part.
    pub failed: bool,
    searches: Vec<Arc<Search>>,
    pub plan: Option<Arc<Planned>>,
    pub card: Option<Arc<Card>>,
    pub note: Option<Note>,
    /// The presets are unfolded.
    pub presets: bool,
    /// The Regex library's saved searches, for the box that saves one.
    pub settings: Arc<Value>,
}
impl Shown {
    pub fn search(&self, of: List) -> Option<&Arc<Search>> { self.searches.get(if of.poe2() { of as usize - 3 } else { of as usize }).filter(|_| of.poe2() == self.poe2) }
}

/// A number of the Planner's "must have".
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Count { Need, Pre, Suf, Total, Tier }
#[derive(Clone, Debug, PartialEq)]
pub enum Do {
    /// The window, or the card, came into sight or went.
    Window(bool), Card(bool),
    Rate(List, Vec<String>, Rating),
    /// How much you want a tablet mod, and from which level on the search lights one up.
    Level(String, Level), Light(Light),
    /// The presets, all of them or only those in use.
    Fold(bool),
    /// One of the card's mods.
    RateCard(String, Rating),
    Remnant(String, Rating),
    Trial(String, Danger),
    /// `None` takes it off.
    Min(Min, Option<f64>), Number(Number, Option<f64>),
    Any(bool), HideT17(bool), Weight(&'static str, f64),
    /// Light up what to skip.
    Bad(List, bool), Trim(List, bool),
    Profile(u32),
    PlanGoal(Goal), PlanTick(String), PlanReset, PlanCount(Count, f64),
    /// PoE 2's tab, a tablet's type and what to juice for.
    Tab(&'static str), Tablet(Option<String>), Juice(&'static str),
    Paste(String), Trade,
    Save { name: String, text: String, folder: &'static str }, Rename { text: String, name: String }, Overwrite(library::Entry, String),
    /// What a saved tablet search was made of, to open it with again.
    Made(String, Value),
    /// The lists once more, after they couldn't be read.
    Again,
    /// From the card to the window.
    ToWindow { rewards: bool },
}

/// Where today's page keeps whether the presets are unfolded, in what was brought over from it, by game: "1" or "0".
pub const FOLDS: [&str; 2] = ["woke.fold.map-regex.quick", "woke.fold.poe2-map-mods.presets"];
/// What the page kept under a name.
pub type Before = Box<dyn Fn(&str) -> Option<String> + Send + Sync>;

pub struct MapMods {
    /// Whether the presets stood open in the app you had, asked once a game: it counts until you fold them here.
    before: Before, open_before: [Option<bool>; 2],
    poe2: bool,
    entry: Option<Arc<Entry>>,
    book: Option<Arc<Book>>, failed: bool,
    /// The Planner's texts, for the lists in use.
    texts: Texts,
    searches: Vec<Arc<Search>>, plan: Option<Arc<Planned>>,
    /// What the player copied, and its card.
    copied: Option<String>, card: Option<Arc<Card>>,
    note: Option<Note>, notes: u32,
    window: bool, card_seen: bool,
    /// The card's anchor and size, as last seen: another anchor at the same size, and the player moved it.
    card_at: Option<CardAt>,
    settings: Arc<Value>,
    /// The paste key's text was made of other ratings, or of older lists.
    stale: bool,
    /// `FIRST`, or shorter in tests.
    first: Duration,
}
impl Default for MapMods { fn default() -> MapMods { MapMods::new() } }

/// A change to the ratings' profile in use.
fn active(w: &mut Value, change: impl FnOnce(&mut Value)) { if let Some(id) = w["activeProfile"].as_u64().and_then(|n| u32::try_from(n).ok()) { entry::on_profile(w, id, change) } }
fn put_number(at: &mut Value, key: &str, n: Option<f64>) {
    if !at.is_object() { *at = json!({}) }
    match n.filter(|n| *n > 0.) { Some(n) => at[key] = whole(n), None => { if let Some(o) = at.as_object_mut() { o.shift_remove(key); } } }
}
fn whole(n: f64) -> Value { json!(n as i64) }
/// The tool's entry, made if there is none, as the price check makes it.
fn placed(settings: &mut Value, game: woke_settings::Game, kind: &str) -> i64 {
    let mut s = Settings::new(game, settings.take());
    let id = s.place(kind);
    *settings = s.value;
    id
}

impl MapMods {
    pub fn new() -> MapMods { MapMods::after(Box::new(|_| None)) }
    pub fn after(before: Before) -> MapMods { MapMods { before, open_before: [None; 2], poe2: false, entry: None, book: None, failed: false, texts: Texts::default(), searches: vec![], plan: None, copied: None, card: None, note: None, notes: 0, window: false, card_seen: false, card_at: None, settings: Arc::default(), stale: false, first: FIRST } }
    #[doc(hidden)]
    pub fn first(mut self, first: Duration) -> MapMods { self.first = first; self }
    fn retry(&mut self) { if self.failed || self.book.as_ref().is_some_and(|b| !b.whole()) { self.forget() } }
    fn kept(&mut self, text: &str, cx: &mut Cx<Self>) { self.settings = cx.settings(); self.say(text); cx.changed() }
    fn ask_before(&mut self) {
        let g = usize::from(self.poe2);
        if self.window && self.open_before[g].is_none() { self.open_before[g] = Some((self.before)(FOLDS[g]).as_deref() == Some("1")) }
    }
    fn presets(&self) -> bool {
        let kept = self.entry.as_ref().and_then(|e| if self.poe2 { &e.raw["poe2"]["presetsOpen"] } else { &e.raw["presetsOpen"] }.as_bool());
        kept.or(self.open_before[usize::from(self.poe2)]).unwrap_or(false)
    }
    fn needed(&self) -> bool { self.window || self.card_seen }
    fn book(&mut self, cx: &Cx<Self>) -> Option<Arc<Book>> {
        if self.book.is_none() && !self.failed {
            match Book::read(&cx.data_root(), self.poe2) {
                Ok(b) => self.book = Some(Arc::new(b)),
                Err(e) => { cx.log(&format!("map mods: the lists couldn't be read: {e}")); self.failed = true }
            }
        }
        self.book.clone()
    }
    fn forget(&mut self) { (self.book, self.failed, self.texts, self.searches, self.plan) = (None, false, Texts::default(), vec![], None) }
    /// The settings as they are, filled in where an older version or a player's own hand left something out.
    fn take(&mut self, cx: &mut Cx<Self>) {
        let raw = cx.tool(KIND);
        if !shared::is_set_up(&raw) && (raw.is_null() || raw["wmFlags"][0] == "uninitialized") { self.entry = None; return }
        let mut w = raw.clone();
        // What an older version had rated: told apart by PoE 1's lists.
        let old = (!self.poe2 && !entry::truthy(&w["aptImportedFinal"])).then(|| self.book(cx)).flatten();
        let check = cx.tool("item-check");
        entry::fill(&mut w, old.as_ref().map(|b| Old { check: &check, heist: heist_rows(&b.data) }).as_ref());
        if self.poe2 { entry::fill_poe2(&mut w) }
        if w != raw {
            // On what is there by then: someone else may have changed it.
            cx.change_tool(KIND, |at| {
                entry::fill(at, old.as_ref().map(|b| Old { check: &check, heist: heist_rows(&b.data) }).as_ref());
                if self.poe2 { entry::fill_poe2(at) }
            });
        }
        if self.entry.as_ref().is_none_or(|e| e.raw != w) { self.entry = Entry::new(w).map(Arc::new) }
    }
    /// Everything made of the ratings. The paste key's text is kept, whoever changed them.
    fn work(&mut self, cx: &mut Cx<Self>) {
        self.stale = false;
        let Some(own) = self.entry.clone() else { (self.searches, self.plan) = (vec![], None); return };
        let Some(book) = self.book(cx) else { return };
        let mut paste: Vec<(&'static str, String)> = vec![];
        match &book.of {
            Of::One(b) => {
                self.searches = List::POE1.iter().map(|l| Arc::new(of_profile(&book.data, &b.lists, &b.ground, l.mode(), own.set.profile().ratings(l.mode()), &own.options(l.mode())))).collect();
                paste.push(("", self.searches[0].text.clone()));
                self.plan = b.bonuses.as_ref().filter(|_| self.window).map(|all| Arc::new(self.plan_one(&own, b, all)));
            }
            // With no list a mod has no text of its own: what is there stays.
            Of::Two(b) => if let Some(mods) = &b.mods {
                let set = &own.set.poe2;
                let waystones = of_waystones(&mods.waystone.mods, false, &set.waystone.ratings, own.bad("waystone"), own.trim("waystone"), &own.numbers());
                self.searches = vec![Arc::new(waystones), Arc::new(of_tablets(&mods.tablet.mods, &own.tablet(), own.trim("tablet")))];
                paste.extend(List::POE2.iter().zip(&self.searches).map(|(l, s)| (l.key(), s.text.clone())));
                self.plan = self.window.then(|| Arc::new(self.plan_two(&own, &book.data, mods)));
            },
        }
        let old = |key: &str| if key.is_empty() { &own.raw["regexText"] } else { &own.raw["poe2"]["regexText"][key] };
        if paste.iter().any(|(k, t)| old(k) != t.as_str()) {
            cx.change_tool(KIND, |w| for (k, t) in paste { if k.is_empty() { w["regexText"] = t.into() } else { w["poe2"]["regexText"][k] = t.into() } });
            self.take(cx);
        }
    }
    fn plan_one(&self, own: &Entry, b: &One, all: &Bonuses) -> Planned {
        let p = own.plan();
        let ratings = own.set.profile().ratings(Mode::Maps);
        let rows = plan::rows(all, &b.lists, p.goal);
        let ticked: Ticked = rows.iter().filter(|r| plan::is_ticked(r, &p.counts, ratings)).map(|r| r.key.clone()).collect();
        let avoid = plan::rated_avoid(all, &b.lists, &rows, ratings);
        Planned {
            problem: plan::problem(&rows, &ticked, &p.counts), search: plan::stash_t17(&rows, &ticked, &p, &avoid, &b.universe, &b.lists.names, &self.texts), trade: plan::trade_t17(&rows, &ticked, &p, &avoid),
            rows, ticked, left: HashSet::new(), counts: p.counts, total: p.total, tier: 0., goal: Goal::One(p.goal), no_stat: vec![],
        }
    }
    fn plan_two(&self, own: &Entry, data: &GameData, mods: &WaystoneMods) -> Planned {
        let p = plan2::Plan::read(&own.raw["poe2"]["planner"]);
        let ratings = &own.set.poe2.waystone.ratings;
        let mut rows = plan2::rows(&mods.waystone.mods, p.goal);
        let mut avoid = plan2::rated_avoid(&mods.waystone.mods, &rows, ratings);
        for r in rows.iter_mut().chain(&mut avoid) { r.trade = plan2::trade_id(data, &mods.waystone.mods[r.at]) }
        let t = plan2::ticks(&rows, &p, ratings, &mods.waystone.mods, &avoid, &self.texts);
        Planned {
            problem: plan::problem(&t.seen, &t.ticked, &p.counts), search: plan2::stash_waystones(&t.seen, &t.ticked, &p, &mods.waystone.mods, &avoid, &self.texts), trade: plan2::trade_waystones(&t.seen, &t.ticked, &p, &avoid),
            no_stat: t.seen.iter().filter(|r| t.ticked.contains(&r.key) && r.trade.is_none()).map(|r| r.key.clone()).collect(),
            rows, ticked: t.ticked, left: t.left, counts: p.counts, total: p.total, tier: p.tier, goal: Goal::Two(p.goal),
        }
    }
    /// The card of what was copied, by the ratings as they are now.
    fn read_card(&mut self, cx: &mut Cx<Self>) {
        let (Some(text), Some(own)) = (self.copied.clone(), self.entry.clone()) else { return };
        let book = self.book(cx);
        self.card = Some(Arc::new(match book.as_deref() {
            None => Card::Nothing("Couldn't load the item data. Press the key again to retry."),
            Some(b) => read(&text, b, &own),
        }));
    }
    /// The key was pressed on an item: its card comes up beside the panel the item isn't under.
    fn press(&mut self, told: &Value, cx: &mut Cx<Self>) {
        let game = cx.played().game;
        let mut set_up = false;
        self.see_card(cx);
        cx.change(|v| {
            placed(v, game, KIND);
            placed(v, game, CARD);
            for w in v["widgets"].as_array_mut().into_iter().flatten() {
                if w["wmType"] == KIND && !shared::is_set_up(w) { shared::set_up(w); set_up = true }
                if w["wmType"] != CARD { continue }
                if w["wmFlags"][0] == "uninitialized" { for (k, v) in card_first().as_object().into_iter().flatten() { w[k] = v.clone() } }
                let (Some(width), Some(height), Some(x)) = (told["screen"]["w"].as_f64().filter(|w| *w > 0.), told["screen"]["h"].as_f64(), told["position"]["x"].as_f64()) else { continue };
                if w["moved"] == true { continue }
                let panel = height * PANEL / width * 100.;
                let to = if x > width / 2. { ("cr", 100. - panel) } else { ("cl", panel) };
                w["anchor"] = json!({ "pos": to.0, "x": to.1, "y": 50 });
            }
        });
        // Put there by us, not by the player.
        self.card_at = CardAt::of(&cx.tool(CARD));
        if set_up { cx.log("map mods: set up by its key") }
        // A list that couldn't be read is tried again with each press.
        self.retry();
        self.take(cx);
        self.copied = told["text"].as_str().map(Into::into);
        self.read_card(cx);
        cx.open(CARD, Value::Null);
        cx.tick_in(REST);
        cx.changed();
    }
    fn say(&mut self, text: impl Into<String>) { self.notes += 1; self.note = Some(Note { n: self.notes, text: text.into() }) }
    /// What the settings have now, worked out again.
    fn again(&mut self, cx: &mut Cx<Self>) {
        self.take(cx);
        self.work(cx);
        if self.card_seen { self.read_card(cx) }
        if !self.needed() { cx.tick_in(REST) }
        cx.changed();
    }
    /// Dragged by the player, the card stays there from then on. Made bigger it may stand elsewhere too, but that's no move.
    fn see_card(&mut self, cx: &mut Cx<Self>) {
        let card = cx.tool(CARD);
        let now = CardAt::of(&card);
        let moved = now.as_ref().zip(self.card_at.as_ref()).is_some_and(|(now, was)| now.moved_from(was));
        self.card_at = now;
        if moved && card["moved"] != true { cx.change_tool(CARD, |w| w["moved"] = true.into()) }
    }
    fn trade(&mut self, cx: &mut Cx<Self>) {
        let Some(mut q) = self.plan.as_ref().and_then(|p| p.trade.clone()) else { return };
        let league = cx.played().league.to_string();
        if league.is_empty() { return self.say("Pick a league in the settings first") }
        // As the price check asks: instant buyout alone, unless the player wants the others too.
        q["status"] = json!({ "option": if cx.tool("price-check")["merchantOnly"] == false { "available" } else { "securable" } });
        cx.link(&woke_net::trade::poe2::search_url("www.pathofexile.com", &league, &json!({ "query": q, "sort": { "price": "asc" } }), self.poe2));
    }
    fn change(&mut self, what: Do, cx: &mut Cx<Self>) {
        let plan = self.plan.clone();
        let poe2 = self.poe2;
        cx.change_tool(KIND, |w| match what {
            Do::Rate(l, mods, r) => {
                let mods: Vec<&str> = mods.iter().map(String::as_str).collect();
                if l == List::Tablets { for m in mods { entry::rate_tablet(&mut w["poe2"]["tablet"], m, Level::of(m, r, Some("good"))) } }
                else if l.poe2() { entry::rate(&mut w["poe2"][l.key()]["ratings"], &mods, r) } else { active(w, |p| entry::rate(ratings_at(p, l.mode()), &mods, r)) }
            }
            Do::Level(m, to) => entry::rate_tablet(&mut w["poe2"]["tablet"], &m, to),
            Do::Light(to) => w["poe2"]["tablet"]["light"] = json!(to),
            Do::Remnant(m, r) => entry::rate(&mut w["poe2"]["expedition"]["ratings"], &[&m], r),
            Do::Trial(key, to) => trials::rate(&mut w["poe2"]["trials"]["ratings"], &key, to),
            Do::Min(m, n) => active(w, |p| put_number(&mut p["mins"], m.key(), n.map(|n| n.floor().min(999.)))),
            Do::Number(m, n) => put_number(&mut w["poe2"]["waystone"]["mins"], m.key(), n.map(|n| n.round().min(9999.))),
            Do::Any(on) => active(w, |p| p["minsAny"] = on.into()),
            Do::HideT17(on) => active(w, |p| p["hideT17"] = on.into()),
            Do::Weight(key, to) => w["weights"][key] = json!(to),
            Do::Bad(l, bad) => { let to = Value::from(if bad { "bad" } else { "good" }); if l.poe2() { w["poe2"][l.key()]["highlight"] = to } else { active(w, |p| options_at(p, l.mode())["highlight"] = to) } }
            Do::Trim(l, on) => if l.poe2() { w["poe2"][l.key()]["autoTrim"] = on.into() } else { active(w, |p| options_at(p, l.mode())["autoTrim"] = on.into()) },
            Do::Fold(open) => if poe2 { w["poe2"]["presetsOpen"] = open.into() } else { w["presetsOpen"] = open.into() },
            Do::Profile(id) => w["activeProfile"] = id.into(),
            Do::Tab(to) => { w["poe2"]["tab"] = to.into(); if to == "waystone" || to == "tablet" { w["poe2"]["kind"] = to.into() } }
            Do::Tablet(kind) => w["poe2"]["tablet"]["type"] = json!(kind),
            Do::Juice(goal) => w["poe2"]["juice"]["goal"] = goal.into(),
            what => {
                let Some(now) = plan else { return };
                let change = |at: &mut Value| planned(at, &now, what);
                if poe2 { change(&mut w["poe2"]["planner"]) } else { active(w, |p| change(&mut p["planner"])) }
            }
        });
    }
    fn rate_card(&mut self, m: &str, r: Rating, cx: &mut Cx<Self>) {
        let (Some(card), Some(book), Some(own), Some(text)) = (self.card.clone(), self.book.clone(), self.entry.clone(), self.copied.clone()) else { return };
        match &*card {
            Card::Map(_) => {
                let Ok(item) = woke_core::parse(&book.data, &text) else { return };
                let mut now = own.set.clone();
                check::rate(&book.data, &item, &mut now, m, r);
                cx.change_tool(KIND, |w| shared::lay(&own.set, &now, w));
            }
            Card::Waystone(c) => self.change(Do::Rate(if c.tab == Tab::Tablet { List::Tablets } else { List::Waystones }, vec![m.into()], r), cx),
            Card::Expedition { .. } => self.change(Do::Remnant(m.into(), r), cx),
            Card::Nothing(_) => {}
        }
    }
}
/// The Planner's own part of the settings: whole after the first change, as the page writes it.
fn planned(at: &mut Value, now: &Planned, what: Do) {
    if !at.is_object() { *at = json!({}) }
    let goal = match now.goal { Goal::One(g) => g.key(), Goal::Two(g) => g.key() };
    for (k, v) in [("goal", json!(goal)), ("on", json!(now.counts.on)), ("off", json!(now.counts.off)), ("need", json!(now.counts.need)), ("pre", json!(now.counts.pre)), ("suf", json!(now.counts.suf)), ("total", whole(now.total))] { at[k] = v }
    if let Goal::Two(_) = now.goal { at["tier"] = whole(now.tier) }
    match what {
        Do::PlanGoal(Goal::One(g)) => { at["goal"] = g.key().into(); at["goalPicked"] = true.into() }
        Do::PlanGoal(Goal::Two(g)) => at["goal"] = g.key().into(),
        Do::PlanTick(key) => { let mut c = now.counts.clone(); c.toggle(&key, now.ticked.contains(&key)); at["on"] = json!(c.on); at["off"] = json!(c.off) }
        Do::PlanReset => { at["on"] = json!([]); at["off"] = json!([]) }
        Do::PlanCount(c, n) => {
            let (key, most) = match c { Count::Need => ("need", 6.), Count::Pre => ("pre", 3.), Count::Suf => ("suf", 3.), Count::Total => ("total", if at["tier"].is_null() { 999. } else { 9999. }), Count::Tier => ("tier", 16.) };
            at[key] = whole(n.floor().clamp(0., most));
        }
        _ => {}
    }
}
/// The game's side panel, by its height.
const PANEL: f64 = 986. / 1600.;
/// The card's entry in the settings, before it was ever open.
pub fn card_first() -> Value { json!({ "wmTitle": "", "wmFlags": ["hide-on-blur", "menu::skip"], "wmZorder": "exclusive", "anchor": { "pos": "cl", "x": 50, "y": 50 }, "moved": false }) }
/// Where the card's window stands, and how big it was made.
struct CardAt { pos: String, at: [f64; 2], size: [f64; 2] }
impl CardAt {
    fn of(card: &Value) -> Option<CardAt> {
        let (a, s) = (&card["anchor"], &card["wokeSizes"]["main"]);
        Some(CardAt { pos: a["pos"].as_str()?.into(), at: [a["x"].as_f64()?, a["y"].as_f64()?], size: [s["w"].as_f64().unwrap_or(0.), s["h"].as_f64().unwrap_or(0.)] })
    }
    /// It went there by itself from `was`, not by being made bigger. The window rounds.
    fn moved_from(&self, was: &CardAt) -> bool {
        let same = |a: &[f64; 2], b: &[f64; 2]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 0.01);
        same(&self.size, &was.size) && (self.pos != was.pos || !same(&self.at, &was.at))
    }
}

pub fn read(text: &str, book: &Book, own: &Entry) -> Card {
    let item = woke_core::parse(&book.data, text).ok();
    match &book.of {
        Of::One(_) => match item.filter(is_map_like) { Some(item) => Card::Map(card::map(&book.data, &item, own)), None => Card::Nothing("That item isn't a map, invitation, logbook, heist contract or chart.") },
        Of::Two(b) => {
            if let Some(name) = item.map(|i| i.info.ref_name.clone()).filter(|n| is_expedition(n)) {
                // The card shows whatever the strip on the price check is set to.
                let set = woke_price::maps::settings::MapMods { strip_on_price_check: true, ..own.set.clone() };
                let none = Remnants { remnant: vec![], island: vec![] };
                if let Some(facts) = expedition(&name, b.remnants.as_ref().unwrap_or(&none), &set) { return Card::Expedition { name, facts } }
            }
            let Some(mods) = &b.mods else { return Card::Nothing("Couldn't load the waystone mod list. Press the key again to retry.") };
            card::waystone(text, mods, own).map_or(Card::Nothing("That item isn't a waystone, a precursor tablet, a Logbook or a Saga."), Card::Waystone)
        }
    }
}

impl Feature for MapMods {
    const KINDS: &'static [&'static str] = &[KIND, CARD];
    const OWN_COPY: bool = true;
    type State = Shown;
    type Do = Do;
    fn state(&self) -> Shown {
        Shown {
            poe2: self.poe2, entry: self.entry.clone(), book: self.book.clone(), failed: self.failed, searches: self.searches.clone(), plan: self.plan.clone(),
            card: self.card.clone(), note: self.note.clone(), presets: self.presets(), settings: self.settings.clone(),
        }
    }
    fn start(&mut self, cx: &mut Cx<Self>) {
        self.poe2 = cx.played().poe2();
        self.settings = cx.settings();
        self.take(cx);
        self.stale = true;
        cx.tick_in(self.first);
    }
    fn played(&mut self, was: &Played, cx: &mut Cx<Self>) {
        if was.game == cx.played().game { return }
        self.poe2 = cx.played().poe2();
        self.forget();
        (self.entry, self.copied, self.card) = (None, None, None);
        self.ask_before();
        self.again(cx);
    }
    fn settings(&mut self, cx: &mut Cx<Self>) {
        self.settings = cx.settings();
        self.see_card(cx);
        let was = self.entry.clone();
        self.take(cx);
        let same = match (&was, &self.entry) { (Some(a), Some(b)) => Arc::ptr_eq(a, b) || a.same_picks(b), (None, None) => true, _ => false };
        if !same { self.stale = true; self.again(cx) } else if self.window { cx.changed() }
    }
    fn told(&mut self, topic: &str, data: &Value, cx: &mut Cx<Self>) {
        match topic {
            topics::ITEM if data["target"] == KIND && !cx.is_copy() => self.press(data, cx),
            topics::DATA => { self.forget(); self.stale = true; if self.needed() { self.again(cx) } else { cx.tick_in(self.first) } }
            _ => {}
        }
    }
    fn tick(&mut self, cx: &mut Cx<Self>) {
        if self.stale { self.work(cx); cx.tick_in(REST); return }
        if !self.needed() { self.forget(); (self.copied, self.card) = (None, None); cx.changed() }
    }
    fn act(&mut self, what: Do, cx: &mut Cx<Self>) {
        match what {
            Do::Window(on) => { self.window = on; if on { self.ask_before(); self.retry(); self.again(cx) } else { cx.tick_in(REST) } }
            Do::Card(on) => { self.card_seen = on; if !on { cx.tick_in(REST) } }
            Do::Again => { self.forget(); self.again(cx) }
            Do::Paste(text) => cx.search_stash(&text),
            Do::Trade => { self.trade(cx); cx.changed() }
            Do::ToWindow { rewards } => cx.open(KIND, if rewards { json!({ "rewards": true }) } else { Value::Null }),
            Do::Save { name, text, folder } => {
                let mut how = library::Kept::Off;
                cx.change(|v| how = library::save(v, self.poe2, &name, &text, folder));
                self.kept(how.words(), cx);
            }
            Do::Rename { text, name } => { let mut ok = false; cx.change(|v| ok = library::rename(v, self.poe2, &text, &name)); self.kept(&if ok { format!("Renamed to \"{name}\"") } else { gone(&cx.settings()).into() }, cx) }
            Do::Overwrite(at, text) => { let mut ok = false; cx.change(|v| ok = library::overwrite(v, self.poe2, &at, &text)); self.kept(&if ok { format!("Overwrote \"{}\"", at.name) } else { gone(&cx.settings()).into() }, cx) }
            Do::Made(text, made) => {
                let (s, poe2, text) = (cx.settings(), self.poe2, text.trim().to_owned());
                if library::name_of(&s, poe2, &text).is_none() { return }
                cx.change_tool(KIND, |w| {
                    let all = &mut w["poe2"]["tablet"]["made"];
                    if !all.is_object() { *all = json!({}) }
                    // Those of searches that aren't in the library any more go.
                    if let Some(all) = all.as_object_mut() { all.retain(|t, _| library::name_of(&s, poe2, t).is_some()); all.insert(text, made); }
                });
                self.take(cx);
                cx.changed();
            }
            Do::RateCard(m, r) => { self.rate_card(&m, r, cx); self.stale = true; self.again(cx) }
            what => {
                self.change(what, cx);
                self.stale = true;
                self.again(cx);
            }
        }
    }
}
fn gone(settings: &Value) -> &'static str { if library::is_on(settings) { "It isn't in the Regex Library any more" } else { library::Kept::Off.words() } }
