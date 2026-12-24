//! What Gear does with one item: its score, part by part, against the line, and
//! the step each rank of its base would get (item-score.ts, weight-rank.ts).
use crate::altf::Rule;
use woke_loot::flask_weights as fw;
use woke_loot::id_mods::Counted;
use woke_loot::matcher::Facts;
use woke_loot::weight_settings::{self as ws, FlaskSet, FlaskSettings, RANKS, Weights, Wk, Wk::*, pts, with_line};
use woke_loot::weights::score::{Item, Scorer, copied, first_level, fit_points, id_rare, label, points_text, terms};
use woke_loot::weights::{BaseRow, base_rows, gear_classes, step_of};
use woke_loot::{Ctx, Str};

pub const SHORT: [&str; 5] = ["Hidden", "Small", "Normal", "Big", "Beam"];
pub const FLASK_RANKS: [Wk; 4] = [R1, R2, R3, Rj];

/// Rows named by a bare number take their group's name along ("Item level 86").
fn part_label(cx: &Ctx, k: Wk) -> String {
    let name = label(cx, k);
    if name.starts_with(|c: char| c.is_ascii_digit()) {
        let group = match k { I68 | I75 | I83 | I86 => "Item level", Q21 | Q22 | Q23 | Q24 | Q25 | Q26 | Q27 | Q28 | Q29 | Q30 => "Quality", _ => "Links" };
        return format!("{group} {name}");
    }
    if name.starts_with("Tier ") { format!("Drop {}", name.to_lowercase()) } else { name.into() }
}
fn rank_part(k: Wk) -> String { let l = k.label(); if l.to_lowercase().contains("rank") { format!("{l} base") } else { l.into() } }

/// The item on its base, when the weights know both. An identified rare
/// scores by its mods on top of its base: only with `id`.
pub fn weight_row(cx: &Ctx, w: &Weights, f: &Facts, id: bool) -> Option<(BaseRow, Item)> {
    if !w.on || f.item_level.unwrap_or(0.) < first_level(cx) as f64 { return None }
    if f.rarity.as_deref() == Some("Rare") && (f.identified == Some(true)) != id { return None }
    copied(cx, f, &base_rows(cx, w))
}

