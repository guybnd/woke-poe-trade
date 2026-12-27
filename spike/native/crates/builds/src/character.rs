//! Your character beside a build: what you wear, socket and have taken against what
//! the build asks for. PoE 1's is what pathofexile.com last said of it; PoE 2's is the
//! build Path of Building imported from it, since that site lists only PoE 1's.
use crate::costs::Price;
use crate::passives::{Diff, Nodes, Owner, diff, point_ids};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;
use woke_base::text::{locale_cmp, trim};
use woke_pob::Entry;
use woke_pob::in_use::Loadout;
use woke_pob::item::Item;
use woke_pob::model::{gear_order, is_gear, ordered};
use woke_pob::parse::{Details, Group, Slot, Tree};

/// Passives from here on are a cluster jewel's: the site and PoB number them each their own way.
const CLUSTER_IDS: u64 = 0x10000;

#[derive(Clone, Debug, PartialEq)]
pub struct WornGem { pub name: String, pub level: Option<f64>, pub quality: Option<f64>, pub support: bool }
/// Linked gems.
#[derive(Clone, Debug, PartialEq)]
pub struct WornGems { pub slot: String, pub gems: Vec<WornGem> }

/// PoE 1: one read of your character from pathofexile.com.
#[derive(Clone, Debug)]
pub struct Read {
    pub name: String,
    pub league: String,
    /// Or its ascendancy.
    pub class: String,
    pub level: Option<i64>,
    pub read_at: f64,
    pub gear: Vec<Slot>,
    pub gems: Vec<WornGems>,
    pub nodes: Vec<u64>,
    pub cluster_nodes: Vec<u64>,
    pub masteries: BTreeMap<u64, u64>,
    /// By the socket's place in the game's own order (`Passives::jewel_slots`).
    pub jewels: Vec<(usize, Arc<Item>)>,
    pub class_id: Option<i64>,
    pub ascend_class_id: Option<i64>,
}
impl Read {
    /// The `snapshot` of "character-sync".
    pub fn of(v: &Value) -> Option<Read> {
        let (who, tree) = (&v["character"], &v["tree"]);
        let text = |v: &Value| v.as_str().unwrap_or("").to_string();
        let ids = |v: &Value| v.as_array().into_iter().flatten().filter_map(Value::as_f64).filter(|n| *n >= 0.).map(|n| n as u64).collect();
        let list = |v: &Value| v.as_array().cloned().unwrap_or_default();
        Some(Read {
            name: who["name"].as_str()?.into(), league: text(&who["league"]), class: text(&who["class"]), level: who["level"].as_f64().map(|n| n as i64), read_at: v["readAt"].as_f64().unwrap_or(0.),
            gear: list(&v["gear"]).iter().map(|g| Slot { slot: text(&g["slot"]), item: Arc::new(Item::of(&g["item"])) }).collect(),
            gems: list(&v["gems"]).iter().map(|g| WornGems { slot: text(&g["slot"]), gems: list(&g["gems"]).iter().map(|x| WornGem { name: text(&x["name"]), level: x["level"].as_f64(), quality: x["quality"].as_f64(), support: x["support"] == true }).collect() }).collect(),
            nodes: ids(&tree["nodes"]), cluster_nodes: ids(&tree["clusterNodes"]),
            masteries: tree["masteries"].as_object().into_iter().flatten().filter_map(|(n, e)| Some((n.parse().ok()?, e.as_f64()? as u64))).collect(),
            jewels: list(&tree["jewels"]).iter().filter_map(|j| Some((j["x"].as_f64().filter(|x| *x >= 0. && x.fract() == 0.)? as usize, Arc::new(Item::of(&j["item"]))))).collect(),
            class_id: tree["classId"].as_f64().map(|n| n as i64), ascend_class_id: tree["ascendClassId"].as_f64().map(|n| n as i64),
        })
    }
}

