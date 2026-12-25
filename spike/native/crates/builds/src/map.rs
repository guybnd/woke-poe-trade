//! What a build's passive tree window shows: the tree with what this build's jewels
//! and ascendancy put on it, whose points are new against another tree, and what is
//! said of each passive (BuildTree.vue and poe2/BuildTreePoe2.vue without the drawing).
use crate::jewels::{Jewel, Rewrite, changed_by, is_timeless, rewritten, socketed, stats, timeless_ask, timeless_by_node};
use crate::passives::*;
use crate::totals::{Total, matching, totals};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;
use woke_pob::item::Item;
use woke_pob::parse::Tree;

/// Room round the build when it's fitted, in tree units.
const ROOM: f64 = 900.;

/// How Path of Building's own data says a Timeless jewel changes the passives round it.
#[derive(Clone, Debug, Default)]
pub struct Timeless { pub found: bool, missed: bool, by: HashMap<u64, (Rewrite, usize)> }

pub struct Map {
    pub p: Arc<Passives>,
    pub title: String,
    /// A page of the web, or none.
    pub url: Option<String>,
    pub nodes: Nodes,
    /// The art's groups, and those of what was added after them.
    pub groups: Vec<(f64, f64, String, i64)>,
    pub bubbles: Vec<Bubble>,
    pub to: HashSet<u64>,
    pub from: HashSet<u64>,
    /// Against another tree.
    pub comparing: bool,
    pub diff: Diff,
    pub jewels: Vec<Jewel>,
    /// PoE 2: the ascendancy in the middle, and how much it shrank to fit there.
    pub asc: Option<String>,
    pub scale: f64,
    pub class: String,
    /// PoE 2: the weapon sets with passives of their own.
    pub sets: Vec<u8>,
    /// What it's asked about its Timeless jewels; none has any: null.
    pub ask: Value,
    /// The colour of what's new.
    pub adds: u32,
    asked: Vec<usize>,
    shown: Tree,
    was: BTreeMap<u64, u64>,
    ids: Vec<u64>,
    old: Vec<u64>,
}
/// What hovering a passive shows.
pub enum Tip { Item(Arc<Item>), Passive { node: Arc<Node>, note: String } }

