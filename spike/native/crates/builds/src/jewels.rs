//! Jewels in the passive tree: the ring of one with a radius, the passives in it that
//! the jewel changes, and what a Timeless jewel makes of each (tree-jewels.ts).
use crate::passives::{Kind, Node, Nodes};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::Arc;
use woke_pob::item::Item;
use woke_pob::parse::Socket;

/// Uniques that rewrite the passives in their ring. Not those that only count what's
/// allocated there, nor Thread of Hope and Impossible Escape, whose rings aren't drawn yet.
const CHANGERS: [&str; 25] = [
    "Lioneye's Fall", "Might of the Meek", "Unnatural Instinct", "Energised Armour", "Healthy Mind", "Brute Force Solution", "Careful Planning", "Efficient Training",
    "Fertile Mind", "Fluid Motion", "Inertia", "Cold Steel", "Fireborn", "Tempered Flesh", "Tempered Mind", "Tempered Spirit", "Transcendent Flesh", "Transcendent Mind",
    "Transcendent Spirit", "The Red Dream", "The Red Nightmare", "The Green Dream", "The Green Nightmare", "The Blue Dream", "The Blue Nightmare",
];
#[derive(Clone, Debug)]
pub struct Jewel { pub node: u64, pub item: Arc<Item>, /** In tree units. */ pub radius: Option<f64>, /** It changes the passives in its ring, not just counts them. */ pub changes: bool }
pub fn is_timeless(i: &Item) -> bool { i.base == "Timeless Jewel" }
/// A magic one's name has its affixes too: "Large Cluster Jewel of Fire".
pub fn is_cluster(i: &Item) -> bool {
    let name = if i.base.is_empty() { &i.name } else { &i.base };
    name.match_indices("Cluster Jewel").any(|(at, w)| !name[at + w.len()..].starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_'))
}
pub fn socketed(sockets: &[Socket]) -> Vec<Jewel> {
    sockets.iter().map(|s| {
        let radius = s.item.radius.as_deref().filter(|_| s.item.name != "Impossible Escape")
            // Path of Building's own.
            .and_then(|r| Some(match r { "Small" => 960., "Medium" => 1440., "Large" => 1800., "Very Large" => 2400., "Massive" => 2880., _ => return None }));
        Jewel { node: s.node as u64, item: s.item.clone(), radius, changes: radius.is_some() && (is_timeless(&s.item) || CHANGERS.contains(&s.item.name.as_str())) }
    }).collect()
}
fn inside(nodes: &Nodes, j: &Jewel, n: &Node) -> bool {
    matches!(n.kind, Kind::Small | Kind::Notable | Kind::Key) && nodes.get(&j.node).zip(j.radius).is_some_and(|(c, r)| { let (dx, dy) = (n.x - c.x, n.y - c.y); dx * dx + dy * dy <= r * r })
}
/// The passives a jewel in that socket can change.
pub fn in_ring<'a>(nodes: &'a Nodes, j: &'a Jewel) -> impl Iterator<Item = &'a Arc<Node>> { nodes.values().filter(move |n| inside(nodes, j, n)) }
/// The first jewel whose ring changes this passive.
pub fn changed_by<'a>(nodes: &Nodes, jewels: &'a [Jewel], n: &Node) -> Option<&'a Jewel> { jewels.iter().find(|j| j.changes && nodes.contains_key(&n.id) && inside(nodes, j, n)) }
/// What a socket gives through its jewel. Timeless and cluster jewels only say what they do to other passives.
pub fn stats(i: &Item) -> Vec<String> { if is_timeless(i) || is_cluster(i) { vec![] } else { i.implicits.iter().chain(&i.mods).cloned().collect() } }

/// `replace`: the passive's name and stats are others now; else these come on top.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Rewrite { pub replace: bool, #[serde(default)] pub name: Option<String>, pub stats: Vec<String> }
/// Which Timeless jewels there are to ask about, and the question for `pob-timeless`.
pub fn timeless_ask(nodes: &Nodes, jewels: &[Jewel]) -> (Vec<usize>, Value) {
    let asked: Vec<usize> = (0..jewels.len()).filter(|i| is_timeless(&jewels[*i].item) && jewels[*i].radius.is_some()).collect();
    let ask = asked.iter().map(|i| json!({
        "mods": jewels[*i].item.mods,
        // A cluster's own are never conquered.
        "nodes": in_ring(nodes, &jewels[*i]).filter(|n| n.id < 0x10000).map(|n| json!({ "id": n.id, "kind": match n.kind { Kind::Small => "small", Kind::Notable => "notable", _ => "key" }, "name": n.name })).collect::<Vec<_>>(),
    })).collect::<Vec<_>>();
    (asked, json!({ "jewels": ask }))
}
/// By node, with the jewel that did it: where two rings cross, the first in socket order.
pub fn timeless_by_node(asked: &[usize], answer: &Value) -> HashMap<u64, (Rewrite, usize)> {
    let mut out = HashMap::new();
    for (i, r) in asked.iter().zip(answer["jewels"].as_array().into_iter().flatten()) {
        for (id, r) in r.as_object().into_iter().flatten() {
            if let (Ok(id), Ok(r)) = (id.parse(), Rewrite::deserialize(r)) { out.entry(id).or_insert((r, *i)); }
        }
    }
    out
}
pub fn rewritten(n: &Arc<Node>, r: &Rewrite) -> Arc<Node> {
    let mut n = (**n).clone();
    if r.replace { if let Some(name) = &r.name { n.name = name.clone() } n.stats = r.stats.clone() } else { n.stats.extend(r.stats.iter().cloned()) }
    Arc::new(n)
}
