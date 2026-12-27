//! A tree out of screenshots of the game's (shot-import.ts). crates/screen finds it in each and
//! says which lines and frames are lit; this makes the passives taken of that. The start's own
//! lines never read lit, and one can be under the game's own windows or off the picture, so a lit
//! group that doesn't reach the start is joined to it the shortest way.
use crate::model::Model;
use crate::plan::taken_order;
use indexmap::IndexSet;
use std::collections::{HashMap, HashSet};
use std::f64::consts::PI;
use std::sync::Arc;
use woke_builds::passives::Kind;
use woke_on_tree::plan::{Course, Plan, Stage, Tree};

/// How far lit frames reach past the lit lines: a shrunk picture's branches show by their frames
/// alone, and stray glow must not run the tree.
const GLOW: usize = 8;
/// What to look at in every picture of this tree.
pub struct Look { pub lines: Vec<(u64, u64)>, pub line_probes: Vec<Vec<f64>>, pub rings: Vec<u64>, pub ring_probes: Vec<Vec<f64>> }
impl Look {
    pub fn new(m: &Model, tree: Arc<Tree>) -> Look {
        // Nothing planned: every line of the tree is off the plan.
        let every = Course::new(&Arc::new(Plan { name: String::new(), tree, stages: vec![Stage::default()], refunds: true, start: None, inks: None }), 0);
        let rings: Vec<u64> = m.p.nodes.keys().copied().filter(|id| m.takes(*id) && m.links.contains_key(id)).collect();
        let ring = |id: &u64| {
            let n = m.node(*id)?;
            let r = 0.6 * match n.kind { Kind::Notable | Kind::Wormhole => 54., Kind::Key => 82., _ => 34. };
            Some((0..24).flat_map(|a| { let a = f64::from(a) * PI / 12.; [n.x + a.cos() * r, n.y + a.sin() * r] }).collect())
        };
        Look { lines: every.off_lines(), line_probes: every.off_probes(), ring_probes: rings.iter().filter_map(ring).collect(), rings }
    }
}
#[derive(Debug, Default, PartialEq)]
pub struct Read { /** Without the start. */ pub nodes: Vec<u64>, /** Of them, those no lit line touched. */ pub joined: usize, /** Lit ones, in all pictures. */ pub lines: usize }
/// `lit`, `rings`: for each picture, of `Look::lines` and `Look::rings`.
pub fn read(m: &Model, look: &Look, lit: &[Vec<bool>], rings: &[Vec<bool>]) -> Read {
    let any = |all: &[Vec<bool>], i: usize| all.iter().any(|l| l.get(i) == Some(&true));
    let on: Vec<(u64, u64)> = look.lines.iter().enumerate().filter(|(i, _)| any(lit, *i)).map(|l| *l.1).collect();
    let touched: IndexSet<u64> = on.iter().flat_map(|l| [l.0, l.1]).filter(|id| m.takes(*id)).collect();
    let mut next: HashMap<u64, Vec<u64>> = HashMap::new();
    for (a, b) in on.iter().filter(|l| touched.contains(&l.0) && touched.contains(&l.1)) { next.entry(*a).or_default().push(*b); next.entry(*b).or_default().push(*a) }
    let (mut groups, mut seen): (Vec<Vec<u64>>, HashSet<u64>) = Default::default();
    for id in &touched {
        if !seen.insert(*id) { continue }
        let (mut group, mut i) = (vec![*id], 0);
        while i < group.len() { for n in next.get(&group[i]).into_iter().flatten() { if seen.insert(*n) { group.push(*n) } } i += 1 }
        groups.push(group);
    }
    // The nearest first: a later one may join through it.
    let (mut taken, mut joined): (IndexSet<u64>, usize) = Default::default();
    while !groups.is_empty() {
        let now: Vec<u64> = taken.iter().copied().collect();
        let away = m.away(&now);
        let (i, id) = groups.iter().enumerate().flat_map(|(i, g)| g.iter().map(move |id| (i, *id))).min_by_key(|(_, id)| away.get(id).copied().unwrap_or(0)).expect("a group has one");
        let group = groups.remove(i);
        for id in m.path_to(&now, id) { if !group.contains(&id) { taken.insert(id); joined += 1 } }
        taken.extend(group);
    }
    let glows: HashSet<u64> = look.rings.iter().enumerate().filter(|(i, _)| any(rings, *i)).map(|r| *r.1).collect();
    taken.insert(m.start);
    let mut edge: Vec<u64> = taken.iter().copied().collect();
    for _ in 0..GLOW {
        let mut reached = vec![];
        for id in edge.iter().filter_map(|a| m.links.get(a)).flatten() { if glows.contains(id) && taken.insert(*id) { reached.push(*id) } }
        edge = reached;
    }
    taken.shift_remove(&m.start);
    // A picture doesn't say in which order: outward from the start, so the slider grows one tree.
    Read { nodes: taken_order(m, &taken.into_iter().collect::<Vec<_>>()), joined, lines: on.len() }
}