impl Map {
    /// `from`: the tree its changes are shown from. Quick, but not for every frame.
    pub fn new(p: &Arc<Passives>, shown: &Tree, from: Option<&Tree>, class: &str) -> Map {
        let (ids, was): (Vec<u64>, Option<Vec<u64>>) = (shown.ids().collect(), from.map(|t| t.ids().collect()));
        let to: HashSet<u64> = ids.iter().copied().collect();
        let old = was.clone().unwrap_or_else(|| if p.poe2 { vec![] } else { ids.clone() });
        let mut m = Map {
            p: p.clone(), title: shown.title.clone(), url: Some(shown.url.clone()).filter(|u| { let u = u.to_ascii_lowercase(); u.starts_with("https://") || u.starts_with("http://") }),
            nodes: Nodes::new(), groups: p.art.groups.clone(), bubbles: vec![], from: if was.is_some() { old.iter().copied().collect() } else { to.clone() }, to, comparing: was.is_some(), diff: Diff::default(), jewels: vec![],
            asc: None, scale: 1., class: class.into(), sets: vec![], ask: Value::Null, adds: crate::paint::ADD, asked: vec![], shown: shown.clone(), was: from.map_or(BTreeMap::new(), |t| t.masteries.clone()), ids, old,
        };
        if p.poe2 {
            m.asc = p.ascendancy_of(shown);
            (m.nodes, m.scale) = p.placed2(m.asc.as_deref(), Some(class).filter(|c| !c.is_empty()));
            m.sets = weapon_sets(shown);
        } else { m.grow(from) }
        m.diff = diff(Some(&m.nodes), was.as_deref().unwrap_or(&[]), &m.ids, &Owner::default());
        m
    }
    /// A tree with nothing on it but its points: the atlas's. `adds`: the colour of those new in `to`.
    pub fn plain(p: &Arc<Passives>, from: HashSet<u64>, to: HashSet<u64>, adds: u32) -> Map {
        let ids = to.iter().copied().collect();
        Map {
            p: p.clone(), title: String::new(), url: None, nodes: p.nodes.clone(), groups: p.art.groups.clone(), bubbles: vec![], comparing: from != to, from, to, diff: Diff::default(), jewels: vec![], asc: None, scale: 1., class: String::new(), sets: vec![],
            ask: Value::Null, adds, asked: vec![], shown: Tree::default(), was: BTreeMap::new(), ids, old: vec![],
        }
    }
    /// PoE 1: cluster jewels grow trees of their own off the outer sockets, and an ascendancy stands in its bubble.
    fn grow(&mut self, from: Option<&Tree>) {
        let p = self.p.clone();
        self.nodes = p.nodes.clone();
        // Said twice, the last one's in it.
        let jewel = |t: &Tree, id: u64| t.sockets.iter().rev().find(|s| s.node as u64 == id).map(|s| s.item.clone());
        let mut added = vec![];
        if let Some(c) = &p.clusters {
            let grown = c.grow(&p.nodes, &|id| jewel(&self.shown, id), self.groups.len());
            self.groups.extend(grown.groups);
            added = grown.nodes;
            // The other tree's too, or points it has and this one hasn't aren't drawn. With a cluster
            // jewel in the same socket this one's names stand: a node's number follows the socket.
            if let Some(t) = from {
                let have: HashSet<u64> = added.iter().map(|n| n.id).collect();
                let more = c.grow(&p.nodes, &|id| jewel(t, id), self.groups.len());
                self.groups.extend(more.groups);
                added.extend(more.nodes.into_iter().filter(|n| !have.contains(&n.id)));
            }
        }
        let every: HashSet<u64> = self.to.iter().chain(&self.old).copied().collect();
        let art = Art { groups: std::mem::take(&mut self.groups), ..Art::default() };
        let placed = place_ascendancies(&p.nodes, &every, &art, false);
        self.groups = art.groups;
        self.groups.extend(placed.groups);
        self.bubbles = placed.bubbles;
        for n in added.into_iter().chain(placed.nodes) { self.nodes.insert(n.id, n); }
        // In a socket that isn't taken a jewel does nothing.
        self.jewels = socketed(&self.shown.sockets).into_iter().filter(|j| self.to.contains(&j.node)).collect();
        let (asked, ask) = timeless_ask(&self.nodes, &self.jewels);
        if !asked.is_empty() { (self.asked, self.ask) = (asked, ask) }
    }
    pub fn timeless(&self, answer: &Value) -> Timeless {
        Timeless { found: answer["found"] == true, missed: answer["jewels"].as_array().is_some_and(|j| j.iter().any(Value::is_null)), by: timeless_by_node(&self.asked, answer) }
    }
    pub fn state(&self, id: u64) -> State { State::of(id, &self.from, &self.to) }
    /// The weapon set it's bought for.
    pub fn set(&self, id: u64) -> Option<u8> { self.shown.weapon_sets.get(&id).copied().filter(|s| *s > 0 && self.to.contains(&id)) }
    /// Of a weapon set that isn't held: it does nothing now.
    pub fn idle(&self, id: u64, held: Option<u8>) -> bool { held.is_some() && self.set(id).is_some_and(|s| Some(s) != held) }
    /// Passive points this tree takes; those of a weapon set are paid for apart.
    pub fn points(&self) -> usize { self.diff.added.saturating_sub(self.ids.iter().filter(|id| self.set(**id).is_some() && !(self.comparing && self.from.contains(id))).count()) }
    /// "3 on set I, 2 on set II".
    pub fn weapon_points(&self) -> String { if self.p.poe2 { weapon_adds(&self.shown, if self.comparing { &self.old } else { &[] }, if self.comparing { "+" } else { "" }) } else { String::new() } }
    pub fn old_note(&self) -> Option<String> { self.p.old_note(&self.shown) }

