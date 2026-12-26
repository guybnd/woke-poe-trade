//! Atlas strategies as a part of the app that works with no window open: the list and what is done
//! to it, the atlas tree's data, what each strategy earned, and trees out of screenshots. PoE 1's.
use crate::KIND;
use crate::code;
use crate::loadout::{Thread, read_guide};
use crate::model::{DATA_URL, Model};
use crate::planner;
use crate::shots::{self, Look, Read};
use crate::strategies::{self as ops, Edit, Library, Set, Strategy};
use crate::tree::{code_of, decode, encode, expand, short_links, trim_end};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::Arc;
use woke_base::text::trim;
use woke_feature::{Asked, Cx, Feature, Lane, Played, topics};
use woke_net::prices::list::List as Prices;
use woke_net::prices::units::Rates;
use woke_regex_library::save::{self, Entry, Gone, Kept};
use woke_sessions::rates::RateTime;
use woke_tree::{Change, paths};

const WORTH: &str = "woke-net-worth";
const WORTH_DOCS: &str = "net-worth";
/// The tree the app came with is up because the download failed: it's tried again after this long.
const RETRY: i64 = 60_000;

#[derive(Clone, Debug, PartialEq)]
pub struct Note { pub n: u32, pub text: String, pub undo: bool }
/// Of Net worth's runs with a strategy's name.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Earned { pub runs: u64, pub maps: u64, pub fights: u64, /** In chaos. */ pub per_hour: Option<f64>, pub per_map: Option<f64> }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum How { Reading, Read, NoTree, Format, TooBig, Failed }
/// A picture of the atlas tree. `own`: passives in it; `new`: those no other picture has.
#[derive(Clone, Debug, PartialEq)]
pub struct Shot { pub id: u32, pub how: How, pub own: usize, pub new: usize }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Import { pub busy: bool, /** Goes up with each that came in. */ pub done: u32, pub error: Option<String>, pub shots: Vec<Shot>, /** In all the pictures together. */ pub passives: usize, /** Of them, those no lit line showed. */ pub guessed: usize }

#[derive(Clone, Default)]
pub struct Shown {
    pub poe2: bool,
    pub library: Arc<Library>,
    /// Of each strategy; one from before the Regex library kept them first.
    pub regexes: Arc<BTreeMap<i64, Vec<Entry>>>,
    pub regexes_on: bool,
    pub worth_on: bool,
    /// By name.
    pub earned: Arc<HashMap<String, Earned>>,
    pub prices: Option<Arc<Prices>>,
    pub rates: Rates,
    pub prices_at: Option<f64>,
    pub tree: Option<Arc<Model>>,
    /// Why there is no tree to draw. Neither: it's on its way.
    pub no_tree: Option<String>,
    /// One was just made: its name is typed next.
    pub new: Option<(u32, i64)>,
    pub import: Import,
    pub note: Option<Note>,
}
impl Shown {
    pub fn regexes_of(&self, id: i64) -> &[Entry] { self.regexes.get(&id).map_or(&[], |r| r) }
    /// To share them. `base`: the folder they are all in. One from before the library is in the strategy itself.
    pub fn code(&self, all: &[&Strategy], base: &str) -> String {
        code::write(&all.iter().map(|s| (*s, self.regexes_of(s.id).iter().filter(|r| r.window != 0).map(|r| (r.name.clone(), r.text.clone())).collect())).collect::<Vec<_>>(), base)
    }
}

#[derive(Clone, Debug)]
pub enum Do {
    /// What the folder tree said was done. Its `Focus`, `Open` and `Copy` are the window's own.
    Tree(Vec<Change>),
    Edit(Edit),
    New(String),
    Duplicate(i64),
    SaveAs(i64, String),
    /// It and the folders in it go, with all that is in them.
    RemoveFolder(String),
    /// Into the game's search box.
    Search(String),
    AddRegex(i64, String, String),
    RemoveRegex(Entry),
    /// Switches that tool on.
    RegexLibrary,
    /// Its folder there, with the window in front.
    ShowRegexes(i64),
    /// Net worth's past runs.
    ShowRuns,
    /// A slot of a strategy, by its place.
    DropThread(i64, usize),
    /// The tree's data is needed now. `again`: it failed, and "Try again" was clicked.
    Need { again: bool },
    /// A link, a guide's text or a strategy code; or what the pictures show.
    Import { text: String, name: String, into: String },
    /// A PNG or JPEG file's bytes.
    Shot(u32, Arc<Vec<u8>>),
    DropShot(u32),
    /// The import box went: its pictures too.
    ImportOver,
    Say(String),
    Undo(u32),
    NoteOver(u32),
}
enum Undo { Strategies(ops::Undo), Threads(i64, Vec<Thread>), Regex(Gone), Library }
struct Said { n: u32, text: String, undo: Option<Undo> }
struct Picture { id: u32, how: How, /** Base64 of the file, until it's imported: another tree's data reads it again. */ data: Arc<Vec<u8>>, lines: Vec<bool>, rings: Vec<bool> }