/// Your character, from either game's source.
#[derive(Clone, Debug, Default)]
pub struct Mine {
    pub gear: Vec<Slot>,
    pub gems: Vec<WornGems>,
    /// None: PoE 2's import has no tree.
    pub tree: Option<Tree>,
    pub jewels: Vec<(u64, Arc<Item>)>,
}
/// What your own tree is called beside a build's.
pub const YOURS: &str = "Your character";
impl Mine {
    pub fn of_read(r: &Read, jewel_slots: &[u64]) -> Mine {
        let nodes: Vec<u64> = r.nodes.iter().copied().filter(|id| *id < CLUSTER_IDS).collect();
        Mine { gear: r.gear.clone(), gems: r.gems.clone(), tree: Some(Tree::made(YOURS, &nodes, r.masteries.clone())), jewels: r.jewels.iter().filter_map(|(x, i)| Some((*jewel_slots.get(*x)?, i.clone()))).collect() }
    }
    /// What PoB has active in it.
    pub fn of_import(d: &Details) -> Mine {
        let sets = || d.item_sets.iter().filter(|s| !s.divider);
        let trees = || d.trees.iter().filter(|t| !t.divider);
        let tree = trees().find(|t| t.is_active).or_else(|| trees().next());
        let gems = d.skills.iter().filter(|g| g.enabled).map(|g| WornGems { slot: g.slot.clone(), gems: ordered(g).map(|x| WornGem { name: x.name.clone(), level: x.level, quality: x.quality, support: x.support }).collect() });
        Mine {
            gear: sets().find(|s| s.is_active).or_else(|| sets().next()).map(|s| s.slots.clone()).unwrap_or_default(),
            gems: gems.filter(|g| !g.gems.is_empty()).collect(),
            jewels: tree.iter().flat_map(|t| &t.sockets).map(|s| (s.node as u64, s.item.clone())).collect(),
            tree: tree.map(|t| { let mut t = t.clone(); (t.title, t.is_active) = (YOURS.into(), false); t }),
        }
    }
}

// ---- gear ----

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fit {
    /// The same unique, or the same item by its name.
    Match,
    /// On the build's base. Its mods aren't weighed.
    Base,
    Differs,
    Missing,
    /// The build has nothing there.
    Extra,
}
impl Fit { /** Something to get. */ pub fn off(self) -> bool { matches!(self, Fit::Differs | Fit::Missing) } }
#[derive(Clone, Debug)]
pub struct GearRow { pub slot: String, pub build: Option<Arc<Item>>, pub worn: Option<Arc<Item>>, pub fit: Fit }

fn low(s: &str) -> String { trim(s).to_lowercase() }
fn same_name(a: &Item, b: &Item) -> bool { low(&a.name) == low(&b.name) }
fn base(i: &Item) -> String { i.plain_base().to_lowercase() }
/// Slots whose items may lie in any order.
fn alike(slot: &str) -> Option<&'static str> { ["Ring", "Flask"].into_iter().find(|g| slot.starts_with(g)) }

/// Flasks, and the weapons you swap to, only where the build has one.
pub fn gear(build: &[Slot], worn: &[Slot]) -> Vec<GearRow> {
    // One slot twice: the last, where the first was.
    fn put<'a>(to: &mut Vec<(&'a str, &'a Arc<Item>)>, s: &'a Slot) { match to.iter_mut().find(|x| x.0 == s.slot) { Some(x) => x.1 = &s.item, None => to.push((&s.slot, &s.item)) } }
    let (mut wants, mut has) = (vec![], vec![]);
    for s in build.iter().filter(|s| is_gear(&s.slot) || s.slot.starts_with("Flask")) { put(&mut wants, s) }
    for s in worn { put(&mut has, s) }
    let of = |all: &[(&str, &Arc<Item>)], slot: &str| all.iter().find(|x| x.0 == slot).map(|x| x.1.clone());
    let more = has.iter().map(|x| x.0).filter(|s| is_gear(s) && !s.starts_with("Flask") && !wants.iter().any(|w| w.0 == *s));
    let mut rows: Vec<GearRow> = wants.iter().map(|x| x.0).chain(more).map(|slot| {
        let (want, have) = (of(&wants, slot), of(&has, slot));
        let mut fit = match (&want, &have) {
            (None, _) => Fit::Extra,
            (_, None) => Fit::Missing,
            (Some(w), Some(h)) if w.unique() || h.unique() => if same_name(w, h) { Fit::Match } else { Fit::Differs },
            (Some(w), Some(h)) => match (base(w), base(h)) {
                (a, b) if !a.is_empty() && a == b => if same_name(w, h) { Fit::Match } else { Fit::Base },
                // A magic item has no base of its own: the same name is the same item.
                (a, b) if a.is_empty() && b.is_empty() && w.rarity == h.rarity && same_name(w, h) => Fit::Match,
                _ => Fit::Differs,
            },
        };
        if let Some(w) = want.as_ref().filter(|_| fit != Fit::Match) && let Some(kind) = alike(slot) {
            let named = w.unique() || w.rarity == "RARE";
            let others = || worn.iter().filter(|x| x.slot != slot && alike(&x.slot) == Some(kind)).map(|x| &x.item);
            if others().any(|x| same_name(w, x) && (named || base(x) == base(w))) { fit = Fit::Match }
            else if !named && fit != Fit::Base && others().any(|x| !base(x).is_empty() && base(x) == base(w)) { fit = Fit::Base }
        }
        GearRow { slot: slot.into(), build: want, worn: have, fit }
    }).collect();
    rows.sort_by_key(|r| gear_order(&r.slot));
    rows
}

