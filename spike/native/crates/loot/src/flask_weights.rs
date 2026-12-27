//! Flasks, tinctures and charms by base, quality and item level (flask-weights.ts).

use crate::doc::{Block, Cond, Visibility};
use crate::tables::get;
use crate::weight_settings::{self as ws, FlaskSet, FlaskSettings, Weights, Wk};
use crate::weights::{Step, step_actions, step_of};
use crate::{Ctx, Str, cond, js, l, tables_gen as t};

pub struct Set {
    pub id: FlaskSet,
    pub classes: &'static [Str],
    pub bases: &'static [Str],
    what: &'static str,
    tier: &'static str,
}
static SETS: [Set; 2] = [
    Set { id: FlaskSet::Flasks, classes: &[l!("Utility Flasks")], bases: t::FLASK_BASES, what: "flasks", tier: "flask" },
    Set { id: FlaskSet::Tinctures, classes: &[l!("Tinctures")], bases: t::TINCTURE_BASES, what: "tinctures", tier: "flasktinc" },
];
static SETS2: [Set; 2] = [
    Set { id: FlaskSet::Charms, classes: &[l!("Charms")], bases: t::CHARM_BASES, what: "charms", tier: "flaskcharm" },
    Set { id: FlaskSet::LifeMana, classes: &[l!("Life Flasks"), l!("Mana Flasks")], bases: t::LIFE_MANA_BASES, what: "life and mana flasks", tier: "flasklm" },
];

pub fn set(id: FlaskSet) -> &'static Set {
    SETS.iter().chain(&SETS2).find(|s| s.id == id).unwrap()
}
/// A flask base's rank: yours, else ours.
pub fn rank(w: &Weights, base: &str) -> Wk {
    let mine = w.ranks.iter().find(|r| r.0 == base).map(|r| r.1).filter(|r| matches!(r, Wk::R1 | Wk::R2 | Wk::R3 | Wk::Rj));
    mine.unwrap_or_else(|| get(t::FLASK_DEFAULT_RANK, base).and_then(|r| Wk::parse(r)).unwrap_or(Wk::R3))
}
/// The item level that counts extra: 85, or 81.
pub fn top_ilvl(cx: &Ctx) -> i64 {
    if cx.poe2() { 81 } else { 85 }
}
/// What a flask multiplies to.
pub fn weight(cx: &Ctx, w: &Weights, f: &FlaskSettings, base: &str, quality: i64, ilvl: i64) -> f64 {
    let on = |key: &str, x: f64| if f.off.iter().any(|o| o == key) { 1.0 } else { x };
    let r = rank(w, base);
    let by_rank = on(r.as_str(), match r {
        Wk::R1 => f.rank.r1,
        Wk::R2 => f.rank.r2,
        Wk::R3 => f.rank.r3,
        _ => f.rank.rj,
    });
    let by_quality = if quality < 20 { 1.0 } else { on(&format!("q{}", quality.min(30)), f.q[quality.min(30) as usize - 20]) };
    let by_ilvl = if ilvl >= top_ilvl(cx) { on("i85", f.i85) } else { 1.0 };
    by_rank * by_quality * by_ilvl
}
/// The step a flask lands on at a level.
pub fn step(cx: &Ctx, w: &Weights, f: &FlaskSettings, base: &str, quality: i64, ilvl: i64, level: usize) -> Step {
    let line = ws::line_at(f.need, level);
    let loud: Vec<f64> = f.loud.iter().map(|x| line * x).collect();
    step_of(weight(cx, w, f, base, quality, ilvl), line, &loud)
}

const BANDS: [i64; 12] = [30, 29, 28, 27, 26, 25, 24, 23, 22, 21, 20, 0];

