//! A strategy's tree as it's worked on: its points in the order they're taken, and the types
//! picked, out of a link and back (AtlasTree.vue without the drawing, plan-marks.ts).
use crate::model::Model;
use crate::tree::{decode, encode};
use std::collections::{BTreeMap, HashSet};
use woke_builds::passives::Kind;

/// Each step back is kept, up to so many.
const STEPS: usize = 50;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Points { /** Without the start. */ pub order: Vec<u64>, pub picks: BTreeMap<u64, u64> }
#[derive(Clone, Debug, Default)]
pub struct Plan { pub now: Points, undo: Vec<Points>, redo: Vec<Points>, /** Why the link can't be changed here: that would throw it away. */ pub unreadable: Option<String> }

impl Plan {
    pub fn read(m: &Model, url: &str) -> Plan {
        if url.trim().is_empty() { return Plan::default() }
        let Ok(t) = decode(url) else { return Plan { unreadable: Some("it isn't a pathofexile.com, poeplanner or poeatlasplanner atlas tree link".into()), ..Plan::default() } };
        let (mut order, mut lost) = (vec![], 0);
        for id in if t.sorted { taken_order(m, &t.nodes) } else { t.nodes } { if m.node(id).is_none() { lost += 1 } else if id != m.start && !order.contains(&id) { order.push(id) } }
        let picks = t.picks.into_iter().filter(|(id, e)| m.variant(*id, Some(*e)).is_some()).collect();
        Plan { now: Points { order, picks }, unreadable: (lost > 0).then(|| format!("{lost} of its passives aren't in this atlas (a link from an older league)")), ..Plan::default() }
    }
    pub fn link(&self) -> String { if self.now.order.is_empty() { String::new() } else { encode(&self.now.order, &self.now.picks.iter().map(|p| (*p.0, *p.1)).collect::<Vec<_>>()) } }
    pub fn has(&self, id: u64) -> bool { self.now.order.contains(&id) }
    pub fn can_undo(&self) -> bool { !self.undo.is_empty() }
    pub fn can_redo(&self) -> bool { !self.redo.is_empty() }
    fn commit(&mut self, next: Points) -> bool {
        if self.undo.len() == STEPS { self.undo.remove(0); }
        self.undo.push(std::mem::replace(&mut self.now, next));
        self.redo.clear();
        true
    }
    pub fn undo(&mut self) -> bool { let Some(p) = self.undo.pop_if(|_| self.unreadable.is_none()) else { return false }; self.redo.push(std::mem::replace(&mut self.now, p)); true }
    pub fn redo(&mut self) -> bool { let Some(p) = self.redo.pop_if(|_| self.unreadable.is_none()) else { return false }; self.undo.push(std::mem::replace(&mut self.now, p)); true }
    /// Throws a link that can't be read here away, on purpose.
    pub fn start_over(&mut self) { self.unreadable = None; self.commit(Points::default()); }
    /// It and the shortest way to it. `effect`: the type for it; others get their first.
    pub fn take(&mut self, m: &Model, id: u64, effect: Option<u64>) -> bool {
        let path = m.way(&self.now.order, id);
        if path.is_empty() { return false }
        let mut next = self.now.clone();
        for p in path.into_iter().rev() {
            next.order.push(p);
            if let Some(v) = m.variants.get(&p) { next.picks.entry(p).or_insert(v[0].effect); }
        }
        if let Some(e) = effect { next.picks.insert(id, e); }
        self.commit(next)
    }
    pub fn refund(&mut self, m: &Model, id: u64) -> bool {
        let gone = m.refund(&self.now.order, id);
        if gone.is_empty() { return false }
        let mut next = self.now.clone();
        next.order.retain(|id| !gone.contains(id));
        next.picks.retain(|id, _| !gone.contains(id));
        self.commit(next)
    }
    pub fn pick(&mut self, id: u64, effect: u64) -> bool { let mut next = self.now.clone(); next.picks.insert(id, effect); self.commit(next) }
}
/// A link with its passives by number, in an order they could be taken: outward from the start,
/// so the slider grows one tree. What isn't joined to it stays at the end.
pub fn taken_order(m: &Model, ids: &[u64]) -> Vec<u64> {
    let want: HashSet<u64> = ids.iter().copied().collect();
    let (mut seen, mut out) = (HashSet::from([m.start]), vec![m.start]);
    let mut i = 0;
    while i < out.len() { for n in m.next_by_number(out[i]) { if want.contains(&n) && seen.insert(n) { out.push(n) } } i += 1 }
    out.remove(0);
    out.extend(ids.iter().filter(|id| !seen.contains(id)));
    out
}
/// A notable on the points slider: after which point it's taken.
#[derive(Clone, Debug, PartialEq)]
pub struct Mark { pub at: usize, pub key: bool, pub name: String }
pub fn marks(m: &Model, order: &[u64]) -> Vec<Mark> {
    order.iter().enumerate().filter_map(|(i, id)| { let n = m.node(*id).filter(|n| matches!(n.kind, Kind::Notable | Kind::Key))?; Some(Mark { at: i + 1, key: n.kind == Kind::Key, name: n.name.clone() }) }).collect()
}
#[derive(Clone, Debug, PartialEq)]
pub struct Mechanic { pub name: std::sync::Arc<str>, pub taken: usize, pub all: usize }
/// What the plan uses first, then the biggest.
pub fn mechanics(m: &Model, taken: &[u64]) -> Vec<Mechanic> {
    let taken: HashSet<&u64> = taken.iter().collect();
    let mut out: Vec<Mechanic> = m.mechanics.iter().map(|n| Mechanic { name: n.clone(), taken: 0, all: 0 }).collect();
    for (id, name) in &m.mechanic { if let Some(r) = out.iter_mut().find(|r| r.name == *name) { r.all += 1; r.taken += usize::from(taken.contains(id)) } }
    out.sort_by(|a, b| b.taken.cmp(&a.taken).then(b.all.cmp(&a.all)).then_with(|| woke_base::text::locale_cmp(&a.name, &b.name)));
    out
}

// ---- colours ----

/// Of lit mechanics, by the order they were picked.
pub const LIT: [u32; 10] = [0xe0605a, 0x5fb2e8, 0x7fd27a, 0xc58dff, 0xf0a040, 0x5fd6c4, 0xff7fb5, 0xd8d860, 0x9aa8ff, 0xff9a7a];
pub fn lit(all: &[String], name: &str) -> u32 { LIT[all.iter().position(|n| n == name).unwrap_or(0) % LIT.len()] }
/// Of those drawn over the game, in the order the strategy meets them. No red, which is to refund,
/// and no cyan, the paths between wheels.
pub const NONE: &str = "rgba(70, 215, 255, 0.95)";
const DRAWN: [&str; 10] = ["#f0a040", "#7fd27a", "#c58dff", "#e6e05a", "#9aa8ff", "#ff8fc0", "#d9b27a", "#8ff0b0", "#e0a0ff", "#b8e05a"];
pub fn inks<'a>(mechanics: impl IntoIterator<Item = &'a str>) -> Vec<(&'a str, &'static str)> {
    let mut out: Vec<(&str, &str)> = vec![];
    for m in mechanics { if !m.is_empty() && !out.iter().any(|o| o.0 == m) { out.push((m, DRAWN[out.len() % DRAWN.len()])) } }
    out
}
