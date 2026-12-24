//! The icons over the game while you play: one row, a card for each on hover,
//! its messages in a strip beside it, and cards pinned on screen. After
//! dock/*.vue and pins/*.vue.
//!
//! Three layers: `Core` decides (no drawing in it), `view` draws it, `tools`
//! are the icons drawn natively. What today's page keeps comes in with
//! `Core::from_page`: its icons are drawn here too, their cards by the page.
pub mod facts;
pub mod look;
mod picture;
pub mod pins;
pub mod row;
pub mod shelf;
pub mod tools;
mod view;
pub mod zone;
#[cfg(test)]
mod tests;

pub use view::{HitArea, Play};

use facts::Facts;
use look::{FromPage, Group, Look, Shown, known};
use pins::{Pins, Where};
use row::{Away, Click, For, Row, Undo};
use serde_json::{Value, json};
use shelf::Message;
use std::collections::{HashMap, HashSet};
use woke_settings::{Game, Settings};
use zone::{Said, Zone};

use crate::Shared;

/// An icon's name, one of `row::ORDER`.
pub type Id = &'static str;

pub enum PlayEvent {
    /// The settings changed: save them, and set the hotkeys again.
    Changed,
    /// The pins, as today's app keeps them, to store.
    Pins(String),
    /// Where the mouse matters now, for `set_hit_areas`.
    Areas(Vec<HitArea>),
    /// Where the icons, cards and their words are, as JSON (`Play::tell_where`).
    Where(String),
    /// Something of ours is to be seen while you play, for `set_shown_without_focus`.
    Shown(bool),
    /// The overlay opens, with this window.
    Open(i64),
    /// The overlay opens, at this page of the settings.
    Settings(String),
    /// Typed into the stash's search.
    Search(String),
    Copy(String),
    /// Show me: the news line's own place, by its id.
    ShowNews(String),
    /// A box on this area takes the keyboard while you play; none: the game has it back.
    Keyboard(Option<u32>),
    /// For the page whose icon it is.
    Page(Value),
    /// The loot filter: "level" with its number, "auto", "reload" and so on.
    Filter(String, String),
}

/// What every tool may look at.
pub struct World {
    pub settings: Shared,
    pub facts: &'static Facts,
    pub zone: Zone,
    /// The overlay has the keyboard.
    pub active: bool,
    /// Milliseconds, as JavaScript counts them; and this PC's minutes from UTC.
    pub now: f64,
    pub offset: f64,
    pub league: String,
    /// Icons whose card you pinned or keep open.
    pub kept: HashSet<Id>,
    out: Vec<PlayEvent>,
    peeks: Vec<(Id, String)>,
}
impl World {
    pub fn say(&mut self, e: PlayEvent) { self.out.push(e) }
    /// A line in the shelf for a few seconds.
    pub fn peek(&mut self, id: Id, text: &str) { self.peeks.push((id, text.into())) }
    pub fn poe2(&self) -> bool { self.facts.poe2 }
    pub fn change(&mut self, f: impl FnOnce(&mut Settings)) {
        f(&mut self.settings.borrow_mut());
        self.say(PlayEvent::Changed);
    }
}

/// An icon drawn natively.
pub trait Tool {
    fn id(&self) -> Id;
    fn look(&self, w: &World) -> Look;
    fn card(&self, w: &World, ink: &view::Ink) -> gpui::AnyElement;
    /// A click on something of its own, by the name it gave it.
    fn act(&mut self, _act: &str, _arg: &str, _w: &mut World) {}
    /// Its card opened or shut.
    fn opened(&mut self, _on: bool, _w: &mut World) {}
    /// Something from the app, by its name.
    fn told(&mut self, _what: &str, _value: &Value, _w: &mut World) {}
    /// When it has something to do by itself, and that time come.
    fn next(&self) -> Option<f64> { None }
    fn tick(&mut self, _w: &mut World) {}
}

/// Rests on an icon this long before its card opens, and stays this long after the mouse left.
const OPEN_AFTER: f64 = 120.;
const CLOSE_AFTER: f64 = 250.;
/// Reading the log at the start counts old things again.
const WAKE_AFTER: f64 = 20_000.;
/// The mouse rests on a pin this long before it takes it: sweeping past one still walks your character.
const REST: f64 = 250.;
/// A pin shows the level just set this long, before it turns solid under the mouse again.
const JUST_SET: f64 = 1500.;
const TOAST: f64 = 5_000.;
/// The page has heard what it was told by then.
const HEARD_BY: f64 = 2_000.;
/// How often a counting line is drawn again.
const TICK: f64 = 500.;

