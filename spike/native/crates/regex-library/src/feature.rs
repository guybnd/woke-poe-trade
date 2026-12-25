//! The Regex library as a part of the app that works with no window open
//! (SHARED.md): the list, and what is done to it. The keys of saved searches are
//! the settings' own (woke-settings, `StashSearch`): they work without this.
use crate::KIND;
use crate::change::{self, Draft, Undo};
use crate::list::{Library, Sort, read_if_new};
use crate::save::{self, Kept};
use crate::poe2;
use serde_json::{Value, json};
use std::sync::Arc;
use woke_feature::{Cx, Feature, Played};
use woke_tree::Change;

#[derive(Clone, Debug, PartialEq)]
pub struct Note { pub n: u32, pub text: String, pub undo: bool }

#[derive(Clone, Debug)]
pub struct Shown {
    pub poe2: bool,
    pub library: Arc<Library>,
    /// Keys of saved searches work, and are shown.
    pub keys: bool,
    /// What was put there last, for the window to show it.
    pub put: Option<(u32, i64)>,
    pub note: Option<Note>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Do {
    /// What the folder tree said was done. Its `Select`, `Focus` and `Copy` are the window's own.
    Tree(Vec<Change>),
    /// Into the game's search box.
    Search(i64),
    Sort(Sort),
    /// The form: the one it was opened on with the text it had, or a new one.
    Put(Option<(i64, String)>, Draft),
    /// It and the folders in it go, with all that is in them.
    RemoveFolder(String),
    /// Something built on poe.re.
    Save { name: String, text: String, folder: String },
    Say(String),
    Undo(u32),
    NoteOver(u32),
}

struct Said { n: u32, text: String, undo: Option<Undo> }
#[derive(Default)]
pub struct Regexes { poe2: bool, /** Its entry in the settings, as last read. */ tool: Value, library: Arc<Library>, put: Option<(u32, i64)>, count: u32, note: Option<Said> }

impl Regexes {
    fn read(&mut self, cx: &mut Cx<Self>) {
        if self.poe2 && poe2::needs(&cx.settings()) { cx.change(poe2::set_up) }
        if let Some(l) = read_if_new(&mut self.tool, cx.tool(KIND), self.poe2) { self.library = l; cx.changed() }
    }
    /// Changes this game's list, as it is saved now.
    fn at_list<R>(&mut self, cx: &mut Cx<Self>, f: impl FnOnce(&mut Value) -> R) -> Option<R> {
        let (poe2, mut out) = (self.poe2, None);
        cx.change_tool(KIND, |w| out = Some(f(change::list_mut(w, poe2))));
        self.read(cx);
        out
    }
    fn say(&mut self, text: impl Into<String>, undo: Option<Undo>, cx: &mut Cx<Self>) {
        self.count += 1;
        self.note = Some(Said { n: self.count, text: text.into(), undo });
        cx.changed();
    }
    fn search(&self, id: i64, cx: &Cx<Self>) { if let Some(r) = self.library.get(id) { cx.search_stash(&r.typed) } }
    fn remove(&mut self, ids: &[i64], cx: &mut Cx<Self>) {
        let name = match ids { [one] => self.library.get(*one).map(|r| r.shown().to_string()), _ => None };
        let Some(Some(undo)) = self.at_list(cx, |l| change::remove(l, ids)) else { return };
        let text = match name { Some(name) => format!("Removed \"{name}\""), None => format!("Removed {} strings", undo.count()) };
        self.say(text, Some(undo), cx);
    }
    fn tree(&mut self, all: Vec<Change>, cx: &mut Cx<Self>) {
        let saves = |c: &Change| matches!(c, Change::Order(_) | Change::Refile(..) | Change::Rename(..) | Change::Folders(_) | Change::OwnOrder);
        // In one save.
        if all.iter().any(saves) { self.at_list(cx, |l| for c in &all { change::apply(l, c) }); }
        for c in all {
            match c {
                Change::OwnOrder => self.say("Sorted by My order", None, cx),
                Change::Open(id) => self.search(id, cx),
                Change::Remove(ids) => self.remove(&ids, cx),
                Change::Note(text) => self.say(text, None, cx),
                _ => {}
            }
        }
    }
}

impl Feature for Regexes {
    const KINDS: &'static [&'static str] = &[KIND];
    const OWN_COPY: bool = true;
    type State = Shown;
    type Do = Do;

    fn state(&self) -> Shown {
        Shown { poe2: self.poe2, library: self.library.clone(), keys: self.tool["enableHotkeys"] != false, put: self.put, note: self.note.as_ref().map(|s| Note { n: s.n, text: s.text.clone(), undo: s.undo.is_some() }) }
    }
    fn start(&mut self, cx: &mut Cx<Self>) {
        self.poe2 = cx.played().poe2();
        self.read(cx);
    }
    fn settings(&mut self, cx: &mut Cx<Self>) { self.read(cx) }
    fn played(&mut self, was: &Played, cx: &mut Cx<Self>) {
        if was.game == cx.played().game { return }
        // The other game's list: what could be undone was this one's.
        (self.poe2, self.tool, self.library, self.put, self.note) = (cx.played().poe2(), Value::Null, Arc::default(), None, None);
        self.read(cx);
        cx.changed();
    }
    fn act(&mut self, what: Do, cx: &mut Cx<Self>) {
        match what {
            Do::Tree(all) => self.tree(all, cx),
            Do::Search(id) => self.search(id, cx),
            Do::Sort(s) => { self.at_list(cx, |l| change::sort(l, s)); }
            Do::Put(was, draft) => if let Some(id) = self.at_list(cx, |l| change::put(l, was.as_ref().map(|w| (w.0, w.1.as_str())), &draft)) {
                self.count += 1;
                self.put = Some((self.count, id));
                cx.changed();
            },
            Do::RemoveFolder(folder) => if let Some(undo) = self.at_list(cx, |l| change::remove_folder(l, &folder)) {
                let with = match undo.count() { 0 => String::new(), 1 => " and 1 string".into(), n => format!(" and {n} strings") };
                self.say(format!("Removed \"{folder}\"{with}"), Some(undo), cx)
            },
            Do::Save { name, text, folder } => {
                let (poe2, mut how) = (self.poe2, Kept::Off);
                cx.change(|s| how = save::save(s, poe2, &name, &text, &folder));
                self.read(cx);
                self.say(how.words(), None, cx)
            }
            Do::Say(text) => self.say(text, None, cx),
            Do::Undo(n) => if let Some(undo) = self.note.take_if(|s| s.n == n).and_then(|s| s.undo) {
                self.at_list(cx, |l| change::undo(l, undo));
                cx.changed();
            },
            Do::NoteOver(n) => if self.note.take_if(|s| s.n == n).is_some() { cx.changed() },
        }
    }
}
/// What a new entry of the tool in the settings has.
pub fn first() -> Value { json!({ "wmTitle": "Regex library", "anchor": { "pos": "tl", "x": 10, "y": 12 }, "enableHotkeys": true, "entries": crate::starters::poe1() }) }