#[derive(Debug, Clone, PartialEq)]
pub struct RankStep { pub rank: Wk, pub label: &'static str, pub step: u8 }
#[derive(Debug, Clone)]
pub struct Score {
    pub flask: bool,
    /// The base the rank is for, and its rank (None: a magic item scored by its mods).
    pub base: Option<Str>,
    pub rank: Option<Wk>,
    /// Its row in the weights, and our rank for a flask: what a rank of yours is kept against.
    pub ours: Wk,
    pub ranks: Vec<RankStep>,
    pub pts: f64,
    pub line: f64,
    /// Where the score lands, and what it's made of, adding up to `pts`.
    pub step: u8,
    pub parts: Vec<(String, f64)>,
    /// A mark that always shows it, though its score is under the line.
    pub pinned: Option<&'static str>,
}
fn whole(parts: Vec<(String, f64)>, total: f64) -> Vec<(String, f64)> {
    let fit = fit_points(&parts.iter().map(|p| p.1).collect::<Vec<_>>(), total);
    parts.into_iter().zip(fit).map(|(p, n)| (p.0, n)).collect()
}
/// Your extra score for the base, and for its class.
fn extra(row: &BaseRow) -> impl Iterator<Item = (String, f64)> {
    [("Extra score", row.extra - row.extra_class), ("Extra score, its class", row.extra_class)].into_iter().filter(|p| p.1 != 0.).map(|p| (p.0.into(), p.1))
}

/// `mods`: an identified item's, None while their table isn't in.
pub fn score(cx: &Ctx, w: &Weights, level: usize, f: &Facts, rule: &Rule, mods: &[Counted]) -> Option<Score> {
    let s = Scorer::new(*cx, &with_line(cx, w, level));
    let line = pts(s.need);
    let ident = f.identified == Some(true) && w.on && !cx.poe2() && f.item_level.unwrap_or(0.) >= 68. && f.item_class.as_ref().is_some_and(|c| gear_classes(cx).contains(c));
    let rare = f.rarity.as_deref() == Some("Rare");
    // Magic decided by its mods (it may go on to its base's rule instead).
    if ident && (rare || f.rarity.as_deref() == Some("Magic") && rule.note.contains(": identified magic")) {
        let bonus = if rare { Idr } else { Idm };
        let worth = mods.iter().filter_map(|m| m.key).fold(1., |x, k| x * s.mult[k]);
        let got = if rare { weight_row(cx, w, f, true) } else { None };
        // Its base rank, plus its mods or its mark, whichever is more.
        let by = got.as_ref().map(|(_, it)| id_rare(&s, it, worth));
        let weight = by.as_ref().map_or(s.mult[bonus] * worth, |b| b.weight);
        let mut parts = vec![];
        if let Some((row, it)) = &got { parts.push((rank_part(it.rank), pts(s.mult[it.rank]))); parts.extend(extra(row)); }
        parts.push((bonus.label().into(), pts(s.mult[bonus])));
        match by.as_ref().filter(|b| b.by_mark).and_then(|b| b.mark) {
            Some(k) => parts.push((part_label(cx, k), pts(s.mult[k]))),
            None => parts.extend(mods.iter().filter_map(|m| Some((m.name.to_string(), pts(s.mult[m.key?]))))),
        }
        let ranks = got.as_ref().map_or_else(Vec::new, |(_, it)| RANKS.iter().map(|k| RankStep { rank: *k, label: k.label(), step: s.step_of(id_rare(&s, &Item { rank: *k, ..it.clone() }, worth).weight) }).collect());
        return Some(Score {
            flask: false, rank: got.as_ref().map(|g| g.1.rank), ours: got.as_ref().map_or(R0, |g| g.0.was.unwrap_or(g.0.rank)), base: got.map(|g| g.0.name), ranks, pts: pts(weight), line, step: s.step_of(weight),
            parts: whole(parts, pts(weight)), pinned: None,
        });
    }
    if let Some((row, it)) = weight_row(cx, w, f, false) {
        let counted = s.counted(&it);
        let (weight, step) = (s.weight(&it), s.step(&it));
        let mut parts = vec![(rank_part(it.rank), pts(s.mult[it.rank]))];
        parts.extend(extra(&row));
        parts.extend(terms(cx, &it).into_iter().filter(|k| !RANKS.contains(k) && counted.contains(k)).map(|k| (part_label(cx, k), pts(s.mult[k]))));
        let ranks = RANKS.iter().map(|k| RankStep { rank: *k, label: k.label(), step: s.step(&Item { rank: *k, ..it.clone() }) }).collect();
        return Some(Score {
            flask: false, rank: Some(it.rank), ours: row.was.unwrap_or(row.rank), base: Some(row.name), ranks, pts: pts(weight), line, step, parts: whole(parts, pts(weight)),
            pinned: (step == 1 && weight < s.need).then(|| s.pin(&it)).flatten().map(|k| label(cx, k)),
        });
    }
    // A utility flask, a tincture or a charm: rank, quality and item level.
    if !rule.tier.starts_with("flask") { return None }
    let base = f.base_type.clone().unwrap_or_else(|| f.name.clone());
    let own = w.flasks.get(set_of(cx, &base));
    let (q, il) = (f.quality.unwrap_or(0.) as i64, f.item_level.unwrap_or(0.) as i64);
    let need = ws::line_at(own.need, level);
    let loud: Vec<f64> = own.loud.iter().map(|x| x * need).collect();
    let mut with = w.clone();
    with.ranks.retain(|r| r.0 != base);
    let ours = fw::rank(&with, &base);
    let mut at = |k: Wk| { with.ranks.retain(|r| r.0 != base); with.ranks.push((base.clone(), k)); fw::weight(cx, &with, own, &base, q, il) };
    let ranks = FLASK_RANKS.iter().map(|k| RankStep { rank: *k, label: k.label(), step: step_of(at(*k), need, &loud) }).collect();
    let rank = fw::rank(w, &base);
    let weight = at(rank);
    let by_ilvl = if il >= fw::top_ilvl(cx) && !own.off.iter().any(|o| o == "i85") { own.i85 } else { 1. };
    let parts = vec![
        (rank.label().into(), pts(flask_rank(own, rank))), (format!("quality {q}%"), pts(quality_mult(own, q))),
        (format!("item level {}", f.item_level.map_or("?".into(), |n| n.to_string())), pts(by_ilvl)),
    ];
    Some(Score { flask: true, base: Some(base), rank: Some(rank), ours, ranks, pts: pts(weight), line: pts(need), step: step_of(weight, need, &loud), parts: whole(parts, pts(weight)), pinned: None })
}
pub fn set_of(cx: &Ctx, base: &str) -> FlaskSet {
    let (a, b) = if cx.poe2() { (FlaskSet::Charms, FlaskSet::LifeMana) } else { (FlaskSet::Tinctures, FlaskSet::Flasks) };
    if fw::set(a).bases.iter().any(|x| x == base) { a } else { b }
}
fn quality_mult(f: &FlaskSettings, q: i64) -> f64 {
    let q = q.min(30);
    if q < 20 || f.off.iter().any(|o| *o == format!("q{q}")) { return 1. }
    f.q.get(q as usize - 20).copied().unwrap_or(1.)
}
fn flask_rank(f: &FlaskSettings, r: Wk) -> f64 {
    if f.off.iter().any(|o| o == r.as_str()) { return 1. }
    match r { R1 => f.rank.r1, R2 => f.rank.r2, R3 => f.rank.r3, _ => f.rank.rj }
}

impl Score {
    /// "+12 points, shows from +5: Top base +6, Drop tier 3 +6".
    pub fn words(&self) -> String {
        let parts: Vec<String> = self.parts.iter().map(|p| format!("{} {}", p.0, points_text(p.1))).collect();
        format!("{} points, shows from {}{}", points_text(self.pts), points_text(self.line), if parts.is_empty() { String::new() } else { format!(": {}", parts.join(", ")) })
    }
    /// The rank that brings this item to a step: the nearest to the one it has.
    pub fn rank_for(&self, step: u8) -> Option<&RankStep> {
        let at = self.ranks.iter().position(|r| Some(r.rank) == self.rank).unwrap_or(0);
        self.ranks.iter().enumerate().filter(|(_, r)| r.step == step).min_by_key(|(i, _)| i.abs_diff(at)).map(|x| x.1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn at(rank: Wk, ranks: &[(Wk, u8)]) -> Score {
        let ranks = ranks.iter().map(|r| RankStep { rank: r.0, label: r.0.label(), step: r.1 }).collect();
        Score { flask: false, base: None, rank: Some(rank), ours: rank, ranks, pts: 12., line: 5., step: 1, parts: vec![("Rank 1 base".into(), 6.), ("Drop tier 3".into(), 6.)], pinned: None }
    }
    #[test]
    fn the_nearest_rank_for_a_step() {
        let s = at(R2, &[(X1, 3), (R1, 2), (R2, 1), (R3, 1), (Rj, 0)]);
        assert_eq!(s.rank_for(1).unwrap().rank, R2);
        assert_eq!(s.rank_for(3).unwrap().rank, X1);
        assert!(s.rank_for(4).is_none());
    }
    #[test]
    fn its_score_in_words() { assert_eq!(at(R1, &[]).words(), "+12 points, shows from +5: Rank 1 base +6, Drop tier 3 +6") }
}