/// Parts of the screen the mouse can be on.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Spot { Icon(Id), Card(Id), Menu(Id), Pin(Id), /** A button of the shelf, or the note. */ Button(u32), Grip, /** The menu a right-click in a card opened. */ Popup }
impl Spot {
    pub fn number(self) -> u32 {
        let at = |id| row::order(id) as u32;
        match self { Spot::Grip => 1, Spot::Popup => 2, Spot::Icon(i) => 100 + at(i), Spot::Card(i) => 200 + at(i), Spot::Menu(i) => 300 + at(i), Spot::Pin(i) => 400 + at(i), Spot::Button(n) => 500 + n }
    }
    pub fn name(self) -> String {
        match self { Spot::Grip => "grip".into(), Spot::Popup => "item menu".into(), Spot::Icon(i) => format!("icon {i}"), Spot::Card(i) => format!("card {i}"), Spot::Menu(i) => format!("menu {i}"), Spot::Pin(i) => format!("pin {i}"), Spot::Button(n) => format!("button {n}") }
    }
    pub fn of(n: u32) -> Option<Spot> {
        let id = row::ORDER.get(n as usize % 100).copied();
        Some(match n / 100 { 0 if n == 1 => Spot::Grip, 0 if n == 2 => Spot::Popup, 1 => Spot::Icon(id?), 2 => Spot::Card(id?), 3 => Spot::Menu(id?), 4 => Spot::Pin(id?), n5 if n5 >= 5 => Spot::Button(n - 500), _ => return None })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Held { /** Until the overlay shuts. */ Click, Key }
#[derive(Default)]
struct Lines { list: Vec<Message>, closed: Vec<(String, String)> }
pub enum Back { Icons(Undo, Option<Value>), Module(String), /** The page's own Undo, by its number; none without one. */ Page(Option<u64>) }
/// `id`: the icon it is about. A page's can be about none.
pub struct Toast { pub id: Option<Id>, pub text: String, until: f64, back: Back }
impl Toast { pub fn undoes(&self) -> bool { !matches!(self.back, Back::Page(None)) } }

/// `r`: left, top, width and height on the overlay.
#[derive(serde::Deserialize)]
struct Kept { r: (f32, f32, f32, f32), card: picture::Picture }

/// What the page shows for part `n` of a card. `held`: with Alt, so it stays where it is and
/// takes the mouse; `words` are the keywords open in it, with their words' places. `level`: of a
/// gem, now, at least and at most; the wheel moves it.
#[derive(serde::Deserialize)]
struct PageTip { id: String, n: u32, card: picture::Picture, #[serde(default)] held: bool, #[serde(default)] words: Vec<Word>, level: Option<(f32, f32, f32)> }
#[derive(serde::Deserialize)]
struct Word { r: (f32, f32, f32, f32), card: picture::Picture, /** How high its line about Alt + click is: a kept one has none. */ #[serde(default)] foot: f32 }
#[derive(serde::Deserialize)]
struct ItemMenu { id: String, card: picture::Picture }

pub struct Core {
    pub world: World,
    tools: Vec<Box<dyn Tool>>,
    page: HashMap<Id, Look>,
    /// The page's cards as last seen, to show at once while it lays out the new one.
    cards: HashMap<Id, picture::Picture>,
    /// A window you pinned, as the page last laid it out: to look at while you play.
    kept: Option<Kept>,
    /// What the page shows for the part of a card the mouse is on.
    page_tip: Option<PageTip>,
    /// The menu a right-click in this icon's card opened, and when it goes: the mouse left both.
    item_menu: Option<(Id, picture::Picture)>,
    item_menu_due: Option<f64>,
    /// How often the page wants its clocks run: its own are slow off screen.
    pub page_clock: Option<f64>,
    shown: Vec<Shown>,
    lines: HashMap<Id, Lines>,
    away: Away,
    pub pins: Pins,
    /// How big pinned cards are, in percent: a setting of the page's.
    pub pin_scale: f32,
    /// The app has pins of its own: today's app's are only for the first time.
    own_pins: bool,
    over: HashSet<Spot>,
    card: Option<Id>,
    menu: Option<Id>,
    held: HashMap<Id, Held>,
    /// Those the page was last told of, or said itself: its own keys hold cards too. The number and
    /// the time of the last word to it, so what it sent before hearing that doesn't count.
    page_held: HashMap<Id, Held>,
    held_said: (u64, f64),
    due: HashMap<Id, (f64, bool)>,
    /// Cards their tool was told of, and whether as a pin.
    open: Vec<(Id, bool)>,
    /// Pins the mouse rests on, and when it will on one it just came to.
    rested: Option<Id>,
    rest: Option<(Id, f64)>,
    /// The pin whose slider is out, whose half-moon has the mouse, and which was just set (until then).
    pub slider: Option<Id>,
    pub on_moon: Option<Id>,
    just_set: Option<(Id, f64)>,
    /// Being dragged: solid, and it keeps the mouse.
    pub dragged: Option<Id>,
    woke: HashMap<Id, u32>,
    started: f64,
    /// The rest of the shelf's lines are folded out.
    pub all_lines: bool,
    pub asking: Option<Id>,
    pub toast: Option<Toast>,
    /// The game's window is there; the overlay has the keyboard; a window that covers everything is open.
    pub found: bool,
    pub active: bool,
    pub blocked: bool,
    seen: bool,
}

impl Core {
    pub fn new(settings: Shared, now: f64, offset: f64) -> Core {
        let game = settings.borrow().game;
        let mut c = Core {
            world: World { settings, facts: Facts::of(game), zone: Zone::default(), active: false, now, offset, league: String::new(), kept: HashSet::new(), out: vec![], peeks: vec![] },
            tools: tools::all(game), page: HashMap::new(), cards: HashMap::new(), kept: None, page_tip: None, item_menu: None, item_menu_due: None, page_clock: None, shown: vec![], lines: HashMap::new(), away: Away::default(), pins: Pins::default(), pin_scale: 100., own_pins: false,
            over: HashSet::new(), card: None, menu: None, held: HashMap::new(), page_held: HashMap::new(), held_said: (0, 0.), due: HashMap::new(), open: vec![], rested: None, rest: None, slider: None, on_moon: None, just_set: None, dragged: None, woke: HashMap::new(), started: now,
            all_lines: false, asking: None, toast: None, found: false, active: false, blocked: false, seen: false,
        };
        c.look_again();
        c
    }
    /// The other game started, or its settings were read again.
    pub fn game(&mut self, game: Game) {
        self.world.facts = Facts::of(game);
        self.world.zone = Zone::default();
        self.tools = tools::all(game);
        self.page.clear();
        self.cards.clear();
        (self.kept, self.page_tip, self.item_menu, self.item_menu_due) = (None, None, None, None);
        self.page_clock = None;
        self.lines.clear();
        self.away = Away::default();
        (self.card, self.menu, self.toast, self.asking) = (None, None, None, None);
        self.leave_pins();
        self.held.clear();
        self.page_held.clear();
        self.due.clear();
        self.open.clear();
        self.woke.clear();
        self.started = self.world.now;
        self.look_again();
    }
    pub fn said(&mut self) -> Vec<PlayEvent> { std::mem::take(&mut self.world.out) }

    // ---- what there is ----

    /// Asks every tool what it shows. After anything that may have changed it.
    pub fn look_again(&mut self) {
        self.world.kept = self.pins.0.iter().filter_map(|p| known(p.shows())).chain(self.held.keys().copied()).collect();
        let mut looks: Vec<(Id, Look)> = self.tools.iter().map(|t| (t.id(), t.look(&self.world))).collect();
        for (id, l) in &self.page { if !looks.iter().any(|(own, _)| own == id) { looks.push((id, l.clone())) } }
        for (id, l) in &looks {
            let was = self.woke.insert(id, l.wake).unwrap_or(0);
            // A problem in the toolkit is told at once, the first minute too.
            if l.wake > was && (*id == "toolkit" || self.world.now - self.started > WAKE_AFTER) && self.away.wake(&mut self.world.settings.borrow_mut(), id) { self.world.say(PlayEvent::Changed) }
        }
        {
            let s = self.world.settings.borrow();
            let row = Row::of(&s);
            for (id, l) in &looks { if !l.show { self.lines.remove(id); } }
            self.shown = looks.into_iter().filter(|(id, l)| l.show && !row.hidden(id) && !self.away.is(&s, id, self.world.now)).map(|(id, look)| Shown { id, look }).collect();
        }
        let here = |id: &Id| self.shown.iter().any(|s| s.id == *id);
        self.held.retain(|id, _| here(id));
        self.due.retain(|id, _| here(id));
        self.card = self.card.filter(here);
        self.menu = self.menu.filter(here);
        self.asking = self.asking.filter(here);
        self.tell_open();
        for (id, text) in std::mem::take(&mut self.world.peeks) { self.peek(id, "main", &text, None) }
    }
    pub fn shown(&self) -> &[Shown] { &self.shown }
    pub fn look(&self, id: Id) -> Option<&Look> { self.shown.iter().find(|s| s.id == id).map(|s| &s.look) }
    pub fn groups(&self) -> Vec<Group<'_>> { if self.blocked { vec![] } else { look::groups(&self.shown, |id| self.pins.has(id)) } }
    /// Pins whose icon could show: a card is never up where its icon isn't.
    pub fn pinned(&self) -> Vec<(usize, Id)> {
        if self.blocked { return vec![] }
        self.pins.0.iter().enumerate().filter_map(|(i, p)| Some((i, known(p.shows())?))).filter(|(_, id)| self.shown.iter().any(|s| s.id == *id)).collect()
    }
    /// The icons whose cards go inside this one's.
    pub fn inside(&self, host: Id) -> Vec<Id> { self.shown.iter().filter(|s| s.id != host && s.look.into.as_deref() == Some(host)).map(|s| s.id).collect() }
    fn page_card(&self, id: Id) -> Option<&picture::Picture> { self.page.get(id)?.card.as_ref().or_else(|| self.cards.get(id)) }
    /// The box on an open card that its page gave the keyboard.
    fn asked_box(&self) -> Option<(Id, bool, &picture::Part)> { self.open.iter().find_map(|(id, pin)| Some((*id, *pin, self.page.get(id)?.card.as_ref()?.asks()?))) }
    /// The area a card is in: its own, or the one of the icon it's folded into.
    fn area_of(&self, id: Id, pin: bool) -> Spot {
        let host = self.look(id).and_then(|l| l.into.as_deref()).and_then(known).filter(|h| self.open.contains(&(*h, pin))).unwrap_or(id);
        if pin { Spot::Pin(host) } else { Spot::Card(host) }
    }
    pub fn native(&self, id: Id) -> bool { self.tools.iter().any(|t| t.id() == id) }
    fn tool(&self, id: Id) -> Option<&dyn Tool> { self.tools.iter().find(|t| t.id() == id).map(|t| &**t) }
    pub fn place(&self) -> Where { Where::of(self.world.zone.kind) }
    /// Anything to be seen while the game has the keyboard.
    pub fn wanted(&self) -> bool { self.found && !self.active && (!self.groups().is_empty() || !self.pinned().is_empty() || self.kept().is_some() || (self.toast.is_some() && !self.blocked)) }
    /// What that is, for the log.
    pub fn names(&self) -> String {
        let mut all: Vec<String> = self.groups().iter().map(|g| g.host.id.to_string()).collect();
        all.extend(self.pinned().iter().map(|p| format!("{} pinned", p.1)));
        if self.kept().is_some() { all.push("craft pinned".into()) }
        if self.toast.is_some() { all.push("a note".into()) }
        if all.is_empty() { "nothing".into() } else { all.join(", ") }
    }
    /// With the overlay open the window itself is there.
    fn kept(&self) -> Option<&Kept> { self.kept.as_ref().filter(|_| !self.active && !self.blocked) }
    pub fn lines(&self) -> (Vec<(Id, Message)>, usize) {
        let owners: Vec<(Id, &[Message])> = self.groups().iter().flat_map(|g| std::iter::once(&g.host).chain(&g.extras).filter_map(|s| Some((s.id, self.lines.get(s.id)?.list.as_slice())))).collect();
        shelf::lines(&owners, self.world.now, self.all_lines)
    }
    pub fn away(&self) -> Vec<(Id, String)> { self.away.list(&self.world.settings.borrow(), self.world.now) }

    // ---- what comes in ----

    /// Lines of the game's log. `live`: written now, not read back.
    pub fn log(&mut self, lines: &[String], live: bool) {
        let mut moved = false;
        let poe2 = self.world.poe2();
        for said in lines.iter().filter_map(|l| zone::read(l, poe2)) {
            let w = &mut self.world;
            if w.zone.hear(w.facts, &said, live) {
                moved = true;
                self.away.moved(&self.world.zone);
            }
            if said == Said::Opening { moved = true }
        }
        if moved { self.look_again() }
    }
    /// What the page keeps, whole every time: `{icons: [{id, title, show, …, lines}],
    /// problems: [{key, text}]}`.
    pub fn from_page(&mut self, all: &Value) {
        if all["problems"].is_array() && let Some(t) = self.tools.iter_mut().find(|t| t.id() == "toolkit") { t.told("problems", &all["problems"], &mut self.world) }
        self.page_clock = all["every"].as_f64().filter(|ms| *ms >= 100.);
        // Null once it is gone, or the overlay open.
        self.kept = serde_json::from_value(all["kept"].clone()).unwrap_or_default();
        if let Some(z) = all["pinScale"].as_f64().filter(|z| *z >= 10.) { self.pin_scale = z as f32 }
        if !self.own_pins && let Some(p) = all["pins"].as_str().map(|p| Pins::read(Some(p))).filter(|p| !p.0.is_empty()) { self.pins = p; self.pins_changed() }
        self.page_tip = serde_json::from_value(all["tip"].clone()).unwrap_or_default();
        self.item_menu = serde_json::from_value::<ItemMenu>(all["menu"].clone()).ok().and_then(|m| Some((known(&m.id)?, m.card)));
        if self.item_menu.is_none() { self.item_menu_due = None; self.over.remove(&Spot::Popup); }
        let Some(list) = all["icons"].as_array() else { return self.look_again() };
        let up: Vec<Id> = self.page.iter().filter(|(_, l)| l.up).map(|(id, _)| *id).collect();
        self.page.clear();
        for v in list {
            let Ok(p) = serde_json::from_value::<FromPage>(v.clone()) else { continue };
            let Some(id) = known(&p.id).filter(|id| !self.native(id)) else { continue };
            let list = p.lines.into_iter().map(|l| Message { key: l.key, text: l.text, at: l.at, until: l.until.unwrap_or(f64::INFINITY), ms: l.ms.unwrap_or(f64::INFINITY) }).collect();
            self.lines.entry(id).or_default().list = list;
            if let Some(c) = &p.look.card { self.cards.insert(id, c.clone()); }
            self.page.insert(id, p.look);
        }
        // However its window opened, its card or menu makes way for it.
        if self.card.or(self.menu).is_some_and(|id| !up.contains(&id) && self.page.get(id).is_some_and(|l| l.up)) { self.close() }
        if all["heldHeard"] == self.held_said.0 || self.world.now - self.held_said.1 > HEARD_BY { self.page_holds() }
        let page = &self.page;
        let tools = &self.tools;
        self.lines.retain(|id, _| page.contains_key(id) || tools.iter().any(|t| t.id() == *id));
        self.look_again();
    }
    fn page_holds(&mut self) {
        for (id, l) in &self.page {
            let theirs = match l.held.as_deref() { Some("click") => Some(Held::Click), Some(_) => Some(Held::Key), None => None };
            if theirs == self.page_held.get(id).copied() { continue }
            for held in [&mut self.page_held, &mut self.held] { match theirs { Some(h) => { held.insert(id, h); } None => { held.remove(id); } } }
        }
    }
    /// Its widgets look at this: a held Campaign card has all of its steps.
    fn tell_held(&mut self) {
        let new: Vec<(Id, Option<Held>)> = self.page.keys().map(|id| (*id, self.held.get(id).copied())).filter(|(id, h)| *h != self.page_held.get(id).copied()).collect();
        for (id, held) in new {
            self.held_said = (self.held_said.0 + 1, self.world.now);
            match held { Some(h) => { self.page_held.insert(id, h); } None => { self.page_held.remove(id); } }
            let how = match held { Some(Held::Click) => "click", Some(Held::Key) => "key", None => "" };
            self.world.say(PlayEvent::Page(json!({ "id": id, "do": "held", "arg": how, "n": self.held_said.0 })));
        }
    }
    /// The app tells a tool something: health lines, the filter's state.
    pub fn tell(&mut self, id: Id, what: &str, value: &Value) {
        if let Some(t) = self.tools.iter_mut().find(|t| t.id() == id) { t.told(what, value, &mut self.world) }
        self.look_again();
    }
    /// A line in the shelf, when its icon shows and its pop-ups are on. No time: the usual one.
    pub fn peek(&mut self, id: Id, key: &str, text: &str, ms: Option<f64>) {
        let usual = {
            let s = self.world.settings.borrow();
            if !Row::of(&s).peeks(id) || self.look(id).is_none() { return }
            Row::of(&s).message_ms()
        };
        let l = self.lines.entry(id).or_default();
        if !shelf::stays_closed(&l.closed, key, text) { shelf::put(&mut l.list, key, text, self.world.now, ms.unwrap_or(usual)) }
    }
    pub fn close_line(&mut self, id: Id, key: &str) {
        if !self.native(id) { self.world.say(PlayEvent::Page(json!({ "id": id, "do": "close", "key": key }))) }
        let l = self.lines.entry(id).or_default();
        if let Some(i) = l.list.iter().position(|m| m.key == key) {
            let m = l.list.remove(i);
            l.closed.push((m.key, m.text));
            if l.closed.len() > 20 { l.closed.remove(0); }
        }
        if self.lines().0.len() <= shelf::SHOWN { self.all_lines = false }
    }
    pub fn state(&mut self, found: bool, active: bool, blocked: bool) {
        if self.active && !active { self.held.retain(|_, h| *h == Held::Key) }
        if self.active != active { self.shut_item_menu(); self.leave_pins(); self.over.clear(); self.due.clear(); (self.card, self.menu) = (None, None) }
        (self.found, self.active, self.blocked) = (found, active, blocked);
        self.world.active = active;
        self.look_again();
    }

    // ---- the mouse ----

    fn on(&self, id: Id) -> bool { [Spot::Icon(id), Spot::Card(id), Spot::Menu(id)].iter().any(|s| self.over.contains(s)) || self.on_item_menu() == Some(Spot::Card(id)) }
    /// The card whose menu the mouse is on.
    fn on_item_menu(&self) -> Option<Spot> { self.over.contains(&Spot::Popup).then(|| self.item_menu_of()).flatten() }
    fn item_menu_of(&self) -> Option<Spot> {
        let id = self.item_menu.as_ref()?.0;
        Some(self.area_of(id, self.open.contains(&(id, true))))
    }
    /// A press beside it, Escape, or its card gone.
    pub fn shut_item_menu(&mut self) -> bool {
        self.item_menu_due = None;
        self.over.remove(&Spot::Popup);
        let was = self.item_menu.take().is_some();
        if was { self.world.say(PlayEvent::Page(json!({ "do": "menu-shut" }))) }
        was
    }
    /// Alt holds a tooltip: the mouse goes on into it, and its card stays.
    pub fn tip_held(&self) -> bool { self.active && self.page_tip.as_ref().is_some_and(|t| t.held) }
    pub fn is_over(&self, s: Spot) -> bool { self.over.contains(&s) }
    /// The mouse is on these and nothing else of ours.
    pub fn mouse(&mut self, over: HashSet<Spot>) -> bool {
        if over == self.over { return false }
        let ids: Vec<Id> = self.shown.iter().map(|s| s.id).collect();
        let was: Vec<bool> = ids.iter().map(|id| self.on(id)).collect();
        self.over = over;
        let menu = self.on_item_menu();
        let pin = self.over.iter().chain(&menu).find_map(|s| if let Spot::Pin(id) = s { Some(*id) } else { None });
        self.item_menu_due = self.item_menu_of().filter(|s| menu.is_none() && !self.over.contains(s)).map(|_| self.item_menu_due.unwrap_or(self.world.now + CLOSE_AFTER));
        if pin != self.rested.or(self.rest.map(|r| r.0)) {
            (self.rested, self.slider, self.on_moon) = (None, None, None);
            self.rest = pin.map(|id| (id, self.world.now + REST));
        }
        for (id, was) in ids.into_iter().zip(was) {
            let on = self.on(id);
            if on != was { self.rested(id, on) }
        }
        self.tell_open();
        true
    }
    pub fn mouse_on(&mut self, s: Spot, on: bool) -> bool {
        let mut over = self.over.clone();
        if on { over.insert(s); } else { over.remove(&s); }
        self.mouse(over)
    }
    fn rested(&mut self, id: Id, on: bool) {
        self.due.remove(id);
        // Its card is up as a pin: nothing to open here, but its menu still shuts.
        if self.menu == Some(id) { if !on { self.due.insert(id, (self.world.now + CLOSE_AFTER, false)); } return }
        if self.pins.has(id) { if self.card == Some(id) { self.card = None } return }
        if on == (self.card == Some(id)) || (on && !Row::of(&self.world.settings.borrow()).hover_opens()) { return }
        self.due.insert(id, (self.world.now + if on { OPEN_AFTER } else { CLOSE_AFTER }, on));
    }
    pub fn show_card(&mut self, id: Id) { self.due.clear(); (self.card, self.menu) = (Some(id), None); self.tell_open() }
    pub fn close(&mut self) { self.due.clear(); (self.card, self.menu) = (None, None); self.tell_open() }
    pub fn is_open(&self, id: Id) -> bool { !self.pins.has(id) && self.menu != Some(id) && (self.card == Some(id) || self.held.contains_key(id)) }
    pub fn menu(&self) -> Option<Id> { self.menu }
    pub fn right(&mut self, id: Id) { self.due.clear(); (self.card, self.menu) = (None, Some(id)); self.tell_open() }
    /// The row's middle stays put meanwhile.
    pub fn busy(&self) -> bool { self.card.is_some() || self.menu.is_some() || self.over.iter().any(|s| matches!(s, Spot::Icon(_) | Spot::Card(_) | Spot::Menu(_) | Spot::Popup)) }

    /// The left button on an icon while the game has the keyboard. `taken`: the game didn't get it.
    /// True: the overlay opens with it, so the button coming up isn't another click.
    pub fn press(&mut self, id: Id, taken: bool) -> bool {
        let Some(l) = self.look(id) else { return false };
        let (own, window) = (l.game_click, l.wm_id);
        let hover = Row::of(&self.world.settings.borrow()).hover_opens();
        match row::click(own, window.is_some(), hover) {
            Click::Card => { if !self.pins.has(id) { self.toggle_card(id) } false }
            // The game got it too: you may be walking off, or using a skill.
            _ if !taken => false,
            Click::Game => { self.act(id, "game-click", ""); false }
            Click::Window => { self.open_window(id); true }
        }
    }
    fn toggle_card(&mut self, id: Id) {
        if self.is_open(id) { self.held.remove(id); self.close() } else { self.show_card(id) }
    }
    /// A click on an icon with the overlay open.
    pub fn click(&mut self, id: Id) {
        let Some(l) = self.look(id) else { return };
        let (hold, window) = (l.pinnable, l.wm_id);
        if window.is_none() { self.show_card(id) } else { self.close() }
        if hold && self.held.remove(id).is_none() { self.held.insert(id, Held::Click); }
        self.activate(id, window);
        self.tell_open();
    }
    fn activate(&mut self, id: Id, window: Option<i64>) {
        self.act(id, "activate", "");
        if let Some(w) = window { self.world.say(PlayEvent::Open(w)) }
    }
    pub fn open_window(&mut self, id: Id) {
        let window = self.look(id).and_then(|l| l.wm_id);
        self.held.remove(id);
        self.close();
        self.activate(id, window);
    }
    /// A key, or a shelf line's icon: its card stays until asked again.
    pub fn hold(&mut self, id: Id) {
        let id = self.look(id).and_then(|l| l.into.as_deref()).and_then(known).filter(|h| self.look(h).is_some()).unwrap_or(id);
        if self.look(id).is_none() { return }
        if self.held.remove(id).is_none() { self.held.insert(id, Held::Key); }
        self.tell_open();
    }
    /// Something in a card, a menu or a head was clicked.
    pub fn act(&mut self, id: Id, act: &str, arg: &str) {
        match self.tools.iter_mut().find(|t| t.id() == id) {
            Some(t) => t.act(act, arg, &mut self.world),
            None => self.world.say(PlayEvent::Page(json!({ "id": id, "do": act, "arg": arg }))),
        }
        self.look_again();
    }
    fn tell_open(&mut self) {
        let mut now: Vec<(Id, bool)> = vec![];
        for (_, id) in self.pinned() { for id in std::iter::once(id).chain(self.inside(id)) { if !now.contains(&(id, true)) { now.push((id, true)) } } }
        for g in look::groups(&self.shown, |id| self.pins.has(id)) { if self.is_open(g.host.id) { for id in std::iter::once(g.host.id).chain(g.extras.iter().map(|e| e.id)) { if !now.iter().any(|n| n.0 == id) { now.push((id, false)) } } } }
        if now == self.open { return }
        let was = std::mem::replace(&mut self.open, now.clone());
        let has = |l: &[(Id, bool)], id: Id| l.iter().any(|o| o.0 == id);
        for (id, _) in was.iter().filter(|o| !has(&now, o.0)) { self.tell_card(id, false, false) }
        for (id, pin) in now.iter().filter(|o| !was.contains(o)) { self.tell_card(id, true, *pin) }
        if self.item_menu.as_ref().is_some_and(|m| !has(&now, m.0)) { self.shut_item_menu(); }
    }
    fn tell_card(&mut self, id: Id, on: bool, pin: bool) {
        match self.tools.iter_mut().find(|t| t.id() == id) {
            Some(t) => t.opened(on, &mut self.world),
            // A pinned card is as wide as what's in it.
            None => self.world.say(PlayEvent::Page(json!({ "id": id, "do": "open", "on": on, "arg": if pin { "pin" } else { "" } }))),
        }
    }

    // ---- the menu ----

    pub fn here(&self) -> String {
        let p = zone::Here::of(&self.world.zone).phrase;
        p[..1].to_uppercase() + &p[1..]
    }
    /// The module a menu can turn off.
    pub fn module(&self, id: Id) -> Option<(String, String)> {
        let own = if id == "trade-live" { "trade-searches" } else { id };
        let s = self.world.settings.borrow();
        s.book().modules.iter().find(|m| m.id == own && self.world.facts.modules.contains(&m.id)).map(|m| (m.id.clone(), m.name.clone()))
    }
    pub fn name(&self, id: Id) -> String { self.world.facts.icons.get(id).filter(|_| id != "pob-builds").map(|i| i.name.clone()).or_else(|| self.look(id).map(|l| l.title.clone())).unwrap_or_default() }
    pub fn dismiss(&mut self, id: Id, how: For) {
        self.close();
        let Some(title) = self.look(id).map(|l| l.title.clone()) else { return };
        let mut ids = vec![id];
        for g in self.groups() { if g.host.id == id { ids.extend(g.extras.iter().map(|e| e.id)) } }
        // For good, also what folds into it but isn't there now, or it would turn up later as its own icon.
        if how == For::Always { ids.extend(self.page.iter().filter(|(_, l)| l.into.as_deref() == Some(id)).map(|(i, _)| *i)) }
        ids.sort_unstable();
        ids.dedup();
        // For good, What's new counts as read; its Undo takes that back too.
        let news = how == For::Always && id == "whats-new";
        let seen = news.then(|| self.world.settings.borrow().value["woke"]["seenNews"].clone());
        if news { self.act(id, "all", "") }
        let w = &mut self.world;
        let (said, undo) = self.away.put(&mut w.settings.borrow_mut(), &ids, how, &w.zone, w.now, w.offset);
        w.say(PlayEvent::Changed);
        self.toast = Some(Toast { id: Some(id), text: format!("{title} dismissed {said}"), until: self.world.now + TOAST, back: Back::Icons(undo, seen) });
        self.look_again();
    }
    pub fn turn_off(&mut self, id: Id) {
        self.close();
        let Some((module, name)) = self.module(id) else { return };
        self.world.change(|s| s.set_module(&module, false));
        self.toast = Some(Toast { id: Some(id), text: format!("{name} turned off"), until: self.world.now + TOAST, back: Back::Module(module) });
        self.look_again();
    }
    /// A note of the page's, which is out of sight while you play: `text`, `n`
    /// (its number), `undo` (it has one), `icon` it is about, `ms` it stays.
    pub fn note(&mut self, v: &Value) {
        let Some(text) = v["text"].as_str().filter(|t| !t.is_empty()) else {
            // The page shows its notes itself again.
            if matches!(self.toast, Some(Toast { back: Back::Page(_), .. })) { self.toast = None; self.look_again() }
            return
        };
        let id = v["icon"].as_str().and_then(|i| row::ORDER.iter().copied().find(|o| *o == i));
        let back = Back::Page(v["n"].as_u64().filter(|_| v["undo"] == true));
        self.toast = Some(Toast { id, text: text.into(), until: self.world.now + v["ms"].as_f64().unwrap_or(TOAST), back });
        self.look_again();
    }
    pub fn undo(&mut self) {
        match self.toast.take().map(|t| t.back) {
            Some(Back::Icons(u, seen)) => {
                self.away.undo(&mut self.world.settings.borrow_mut(), u);
                if let Some(seen) = seen { self.world.settings.borrow_mut().value["woke"]["seenNews"] = seen }
                self.world.say(PlayEvent::Changed);
            }
            Some(Back::Module(m)) => self.world.change(|s| s.set_module(&m, true)),
            Some(Back::Page(n)) => if let Some(n) = n { self.world.say(PlayEvent::Page(serde_json::json!({ "do": "note-undo", "arg": n.to_string() }))) },
            None => return,
        }
        self.look_again();
    }
    pub fn bring_back(&mut self, id: Id) {
        self.away.back(&mut self.world.settings.borrow_mut(), id);
        self.world.say(PlayEvent::Changed);
        self.look_again();
    }

    // ---- pins ----

    pub fn pin(&mut self, id: Id, at: Option<pins::Spot>) {
        let Some(l) = self.look(id) else { return };
        let (title, icon) = (l.title.clone(), l.icon.clone());
        self.held.remove(id);
        self.close();
        self.pins.add(id, &title, &icon, at, self.place());
        self.pins_changed();
    }
    pub fn unpin(&mut self, id: Id) { self.leave_pins(); self.pins.remove(&Pins::id(id)); self.pins_changed() }
    fn leave_pins(&mut self) { (self.rested, self.rest, self.slider, self.on_moon, self.just_set, self.dragged) = (None, None, None, None, None, None) }
    /// The mouse is ours over this pin while you play.
    pub fn takes(&self, id: Id) -> bool { self.rested == Some(id) || self.dragged == Some(id) }
    pub fn pin_controls(&self, id: Id) -> bool { self.over.contains(&Spot::Pin(id)) || self.dragged == Some(id) || self.slider == Some(id) }
    /// 1 is solid: under the mouse, unless you're setting how see-through it is.
    pub fn pin_solid(&self, id: Id) -> f32 {
        let setting = self.slider == Some(id) || self.on_moon == Some(id) || self.just_set.is_some_and(|j| j.0 == id);
        if !setting && (self.over.contains(&Spot::Pin(id)) || self.dragged == Some(id)) { return 1. }
        self.pin_level(id) as f32 / 100.
    }
    pub fn pin_level(&self, id: Id) -> u32 { let id = Pins::id(id); self.pins.0.iter().find(|p| p.id == id).map_or(100, |p| p.opacity) }
    pub fn fade(&mut self, id: Id, to: i64) {
        let was = self.pin_level(id);
        self.just_set = Some((id, self.world.now + JUST_SET));
        self.pins.fade(&Pins::id(id), to);
        if self.pin_level(id) != was { self.pins_changed() }
    }
    /// Let go of after a drag, in percent of the screen.
    pub fn put_pin(&mut self, id: Id, to: pins::Spot) {
        let tenth = |v: f64| (v * 10.).round() / 10.;
        self.pins.put(&Pins::id(id), pins::Spot { x: tenth(to.x), y: tenth(to.y) }, self.place());
        self.pins_changed();
    }
    /// The pins kept from the last time.
    pub fn stored_pins(&mut self, raw: Option<&str>) { self.own_pins = raw.is_some(); self.pins = Pins::read(raw); self.look_again() }
    pub fn pins_changed(&mut self) { self.own_pins = true; let t = self.pins.text(); self.world.say(PlayEvent::Pins(t)); self.look_again() }

    // ---- the clock ----

    /// When something here changes by itself, if it does.
    pub fn next(&self) -> Option<f64> {
        let now = self.world.now;
        let mut at: Vec<f64> = self.due.values().map(|d| d.0).collect();
        at.extend(self.toast.as_ref().map(|t| t.until));
        at.extend(self.rest.map(|r| r.1));
        at.extend(self.tools.iter().filter_map(|t| t.next()));
        at.extend(self.just_set.map(|j| j.1));
        at.extend(self.item_menu_due);
        at.extend(self.away.next(&self.world.settings.borrow(), now).map(|t| t + 50.));
        // Lines count down only where they're seen.
        if (self.found || self.active) && self.lines().0.iter().any(|l| l.1.until.is_finite()) { at.push(now + TICK) }
        at.into_iter().min_by(f64::total_cmp)
    }
    pub fn tick(&mut self, now: f64) {
        self.world.now = now;
        let due: Vec<(Id, bool)> = self.due.iter().filter(|(_, d)| d.0 <= now).map(|(id, d)| (*id, d.1)).collect();
        for (id, on) in due {
            self.due.remove(id);
            if !on && self.tip_held() { self.due.insert(id, (now + CLOSE_AFTER, false)); continue }
            if on { self.show_card(id) } else {
                if self.card == Some(id) { self.card = None }
                if self.menu == Some(id) { self.menu = None }
            }
        }
        for t in &mut self.tools { if t.next().is_some_and(|at| at <= now) { t.tick(&mut self.world) } }
        if let Some((id, _)) = self.rest.filter(|r| r.1 <= now) { (self.rest, self.rested) = (None, Some(id)) }
        if self.item_menu_due.is_some_and(|at| at <= now) { self.shut_item_menu(); }
        if self.just_set.is_some_and(|j| j.1 <= now) { self.just_set = None }
        if self.toast.as_ref().is_some_and(|t| t.until <= now) { self.toast = None }
        for l in self.lines.values_mut() { l.list.retain(|m| m.until > now) }
        self.look_again();
    }
    /// What the app needs to know after any of this: whether we're to be seen.
    pub fn see(&mut self) {
        self.tell_held();
        let on = self.wanted();
        if on != std::mem::replace(&mut self.seen, on) { self.world.say(PlayEvent::Shown(on)) }
    }
}
