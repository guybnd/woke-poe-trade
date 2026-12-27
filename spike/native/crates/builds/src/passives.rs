//! The passive trees of both games: their nodes, what changes between two of a
//! build's trees, and which node is under the mouse (passive-tree.ts, asc-layout.ts,
//! poe2/tree-nodes.ts, poe2/tree-view.ts, weapon-sets.ts, old-tree.ts).
use crate::clusters::Clusters;
use indexmap::IndexMap;
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use woke_pob::parse::Tree;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind { Small, Notable, #[serde(alias = "keystone")] Key, Jewel, Mastery, Asc, AscStart, Start, Wormhole }
#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    pub id: u64,
    pub x: f64,
    pub y: f64,
    pub kind: Kind,
    /// Small ascendancy nodes have none, so lists leave them out.
    pub name: String,
    pub stats: Vec<String>,
    /// Linked ones. In PoE 1 each link is said once, at one of its ends.
    pub out: Vec<u64>,
    pub icon: String,
    /// Of `Art::groups` in PoE 1, with its ring's radius round that group's
    /// middle, and where on it: clockwise from up, in radians.
    pub group: usize,
    pub radius: f64,
    pub angle: f64,
    /// Which ascendancy it's of. Those lie far off the tree.
    pub asc: Option<String>,
    /// Moved to where the window draws it; only those ascendancy nodes are drawn.
    pub placed: bool,
    /// PoE 2: one option of a choice notable. The notable is drawn, not it.
    pub option: bool,
    /// PoE 2: what a class (by name) or an ascendancy (by id) reads here instead.
    pub reads: Vec<(String, Words)>,
    /// PoE 2: what else the drawing and the tooltip want to know of it.
    pub raw: Option<Raw>,
}
/// The game's own kind, where `Node::kind` only says it's an ascendancy's, and its name.
/// `plus`: "+5 to any Attribute", which has its own frame.
#[derive(Clone, Debug, PartialEq)]
pub struct Raw { pub kind: Kind, pub name: String, pub plus: bool, pub hide_links: bool, /** Only an anoint gives it. */ pub anoint_only: bool }
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Words { pub name: String, pub stats: Vec<String>, pub icon: String }
impl Node {
    /// Drawn on the tree, and how big, in tree units; 0: not at all.
    pub fn radius(&self, poe2: bool) -> f64 {
        if matches!(self.kind, Kind::Asc | Kind::AscStart) && !self.placed { return 0. }
        match self.kind {
            _ if poe2 && self.option => 0.,
            Kind::Mastery if poe2 => 0.,
            Kind::Asc => if self.name.is_empty() { 40. } else { 60. },
            Kind::Small => 34., Kind::Notable | Kind::Jewel | Kind::Wormhole => 54., Kind::Key => 82., Kind::Mastery => 70., Kind::Start | Kind::AscStart => 40.,
        }
    }
    /// As this character reads it: PoE 2's classes share a start, and read some nodes there their own way.
    pub fn read_by(self: &Arc<Node>, who: &Owner) -> Arc<Node> {
        let own = |key: Option<&str>| key.and_then(|k| self.reads.iter().find(|r| r.0 == k));
        match own(who.ascendancy.as_deref()).or_else(|| own(who.class.as_deref())) {
            Some((_, w)) => Arc::new(Node { name: w.name.clone(), stats: w.stats.clone(), icon: w.icon.clone(), ..(**self).clone() }),
            None => self.clone(),
        }
    }
}
/// Whose tree it is: PoB's name of the class, and the tree's own id of the ascendancy.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Owner { pub class: Option<String>, pub ascendancy: Option<String> }
/// In the data's own order.
pub type Nodes = IndexMap<u64, Arc<Node>>;

