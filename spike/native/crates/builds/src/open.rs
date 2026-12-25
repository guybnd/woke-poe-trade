//! One build as the windows show it: what is read from its file, which of its sets
//! are in use, and what its next stage changes. Worked out away from the windows' thread.
use crate::character::YOURS;
use crate::passives::{Diff, Owner, Passives, diff, point_ids};
use std::sync::Arc;
use woke_pob::gems::{Cut, Gems2, Quest, by_quest, by_uncut};
use woke_pob::in_use::{Live, Loadout, Progress, Reader, real};
use woke_pob::item::Item;
use woke_pob::model::{gear_change, gem_change, wanted};
use woke_pob::parse::{Details, Tree};

/// What else is known, besides the file.
#[derive(Default)]
pub struct With { pub poe2: bool, pub now: Progress, pub live: Option<Live>, /** From the campaign, else the build's. */ pub class: String, pub passives: Option<Arc<Passives>>, pub gems2: Option<Arc<Gems2>> }

/// What a later stage changes.
#[derive(Clone, Debug, Default)]
pub struct Next {
    /// Its title. The names in `Diff` are there once the tree's data is read.
    pub tree: Option<(String, Option<Diff>)>,
    /// Its title, what comes, what goes.
    pub gems: Option<(String, Vec<String>, Vec<String>)>,
    /// By slot; None: it's empty then.
    pub gear: Option<(String, Vec<(String, Option<Arc<Item>>)>)>,
}
impl Next {
    /// Of its first part.
    pub fn title(&self) -> Option<&str> { self.tree.as_ref().map(|t| &*t.0).or(self.gems.as_ref().map(|g| &*g.0)).or(self.gear.as_ref().map(|g| &*g.0)) }
}
/// The gems to tick off, where the campaign or an uncut gem gives them.
#[derive(Clone, Debug)]
pub enum GemList { Quests(Vec<Quest>), Cuts(Vec<Cut>) }
impl GemList {
    pub fn is_empty(&self) -> bool { match self { GemList::Quests(q) => q.is_empty(), GemList::Cuts(c) => c.is_empty() } }
    pub fn names(&self) -> Vec<&str> { match self { GemList::Quests(q) => q.iter().flat_map(|q| &q.gems).map(|g| &*g.name).collect(), GemList::Cuts(c) => c.iter().flat_map(|c| &c.gems).map(|g| &*g.0).collect() } }
}

pub struct Open {
    pub rel: String,
    pub d: Arc<Details>,
    poe2: bool,
    now: Progress,
    live: Option<Live>,
    pub class: String,
    pub next: Next,
    pub gems: GemList,
    /// PoE 2: made on an older tree than the game's.
    pub old_tree: Option<String>,
}
impl Open {
    pub fn new(rel: &str, d: Arc<Details>, w: &With) -> Open {
        let class = [&w.class, &d.summary.ascend_class_name, &d.summary.class_name].into_iter().find(|c| !c.is_empty()).cloned().unwrap_or_default();
        let mut o = Open { rel: rel.into(), d, poe2: w.poe2, now: w.now.clone(), live: w.live.clone(), class, next: Next::default(), gems: GemList::Quests(vec![]), old_tree: None };
        (o.next, o.gems, o.old_tree) = { let l = o.loadout(); (o.next(&l, w.passives.as_deref()), o.gem_list(&l, w), o.old(&l, w)) };
        o
    }
    fn reader(&self) -> Reader<'_> { Reader { poe2: self.poe2, now: &self.now, live: self.live.as_ref() } }
    /// The sets in use, the same for every window.
    pub fn loadout(&self) -> Loadout<'_> { self.reader().loadout(&self.d) }
    /// The tree in use, then those after it, one once the last is all taken. With sets picked by hand, only that one.
    pub fn ahead(&self) -> Vec<&Tree> {
        let mut all: Vec<&Tree> = self.loadout().tree.into_iter().collect();
        while self.now.skill_set.is_none() && let Some(t) = all.last().and_then(|t| self.reader().after(&self.d.trees, t, &all)) { all.push(t) }
        all
    }
    pub fn trees(&self) -> Vec<&Tree> { real(&self.d.trees) }
    /// Whose passives they are: PoE 2's read by class.
    pub fn owner(&self, t: Option<&Tree>) -> Owner { Owner { class: Some(self.d.summary.class_name.clone()), ascendancy: t.and_then(|t| t.ascendancy.clone()) } }
    fn next(&self, l: &Loadout, p: Option<&Passives>) -> Next {
        let r = self.reader();
        let tree = l.tree.and_then(|now| {
            let to = r.after(&self.d.trees, now, &[])?;
            Some((to.title.clone(), p.map(|p| diff(Some(&p.nodes), &point_ids(now), &point_ids(to), &self.owner(Some(to))))))
        });
        let gems = l.skills.as_ref().and_then(|s| {
            let to = r.next(&self.d.skill_sets, s.item)?;
            let (add, drop) = gem_change(s.item, to);
            (!add.is_empty() || !drop.is_empty()).then(|| (to.title.clone(), add, drop))
        });
        let gear = l.gear.as_ref().and_then(|g| {
            let to = r.next(&self.d.item_sets, g.item)?;
            let all: Vec<_> = gear_change(g.item, to).into_iter().map(|(slot, i)| (slot.to_string(), i.cloned())).collect();
            (!all.is_empty()).then(|| (to.title.clone(), all))
        });
        Next { tree, gems, gear }
    }
    fn gem_list(&self, l: &Loadout, w: &With) -> GemList {
        let all = wanted(&self.d, l);
        if self.poe2 { GemList::Cuts(w.gems2.as_ref().map_or(vec![], |g| by_uncut(&all, g))) } else { GemList::Quests(by_quest(&all, &self.class)) }
    }
    fn old(&self, l: &Loadout, w: &With) -> Option<String> { w.passives.as_ref()?.old_note(l.tree.or(self.trees().first().copied())?) }
    /// The tree called that; your own is none of the build's.
    pub fn tree(&self, title: &str) -> Option<&Tree> { if title == YOURS { None } else { self.trees().into_iter().find(|t| t.title == title) } }
}
