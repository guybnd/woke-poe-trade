//! Which mods of an identified item count (id-mods.ts).

use crate::doc::Cond;
use crate::weight_settings::{Mult, Wk};
use crate::{Str, js, l};
use serde::Deserialize;

/// (mod name, its text's place, its tier).
#[derive(Debug, Deserialize)]
pub struct AffixTable {
    texts: Vec<String>,
    #[serde(with = "crate::pairs")]
    classes: Vec<(Str, Vec<(Str, usize, i64)>)>,
}

const TOP_N: usize = 5;

/// The place of the first wanted word a mod's text has.
fn seed_index(text: &str, seed: &[&str]) -> Option<usize> {
    let line = text.split('\n').next().unwrap_or("").to_lowercase();
    let minion = line.starts_with("minion ") || line.starts_with("minions ");
    seed.iter().position(|s| {
        let t = s.trim().to_lowercase();
        !t.is_empty() && line.contains(&t) && (!minion || t.contains("minion"))
    })
}
fn mod_key(text: &str, tier: i64, seed: &[&str]) -> Option<Wk> {
    let i = seed_index(text, seed)?;
    if tier < 1 {
        return None;
    }
    match tier + (i >= TOP_N) as i64 {
        1 => Some(Wk::Ig1),
        2 => Some(Wk::Ig2),
        3 => Some(Wk::Ig3),
        _ => None,
    }
}

pub struct Level {
    pub pts: f64,
    pub names: Vec<Str>,
}
/// Gear classes whose mods read alike, their mods by points, best first.
pub struct IdGroup {
    pub classes: Vec<Str>,
    pub levels: Vec<Level>,
}

/// A map that keeps the order names were first set in.
#[derive(Clone, Default)]
struct Points {
    list: Vec<(Str, f64)>,
    at: std::collections::HashMap<Str, usize>,
}
impl Points {
    fn get(&self, n: &str) -> Option<f64> {
        self.at.get(n).map(|i| self.list[*i].1)
    }
    fn set(&mut self, n: Str, p: f64) {
        match self.at.get(&n) {
            Some(i) => self.list[*i].1 = p,
            None => {
                self.at.insert(n.clone(), self.list.len());
                self.list.push((n, p));
            }
        }
    }
}

/// `seed`: the wanted mods, best first.
pub fn groups<S: AsRef<str>>(table: &AffixTable, seed: &[S], mult: &Mult) -> Vec<IdGroup> {
    let mut merged: Vec<(Vec<Str>, Points)> = Vec::new();
    for (cls, rows) in &table.classes {
        let text = |i: usize| table.texts.get(i).map_or("", |t| t);
        let mut seen: Vec<usize> = rows.iter().map(|r| r.1).collect();
        seen.sort();
        seen.dedup();
        let own: Vec<&str> = seed.iter().map(AsRef::as_ref).filter(|s| seen.iter().any(|t| seed_index(text(*t), &[s]).is_some())).collect();
        let mut m = Points::default();
        for (name, ti, tier) in rows {
            let p = mod_key(text(*ti), *tier, &own).map_or(0.0, |k| if mult[k] > 0.0 { 10.0 * js::log2(mult[k]) } else { 0.0 });
            let p = m.get(name).map_or(p, |was| was.min(p));
            m.set(name.clone(), p);
        }
        match merged.iter_mut().find(|g| m.list.iter().all(|(n, p)| g.1.get(n).is_none_or(|q| q == *p))) {
            None => merged.push((vec![cls.clone()], m)),
            Some(g) => {
                g.0.push(cls.clone());
                m.list.into_iter().for_each(|(n, p)| g.1.set(n, p));
            }
        }
    }
    merged
        .into_iter()
        .map(|(mut classes, m)| {
            let all = &m.list;
            // A name inside a worse mod's name would count that one too.
            let safe: Vec<&(Str, f64)> = all.iter().filter(|(n, p)| *p > 0.0 && !all.iter().any(|(o, q)| o != n && q < p && o.contains(n.as_str()))).collect();
            let mut pts: Vec<f64> = safe.iter().map(|x| x.1).collect();
            pts.sort_by(|a, b| b.total_cmp(a));
            pts.dedup();
            classes.sort();
            let levels = pts
                .into_iter()
                .map(|p| {
                    let mut names: Vec<Str> = safe.iter().filter(|x| x.1 == p).map(|x| x.0.clone()).collect();
                    names.sort();
                    Level { pts: p, names }
                })
                .collect();
            IdGroup { classes, levels }
        })
        .filter(|g| !g.levels.is_empty())
        .collect()
}

/// A copied item's mod: its text and tier (0: not in the mod data), and the
/// row it counts on.
#[derive(Debug, Clone, PartialEq)]
pub struct Counted {
    pub name: Str,
    pub text: String,
    pub tier: i64,
    pub key: Option<Wk>,
}
/// An identified item's mods by name.
pub fn counted<S: AsRef<str>>(table: &AffixTable, class: &str, names: &[Str], seed: &[S]) -> Vec<Counted> {
    let none = Vec::new();
    let rows = table.classes.iter().find(|c| c.0 == class).map_or(&none, |c| &c.1);
    let text = |i: usize| table.texts.get(i).map_or("", |t| t);
    let own: Vec<&str> = seed.iter().map(AsRef::as_ref).filter(|s| rows.iter().any(|r| seed_index(text(r.1), &[s]).is_some())).collect();
    names
        .iter()
        // A name twice: the last, as a map keeps it.
        .map(|name| match rows.iter().rfind(|r| r.0 == *name) {
            Some(r) => Counted { name: name.clone(), text: text(r.1).to_string(), tier: r.2, key: mod_key(text(r.1), r.2, &own) },
            None => Counted { name: name.clone(), text: String::new(), tier: 0, key: None },
        })
        .collect()
}

/// How many mods of each level at least reach `need` points, with none to spare.
pub fn minimal_counts(levels: &[f64], need: f64, max: usize) -> Vec<Vec<usize>> {
    let k = levels.len();
    if need <= 1e-9 {
        return vec![vec![0; k]];
    }
    fn walk(j: usize, lo: usize, max: usize, cur: &mut Vec<usize>, k: usize, all: &mut Vec<Vec<usize>>) {
        if j == k {
            all.push(cur.clone());
            return;
        }
        for x in lo..=max {
            cur.push(x);
            walk(j + 1, x, max, cur, k, all);
            cur.pop();
        }
    }
    let mut all = Vec::new();
    walk(0, 0, max, &mut Vec::new(), k, &mut all);
    all.retain(|n| n.iter().enumerate().fold(0.0, |s, (j, x)| s + *x as f64 * (levels[j] - levels.get(j + 1).unwrap_or(&0.0))) >= need - 1e-6);
    all.iter().filter(|n| !all.iter().any(|o| o != *n && o.iter().zip(*n).all(|(x, y)| x <= y))).cloned().collect()
}

pub fn count_conds(levels: &[Level], counts: &[usize]) -> Vec<Cond> {
    let mut out = Vec::new();
    let mut names: Vec<Str> = Vec::new();
    for (j, n) in counts.iter().enumerate() {
        names.extend(levels[j].names.iter().cloned());
        if *n > 0 && (j == 0 || *n > counts[j - 1]) {
            out.push(Cond { count: Some(*n as i64), ..Cond::new(l!("HasExplicitMod"), l!(">="), &names) });
        }
    }
    out
}
