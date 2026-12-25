//! The picked strategy as a plan for the game's own atlas tree (crates/on-tree, AtlasOverlay.vue):
//! what is still to take, in its mechanics' colours.
use crate::feature::{Atlas, Do, Shown};
use crate::plan::{NONE, inks};
use crate::tree::decode;
use std::time::{Duration, Instant};
use woke_feature::Handle;
use woke_on_tree::feature::{No, Source};
use woke_on_tree::plan::{Inks, Plan, Stage};

/// Its data is there from the start on; only a download can take longer.
const WAIT: Duration = Duration::from_secs(8);

pub fn plan(s: &Shown) -> Result<Plan, No> {
    let pick = || No::Picked("Pick a strategy with an atlas tree in Atlas strategies first.".into());
    let one = s.library.picked().filter(|_| !s.poe2).ok_or_else(pick)?;
    let url = s.library.tree_of(one).trim();
    if url.is_empty() { return Err(pick()) }
    let m = s.tree.as_ref().ok_or_else(|| No::Broken(s.no_tree.clone().unwrap_or_else(|| "The atlas tree data is still loading. Press again in a moment.".into())))?;
    let ids: Vec<u64> = decode(url).map_err(No::Broken)?.nodes.into_iter().filter(|id| *id != m.start && m.node(*id).is_some()).collect();
    if ids.is_empty() { return Err(No::Broken("The selected strategy has no atlas passives.".into())) }
    let of = |id: &u64| m.mechanic.get(id).map_or("", |n| &**n);
    let colours = inks(ids.iter().map(of));
    let ink = |name: &str| colours.iter().find(|c| c.0 == name).map(|c| c.1.to_string());
    Ok(Plan {
        name: format!("{} {url}", one.id), tree: m.on_screen().clone(), refunds: true, start: Some(m.start),
        // Lines to a passive off the plan are never drawn, but take the ink of either end.
        inks: Some(Inks { of: m.mechanic.iter().filter_map(|(id, n)| Some((*id, ink(n)?))).collect(), none: NONE.into() }),
        stages: vec![Stage { title: one.shown().into(), under: colours.iter().map(|c| (c.0.to_string(), c.1.to_string())).collect(), ids, ..Stage::default() }],
    })
}
pub fn source(h: Handle<Atlas>) -> Source {
    std::sync::Arc::new(move || {
        let until = Instant::now() + WAIT;
        h.act(Do::Need { again: false });
        loop {
            let s = h.state().ok_or_else(|| No::Picked("Pick a strategy with an atlas tree in Atlas strategies first.".into()))?;
            let waits = s.tree.is_none() && s.no_tree.is_none() && Instant::now() < until;
            match plan(&s) { Err(No::Broken(_)) if waits => std::thread::sleep(Duration::from_millis(15)), found => return found }
        }
    })
}