// ---- gems ----

/// A gem by any of its names: PoB leaves a support's " Support" out.
pub fn gem_key(name: &str) -> String { low(without_support(name)) }
fn without_support(name: &str) -> &str {
    const END: &str = " support";
    name.len().checked_sub(END.len()).filter(|at| name.get(*at..).is_some_and(|e| e.eq_ignore_ascii_case(END))).map_or(name, |at| &name[..at])
}
#[derive(Clone, Debug, PartialEq)]
pub struct GemRow { pub slot: String, pub label: String, /** In link order: its name, whether it's a support, and whether you have it. */ pub gems: Vec<(String, bool, bool)>, /** Yours with these that the build doesn't link here. */ pub extra: Vec<String> }

/// Each of the build's groups beside yours that shares most gems with it, sooner one in the same item.
pub fn gems(groups: &[Group], worn: &[WornGems]) -> Vec<GemRow> {
    groups.iter().filter(|g| g.enabled).filter_map(|g| {
        let own: Vec<_> = ordered(g).collect();
        let label = if g.label.is_empty() { own.iter().find(|x| !x.support).map_or(&g.slot, |x| &x.name) } else { &g.label };
        let want: HashSet<String> = own.iter().map(|x| gem_key(&x.name)).collect();
        let shared = |c: &WornGems| c.gems.iter().filter(|x| want.contains(&gem_key(&x.name))).count();
        // The first of equals.
        let best = worn.iter().filter(|c| shared(c) > 0).rev().max_by_key(|c| (shared(c), c.slot == g.slot));
        let have: HashSet<String> = best.iter().flat_map(|c| &c.gems).map(|x| gem_key(&x.name)).collect();
        (!own.is_empty()).then(|| GemRow {
            slot: g.slot.clone(), label: label.clone(),
            gems: own.iter().map(|x| (x.name.clone(), x.support, have.contains(&gem_key(&x.name)))).collect(),
            extra: best.iter().flat_map(|c| &c.gems).filter(|x| !want.contains(&gem_key(&x.name))).map(|x| x.name.clone()).collect(),
        })
    }).collect()
}

