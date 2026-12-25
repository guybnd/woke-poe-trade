//! Trade searches as a part of the app that works with no window open
//! (SHARED.md): the hotkeys of saved searches, the list, and what a live search
//! on the trade site has brought. The site's page goes by `Shown::site`, with the
//! window shut too (`ui::led`), and answers with `Do::Rows`.
use crate::change::{self, Undo};
use crate::live::{Live, Rows};
use crate::saved::{Saved, Search, Sort, View};
use crate::{levelling, link};
use serde_json::Value;
use std::sync::Arc;
use woke_feature::{Cx, Feature, Played, Sound};
use woke_tree::Change;

pub const KIND: &str = "woke-trade-searches";

/// The search that's open on the trade site.
#[derive(Clone, Debug, PartialEq)]
pub struct Site {
    /// Another one each time a search is opened: the page is loaded anew, even with the same link.
    pub visit: u32,
    pub id: i64,
    pub url: String,
    /// It brings new results by itself: `woke_pages::signed::LIVE_ROWS` is run on it every `live::EVERY`, seen or not.
    pub live: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Note { pub n: u32, pub text: String, pub undo: bool }

#[derive(Clone, Debug)]
pub struct Shown {
    pub poe2: bool,
    pub saved: Arc<Saved>,
    /// The league they open in; empty until it's known.
    pub league: String,
    /// Off: each opens in the league it was saved in.
    pub follow: bool,
    /// Beep and flash when a live search has something new.
    pub ping: bool,
    /// Keys of saved searches work, and are shown.
    pub keys: bool,
    pub site: Option<Site>,
    pub live: Live,
    pub note: Option<Note>,
}
impl Shown {
    pub fn url(&self, s: &Search) -> String { if self.follow || s.preset { link::in_league(&s.url, &self.league, self.poe2).into_owned() } else { s.url.clone() } }
    /// The league it was saved in, when it opens in another.
    pub fn other_league(&self, s: &Search) -> Option<String> {
        if !self.follow || s.preset || self.league.is_empty() { return None }
        link::league(&s.url, self.poe2).filter(|l| *l != self.league)
    }
    /// For the clipboard, a line each.
    pub fn links(&self, ids: &[i64]) -> String { ids.iter().filter_map(|i| self.saved.get(*i)).map(|s| self.url(s)).collect::<Vec<_>>().join("\n") }
    /// The one that's open. None: nothing is.
    pub fn open(&self) -> Option<&Search> { self.saved.get(self.site.as_ref()?.id) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Where { /** The trade site in a window of the app. */ Here, /** The player's own browser. */ Browser }
#[derive(Clone, Debug, PartialEq)]
pub enum Do {
    /// What the folder tree said was done. Its `Select`, `Focus` and `Copy` are the window's own.
    Tree(Vec<Change>),
    Open(i64, Where),
    /// The site's window was closed.
    Close,
    Pin(i64),
    View(View),
    Sort(Sort),
    /// None: a plain folder.
    Icon(String, Option<String>),
    /// It and the folders in it go, their searches move up to the top.
    RemoveFolder(String),
    /// So many links are on the clipboard.
    Copied(usize),
    Undo(u32),
    NoteOver(u32),
    /// What was read there, on that visit's page.
    Rows(u32, Rows),
    /// The page of that visit is gone for good: you signed out, or it kept crashing.
    SiteOver(u32),
    /// Its card in the dock was closed, or the site was looked at.
    Seen,
    Ping(bool),
    /// The list is on screen.
    ListShown,
    /// Settings, at Trade searches.
    Settings,
}

struct Said { n: u32, text: String, undo: Option<Undo> }
#[derive(Default)]
pub struct Searches { poe2: bool, league: String, /** Its entry in the settings, as last read. */ tool: Value, saved: Arc<Saved>, site: Option<Site>, live: Live, visits: u32, notes: u32, note: Option<Said> }

impl Searches {
    pub fn new() -> Searches { Searches::default() }
    fn read(&mut self, cx: &mut Cx<Self>) {
        let tool = cx.tool(KIND);
        if tool == self.tool { return }
        self.saved = Arc::new(Saved::read(&tool, self.poe2));
        self.tool = tool;
        // Removed in Settings, or with a folder of a build.
        if self.site.as_ref().is_some_and(|s| self.saved.get(s.id).is_none()) { self.close() }
        cx.changed();
    }
    fn close(&mut self) { (self.site, self.live) = (None, Live::default()) }
    /// Changes this game's list, as it is saved now.
    fn at_list<R>(&mut self, cx: &mut Cx<Self>, f: impl FnOnce(&mut Value) -> R) -> Option<R> {
        let (poe2, mut out) = (self.poe2, None);
        cx.change_tool(KIND, |w| out = Some(f(change::list_mut(w, poe2))));
        self.read(cx);
        out
    }
    fn say(&mut self, text: impl Into<String>, undo: Option<Undo>, cx: &mut Cx<Self>) {
        self.notes += 1;
        self.note = Some(Said { n: self.notes, text: text.into(), undo });
        cx.changed();
    }
    fn open(&mut self, id: i64, at: Where, cx: &mut Cx<Self>) {
        let Some(s) = self.saved.get(id) else { return };
        let (url, live) = (self.state().url(s), s.is_live());
        if !link::valid(&url) { return }
        let now = cx.now();
        self.at_list(cx, |l| change::opened(l, id, now));
        if at == Where::Browser { return cx.link(&url) }
        self.visits += 1;
        self.close();
        self.site = Some(Site { visit: self.visits, id, url, live });
        cx.open(KIND, Value::Null);
        cx.changed();
    }
    fn remove(&mut self, ids: &[i64], cx: &mut Cx<Self>) {
        let name = match ids { [one] => self.saved.get(*one).map(|s| s.name.clone()), _ => None };
        let Some(Some(undo)) = self.at_list(cx, |l| change::remove(l, ids)) else { return };
        let text = match (&undo, name) {
            (Undo::Removed(out), _) if out.len() > 1 => format!("Removed {} searches", out.len()),
            (_, name) => format!("Removed \"{}\"", name.filter(|n| !n.is_empty()).unwrap_or("search".into())),
        };
        self.say(text, Some(undo), cx);
    }
    fn tree(&mut self, all: Vec<Change>, cx: &mut Cx<Self>) {
        let poe2 = self.poe2;
        let saves = |c: &Change| !matches!(c, Change::Select(_) | Change::Open(_) | Change::Remove(_) | Change::Copy(_) | Change::Note(_) | Change::Focus(_));
        if all.iter().any(saves) {
            // In one save: a folder that moved, its searches and the builds that show it.
            cx.change(|settings| {
                if let Some(w) = settings["widgets"].as_array_mut().and_then(|w| w.iter_mut().find(|w| w["wmType"] == KIND)) {
                    let list = change::list_mut(w, poe2);
                    for c in &all { change::apply(list, c) }
                }
                for c in &all { if let Change::Moved { from, to } = c { change::move_build_links(settings, poe2, from, to) } }
            });
            self.read(cx);
        }
        for c in all {
            match c {
                Change::OwnOrder => self.say("Sorted by My order", None, cx),
                Change::Open(id) => self.open(id, Where::Here, cx),
                Change::Remove(ids) => self.remove(&ids, cx),
                Change::Note(text) => self.say(text, None, cx),
                _ => {}
            }
        }
    }
}

impl Feature for Searches {
    const KINDS: &'static [&'static str] = &[KIND];
    type State = Shown;
    type Do = Do;

    fn state(&self) -> Shown {
        Shown {
            poe2: self.poe2, saved: self.saved.clone(), league: self.league.clone(), follow: self.tool["followLeague"] != false, ping: self.tool["liveAlert"] == true, keys: self.tool["enableHotkeys"] != false,
            site: self.site.clone(), live: self.live.clone(), note: self.note.as_ref().map(|s| Note { n: s.n, text: s.text.clone(), undo: s.undo.is_some() }),
        }
    }
    fn start(&mut self, cx: &mut Cx<Self>) {
        (self.poe2, self.league) = (cx.played().poe2(), cx.played().league.to_string());
        self.read(cx);
    }
    fn settings(&mut self, cx: &mut Cx<Self>) { self.read(cx) }
    fn played(&mut self, was: &Played, cx: &mut Cx<Self>) {
        self.league = cx.played().league.to_string();
        if was.game != cx.played().game {
            // The other game's list: what was open or could be undone was this one's.
            self.close();
            self.note = None;
            (self.poe2, self.tool) = (cx.played().poe2(), Value::Null);
            self.saved = Arc::default();
            self.read(cx);
        }
        cx.changed();
    }
    /// "5:overlay" opens it here, "5:external" in the player's browser.
    fn key(&mut self, _: &str, _: i64, what: &str, cx: &mut Cx<Self>) {
        let Some((id, at)) = what.split_once(':') else { return };
        let at = match at { "overlay" => Where::Here, "external" => Where::Browser, _ => return };
        if let Ok(id) = id.parse() { self.open(id, at, cx) }
    }
    fn act(&mut self, what: Do, cx: &mut Cx<Self>) {
        match what {
            Do::Tree(all) => self.tree(all, cx),
            Do::Open(id, at) => self.open(id, at, cx),
            Do::Close => { self.close(); cx.changed() }
            Do::Pin(id) => { self.at_list(cx, |l| change::pin(l, id)); }
            Do::View(v) => { self.at_list(cx, |l| change::view(l, v)); }
            Do::Sort(s) => { self.at_list(cx, |l| l["sort"] = s.key().into()); }
            Do::Icon(folder, icon) => { self.at_list(cx, |l| change::set_icon(l, &folder, icon.as_deref())); }
            Do::RemoveFolder(folder) => if let Some(undo) = self.at_list(cx, |l| change::remove_folder(l, &folder)) {
                self.say(format!("Deleted \"{folder}\". Its searches are at the top."), Some(undo), cx)
            },
            Do::Copied(n) => self.say(if n == 1 { "Copied the trade link".into() } else { format!("Copied {n} trade links") }, None, cx),
            Do::Undo(n) => if let Some(undo) = self.note.take_if(|s| s.n == n).and_then(|s| s.undo) {
                self.at_list(cx, |l| change::undo(l, undo));
                cx.changed();
            },
            Do::NoteOver(n) => if self.note.take_if(|s| s.n == n).is_some() { cx.changed() },
            Do::Rows(visit, rows) => if self.site.as_ref().is_some_and(|s| s.visit == visit && s.live) {
                let had = self.live.clone();
                if self.live.hear(rows) && self.tool["liveAlert"] == true { cx.sound(Sound::LiveSearch) }
                // Every 1.5 seconds the same: nothing is drawn anew for that.
                if self.live != had { cx.changed() }
            },
            Do::SiteOver(visit) => if self.site.as_ref().is_some_and(|s| s.visit == visit && s.live) {
                self.close();
                self.say("The live search stopped. Open it again from the list.", None, cx)
            },
            Do::Seen => if self.live.unseen > 0 { self.live.unseen = 0; cx.changed() },
            Do::Ping(on) => { cx.change_tool(KIND, |w| w["liveAlert"] = on.into()); self.read(cx) }
            Do::Settings => cx.open("settings", serde_json::json!({ "page": "Trade searches" })),
            // Added once for each game, when its list is first looked at.
            Do::ListShown => if !self.saved.levelling {
                let (poe2, league) = (self.poe2, if self.league.is_empty() { "Standard".into() } else { self.league.clone() });
                self.at_list(cx, |l| levelling::add(l, poe2, &league));
            },
        }
    }
}
