//! Keeps to the names and conditions the game reads: it rejects a whole file
//! over one it doesn't know (compose.ts dropUnknownBases, poe2/filter-names.ts,
//! game-conditions.ts).

use crate::doc::{Cond, Doc};
use crate::own_rules::known_base;
use crate::{Ctx, Str, l};
use serde::Deserialize;
use std::collections::{HashMap, HashSet};

/// PoE 2's own list of filter names.
#[derive(Deserialize)]
#[serde(from = "File")]
pub struct Names {
    bases: HashSet<Str>,
    classes: HashSet<Str>,
    renamed: HashMap<Str, Str>,
}
#[derive(Deserialize)]
struct File {
    version: Option<Str>,
    #[serde(default)]
    bases: Vec<Str>,
    #[serde(default)]
    classes: Vec<Str>,
    #[serde(default)]
    renamed: HashMap<Str, Str>,
}
impl From<File> for Names {
    fn from(f: File) -> Names {
        // Too short a list is a broken one: change nothing by it.
        let good = f.version.is_some() && f.bases.len() >= 500 && f.classes.len() >= 20;
        if !good {
            return Names { bases: HashSet::new(), classes: HashSet::new(), renamed: HashMap::new() };
        }
        Names { bases: f.bases.into_iter().collect(), classes: f.classes.into_iter().collect(), renamed: f.renamed }
    }
}
fn special(v: &str) -> bool {
    let level = |s: &str| ["(Tier ", "(Level "].iter().any(|k| s.rsplit_once(k).is_some_and(|(_, n)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())));
    v == "Gold" || v.strip_suffix(')').is_some_and(level)
}
impl Names {
    fn has(&self, class: bool, op: &str, v: &str) -> bool {
        let set = if class { &self.classes } else { &self.bases };
        if special(v) {
            return true;
        }
        if op == "==" || op == "!=" {
            return set.contains(v);
        }
        let v = v.to_lowercase();
        set.iter().any(|n| n.to_lowercase().contains(&v))
    }
    /// A name a patch replaced, which the game no longer has.
    pub fn renamed_away(&self, base: &str) -> bool {
        self.renamed.contains_key(base) && !self.bases.contains(base)
    }
    /// What the game calls it now; nothing when it's gone.
    fn now(&self, class: bool, op: &str, v: &Str) -> Vec<Str> {
        if self.has(class, op, v) {
            return vec![v.clone()];
        }
        let to = match (class, self.renamed.get(v)) {
            (true, _) if v == "Shields" => vec![l!("Tower Shields"), l!("Crest Shields"), l!("Targes")],
            (false, Some(n)) => vec![n.clone()],
            _ => vec![],
        };
        to.into_iter().filter(|n| self.has(class, op, n)).collect()
    }
    /// Drops or renames what the game doesn't know. Leaves all as it is when a
    /// quarter is unknown: then the list is wrong, not the filter.
    pub fn keep(&self, doc: &mut Doc) -> usize {
        if self.bases.is_empty() {
            return 0;
        }
        let mut memo: [HashMap<(bool, Str), Vec<Str>>; 2] = Default::default();
        let (mut all, mut gone) = ([HashSet::<Str>::new(), HashSet::new()], [HashSet::<Str>::new(), HashSet::new()]);
        let mut fixes: Vec<(usize, Option<Vec<Cond>>)> = Vec::new();
        for (at, b) in doc.chunks.iter().enumerate().filter_map(|(i, c)| Some((i, c.block()?))).filter(|(_, b)| !b.disabled) {
            let (mut changed, mut off) = (false, false);
            let mut conds = Vec::new();
            for c in &b.conditions {
                let class = c.key == "Class";
                if !class && c.key != "BaseType" {
                    conds.push(c.clone());
                    continue;
                }
                let exact = c.op == "==" || c.op == "!=";
                let (all, gone, memo) = (&mut all[class as usize], &mut gone[class as usize], &mut memo[class as usize]);
                let mut kept: Vec<Str> = Vec::with_capacity(c.values.len());
                let mut seen = HashSet::with_capacity(c.values.len());
                for v in &c.values {
                    let now = memo.entry((exact, v.clone())).or_insert_with(|| self.now(class, &c.op, v));
                    all.insert(v.clone());
                    if !now.contains(v) {
                        gone.insert(v.clone());
                    }
                    kept.extend(now.iter().filter(|n| seen.insert((*n).clone())).cloned());
                }
                if kept == c.values {
                    conds.push(c.clone());
                    continue;
                }
                changed = true;
                if !kept.is_empty() {
                    conds.push(Cond { values: kept, ..c.clone() });
                } else if !c.op.starts_with('!') {
                    off = true;
                    conds.push(c.clone());
                }
            }
            if changed {
                fixes.push((at, (!off).then_some(conds)));
            }
        }
        if (0..2).any(|k| gone[k].len() as f64 > all[k].len() as f64 * 0.25) {
            return 0;
        }
        let n = fixes.len();
        for (at, conds) in fixes {
            let b = doc.chunks[at].block_mut().unwrap();
            b.dirty = true;
            match conds {
                Some(c) => b.conditions = c,
                None => b.disabled = true,
            }
        }
        n
    }
}

