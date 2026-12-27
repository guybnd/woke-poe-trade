//! Path of Building builds as a part of the app that works with no window open: the
//! builds folder and every change to its files, which build is in use and for whom,
//! what is read of it, and your own character beside it. Its windows and its icon draw `Shown`.
use crate::change::{self, Followed, Named, Pick, mine, mine_mut, words};
use crate::character::{Compared, Mine, Read, Socketed, Upgrades, compare, imports, upgrades};
use crate::costs::{self, Stage};
use crate::defences::{self, Needs};
use crate::live;
use crate::open::{Open, With};
use crate::others::{self, Others};
use crate::passives::{Kind, Passives};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;
use woke_base::names::by_name;
use woke_core::GameData;
use woke_core::weapon::Weapons;
use woke_feature::{Asked, Cx, Feature, Lane, Played, topics};
use woke_net::prices::units::{PriceUnit, Rates};
use woke_pob::Entry;
use woke_pob::gems::Gems2;
use woke_pob::in_use::{Live, Progress, state_of};
use woke_pob::parse::{Details, Tree, details};
use woke_settings::Game;
use woke_tree::{Change, Item as Row, List, paths};

pub const KIND: &str = "woke-pob-builds";
const CAMPAIGN: &str = "woke-campaign";

/// What it needs of the rest of the app, asked away from the windows' thread.
pub trait Outside: Send + Sync + 'static {
    /// The game's items, to find a unique's price with.
    fn data(&self, game: Game) -> Option<Arc<GameData>>;
    /// The folder the app came with. Newer data that it downloads has no pictures with it.
    fn pictures(&self) -> std::path::PathBuf;
}

/// A build in the list. `id`: its row, the same one after its file moved.
#[derive(Clone, Debug)]
pub struct Build { pub id: i64, pub e: Arc<Entry> }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Me { pub name: String, pub class: String, pub level: Option<i64>, pub act: Option<i64> }
/// What Undo takes back is the feature's; the window only knows that there is something.
#[derive(Clone, Debug, PartialEq)]
pub struct Note { pub n: u32, pub text: String, pub undo: bool, /** You were playing: it comes up over the game, not in the window. */ pub over_game: bool }

/// The build that's looked at.
#[derive(Clone)]
pub enum Look { Reading, Unread(String), Is(Arc<Open>) }
/// PoE 2: what PoB imported from the game stands for your character.
#[derive(Clone)]
pub struct Import { pub rel: String, pub name: String, pub mtime: f64, pub d: Arc<Details> }
#[derive(Clone)]
pub enum Defences { One(defences::Shown), Two(defences::Shown2) }
/// Your character against the build that's looked at.
pub struct Against { pub it: Compared, pub get: Upgrades, pub defences: Option<Defences> }
#[derive(Clone, Default)]
pub struct Character {
    /// PoE 1: the stash reader is on and signed in, so there is something to read.
    pub signed_in: bool,
    pub read: Option<Arc<Read>>,
    pub import: Option<Arc<Import>>,
    /// PoE 2: every build that could be it, its file and its name.
    pub others: Vec<(String, String)>,
    pub pending: bool,
    pub looked: bool,
    pub error: Option<String>,
    /// What it sockets, by gem.
    pub gems: Option<Arc<Socketed>>,
    pub tree: Option<Arc<Tree>>,
    /// While its tab is open.
    pub against: Option<Arc<Against>>,
}

