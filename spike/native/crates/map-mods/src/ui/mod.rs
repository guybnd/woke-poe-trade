//! The Map mods window, as it was in MapRegexBuilder.vue and Poe2MapMods.vue,
//! and the card of a map you copied (`card`). Everything they show is in
//! `Shown`, everything they do is a `Do`.
pub(crate) mod bits;
mod card;
mod flow;
mod mods;
mod planner;
mod rows;
mod side;
mod tablet_looks;
mod tablets;

pub use card::MapCheckWindow;
use crate::bonus::Bonus;
use crate::entry::Entry;
use crate::feature::{Do, KIND, List, MapMods, Shown};
use futures::StreamExt;
use gpui::{AnyElement, App, Context, Entity, EventEmitter, FocusHandle, Focusable, IntoElement, Render, ScrollHandle, SharedString, Task, Window, div, prelude::*, px};
use rows::{Does, Rows};
use serde_json::{Value, json};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;
use woke_feature::Handle;
use woke_price::maps::settings::{Mode, Ratings};
use woke_price::maps::shared;
use woke_ui::parts::bits::keys;
use woke_ui::parts::choose::choose;
use woke_ui::parts::look::*;
use woke_ui::parts::on;
use woke_ui::parts::tabs::{Tab as Label, page, tab, tabs};
use woke_ui::text_input::{Field, FieldEvent};
use woke_window::{At, Body, Head, Say, Spec, Tall};

