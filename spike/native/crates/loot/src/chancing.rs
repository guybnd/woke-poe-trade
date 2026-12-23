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
pub fn shown<'a>(list: &'a [ChanceBase], line: f64, pick: &Chancing) -> impl Iterator<Item = &'a ChanceBase> {
    list.iter().filter(move |c| if c.avg >= line { !pick.off.contains(&c.base) } else { pick.extra.contains(&c.base) })
}
pub fn blocks<'a>(picks: impl Iterator<Item = &'a ChanceBase>, line: &str) -> Vec<Block> {
    let mut names: Vec<Str> = picks.map(|c| c.base.clone()).collect();
    if names.is_empty() {
        return Vec::new();
    }
    js::sort_locale(&mut names);
    let conds = vec![cond!("Mirrored", "", "False"), cond!("Corrupted", "", "False"), cond!("Rarity", "", "Normal"), cond!("BaseType", "==", ..names)];
    let mut b = added(TYPE, l!("bases"), &format!("bases worth chancing: uniques on them average {line} or more"), conds, Visibility::Show, l!("Chancing"));
    b.actions = vec![
        act!("SetFontSize", "40"),
        act!("SetTextColor", "255", "255", "255", "255"),
        act!("SetBorderColor", "0", "200", "80", "255"),
        act!("SetBackgroundColor", "0", "60", "25", "230"),
        act!("CustomAlertSoundOptional", "7chancing.mp3", "300"),
        act!("PlayEffect", "Green", "Temp"),
        act!("MinimapIcon", "2", "Green", "Moon"),
    ];
    vec![b]
}