pub fn compile(cx: &Ctx, w: &Weights, classic: bool, level: usize) -> Vec<Block> {
    let mut out = Vec::new();
    let top = top_ilvl(cx);
    for set in if cx.poe2() { &SETS2 } else { &SETS } {
        let f = w.flasks.get(set.id);
        let base = |area: i64| vec![cond!("AreaLevel", ">=", area), cond!("Class", "==", ..set.classes), cond!("Rarity", "", "Normal", "Magic")];
        let maps = if cx.poe2() { 65 } else { 68 };
        if level >= 3 {
            let mut c = base(75);
            c.push(cond!("BaseType", "==", ..set.bases.iter().filter(|b| *b != "Anemic Flask")));
            c.push(cond!("Quality", "<", "20"));
            out.push(block(set.tier, 0, c, format!("plain {} from area 75", set.what), classic));
        }
        for q in BANDS {
            for i in [top, 0] {
                for s in (1..=4).rev() {
                    let names: Vec<&Str> = set.bases.iter().filter(|b| step(cx, w, f, b, q, i, level) == s).collect();
                    if names.is_empty() {
                        continue;
                    }
                    let mut c = base(maps);
                    c.push(cond!("BaseType", "==", ..names));
                    c.push(match q {
                        0 => cond!("Quality", "<", "20"),
                        30 => cond!("Quality", ">=", "30"),
                        _ => cond!("Quality", "", q),
                    });
                    c.push(if i > 0 { cond!("ItemLevel", ">=", top) } else { cond!("ItemLevel", "<", top) });
                    let quality = match q {
                        0 => "under 20%".into(),
                        30 => "30%+".into(),
                        _ => format!("{q}%"),
                    };
                    let lv = if i > 0 { format!("{top}+") } else { format!("under {top}") };
                    out.push(block(set.tier, s, c, format!("{}, quality {quality}, item level {lv}", set.what), classic));
                }
            }
        }
        let mut c = base(maps);
        c.push(cond!("BaseType", "==", ..set.bases));
        out.push(block(set.tier, 0, c, format!("{} under the line", set.what), classic));
    }
    out
}

// ---- what the Flasks pages change ----

/// Where the line, Normal, Big and Beam start, in points.
pub fn starts(f: &FlaskSettings, level: usize) -> [f64; 4] {
    let line = ws::pts(ws::line_at(f.need, level));
    let at = |i: usize| (line + ws::pts(f.loud[i])).round();
    [line.round(), at(0), at(1), at(2)]
}
/// Moves a handle of the ruler at one level: 0 is the line.
pub fn set_handle(f: &mut FlaskSettings, i: usize, p: f64, level: usize) {
    if i == 0 {
        f.need = ws::flask_need_at(ws::from_pts(p).clamp(ws::NEED_MIN, ws::NEED_MAX), level);
        return;
    }
    let lo = if i > 1 { f.loud[i - 2] } else { 1.0 };
    let hi = if i < 3 { f.loud[i] } else { 4096.0 };
    f.loud[i - 1] = js::precision(ws::from_pts(p - ws::pts(ws::line_at(f.need, level))), 4).max(lo).min(hi);
}
/// Quality's points never fall from one % to the next.
pub fn set_quality(f: &mut FlaskSettings, i: usize, p: f64) {
    let floor = if i > 0 { f.q[i - 1].max(1.0) } else { 1.0 };
    f.q[i] = js::precision(ws::from_pts(p), 4).max(floor);
    for j in i + 1..f.q.len() {
        f.q[j] = f.q[j].max(f.q[i]);
    }
}

/// A step's look: the gear one, or a pink raindrop.
pub fn actions(step: Step, classic: bool) -> Vec<crate::doc::Action> {
    let mut actions = step_actions(step);
    if classic {
        for a in &mut actions {
            match a.key.as_str() {
                "MinimapIcon" => a.args = vec![a.args[0].clone(), l!("Pink"), l!("Raindrop")],
                "PlayEffect" => a.args[0] = l!("Pink"),
                _ => {}
            }
        }
    }
    actions
}
fn block(tier: &str, step: Step, conds: Vec<Cond>, note: String, classic: bool) -> Block {
    let actions = actions(step, classic);
    let visibility = if step == 0 { Visibility::Hide } else { Visibility::Show };
    let comment = Str::from(format!("$type->{} $tier->{tier}{step} woke: rare weights, {note}", ws::TYPE));
    Block { section: crate::weights::SECTION, ..Block::made(visibility, comment, l!("woke->weights"), Str::from(format!("{tier}{step}")), conds, actions) }
}

pub fn apply(cx: &Ctx, doc: &mut crate::doc::Doc, w: &Weights, classic: bool, level: usize) {
    if w.on {
        doc.insert_top(compile(cx, w, classic, level));
    }
}
