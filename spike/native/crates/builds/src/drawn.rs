//! The build in use as a plan for the game's own passive tree (crates/on-tree).
//! PoE 1's only: PoE 2's tree isn't read off the screen.
use crate::feature::{Builds, Shown};
use crate::passives::{Kind, Node, Passives, place_ascendancies};
use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use woke_feature::Handle;
use woke_on_tree::feature::{No, Source};
use woke_on_tree::plan::{Dot, Kind as Drawn, Plan, Stage, Tree as Whole};

fn dot(n: &Node) -> Dot {
    let kind = match n.kind { Kind::Small => Drawn::Small, Kind::Notable => Drawn::Notable, Kind::Key => Drawn::Key, Kind::Jewel => Drawn::Jewel, Kind::Mastery => Drawn::Mastery, Kind::Asc => Drawn::Asc, Kind::AscStart => Drawn::AscStart, Kind::Start => Drawn::Start, Kind::Wormhole => Drawn::Wormhole };
    Dot { id: n.id, x: n.x, y: n.y, kind, named: !n.name.is_empty(), out: n.out.clone(), group: n.group, radius: n.radius, angle: n.angle }
}
pub fn whole(p: &Passives) -> Whole { Whole { dots: p.nodes.values().map(|n| (n.id, dot(n))).collect(), groups: p.art.groups.iter().map(|g| (g.0, g.1)).collect() } }

/// The ascendancy most of its points are in: a bloodline's one or two don't win over the class's own.
fn main_asc<'a>(p: &'a Passives, ids: &[u64]) -> Option<&'a str> {
    let mut count: Vec<(&str, usize)> = vec![];
    for a in ids.iter().filter_map(|id| p.nodes.get(id)).filter(|n| n.kind == Kind::Asc).filter_map(|n| n.asc.as_deref()) {
        match count.iter_mut().find(|c| c.0 == a) { Some(c) => c.1 += 1, None => count.push((a, 1)) }
    }
    count.into_iter().rev().max_by_key(|c| c.1).map(|c| c.0)
}
/// `alone`: the build has no other tree.
pub fn stage(p: &Passives, title: &str, ids: Vec<u64>, alone: bool) -> Stage {
    // Only the class's own has a place in the game's tree.
    let placed = place_ascendancies(&p.nodes, &ids.iter().copied().collect::<HashSet<_>>(), &p.art, true);
    let asc = placed.nodes.first().and_then(|n| n.asc.clone());
    let main = asc.as_deref().or_else(|| main_asc(p, &ids));
    let names: Vec<&str> = ids.iter().filter_map(|id| p.nodes.get(id)).filter(|n| n.kind == Kind::Asc && !n.name.is_empty() && n.asc.as_deref() == main).map(|n| &*n.name).collect();
    Stage {
        title: if alone { String::new() } else { title.into() },
        placed: placed.nodes.iter().filter(|n| n.asc == asc).map(|n| dot(n)).collect(),
        groups: placed.groups.iter().map(|g| (g.0, g.1)).collect(),
        under: if names.is_empty() { vec![] } else { vec![(format!("Ascendancy: {}", names.join(" · ")), "rgb(255, 220, 90)".into())] },
        ids,
    }
}

/// `tree`: the whole one, made once for the same data.
pub fn plan(s: &Shown, tree: impl FnOnce(&Arc<Passives>) -> Arc<Whole>) -> Result<Plan, No> {
    let none = |t: &str| Err(No::Picked(t.into()));
    let Some(o) = s.in_use.as_ref().filter(|_| !s.poe2) else { return none("Pick an active build in PoB builds first.") };
    let trees = o.ahead();
    if trees.first().is_none_or(|t| t.ids().next().is_none()) { return none("The active build has no passive tree.") }
    let Some(p) = &s.passives else { return Err(No::Broken(s.no_passives.clone().unwrap_or_else(|| "The passive tree is still loading. Press again in a moment.".into()))) };
    let (refunds, alone) = (s.tool["treeRefunds"] != false, o.trees().len() < 2);
    Ok(Plan { name: format!("{}\n{}\n{refunds}", o.rel, trees[0].title), tree: tree(p), stages: trees.into_iter().map(|t| stage(p, &t.title, t.ids().collect(), alone)).collect(), refunds, start: None, inks: None })
}
pub fn source(h: Handle<Builds>) -> Source {
    let kept: Mutex<Option<(Arc<Passives>, Arc<Whole>)>> = Mutex::new(None);
    Arc::new(move || plan(&*h.state().ok_or_else(|| No::Picked("Pick an active build in PoB builds first.".into()))?, |p| {
        let mut kept = woke_base::lock(&kept);
        if let Some((of, t)) = &*kept && Arc::ptr_eq(of, p) { return t.clone() }
        let t = Arc::new(whole(p));
        *kept = Some((p.clone(), t.clone()));
        t
    }))
}