pub struct Atlas {
    /// The folder the app came with: its pictures, and its own copy of the tree.
    own: fn() -> PathBuf,
    /// The number of its entry in the settings.
    at: i64,
    now: Shown,
    count: u32,
    note: Option<Said>,
    /// Net worth's runs by name, of this league.
    board: Value,
    // ---- the tree's data ----
    /// The address it's being got from, or was.
    url: String,
    getting: bool,
    /// Kept long enough ago to look for a newer one, once someone wants the tree.
    old: bool,
    /// A window or the key asked for it.
    wanted: bool,
    /// The app's own copy is up, since then.
    spare: Option<i64>,
    // ---- pictures ----
    pictures: Vec<Picture>,
    look: Option<(Arc<Model>, Arc<Look>)>,
    reading: bool,
}
impl Atlas {
    pub fn new(own: fn() -> PathBuf) -> Atlas { Atlas { own, at: 0, now: Shown::default(), count: 0, note: None, board: Value::Null, url: String::new(), getting: false, old: false, wanted: false, spare: None, pictures: vec![], look: None, reading: false } }

    fn read(&mut self, cx: &mut Cx<Self>) {
        if self.now.poe2 { return }
        let (settings, tool) = (cx.settings(), cx.tool(KIND));
        self.at = tool["wmId"].as_i64().unwrap_or(0);
        let library = Library::read(&tool);
        let regexes = library.all.iter().map(|s| (s.id, ops::regexes(&settings, s))).filter(|r| !r.1.is_empty()).collect();
        if library != *self.now.library { self.now.library = Arc::new(library) }
        if regexes != *self.now.regexes { self.now.regexes = Arc::new(regexes) }
        self.now.regexes_on = save::is_on(&settings);
        self.now.worth_on = !cx.tool(WORTH).is_null() && !settings["woke"]["off"].as_array().is_some_and(|o| o.iter().any(|o| o == "net-worth"));
        self.price(cx);
        cx.changed();
        // The key that draws it on the game's tree doesn't wait for it then.
        if self.now.library.picked().is_some_and(|s| !self.now.library.tree_of(s).is_empty()) { self.load(cx) }
    }
    /// Changes the settings as they are now.
    fn set<R>(&mut self, cx: &mut Cx<Self>, f: impl FnOnce(&mut Value, i64) -> R) -> Option<R> {
        let (at, mut out) = (self.at, None);
        cx.change(|s| out = Some(f(s, at)));
        self.read(cx);
        out
    }
    fn edit(&mut self, e: Edit, cx: &mut Cx<Self>) { let now = cx.now() as f64; self.set(cx, |s, at| ops::edit(s, at, &e, now)); }
    fn say(&mut self, text: impl Into<String>, undo: Option<Undo>, cx: &mut Cx<Self>) {
        self.count += 1;
        self.note = Some(Said { n: self.count, text: text.into(), undo });
        cx.changed();
    }
    fn price(&mut self, cx: &Cx<Self>) {
        let book = cx.prices();
        self.now.rates = book.rates(woke_choices::unit(&cx.settings(), false));
        self.now.prices_at = book.updated_at.filter(|_| !book.is_empty());
        self.now.prices = (!book.is_empty()).then(|| book.list());
    }

    // ---- what they earned ----