/// Tells the feature.
pub(crate) type Tell = Rc<dyn Fn(Do)>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tab { Mods(List), Planner, Juice, Trials, Expedition }
impl Tab {
    /// PoE 2's, as the settings name it.
    fn key(self) -> &'static str { match self { Tab::Mods(List::Tablets) => "tablet", Tab::Mods(_) => "waystone", Tab::Planner => "planner", Tab::Juice => "juice", Tab::Trials => "trials", Tab::Expedition => "expedition" } }
    fn of(key: &str) -> Tab { match key { "tablet" => Tab::Mods(List::Tablets), "planner" => Tab::Planner, "juice" => Tab::Juice, "trials" => Tab::Trials, "expedition" => Tab::Expedition, _ => Tab::Mods(List::Waystones) } }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Filter { All, Rated, Danger, Rewards, Trimmed, Down, Up }
/// What the list is of. Another one, and its order is made anew.
#[derive(Clone, Debug, PartialEq)]
struct View { tab: Tab, filter: Filter, sort: Option<Bonus>, typed: String, t17: bool, profile: u32, goal: String }

pub struct MapModsWindow {
    at: At,
    feature: Handle<MapMods>,
    focus: FocusHandle,
    seen: bool,
    /// The last note handed to the frame.
    told: u32,
    /// PoE 1's tab. PoE 2's is in the settings.
    tab: Tab,
    find: Entity<Field>,
    filter: Filter,
    sort: Option<Bonus>,
    /// The ratings the list is in the order of: a row being rated doesn't jump from under the mouse.
    order: Ratings,
    view: Option<View>,
    /// A preset was used: the order is made anew once it's in the settings.
    anew: Option<Arc<Entry>>,
    rows: Rows,
    /// What the rows were made of.
    made: Option<(Arc<Shown>, View)>,
    wantable: Vec<String>,
    /// How many mods there are, and how many of them rated.
    counts: (usize, usize),
    saving: Option<side::Saving>,
    copied: Option<Task<()>>,
    flash: Option<Task<()>>,
    right: ScrollHandle,
    plan: ScrollHandle,
    tablets: tablets::Tablets,
}
impl EventEmitter<Say> for MapModsWindow {}
impl Focusable for MapModsWindow { fn focus_handle(&self, _: &App) -> FocusHandle { self.focus.clone() } }

/// What a drawing of the window needs.
pub(crate) struct Now { pub s: Arc<Shown>, pub own: Arc<Entry>, pub tell: Tell }

impl MapModsWindow {
    pub fn new(at: At, feature: Handle<MapMods>, w: &mut Window, cx: &mut Context<Self>) -> MapModsWindow {
        let mut rings = feature.watch();
        cx.spawn(async move |this, cx| while rings.next().await.is_some() { if this.update(cx, |this, cx| { this.hear(cx); cx.notify() }).is_err() { break } }).detach();
        let find = cx.new(|cx| Field::new("", w, cx));
        cx.subscribe(&find, |_, _, e: &FieldEvent, cx| if matches!(e, FieldEvent::Changed) { cx.notify() }).detach();
        cx.observe(&find, |_, _, cx| cx.notify()).detach();
        MapModsWindow {
            at, told: feature.state().and_then(|s| s.note.as_ref().map(|n| n.n)).unwrap_or(0), feature, focus: cx.focus_handle(), seen: false, tab: Tab::Mods(List::Maps), find, filter: Filter::All, sort: None, order: Ratings::default(), view: None, anew: None,
            rows: Rows::default(), made: None, wantable: vec![], counts: (0, 0), saving: None, copied: None, flash: None, right: ScrollHandle::new(), plan: ScrollHandle::new(), tablets: Default::default(),
        }
    }
    /// What there is to show, unless you have just gone to the other game.
    fn now(&self) -> Option<Now> {
        let s = self.feature.state().filter(|s| s.poe2 == self.at.poe2)?;
        Some(Now { own: s.entry.clone()?, tell: self.tell(), s })
    }
    fn tell(&self) -> Tell { let f = self.feature.clone(); Rc::new(move |what| f.act(what)) }
    fn hear(&mut self, cx: &mut Context<Self>) {
        let Some(note) = self.feature.state().filter(|_| self.seen).and_then(|s| s.note.clone()).filter(|n| n.n != self.told) else { return };
        self.told = note.n;
        cx.emit(Say::Note(note.text.into(), None));
    }
    fn tab(&self, own: &Entry) -> Tab { if self.at.poe2 { Tab::of(own.raw["poe2"]["tab"].as_str().unwrap_or("")) } else { self.tab } }
    fn to_tab(&mut self, to: Tab, cx: &mut Context<Self>) {
        if self.at.poe2 { self.feature.act(Do::Tab(to.key())) } else { self.tab = to }
        self.list_all("", cx);
        self.tablets.sort_anew();
    }
    /// The whole list again, or what these words find in it.
    fn list_all(&mut self, find: &str, cx: &mut Context<Self>) {
        self.filter = Filter::All;
        self.find.update(cx, |f, cx| f.set(find.to_owned(), cx));
        cx.notify();
    }
    /// The order follows once the change just asked for is in.
    fn sort_after(&mut self, own: &Arc<Entry>) { self.anew = Some(own.clone()) }
    fn copy(&mut self, text: &str, cx: &mut Context<Self>) {
        if !woke_ui::copy(text, cx) { return cx.emit(Say::Note(woke_ui::NOT_COPIED.into(), None)) }
        self.copied = Some(cx.spawn(async move |this, cx| { cx.background_executor().timer(Duration::from_millis(1200)).await; let _ = this.update(cx, |this, cx| { this.copied = None; cx.notify() }); }));
        cx.notify();
    }
    /// "Edit rewards" on the card: they light up for a moment.
    fn show_rewards(&mut self, cx: &mut Context<Self>) {
        self.to_tab(Tab::Mods(if self.at.poe2 { List::Waystones } else { List::Maps }), cx);
        self.right.scroll_to_item(1);
        self.flash = Some(cx.spawn(async move |this, cx| { cx.background_executor().timer(Duration::from_millis(1200)).await; let _ = this.update(cx, |this, cx| { this.flash = None; cx.notify() }); }));
    }
    fn does(&self, n: &Now, tab: Tab) -> Does {
        let (tell, trial) = (n.tell.clone(), n.tell.clone());
        let profile = (!self.at.poe2).then(|| n.own.set.profile().name.clone().into());
        Does {
            rate: on(move |(second, key, r): (bool, String, _), _: &mut Window, _: &mut App| tell(match tab {
                Tab::Expedition => Do::Remnant(key, r), Tab::Mods(l) => Do::Rate(l, vec![key], r), _ => Do::Rate(if second { List::Waystones } else { List::Tablets }, vec![key], r),
            })),
            trial: on(move |(key, to), _: &mut Window, _: &mut App| trial(Do::Trial(key, to))), profile, popups: self.at.popups.clone(),
        }
    }
    fn tabs_of(&self, n: &Now) -> Vec<Label<Tab>> {
        let count = |l: Label<Tab>, n: usize| if n > 0 { l.count(n) } else { l };
        if self.at.poe2 {
            let set = &n.own.set.poe2;
            let trials = n.own.raw["poe2"]["trials"]["ratings"].as_object().map_or(0, |o| o.len());
            return vec![
                count(tab(Tab::Mods(List::Waystones), "Waystones").title("Waystone mods: rate them, see what each adds, and search the stash"), set.waystone.ratings.iter().count()),
                count(tab(Tab::Mods(List::Tablets), "Tablets").title("Precursor tablet mods, by tablet type"), n.own.raw["poe2"]["tablet"]["ratings"].as_object().map_or(0, |o| o.values().filter(|r| **r != "ok").count())),
                tab(Tab::Planner, "Planner").title("Pick a reward, select the waystone mods that add it, and search for waystones with enough of them"),
                tab(Tab::Juice, "Juice").title("Tablet and waystone mods by what you want more of"),
                count(tab(Tab::Trials, "Trials").title("Trial of Chaos modifiers and Sekhemas afflictions: rate their danger for your build"), trials),
                count(tab(Tab::Expedition, "Expedition").title("Remnant mods: mark the ones your build must skip. Logbooks and Sagas show them on the price check"), set.expedition.ratings.iter().count()),
            ];
        }
        let p = n.own.set.profile();
        let t17 = |m: &str| n.own.options(Mode::Maps).hide_t17 && n.s.book.as_ref().and_then(|b| b.one()).is_some_and(|b| b.lists.t17.contains(m));
        let rated = |m: Mode| p.ratings(m).iter().filter(|r| m != Mode::Maps || !t17(r.0)).count();
        vec![
            tab(Tab::Mods(List::Maps), "Maps").count(rated(Mode::Maps)), tab(Tab::Mods(List::Heist), "Heist").count(rated(Mode::Heist)), tab(Tab::Mods(List::Charts), "Charts").count(rated(Mode::Charts)),
            tab(Tab::Planner, "Planner").title("Pick a bonus and how many T17 mods give it, get a stash and trade search"),
        ]
    }
}

impl Body for MapModsWindow {
    const KIND: &'static str = KIND;
    fn spec(poe2: bool) -> Spec { Spec { title: "Map Mods", picture: Some(PICTURE), width: if poe2 { 1152. } else { 960. }, tall: Tall::Share(0.85), least: (760., 360.) } }
    fn first(_: bool) -> Value { let mut w = json!({}); shared::set_up(&mut w); w }
    fn head(&mut self, _: &mut Window, cx: &mut Context<Self>) -> Head {
        let Some(n) = self.now() else { return Head::default() };
        let mut head = Head { hotkey: n.own.raw["hotkey"].as_str().filter(|k| !k.is_empty()).map(Into::into), ..Head::default() };
        if !self.at.poe2 {
            let all = n.own.set.profiles.iter().map(|p| (p.id, SharedString::from(if p.name.is_empty() { "Unnamed".into() } else { p.name.clone() }))).collect();
            let tell = n.tell.clone();
            let pick = choose("build", &n.own.set.profile().id, all, &self.at.popups, on(move |id: u32, _: &mut Window, _: &mut App| tell(Do::Profile(id)))).max_w(px(180.));
            head.buttons = vec![div().body(SM).text_color(DIM).child("Build").into_any_element(), pick.into_any_element()];
        }
        let _ = cx;
        head
    }
    fn go(&mut self, to: &Value, _: &mut Window, cx: &mut Context<Self>) {
        if to["rewards"] == true { return self.show_rewards(cx) }
        if let Some(t) = to["tab"].as_str() {
            let mods = |poe1| Tab::Mods(if self.at.poe2 { List::Waystones } else { poe1 });
            // The other game's tabs have none here.
            let to = match t { "maps" => Some(mods(List::Maps)), "heist" => Some(mods(List::Heist)), "charts" => Some(mods(List::Charts)), "planner" => Some(Tab::Planner), "tablets" if self.at.poe2 => Some(Tab::Mods(List::Tablets)), k @ ("juice" | "trials" | "expedition") if self.at.poe2 => Some(Tab::of(k)), _ => None };
            if let Some(to) = to { self.to_tab(to, cx) }
        }
        if to["spot"] == "poe2-presets" { self.feature.act(Do::Fold(true)) }
    }
    fn shown(&mut self, on: bool, cx: &mut Context<Self>) {
        self.seen = on;
        self.feature.act(Do::Window(on));
        if on { self.view = None; self.tablets.sort_anew() } else { self.made = None }
        self.hear(cx);
        cx.notify();
    }
    fn back_out(&mut self, _: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.saving.take().is_some() { cx.notify(); return true }
        if !self.find.read(cx).text().is_empty() { self.find.update(cx, |f, cx| f.set("", cx)); return true }
        if self.now().is_some_and(|n| self.on_tablets(&n)) && self.tablets.back_out() { cx.notify(); return true }
        false
    }
    fn search_box(&self) -> Option<Entity<Field>> { self.now().filter(|n| !matches!(self.tab(&n.own), Tab::Planner | Tab::Juice)).map(|_| self.find.clone()) }
}
pub(crate) const PICTURE: &str = "/images/maps/normal.png";

impl Render for MapModsWindow {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let root = div().flex().flex_col().flex_1().min_h_0().body(MD);
        let Some(n) = self.now() else { return root };
        let at = self.tab(&n.own);
        let me = cx.weak_entity();
        let pick = on(move |to: Tab, _: &mut Window, cx: &mut App| { let _ = me.update(cx, |this, cx| this.to_tab(to, cx)); });
        let head = div().flex_none().px(px(8.)).pt(px(8.)).bg(ca(0, 0.18)).child(tabs("map-mods-tabs", &at, self.tabs_of(&n), woke_ui::look::art(self.at.poe2), pick, w, cx));
        let (left, right): (AnyElement, Option<Vec<AnyElement>>) = match at {
            Tab::Mods(List::Tablets) => (self.tablets(&n, w, cx), Some(self.tablets_side(&n, w, cx))),
            Tab::Mods(l) => (self.mods(&n, l, w, cx), Some(self.mods_side(&n, l, w, cx))),
            Tab::Planner => { let (a, b) = self.planner(&n, w, cx); (a, Some(vec![b])) }
            Tab::Expedition => (self.expedition(&n, w, cx), Some(vec![self.expedition_side(&n)])),
            Tab::Juice => (self.juice(&n, cx), None),
            Tab::Trials => (self.trials(&n, w, cx), None),
        };
        let right = right.map(|r| div().id("right").track_scroll(&self.right).flex().flex_col().flex_none().w(woke_ui::look::wide(336.)).min_h_0().overflow_y_scroll().border_l_1().border_color(LINE).bg(ca(0x1d1a16, 0.6)).children(r));
        root.child(head).child(page("map-mods-tabs", div().flex().flex_1().min_h_0().child(div().flex().flex_col().flex_1().min_w_0().min_h_0().child(left)).children(right), w, cx))
    }
}
pub(crate) fn key_of(k: &Value) -> Option<gpui::Div> { k.as_str().filter(|k| !k.is_empty()).map(keys) }
