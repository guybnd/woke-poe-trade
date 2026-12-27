//! The Jewel searcher at work: what each tab lists, read when it's first shown and let go of with
//! the window; a build other than the one in use; the seed scan; and the prices asked for with a
//! click, one trade search after the other. What is picked lives in the settings: `picks`.
use crate::eye;
use crate::forbidden::{self, Cheapest, Jewel, Notable, cheapest};
use crate::megalo::{self, Read};
use crate::pale::{self, Affinity};
use crate::rare::{self, Mod};
use crate::tags;
use crate::timeless::engine::{self, Timeless};
use crate::timeless::find::{self, Scan};
use crate::timeless::query::{self as seeds, Listed, Price};
use crate::timeless_view::Places;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};
use woke_builds::passives::{Kind, Passives};
use woke_core::GameData;
use woke_feature::{Cx, Feature, Lane, Played, topics};
use woke_net::client::{Client, Search, trade_link};
use woke_net::prices::units::Rates;
use woke_pob::parse::Details;
use woke_settings::{Game, is_module_on};

pub const KIND: &str = "woke-megalo";
/// Watcher's Eye's own window (PoE 1).
pub const EYE: &str = "woke-watchers-eye";
/// The pair finder's own window of old: its tab's choices are still kept there.
pub const FORBIDDEN: &str = "woke-forbidden";
const BUILDS: &str = "woke-pob-builds";
/// An answer of the trade site is shown this long.
pub const FRESH: i64 = 15 * 60 * 1000;
const MOST: usize = 200;
/// A search that never answers gives up its place after this. Waits for the site's limits count too.
const PATIENCE: Duration = Duration::from_secs(120);
/// Listings come ten to a request, the cheapest first.
const PAGE: usize = 10;
const PAGES: usize = 3;
const NO_TREE: &str = "Couldn't read the notable list: the passive tree isn't downloaded yet. Open PoB builds once to get it.";
const NO_TREE_2: &str = "Couldn't read PoE 2's passive tree.";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tab { Megalo, Forbidden, Pale, Rare, Timeless }
impl Tab {
    pub fn all(poe2: bool) -> &'static [Tab] { if poe2 { &[Tab::Megalo, Tab::Pale, Tab::Rare] } else { &[Tab::Megalo, Tab::Forbidden, Tab::Rare, Tab::Timeless] } }
    pub fn id(self) -> &'static str { ["megalo", "forbidden", "pale", "rare", "timeless"][self as usize] }
    pub fn of(id: &str) -> Option<Tab> { [Tab::Megalo, Tab::Forbidden, Tab::Pale, Tab::Rare, Tab::Timeless].into_iter().find(|t| t.id() == id) }
    /// The one shown; one that the game lacks is Megalomaniac's.
    pub fn shown(tool: &Value, poe2: bool) -> Tab { tool["tab"].as_str().and_then(Tab::of).filter(|t| Tab::all(poe2).contains(t)).unwrap_or(Tab::Megalo) }
}

/// Something that is read when it's wanted.
#[derive(Debug)]
pub enum Got<T> { Not, Reading, Failed(String), Is(Arc<T>) }
impl<T> Clone for Got<T> { fn clone(&self) -> Self { match self { Got::Not => Got::Not, Got::Reading => Got::Reading, Got::Failed(e) => Got::Failed(e.clone()), Got::Is(t) => Got::Is(t.clone()) } } }
impl<T> Got<T> {
    pub fn get(&self) -> Option<&Arc<T>> { if let Got::Is(t) = self { Some(t) } else { None } }
    pub fn failed(&self) -> Option<&str> { if let Got::Failed(e) = self { Some(e) } else { None } }
    fn of(r: Result<T, String>) -> Got<T> { match r { Ok(t) => Got::Is(Arc::new(t)), Err(e) => Got::Failed(e) } }
}
/// Both kinds of rare jewel, each mod with its stat on the trade site.
pub struct Rares { pub pools: [Vec<Mod>; 2], pub stats: [Vec<Option<(String, bool)>>; 2] }
pub struct Affinities { pub list: Vec<Affinity>, /** By `pale::key`. */ pub stats: HashMap<String, String> }
pub struct Rings { pub t: Timeless, pub p: Arc<Passives>, pub places: Places }

