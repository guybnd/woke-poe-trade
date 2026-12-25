//! League mechanics as a part of the app: it follows the game's log to tell
//! which mechanic you're in, and works out what's on the window and the card
//! away from the drawing.
use crate::betrayal::{self, Slot};
use crate::prefs::{self, Edit, Prefs};
use crate::rows::{Price, Row, Shown, prices, rows, scarabs};
use crate::table::{Mechanic, table};
use crate::zone::Zone;
use serde_json::Value;
use std::sync::Arc;
use woke_feature::zone::Said;
use woke_feature::{Cx, Feature, Log, Played};
use woke_net::prices::book::PriceBook;
use woke_net::prices::units::{PriceUnit, Rates};

pub const KIND: &str = "woke-mechanics";
/// An older place's instance is gone.
const BACK: i64 = 3_600_000;
pub const BETRAYAL: &str = "betrayal";
pub const EXPEDITION: &str = "expedition";
const WINDOW: usize = 0;
const CARD: usize = 1;

/// One mechanic with its prices.
#[derive(Clone, Debug)]
pub struct View {
    pub of: &'static Mechanic,
    pub groups: Vec<Shown>,
    pub scarabs: Vec<Row>,
}
/// For its window and card: cheap to make.
#[derive(Clone, Default)]
pub struct State {
    pub poe2: bool,
    /// When the prices are from; none before there are any.
    pub prices_at: Option<f64>,
    pub prefs: Arc<Prefs>,
    /// The one you're in, unless it's hidden.
    pub here: Option<&'static Mechanic>,
    /// The Expedition vendor who spoke here.
    pub vendor: Option<String>,
    /// The window's mechanic. Ready before it opens, so its first drawing is whole.
    pub open: Option<Arc<View>>,
    /// Of `here`, for the icon's card.
    pub card: Option<Arc<View>>,
    /// Betrayal's, when one of the two shows it.
    pub slots: Arc<Vec<Slot>>,
    pub rates: Rates,
    /// Its window's key, and its name if the player gave it one.
    pub hotkey: Option<String>,
    pub title: Option<String>,
    /// The player has the tool: what they pick is kept.
    pub kept: bool,
    /// It works for a window. Not after a fault: the window says so again.
    pub looked_at: bool,
}
pub enum Do {
    /// Its window came into sight, or went.
    Open(bool),
    Edit(Edit),
    /// Only one kind in the open mechanic's groups, or all again.
    Kind(Option<String>),
    /// The icon: opens on the mechanic you're in.
    OpenHere,
    /// The mechanic you're in doesn't come up again.
    HideHere,
}