/// The best level and quality you socket of each gem, by `gem_key`.
#[derive(Clone, Debug, Default)]
pub struct Socketed(HashMap<String, (Option<f64>, Option<f64>)>);
#[derive(Clone, Debug, PartialEq)]
pub struct Have {
    /// "18 → 20", "q5 → 20": below what the build asks for. "" when it's there.
    pub behind: String,
    /// "level 19, quality 5%", for its tooltip.
    pub yours: String,
    /// "19/5".
    pub short: String,
}
impl Socketed {
    pub fn of(all: &[WornGems]) -> Socketed {
        let mut out: HashMap<String, (Option<f64>, Option<f64>)> = HashMap::new();
        let n = |x: Option<f64>| x.unwrap_or(0.);
        for x in all.iter().flat_map(|g| &g.gems) {
            let was = out.entry(gem_key(&x.name)).or_insert((x.level, x.quality));
            if (n(x.level), n(x.quality)) > (n(was.0), n(was.1)) { *was = (x.level, x.quality) }
        }
        Socketed(out)
    }
    pub fn is_empty(&self) -> bool { self.0.is_empty() }
    /// `level`, `quality`: what the build asks for, where it says.
    pub fn have(&self, name: &str, level: Option<f64>, quality: Option<f64>) -> Option<Have> {
        let &(l, q) = self.0.get(&gem_key(name))?;
        let up = level.zip(l).filter(|(want, l)| l < want).map(|(want, l)| format!("{l} → {want}"));
        let better = quality.filter(|want| *want > 0. && q.unwrap_or(0.) < *want).map(|want| format!("q{} → {want}", q.unwrap_or(0.)));
        let yours = [l.map(|l| format!("level {l}")), q.filter(|q| *q != 0.).map(|q| format!("quality {q}%"))];
        Some(Have {
            behind: up.into_iter().chain(better).collect::<Vec<_>>().join(" · "),
            yours: yours.into_iter().flatten().collect::<Vec<_>>().join(", "),
            short: format!("{}/{}", l.map_or("?".into(), |l| l.to_string()), q.unwrap_or(0.)),
        })
    }
}

// ---- jewels and the whole ----

#[derive(Clone, Debug)]
pub struct JewelRow { pub node: u64, /** "" for a cluster jewel's socket. */ pub socket: String, pub build: Option<Arc<Item>>, pub worn: Option<Arc<Item>>, pub fit: Fit }

/// Socket by socket. PoB keeps jewels in sockets the tree no longer takes: only those it takes count.
pub fn jewels(tree: Option<&Tree>, mine: &[(u64, Arc<Item>)], nodes: Option<&Nodes>) -> Vec<JewelRow> {
    fn put(to: &mut Vec<(u64, Arc<Item>)>, node: u64, item: &Arc<Item>) { match to.iter_mut().find(|x| x.0 == node) { Some(x) => x.1 = item.clone(), None => to.push((node, item.clone())) } }
    let taken: HashSet<u64> = tree.into_iter().flat_map(Tree::ids).collect();
    let (mut want, mut have) = (vec![], vec![]);
    for s in tree.iter().flat_map(|t| &t.sockets).filter(|s| taken.contains(&(s.node as u64))) { put(&mut want, s.node as u64, &s.item) }
    for (node, item) in mine { put(&mut have, *node, item) }
    let of = |all: &[(u64, Arc<Item>)], node: u64| all.iter().find(|x| x.0 == node).map(|x| x.1.clone());
    let more = have.iter().map(|x| x.0).filter(|n| !want.iter().any(|w| w.0 == *n));
    let mut rows: Vec<JewelRow> = want.iter().map(|x| x.0).chain(more).map(|node| {
        let (build, worn) = (of(&want, node), of(&have, node));
        let fit = match (&build, &worn) {
            (None, _) => Fit::Extra,
            (_, None) => Fit::Missing,
            (Some(b), Some(w)) if same_name(b, w) => Fit::Match,
            (Some(b), Some(w)) if b.rarity != "UNIQUE" && w.rarity != "UNIQUE" && base(b) == base(w) => Fit::Base,
            _ => Fit::Differs,
        };
        let n = nodes.and_then(|n| n.get(&node));
        let socket = n.map_or("", |n| if !n.name.is_empty() { &n.name } else if n.asc.is_some() { "Ascendancy socket" } else { "" });
        JewelRow { node, socket: socket.into(), build, worn, fit }
    }).collect();
    rows.sort_by(|a, b| (a.fit == Fit::Extra).cmp(&(b.fit == Fit::Extra)).then_with(|| locale_cmp(&a.socket, &b.socket)));
    rows
}