/// The seed scan's question, of its own.
#[derive(Clone, Debug, PartialEq)]
pub struct Ask { pub jewel: engine::Jewel, pub socket: u32, pub nodes: Vec<u32>, pub keys: Vec<String>, pub ascendancy: Option<String> }
/// Which seeds a price is about.
#[derive(Clone, Debug, PartialEq)]
pub struct Scope { pub jewel: engine::Jewel, pub conquerors: Vec<String>, pub max_div: Option<f64> }
/// The cheapest of each of the two.
#[derive(Clone, Debug, PartialEq)]
pub enum Pair { Busy, Failed(String), Is { flame: Cheapest, flesh: Cheapest, at: i64 } }
impl Pair {
    pub fn total(&self) -> Option<f64> { if let Pair::Is { flame, flesh, .. } = self { Some(flame.chaos? + flesh.chaos?) } else { None } }
}

#[derive(Clone)]
pub struct Shown {
    pub poe2: bool,
    /// The window's entry, and the pair finder's.
    pub tool: Arc<Value>,
    pub forbidden: Arc<Value>,
    /// The Watcher's Eye window's.
    pub eye: Arc<Value>,
    pub hotkey: Option<String>,
    pub league: Option<String>,
    /// As the price check asks.
    pub status: &'static str,
    pub rates: Rates,
    pub megalo: Got<Read>,
    pub pale: Got<Affinities>,
    pub rare: Got<Rares>,
    pub pairs: Got<Vec<Notable>>,
    pub rings: Got<Rings>,
    /// What Watcher's Eye rolls.
    pub mods: Got<Vec<eye::Mod>>,
    /// Builds that aren't the one in use, by their path; and that one too when PoB builds is off.
    pub builds: Vec<(String, Got<Details>)>,
    /// The build in use, when PoB builds is off and can't say.
    pub active: Option<String>,
    pub scan: Option<Arc<(Ask, Scan)>>,
    pub scanning: Option<Arc<Ask>>,
    /// poe.ninja's price of a pair, by the notable.
    pub estimates: Arc<HashMap<String, f64>>,
    quotes: Arc<HashMap<String, Pair>>,
    seeds: Arc<HashMap<String, (i64, Price)>>,
}
impl Shown {
    fn pair_key(&self, node: u64) -> String { format!("{}|{}|{node}", self.league.as_deref().unwrap_or(""), self.status) }
    pub fn pair(&self, node: u64, now: i64) -> Option<&Pair> { self.quotes.get(&self.pair_key(node)).filter(|p| !matches!(p, Pair::Is { at, .. } if now - at > FRESH)) }
    fn seed_key(&self, s: &Scope, seed: u32) -> String { format!("{}|{}|{}|{}|{}|{seed}", self.league.as_deref().unwrap_or(""), self.status, s.jewel.rule().id, s.conquerors.join("+"), s.max_div.map_or(String::new(), |m| m.to_string())) }
    pub fn seed(&self, s: &Scope, seed: u32, now: i64) -> Option<&Price> { self.seeds.get(&self.seed_key(s, seed)).filter(|p| p.1 == Price::Busy || now - p.0 < FRESH).map(|p| &p.1) }
    pub fn build(&self, rel: &str) -> Option<&Got<Details>> { self.builds.iter().find(|b| b.0 == rel).map(|b| &b.1) }
    /// What the shown tab is drawn from isn't asked for yet.
    pub fn wants(&self, t: Tab) -> bool {
        match t { Tab::Megalo => matches!(self.megalo, Got::Not), Tab::Pale => matches!(self.pale, Got::Not), Tab::Rare => matches!(self.rare, Got::Not), Tab::Forbidden => matches!(self.pairs, Got::Not), Tab::Timeless => matches!(self.rings, Got::Not) }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Window { Jewels, Eye }
pub enum Do {
    /// The window came up: builds may have been saved since, and what couldn't be read may be there now. With the
    /// number of its body: one made anew comes up before the last one is let go of.
    Opened(Window, u64),
    /// Lists that couldn't be read are tried again.
    Retry,
    /// The tab's list. The tree when PoB builds has it, so it isn't read twice.
    Want(Tab, Option<Arc<Passives>>),
    Again(Tab),
    /// The window is let go of: so are its lists.
    Rest(Window, u64),
    Change(Box<dyn FnOnce(&mut Value) + Send>),
    ChangeForbidden(Box<dyn FnOnce(&mut Value) + Send>),
    ChangeEye(Box<dyn FnOnce(&mut Value) + Send>),
    /// What Watcher's Eye rolls. True: again, after it couldn't be read.
    Mods(bool),
    /// None: the answer isn't wanted any more.
    Scan(Option<Ask>),
    Pair(Notable),
    Seeds(Scope, Vec<u32>),
    /// To pick a build there.
    OpenBuilds,
}

/// What the feature asks of the rest of the app.
pub trait Outside: Send + Sync + 'static {
    fn data(&self, game: Game) -> Option<Arc<GameData>>;
    /// The trade site of the game played, with its limits and its sign-in.
    fn client(&self, poe2: bool) -> Option<Client>;
}
enum Priced { Pair(Notable), Seeds(Scope, Vec<u32>) }
/// `divine`: what one was worth in that league.
struct Queued { of: Priced, league: String, status: &'static str, poe2: bool, divine: Option<f64> }

pub struct Jewels {
    out: Arc<dyn Outside>,
    now: Shown,
    passives: Option<Arc<Passives>>,
    /// Another one with each game and each set of data: a late list isn't for now.
    turn: u32,
    /// By `Window`: the body that is there.
    open: [Option<u64>; 2],
    /// Where the builds read are from.
    dir: String,
    queue: VecDeque<Queued>,
    asking: bool,
    scans: Arc<AtomicU32>,
}

impl Jewels {
    pub fn new(out: Arc<dyn Outside>) -> Jewels {
        Jewels {
            out, passives: None, turn: 0, open: [None; 2], dir: String::new(), queue: VecDeque::new(), asking: false, scans: Arc::default(),
            now: Shown {
                poe2: false, tool: Arc::default(), forbidden: Arc::default(), eye: Arc::default(), hotkey: None, league: None, status: "securable", rates: Rates::default(), megalo: Got::Not, pale: Got::Not, rare: Got::Not, pairs: Got::Not, rings: Got::Not, mods: Got::Not,
                builds: vec![], active: None, scan: None, scanning: None, estimates: Arc::default(), quotes: Arc::default(), seeds: Arc::default(),
            },
        }
    }
    fn game(&self) -> Game { if self.now.poe2 { Game::Poe2 } else { Game::Poe1 } }
    fn read(&mut self, cx: &mut Cx<Self>) {
        let (s, p) = (cx.settings(), cx.played());
        let league = Some(p.league.to_string()).filter(|l| !l.is_empty());
        let (tool, forbidden, eye) = (cx.tool(KIND), cx.tool(FORBIDDEN), cx.tool(EYE));
        let status = if woke_choices::Choices::read(&s, self.now.poe2).merchant_only { "securable" } else { "available" };
        let rates = cx.prices().rates(woke_choices::unit(&s, self.now.poe2));
        if (&tool, &forbidden, &eye, &league, status, &rates) != (&self.now.tool, &self.now.forbidden, &self.now.eye, &self.now.league, self.now.status, &self.now.rates) {
            self.now.hotkey = tool["hotkey"].as_str().filter(|k| !k.is_empty()).map(Into::into);
            if tool != *self.now.tool { self.now.tool = Arc::new(tool) }
            if forbidden != *self.now.forbidden { self.now.forbidden = Arc::new(forbidden) }
            if eye != *self.now.eye { self.now.eye = Arc::new(eye) }
            (self.now.league, self.now.status, self.now.rates) = (league, status, rates);
            cx.changed();
        }
        let own = &cx.tool(BUILDS);
        let active = Some(own["activeBuild"].as_str().unwrap_or("")).filter(|a| !a.is_empty() && !self.now.poe2 && !is_module_on(self.game(), &s, "pob-builds")).map(String::from);
        if active != self.now.active { self.now.active = active; cx.changed() }
        self.read_builds(false, cx);
    }
    /// The builds the strip can name. `again`: PoB may have saved them since.
    fn read_builds(&mut self, again: bool, cx: &mut Cx<Self>) {
        if self.open == [None; 2] || self.now.poe2 { return }
        let path = |w: &Value| w["pobPath"].as_str().filter(|p| !p.is_empty() && w["source"].as_str().is_none_or(|s| s == "pob")).map(String::from);
        let mut rels: Vec<String> = [path(&self.now.tool), path(&self.now.forbidden), self.now.active.clone()].into_iter().flatten().collect();
        let mut had = HashSet::new();
        rels.retain(|r| had.insert(r.clone()));
        let dir = cx.tool(BUILDS)["buildsDir"].as_str().unwrap_or("").to_string();
        if dir != self.dir { self.dir = dir; self.now.builds.clear() }
        self.now.builds.retain(|b| rels.contains(&b.0));
        for rel in rels {
            let had = self.now.builds.iter().any(|b| b.0 == rel);
            if had && !again { continue }
            if !had { self.now.builds.push((rel.clone(), Got::Reading)); cx.changed() }
            let mut args = json!({ "relPath": rel });
            if !self.dir.is_empty() { args["dir"] = self.dir.clone().into() }
            let (turn, dir) = (self.turn, self.dir.clone());
            cx.ask_later(Lane::Aside, "pob-xml", args, move |a, f, cx| {
                if f.turn != turn || f.dir != dir { return }
                let got = a.and_then(|t| serde_json::from_str::<String>(&t).map_err(|e| e.to_string())).map(|xml| woke_pob::parse::details(&xml));
                if let Some(b) = f.now.builds.iter_mut().find(|b| b.0 == rel) { b.1 = Got::of(got); cx.changed() }
            });
        }
    }
    /// The lists are of the last game or data.
    fn drop_lists(&mut self, cx: &mut Cx<Self>) {
        self.turn += 1;
        self.passives = None;
        self.scans.fetch_add(1, Ordering::Relaxed);
        let n = &mut self.now;
        (n.megalo, n.pale, n.rare, n.pairs, n.rings, n.scan, n.scanning) = (Got::Not, Got::Not, Got::Not, Got::Not, Got::Not, None, None);
        n.mods = Got::Not;
        n.builds.clear();
        cx.changed();
    }
    /// The jewels' window has its lists no more; the build in use may still be Watcher's Eye's.
    fn rest(&mut self, w: Window, body: u64, cx: &mut Cx<Self>) {
        if self.open[w as usize] != Some(body) { return }
        self.open[w as usize] = None;
        if w == Window::Eye && self.open != [None; 2] { self.now.mods = Got::Not; return cx.changed() }
        // On its way it won't come any more: it's asked for again.
        let mods = Some(self.now.mods.clone()).filter(|m| self.open != [None; 2] && !matches!(m, Got::Reading));
        self.drop_lists(cx);
        self.now.mods = mods.unwrap_or(Got::Not);
        self.read_builds(false, cx)
    }
    fn retry(&mut self, cx: &mut Cx<Self>) {
        fn again<T>(g: &mut Got<T>) -> bool { let failed = g.failed().is_some(); if failed { *g = Got::Not } failed }
        let n = &mut self.now;
        if [again(&mut n.megalo), again(&mut n.pale), again(&mut n.rare), again(&mut n.pairs), again(&mut n.rings), again(&mut n.mods)].contains(&true) { cx.changed() }
    }
    fn estimate(&mut self, cx: &Cx<Self>) {
        let mut rows: HashMap<String, Vec<f64>> = HashMap::new();
        if !self.now.poe2 { for i in cx.prices().list().items.iter().filter(|i| &*i.kind == "ForbiddenJewel") { rows.entry(i.name.to_string()).or_default().push(i.chaos) } }
        self.now.estimates = Arc::new(rows.into_iter().filter_map(|(n, r)| Some((n, forbidden::estimate(&r)?))).collect());
    }