struct From { book: Arc<PriceBook>, of: &'static Mechanic, skip_thin: bool, kind: Option<String> }
impl PartialEq for From { fn eq(&self, o: &From) -> bool { Arc::ptr_eq(&self.book, &o.book) && std::ptr::eq(self.of, o.of) && (self.skip_thin, &self.kind) == (o.skip_thin, &o.kind) } }

#[derive(Default)]
pub struct Mechanics {
    zone: Zone,
    tool: Value,
    unit: PriceUnit,
    looked_at: bool,
    /// Of that mechanic.
    kind: Option<(String, String)>,
    /// All prices of that book, while the window is open.
    book: Option<(Arc<PriceBook>, Arc<Vec<Price>>)>,
    /// The window's and the card's mechanic, and Betrayal's rewards, with what they were worked out from.
    made: [Option<(From, Arc<View>)>; 2],
    slots: Option<(Arc<PriceBook>, Arc<Prefs>, Arc<Vec<Slot>>)>,
    now: State,
}
/// The one the window has open: a new window's is the first that isn't the league's own.
pub fn opened(prefs: &Prefs, poe2: bool) -> &'static Mechanic {
    let t = table(poe2);
    let listed = |m: &&Mechanic| !prefs.hidden.contains(&m.id);
    t.find(&prefs.tab).filter(listed).or_else(|| t.mechanics.iter().filter(listed).find(|m| !m.league)).or_else(|| t.mechanics.iter().find(listed)).unwrap_or(&t.mechanics[0])
}
impl Mechanics {
    /// All of them: ten thousand in PoE 1, so they aren't kept for nobody.
    fn prices(&mut self, cx: &Cx<Self>) -> Option<Arc<Vec<Price>>> {
        let book = cx.prices();
        if book.is_empty() { self.book = None; return None }
        if let Some((of, all)) = &self.book && Arc::ptr_eq(of, book) { return Some(all.clone()) }
        let all = Arc::new(prices(book));
        self.book = Some((book.clone(), all.clone()));
        Some(all)
    }
    fn word(&self, key: &str) -> Option<String> { self.tool[key].as_str().filter(|t| !t.is_empty()).map(Into::into) }
    /// A mechanic with its prices, worked out again only when one of the two changed.
    fn view(&mut self, at: usize, of: &'static Mechanic, kind: Option<String>, cx: &Cx<Self>) -> Arc<View> {
        let (poe2, skip_thin) = (cx.played().poe2(), self.now.prefs.skip_thin);
        let from = From { book: cx.prices().clone(), of, skip_thin, kind };
        if let Some((was, v)) = &self.made[at] && *was == from { return v.clone() }
        // The window's and the card's are the same, but for one.
        let plain = of.id != EXPEDITION || poe2;
        if plain && let Some((was, v)) = &self.made[1 - at] && *was == from {
            let v = v.clone();
            self.made[at] = Some((from, v.clone()));
            return v
        }
        let all = self.prices(cx).unwrap_or_default();
        let groups = of.groups.iter().map(|g| match at {
            // Its vendors' currencies all show on the card, thin or not.
            CARD if !plain => Shown { rows: rows(g, &all, |_| false), only_thin: false, ..Shown::of(g, &all, skip_thin, None, poe2) },
            _ => Shown::of(g, &all, skip_thin, from.kind.as_deref(), poe2),
        }).collect();
        let v = Arc::new(View { of, groups, scarabs: scarabs(of, &all) });
        self.made[at] = Some((from, v.clone()));
        v
    }
    fn slots(&mut self, cx: &Cx<Self>) -> Arc<Vec<Slot>> {
        let (book, prefs) = (cx.prices().clone(), self.now.prefs.clone());
        if let Some((b, p, s)) = &self.slots && Arc::ptr_eq(b, &book) && p.stars == prefs.stars && p.own == prefs.own { return s.clone() }
        let all = self.prices(cx).unwrap_or_default();
        let s = Arc::new(betrayal::slots(&all, &prefs.stars, |k| prefs.own.get(k).cloned()));
        self.slots = Some((book, prefs, s.clone()));
        s
    }
    /// Works out what the window and the card show.
    fn work(&mut self, cx: &mut Cx<Self>) {
        cx.changed();
        let poe2 = cx.played().poe2();
        let prefs = Arc::new(Prefs::read(&self.tool, poe2));
        let here = self.zone.mechanic.as_deref().and_then(|id| table(poe2).find(id)).filter(|m| !prefs.hidden.contains(&m.id));
        let open = opened(&prefs, poe2);
        self.now = State {
            poe2, prices_at: cx.prices().updated_at.filter(|_| !cx.prices().is_empty()), prefs, here, vendor: self.zone.vendor.clone(), rates: cx.prices().rates(self.unit),
            hotkey: self.word("hotkey"), title: self.word("wmTitle"), kept: !self.tool.is_null(), looked_at: self.looked_at, ..State::default()
        };
        if !self.looked_at || self.kind.as_ref().is_some_and(|k| open.id != k.0) { self.kind = None }
        self.now.open = Some(self.view(WINDOW, open, self.kind.as_ref().map(|k| k.1.clone()), cx));
        self.now.card = here.map(|m| self.view(CARD, m, None, cx));
        if open.id == BETRAYAL || here.is_some_and(|m| m.id == BETRAYAL) { self.now.slots = self.slots(cx) } else { self.slots = None }
        if here.is_none() { self.made[CARD] = None }
        if !self.looked_at { self.book = None }
    }
    /// The settings as they are now. True: something of its own is other than before.
    fn look(&mut self, cx: &Cx<Self>) -> bool {
        let now = (cx.tool(KIND), woke_choices::unit(&cx.settings(), cx.played().poe2()));
        let other = now.0 != self.tool || now.1 != self.unit;
        (self.tool, self.unit) = now;
        other
    }
    fn edit(&self, e: Edit, cx: &Cx<Self>) {
        // Nobody has the tool: nothing is kept for it.
        if self.tool.is_null() { return }
        let poe2 = cx.played().poe2();
        cx.change_tool(KIND, |w| prefs::change(w, poe2, e));
    }
}
impl Feature for Mechanics {
    const KINDS: &'static [&'static str] = &[KIND];
    type State = State;
    type Do = Do;

    fn state(&self) -> State { self.now.clone() }
    fn start(&mut self, cx: &mut Cx<Self>) {
        self.look(cx);
        self.work(cx);
    }
    fn act(&mut self, what: Do, cx: &mut Cx<Self>) {
        match what {
            Do::Open(on) => { self.looked_at = on; self.work(cx) }
            // The settings come back changed, and with them the rest.
            Do::Edit(e) => self.edit(e, cx),
            Do::Kind(kind) => { self.kind = kind.map(|k| (opened(&self.now.prefs, self.now.poe2).id.clone(), k)); self.work(cx) }
            Do::OpenHere => if let Some(m) = self.now.here && self.now.prefs.tab != m.id && !self.tool.is_null() {
                // At once: the window is about to be drawn, and the settings take a moment.
                self.tool["tab"] = m.id.clone().into();
                self.work(cx);
                self.edit(Edit::Tab(m.id.clone()), cx)
            },
            Do::HideHere => if let Some(m) = self.now.here { self.edit(Edit::Hide(m.id.clone()), cx) },
        }
    }
    fn back_to(&self, cx: &Cx<Self>) -> Option<i64> { Some(cx.now() - BACK) }
    fn log(&mut self, log: Log<'_>, cx: &mut Cx<Self>) {
        let t = table(cx.played().poe2());
        let was = (self.zone.mechanic.clone(), self.zone.vendor.clone());
        let mut to = None;
        for l in log.lines() {
            // The game was started: whatever was read before that is of an evening that ended.
            if matches!(l.said, Some(Said::Opening)) { self.zone.away(); to = None; continue }
            if let Some(m) = self.zone.hear(t, &l.text, l.said.as_ref()) && !self.now.prefs.hidden.iter().any(|h| h == m) { to = Some(m.to_string()) }
        }
        // What is read back tells where you are; what you last looked at stays open.
        if log.live() && let Some(id) = to && self.now.prefs.follow && self.now.prefs.tab != id { self.edit(Edit::Tab(id), cx) }
        if was != (self.zone.mechanic.clone(), self.zone.vendor.clone()) { self.work(cx) }
    }
    fn played(&mut self, was: &Played, cx: &mut Cx<Self>) {
        let now = cx.played();
        let shut = was.running && !now.running;
        if was.same_place(now) && !shut { return }
        // You're nowhere once the game is shut.
        if was.game != now.game { self.zone = Zone::default(); self.kind = None } else if shut { self.zone.away() }
        self.look(cx);
        self.work(cx);
    }
    fn prices(&mut self, cx: &mut Cx<Self>) { self.work(cx) }
    fn settings(&mut self, cx: &mut Cx<Self>) { if self.look(cx) { self.work(cx) } }
}