#[derive(Clone, Debug)]
pub struct Compared {
    pub gear: Vec<GearRow>,
    pub gems: Vec<GemRow>,
    /// From yours to the build's: added = to take, removed = to refund.
    pub tree: Option<Diff>,
    /// None: the build has no tree.
    pub tree_title: Option<String>,
    pub jewels: Vec<JewelRow>,
}
impl Compared {
    pub fn gear_off(&self) -> usize { self.gear.iter().filter(|r| r.fit.off()).count() }
    pub fn gems_missing(&self) -> usize { self.gems.iter().flat_map(|g| &g.gems).filter(|x| !x.2).count() }
}
/// `l`: PoE 1's by your stage, PoE 2's as picked. `who`: PoE 2's build, whose passives read by its class.
pub fn compare(mine: &Mine, d: &Details, l: &Loadout, nodes: Option<&Nodes>, who: &Owner) -> Compared {
    let tree = l.tree.or_else(|| d.trees.iter().find(|t| t.is_active));
    let ids = |t: &Tree| point_ids(t).into_iter().filter(|id| *id < CLUSTER_IDS).collect::<Vec<_>>();
    Compared {
        gear: gear(l.gear.as_ref().map_or(&[], |g| &g.item.slots), &mine.gear),
        gems: gems(l.skills.as_ref().map_or(&d.skills, |s| &s.item.groups), &mine.gems),
        tree: tree.zip(mine.tree.as_ref()).map(|(t, m)| diff(nodes, &ids(m), &ids(t), who)),
        tree_title: tree.map(|t| t.title.clone()),
        jewels: jewels(tree, &mine.jewels, nodes),
    }
}

// ---- what to get next ----

#[derive(Clone, Debug)]
pub struct Upgrade { pub slot: String, pub item: Arc<Item>, pub price: Option<Price> }
#[derive(Clone, Debug, Default)]
pub struct Upgrades { /** Priced uniques cheapest first, then those with no price, then rares. */ pub rows: Vec<Upgrade>, pub chaos: f64, pub at_least: bool }
pub fn upgrades(rows: &[GearRow], price: impl Fn(&Item) -> Option<Price>) -> Upgrades {
    let mut out: Vec<Upgrade> = rows.iter().filter(|r| r.fit.off()).filter_map(|r| {
        let item = r.build.clone()?;
        Some(Upgrade { slot: r.slot.clone(), price: item.unique().then(|| price(&item)).flatten(), item })
    }).collect();
    let rank = |u: &Upgrade| match (u.item.unique(), u.price) { (true, Some(_)) => 0, (true, None) => 1, _ => 2 };
    let cost = |u: &Upgrade| u.price.map_or(0., |p| p.low);
    out.sort_by(|a, b| rank(a).cmp(&rank(b)).then(cost(a).total_cmp(&cost(b))));
    Upgrades { chaos: out.iter().map(cost).sum(), at_least: out.iter().any(|u| u.price.is_none_or(|p| p.high.is_some())), rows: out }
}

// ---- PoE 2: which build is your character ----

/// Every build PoB imported from that character, best first; `name` empty: from any.
/// PoB keeps its mark on every later save, so a plan made from the import has it too:
/// the one you picked, then one named after the character, then the newest.
pub fn imports<'a>(builds: &'a [Entry], name: &str, picked: Option<&str>) -> Vec<&'a Entry> {
    let hash = (!name.is_empty()).then(|| sha1_hex(name));
    let low = name.to_lowercase();
    let mut all: Vec<&Entry> = builds.iter().filter(|b| b.summary.import_hash.as_ref().is_some_and(|h| !h.is_empty() && hash.as_ref().is_none_or(|w| w == h))).collect();
    let rank = |b: &Entry| (Some(b.rel_path.as_str()) != picked, low.is_empty() || !b.name.to_lowercase().contains(&low));
    all.sort_by(|a, b| rank(a).cmp(&rank(b)).then(b.mtime.total_cmp(&a.mtime)));
    all
}
pub fn sha1_hex(text: &str) -> String { use sha1::Digest; sha1::Sha1::digest(text.as_bytes()).iter().map(|b| format!("{b:02x}")).collect() }

/// Worn gear whose mods always hold: no weapon you swap to, no flask, whose last while it's used.
pub(crate) fn counts(slot: &str) -> bool { is_gear(slot) && !slot.starts_with("Flask") }