/// Whether a rule of its own for this base would stay in the file. `listed`:
/// the Loot sections' own names count too.
pub fn can_name(cx: &Ctx, name: &str, listed: bool) -> bool {
    let name = if cx.poe2() { name } else { crate::gem_bases::plain(cx, name).map_or(name, |n| n.as_str()) };
    listed && cx.rows.iter().any(|r| r.name == name) || known_base(cx, name)
}
/// Takes bases the data doesn't know out of our own rules. `listed`: the Loot
/// sections' own names count too.
pub fn drop_unknown(cx: &Ctx, doc: &mut Doc, listed: bool) -> usize {
    let own: HashSet<&str> = if listed { cx.rows.iter().map(|r| r.name.as_str()).collect() } else { HashSet::new() };
    let mut dropped = 0;
    for b in doc.blocks_mut().filter(|b| b.is_ours() && !b.disabled) {
        for c in b.conditions.iter_mut().filter(|c| c.key == "BaseType") {
            let had = c.values.len();
            c.values.retain(|v| own.contains(v.as_str()) || known_base(cx, v));
            if c.values.len() < had {
                dropped += had - c.values.len();
                b.dirty = true;
                b.disabled |= c.values.is_empty();
            }
        }
    }
    dropped
}

const CONDITIONS2: [&str; 28] = [
    "AlternateQuality", "AnyEnchantment", "AreaLevel", "BaseArmour", "BaseEnergyShield", "BaseEvasion", "BaseType", "Class", "Corrupted", "DropLevel",
    "FracturedItem", "GemLevel", "HasExplicitMod", "HasImplicitMod", "HasVaalUniqueMod", "Height", "Identified", "IsVaalUnique", "ItemLevel", "Mirrored",
    "Quality", "Rarity", "Sockets", "StackSize", "TwiceCorrupted", "UnidentifiedItemTier", "WaystoneTier", "Width",
];
/// Turns off PoE 2 rules with a condition that game doesn't read.
pub fn keep_conditions2(doc: &mut Doc) -> usize {
    let known = |c: &Cond| CONDITIONS2.contains(&c.key.as_str());
    let ok = |c: &Cond| known(c) && (c.key != "Sockets" || c.values.iter().all(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit())));
    let mut n = 0;
    for b in doc.blocks_mut().filter(|b| !b.disabled && !b.conditions.iter().all(ok)) {
        // "X False" on something PoE 2 doesn't have is always so.
        let moot = |c: &Cond| !known(c) && c.values.len() == 1 && c.values[0] == "False" && matches!(c.op.as_str(), "" | "=" | "==");
        if b.conditions.iter().filter(|c| !moot(c)).all(ok) {
            b.conditions.retain(|c| !moot(c));
        } else {
            b.disabled = true;
        }
        b.dirty = true;
        n += 1;
    }
    n
}