    /// As this build has it: a mastery's pick, a socket's jewel, the attribute picked, what a Timeless jewel made of it.
    pub fn read(&self, n: &Arc<Node>, t: Option<&Timeless>) -> Arc<Node> {
        if self.p.poe2 { return with_attribute(n, &self.shown.attributes) }
        if let Some(j) = self.jewels.iter().find(|j| j.node == n.id) { return Arc::new(Node { stats: stats(&j.item), ..(**n).clone() }) }
        let n = self.p.with_mastery(n, &self.shown.masteries);
        match t.and_then(|t| t.by.get(&n.id)) { Some((r, _)) => rewritten(&n, r), None => n }
    }
    pub fn totals(&self, held: Option<u8>, t: Option<&Timeless>) -> Vec<Total> {
        let ids = if self.p.poe2 { held_ids(&self.shown, held) } else { self.ids.clone() };
        totals(ids.iter().filter_map(|id| self.nodes.get(id)).map(|n| self.read(n, t)).collect::<Vec<_>>().iter())
    }
    pub fn find(&self, typed: &str, t: Option<&Timeless>) -> Vec<u64> {
        if self.p.poe2 { return matching(self.nodes.values(), typed) }
        matching(self.nodes.values().map(|n| self.read(n, t)).collect::<Vec<_>>().iter(), typed)
    }
    /// Under the totals.
    pub fn foot(&self, held: Option<u8>, t: Option<&Timeless>) -> String {
        if self.p.poe2 { return format!("From this tree and its attribute picks: no gear, jewels or ascendancy.{}", held.map_or(String::new(), |s| format!(" Weapon set passives: set {} only.", SET_NAMES[usize::from(s) - 1]))) }
        let more = match t {
            _ if self.asked.is_empty() => "",
            None => " Timeless jewels' changes aren't counted.",
            Some(t) if !t.found => " Timeless jewels' changes need Path of Building installed.",
            Some(t) if t.missed => " Some Timeless jewels' changes aren't counted.",
            Some(_) => " Timeless jewels' changes come from your Path of Building install.",
        };
        format!("From this tree, its masteries, its jewels and their cluster passives: no gear or ascendancy.{more}")
    }
    /// What holds the build, and the tree it comes from.
    pub fn area(&self) -> Area {
        let all = self.ids.iter().chain(&self.old).filter_map(|id| self.nodes.get(id)).filter(|n| !self.p.poe2 || n.radius(true) > 0.);
        fit_box(all, ROOM).unwrap_or(Area { x: -12000., y: -12000., w: 24000., h: 24000. })
    }
    pub fn tip(&self, n: &Arc<Node>, t: Option<&Timeless>) -> Tip {
        let mut notes: Vec<String> = self.state(n.id).note().map(Into::into).into_iter().collect();
        let nameless = |n: Arc<Node>| {
            if !n.name.is_empty() { return n }
            let name = match n.kind { Kind::Start => "Class start", Kind::AscStart => "Ascendancy start", Kind::Asc => n.raw.as_ref().map_or("Ascendancy passive", |r| &r.name), _ => "Passive" }.to_string();
            Arc::new(Node { name, ..(*n).clone() })
        };
        if self.p.poe2 {
            notes.extend(self.set(n.id).map(|s| format!("Weapon set {} only: bought with weapon set points, and works only while you hold that set", SET_NAMES[usize::from(s) - 1])));
            return Tip::Passive { node: nameless(self.read(n, None)), note: notes.join("\n") }
        }
        if let Some(j) = self.jewels.iter().find(|j| j.node == n.id) { return Tip::Item(j.item.clone()) }
        let mut node = n.clone();
        if n.kind == Kind::Mastery {
            // One that's dropped or changed says what it was too.
            let before = (self.comparing && self.from.contains(&n.id)).then(|| self.p.with_mastery(n, &self.was));
            let taken = self.to.contains(&n.id);
            if taken { node = self.read(n, None) } else if let Some(b) = &before { node = b.clone() }
            if let Some(b) = before.filter(|b| taken && !b.stats.is_empty() && b.stats != node.stats) { notes.push(format!("Was: {}", b.stats.join("; "))) }
        }
        if let Some((r, i)) = t.and_then(|t| t.by.get(&n.id)) {
            let by = &self.jewels[*i].item.name;
            notes.push(if r.replace { format!("Was {}, changed by {by}.", n.name) } else if r.stats.len() == 1 { format!("The last line is from {by}.") } else { format!("The last {} lines are from {by}.", r.stats.len()) });
            node = rewritten(&node, r);
        } else if let Some(j) = changed_by(&self.nodes, &self.jewels, n) {
            let by = &j.item.name;
            notes.push(if !is_timeless(&j.item) { format!("In the ring of {by}, which can change this passive.") }
                else if t.is_some_and(|t| !t.found) { format!("In the ring of {by}, which changes this passive. Its new stats need Path of Building installed.") }
                else { format!("In the ring of {by}, which changes this passive. Its new stats aren't shown.") });
        }
        Tip::Passive { node: nameless(node), note: notes.join(" · ") }
    }
}