    // ---- the lists ----

    /// `work` gets the data's folder, the items and the tree, read first when it isn't there.
    fn list<T: Send + Sync + 'static>(&mut self, at: fn(&mut Shown) -> &mut Got<T>, tree: bool, cx: &mut Cx<Self>, work: impl FnOnce(&Path, &GameData, Option<&Arc<Passives>>) -> Result<T, String> + Send + 'static) {
        if !matches!(at(&mut self.now), Got::Not) { return }
        *at(&mut self.now) = Got::Reading;
        cx.changed();
        let (root, out, had, game, turn) = (cx.data_root(), self.out.clone(), self.passives.clone(), self.game(), self.turn);
        cx.later(Lane::Aside, move || guarded("Couldn't read this list.", || {
            let no_tree = if game == Game::Poe2 { NO_TREE_2 } else { NO_TREE };
            let passives = match had { None if tree => Some(Passives::load(&root, game == Game::Poe2).map(Arc::new).map_err(|_| no_tree.to_string())), had => had.map(Ok) }.transpose();
            passives.and_then(|p| {
                let data = out.data(game).ok_or("Couldn't read the item data.")?;
                Ok((work(&root, &data, p.as_ref())?, p))
            })
        }), move |got, f: &mut Self, cx| {
            if f.turn != turn { return }
            let got = got.map(|(t, p)| { if f.passives.is_none() { f.passives = p } t });
            *at(&mut f.now) = Got::of(got);
            cx.changed();
        });
    }
    fn want(&mut self, t: Tab, cx: &mut Cx<Self>) {
        let poe2 = self.now.poe2;
        if !Tab::all(poe2).contains(&t) { return }
        match t {
            Tab::Megalo => self.list(|n| &mut n.megalo, true, cx, move |_, data, p| {
                let p = p.expect("asked for");
                let pool = if poe2 {
                    // In the file's order: of two with one name the second says more.
                    let mut all: Vec<_> = p.nodes.values().filter(|n| n.raw.as_ref().is_some_and(|r| r.kind == Kind::Notable && !r.anoint_only) && n.asc.is_none()).collect();
                    all.sort_by_key(|n| n.id);
                    megalo::pool2(all.iter().map(|n| (n.id, &*n.name, &*n.stats)), data)
                } else { megalo::pool1(p.clusters.iter().flat_map(|c| c.notables()), data) };
                if pool.list.is_empty() { return Err(if poe2 { NO_TREE_2 } else { NO_TREE }.into()) }
                Ok(Read::new(pool, tags::of(poe2)))
            }),
            Tab::Forbidden => { self.estimate(cx); self.list(|n| &mut n.pairs, true, cx, |_, data, p| {
                let p = p.expect("asked for");
                let all = forbidden::notables(data, |id| p.nodes.get(&id).map(|n| (&*n.stats, n.asc.as_deref())));
                if all.is_empty() { Err(NO_TREE.into()) } else { Ok(all) }
            }) }
            Tab::Pale => self.list(|n| &mut n.pale, false, cx, |root, data, _| {
                let list = file(root, "poe2/affinities.json").and_then(|b| pale::read(&b)).ok_or("Couldn't read the Affinities.")?;
                Ok(Affinities { stats: list.iter().filter_map(|a| Some((pale::key(a.tier, &a.name), pale::stat(data, a.tier, &a.name)?))).collect(), list })
            }),
            Tab::Rare => self.list(|n| &mut n.rare, false, cx, move |root, data, _| {
                let emotions = if poe2 { file(root, "poe2/emotions.json") } else { None };
                let pools = file(root, rare::file(poe2)).and_then(|b| rare::read(&b, emotions.as_deref(), poe2)).ok_or("Couldn't read the jewel mod list.")?;
                let own = if poe2 { file(root, "poe2/explicit-pools.json").and_then(|b| rare::jewel_stats(&b)) } else { None };
                let stats = [0, 1].map(|i: usize| pools[i].iter().map(|m| rare::stat(data, &m.text, m.from, own.as_ref())).collect());
                Ok(Rares { pools, stats })
            }),
            Tab::Timeless => self.list(|n| &mut n.rings, true, cx, |root, _, p| {
                let t = file(root, "tree/timeless.json").ok_or_else(|| "no file".to_string()).and_then(|b| Timeless::read(&b)).map_err(|_| "Couldn't read the Timeless jewel data.")?;
                let p = p.expect("asked for").clone();
                let places = Places::new(&p, &t);
                if places.sockets.is_empty() { return Err(NO_TREE.into()) }
                Ok(Rings { t, p, places })
            }),
        }
    }

