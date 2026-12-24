//! Where you are in the editor, and the way back.
use crate::drops::Drop;
use gpui::{Context, SharedString};
use woke_loot::Str;
use woke_loot::cats::{Cat, Kind};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tab { Loot, Gear, Style, Prices, Preview, Legend, History }
/// A page of the Loot tab's rail.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Loot { OwnRules, AlwaysOn, Priced(Kind), Chancing, Recipes, Levelling, Waystones, Charms, Flasks }

/// A page of the Gear tab's rail.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Gear { Rares, Ranks, Flasks, Tinctures, Charms, LifeMana }

/// What a page opens and scrolls to when a link brings you there.
#[derive(Debug, Clone, PartialEq)]
pub enum Focus { Item(Str), Section(Cat), /** Base ranks: where a class's extra score is. */ ExtraScore }

/// `picks`: searched items lying on the Preview's ground, newest first.
pub struct Nav { pub picks: Vec<Drop>, pub tab: Tab, pub loot: Loot, pub gear: Gear, pub query: SharedString, pub focus: Option<Focus>, trail: Vec<(Tab, Loot)> }
impl Default for Nav {
    fn default() -> Nav { Nav { picks: vec![], tab: Tab::Loot, loot: Loot::Priced(Kind::Currency), gear: Gear::Rares, query: "".into(), focus: None, trail: vec![] } }
}
impl Nav {
    /// Whether this page is the one you see. One you don't see waits with its work until you do.
    pub fn on(&self, page: Loot) -> bool { self.tab == Tab::Loot && self.loot == page }
    pub fn on_gear(&self, page: Gear) -> bool { self.tab == Tab::Gear && self.gear == page }
    /// A tab or page you picked yourself: no way back needed.
    pub fn pick_tab(&mut self, tab: Tab, cx: &mut Context<Self>) { self.trail.clear(); self.tab = tab; cx.notify() }
    pub fn pick(&mut self, loot: Loot, cx: &mut Context<Self>) { self.trail.clear(); (self.tab, self.loot) = (Tab::Loot, loot); cx.notify() }
    pub fn pick_gear(&mut self, gear: Gear, cx: &mut Context<Self>) { self.gear = gear; cx.notify() }
    /// A link on a page: Back returns here.
    pub fn go(&mut self, tab: Tab, loot: Option<Loot>, cx: &mut Context<Self>) {
        self.trail.push((self.tab, self.loot));
        if self.trail.len() > 20 { self.trail.remove(0); }
        self.tab = tab;
        if let Some(l) = loot { self.loot = l }
        cx.notify();
    }
    /// Opens an item's row on its page.
    pub fn open_item(&mut self, kind: Kind, name: Str, cx: &mut Context<Self>) { self.open(kind, Focus::Item(name), cx) }
    pub fn open(&mut self, kind: Kind, at: Focus, cx: &mut Context<Self>) {
        (self.focus, self.query) = (Some(at), "".into());
        let to = Loot::Priced(kind);
        if (self.tab, self.loot) == (Tab::Loot, to) { cx.notify() } else { self.go(Tab::Loot, Some(to), cx) }
    }
    pub fn back(&mut self, cx: &mut Context<Self>) { if let Some(t) = self.trail.pop() { (self.tab, self.loot) = t; cx.notify() } }
    pub fn behind(&self) -> Option<(Tab, Loot)> { self.trail.last().copied() }
    /// Puts a searched item on the Preview's ground, six at most.
    pub fn drop_item(&mut self, drop: Drop, cx: &mut Context<Self>) {
        self.picks.retain(|p| (&p.label, &p.facts) != (&drop.label, &drop.facts));
        self.picks.insert(0, drop);
        self.picks.truncate(6);
        cx.notify();
    }
    pub fn take_pick(&mut self, at: usize, cx: &mut Context<Self>) { if at < self.picks.len() { self.picks.remove(at); cx.notify() } }
    pub fn search(&mut self, query: SharedString, cx: &mut Context<Self>) { if self.query != query { self.query = query; cx.notify() } }
}
