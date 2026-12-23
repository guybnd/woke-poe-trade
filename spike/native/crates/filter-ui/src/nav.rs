//! Where you are in the editor, and the way back.
use gpui::{Context, SharedString};
use woke_loot::Str;
use woke_loot::cats::Kind;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tab { Loot, Gear, Style, Prices, Preview, Legend, History }
/// A page of the Loot tab's rail.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Loot { OwnRules, AlwaysOn, Priced(Kind), Chancing, Recipes, Levelling, Waystones, Charms, Flasks }

/// `seek`: an item the page you go to opens at.
pub struct Nav { pub tab: Tab, pub loot: Loot, pub query: SharedString, pub seek: Option<Str>, trail: Vec<(Tab, Loot)> }
impl Default for Nav {
    fn default() -> Nav { Nav { tab: Tab::Loot, loot: Loot::Priced(Kind::Currency), query: "".into(), seek: None, trail: vec![] } }
/// A page of the Gear tab's rail.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Gear { Rares, Ranks, Flasks, Tinctures, Charms, LifeMana }

/// `seek`: an item the page you go to opens at.
pub struct Nav { pub tab: Tab, pub loot: Loot, pub gear: Gear, pub query: SharedString, pub seek: Option<Str>, trail: Vec<(Tab, Loot)> }
impl Default for Nav {
    fn default() -> Nav { Nav { tab: Tab::Loot, loot: Loot::Priced(Kind::Currency), gear: Gear::Rares, query: "".into(), seek: None, trail: vec![] } }
}
impl Nav {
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
    pub fn back(&mut self, cx: &mut Context<Self>) { if let Some(t) = self.trail.pop() { (self.tab, self.loot) = t; cx.notify() } }
    pub fn behind(&self) -> Option<(Tab, Loot)> { self.trail.last().copied() }
    pub fn search(&mut self, query: SharedString, cx: &mut Context<Self>) { if self.query != query { self.query = query; cx.notify() } }
}