    // ---- the seeds ----

    fn scan(&mut self, ask: Option<Ask>, cx: &mut Cx<Self>) {
        if ask.is_some() && (self.now.scanning.as_deref() == ask.as_ref() || self.now.scanning.is_none() && self.now.scan.as_ref().map(|s| &s.0) == ask.as_ref()) { return }
        let mine = self.scans.fetch_add(1, Ordering::Relaxed) + 1;
        self.now.scanning = None;
        cx.changed();
        let (Some(ask), Got::Is(rings)) = (ask, &self.now.rings) else { self.now.scan = None; return };
        self.now.scanning = Some(Arc::new(ask.clone()));
        let (rings, now) = (rings.clone(), self.scans.clone());
        cx.later(Lane::Aside, move || {
            if now.load(Ordering::Relaxed) != mine { return None }
            let got = guarded("", || find::scan(&rings.t, &find::Ask { jewel: ask.jewel, socket: ask.socket, nodes: &ask.nodes, keys: &ask.keys, ascendancy: ask.ascendancy.as_deref() }, &now).ok_or_else(String::new)).ok()?;
            Some((ask, got))
        }, move |got, f: &mut Self, cx| {
            if f.scans.load(Ordering::Relaxed) != mine { return }
            f.now.scanning = None;
            if let Some(g) = got { f.now.scan = Some(Arc::new(g)) }
            cx.changed();
        });
    }

