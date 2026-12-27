//! White bases worth an Orb of Chance (chancing.ts).

use crate::doc::{Block, Visibility};
use crate::economy::{Lookup, UNIQUES, drop_weight};
use crate::own_rules::added;
use crate::presets::Chancing;
use crate::{Str, act, cond, js, l};
use serde::Serialize;

pub const TYPE: Str = l!("woke->chancing");

#[derive(Debug, Clone, Serialize)]
pub struct ChanceUnique {
    pub name: Str,
    pub chaos: f64,
    pub share: f64,
}
#[derive(Debug, Clone, Serialize)]
pub struct ChanceBase {
    pub base: Str,
    /// What a chanced unique on it is worth on average.
    pub avg: f64,
    pub uniques: Vec<ChanceUnique>,
}

fn one(lookup: &dyn Lookup, base: &Str) -> Option<ChanceBase> {
    let p = lookup.get(&UNIQUES, base)?;
    if p.no_world {
        return None;
    }
    let all = p.pool?;
    let pool: Vec<_> = all.uniques.iter().filter(|u| !u.no_drop && !u.boss && !u.out && u.chaos > 0.0).collect();
    if pool.is_empty() {
        return None;
    }
    let total = pool.iter().fold(0.0, |n, u| n + drop_weight(u.tier));
    let avg = pool.iter().fold(0.0, |n, u| n + drop_weight(u.tier) * u.chaos) / total;
    let mut uniques: Vec<ChanceUnique> = pool.iter().map(|u| ChanceUnique { name: u.name.clone(), chaos: u.chaos, share: drop_weight(u.tier) / total }).collect();
    uniques.sort_by(|a, b| b.chaos.total_cmp(&a.chaos));
    Some(ChanceBase { base: base.clone(), avg, uniques })
}
/// The dearest first.
pub fn bases(lookup: &dyn Lookup, bases: impl IntoIterator<Item = Str>) -> Vec<ChanceBase> {
    let runic = |b: &Str| b.starts_with("Runemastered ") || b.starts_with("Runeforged ");
    let mut out: Vec<ChanceBase> = js::unique(bases).iter().filter(|b| !runic(b)).filter_map(|b| one(lookup, b)).collect();
    out.sort_by(|a, b| b.avg.total_cmp(&a.avg).then_with(|| js::locale_cmp(&a.base, &b.base)));
    out
}
/// What picks a base, in chaos: its average at `avg`, or one unique at `one`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lines {
    pub avg: f64,
    pub one: f64,
}
impl Lines {
    pub fn of(c: &Chancing, divine: f64) -> Lines { Lines { avg: c.div * divine, one: c.chase * divine } }
    /// One unique on it is worth the second line by itself: the dearest stands first.
    pub fn dear(&self, b: &ChanceBase) -> bool { b.uniques.first().is_some_and(|u| u.chaos >= self.one) }
    pub fn picks(&self, b: &ChanceBase) -> bool { b.avg >= self.avg || self.dear(b) }
    /// As you ticked them: one the lines pick unless it's switched off, any other only when added.
    pub fn shows(&self, b: &ChanceBase, pick: &Chancing) -> bool { if self.picks(b) { !pick.off.contains(&b.base) } else { pick.extra.contains(&b.base) } }
}
/// The rules for the bases shown: those with a dear unique apart, with a gold border and a yellow icon and beam.
pub fn blocks(list: &[ChanceBase], lines: Lines, pick: &Chancing) -> Vec<Block> {
    let of = |dear: bool| list.iter().filter(move |b| lines.shows(b, pick) && lines.dear(b) == dear).map(|b| b.base.clone()).collect::<Vec<Str>>();
    let chase = block(l!("chase"), &format!("bases worth chancing: a unique on them is worth {} div or more", js::num(pick.chase)), of(true), ["255", "200", "40", "255"], "Yellow");
    let bases = block(l!("bases"), &format!("bases worth chancing: uniques on them average {} div or more", js::num(pick.div)), of(false), ["0", "200", "80", "255"], "Green");
    chase.into_iter().chain(bases).collect()
}
fn block(tier: Str, note: &str, mut names: Vec<Str>, edge: [&'static str; 4], mark: &'static str) -> Option<Block> {
    if names.is_empty() {
        return None;
    }
    js::sort_locale(&mut names);
    let conds = vec![cond!("Mirrored", "", "False"), cond!("Corrupted", "", "False"), cond!("Rarity", "", "Normal"), cond!("BaseType", "==", ..names)];
    let mut b = added(TYPE, tier, note, conds, Visibility::Show, l!("Chancing"));
    b.actions = vec![
        act!("SetFontSize", "40"),
        act!("SetTextColor", "255", "255", "255", "255"),
        act!("SetBorderColor", edge[0], edge[1], edge[2], edge[3]),
        act!("SetBackgroundColor", "0", "60", "25", "230"),
        act!("CustomAlertSoundOptional", "7chancing.mp3", "300"),
        act!("PlayEffect", mark, "Temp"),
        act!("MinimapIcon", "2", mark, "Moon"),
    ];
    Some(b)
}