    fn read_board(&mut self, cx: &mut Cx<Self>) {
        let league = cx.played().league.clone();
        self.board = if league.is_empty() { Value::Null } else { cx.ask("doc-get", &json!({ "collection": WORTH_DOCS, "key": board(&league) })).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default() };
        self.earned(cx)
    }
    fn earned(&mut self, cx: &mut Cx<Self>) {
        let now = earned(&self.board, &cx.played().league, RateTime::of(&cx.settings()));
        if now != *self.now.earned { self.now.earned = Arc::new(now); cx.changed() }
    }

    // ---- the list ----

    fn remove(&mut self, ids: &[i64], cx: &mut Cx<Self>) {
        let name = match ids { [one] => self.now.library.get(*one).map(|s| s.shown().to_string()), _ => None };
        let Some(Some(undo)) = self.set(cx, |s, at| ops::remove(s, at, ids)) else { return };
        let text = match name { Some(n) => format!("Removed \"{n}\""), None => format!("Removed {} strategies", undo.count()) };
        self.say(text, Some(Undo::Strategies(undo)), cx)
    }
    fn tree(&mut self, all: Vec<Change>, cx: &mut Cx<Self>) {
        let saves = |c: &Change| matches!(c, Change::Order(_) | Change::Refile(..) | Change::Rename(..) | Change::Folders(_) | Change::OwnOrder | Change::Select(_));
        if all.iter().any(saves) { self.set(cx, |s, at| ops::apply(s, at, &all)); }
        for c in all {
            match c {
                Change::OwnOrder => self.say("Sorted by My order", None, cx),
                Change::Remove(ids) => self.remove(&ids, cx),
                Change::Note(text) => self.say(text, None, cx),
                _ => {}
            }
        }
    }
    /// A new one, with its tree open.
    fn add(&mut self, s: &[(Strategy, code::Regexes)], cx: &mut Cx<Self>) -> Vec<i64> {
        let now = cx.now() as f64;
        self.set(cx, |v, at| {
            let ids: Vec<i64> = s.iter().map(|(s, with)| ops::add(v, at, s, with, now)).collect();
            if let [first, _, ..] = ids[..] { ops::edit(v, at, &Edit::Select(Some(first)), now) }
            ops::edit(v, at, &Edit::HideTree(false), now);
            ids
        }).unwrap_or_default()
    }

    // ---- the tree's data (widget.ts) ----

