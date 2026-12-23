//! A scored item part by part, for the Alt+F card (ScoreCard.vue, rare-try.ts,
//! weight-rank.ts): where it lands, what each part adds, and what a rank would do.
use crate::altf::Rule;
use crate::gear;
use woke_loot::flask_weights as fw;
use woke_loot::id_mods::Counted;
use woke_loot::matcher::Facts;
use woke_loot::style::Patch;
use woke_loot::weight_settings::{self as ws, BaseMode, Channel, FlaskSet, FlaskSettings, Look, Mult, NEED_MAX, NEED_MIN, RANKS, Weights, Wk, Wk::*, from_pts, pts, with_line};
use woke_loot::weights::score::{Corrupt, IdParts, Item, Scorer, copied, first_level, fit_points, id_rare, is_mark, label, look_key, points_text, row_in_game, terms, top_level};
use woke_loot::weights::{BaseRow, base_rows, gear_classes, loud_at, step_of};
use woke_loot::{Ctx, Str};

pub const SHORT: [&str; 5] = ["Hidden", "Small", "Normal", "Big", "Beam"];
/// The steps a factor moves through.
const STEPS: [f64; 25] = [0., 0.05, 0.1, 0.15, 0.25, 0.35, 0.5, 0.7, 0.85, 1., 1.2, 1.4, 1.5, 2., 3., 4., 6., 8., 12., 16., 24., 32., 48., 64., 128.];
pub const FLASK_RANKS: [Wk; 4] = [R1, R2, R3, Rj];

/// The rows of one kind, their name and sign (WEIGHT_GROUPS).
pub struct Group { pub label: &'static str, pub sign: char, pub rows: &'static [Wk] }
const fn g(label: &'static str, sign: char, rows: &'static [Wk]) -> Group { Group { label, sign, rows } }
pub static GROUPS: [Group; 11] = [
    g("Base rank", '\u{f3ed}', &[X1, X2, R1, R2, R3, R0, Rj]), g("Rarity", '\u{f005}', &[Wr, Wm, Wn, Wc, W86]), g("Drop tier", '\u{f3a5}', &[T1, T2, T3, T4, T5]),
    g("Drop tier, magic and white", '\u{f3a5}', &[Mt1, Mt2, Mt3, Mt4, Mt5]), g("Item level", '\u{f012}', &[I68, I75, I83, I86]), g("Influence", '\u{f521}', &[Infl, Eld]),
    g("Quality", '\u{f062}', &[Q21, Q22, Q23, Q24, Q25, Q26, Q27, Q28, Q29, Q30]), g("Special", '\u{f005}', &[Fract, Synth, Fated, Abyss, Strand, Ench, Xsock, Cruc, Mirr]),
    g("Sockets", '\u{f0c1}', &[L4, L5, L6, Rgb]), g("Corruption", '\u{f043}', &[Cp, Ci, Dc]), g("Size and age", '\u{f009}', &[Big, Tiny, Old]),
];
static ID: Group = g("Identified mods", '\u{f70e}', &[Ig1, Ig2, Ig3, Idr, Idm]);
pub fn group_of(k: Wk) -> &'static Group { GROUPS.iter().find(|g| g.rows.contains(&k)).unwrap_or(&ID) }

/// The item on its base, when the weights know both. An identified rare
/// scores by its mods on top of its base: only with `id`.
pub fn weight_row(cx: &Ctx, w: &Weights, f: &Facts, id: bool) -> Option<(BaseRow, Item)> {
    if !w.on || f.item_level.unwrap_or(0.) < first_level(cx) as f64 { return None }
    if f.rarity.as_ref().is_some_and(|r| r == "Rare") && (f.identified == Some(true)) != id { return None }
    copied(cx, f, &base_rows(cx, &w.ranks))
}
/// One rank up (-1) or down (1).
pub fn rank_step(r: Wk, by: isize) -> Option<Wk> { RANKS.get(RANKS.iter().position(|k| *k == r)?.checked_add_signed(by)?).copied() }
pub fn set_rank(w: &mut Weights, row: &BaseRow, to: Wk) { w.set_rank(&row.name, row.was.unwrap_or(row.rank), to) }

