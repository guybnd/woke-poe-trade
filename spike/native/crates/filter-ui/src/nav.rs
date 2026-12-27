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
pub enum Focus { Item(Str), Section(Cat), /** Base ranks: where a class's extra score is. */ ExtraScore, /** Levelling: a tile of Your build, by its id. */ Tile(Str) }

/// `picks`: searched items lying on the Preview's ground, newest first.
pub struct Nav { pub picks: Vec<Drop>, pub tab: Tab, pub loot: Loot, pub gear: Gear, pub query: SharedString, pub focus: Option<Focus>, /** The class a page's Legend button asks for. */ pub legend: Option<Kind>, trail: Vec<Stop> }
/// A place you came from. A step between Loot pages (`page`) goes when you leave
/// that tab; `query` comes back when the step was a jump.
struct Stop { tab: Tab, loot: Loot, page: bool, query: Option<SharedString> }
impl Default for Nav {
    fn default() -> Nav { Nav { picks: vec![], tab: Tab::Loot, loot: Loot::Priced(Kind::Currency), gear: Gear::Rares, query: "".into(), focus: None, legend: None, trail: vec![] } }
}
impl Nav {
    /// Whether this page is the one you see. One you don't see waits with its work until you do.
    pub fn on(&self, page: Loot) -> bool { self.tab == Tab::Loot && self.loot == page }
    pub fn on_gear(&self, page: Gear) -> bool { self.tab == Tab::Gear && self.gear == page }
    /// A tab you picked yourself. The way back to an earlier jump stays.
    pub fn pick_tab(&mut self, tab: Tab, cx: &mut Context<Self>) { self.turn_to(tab); cx.notify() }
    /// A page picked in the rail: Back steps through those too.
    pub fn pick(&mut self, loot: Loot, cx: &mut Context<Self>) {
        if self.on(loot) { return }
        if self.tab == Tab::Loot { self.leave(true, None) } else { self.turn_to(Tab::Loot) }
        self.loot = loot;
        cx.notify();
    }
    fn turn_to(&mut self, tab: Tab) {
        if tab != self.tab { self.trail.retain(|s| !s.page) }
        self.tab = tab;
    }
    fn leave(&mut self, page: bool, query: Option<SharedString>) {
        self.trail.push(Stop { tab: self.tab, loot: self.loot, page, query });
        if self.trail.len() > 20 { self.trail.remove(0); }
    }
    pub fn pick_gear(&mut self, gear: Gear, cx: &mut Context<Self>) { self.gear = gear; cx.notify() }
    /// A link on a page: Back returns here.
    pub fn go(&mut self, tab: Tab, loot: Option<Loot>, cx: &mut Context<Self>) {
        let (page, query) = (self.tab == Tab::Loot && tab == Tab::Loot, self.query.clone());
        if !page { self.trail.retain(|s| !s.page) }
        self.leave(page, Some(query));
        self.tab = tab;
        if let Some(l) = loot { self.loot = l }
        cx.notify();
    }
    /// The Legend on this page's class.
    pub fn ask_legend(&mut self, kind: Kind, cx: &mut Context<Self>) { self.legend = Some(kind); self.go(Tab::Legend, None, cx) }
    /// Opens an item's row on its page.
    pub fn open_item(&mut self, kind: Kind, name: Str, cx: &mut Context<Self>) { self.open(kind, Focus::Item(name), cx) }
    pub fn open(&mut self, kind: Kind, at: Focus, cx: &mut Context<Self>) {
        let to = Loot::Priced(kind);
        if !self.on(to) { self.go(Tab::Loot, Some(to), cx) }
        (self.focus, self.query) = (Some(at), "".into());
        cx.notify();
    }
    pub fn back(&mut self, cx: &mut Context<Self>) {
        let Some(s) = self.trail.pop() else { return };
        (self.tab, self.loot, self.focus) = (s.tab, s.loot, None);
        if let Some(q) = s.query { self.query = q }
        cx.notify();
    }
    /// Back past the steps between Loot pages, to where the last jump came from.
    pub fn back_out(&mut self, cx: &mut Context<Self>) { self.trail.retain(|s| !s.page); self.back(cx) }
    /// Where Back goes: a Loot page of this visit, and the last jump's place.
    pub fn behind(&self) -> (Option<Loot>, Option<(Tab, Loot)>) {
        (self.trail.last().filter(|s| s.page).map(|s| s.loot), self.trail.iter().rfind(|s| !s.page).map(|s| (s.tab, s.loot)))
    }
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

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{AppContext, TestAppContext};
    #[gpui::test]
    fn back_brings_the_search_too(cx: &mut TestAppContext) {
        let nav = cx.new(|_| Nav::default());
        nav.update(cx, |n, cx| {
            n.pick(Loot::AlwaysOn, cx);
            n.pick(Loot::Recipes, cx);
            assert_eq!(n.behind(), (Some(Loot::AlwaysOn), None));
            n.back(cx);
            assert!(n.on(Loot::AlwaysOn));
            n.pick_tab(Tab::Preview, cx);
            n.search("mageblood".into(), cx);
            n.open_item(Kind::Uniques, "Mageblood".into(), cx);
            assert_eq!((n.query.as_ref(), n.behind()), ("", (None, Some((Tab::Preview, Loot::AlwaysOn)))));
            // A page picked there is a step of its own, newer than the jump.
            n.pick(Loot::Recipes, cx);
            n.back(cx);
            assert!(n.on(Loot::Priced(Kind::Uniques)));
            n.pick(Loot::Recipes, cx);
            n.back_out(cx);
            assert_eq!((n.tab, n.query.as_ref(), n.behind()), (Tab::Preview, "mageblood", (None, None)));
        });
    }
}