    fn address(&self) -> String { let u = trim(&self.now.library.data_url); if u.is_empty() { DATA_URL.into() } else { u.into() } }
    /// What is kept here, else the app's own: at once.
    fn load(&mut self, cx: &mut Cx<Self>) {
        let url = self.address();
        if self.now.poe2 || self.url == url { return }
        (self.url, self.getting, self.old, self.spare, self.now.no_tree) = (url.clone(), true, false, None, None);
        cx.changed();
        cx.ask_later(Lane::Files, "atlas-data-kept", json!({ "url": url }), move |a, f, cx| {
            if f.url != url { return }
            f.getting = false;
            let kept: Value = a.ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
            let there = f.draws(&kept["data"], &url).is_ok();
            f.old = !there || kept["fresh"] != true;
            if !there && url == DATA_URL { f.own_copy(cx) }
            cx.changed();
            f.pictures_again(cx);
            // It was wanted before it was known to be old, or nothing else is there to show.
            if f.now.tree.is_none() || f.old && f.wanted { f.download(cx) }
        });
    }
    fn draws(&mut self, data: &Value, url: &str) -> Result<(), String> {
        if data.is_null() { return Err("There is no data".into()) }
        let m = Model::read(data, url, &(self.own)()).map_err(|e| format!("The atlas tree can't be drawn: {e}"))?;
        (self.now.tree, self.now.no_tree, self.spare) = (Some(Arc::new(m)), None, None);
        Ok(())
    }
    /// The tree the app came with: a league behind at worst.
    fn own_copy(&mut self, cx: &mut Cx<Self>) {
        let data = std::fs::read((self.own)().join("spare-tree/data.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        if self.draws(&data, DATA_URL).is_ok() { self.spare = Some(cx.now()) }
    }
    fn need(&mut self, again: bool, cx: &mut Cx<Self>) {
        if self.now.poe2 { return }
        self.wanted = true;
        self.load(cx);
        let behind = self.spare.is_some_and(|at| cx.now() - at >= RETRY);
        if again || self.old || behind || self.now.no_tree.is_some() && self.now.tree.is_none() { self.download(cx) }
    }
    fn download(&mut self, cx: &mut Cx<Self>) {
        if self.getting { return }
        let url = self.url.clone();
        (self.getting, self.old, self.now.no_tree) = (true, false, None);
        if self.spare.is_some() { self.spare = Some(cx.now()) }
        cx.changed();
        cx.ask_later(Lane::Aside, "atlas-data-download", json!({ "url": url }), move |a, f, cx| {
            if f.url != url { return }
            f.getting = false;
            let new: Result<Value, String> = a.and_then(|t| serde_json::from_str(&t).map_err(|e| e.to_string()));
            let done = match new {
                // The one that's kept, and maybe couldn't be drawn.
                Ok(Value::Null) => if f.now.tree.is_some() { Ok(()) } else { Err("The atlas tree can't be drawn: its data has another form now".into()) },
                Ok(data) => f.draws(&data, &url).map(|()| cx.ask_later(Lane::Files, "atlas-data-keep", json!({ "url": url }), |_, _, _| {})),
                Err(e) => Err(e),
            };
            // One that can be drawn stays up.
            if let Err(e) = done && f.now.tree.is_none() { f.now.no_tree = Some(e) }
            cx.changed();
            f.pictures_again(cx)
        });
    }

    // ---- import ----

    fn failed(&mut self, e: String, cx: &mut Cx<Self>) { (self.now.import.busy, self.now.import.error) = (false, Some(e)); cx.changed() }
    fn imported(&mut self, all: &[(Strategy, code::Regexes)], cx: &mut Cx<Self>) {
        let n = self.add(all, cx).len();
        self.over();
        self.now.import.done += 1;
        if n > 1 { self.say(format!("Imported {n} strategies"), None, cx) }
        cx.changed();
    }
    fn import(&mut self, text: String, name: String, into: String, cx: &mut Cx<Self>) {
        if self.now.import.busy || self.pictures.iter().any(|p| p.how == How::Reading) { return }
        self.now.import.error = None;
        let (text, name, into) = (trim(&text).to_string(), trim(&name).to_string(), paths::clean(&into));
        // Pictures win over a text that was left in the box.
        if let Some(read) = self.passives(None).filter(|r| !r.nodes.is_empty()) {
            let s = Strategy { name: if name.is_empty() { "From screenshot".into() } else { name }, tree: encode(&read.nodes, &[]), folder: into, ..Strategy::default() };
            return self.imported(&[(s, vec![])], cx)
        }
        if text.is_empty() { return cx.changed() }
        if code::is_code(&text) {
            return match code::read(&text) {
                Ok(mut all) => {
                    for (s, _) in &mut all { s.folder = paths::clean(&format!("{into}/{}", s.folder)) }
                    if let [(one, _)] = &mut all[..] && !name.is_empty() { one.name = name }
                    self.imported(&all, cx)
                }
                Err(e) => self.failed(e, cx),
            }
        }
        self.now.import.busy = true;
        cx.changed();
        let asked = short_links(&text);
        self.open_short(asked, HashMap::new(), (text, name, into), cx)
    }
    /// One after the other, then the text is read.
    fn open_short(&mut self, mut left: Vec<String>, mut codes: HashMap<String, String>, of: (String, String, String), cx: &mut Cx<Self>) {
        let Some(id) = left.pop() else { return self.read_text(&codes, of, cx) };
        cx.ask_later(Lane::Aside, "atlas-short-link", json!({ "id": id }), move |a: Asked, f: &mut Self, cx| {
            // The box was shut meanwhile.
            if !f.now.import.busy { return }
            if let Some(c) = a.ok().and_then(|t| serde_json::from_str(&t).ok()) { codes.insert(id, c); }
            f.open_short(left, codes, of, cx)
        });
    }
    fn read_text(&mut self, codes: &HashMap<String, String>, (text, name, into): (String, String, String), cx: &mut Cx<Self>) {
        let model = self.now.tree.clone();
        let full = match expand(&text, codes).and_then(|t| planner::rewrite(&t, model.as_deref()).map_err(|e| if model.is_none() { self.now.no_tree.clone().unwrap_or(e) } else { e })) { Ok(t) => t, Err(e) => return self.failed(e, cx) };
        let lone = !full.contains(woke_base::text::is_space) && code_of(&full).is_some();
        // A link alone that holds no tree would come in as a strategy with nothing in it.
        if lone && let Err(e) = decode(trim_end(&full)) { return self.failed(e, cx) }
        let mut s = if lone { Strategy { name: "Imported tree".into(), tree: trim_end(&full).into(), ..Strategy::default() } } else { read_guide(&full) };
        if !name.is_empty() { s.name = name }
        s.folder = into;
        self.imported(&[(s, vec![])], cx)
    }

    // ---- pictures of the game's tree (ShotTray.vue) ----

    fn over(&mut self) { self.pictures.clear(); self.now.import = Import { done: self.now.import.done, ..Import::default() } }
    fn look(&mut self) -> Option<Arc<Look>> {
        let m = self.now.tree.clone()?;
        if self.look.as_ref().is_none_or(|l| !Arc::ptr_eq(&l.0, &m)) { self.look = Some((m.clone(), Arc::new(Look::new(&m, m.on_screen().clone())))) }
        self.look.as_ref().map(|l| l.1.clone())
    }
    /// What they show together, but for one of them, or one alone.
    fn passives(&self, of: Option<(u32, bool)>) -> Option<Read> {
        let (m, look) = self.look.as_ref()?;
        let all: Vec<&Picture> = self.pictures.iter().filter(|p| p.how == How::Read && of.is_none_or(|(id, alone)| (p.id == id) == alone)).collect();
        (!all.is_empty()).then(|| shots::read(m, look, &all.iter().map(|p| p.lines.clone()).collect::<Vec<_>>(), &all.iter().map(|p| p.rings.clone()).collect::<Vec<_>>()))
    }
    fn count_up(&mut self, cx: &mut Cx<Self>) {
        let all = self.passives(None).unwrap_or_default();
        let count = |of| self.passives(Some(of)).map_or(0, |r| r.nodes.len());
        self.now.import.shots = self.pictures.iter().map(|p| if p.how == How::Read { Shot { id: p.id, how: p.how, own: count((p.id, true)), new: all.nodes.len().saturating_sub(count((p.id, false))) } } else { Shot { id: p.id, how: p.how, own: 0, new: 0 } }).collect();
        (self.now.import.passives, self.now.import.guessed) = (all.nodes.len(), all.joined);
        cx.changed();
    }
    /// Another tree is there: each is read for that.
    fn pictures_again(&mut self, cx: &mut Cx<Self>) {
        if self.pictures.is_empty() || self.look.as_ref().zip(self.now.tree.as_ref()).is_some_and(|(l, m)| Arc::ptr_eq(&l.0, m)) { return }
        for p in self.pictures.iter_mut().filter(|p| p.how == How::Read) { p.how = How::Reading }
        self.read_next(cx)
    }
    fn read_next(&mut self, cx: &mut Cx<Self>) {
        self.count_up(cx);
        if self.reading { return }
        let Some((id, data)) = self.pictures.iter().find(|p| p.how == How::Reading).map(|p| (p.id, p.data.clone())) else { return };
        let (new, Some(m)) = (self.look.as_ref().map(|l| Arc::as_ptr(&l.0)), self.now.tree.clone()) else { return };
        let Some(look) = self.look() else { return };
        self.reading = true;
        let points = if new == Some(Arc::as_ptr(&m)) { Value::Null } else { m.on_screen().points() };
        // Made only as it's sent: pictures are big.
        cx.later(Lane::Aside, move || json!({ "image": format!("data:image/{};base64,{}", if data.starts_with(b"\x89PNG") { "png" } else { "jpeg" }, woke_base::text::base64(&data)), "probes": look.ring_probes, "extra": look.line_probes }), move |args, f, cx| {
            let read = move |f: &mut Self, cx: &mut Cx<Self>| { let _ = f; cx.ask_later(Lane::Aside, "atlas-shot-read", args, move |a, f, cx| f.shot_read(id, &m, a, cx)) };
            if points.is_null() { read(f, cx) } else { cx.ask_later(Lane::Aside, "atlas-shot-points", points, move |_, f, cx| read(f, cx)) }
        });
    }
    fn shot_read(&mut self, id: u32, m: &Arc<Model>, a: Asked, cx: &mut Cx<Self>) {
        self.reading = false;
        // Of another tree: it's read again.
        if self.now.tree.as_ref().is_some_and(|t| Arc::ptr_eq(t, m)) && let Some(p) = self.pictures.iter_mut().find(|p| p.id == id) {
            let v: Value = a.ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
            let lit = |v: &Value| v.as_array().into_iter().flatten().map(|b| *b == true).collect();
            (p.lines, p.rings) = (lit(&v["extraLit"]), lit(&v["lit"]));
            p.how = if v["ok"] == true { How::Read } else { match v["reason"].as_str() { Some("no-tree") => How::NoTree, Some("format") => How::Format, Some("too-big") => How::TooBig, _ => How::Failed } };
        }
        self.read_next(cx)
    }
}
fn board(league: &str) -> String { format!("{league}-run-board") }
/// Net worth's past runs grouped by name (earnings.ts). Crafting has no maps: it's no strategy.
pub fn earned(board: &Value, league: &str, time: RateTime) -> HashMap<String, Earned> {
    if board["league"] != league { return HashMap::new() }
    let count = |v: &Value| v.as_f64().unwrap_or(0.).max(0.) as u64;
    board["rows"].as_array().into_iter().flatten().filter(|r| r["craft"].is_null() || r["craft"] == false).filter_map(|r| Some((r["name"].as_str()?.to_string(), Earned {
        runs: count(&r["count"]), maps: count(&r["maps"]), fights: count(&r["fights"]), per_hour: r["perHour"][time.id()].as_f64(), per_map: r["perMapChaos"].as_f64(),
    }))).collect()
}

impl Feature for Atlas {
    const KINDS: &'static [&'static str] = &[KIND];
    const OWN_COPY: bool = true;
    type State = Shown;
    type Do = Do;

    fn state(&self) -> Shown { Shown { note: self.note.as_ref().map(|s| Note { n: s.n, text: s.text.clone(), undo: s.undo.is_some() }), ..self.now.clone() } }
    fn start(&mut self, cx: &mut Cx<Self>) {
        self.now.poe2 = cx.played().poe2();
        if self.now.poe2 { return }
        self.read(cx);
        self.read_board(cx)
    }
    fn settings(&mut self, cx: &mut Cx<Self>) { if !self.now.poe2 { self.read(cx); self.earned(cx) } }
    fn prices(&mut self, cx: &mut Cx<Self>) { if !self.now.poe2 { self.price(cx); cx.changed() } }
    fn played(&mut self, was: &Played, cx: &mut Cx<Self>) {
        if was.game != cx.played().game {
            let (own, count, done, new) = (self.own, self.count, self.now.import.done, self.now.new);
            *self = Atlas { count, now: Shown { new, import: Import { done, ..Import::default() }, ..Shown::default() }, ..Atlas::new(own) };
            cx.changed();
            return self.start(cx)
        }
        if !self.now.poe2 && was.league != cx.played().league { self.read_board(cx) }
    }
    fn told(&mut self, topic: &str, data: &Value, cx: &mut Cx<Self>) {
        if topic == topics::DOC && !self.now.poe2 && data["collection"] == WORTH_DOCS && data["key"] == board(&cx.played().league) { self.read_board(cx) }
    }
    fn act(&mut self, what: Do, cx: &mut Cx<Self>) {
        match what {
            Do::Tree(all) => self.tree(all, cx),
            Do::Edit(e) => self.edit(e, cx),
            Do::New(folder) => if let Some(id) = self.add(&[(Strategy { name: "New strategy".into(), folder, ..Strategy::default() }, vec![])], cx).first() { self.count += 1; self.now.new = Some((self.count, *id)); cx.changed() },
            Do::Duplicate(id) => { let now = cx.now() as f64; self.set(cx, |s, at| ops::duplicate(s, at, id, now)); }
            Do::SaveAs(id, name) => {
                let was = self.now.library.get(id).map(|s| s.shown().to_string()).unwrap_or_default();
                let now = cx.now() as f64;
                if self.set(cx, |s, at| ops::save_as(s, at, id, &name, now)).flatten().is_some() { self.say(format!("Saved as \"{name}\". \"{was}\" keeps its saved tree."), None, cx) }
            }
            Do::RemoveFolder(folder) => if let Some(undo) = self.set(cx, |s, at| ops::remove_folder(s, at, &folder)) {
                let with = match undo.count() { 0 => String::new(), 1 => " and 1 strategy".into(), n => format!(" and {n} strategies") };
                self.say(format!("Removed \"{folder}\"{with}"), Some(Undo::Strategies(undo)), cx)
            },
            Do::Search(text) => cx.search_stash(&text),
            Do::AddRegex(id, name, text) => if let Some(folder) = self.now.library.get(id).map(|s| s.regexes.clone()) {
                let name = if trim(&name).is_empty() { "Regex" } else { trim(&name) };
                // Its folder is its own from now on, whatever else gets this name.
                let how = self.set(cx, |s, at| { ops::settle(s, at); save::add(s, false, name, trim(&text), &folder) });
                if let Some(how) = how.filter(|h| *h != Kept::Saved) { self.say(how.words(), None, cx) }
            },
            Do::RemoveRegex(e) => if let Some(Some(gone)) = self.set(cx, |s, _| save::remove(s, false, &e)) { self.say(format!("Removed \"{}\" from the Regex library", if e.name.is_empty() { &e.text } else { &e.name }), Some(Undo::Regex(gone)), cx) },
            Do::RegexLibrary => { self.set(cx, |s, _| library(s, true)); self.say("Regex library turned on", Some(Undo::Library), cx) }
            Do::ShowRegexes(id) => if let Some(s) = self.now.library.get(id) { cx.open(woke_regex_library::KIND, json!({ "folder": s.regexes })) },
            Do::ShowRuns => cx.open(WORTH, json!({ "tab": "runs", "spot": "past-runs" })),
            Do::DropThread(id, i) => if let Some(all) = self.now.library.get(id).map(|s| s.threads.clone()).filter(|t| i < t.len()) {
                let mut left = all.clone();
                let gone = left.remove(i);
                self.edit(Edit::Of(id, Set::Threads(left)), cx);
                self.say(format!("{} Thread slot taken out", gone.kind), Some(Undo::Threads(id, all)), cx)
            },
            // What the last runs earned is news too: a page that writes them tells nobody.
            Do::Need { again } => { self.need(again, cx); if !self.now.poe2 { self.read_board(cx) } }
            Do::Import { text, name, into } => self.import(text, name, into, cx),
            Do::Shot(id, data) => {
                let fine = data.starts_with(b"\x89PNG") || data.starts_with(b"\xff\xd8");
                self.pictures.push(Picture { id, how: if fine { How::Reading } else { How::Format }, data, lines: vec![], rings: vec![] });
                self.need(false, cx);
                self.read_next(cx)
            }
            Do::DropShot(id) => { self.pictures.retain(|p| p.id != id); self.count_up(cx) }
            Do::ImportOver => { self.over(); cx.changed() }
            Do::Say(text) => self.say(text, None, cx),
            Do::Undo(n) => if let Some(undo) = self.note.take_if(|s| s.n == n).and_then(|s| s.undo) {
                match undo {
                    Undo::Strategies(u) => { self.set(cx, |s, at| ops::undo(s, at, u)); }
                    Undo::Threads(id, all) => self.edit(Edit::Of(id, Set::Threads(all)), cx),
                    Undo::Regex(gone) => { self.set(cx, |s, _| save::put_back(s, false, gone)); }
                    Undo::Library => { self.set(cx, |s, _| library(s, false)); }
                }
                cx.changed()
            },
            Do::NoteOver(n) => if self.note.take_if(|s| s.n == n).is_some() { cx.changed() },
        }
    }
}
/// Switches the Regex library's tool on or off.
fn library(settings: &mut Value, on: bool) {
    const ID: &str = "regex-library";
    if !settings["woke"].is_object() { settings["woke"] = json!({}) }
    let off = &mut settings["woke"]["off"];
    if !off.is_array() { *off = json!([]) }
    let all = off.as_array_mut().expect("just made");
    all.retain(|o| o != ID);
    if !on { all.push(ID.into()) }
}
/// What a new entry of the tool in the settings has.
pub fn first() -> Value { json!({ "wmTitle": "Atlas strategies", "wmFlags": ["invisible-on-blur"], "anchor": { "pos": "tl", "x": 10, "y": 12 }, "dataUrl": "", "selectedId": null, "strategies": [] }) }