/// A picture with many small ones on it, and where each is: x, y, width, height.
#[derive(Clone, Debug, Deserialize)]
pub struct Sheet { pub url: String, /** Of the app's own, in its data folder; else it's found by the address. */ #[serde(skip)] pub spare: Option<String>, pub coords: HashMap<String, [f64; 4]> }
#[derive(Clone, Debug, Default)]
pub struct Art {
    /// x, y, the sprite behind it ("" for none), and whether it's half a circle.
    pub groups: Vec<(f64, f64, String, i64)>,
    pub sprites: HashMap<String, Sheet>,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Ascendancy { pub id: String, pub name: Option<String>, #[serde(default)] pub start: Option<u64>, #[serde(default, rename = "variantOf")] pub variant_of: Option<String>, #[serde(default)] overrides: BTreeMap<u64, u64> }
#[derive(Clone, Debug, Deserialize)]
pub struct Class { pub name: String, pub start: u64, #[serde(default)] overrides: BTreeMap<u64, u64>, pub ascendancies: Vec<Ascendancy> }

pub struct Passives {
    pub poe2: bool,
    /// Where the tree's pictures are.
    pub root: PathBuf,
    pub nodes: Nodes,
    /// The game's jewel sockets in its own order: a read's jewel is a place in it.
    pub jewel_slots: Vec<u64>,
    // PoE 1.
    pub art: Art,
    masteries: HashMap<u64, Vec<String>>,
    pub clusters: Option<Clusters>,
    // PoE 2.
    pub version: String,
    pub classes: Vec<Class>,
    /// From, to, and the middle of the arc it's drawn as.
    pub links: Vec<(u64, u64, Option<(f64, f64)>)>,
}

/// In the order of `Node`.
type Row = (u64, f64, f64, Kind, String, Vec<String>, Vec<u64>, String, usize, f64, f64);
#[derive(Deserialize)]
struct File1 {
    nodes: Vec<serde_json::Value>,
    #[serde(default)] groups: Vec<(f64, f64, String, i64)>,
    #[serde(default)] sprites: HashMap<String, Sheet>,
    #[serde(default, rename = "masteryEffects")] mastery_effects: HashMap<u64, Vec<String>>,
    #[serde(default)] clusters: Option<Clusters>,
    #[serde(default, rename = "jewelSlots")] jewel_slots: Vec<u64>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Node2 { id: u64, kind: Kind, name: String, stats: Vec<String>, #[serde(default)] icon: String, x: f64, y: f64, group: usize, asc: Option<String>, choice_of: Option<u64>, #[serde(default)] any_attribute: bool, #[serde(default)] hide_links: bool, #[serde(default)] anoint_only: bool }
#[derive(Deserialize)]
struct File2 { version: String, classes: Vec<Class>, #[serde(rename = "jewelSlots")] jewel_slots: Vec<u64>, nodes: Vec<Node2>, links: Vec<Vec<f64>>, overrides: HashMap<u64, Override> }
#[derive(Deserialize)]
struct Override { name: String, stats: Vec<String>, #[serde(default)] icon: String }

/// Under the app's data folder (`cx.data_root()`).
fn file(poe2: bool) -> &'static str { if poe2 { "data/poe2/passive-tree.json" } else { "data/tree/passive-tree.json" } }
impl Passives {
    /// A megabyte to read and sort out: not on a window's thread.
    pub fn load(data_root: &Path, poe2: bool) -> Result<Passives, String> {
        let path = data_root.join(file(poe2));
        let bytes = std::fs::read(&path).map_err(|e| format!("The passive tree didn't load ({}: {e})", path.display()))?;
        let bad = |e: serde_json::Error| format!("The passive tree didn't load ({}: {e})", path.display());
        let all = if poe2 { Passives::of2(serde_json::from_slice(&bytes).map_err(bad)?) } else { Passives::of1(serde_json::from_slice(&bytes).map_err(bad)?).map_err(bad)? };
        Ok(Passives { root: data_root.into(), ..all })
    }
    /// Another tree in the same shape, for the painter: the atlas's.
    pub fn drawn_as(root: PathBuf, nodes: Nodes, art: Art) -> Passives {
        Passives { poe2: false, root, nodes, jewel_slots: vec![], art, masteries: HashMap::new(), clusters: None, version: String::new(), classes: vec![], links: vec![] }
    }
    fn of1(f: File1) -> Result<Passives, serde_json::Error> {
        let mut nodes = Nodes::with_capacity(f.nodes.len());
        for mut row in f.nodes {
            // A row of twelve is an ascendancy's; older data has shorter ones.
            let Some(cells) = row.as_array_mut() else { continue };
            let asc = if cells.len() > 11 { cells.swap_remove(11).as_str().filter(|a| !a.is_empty()).map(str::to_string) } else { None };
            for (i, or) in [(7, serde_json::json!("")), (8, 0.into()), (9, 0.into()), (10, 0.into())] { match cells.get_mut(i) { Some(c) if c.is_null() => *c = or, None => cells.push(or), _ => {} } }
            let (id, x, y, kind, name, stats, out, icon, group, radius, angle): Row = serde_json::from_value(row)?;
            nodes.insert(id, Arc::new(Node { id, x, y, kind, name, stats, out, icon, group, radius, angle, asc, placed: false, option: false, reads: vec![], raw: None }));
        }
        Ok(Passives { poe2: false, root: PathBuf::new(), nodes, jewel_slots: f.jewel_slots, art: Art { groups: f.groups, sprites: f.sprites }, masteries: f.mastery_effects, clusters: f.clusters, version: String::new(), classes: vec![], links: vec![] })
    }
    fn of2(f: File2) -> Passives {
        let of: HashMap<u64, &Node2> = f.nodes.iter().map(|n| (n.id, n)).collect();
        let mut next: HashMap<u64, Vec<u64>> = HashMap::new();
        let links: Vec<_> = f.links.iter().filter(|l| l.len() > 1).map(|l| (l[0] as u64, l[1] as u64, l.get(2).copied().zip(l.get(3).copied()))).collect();
        for (a, b, _) in &links {
            // Between the tree and an ascendancy they are for the eye, or go one way: points never flow along them.
            let asc = |id| of.get(id).is_none_or(|n: &&Node2| n.asc.is_none());
            if asc(a) != asc(b) { continue }
            next.entry(*a).or_default().push(*b);
            next.entry(*b).or_default().push(*a);
        }
        let mut reads: HashMap<u64, Vec<(String, Words)>> = HashMap::new();
        let small_asc = |n: &Node2| n.asc.is_some() && n.kind == Kind::Small;
        let mut add = |key: &str, id: u64, by: &[Option<&u64>]| {
            let Some(n) = of.get(&id) else { return };
            let mut w = Words { name: n.name.clone(), stats: n.stats.clone(), icon: n.icon.clone() };
            for o in by.iter().filter_map(|o| f.overrides.get((*o)?)) { w = Words { name: o.name.clone(), stats: o.stats.clone(), icon: if o.icon.is_empty() { w.icon } else { o.icon.clone() } } }
            if small_asc(n) { w.name.clear() }
            let own = reads.entry(id).or_default();
            match own.iter_mut().find(|r| r.0 == key) { Some(r) => r.1 = w, None => own.push((key.into(), w)) }
        };
        for c in &f.classes {
            for id in c.overrides.keys() { add(&c.name, *id, &[c.overrides.get(id)]) }
            for a in &c.ascendancies { for id in c.overrides.keys().chain(a.overrides.keys()) { add(&a.id, *id, &[c.overrides.get(id), a.overrides.get(id)]) } }
        }
        let nodes = f.nodes.iter().map(|n| (n.id, Arc::new(Node {
            id: n.id, x: n.x, y: n.y, stats: n.stats.clone(), icon: n.icon.clone(), group: n.group, radius: 0., angle: 0.,
            kind: if n.asc.is_some() && n.kind != Kind::AscStart { Kind::Asc } else { n.kind },
            name: if small_asc(n) { String::new() } else { n.name.clone() },
            out: next.remove(&n.id).unwrap_or_default(), asc: n.asc.clone(), placed: false, option: n.choice_of.is_some(), reads: reads.remove(&n.id).unwrap_or_default(),
            raw: Some(Raw { kind: n.kind, name: n.name.clone(), plus: n.any_attribute, hide_links: n.hide_links, anoint_only: n.anoint_only }),
        }))).collect();
        Passives { poe2: true, root: PathBuf::new(), nodes, jewel_slots: f.jewel_slots, art: Art::default(), masteries: HashMap::new(), clusters: None, version: f.version, classes: f.classes, links }
    }

    /// A mastery says what the effect picked for it gives.
    pub fn with_mastery(&self, n: &Arc<Node>, picked: &BTreeMap<u64, u64>) -> Arc<Node> {
        match picked.get(&n.id).filter(|_| n.kind == Kind::Mastery) { Some(e) => Arc::new(Node { stats: self.masteries.get(e).cloned().unwrap_or_default(), ..(**n).clone() }), None => n.clone() }
    }
    /// PoE 2's by its id ("Monk3") or its name ("Acolyte of Chayula"), with its class.
    pub fn ascendancy(&self, id: &str) -> Option<(&Class, &Ascendancy)> {
        let all = || self.classes.iter().flat_map(|c| c.ascendancies.iter().map(move |a| (c, a)));
        // Said twice, the last.
        all().filter(|x| x.1.id == id).last().or_else(|| { let low = id.to_lowercase(); all().find(|x| x.1.name.as_ref().is_some_and(|n| n.to_lowercase() == low)) })
    }
    /// PoE 2: the build's ascendancy, as PoB says it, else by the nodes it took.
    pub fn ascendancy_of(&self, t: &Tree) -> Option<String> {
        if let Some(a) = t.ascendancy.as_ref().filter(|a| self.ascendancy(a).is_some()) { return Some(a.clone()) }
        t.ids().find_map(|id| self.nodes.get(&id)?.asc.clone())
    }
    /// PoE 2: made on an older tree than this one. Ids that went are missing until PoB opens it.
    pub fn old_note(&self, t: &Tree) -> Option<String> {
        let parts = |v: &str| { let (a, b) = v.split_once(['.', '_'])?; let b: String = b.chars().take_while(char::is_ascii_digit).collect(); Some((a.parse::<u32>().ok()?, b.parse::<u32>().ok()?)) };
        let was = t.tree_version.as_deref()?;
        let (theirs, ours) = (parts(was)?, parts(&self.version)?);
        if !self.poe2 || theirs >= ours { return None }
        let (gone, now) = (t.ids().filter(|id| !self.nodes.contains_key(id)).count(), format!("{}.{}", ours.0, ours.1));
        let what = match gone { 0 => format!("PoE 2 is on the {now} tree now"), 1 => format!("1 passive isn't on the {now} tree"), n => format!("{n} passives aren't on the {now} tree") };
        Some(format!("Made on PoB's {} tree: {what}. Open it in PoB to update it.", was.replacen('_', ".", 1)))
    }
}

// ---- what changes between two trees ----

/// A tree's passives bought with passive points: PoE 2's weapon set ones are paid for apart.
pub fn point_ids(t: &Tree) -> Vec<u64> { t.ids().filter(|id| t.weapon_sets.get(id).is_none_or(|s| *s == 0)).collect() }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Diff {
    /// Passive points, as PoB counts them.
    pub added: usize,
    pub removed: usize,
    /// Spent apart from them.
    pub added_asc: usize,
    /// Worth naming: notables, keystones, sockets, ascendancy notables.
    pub added_names: Vec<Arc<Node>>,
    pub removed_names: Vec<Arc<Node>>,
}
pub fn diff(nodes: Option<&Nodes>, from: &[u64], to: &[u64], who: &Owner) -> Diff {
    let (before, after): (HashSet<_>, HashSet<_>) = (from.iter().collect(), to.iter().collect());
    let of = |id: &u64| nodes.and_then(|n| n.get(id));
    // Starts cost nothing, and the option of a choice comes with it. What the data doesn't know is a cluster jewel's: a point.
    let point = |id: &&u64| of(id).is_none_or(|n| !n.option && !matches!(n.kind, Kind::Asc | Kind::AscStart | Kind::Start));
    let named = |ids: &[&u64]| ids.iter().filter_map(|id| of(id)).filter(|n| !n.name.is_empty() && matches!(n.kind, Kind::Notable | Kind::Key | Kind::Jewel | Kind::Asc)).map(|n| n.read_by(who)).collect();
    let (added, removed): (Vec<_>, Vec<_>) = (to.iter().filter(|id| !before.contains(id)).collect(), from.iter().filter(|id| !after.contains(id)).collect());
    Diff {
        added: added.iter().copied().filter(point).count(), removed: removed.iter().copied().filter(point).count(),
        added_asc: added.iter().filter(|id| of(id).is_some_and(|n| n.kind == Kind::Asc && !n.option)).count(),
        added_names: named(&added), removed_names: named(&removed),
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State { Not, Keep, Add, Remove }
impl State {
    pub fn of(id: u64, from: &HashSet<u64>, to: &HashSet<u64>) -> State {
        match (from.contains(&id), to.contains(&id)) { (true, true) => State::Keep, (false, true) => State::Add, (true, false) => State::Remove, _ => State::Not }
    }
    /// Of the line between two: lit only when both ends are.
    pub fn link(self, b: State) -> State {
        use State::*;
        match (self, b) { (Not, _) | (_, Not) | (Remove, Add) | (Add, Remove) => Not, (Remove, _) | (_, Remove) => Remove, (Add, _) | (_, Add) => Add, _ => Keep }
    }
    /// For a node's tooltip.
    pub fn note(self) -> Option<&'static str> { match self { State::Add => Some("New in this tree"), State::Remove => Some("Goes away in this tree"), State::Keep => Some("Allocated"), State::Not => None } }
}

// ---- weapon sets, PoE 2 ----

pub const SET_NAMES: [&str; 3] = ["I", "II", "III"];
/// The sets a tree has passives on.
pub fn weapon_sets(t: &Tree) -> Vec<u8> { let mut s: Vec<u8> = t.ids().filter_map(|id| t.weapon_sets.get(&id).copied()).filter(|s| *s > 0).collect(); s.sort(); s.dedup(); s }
/// Those that count with `held` in hand: the tree's own and that set's. None held: all.
pub fn held_ids(t: &Tree, held: Option<u8>) -> Vec<u64> { t.ids().filter(|id| held.is_none() || t.weapon_sets.get(id).is_none_or(|s| *s == 0 || Some(*s) == held)).collect() }
/// "3 on set II", "2 on set I, 3 on set II": what comes over the tree before. `sign`: before each number.
pub fn weapon_adds(t: &Tree, before: &[u64], sign: &str) -> String {
    let had: HashSet<&u64> = before.iter().collect();
    let new: Vec<u8> = t.ids().filter(|id| !had.contains(id)).filter_map(|id| t.weapon_sets.get(&id).copied()).collect();
    (1..=3u8).filter_map(|s| { let n = new.iter().filter(|x| **x == s).count(); (n > 0).then(|| format!("{sign}{n} on set {}", SET_NAMES[usize::from(s) - 1])) }).collect::<Vec<_>>().join(", ")
}

// ---- where things are drawn ----

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bubble { pub x: f64, pub y: f64, pub r: f64 }
/// Since 3.30 the game shows a class's ascendancy in the main tree, in a bubble by
/// the class start. Measured on a Duelist's; the same rule would put the others over
/// their passives, so they wait for a measurement and stay where GGG has them.
const MEASURED: [(u64, f64, f64); 1] = [(50986, 0., -918.)];
/// Room round the outermost node.
const PAD: f64 = 160.;
/// Where an ascendancy's start sits on the tree; none: not measured.
pub fn asc_centre(all: &Nodes, root: &Node) -> Option<(f64, f64)> {
    let start = all.values().find(|n| n.kind == Kind::Start && n.out.contains(&root.id))?;
    MEASURED.iter().find(|m| m.0 == start.id).map(|m| (start.x + m.1, start.y + m.2))
}
#[derive(Debug, Default)]
pub struct Placed { pub nodes: Vec<Arc<Node>>, /** To go after the art's own groups. */ pub groups: Vec<(f64, f64, String, i64)>, pub bubbles: Vec<Bubble> }
/// PoE 1: the ascendancies these points are in, as copies where they're drawn.
/// `in_tree`: only those with a place in the game's own tree.
pub fn place_ascendancies(all: &Nodes, ids: &HashSet<u64>, art: &Art, in_tree: bool) -> Placed {
    let mut out = Placed::default();
    let names: HashSet<&str> = ids.iter().filter_map(|id| all.get(id)).filter(|n| n.kind == Kind::Asc).filter_map(|n| n.asc.as_deref()).collect();
    if names.is_empty() { return out }
    let mut by: IndexMap<&str, Vec<&Arc<Node>>> = IndexMap::new();
    for n in all.values() { if let Some(a) = n.asc.as_deref().filter(|a| names.contains(a)) { by.entry(a).or_default().push(n) } }
    for own in by.values() {
        let Some(root) = own.iter().find(|n| n.kind == Kind::AscStart) else { continue };
        let at = asc_centre(all, root);
        if at.is_none() && in_tree { continue }
        let (dx, dy) = at.map_or((0., 0.), |(x, y)| (x - root.x, y - root.y));
        let r = own.iter().map(|n| (n.x - root.x).hypot(n.y - root.y)).fold(f64::NEG_INFINITY, f64::max) + PAD;
        let mut moved: HashMap<usize, usize> = HashMap::new();
        for n in own {
            let g = *moved.entry(n.group).or_insert_with(|| {
                let (x, y) = art.groups.get(n.group).map_or((n.x, n.y), |g| (g.0, g.1));
                out.groups.push((x + dx, y + dy, String::new(), 0));
                art.groups.len() + out.groups.len() - 1
            });
            out.nodes.push(Arc::new(Node { x: n.x + dx, y: n.y + dy, group: g, placed: true, ..(***n).clone() }));
        }
        out.bubbles.push(Bubble { x: root.x + dx, y: root.y + dy, r });
    }
    out
}
/// PoE 2's tree has a hole in the middle where the game shows your ascendancy: class
/// starts sit on its edge, about 1440 out.
pub const HOLE: f64 = 1300.;
impl Passives {
    /// PoE 2: the tree as this character sees it, its ascendancy in the middle. And
    /// how much that shrinks to fit there: its art shrinks as much.
    pub fn placed2(&self, asc: Option<&str>, class: Option<&str>) -> (Nodes, f64) {
        let found = asc.and_then(|a| self.ascendancy(a));
        let who = Owner { class: found.map(|f| f.0.name.clone()).or(class.map(Into::into)), ascendancy: found.map(|f| f.1.id.clone()) };
        let mut out: Nodes = self.nodes.iter().map(|(id, n)| (*id, n.read_by(&who))).collect();
        let Some(drawn) = found.map(|f| f.1.variant_of.as_ref().unwrap_or(&f.1.id)) else { return (out, 1.) };
        let mine: Vec<Arc<Node>> = out.values().filter(|n| n.asc.as_ref() == Some(drawn)).cloned().collect();
        if mine.is_empty() { return (out, 1.) }
        let middle = |of: fn(&Node) -> f64| mine.iter().map(|n| of(n)).sum::<f64>() / mine.len() as f64;
        let (cx, cy) = (middle(|n| n.x), middle(|n| n.y));
        let k = (HOLE / mine.iter().map(|n| (n.x - cx).hypot(n.y - cy)).fold(1., f64::max)).min(1.);
        for n in mine { out.insert(n.id, Arc::new(Node { x: (n.x - cx) * k, y: (n.y - cy) * k, placed: true, ..(*n).clone() })); }
        (out, k)
    }
}
/// "+5 to any Attribute" says the one PoB picked for it.
pub fn with_attribute(n: &Arc<Node>, picks: &BTreeMap<u64, &'static str>) -> Arc<Node> {
    let Some(to) = picks.get(&n.id).and_then(|p| match *p { "str" => Some("Strength"), "dex" => Some("Dexterity"), "int" => Some("Intelligence"), _ => None }) else { return n.clone() };
    Arc::new(Node { stats: n.stats.iter().map(|s| s.replacen("any Attribute", to, 1)).collect(), ..(**n).clone() })
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area { pub x: f64, pub y: f64, pub w: f64, pub h: f64 }
/// What holds these nodes, with room round them. An ascendancy counts where it's drawn.
pub fn fit_box<'a>(nodes: impl Iterator<Item = &'a Arc<Node>>, pad: f64) -> Option<Area> {
    let mut b: Option<[f64; 4]> = None;
    for n in nodes.filter(|n| n.kind != Kind::Mastery && (!matches!(n.kind, Kind::Asc | Kind::AscStart) || n.placed)) {
        let [x0, y0, x1, y1] = b.unwrap_or([n.x, n.y, n.x, n.y]);
        b = Some([x0.min(n.x), y0.min(n.y), x1.max(n.x), y1.max(n.y)]);
    }
    b.map(|[x0, y0, x1, y1]| Area { x: x0 - pad, y: y0 - pad, w: x1 - x0 + 2. * pad, h: y1 - y0 + 2. * pad })
}
/// A point of the tree is at `x * zoom + ox`.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize)]
pub struct View { pub zoom: f64, pub ox: f64, pub oy: f64 }
/// The node nearest that point of the picture. `reach`: never less than so many
/// pixels, since small passives are tiny when zoomed out.
pub fn node_at<'a>(nodes: impl Iterator<Item = &'a Arc<Node>>, x: f64, y: f64, v: View, reach: f64, size: impl Fn(&Node) -> f64) -> Option<&'a Arc<Node>> {
    let mut best: Option<(&Arc<Node>, f64)> = None;
    for n in nodes {
        let r = size(n);
        if r == 0. { continue }
        let (limit, dx, dy) = (reach.max(r * v.zoom), n.x * v.zoom + v.ox - x, n.y * v.zoom + v.oy - y);
        let d = dx * dx + dy * dy;
        if d <= limit * limit && best.is_none_or(|b| d < b.1) { best = Some((n, d)) }
    }
    best.map(|b| b.0)
}
