//! Item info with no window open: what its keys asked for, and where the window
//! stands for it. The window draws `Shown` and asks for things with `Do`.
use crate::bookmarks::{self, Bookmark};
use crate::links::{Keys, Named, Site, inner};
use crate::press::{About, Press, in_quotes};
use serde_json::{Value, json};
use std::sync::Arc;
use woke_feature::{Cx, Feature, Played};

pub const KIND: &str = crate::press::CARD;

/// What the window shows. A page's tabs are the window's own.
#[derive(Clone, Debug, PartialEq)]
pub enum View { Card(About), Page(Named, Site), Bookmarks }
#[derive(Clone, Debug)]
pub struct Shown {
    pub poe2: bool,
    /// Another number for each press: the same item asked for again starts anew.
    pub visit: u32,
    /// None: nothing was asked for yet. A card stays here once its window is shut: Undo brings that back.
    pub view: Option<Arc<View>>,
    pub keys: Keys,
    /// The key of the card, as in the settings.
    pub hotkey: Option<String>,
    pub bookmarks: Arc<Vec<Bookmark>>,
}
/// Where the mouse was as a key was pressed, for the side of the screen the window takes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place { /** Over the inventory's half. */ pub right: bool, /** The game's window. */ pub screen: (f64, f64) }
#[derive(Clone, Debug)]
pub enum Do {
    /// Without a place it stays on the side it was on.
    Press(Press, Option<Place>),
    /// From the card.
    Open(Site),
    Similar,
    /// Saves the page, or takes it out.
    Star { url: String, title: String },
    Remove(i64),
    Put(usize, Bookmark),
    /// Its window was shut, with the page of that visit.
    Closed(u32),
}

pub struct ItemInfo { poe2: bool, visit: u32, view: Option<Arc<View>>, at: Place, entry: Value, keys: Keys, bookmarks: Arc<Vec<Bookmark>> }
impl Default for ItemInfo { fn default() -> ItemInfo { ItemInfo { poe2: false, visit: 0, view: None, at: Place { right: false, screen: (16., 9.) }, entry: Value::Null, keys: Keys::default(), bookmarks: Arc::default() } } }

/// The game's side panel, by its height.
const PANEL: f64 = 986. / 1600.;
/// Its entry in the settings, before it was ever open (WidgetItemCheck.vue).
pub fn first() -> Value {
    json!({
        "wmTitle": "", "wmFlags": GOES, "wmZorder": "exclusive", "anchor": { "pos": "cl", "x": 35, "y": 50 },
        "hotkey": null, "wikiKey": null, "poedbKey": null, "craftOfExileKey": null, "stashSearchKey": null, "bookmarksKey": null, "bookmarks": [],
    })
}
/// The card goes with the overlay. A page is only out of sight, and back with it.
const GOES: [&str; 2] = ["hide-on-blur", "menu::skip"];
const STAYS: [&str; 2] = ["invisible-on-blur", "menu::skip"];

impl ItemInfo {
    /// The window at its place for what it shows now, open. Whether it's open is the overlay's to know, never in here.
    fn show(&mut self, view: View, at: Option<Place>, cx: &mut Cx<Self>) {
        let page = !matches!(view, View::Card(_));
        self.at = at.filter(|p| p.screen.0 > 0. && p.screen.1 > 0.).unwrap_or(self.at);
        self.visit += 1;
        self.view = Some(Arc::new(view));
        let panel = self.at.screen.1 * PANEL / self.at.screen.0 * 100.;
        let x = if self.at.right { 100. - panel } else { panel };
        // A page hangs from the top, so that its lower edge follows when it's made bigger.
        let (up, y) = if page { ("t", 6) } else { ("c", 50) };
        let anchor = json!({ "pos": format!("{up}{}", if self.at.right { "r" } else { "l" }), "x": x, "y": y });
        cx.change_tool(KIND, |w| (w["wmFlags"], w["anchor"]) = (json!(if page { STAYS } else { GOES }), anchor));
        self.take(cx);
        cx.open(KIND, Value::Null);
        cx.changed();
    }
    fn take(&mut self, cx: &Cx<Self>) {
        self.entry = cx.tool(KIND);
        let key = |k: &str| self.entry[k].as_str().and_then(inner);
        self.keys = Keys { sites: Site::ALL.map(|s| key(s.key())), bookmarks: key("bookmarksKey") };
        let saved = bookmarks::read(&self.entry);
        if *self.bookmarks != saved { self.bookmarks = Arc::new(saved) }
    }
    fn item(&self) -> Option<&Named> { match self.view.as_deref()? { View::Card(a) => Some(&a.item), View::Page(n, _) => Some(n), View::Bookmarks => None } }
    /// Changes the saved pages, in the settings as they are by now.
    fn saved(&mut self, f: impl FnOnce(&mut Value), cx: &mut Cx<Self>) { cx.change_tool(KIND, f); self.take(cx); cx.changed() }
}

impl Feature for ItemInfo {
    const KINDS: &'static [&'static str] = &[KIND];
    type State = Shown;
    type Do = Do;
    fn state(&self) -> Shown {
        Shown { poe2: self.poe2, visit: self.visit, view: self.view.clone(), keys: self.keys.clone(), hotkey: self.entry["hotkey"].as_str().filter(|k| !k.is_empty()).map(Into::into), bookmarks: self.bookmarks.clone() }
    }
    fn start(&mut self, cx: &mut Cx<Self>) {
        self.poe2 = cx.played().poe2();
        self.take(cx);
    }
    fn played(&mut self, was: &Played, cx: &mut Cx<Self>) {
        if was.game == cx.played().game { return }
        self.poe2 = cx.played().poe2();
        // The overlay shuts its window with the game it was of.
        self.view = None;
        cx.changed();
    }
    fn settings(&mut self, cx: &mut Cx<Self>) {
        let was = (self.keys.clone(), self.bookmarks.clone(), self.entry["hotkey"].clone());
        self.take(cx);
        if was != (self.keys.clone(), self.bookmarks.clone(), self.entry["hotkey"].clone()) { cx.changed() }
    }
    fn act(&mut self, what: Do, cx: &mut Cx<Self>) {
        match what {
            Do::Press(Press::Card(about), at) => self.show(View::Card(about), at, cx),
            Do::Press(Press::Page(item, site), at) => self.show(View::Page(item, site), at, cx),
            Do::Press(Press::Bookmarks, at) => self.show(View::Bookmarks, at, cx),
            Do::Press(Press::Similar(name), _) => cx.search_stash(&in_quotes(&name)),
            // Said by the app, or another tool's.
            Do::Press(Press::Map | Press::No(_), _) => {}
            Do::Open(site) => if let Some(item) = self.item().cloned() { self.show(View::Page(item, site), None, cx) },
            Do::Similar => if let Some(item) = self.item() { cx.search_stash(&in_quotes(&item.name)) },
            Do::Star { url, title } => self.saved(|w| bookmarks::toggle(w, &url, &title), cx),
            Do::Remove(id) => self.saved(|w| bookmarks::remove(w, id), cx),
            Do::Put(at, b) => self.saved(|w| bookmarks::put(w, at, &b), cx),
            Do::Closed(visit) => if visit == self.visit && !matches!(self.view.as_deref(), None | Some(View::Card(_))) { self.view = None; cx.changed() },
        }
    }
}