    // ---- the prices ----

    fn price(&mut self, of: Priced, cx: &mut Cx<Self>) {
        let (Some(league), now) = (self.now.league.clone(), cx.now()) else { return };
        match &of {
            Priced::Pair(n) => {
                let key = self.now.pair_key(n.node);
                if matches!(self.now.pair(n.node, now), Some(Pair::Busy | Pair::Is { .. })) { return }
                Arc::make_mut(&mut self.now.quotes).insert(key, Pair::Busy);
            }
            Priced::Seeds(scope, all) => {
                let keys: Vec<String> = all.iter().map(|s| self.now.seed_key(scope, *s)).collect();
                let kept = Arc::make_mut(&mut self.now.seeds);
                kept.retain(|_, p| p.1 == Price::Busy || now - p.0 < FRESH);
                for k in keys { kept.insert(k, (now, Price::Busy)); }
            }
        }
        cx.changed();
        self.queue.push_back(Queued { of, league, status: self.now.status, poe2: self.now.poe2, divine: cx.prices().divine });
        self.next(cx);
    }
    fn next(&mut self, cx: &mut Cx<Self>) {
        if self.asking { return }
        let Some(q) = self.queue.pop_front() else { return };
        self.asking = true;
        let client = self.out.client(q.poe2).ok_or_else(|| "The trade site isn't ready yet. Try again in a moment.".to_string());
        // As the question names it, whatever is played when the answer comes.
        let was = Shown { league: Some(q.league.clone()), status: q.status, ..self.now.clone() };
        match q.of {
            Priced::Pair(of) => {
                let key = was.pair_key(of.node);
                cx.later(Lane::Aside, move || guarded(BAD_ANSWER, || pair_of(&client?, &of, &q.league, q.status)), move |got, f: &mut Self, cx| {
                    let price = got.and_then(|both| {
                        let divine = q.divine.filter(|d| *d > 0.).ok_or("Waiting for the divine rate from poe.ninja. Try again in a moment.")?;
                        let [flame, flesh] = both.map(|(all, total)| cheapest(all.iter().map(|l| (l.amount, &*l.currency)), total, divine));
                        Ok(Pair::Is { flame, flesh, at: cx.now() })
                    });
                    let kept = Arc::make_mut(&mut f.now.quotes);
                    kept.insert(key, price.unwrap_or_else(Pair::Failed));
                    let now = cx.now();
                    kept.retain(|_, p| !matches!(p, Pair::Is { at, .. } if now - *at > FRESH));
                    while kept.len() > MOST {
                        let Some(old) = kept.iter().filter_map(|(k, p)| match p { Pair::Is { at, .. } => Some((*at, k)), Pair::Failed(_) => Some((0, k)), Pair::Busy => None }).min().map(|o| o.1.clone()) else { break };
                        kept.remove(&old);
                    }
                    f.answered(cx);
                });
            }
            Priced::Seeds(scope, all) => {
                let keys: HashMap<u32, String> = all.iter().map(|s| (*s, was.seed_key(&scope, *s))).collect();
                cx.later(Lane::Aside, move || guarded(BAD_ANSWER, || seeds_of(&client?, &scope, &all, &q.league, q.status)).unwrap_or_else(|e| all.iter().map(|s| (*s, Price::Failed(e.clone()))).collect()), move |got, f: &mut Self, cx| {
                    let (now, kept) = (cx.now(), Arc::make_mut(&mut f.now.seeds));
                    for (s, p) in got { if let Some(k) = keys.get(&s) { kept.insert(k.clone(), (now, p)); } }
                    f.answered(cx);
                });
            }
        }
    }
    fn answered(&mut self, cx: &mut Cx<Self>) { self.asking = false; cx.changed(); self.next(cx) }
}

fn file(root: &Path, name: &str) -> Option<Vec<u8>> { std::fs::read(root.join("data").join(name)).ok() }
/// A fault in this work says why, and holds up nothing that waits for it.
fn guarded<T>(why: &str, work: impl FnOnce() -> Result<T, String>) -> Result<T, String> { std::panic::catch_unwind(std::panic::AssertUnwindSafe(work)).unwrap_or_else(|_| Err(why.into())) }
const BAD_ANSWER: &str = "Couldn't read the trade site's answer.";
fn left(end: Instant) -> Duration { end.saturating_duration_since(Instant::now()) }
fn search(client: &Client, body: Value, league: &str, end: Instant) -> Result<Arc<woke_net::trade::listing::SearchResult>, String> {
    client.search(Search { body, league: league.into(), fresh: false, as_is: false }).wait_for(left(end))
}
type Read5 = (Vec<Listed>, u32);
fn pair_of(client: &Client, n: &Notable, league: &str, status: &str) -> Result<[Read5; 2], String> {
    let end = Instant::now() + PATIENCE;
    let one = |j: Jewel| -> Result<Read5, String> {
        let found = search(client, n.query(j, status), league, end)?;
        if found.result.is_empty() { return Ok((vec![], 0)) }
        let ids = found.result.iter().take(5).cloned().collect();
        let all = client.fetch(found.id.clone(), ids, false).wait_for(left(end))?;
        Ok((all.into_iter().map(|l| Listed { amount: l.price_amount, currency: l.price_currency }).collect(), found.total as u32))
    };
    Ok([one(Jewel::Flame)?, one(Jewel::Flesh)?])
}
fn seeds_of(client: &Client, scope: &Scope, all: &[u32], league: &str, status: &str) -> Result<Vec<(u32, Price)>, String> {
    let end = Instant::now() + PATIENCE;
    let mut query = seeds::query(scope.jewel, &scope.conquerors, all, scope.max_div);
    query["status"] = json!({ "option": status });
    let found = search(client, json!({ "query": query, "sort": { "price": "asc" } }), league, end)?;
    let (mut read, mut missing, mut at): (Vec<(Option<u32>, Listed)>, HashSet<u32>, usize) = (vec![], all.iter().copied().collect(), 0);
    while at < found.result.len().min(PAGE * PAGES) && !missing.is_empty() {
        let ids = found.result.iter().skip(at).take(PAGE).cloned().collect();
        for l in client.fetch(found.id.clone(), ids, false).wait_for(left(end))? {
            let mods: Vec<String> = l.listed_item["explicitMods"].as_array().into_iter().flatten().map(mod_text).collect();
            let seed = seeds::read_seed(&mods, scope.jewel);
            if let Some(s) = seed { missing.remove(&s); }
            read.push((seed, Listed { amount: l.price_amount, currency: l.price_currency }));
        }
        at += PAGE;
    }
    Ok(seeds::prices(all, &read, at as f64 >= found.total))
}
/// PoE 2's site sends some mods as an object.
fn mod_text(m: &Value) -> String { m.as_str().or(m["description"].as_str()).unwrap_or("").into() }

impl Feature for Jewels {
    // Not the pair finder's old window: that one is part of this tool and has no switch.
    const KINDS: &'static [&'static str] = &[KIND, EYE];
    type State = Shown;
    type Do = Do;
    fn state(&self) -> Shown { self.now.clone() }
    fn start(&mut self, cx: &mut Cx<Self>) { self.now.poe2 = cx.played().poe2(); self.read(cx) }
    fn settings(&mut self, cx: &mut Cx<Self>) { self.read(cx) }
    fn played(&mut self, was: &Played, cx: &mut Cx<Self>) {
        if was.game != cx.played().game { self.now.poe2 = cx.played().poe2(); self.drop_lists(cx) }
        self.read(cx)
    }
    fn prices(&mut self, cx: &mut Cx<Self>) { if !matches!(self.now.pairs, Got::Not) { self.estimate(cx); cx.changed() } self.read(cx) }
    fn told(&mut self, topic: &str, _: &Value, cx: &mut Cx<Self>) { if topic == topics::DATA { self.drop_lists(cx); self.read_builds(true, cx) } }
    fn act(&mut self, what: Do, cx: &mut Cx<Self>) {
        match what {
            Do::Opened(w, body) => { self.open[w as usize] = Some(body); self.retry(cx); self.read_builds(true, cx) }
            Do::Retry => self.retry(cx),
            Do::Want(t, tree) => { if self.passives.is_none() { self.passives = tree.filter(|p| p.poe2 == self.now.poe2) } self.want(t, cx) }
            Do::Again(t) => {
                let n = &mut self.now;
                match t { Tab::Megalo => n.megalo = Got::Not, Tab::Forbidden => n.pairs = Got::Not, Tab::Pale => n.pale = Got::Not, Tab::Rare => n.rare = Got::Not, Tab::Timeless => n.rings = Got::Not }
                self.want(t, cx)
            }
            Do::Rest(w, body) => self.rest(w, body, cx),
            Do::Change(f) => { cx.change_tool(KIND, f); self.read(cx) }
            Do::ChangeForbidden(f) => { cx.change(|s| f(pair_finder(s))); self.read(cx) }
            Do::ChangeEye(f) => { cx.change_tool(EYE, f); self.read(cx) }
            Do::Mods(again) => {
                if again && self.now.mods.failed().is_some() { self.now.mods = Got::Not }
                if !self.now.poe2 { self.list(|n| &mut n.mods, false, cx, |root, data, _| file(root, "tips/uniques.json").and_then(|b| eye::read(&b, data)).ok_or("Couldn't read Watcher's Eye's mods from the item data.".into())) }
            }
            Do::Scan(ask) => self.scan(ask, cx),
            Do::Pair(n) => self.price(Priced::Pair(n), cx),
            Do::Seeds(scope, all) => self.price(Priced::Seeds(scope, all), cx),
            Do::OpenBuilds => cx.open(BUILDS, json!({})),
        }
    }
}
/// The search's page. `query`: without who sells.
pub fn link(out: &dyn Outside, s: &Shown, mut query: Value) -> Option<String> {
    query["status"] = json!({ "option": s.status });
    Some(trade_link(&out.client(s.poe2)?.options(), s.league.as_deref()?, &json!({ "query": query, "sort": { "price": "asc" } }), None))
}
/// The pair finder's own entry, made when there is none.
pub fn pair_finder(settings: &mut Value) -> &mut Value {
    if !settings["widgets"].is_array() { settings["widgets"] = json!([]) }
    let all = settings["widgets"].as_array_mut().expect("just made");
    let at = all.iter().position(|w| w["wmType"] == FORBIDDEN).unwrap_or_else(|| {
        let id = all.iter().filter_map(|w| w["wmId"].as_i64()).max().unwrap_or(0) + 1;
        all.push(json!({ "wmId": id, "wmType": FORBIDDEN, "wmTitle": "Forbidden pair finder", "wmWants": "hide", "wmZorder": null, "wmFlags": ["invisible-on-blur"], "anchor": { "pos": "tl", "x": 10, "y": 12 }, "source": "pob", "pickClass": "Witch" }));
        all.len() - 1
    });
    &mut all[at]
}