#[derive(Debug, Clone, PartialEq)]
pub struct Lane { pub rank: Wk, pub label: &'static str, pub pts: f64, pub step: u8 }
/// One part of the score.
#[derive(Debug, Clone, PartialEq)]
pub struct Line { pub key: Option<Wk>, pub sign: char, pub label: String, pub group: String, pub pts: f64, pub counts: bool, pub opens: bool, pub title: String, pub hint: Option<String> }
/// What a part of the label shows, and why.
#[derive(Debug, Clone, PartialEq)]
pub struct Part { pub name: &'static str, pub says: String }

#[derive(Debug, Clone)]
pub struct View {
    /// Its mods count, not only its base.
    pub id: bool,
    pub flask: Option<FlaskSet>,
    /// The base your changes are for.
    pub base: Option<Str>,
    pub row: Option<BaseRow>,
    pub pts: f64,
    pub line: f64,
    pub loud: [f64; 3],
    pub step: u8,
    /// None: an identified magic item has no rank.
    pub rank: Option<Wk>,
    pub rank_pts: f64,
    pub lanes: Vec<Lane>,
    pub lines: Vec<Line>,
    /// What always shows it, though its score is under the line.
    pub pin: Option<Wk>,
    pub parts: Vec<Part>,
}
/// `line`: the line's slider under the mouse, in points.
pub fn view(cx: &Ctx, w: &Weights, level: usize, f: &Facts, rule: &Rule, mods: &[Counted], line: Option<f64>) -> Option<View> {
    let mut s = Scorer::new(*cx, &with_line(cx, w, level));
    if let Some(p) = line { s.need = from_pts(p) }
    let loud = loud_at(s.need, &s.loud).map(pts);
    let ident = f.identified == Some(true) && w.on && !cx.poe2() && f.item_level.unwrap_or(0.) >= 68. && f.item_class.as_ref().is_some_and(|c| gear_classes(cx).contains(c));
    let rare = f.rarity.as_ref().is_some_and(|r| r == "Rare");
    let magic = f.rarity.as_ref().is_some_and(|r| r == "Magic") && rule.note.contains(": identified magic");
    let mark_title = "A mark counts instead of the mods when it's worth more".to_string();
    if ident && (rare || magic) {
        let bonus = if rare { Idr } else { Idm };
        let worth = mods.iter().filter_map(|m| m.key).fold(1., |x, k| x * s.mult[k]);
        let got = if rare { weight_row(cx, w, f, true) } else { None };
        let parts = got.as_ref().map(|(_, it)| id_rare(&s, it, worth));
        let weight = parts.as_ref().map_or(s.mult[bonus] * worth, |p| p.weight);
        let mut lines = vec![Line { key: Some(bonus), sign: ID.sign, label: bonus.label().into(), group: "Rarity".into(), pts: pts(s.mult[bonus]), counts: true, opens: true, title: format!("Shared by every {}", bonus.label().to_lowercase()), hint: None }];
        let by_mark = parts.as_ref().is_some_and(|p| p.by_mark);
        if let Some(IdParts { mark: Some(k), .. }) = parts {
            lines.push(Line { key: Some(k), sign: group_of(k).sign, label: k.label().into(), group: if by_mark { "instead of the mods" } else { "mods count instead" }.into(), pts: pts(s.mult[k]), counts: by_mark, opens: true, title: mark_title, hint: None });
        }
        lines.extend(mods.iter().map(|m| {
            let group = if m.tier > 0 { format!("T{} {}", m.tier, m.text.lines().next().unwrap_or("")) } else { "not in the mod data".into() };
            match m.key {
                Some(k) => Line { key: Some(k), sign: ID.sign, label: m.name.to_string(), group, pts: pts(s.mult[k]), counts: !by_mark, opens: true, title: format!("{}: shared by every item with one", k.label()), hint: None },
                None => Line { key: None, sign: ID.sign, label: m.name.to_string(), group, pts: 0., counts: false, opens: false, title: if m.tier > 3 { "Tier 4 and lower add nothing" } else { "Not on the price check's list of valuable mods" }.into(), hint: None },
            }
        }));
        let lanes = got.as_ref().map_or_else(Vec::new, |(_, it)| RANKS.iter().map(|k| { let x = id_rare(&s, &Item { rank: *k, ..it.clone() }, worth).weight; Lane { rank: *k, label: k.label(), pts: pts(x), step: s.step_of(x) } }).collect());
        let rank = got.as_ref().map(|g| g.1.rank);
        return Some(View {
            id: true, flask: None, base: if rare { f.base_type.clone() } else { None }, row: got.map(|g| g.0), pts: pts(weight), line: pts(s.need), loud, step: s.step_of(weight),
            rank, rank_pts: rank.map_or(0., |k| pts(s.mult[k])), lanes, lines, pin: None, parts: vec![],
        });
    }
    if let Some((row, it)) = weight_row(cx, w, f, false) {
        let counted = s.counted(&it);
        let lines = terms(cx, &it).into_iter().filter(|k| !RANKS.contains(k)).map(|k| {
            let (counts, name, g) = (counted.contains(&k), label(cx, k), group_of(k));
            let title = if counts { format!("{name}: shared by every rare with it") } else { format!("{name}: doesn't count here (only the biggest mark counts, and none on a corrupted or mirrored item)") };
            Line { key: Some(k), sign: g.sign, label: name.into(), group: g.label.into(), pts: pts(s.mult[k]), counts, opens: counts, title, hint: None }
        }).collect();
        let step = s.step(&it);
        let weight = s.weight(&it);
        let pin = (step == 1 && weight < s.need).then(|| s.pin(&it)).flatten();
        let lanes = lanes(&s, &it);
        return Some(View {
            id: false, flask: None, base: Some(row.name.clone()), pts: pts(weight), line: pts(s.need), loud, step, rank: Some(it.rank), rank_pts: pts(s.mult[it.rank]), lanes, lines, pin,
            parts: parts(cx, w, &it, step, &rule.look), row: Some(row),
        });
    }
    if !rule.tier.starts_with("flask") { return None }
    let base = f.base_type.clone().unwrap_or_else(|| f.name.clone());
    let set = set_of(cx, &base);
    let own = w.flasks.get(set);
    let (q, il) = (f.quality.unwrap_or(0.) as i64, f.item_level.unwrap_or(0.) as i64);
    let need = line.map_or_else(|| ws::line_at(own.need, level), from_pts);
    let louder: Vec<f64> = own.loud.iter().map(|x| x * need).collect();
    let mut plain = w.clone();
    let mut lanes = vec![];
    for k in FLASK_RANKS {
        plain.ranks.retain(|r| r.0 != base);
        plain.ranks.push((base.clone(), k));
        let x = fw::weight(cx, &plain, own, &base, q, il);
        lanes.push(Lane { rank: k, label: k.label(), pts: pts(x), step: step_of(x, need, &louder) });
    }
    let (weight, rank, top) = (fw::weight(cx, w, own, &base, q, il), fw::rank(w, &base), fw::top_ilvl(cx));
    let next = if q < 20 { Some(20) } else if q < 30 { Some(q + 1) } else { None };
    let by_q = |q: i64| pts(quality_mult(own, q));
    let by_i = |il: i64| if il >= top && !own.off.iter().any(|o| o == "i85") { pts(own.i85) } else { 0. };
    let lines = vec![
        Line { key: None, sign: '\u{f062}', label: format!("{q}%"), group: "Quality".into(), pts: by_q(q), counts: true, opens: false, title: "Quality: each % from 20 to 30 adds to the score".into(), hint: next.map(|n| format!("{n}% adds {}", points_text(by_q(n) - by_q(q)))) },
        Line { key: None, sign: '\u{f012}', label: f.item_level.map_or("Unknown".into(), |_| il.to_string()), group: "Item level".into(), pts: by_i(il), counts: true, opens: false, title: format!("Item level {top}+ rolls the top mods"), hint: (il < top).then(|| format!("{top}+ adds {}", points_text(by_i(top)))) },
    ];
    Some(View {
        id: false, flask: Some(set), base: Some(base), row: None, pts: pts(weight), line: pts(need), loud: loud_at(need, &louder).map(pts), step: step_of(weight, need, &louder),
        rank: Some(rank), rank_pts: pts(flask_rank(own, rank)), lanes, lines, pin: None, parts: vec![],
    })
}
fn lanes(s: &Scorer, it: &Item) -> Vec<Lane> {
    RANKS.iter().map(|k| { let it = Item { rank: *k, ..it.clone() }; Lane { rank: *k, label: k.label(), pts: pts(s.weight(&it)), step: s.step(&it) } }).collect()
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
pub fn flask_rank(f: &FlaskSettings, r: Wk) -> f64 {
    if f.off.iter().any(|o| o == r.as_str()) { return 1. }
    match r { R1 => f.rank.r1, R2 => f.rank.r2, R3 => f.rank.r3, _ => f.rank.rj }
}

/// Why the label looks as it does, for the hover on it.
fn parts(cx: &Ctx, w: &Weights, it: &Item, step: u8, look: &Patch) -> Vec<Part> {
    if step == 0 { return vec![] }
    let short = SHORT[step as usize];
    let mut out: Vec<Part> = [(Channel::Bg, "Background"), (Channel::Border, "Border"), (Channel::Text, "Text")].into_iter().map(|(ch, name)| {
        let says = match look_key(cx, it, &w.look, ch, step) {
            None => "game default".into(),
            Some(Look::Score) => format!("{short} step (its score)"),
            Some(Look::Rarity) => format!("{}, {}", if it.rarity == Wn { "White" } else { it.rarity_name() }, it.rank.label().to_lowercase()),
            Some(k) => k.label().into(),
        };
        Part { name, says }
    }).collect();
    out.swap(0, 1);
    out.push(Part { name: "Size, sound", says: format!("{short} step") });
    if let Some(Some(i)) = &look.icon { out.push(Part { name: "Map icon", says: format!("{} {}", i.color, i.shape) }) }
    out
}

impl View {
    /// The parts as whole points that add up to the total: the rank's, then each line's.
    pub fn fit(&self) -> (f64, Vec<f64>) {
        let mut all: Vec<f64> = self.rank.map(|_| self.rank_pts).into_iter().collect();
        all.extend(self.lines.iter().filter(|l| l.counts).map(|l| l.pts));
        let mut out = fit_points(&all, self.pts).into_iter();
        let rank = if self.rank.is_some() { out.next().unwrap_or(self.rank_pts) } else { self.rank_pts };
        (rank, self.lines.iter().map(|l| if l.counts { out.next().unwrap_or(l.pts) } else { l.pts }).collect())
    }
    /// The rank nearest to a spot on the ruler.
    pub fn nearest(&self, p: f64) -> Option<&Lane> { nearest(&self.lanes, p) }
    /// What decides it when its score doesn't. `rank`: the needle's, or its own.
    pub fn decides(&self, mode: Option<BaseMode>, rank: Option<Wk>, step: u8) -> Option<String> {
        let base = self.base.as_deref().unwrap_or_default();
        match mode {
            Some(BaseMode::Off) => return Some(format!("{base}: Always hide")),
            Some(BaseMode::Always) if step == 0 => return Some(format!("{base}: Always show")),
            _ => {}
        }
        if let Some(k) = self.pin { return Some(format!("{}: always shows {}", if self.flask.is_some() { "Flasks" } else { "Rare gear" }, k.label().to_lowercase())) }
        (rank == Some(Rj) && step == 0).then(|| format!("{base}: Don't care"))
    }
}
pub fn nearest(lanes: &[Lane], p: f64) -> Option<&Lane> {
    let far = |l: &Lane| (if l.pts.is_finite() { l.pts } else { -999. } - p).abs();
    lanes.iter().min_by(|a, b| far(a).total_cmp(&far(b)))
}

/// The slider's ends, in points.
pub fn line_range() -> (f64, f64) { (pts(NEED_MIN).round(), pts(NEED_MAX).round()) }
pub fn set_line(cx: &Ctx, w: &mut Weights, flask: Option<FlaskSet>, p: f64, level: usize) {
    let line = from_pts(p).clamp(NEED_MIN, NEED_MAX);
    match flask { Some(set) => w.flasks.get_mut(set).need = ws::flask_need_at(line, level), None => ws::set_line(cx, w, line, level) }
}

/// The next value a row can take, up or down.
pub fn step_to(m: &Mult, k: Wk, up: bool) -> Option<f64> {
    let marks = GROUPS[5].rows.iter().chain(GROUPS[6].rows).chain(ID.rows);
    let lo = if is_mark(k) || marks.into_iter().any(|x| *x == k) { 1. } else { 0. };
    let cur = m[k];
    if up { STEPS.into_iter().find(|s| *s >= lo && *s > cur + 1e-9) } else { STEPS.into_iter().rev().find(|s| *s >= lo && *s < cur - 1e-9) }
}
/// Moves a row one step; rows kept in order push their neighbours along.
pub fn bump(m: &mut Mult, k: Wk, up: bool) {
    let Some(to) = step_to(m, k, up) else { return };
    m[k] = to;
    for row in gear::ORDERED {
        let Some(i) = row.iter().position(|x| *x == k) else { continue };
        for x in &row[i + 1..] { m[*x] = m[*x].max(to) }
        for x in &row[..i] { m[*x] = m[*x].min(to) }
    }
}
/// "Tier 3 +16 → +20, Tier 4 …": what moved since `before`.
pub fn moved(before: &Mult, now: &Mult) -> Option<String> {
    let all: Vec<String> = Wk::ALL.iter().filter(|k| before[**k] != now[**k]).map(|k| format!("{} {} → {}", k.label(), points_text(pts(before[*k])), points_text(pts(now[*k])))).collect();
    (!all.is_empty()).then(|| all.join(", "))
}

// ---- trying a drop --------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark { Infl, Eld, Fract, Synth, Fated, Xsock, Ench, Cruc, Abyss, Rgb, Mirr, Corrupted }
impl Mark {
    const ALL: [(Mark, Wk); 12] = [
        (Mark::Infl, Infl), (Mark::Eld, Eld), (Mark::Fract, Fract), (Mark::Synth, Synth), (Mark::Fated, Fated), (Mark::Xsock, Xsock),
        (Mark::Ench, Ench), (Mark::Cruc, Cruc), (Mark::Abyss, Abyss), (Mark::Rgb, Rgb), (Mark::Mirr, Mirr), (Mark::Corrupted, Cp),
    ];
    pub fn in_game(cx: &Ctx) -> impl Iterator<Item = (Mark, Wk)> { let cx = *cx; Mark::ALL.into_iter().filter(move |m| row_in_game(&cx, m.1)) }
    pub fn on(self, it: &Item) -> bool {
        match self {
            Mark::Infl => it.influenced, Mark::Eld => it.eldritch, Mark::Fract => it.fractured, Mark::Synth => it.synthesised, Mark::Fated => it.fated, Mark::Xsock => it.extra_socket,
            Mark::Ench => it.enchanted, Mark::Cruc => it.crucible, Mark::Abyss => it.abyssal, Mark::Rgb => it.rgb, Mark::Mirr => it.mirrored, Mark::Corrupted => it.corrupt != Corrupt::No,
        }
    }
    pub fn flip(self, it: &mut Item) {
        let to = !self.on(it);
        match self {
            Mark::Infl => it.influenced = to, Mark::Eld => it.eldritch = to, Mark::Fract => it.fractured = to, Mark::Synth => it.synthesised = to, Mark::Fated => it.fated = to, Mark::Xsock => it.extra_socket = to,
            Mark::Ench => it.enchanted = to, Mark::Cruc => it.crucible = to, Mark::Abyss => it.abyssal = to, Mark::Rgb => it.rgb = to, Mark::Mirr => it.mirrored = to,
            Mark::Corrupted => it.corrupt = if to { Corrupt::Plain } else { Corrupt::No },
        }
    }
}
/// A made-up drop's score, and each row's own points.
pub struct Tried { pub pts: f64, pub step: u8, pub line: f64, pub loud: [f64; 3], pub lanes: Vec<Lane>, pub counted: Vec<Wk>, pub terms: Vec<Wk>, pub mult: Mult }
pub fn try_drop(cx: &Ctx, w: &Weights, level: usize, it: &Item) -> Tried {
    let s = Scorer::new(*cx, &with_line(cx, w, level));
    Tried { pts: pts(s.weight(it)), step: s.step(it), line: pts(s.need), loud: loud_at(s.need, &s.loud).map(pts), lanes: lanes(&s, it), counted: s.counted(it), terms: terms(cx, it), mult: s.mult }
}
impl Tried {
    /// The points of the one row of `of` it meets.
    pub fn of(&self, of: &[Wk]) -> f64 { self.terms.iter().find(|k| of.contains(k)).map_or(0., |k| pts(self.mult[*k])) }
}
pub fn levels(cx: &Ctx) -> (f64, f64) { (first_level(cx) as f64, top_level(cx) as f64) }

#[cfg(test)]
mod tests {
    use super::*;
    use woke_loot::tuning::Game;

    #[test]
    fn ranks_step_and_stop() {
        assert_eq!(rank_step(R1, 1), Some(R2));
        assert_eq!(rank_step(R1, -1), Some(X2));
        assert_eq!(rank_step(X1, -1), None);
        assert_eq!(rank_step(Rj, 1), None);
    }
    #[test]
    fn a_bump_pushes_its_neighbours() {
        let mut m = ws::default_mult(Game::Poe1);
        let before = m;
        // Tier 3 goes 3, 4, 6, 8: past Tier 4's 6.
        for _ in 0..3 { bump(&mut m, T3, true) }
        assert_eq!((m[T3], m[T4], m[T5]), (8., 8., 8.));
        assert_eq!(moved(&before, &m).unwrap(), "Tier 3 +16 → +30, Tier 4 +26 → +30");
        // A mark never takes points off.
        m[Fract] = 1.;
        assert_eq!(step_to(&m, Fract, false), None);
    }
    #[test]
    fn the_needle_takes_the_nearest_rank() {
        let lane = |rank, pts| Lane { rank, label: "", pts, step: 0 };
        let all = [lane(R1, 40.), lane(R2, 30.), lane(Rj, f64::NEG_INFINITY)];
        assert_eq!(nearest(&all, 36.).unwrap().rank, R1);
        assert_eq!(nearest(&all, -40.).unwrap().rank, R2);
    }
    #[test]
    fn every_row_has_a_group() {
        for g in &GROUPS { for k in g.rows { assert_eq!(group_of(*k).label, g.label) } }
        assert_eq!(group_of(Ig1).label, "Identified mods");
    }
}