#[derive(Clone)]
pub struct Shown {
    pub poe2: bool,
    /// Its entry in the settings: `Shown::mine` has this game's part.
    pub tool: Arc<Value>,
    pub dir: String,
    /// In your own order.
    pub builds: Arc<Vec<Build>>,
    /// None: it hasn't been read yet.
    pub error: Option<String>,
    pub loading: bool,
    /// The file of the one that's looked at.
    pub picked: Option<(String, Look)>,
    /// The one in use, once it's read.
    pub in_use: Option<Arc<Open>>,
    /// Why the one in use can't be read: its file was moved or deleted, say.
    pub unread: Option<String>,
    pub me: Me,
    /// The gems you ticked off; None: the campaign guide has no character yet.
    pub got: Option<Arc<HashSet<String>>>,
    pub character: Character,
    pub passives: Option<Arc<Passives>>,
    /// Why there are none.
    pub no_passives: Option<String>,
    /// What the damage of its weapons is worked out from.
    pub weapons: Option<Arc<Weapons>>,
    pub gems2: Option<Arc<Gems2>>,
    /// What was asked last of Timeless jewels, and the answer.
    pub timeless: Option<Arc<(Value, Value)>>,
    /// Of the one that's looked at, while its gear is on screen.
    pub costs: Option<Arc<Vec<Stage>>>,
    pub rates: Rates,
    /// What other tools keep of a build.
    pub others: Others,
    pub importing: bool,
    /// How the last import went: how many there were, where it was saved or what was wrong.
    pub imported: (u32, Option<Result<String, String>>),
    /// A copy was made, or a build is to be renamed: its row's name is typed. By number, so each is done once.
    pub rename: Option<(u32, i64)>,
    /// What went wrong with the build that's looked at.
    pub trouble: Option<String>,
    pub note: Option<Note>,
}
impl Shown {
    pub fn mine(&self) -> &Value { mine(&self.tool, self.poe2) }
    pub fn active(&self) -> Option<&str> { self.mine()["activeBuild"].as_str().filter(|r| !r.is_empty()) }
    pub fn build(&self, id: i64) -> Option<&Build> { self.builds.iter().find(|b| b.id == id) }
    pub fn at(&self, rel: &str) -> Option<&Build> { self.builds.iter().find(|b| b.e.rel_path == rel) }
    pub fn picked_build(&self) -> Option<&Build> { self.at(&self.picked.as_ref()?.0) }
    pub fn open(&self) -> Option<&Arc<Open>> { match &self.picked { Some((_, Look::Is(o))) => Some(o), _ => None } }
    pub fn pinned(&self, rel: &str) -> bool { self.mine()["pinned"].as_array().is_some_and(|p| p.iter().any(|r| r == rel)) }
    pub fn own_order(&self) -> bool { self.mine()["sortBy"] == "manual" }
    /// The pinned first as they were pinned, then the latest save. None: your own order.
    fn sorted(&self) -> Option<Vec<i64>> {
        if self.own_order() { return None }
        let pins = words(&self.mine()["pinned"]);
        let pin = |b: &Build| pins.iter().position(|p| *p == b.e.rel_path).unwrap_or(usize::MAX);
        let mut all: Vec<&Build> = self.builds.iter().collect();
        all.sort_by(|a, b| pin(a).cmp(&pin(b)).then(b.e.mtime.total_cmp(&a.e.mtime)));
        Some(all.iter().map(|b| b.id).collect())
    }
    pub fn found(&self, query: &str) -> Vec<i64> {
        let words = |e: &'_ Entry| [e.name.clone(), e.folder.clone(), e.summary.class_name.clone(), e.summary.ascend_class_name.clone(), e.summary.main_skill.clone()];
        self.builds.iter().filter(|b| woke_tree::matches(words(&b.e).iter().map(String::as_str), query)).map(|b| b.id).collect()
    }
    /// For the folder tree (crates/tree). `selected`: the row clicked last.
    pub fn tree(&self, query: &str, selected: Option<i64>) -> List<'static> {
        let mut l = List::new(self.builds.iter().map(|b| Row { id: b.id, folder: b.e.folder.clone(), name: b.e.name.clone() }).collect(), change::folders(self.mine()));
        (l.only, l.sorted, l.selected, l.moves_folders) = ((!query.trim().is_empty()).then(|| self.found(query)), self.sorted(), selected, true);
        l
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Do {
    /// What the folder tree said was done. `Select`, `Focus` and `Copy` are the window's own.
    Tree(Vec<Change>),
    /// The builds folder is read again: the window opened, or you came back to it. `anew`: opening it shows the build in use.
    Refresh { anew: bool },
    /// None: none is looked at.
    Pick(Option<String>),
    Use(String),
    Pin(String),
    /// In your own order, or the latest save first.
    OwnOrder(bool),
    /// A copy beside it, to be renamed.
    Copy(String),
    /// A build link or a code.
    Import(String),
    /// In Path of Building.
    OpenInPob(String),
    ShowFile(String),
    /// Whether the character you play brings this build.
    Follow(String, bool),
    SetPick(String, Pick),
    /// Its gems and gear are picked apart, or move together again.
    Unlink(String, bool),
    /// A gem you have, or not.
    Got(String),
    /// Your own notes on it.
    /// `poe2`: of that game's build, also when the other game has started since.
    Notes { poe2: bool, rel: String, text: String },
    /// Its folder of trade searches.
    Trades(String, Option<String>),
    /// One made for it, and named so.
    NewTrades(String, String),
    /// A unique the price check can't read, on the trade site: its name and its base.
    TradeSite(String, String),
    /// One of the loot filter's rules for the build in use.
    Rule(&'static str, bool),
    /// Its name and text, for the build's folder in the Regex library.
    AddRegex(String, String, String),
    RemoveRegex(String, i64),
    /// Typed into the game's stash search.
    SearchStash(String),
    /// The Jewel searcher on this build's: Forbidden Flame and Flesh, or Megalomaniac.
    JewelSearch(String, bool),
    /// One of the window's own settings, in both games.
    Set(&'static str, Value),
    /// What is on screen of the build that's looked at: what it costs, and your character against it.
    Want { costs: bool, character: bool, tree: bool },
    ReadCharacter,
    /// PoE 2: this build is your character.
    IsMe(String),
    /// What the Timeless jewels of the tree on screen do (`Map::ask`).
    Timeless(Value),
    Undo(u32),
    NoteOver(u32),
}

#[derive(Clone)]
enum Undo {
    Rename { rel: String, name: String },
    Move(Vec<Went>),
    Folder { from: String, to: String, builds: Vec<(String, String)> },
    /// First gone first.
    Remove(Vec<(String, String, Named)>),
    Follow(Followed),
    Regex(others::Gone),
}
/// A build's file moved, and the folder it was in.
#[derive(Clone)]
struct Went { to: String, folder: String }
struct Said { n: u32, text: String, undo: Option<Undo>, over_game: bool }
/// A build's file as last read. The same text is the same build: nothing is worked out anew.
struct Kept { rel: String, xml: Arc<str>, d: Arc<Details> }

pub struct Builds {
    outside: Arc<dyn Outside>,
    poe2: bool,
    /// As last read of the settings.
    tool: Arc<Value>,
    campaign: Value,
    me: Me,
    dir: String,
    entries: Vec<Arc<Entry>>,
    builds: Arc<Vec<Build>>,
    ids: HashMap<String, i64>,
    last_id: i64,
    read: bool,
    loading: bool,
    error: Option<String>,
    picked: Option<String>,
    /// Those read: the one that's looked at and the one in use.
    kept: Vec<Kept>,
    unread: HashMap<String, String>,
    look: Option<(String, Look)>,
    in_use: Option<Arc<Open>>,
    /// The window opened, and shows the build in use once the list is there.
    opening: bool,
    /// A character was seen before the list was.
    waits: bool,
    /// The first look was had: the character of before is no new one, and leaves your pick alone.
    met: bool,
    /// Each build's last read: an earlier one that comes late isn't it.
    asks: (u64, HashMap<String, u64>),
    timeless: Option<Arc<(Value, Value)>>,
    passives: Option<Arc<Passives>>,
    no_passives: Option<String>,
    weapons: Option<Arc<Weapons>>,
    reading_passives: bool,
    free: Arc<HashSet<u64>>,
    gems2: Option<Arc<Gems2>>,
    needs: Option<Arc<Needs>>,
    character: Character,
    /// The read that was last saved as a build.
    live_saved: f64,
    /// What was last asked to be read by itself.
    hint: Option<(String, bool)>,
    want: (bool, bool, bool),
    costs: Option<Arc<Vec<Stage>>>,
    /// Another one each time they're to be worked out: a late answer isn't for now.
    asked: u32,
    importing: bool,
    imported: (u32, Option<Result<String, String>>),
    rename: Option<(u32, i64)>,
    trouble: Option<String>,
    others: Others,
    unit: PriceUnit,
    rates: Rates,
    notes: u32,
    note: Option<Said>,
}

fn answer(a: Asked) -> Result<Value, String> { a.and_then(|t| serde_json::from_str(&t).map_err(|e| e.to_string())) }
pub(crate) fn leaf(rel: &str) -> &str { change::without_xml(paths::leaf(rel)) }

impl Builds {
    pub fn new(outside: Arc<dyn Outside>) -> Builds {
        Builds {
            outside, poe2: false, tool: Arc::default(), campaign: Value::Null, me: Me::default(), dir: String::new(), entries: vec![], builds: Arc::default(), ids: HashMap::new(), last_id: 0, read: false, loading: false, error: None,
            picked: None, kept: vec![], unread: HashMap::new(), look: None, in_use: None, opening: false, waits: false, met: false, asks: Default::default(), passives: None, no_passives: None, weapons: None, reading_passives: false, free: Arc::default(), gems2: None, needs: None,
            character: Character::default(), live_saved: 0., hint: None, want: (false, false, false), timeless: None, costs: None, asked: 0, importing: false, imported: (0, None), rename: None, trouble: None, others: Others::default(), unit: PriceUnit::default(), rates: Rates::default(), notes: 0, note: None,
        }
    }
    fn mine(&self) -> &Value { mine(&self.tool, self.poe2) }
    fn args(&self, mut more: Value) -> Value {
        if let Some(d) = self.mine()["buildsDir"].as_str().filter(|d| !d.is_empty()) { more["dir"] = d.into() }
        more
    }
    fn say(&mut self, text: impl Into<String>, undo: Option<Undo>, cx: &mut Cx<Self>) {
        self.notes += 1;
        self.note = Some(Said { n: self.notes, text: text.into(), undo, over_game: false });
        cx.changed();
    }
    fn active(&self) -> Option<String> { self.mine()["activeBuild"].as_str().filter(|r| !r.is_empty()).map(Into::into) }

    // ---- the settings ----

    /// Changes this game's part of them as they are now, and reads them.
    fn save<R>(&mut self, cx: &mut Cx<Self>, f: impl FnOnce(&mut Value) -> R) -> Option<R> {
        let (poe2, mut out) = (self.poe2, None);
        cx.change_tool(KIND, |w| out = Some(f(mine_mut(w, poe2))));
        self.look_at_settings(cx);
        out
    }
    fn look_at_settings(&mut self, cx: &mut Cx<Self>) {
        self.look_at_others(cx);
        let (tool, campaign) = (cx.tool(KIND), cx.tool(CAMPAIGN));
        if tool == *self.tool && campaign == self.campaign { return }
        let (dir, active) = (self.mine()["buildsDir"].clone(), self.active());
        let order = self.mine()["buildOrder"].clone();
        (self.tool, self.campaign) = (Arc::new(tool), campaign);
        let s = state_of(&self.campaign, self.poe2);
        let text = |k: &str| s[k].as_str().unwrap_or("").to_string();
        let act = s["act"].as_i64().map(|a| if self.poe2 && a > 20 { 4 } else { a });
        let was = std::mem::replace(&mut self.me, Me { name: text("charName"), class: text("className"), level: s["level"].as_i64(), act });
        if self.mine()["buildOrder"] != order { self.put_in_order() }
        if self.mine()["buildsDir"] != dir { self.refresh(cx) }
        if self.active() != active && let Some(rel) = self.active() { self.read_build(&rel, cx) }
        self.work_out(cx);
        if self.me.name != was.name {
            self.waits = self.met && self.entries.is_empty() && !self.me.name.is_empty();
            if self.met && !self.waits { self.follow(cx) }
            if self.poe2 { self.look_for_import(cx) }
        }
        self.ask_character(false, cx);
        self.save_live(cx);
        cx.changed();
    }

    fn look_at_others(&mut self, cx: &mut Cx<Self>) {
        let (settings, game) = (cx.settings(), cx.played().game);
        let unit = woke_choices::unit(&settings, self.poe2);
        if unit != self.unit { (self.unit, self.rates) = (unit, cx.prices().rates(unit)); cx.changed() }
        if let Some(o) = self.others.read(&settings, game) { self.others = o; cx.changed() }
    }

    // ---- the folder ----

    fn put_in_order(&mut self) {
        let order = words(&self.mine()["buildOrder"]);
        let at: HashMap<&str, usize> = order.iter().enumerate().map(|(i, r)| (r.as_str(), i)).collect();
        let place = |e: &Entry| at.get(e.rel_path.as_str()).copied().unwrap_or(usize::MAX);
        let mut all = self.entries.clone();
        all.sort_by(|a, b| place(a).cmp(&place(b)).then_with(|| by_name(&a.name, &b.name)));
        self.builds = Arc::new(all.into_iter().map(|e| {
            let id = *self.ids.entry(e.rel_path.clone()).or_insert_with(|| { self.last_id += 1; self.last_id });
            Build { id, e }
        }).collect());
    }
    fn refresh(&mut self, cx: &mut Cx<Self>) {
        self.loading = true;
        cx.changed();
        let poe2 = self.poe2;
        cx.ask_later(Lane::Files, "pob-list", self.args(json!({})), move |a, f, cx| if f.poe2 == poe2 { f.listed(answer(a), cx) });
    }
    fn listed(&mut self, a: Result<Value, String>, cx: &mut Cx<Self>) {
        (self.loading, self.read) = (false, true);
        let before = |f: &Self, rel: &str| f.entries.iter().find(|e| e.rel_path == rel).map(|e| e.mtime);
        let was = self.picked.clone().map(|p| (before(self, &p), p));
        match a {
            Ok(v) => {
                self.error = None;
                self.dir = v["dir"].as_str().unwrap_or("").into();
                self.entries = v["builds"].as_array().into_iter().flatten().filter_map(Entry::of).map(Arc::new).collect();
            }
            Err(e) => { self.error = Some(e); self.entries.clear() }
        }
        self.put_in_order();
        // PoB saved the one that's looked at.
        if let Some((had, p)) = was && had.is_some() && before(self, &p).is_some_and(|t| Some(t) != had) { self.read_build(&p, cx) }
        if std::mem::take(&mut self.opening) && self.picked.is_none() && let Some(rel) = self.active().filter(|r| self.known(r)) { self.pick(Some(rel), cx) }
        if let Some(rel) = self.active() { self.read_build(&rel, cx) }
        if !self.entries.is_empty() && !self.me.name.is_empty() && (self.waits || self.mine()["followChars"][&self.me.name].as_str().is_none_or(str::is_empty)) {
            self.waits = false;
            self.follow(cx);
        }
        if self.poe2 { self.look_for_import(cx) }
        cx.changed();
    }
    fn known(&self, rel: &str) -> bool { self.entries.iter().any(|e| e.rel_path == rel) }

    /// The build in use follows the character the log shows levelling: the one linked
    /// to that name, or one named after it unless you stopped following it.
    fn follow(&mut self, cx: &mut Cx<Self>) {
        let name = self.me.name.clone();
        if name.is_empty() { return }
        let linked = self.mine()["followChars"][&name].as_str().filter(|r| !r.is_empty()).map(str::to_string);
        let rel = match linked {
            Some(l) => Some(l).filter(|l| self.known(l)),
            None if woke_base::text::utf16(&name) < 4 || words(&self.mine()["followOff"]).contains(&name) => None,
            // Never of the Live folder: that's your character as read, not a build to follow.
            None => { let low = name.to_lowercase(); self.builds.iter().find(|b| b.e.folder.split('/').next() != Some("Live") && b.e.name.to_lowercase().contains(&low)).map(|b| b.e.rel_path.clone()) }
        };
        let Some(rel) = rel else { return };
        let Some(Some(f)) = self.save(cx, |w| change::use_for(w, &name, &rel)) else { return };
        self.say(format!("Now using {} for {name}", leaf(&rel)), Some(Undo::Follow(f)), cx);
        if let Some(n) = &mut self.note { n.over_game = true }
    }

    // ---- reading a build ----

    fn read_build(&mut self, rel: &str, cx: &mut Cx<Self>) {
        let (rel, poe2) = (rel.to_string(), self.poe2);
        self.asks.0 += 1;
        let ask = self.asks.0;
        self.asks.1.insert(rel.clone(), ask);
        cx.ask_later(Lane::Aside, "pob-xml", self.args(json!({ "relPath": rel })), move |a, f, cx| {
            if f.poe2 != poe2 || f.asks.1.get(&rel) != Some(&ask) { return }
            f.asks.1.remove(&rel);
            match answer(a) {
                Ok(v) => f.has_read(rel, v.as_str().unwrap_or("").into(), cx),
                Err(e) => {
                    f.kept.retain(|k| k.rel != rel);
                    f.unread.insert(rel, e);
                    f.work_out(cx);
                }
            }
        });
    }
    fn has_read(&mut self, rel: String, xml: Arc<str>, cx: &mut Cx<Self>) {
        let failed = self.unread.remove(&rel).is_some();
        if !failed && self.kept.iter().any(|k| k.rel == rel && k.xml == xml) { return }
        self.kept.retain(|k| k.rel != rel);
        self.kept.push(Kept { rel, d: Arc::new(details(&xml)), xml });
        self.work_out(cx);
    }
    fn pick(&mut self, rel: Option<String>, cx: &mut Cx<Self>) {
        if self.picked == rel { return }
        (self.picked, self.trouble, self.costs) = (rel, None, None);
        if let Some(rel) = self.picked.clone() { self.unread.remove(&rel); self.read_build(&rel, cx) }
        self.work_out(cx);
    }

    /// The builds that are read, as they stand for your level, act and picks now.
    fn work_out(&mut self, cx: &mut Cx<Self>) {
        let active = self.active();
        self.kept.retain(|k| Some(&k.rel) == active.as_ref() || Some(&k.rel) == self.picked.as_ref());
        self.unread.retain(|r, _| Some(r) == active.as_ref() || Some(r) == self.picked.as_ref());
        let live = self.live_points();
        let open = |rel: &str| self.kept.iter().find(|k| k.rel == rel).map(|k| Arc::new(Open::new(rel, k.d.clone(), &With {
            poe2: self.poe2, now: Progress::with(self.mine(), &self.campaign, self.poe2, rel), live: live.clone(), class: self.me.class.clone(), passives: self.passives.clone(), gems2: self.gems2.clone(),
        })));
        let in_use = active.as_deref().and_then(open);
        let look = self.picked.clone().map(|rel| {
            let look = match in_use.as_ref().filter(|o| o.rel == rel).cloned().or_else(|| open(&rel)) {
                Some(o) => Look::Is(o),
                None => self.unread.get(&rel).map_or(Look::Reading, |e| Look::Unread(e.clone())),
            };
            (rel, look)
        });
        (self.in_use, self.look) = (in_use, look);
        // Its names and its numbers come with the tree; both games' are big, so only once there's a build to show.
        if self.in_use.is_some() || matches!(self.look, Some((_, Look::Is(_)))) || self.want.2 || self.character.read.is_some() { self.load_passives(cx) }
        if self.poe2 && self.gems2.is_none() && !self.kept.is_empty() {
            match Gems2::read(&cx.data_root()) { Ok(g) => { self.gems2 = Some(Arc::new(g)); return self.work_out(cx) } Err(e) => cx.log(&format!("PoB builds: PoE 2's gems: {e}")) }
        }
        self.price(cx);
        self.compare(cx);
        cx.changed();
    }
    fn live_points(&self) -> Option<Live> {
        let r = self.character.read.as_ref().filter(|r| !self.free.is_empty() && !self.me.name.is_empty() && r.name == self.me.name)?;
        if r.level? < self.me.level? { return None }
        Some(Live::spent(&r.nodes, &self.free))
    }
    fn load_passives(&mut self, cx: &mut Cx<Self>) {
        if self.passives.is_some() || std::mem::replace(&mut self.reading_passives, true) { return }
        let (root, pictures, poe2) = (cx.data_root(), self.outside.pictures(), self.poe2);
        cx.later(Lane::Aside, move || (Passives::load(&root, poe2).map(|mut p| { p.root = pictures; p }), Weapons::load(&root, poe2)), move |(p, weapons), f, cx| {
            if f.poe2 != poe2 { return }
            f.weapons = Some(Arc::new(weapons.unwrap_or_else(|e| { cx.log(&format!("PoB builds: weapon damage: {e}")); Weapons::default() })));
            match p {
                Ok(p) => {
                    f.free = Arc::new(if poe2 { HashSet::new() } else { p.nodes.values().filter(|n| matches!(n.kind, Kind::Asc | Kind::AscStart | Kind::Start)).map(|n| n.id).collect() });
                    (f.passives, f.no_passives, f.reading_passives) = (Some(Arc::new(p)), None, false);
                    f.your_tree();
                    f.work_out(cx);
                    f.save_live(cx);
                }
                // Tried again with the next build, or by hand.
                Err(e) => { (f.no_passives, f.reading_passives) = (Some(e), false); cx.changed() }
            }
        });
    }
    fn price(&mut self, cx: &mut Cx<Self>) {
        self.asked += 1;
        if !self.want.0 { return self.costs = None }
        let Some((_, Look::Is(o))) = &self.look else { return self.costs = None };
        let (d, book, outside, game, n) = (o.d.clone(), cx.prices().clone(), self.outside.clone(), cx.played().game, self.asked);
        cx.later(Lane::Aside, move || { let data = outside.data(game)?; Some(costs::stages(&d, |i| costs::unique_price(&book, &data, i))) }, move |all, f, cx| if f.asked == n { f.costs = all.map(Arc::new); cx.changed() });
    }

    // ---- your character ----

    /// PoE 1: it's read in the background, on entering an area if that's on; `now`: at once.
    fn ask_character(&mut self, now: bool, cx: &mut Cx<Self>) {
        if self.poe2 || !self.character.signed_in { return }
        let hint = (self.me.name.clone(), self.tool["characterAutoRead"] == true);
        if !now && self.hint.as_ref() == Some(&hint) { return }
        let mut args = json!({ "character": hint.0, "auto": hint.1 });
        if now {
            args = json!({ "character": hint.0, "read": "now" });
            self.character.pending = true;
            cx.changed();
        } else { self.hint = Some(hint) }
        cx.ask_later(Lane::Aside, "character-sync", args, move |a, f, cx| match answer(a) {
            Ok(v) => f.heard_character(&v, cx),
            Err(e) if now => { (f.character.pending, f.character.error) = (false, Some(e)); cx.changed() }
            Err(_) => {}
        });
    }
    fn heard_character(&mut self, v: &Value, cx: &mut Cx<Self>) {
        // An answer that lands after you signed out, or went to the other game.
        if self.poe2 || !self.character.signed_in || !v.is_object() { return }
        (self.character.pending, self.character.error) = (v["pending"] == true, v["error"].as_str().map(Into::into));
        let read = Read::of(&v["snapshot"]);
        let same = match (&self.character.read, &read) { (Some(a), Some(b)) => a.read_at == b.read_at && a.name == b.name, (a, b) => a.is_none() && b.is_none() };
        if !same {
            self.character.gems = read.as_ref().map(|r| Arc::new(Socketed::of(&r.gems)));
            self.character.read = read.map(Arc::new);
            self.your_tree();
            self.work_out(cx);
            self.save_live(cx);
        }
        cx.changed();
    }
    fn you(&self) -> Option<Mine> {
        if let Some(i) = &self.character.import { return Some(Mine::of_import(&i.d)) }
        Some(Mine::of_read(self.character.read.as_ref()?, self.passives.as_ref().map_or(&[], |p| &p.jewel_slots)))
    }
    fn your_tree(&mut self) { self.character.tree = self.you().and_then(|m| m.tree).map(Arc::new) }
    fn signed(&mut self, on: bool, cx: &mut Cx<Self>) {
        if self.poe2 || self.character.signed_in == on { return }
        self.character = Character { signed_in: on, ..Character::default() };
        self.hint = None;
        self.ask_character(false, cx);
        self.work_out(cx);
    }
    /// Each new read is a build of its own in PoB's folder. Never the one you picked.
    fn save_live(&mut self, cx: &mut Cx<Self>) {
        let (Some(r), Some(p)) = (self.character.read.clone(), &self.passives) else { return };
        if self.poe2 || self.tool["characterLiveBuild"] == false || r.read_at == self.live_saved { return }
        self.live_saved = r.read_at;
        let args = self.args(json!({ "name": r.name, "xml": live::xml(&r, &p.jewel_slots, cx.now()) }));
        cx.ask_later(Lane::Files, "pob-live-save", args, |a, f, cx| match a { Ok(_) => f.refresh(cx), Err(e) => cx.log(&format!("PoB builds: your character wasn't saved as a build: {e}")) });
    }
    /// PoE 2: the build PoB imported from the character you play, or from any.
    fn look_for_import(&mut self, cx: &mut Cx<Self>) {
        let entries: Vec<Entry> = self.entries.iter().map(|e| (**e).clone()).collect();
        let all = imports(&entries, &self.me.name, self.tool["poe2CharacterBuild"].as_str());
        let c = &mut self.character;
        (c.others, c.error) = (all.iter().map(|e| (e.rel_path.clone(), e.name.clone())).collect(), None);
        c.looked |= self.read;
        let Some(e) = all.first() else {
            let had = c.import.take().is_some();
            c.pending = false;
            if had { (c.gems, c.tree) = (None, None); self.compare(cx) }
            return cx.changed()
        };
        if c.import.as_ref().is_some_and(|i| i.rel == e.rel_path && i.mtime == e.mtime) { return c.pending = false }
        c.pending = true;
        let (rel, name, mtime) = (e.rel_path.clone(), e.name.clone(), e.mtime);
        cx.ask_later(Lane::Aside, "pob-xml", self.args(json!({ "relPath": rel })), move |a, f, cx| {
            if !f.poe2 || f.character.others.first().is_none_or(|o| o.0 != rel) { return }
            f.character.pending = false;
            match answer(a) {
                Ok(v) => {
                    let d = Arc::new(details(v.as_str().unwrap_or("")));
                    f.character.gems = Some(Arc::new(Socketed::of(&Mine::of_import(&d).gems)));
                    f.character.import = Some(Arc::new(Import { rel, name, mtime, d }));
                    f.your_tree();
                    f.compare(cx);
                }
                Err(e) => f.character.error = Some(e),
            }
            cx.changed();
        });
    }
    fn compare(&mut self, cx: &mut Cx<Self>) {
        self.character.against = None;
        let Some(o) = self.want.1.then(|| match &self.look { Some((_, Look::Is(o))) => Some(o.clone()), _ => None }).flatten() else { return };
        // The import itself has nothing to compare with.
        if self.character.import.as_ref().is_some_and(|i| i.rel == o.rel) { return }
        let Some(mine) = self.you() else { return };
        let nodes = self.passives.as_ref().map(|p| &p.nodes);
        let data = self.outside.data(cx.played().game);
        let price = |i: &_| costs::unique_price(cx.prices(), data.as_ref()?, i);
        let (it, defences) = if self.poe2 {
            let import = self.character.import.as_ref().map(|i| &i.d.summary.stats);
            (against_import(&mine, &o, self.mine(), self.passives.as_deref()), import.and_then(|i| defences::poe2(i, &o.d.summary.stats)).map(Defences::Two))
        } else {
            let l = o.loadout();
            if self.needs.is_none() { match Needs::load(&cx.data_root()) { Ok(n) => self.needs = Some(Arc::new(n)), Err(e) => cx.log(&format!("PoB builds: what gems and items ask for: {e}")) } }
            let d = (|| Some(Defences::One(defences::poe1(self.character.read.as_ref()?, &mine, Some(&l), self.me.act, self.passives.as_ref()?, self.needs.as_ref()?, data.as_ref()?))))();
            (compare(&mine, &o.d, &l, nodes, &o.owner(l.tree)), d)
        };
        let get = upgrades(&it.gear, price);
        self.character.against = Some(Arc::new(Against { it, get, defences }));
    }

    // ---- what is done to files ----

    /// One after the other. `stop`: at the first that fails. What went, and what went wrong, is for `end`.
    fn each<T: Send + 'static>(&mut self, op: &'static str, mut todo: VecDeque<(Value, T)>, stop: bool, mut done: Vec<(T, Value)>, went: fn(&mut Self, &T, &Value, &mut Cx<Self>), end: impl FnOnce(&mut Self, Vec<(T, Value)>, &mut Cx<Self>) + Send + 'static, cx: &mut Cx<Self>) {
        let Some((args, one)) = todo.pop_front() else { return end(self, done, cx) };
        let poe2 = self.poe2;
        let from = args["relPath"].as_str().unwrap_or("").to_string();
        cx.ask_later(Lane::Files, op, self.args(args), move |a, f, cx| {
            // The other game has its own folder: what was going on stops there. What did move keeps its settings.
            if f.poe2 != poe2 {
                if matches!(op, "pob-rename" | "pob-move") && let Some(to) = answer(a).ok().and_then(|v| Self::went(&from, &v)) { Self::names_follow(poe2, &from, &to, cx) }
                return
            }
            match answer(a) {
                Ok(v) => { went(f, &one, &v, cx); done.push((one, v)) }
                Err(e) => { f.say(e, None, cx); if stop { todo.clear() } }
            }
            f.each(op, todo, stop, done, went, end, cx)
        });
    }
    fn one(&mut self, op: &'static str, args: Value, then: impl FnOnce(&mut Self, Value, &mut Cx<Self>) + Send + 'static, cx: &mut Cx<Self>) {
        self.each(op, VecDeque::from([(args, ())]), true, vec![], |_, _, _, _| {}, move |f, done, cx| if let Some((_, v)) = done.into_iter().next() { then(f, v, cx) }, cx)
    }
    fn went(from: &str, v: &Value) -> Option<String> { v["relPath"].as_str().filter(|to| *to != from).map(Into::into) }
    /// Its row stays the same, and every setting that names it follows.
    fn file_moved(&mut self, from: &str, to: &str, cx: &mut Cx<Self>) {
        if let Some(id) = self.ids.remove(from) { self.ids.insert(to.into(), id); }
        for e in self.entries.iter_mut().filter(|e| e.rel_path == from) {
            let e = Arc::make_mut(e);
            (e.rel_path, e.name, e.folder) = (to.into(), leaf(to).into(), paths::parent(to).into());
        }
        for k in &mut self.kept { if k.rel == from { k.rel = to.into() } }
        if self.picked.as_deref() == Some(from) { self.picked = Some(to.into()) }
        // A read that was under way was of the old name.
        let lost = self.asks.1.remove(from).is_some();
        Self::names_follow(self.poe2, from, to, cx);
        self.look_at_settings(cx);
        self.put_in_order();
        if lost { self.read_build(to, cx) }
        self.work_out(cx);
    }
    /// Every setting of that game which names the build.
    fn names_follow(poe2: bool, from: &str, to: &str, cx: &mut Cx<Self>) {
        cx.change(|s| {
            if let Some(w) = change::tool_mut(s) { change::follow(mine_mut(w, poe2), from, Some(to)); }
            change::move_regexes(s, poe2, from, to);
        });
    }
    fn rename_to(&mut self, id: i64, name: String, cx: &mut Cx<Self>) {
        let Some(e) = self.builds.iter().find(|b| b.id == id).map(|b| b.e.clone()).filter(|e| !name.is_empty() && e.name != name) else { return };
        self.one("pob-rename", json!({ "relPath": e.rel_path, "name": name }), move |f, v, cx| {
            let Some(to) = Self::went(&e.rel_path, &v) else { return };
            f.file_moved(&e.rel_path, &to, cx);
            f.refresh(cx);
            f.say(format!("Renamed to {}", leaf(&to)), Some(Undo::Rename { rel: to, name: e.name.clone() }), cx);
        }, cx)
    }
    fn move_files(&mut self, all: Vec<(String, String)>, back: bool, cx: &mut Cx<Self>) {
        let todo: VecDeque<_> = all.iter().map(|(rel, folder)| (json!({ "relPath": rel, "folder": folder }), rel.clone())).collect();
        let Some(folder) = all.first().map(|a| a.1.clone()) else { return };
        self.each("pob-move", todo, true, vec![], |f, from, v, cx| if let Some(to) = Self::went(from, v) { f.file_moved(from, &to, cx) }, move |f, done, cx| {
            f.refresh(cx);
            let went: Vec<Went> = done.into_iter().filter_map(|(from, v)| Some(Went { to: Self::went(&from, &v)?, folder: paths::parent(&from).into() })).collect();
            if back || went.is_empty() { return }
            let to = if folder.is_empty() { "the builds folder" } else { &folder };
            f.say(if went.len() == 1 { format!("Moved to {to}") } else { format!("Moved {} builds to {to}", went.len()) }, Some(Undo::Move(went)), cx);
        }, cx)
    }
    /// The list already has it at `asked`; the disk may call it something else, or refuse.
    fn move_folder(&mut self, from: String, asked: String, cx: &mut Cx<Self>) {
        let poe2 = self.poe2;
        let inside: Vec<String> = self.entries.iter().filter(|e| paths::is_under(&e.folder, &from)).map(|e| e.rel_path.clone()).collect();
        cx.ask_later(Lane::Files, "pob-move-folder", self.args(json!({ "from": from, "to": asked })), move |a, f, cx| {
            let went = answer(a).map(|v| v["to"].as_str().unwrap_or(&asked).to_string());
            if f.poe2 != poe2 {
                let to = went.as_ref().unwrap_or(&from);
                cx.change_tool(KIND, |w| { change::relist(mine_mut(w, poe2), &asked, to); });
                if to != &from { for rel in &inside { Self::names_follow(poe2, rel, &paths::moved(rel, &from, to), cx) } }
                return
            }
            let to = match went {
                Ok(to) => to,
                Err(e) => {
                    f.save(cx, |w| change::relist(w, &asked, &from));
                    f.say(e, None, cx);
                    return f.refresh(cx)
                }
            };
            if to != asked { f.save(cx, |w| change::relist(w, &asked, &to)); }
            let builds: Vec<(String, String)> = inside.into_iter().map(|rel| { let there = paths::moved(&rel, &from, &to); (rel, there) }).collect();
            for (a, b) in &builds { f.file_moved(a, b, cx) }
            f.refresh(cx);
            f.say(format!("Moved \"{from}\" to \"{to}\""), Some(Undo::Folder { from, to, builds }), cx);
        });
    }
    /// To the Recycle Bin, with one Undo for all of them.
    fn remove(&mut self, ids: &[i64], cx: &mut Cx<Self>) {
        let all: Vec<Arc<Entry>> = ids.iter().filter_map(|i| self.builds.iter().find(|b| b.id == *i)).map(|b| b.e.clone()).collect();
        self.each("pob-delete", all.iter().map(|e| (json!({ "relPath": e.rel_path }), (e.clone(), Arc::new(std::sync::OnceLock::new())))).collect(), false, vec![], |f, (e, was): &(Arc<Entry>, Arc<std::sync::OnceLock<Named>>), _, cx| {
            if let Some(n) = f.save(cx, |w| change::follow(w, &e.rel_path, None)) { let _ = was.set(n); }
            if f.picked.as_ref() == Some(&e.rel_path) { f.pick(None, cx) }
        }, |f, done, cx| {
            f.refresh(cx);
            let names: Vec<String> = done.iter().map(|d| d.0.0.name.clone()).collect();
            let gone: Vec<_> = done.into_iter().filter_map(|((e, was), v)| Some((e.rel_path.clone(), v["xml"].as_str()?.to_string(), was.get()?.clone()))).collect();
            let text = match names.as_slice() { [] => return, [one] => format!("Moved {one} to the Recycle Bin"), all => format!("Moved {} builds to the Recycle Bin", all.len()) };
            f.say(text, Some(Undo::Remove(gone)), cx);
        }, cx)
    }
    fn undo(&mut self, u: Undo, cx: &mut Cx<Self>) {
        match u {
            Undo::Rename { rel, name } => self.one("pob-rename", json!({ "relPath": rel, "name": name }), move |f, v, cx| { if let Some(to) = Self::went(&rel, &v) { f.file_moved(&rel, &to, cx) } f.refresh(cx) }, cx),
            Undo::Move(all) => self.move_files(all.into_iter().map(|w| (w.to, w.folder)).collect(), true, cx),
            Undo::Folder { from, to, builds } => self.one("pob-move-folder", json!({ "from": to, "to": from }), move |f, _, cx| {
                f.save(cx, |w| change::relist(w, &to, &from));
                for (a, b) in &builds { f.file_moved(b, a, cx) }
                f.refresh(cx);
            }, cx),
            // Last first: each put its place down after the ones before it had gone.
            Undo::Remove(gone) => self.each("pob-restore", gone.into_iter().rev().map(|(rel, xml, was)| (json!({ "relPath": rel, "xml": xml }), was)).collect(), true, vec![], |f, was: &Named, _, cx| { f.save(cx, |w| was.put_back(w)); }, |f, _, cx| f.refresh(cx), cx),
            Undo::Regex(g) => { let poe2 = self.poe2; cx.change(|s| others::put_back(s, poe2, g)); self.look_at_settings(cx) }
            Undo::Follow(f) => { self.save(cx, |w| change::unuse(w, f)); }
        }
    }
    fn tree(&mut self, all: Vec<Change>, cx: &mut Cx<Self>) {
        let ids: HashMap<i64, String> = self.builds.iter().map(|b| (b.id, b.e.rel_path.clone())).collect();
        if all.iter().any(|c| matches!(c, Change::Order(_) | Change::Folders(_) | Change::OwnOrder)) { self.save(cx, |w| for c in &all { change::apply(w, c, |i| ids.get(&i).cloned()) }); }
        let mut files = vec![];
        for c in all {
            match c {
                Change::Moved { from, to } => self.move_folder(from, to, cx),
                Change::Refile(id, folder) => if let Some(b) = self.builds.iter().find(|b| b.id == id && b.e.folder.to_lowercase() != folder.to_lowercase()) { files.push((b.e.rel_path.clone(), folder)) },
                Change::Rename(id, name) => self.rename_to(id, name, cx),
                Change::Open(id) => { let rel = ids.get(&id).cloned(); self.pick(rel.filter(|r| self.picked.as_ref() != Some(r)), cx) }
                Change::Remove(ids) => self.remove(&ids, cx),
                Change::OwnOrder => self.say("Sorted by My order", None, cx),
                Change::Note(text) => self.say(text, None, cx),
                _ => {}
            }
        }
        if !files.is_empty() { self.move_files(files, false, cx) }
    }
    fn import(&mut self, text: String, cx: &mut Cx<Self>) {
        let text = woke_base::text::trim(&text).to_string();
        if text.is_empty() || self.importing { return }
        (self.importing, self.imported.1) = (true, None);
        cx.changed();
        let poe2 = self.poe2;
        // It waits for a site: beside the folder's own work.
        cx.ask_later(Lane::Aside, "pob-import", self.args(json!({ "input": text })), move |a, f, cx| {
            if f.poe2 != poe2 { return }
            f.importing = false;
            f.imported = (f.imported.0 + 1, Some(answer(a).map(|v| v["relPath"].as_str().unwrap_or("").to_string())));
            if let Some(Ok(rel)) = f.imported.1.clone() { f.refresh(cx); f.pick(Some(rel), cx) }
            cx.changed();
        });
    }
    /// Where you said Path of Building is, if you did.
    fn own_pob(&self, args: &mut Value) {
        if let Some(exe) = self.mine()["pobExe"].as_str().filter(|e| !e.is_empty()) { args["pobExe"] = exe.into() }
    }
    /// What is wrong with it stands by the build.
    fn with_pob(&mut self, op: &'static str, rel: String, cx: &mut Cx<Self>) {
        self.trouble = None;
        let mut args = self.args(json!({ "relPath": rel.as_str() }));
        self.own_pob(&mut args);
        // Your character's own build isn't there until it's read signed in.
        let own = rel.starts_with("Live/") && op == "pob-open";
        cx.ask_later(Lane::Aside, op, args, move |a, f, cx| if let Err(e) = a {
            f.trouble = Some(if own && e.contains("in the builds folder yet") { "Not saved as a PoB build yet: sign in under Net worth, then press Read now.".into() } else { e });
            cx.changed()
        });
        cx.changed();
    }
    fn start_game(&mut self, cx: &mut Cx<Self>) {
        self.poe2 = cx.played().poe2();
        self.look_at_settings(cx);
        self.met = true;
        self.refresh(cx);
        cx.ask_later(Lane::Aside, "personal-flag", Value::Null, |a, f, cx| if let Ok(v) = answer(a) { f.signed(v["on"] == true && v["signedIn"] == true, cx) });
        cx.changed();
    }
    /// The build in use may have been saved since: read again when it's about to matter.
    fn again(&mut self, cx: &mut Cx<Self>) { if let Some(rel) = self.active() { self.read_build(&rel, cx) } }
}

/// PoE 2's build beside your character, as picked: the import doesn't say at what level you are.
pub fn against_import(you: &Mine, o: &Open, mine: &Value, p: Option<&Passives>) -> Compared {
    let pick = change::picked(mine, &o.rel);
    let as_picked = Progress { skill_set: pick.skills, item_set: pick.gear, ..Progress::default() };
    let l = woke_pob::in_use::Reader { poe2: true, now: &as_picked, live: None }.loadout(&o.d);
    compare(you, &o.d, &l, p.map(|p| &p.nodes), &o.owner(l.tree))
}

impl Feature for Builds {
    const KINDS: &'static [&'static str] = &[KIND];
    type State = Shown;
    type Do = Do;

    fn state(&self) -> Shown {
        let got = state_of(&self.campaign, self.poe2);
        Shown {
            poe2: self.poe2, tool: self.tool.clone(), dir: self.dir.clone(), builds: self.builds.clone(), error: self.error.clone(), loading: self.loading, picked: self.look.clone(), in_use: self.in_use.clone(), unread: self.active().and_then(|r| self.unread.get(&r).cloned()), me: self.me.clone(),
            got: got.is_object().then(|| Arc::new(words(&got["gemsGot"]).into_iter().collect())), character: self.character.clone(), passives: self.passives.clone(), no_passives: self.no_passives.clone(), weapons: self.weapons.clone(), gems2: self.gems2.clone(),
            timeless: self.timeless.clone(), costs: self.costs.clone(), rates: self.rates, others: self.others.clone(), importing: self.importing, imported: self.imported.clone(), rename: self.rename, trouble: self.trouble.clone(),
            note: self.note.as_ref().map(|s| Note { n: s.n, text: s.text.clone(), undo: s.undo.is_some(), over_game: s.over_game }),
        }
    }
    fn start(&mut self, cx: &mut Cx<Self>) { self.start_game(cx) }
    fn settings(&mut self, cx: &mut Cx<Self>) { self.look_at_settings(cx) }
    fn played(&mut self, was: &Played, cx: &mut Cx<Self>) {
        if was.game == cx.played().game { return }
        let (outside, notes, imported) = (self.outside.clone(), self.notes, self.imported.0);
        *self = Builds { notes, imported: (imported, None), want: self.want, last_id: self.last_id, ..Builds::new(outside) };
        self.start_game(cx);
    }
    fn prices(&mut self, cx: &mut Cx<Self>) { self.rates = cx.prices().rates(self.unit); self.price(cx); self.compare(cx); cx.changed() }
    fn told(&mut self, topic: &str, data: &Value, cx: &mut Cx<Self>) {
        match topic {
            topics::ITEM => self.again(cx),
            topics::OVERLAY => if data == true { self.again(cx) },
            topics::CHARACTER => self.heard_character(data, cx),
            topics::DATA => {
                (self.passives, self.no_passives, self.weapons, self.reading_passives, self.gems2, self.needs) = (None, None, None, false, None, None);
                self.work_out(cx)
            }
            "personal" => self.signed(data["on"] != false && data["signedIn"] == true, cx),
            _ => {}
        }
    }
    fn act(&mut self, what: Do, cx: &mut Cx<Self>) {
        match what {
            Do::Tree(all) => self.tree(all, cx),
            Do::Refresh { anew } => { self.opening |= anew; self.refresh(cx) }
            Do::Pick(rel) => if self.picked == rel && rel.is_some() { let rel = rel.unwrap(); self.unread.remove(&rel); self.read_build(&rel, cx); self.work_out(cx) } else { self.pick(rel, cx) },
            Do::Use(rel) => { self.save(cx, |w| w["activeBuild"] = rel.into()); }
            Do::Pin(rel) => { self.save(cx, |w| change::pin(w, &rel)); }
            Do::OwnOrder(on) => { self.save(cx, |w| if on { w["sortBy"] = "manual".into() } else if let Some(o) = w.as_object_mut() { o.remove("sortBy"); }); }
            Do::Copy(rel) => self.one("pob-duplicate", json!({ "relPath": rel }), |f, v, cx| {
                let Some(to) = v["relPath"].as_str().map(str::to_string) else { return };
                let poe2 = f.poe2;
                cx.ask_later(Lane::Files, "pob-list", f.args(json!({})), move |a, f, cx| {
                    if f.poe2 != poe2 { return }
                    f.listed(answer(a), cx);
                    f.pick(Some(to.clone()), cx);
                    if let Some(id) = f.ids.get(&to) { f.rename = Some((f.rename.map_or(0, |r| r.0) + 1, *id)) }
                    cx.changed();
                });
            }, cx),
            Do::Import(text) => self.import(text, cx),
            Do::OpenInPob(rel) => self.with_pob("pob-open", rel, cx),
            Do::ShowFile(rel) => self.with_pob("pob-show", rel, cx),
            Do::Follow(rel, on) => {
                let name = self.me.name.clone();
                if name.is_empty() { return }
                self.save(cx, |w| { change::set_follow(w, &name, on.then_some(&rel)); if on { w["activeBuild"] = rel.as_str().into() } });
            }
            Do::SetPick(rel, p) => { self.save(cx, |w| change::set_pick(w, &rel, &p)); }
            Do::Unlink(rel, apart) => { self.save(cx, |w| {
                change::set_unlinked(w, &rel, apart);
                // Together again: the gear comes back to the gems' stage.
                if !apart { let p = change::picked(w, &rel); change::set_pick(w, &rel, &Pick { gear: None, ..p }) }
            }); }
            Do::Got(name) => {
                let poe2 = self.poe2;
                cx.change_tool(CAMPAIGN, |w| {
                    let s = if poe2 { &mut w["poe2"]["state"] } else { &mut w["state"] };
                    if !s.is_object() { return }
                    let mut all = words(&s["gemsGot"]);
                    if all.contains(&name) { all.retain(|g| *g != name) } else { all.push(name) }
                    s["gemsGot"] = json!(all);
                });
                self.look_at_settings(cx);
            }
            Do::Notes { poe2, rel, text } => {
                let text = Some(text).filter(|t| !t.trim().is_empty());
                cx.change_tool(KIND, |w| change::set_text(mine_mut(w, poe2), "myNotes", &rel, text.as_deref()));
                self.look_at_settings(cx)
            }
            Do::Trades(rel, folder) => { self.save(cx, |w| change::set_text(w, "tradeFolders", &rel, folder.as_deref())); }
            Do::Set(key, v) => { cx.change_tool(KIND, |w| w[key] = v); self.look_at_settings(cx) }
            Do::Want { costs, character, tree } => {
                let was = std::mem::replace(&mut self.want, (costs, character, tree));
                if was == self.want { return }
                if tree { self.load_passives(cx) }
                if was.0 != costs { self.price(cx) }
                if was.1 != character { self.compare(cx) }
                cx.changed();
            }
            Do::NewTrades(rel, name) => {
                let poe2 = self.poe2;
                cx.change_tool(others::SEARCHES, |w| woke_searches::change::add_folder(woke_searches::change::list_mut(w, poe2), &name));
                self.save(cx, |w| change::set_text(w, "tradeFolders", &rel, Some(&name)));
            }
            Do::TradeSite(name, base) => {
                let mut q = json!({ "query": { "status": { "option": "online" }, "name": name }, "sort": { "price": "asc" } });
                if !base.is_empty() { q["query"]["type"] = base.into() }
                let league = cx.played().league.clone();
                if !league.is_empty() { cx.link(&woke_net::trade::poe2::search_url("www.pathofexile.com", &league, &q, self.poe2)) }
            }
            Do::Rule(key, on) => { let poe2 = self.poe2; cx.change_tool(others::FILTER, |w| others::set_rule(w, poe2, key, on)); self.look_at_settings(cx) }
            Do::AddRegex(rel, name, text) => {
                let (poe2, mut said) = (self.poe2, Ok(()));
                cx.change(|s| said = others::add_regex(s, poe2, &rel, &name, &text));
                if let Err(e) = said { self.say(e, None, cx) }
                self.look_at_settings(cx)
            }
            Do::RemoveRegex(rel, id) => {
                let (poe2, mut gone) = (self.poe2, None);
                let name = self.others.regexes(&rel).into_iter().find(|r| r.id == id).map(|r| r.shown().to_string()).unwrap_or_default();
                cx.change(|s| gone = others::remove_regex(s, poe2, &rel, id));
                if let Some(g) = gone { self.say(format!("Removed \"{name}\" from the Regex library"), Some(Undo::Regex(g)), cx) }
                self.look_at_settings(cx)
            }
            Do::SearchStash(text) => cx.search_stash(&text),
            Do::JewelSearch(rel, forbidden) => {
                let mut kind = "";
                cx.change(|s| kind = others::jewel_search(s, &rel, forbidden));
                cx.open(kind, Value::Null)
            }
            Do::ReadCharacter => if self.poe2 { self.character.pending = true; self.refresh(cx) } else { self.ask_character(true, cx) },
            Do::IsMe(rel) => { cx.change_tool(KIND, |w| w["poe2CharacterBuild"] = rel.into()); self.look_at_settings(cx); self.look_for_import(cx) }
            Do::Timeless(ask) => {
                if self.timeless.as_ref().is_some_and(|t| t.0 == ask) { return }
                self.timeless = None;
                let mut args = self.args(ask.clone());
                self.own_pob(&mut args);
                cx.ask_later(Lane::Aside, "pob-timeless", args, move |a, f, cx| match answer(a) {
                    Ok(a) => { f.timeless = Some(Arc::new((ask, a))); cx.changed() }
                    Err(e) => cx.log(&format!("PoB builds: Timeless jewels weren't read: {e}")),
                });
            }
            Do::Undo(n) => if let Some(u) = self.note.take_if(|s| s.n == n).and_then(|s| s.undo) { cx.changed(); self.undo(u, cx) },
            Do::NoteOver(n) => if self.note.take_if(|s| s.n == n).is_some() { cx.changed() },
        }
    }
}
