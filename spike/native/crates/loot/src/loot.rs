//! The Loot sections' rules (currency-weights.ts compileCurrency,
//! applyCurrency), put into our skeleton.

use crate::cats::{Cat, Mode};
use crate::currency::{Currency, Edits, Eff, STEP_NAMES, TYPE};
use crate::doc::{Block, Cond, Doc, Visibility};
use crate::economy::{Lookup, base_price};
use crate::levelling as lv;
use crate::look::{self, look, step_actions};
use crate::rows::{Extra, Row, UNIQUE_CLS, map_tier, mode_of, rows};
use crate::style::{self, Patch};
use crate::tables::{SetRow, conds};
use crate::{Ctx, Str, act, cond, js, l, map_floor, own_base, tables_gen as t, weight_settings};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

const SECTION: Str = l!("[[0051]] Currency weights (woke)");
const TIERS: [Str; 6] = [l!("s0"), l!("s1"), l!("s2"), l!("s3"), l!("s4"), l!("s5")];
const FAINT: &str = "faint";

fn block(step: u8, conds: Vec<Cond>, note: &str, patch: Option<&Patch>, cat: Option<Cat>) -> Block {
    let comment = format!("$type->{TYPE} $tier->s{step} woke: currency weights, {}{}{note}", STEP_NAMES[step as usize].to_lowercase(), if note.is_empty() { "" } else { ": " });
    let mut b = Block::made(if step == 0 { Visibility::Hide } else { Visibility::Show }, comment.into(), l!("woke->currency"), TIERS[step as usize].clone(), conds, step_actions(step));
    b.section = SECTION;
    if let Some(p) = patch.filter(|_| step > 0) {
        style::apply(&mut b, p);
    }
    if cat == Some(Cat::Gold) && step > 0 && !b.actions.iter().any(|a| a.key.contains("AlertSound") || a.key == "DisableDropSound") {
        b.actions.push(act!("DisableDropSound", "True"));
    }
    b.cat = cat;
    b
}
/// A step you hid: small and silent, in its own colours.
fn off_block(step: u8, conds: Vec<Cond>, note: &str, patch: Patch) -> Block {
    let mut b = block(0, conds, note, None, None);
    let base = Patch { font_size: style::read(&step_actions(step)).font_size, ..Patch::default() };
    style::apply(&mut b, &Patch { sound: Some(None), effect: Some(None), icon: Some(None), ..base.under(&patch) });
    b
}
fn faint_block(conds: Vec<Cond>, cat: Cat, c: &Currency) -> Block {
    let mut b = block(1, conds, "", None, None);
    b.tier = l!("faint");
    b.comment = format!("$type->{TYPE} $tier->faint woke: currency weights, faint: {}", cat.as_str()).into();
    b.actions = vec![act!("SetFontSize", "20"), act!("DisableDropSound", "True")];
    style::apply(&mut b, &look::faint(look::cat_colour(cat, c).rgb));
    b
}

/// What shows at least while levelling.
struct LvFloor {
    step: u8,
    conds: Vec<Cond>,
    /// None: everything in the list.
    names: Option<HashSet<Str>>,
    stack: HashMap<Str, f64>,
}
#[derive(Default)]
struct Opts {
    faint: bool,
    floors: Vec<Block>,
    lvl: Vec<LvFloor>,
}

fn bt_cond(list: &[&Row]) -> Option<Cond> {
    let mut v = js::unique(list.iter().flat_map(|r| r.bases().iter().cloned()));
    v.sort();
    (!v.is_empty()).then(|| cond!("BaseType", "==", ..v))
}
fn cls_cond(list: &[&Row]) -> Option<Cond> {
    if list.first().is_some_and(|r| r.cls == UNIQUE_CLS) {
        return Some(cond!("Rarity", "", "Unique"));
    }
    if list.iter().any(|r| r.cls.is_empty()) {
        return None;
    }
    let mut v: Vec<&str> = list.iter().flat_map(|r| r.cls.split('|')).collect();
    v.sort();
    v.dedup();
    Some(cond!("Class", "==", ..v))
}
fn conds_of(area: &[Cond], list: &[&Row], own: &[Cond], stack: f64) -> Vec<Cond> {
    let mut v = area.to_vec();
    v.extend(cls_cond(list));
    v.extend(bt_cond(list));
    v.extend_from_slice(own);
    if stack > 1.0 {
        v.push(cond!("StackSize", ">=", stack));
    }
    v
}
fn own_conds(r: &Row) -> &[Cond] {
    r.conds.as_deref().unwrap_or(&[])
}
/// Rows by something they share, in the order first met.
fn grouped<'r, K: Eq + std::hash::Hash + Clone>(rows: impl IntoIterator<Item = &'r Row>, key: impl Fn(&'r Row) -> K) -> Vec<(K, Vec<&'r Row>)> {
    let mut at: HashMap<K, usize> = HashMap::new();
    let mut out: Vec<(K, Vec<&Row>)> = vec![];
    for r in rows {
        let k = key(r);
        let i = *at.entry(k.clone()).or_insert_with(|| {
            out.push((k, vec![]));
            out.len() - 1
        });
        out[i].1.push(r);
    }
    out
}

#[derive(Clone, Copy)]
struct GemBand {
    level: f64,
    quality: f64,
    corrupted: bool,
    trans: bool,
}
fn band_of(r: &Row) -> Option<GemBand> {
    let c = r.conds.as_ref().filter(|_| r.kind == "gems")?;
    let num = |k: &str| c.iter().find(|x| x.key == k).map_or(0.0, |x| js::number(x.first()));
    let has = |k: &str| c.iter().any(|x| x.key == k);
    Some(GemBand { level: num("GemLevel"), quality: num("Quality"), corrupted: has("Corrupted"), trans: !has("TransfiguredGem") })
}

fn compile(eff: &Eff, items: &[&Row], opts: Opts) -> Vec<Block> {
    let c = eff.c;
    let mut blocks: Vec<Block> = vec![];
    let area = lv::gate_conds(&eff.cx, c);
    let note = |parts: &[&str]| parts.iter().filter(|p| !p.is_empty()).copied().collect::<Vec<_>>().join(", ");
    let plus = |k: f64| if k > 1.0 { format!("{}+", js::num(k)) } else { String::new() };

    // A band you hid can't take a better gem of the same name with it.
    let bands: Vec<Option<GemBand>> = items.iter().map(|r| band_of(r)).collect();
    let mut by_bt: HashMap<&Str, Vec<usize>> = HashMap::new();
    for (i, r) in items.iter().enumerate().filter(|(i, _)| bands[*i].is_some()) {
        by_bt.entry(&r.bases()[0]).or_default().push(i);
    }
    // Band `n` only takes gems band `i` takes too.
    let in_band = |n: usize, i: usize| {
        let (b, a) = (bands[n].unwrap(), bands[i].unwrap());
        b.level >= a.level && b.quality >= a.quality && (b.corrupted || !a.corrupted) && b.trans == a.trans
    };
    let mut rescued: HashSet<(usize, usize)> = HashSet::new();
    let mut rescue = |blocks: &mut Vec<Block>, list: &[usize], step: u8| {
        for &i in list {
            if bands[i].is_none() {
                continue;
            }
            for &n in &by_bt[&items[i].bases()[0]] {
                let r = items[n];
                if n == i || rescued.contains(&(i, n)) || eff.forced_hidden(r) {
                    continue;
                }
                if !in_band(n, i) {
                    continue;
                }
                let Some(&(s, _, off)) = eff.steps(r).first() else { continue };
                if off || s > step {
                    continue;
                }
                rescued.insert((i, n));
                let own = eff.edit(&r.name).and_then(|e| e.look.as_ref());
                let cat = eff.look_cat(r);
                let p = look(s, cat, c, Some(&r.name));
                let p = own.map_or(p.clone(), |o| p.under(o));
                blocks.push(block(s, conds_of(&area, &[r], own_conds(r), 1.0), &format!("{}, above {}", r.name, items[i].name), Some(&p), Some(cat)));
            }
        }
    };

    struct Pile {
        step: u8,
        k: f64,
        hidden: bool,
        list: Vec<usize>,
    }
    let mut piles: Vec<Pile> = vec![];
    let mut at: HashMap<(u8, u64, Cat, Cat, bool, Option<Arc<[Cond]>>, Str), usize> = HashMap::new();
    for (i, r) in items.iter().enumerate() {
        let own = eff.edit(&r.name).and_then(|e| e.look.as_ref());
        let cat = eff.look_cat(r);
        for (s, k, hidden) in eff.steps(r) {
            if let Some(own) = own {
                let conds = conds_of(&area, &[r], own_conds(r), k);
                let p = look(s, cat, c, Some(&r.name)).under(own);
                if hidden {
                    rescue(&mut blocks, &[i], 5);
                    blocks.push(off_block(s, conds, &note(&[&r.name, &format!("{} off", STEP_NAMES[s as usize]), &plus(k)]), p));
                } else {
                    let mut b = block(s, conds, &note(&[&r.name, "own look", &plus(k)]), Some(&p), Some(cat));
                    b.own_text = own.text.is_some();
                    blocks.push(b);
                }
                continue;
            }
            let name = if r.cat == Cat::Tablets2 { r.name.clone() } else { Str::new() };
            let g = *at.entry((s, k.to_bits(), r.cat, cat, hidden, r.conds.clone(), name)).or_insert_with(|| {
                piles.push(Pile { step: s, k, hidden, list: vec![] });
                piles.len() - 1
            });
            piles[g].list.push(i);
        }
    }
    drop(at);
    piles.sort_by(|x, y| y.step.cmp(&x.step).then(y.k.total_cmp(&x.k)));
    for g in piles {
        let list: Vec<&Row> = g.list.iter().map(|i| items[*i]).collect();
        let r = list[0];
        let conds = conds_of(&area, &list, own_conds(r), g.k);
        let cat = eff.look_cat(r);
        let p = look(g.step, cat, c, Some(&r.name));
        if g.hidden {
            rescue(&mut blocks, &g.list, g.step);
            blocks.push(off_block(g.step, conds, &note(&[r.cat.as_str(), &format!("{} off", STEP_NAMES[g.step as usize]), &plus(g.k)]), p));
        } else {
            blocks.push(block(g.step, conds, &note(&[r.cat.as_str(), if cat == r.cat { "" } else { "can be a cheap one" }, &plus(g.k)]), Some(&p), Some(cat)));
        }
    }

    let (forced, open): (Vec<&Row>, Vec<&Row>) = items.iter().partition(|r| eff.forced_hidden(r));
    if opts.faint || !opts.floors.is_empty() {
        for (_, list) in grouped(forced.iter().copied(), |r| r.conds.clone()) {
            blocks.push(block(0, conds_of(&area, &list, own_conds(list[0]), 1.0), "off, set by hand", None, None));
        }
    }
    if !opts.floors.is_empty() {
        let priced = open.iter().copied().filter(|r| eff.edit(&r.name).is_some_and(|e| e.priced) && c.mode(r.cat) == Mode::Always);
        for ((cat, _), list) in grouped(priced, |r| (r.cat, r.conds.clone())) {
            let conds = conds_of(&area, &list, own_conds(list[0]), 1.0);
            blocks.push(if opts.faint { faint_block(conds, cat, c) } else { block(0, conds, "by price, under the line", None, None) });
        }
    }
    blocks.extend(opts.floors);
    let shared = |list: &[&'_ Row]| -> Vec<Cond> {
        match list.first().and_then(|r| r.conds.as_ref()) {
            Some(k) if list.iter().all(|r| r.conds.as_ref() == Some(k)) => k.to_vec(),
            _ => vec![],
        }
    };
    if opts.faint {
        for (cat, list) in grouped(open.iter().copied(), |r| r.cat) {
            blocks.push(faint_block(conds_of(&area, &list, &shared(&list), 1.0), cat, c));
        }
    } else if !items.is_empty() {
        blocks.push(block(0, conds_of(&area, items, &shared(items), 1.0), "under the line", None, None));
    }
    for f in &opts.lvl {
        let list: Vec<&Row> = open.iter().copied().filter(|r| f.names.as_ref().is_none_or(|n| n.contains(&r.name))).collect();
        lv_floor(&mut blocks, f, &list, c);
    }
    let mut first = hand_set_bands(eff, items, &bands, &by_bt, &in_band, &area);
    first.append(&mut blocks);
    blocks = first;
    for b in &mut blocks {
        if b.cat.is_some_and(|cat| b.shows() && b.tier != "s5" && !b.own_text && look::rarity_text(cat, c)) {
            b.actions.retain(|a| a.key != "SetTextColor");
        }
    }
    blocks
}

/// A band you set quieter than a wider band of its gem would meet that one's
/// louder rule first: it goes above everything, under its own narrower bands
/// that are louder.
fn hand_set_bands(eff: &Eff, items: &[&Row], bands: &[Option<GemBand>], by_bt: &HashMap<&Str, Vec<usize>>, in_band: &dyn Fn(usize, usize) -> bool, area: &[Cond]) -> Vec<Block> {
    let own = |i: usize| eff.edit(&items[i].name).is_some_and(|e| e.step.is_some());
    let mine = |i: usize| eff.edit(&items[i].name).and_then(|e| e.look.as_ref());
    let step_of = |i: usize| match eff.steps(items[i]).first() {
        Some(&(s, _, false)) if !eff.forced_hidden(items[i]) => s,
        _ => 0,
    };
    let of = |i: usize| &by_bt[&items[i].bases()[0]];
    let mut set: Vec<usize> = (0..items.len())
        .filter(|&i| bands[i].is_some() && own(i))
        .filter(|&i| of(i).iter().any(|&w| w != i && in_band(i, w) && (step_of(w) > step_of(i) || (mine(w).is_some() && step_of(w) > 0))))
        .collect();
    // The narrowest first.
    let size = |i: usize| bands[i].map_or(0.0, |b| b.level + b.quality + b.corrupted as u8 as f64);
    set.sort_by(|a, b| size(*b).total_cmp(&size(*a)));
    // What a gem on this band shows at: its own step, or a wider band's louder one.
    let shown_at = |i: usize| if own(i) || eff.forced_hidden(items[i]) { step_of(i) } else { of(i).iter().filter(|&&w| in_band(i, w) && !own(w)).map(|&w| step_of(w)).max().unwrap_or(0) };
    let mut done = HashSet::new();
    let mut out = vec![];
    let mut put = |i: usize, step: u8| {
        if !done.insert(i) {
            return;
        }
        let r = items[i];
        let p = (step > 0).then(|| look(step, r.cat, eff.c, Some(&r.name))).map(|p| mine(i).map_or(p.clone(), |o| p.under(o)));
        let note = format!("{}, {}", r.name, if own(i) { "set by hand" } else { "above a band set by hand" });
        let mut b = block(step, conds_of(area, &[r], own_conds(r), 1.0), &note, p.as_ref(), Some(r.cat));
        b.own_text = mine(i).is_some_and(|o| o.text.is_some());
        out.push(b);
    };
    for i in set {
        let mut louder: Vec<(usize, u8)> = of(i).iter().filter(|&&n| n != i && in_band(n, i)).map(|&n| (n, shown_at(n))).filter(|x| x.1 > step_of(i)).collect();
        louder.sort_by(|a, b| b.1.cmp(&a.1));
        louder.into_iter().for_each(|(n, s)| put(n, s));
        put(i, step_of(i));
    }
    out
}

fn shown_step(b: &Block) -> u8 {
    if b.hidden() || b.tier == FAINT { 0 } else { b.tier.strip_prefix('s').and_then(|n| n.parse().ok()).unwrap_or(0) }
}

fn lv_floor(blocks: &mut Vec<Block>, f: &LvFloor, list: &[&Row], c: &Currency) {
    if list.is_empty() {
        return;
    }
    let names: HashSet<&Str> = list.iter().flat_map(|r| r.bases()).collect();
    let touches = |b: &Block| f.names.is_none() || b.cond("BaseType").is_none_or(|x| x.values.iter().any(|v| names.contains(v)));
    let mut touched: Vec<bool> = blocks.iter().map(touches).collect();
    let mut put = |step: u8, conds: Vec<Cond>, note: &str, cat: Cat| {
        let at = blocks.iter().zip(&touched).position(|(b, t)| *t && shown_step(b) < step).unwrap_or(blocks.len());
        let b = block(step, conds, &format!("levelling: {note}"), Some(&look(step, cat, c, None)), Some(cat));
        touched.insert(at, touches(&b));
        blocks.insert(at, b);
    };
    for (cat, group) in grouped(list.iter().copied(), |r| r.cat) {
        let mut base = f.conds.clone();
        base.extend(cls_cond(&group));
        if f.names.is_some() {
            base.extend(bt_cond(&group));
        }
        if f.step < 5 {
            let mut sizes = grouped(group.iter().copied().filter(|r| f.stack.contains_key(&r.name)), |r| f.stack[&r.name].to_bits());
            sizes.sort_by(|x, y| f64::from_bits(y.0).total_cmp(&f64::from_bits(x.0)));
            for (k, l) in sizes {
                let k = f64::from_bits(k);
                let mut conds = f.conds.clone();
                conds.extend(cls_cond(&l));
                conds.extend(bt_cond(&l));
                conds.push(cond!("StackSize", ">=", k));
                put(f.step + 1, conds, &format!("{}, {}+", cat.as_str(), js::num(k)), cat);
            }
        }
        put(f.step, base, cat.as_str(), cat);
    }
}
fn currency_floors(eff: &Eff, items: &[&Row]) -> Vec<LvFloor> {
    let Some(conds) = lv::conds(&eff.cx, eff.c, None) else { return vec![] };
    let mut out: Vec<LvFloor> = vec![];
    for r in items {
        let Some((step, stack)) = lv::currency_of(&eff.cx, eff.c, &r.name) else { continue };
        let i = out.iter().position(|f| f.step == step).unwrap_or_else(|| {
            out.push(LvFloor { step, conds: conds.clone(), names: Some(HashSet::new()), stack: HashMap::new() });
            out.len() - 1
        });
        out[i].names.as_mut().unwrap().insert(r.name.clone());
        if let Some(k) = stack {
            out[i].stack.insert(r.name.clone(), k);
        }
    }
    out.sort_by(|a, b| b.step.cmp(&a.step));
    out
}
fn gem_lv_floors(eff: &Eff) -> Vec<LvFloor> {
    let mut out = vec![];
    if let Some(conds) = lv::conds(&eff.cx, eff.c, Some(lv::GEMS_UNTIL)) {
        out.push(LvFloor { step: 2, conds, names: None, stack: HashMap::new() });
    }
    if let Some(mut conds) = lv::conds(&eff.cx, eff.c, None) {
        conds.push(cond!("Quality", ">=", "1"));
        out.push(LvFloor { step: 1, conds, names: None, stack: HashMap::new() });
    }
    out
}

// ---- vendor recipes ----------------------------------------------------------------

pub struct Recipe {
    pub id: &'static str,
    pub name: &'static str,
    /// The filter's file says it so: an untouched file is known by its text.
    in_file: &'static str,
    /// What the vendor gives, and how many.
    pub gives: &'static str,
    pub count: f64,
    usual: u8,
}
pub const RECIPES: [Recipe; 5] = [
    Recipe { id: "link6", name: "6-link", in_file: "6-link", gives: "Orb of Fusing", count: 20.0, usual: 4 },
    Recipe { id: "six", name: "6 Sockets", in_file: "6 sockets", gives: "Jeweller's Orb", count: 7.0, usual: 2 },
    Recipe { id: "gem20", name: "20% Quality Gems", in_file: "20% quality gems", gives: "Gemcutter's Prism", count: 1.0, usual: 1 },
    Recipe { id: "flask20", name: "20% Quality Flasks", in_file: "20% quality flasks", gives: "Glassblower's Bauble", count: 1.0, usual: 1 },
    Recipe { id: "rgb", name: "R-G-B Linked", in_file: "R-G-B linked", gives: "Chromatic Orb", count: 1.0, usual: 0 },
];
/// What the vendor gives for it is worth, your own price and bias in.
pub fn recipe_worth(eff: &Eff, r: &Recipe, prices: &dyn Lookup) -> Option<f64> {
    let e = eff.edit(r.gives);
    let p = e.and_then(|e| e.price).or_else(|| base_price(prices, "currency", r.gives))?;
    Some(p * e.and_then(|e| e.mult).unwrap_or(1.0) * r.count)
}
/// The step a recipe's items show at: yours, else by what the vendor gives.
pub fn recipe_step(eff: &Eff, id: &str, prices: &dyn Lookup) -> u8 {
    let r = RECIPES.iter().find(|r| r.id == id).unwrap();
    if let Some(own) = eff.c.switch(&format!("rc{id}")).filter(|v| v.fract() == 0.0 && (0.0..=5.0).contains(v)) {
        return own as u8;
    }
    let e = eff.edit(r.gives);
    let Some(worth) = recipe_worth(eff, r, prices) else { return r.usual };
    let cat = crate::rows::category(r.gives, "currency");
    let starts = eff.starts(cat);
    let s = (0..4).rev().find(|i| worth >= starts[*i]).map_or(0, |i| i as u8 + 1);
    let off = e.is_none_or(|e| e.step.is_none()) && eff.c.mode(cat) != Mode::Always && eff.off_in(cat).contains(&s) && e.and_then(|e| e.min) != Some(s);
    if s > 0 && off { 0 } else { s }
}
fn recipe_blocks(eff: &Eff, prices: &dyn Lookup) -> Vec<Block> {
    let gear = cond!("Rarity", "<=", "Rare");
    let conds = |id: &str| {
        Some(match id {
            "link6" => vec![cond!("LinkedSockets", ">=", "6"), gear.clone()],
            "six" => vec![cond!("Sockets", ">=", "6"), gear.clone()],
            "flask20" => vec![cond!("Quality", ">=", "20"), cond!("Rarity", "", "Normal", "Magic"), cond!("Class", "==", "Life Flasks", "Mana Flasks", "Hybrid Flasks", "Utility Flasks")],
            "rgb" => vec![cond!("SocketGroup", "", "RGB"), gear.clone()],
            _ => return None,
        })
    };
    let mut out = vec![];
    for r in &RECIPES {
        let s = recipe_step(eff, r.id, prices);
        if let Some(cs) = conds(r.id).filter(|_| s > 0) {
            let mut all = lv::gate_conds(&eff.cx, eff.c);
            all.extend(cs);
            out.push(block(s, all, &format!("recipe: {}", r.in_file), Some(&look(s, Cat::Other, eff.c, None)), None));
        }
    }
    out
}

/// Gems nothing priced: by section, and 20% quality for the vendor.
fn gem_floors(eff: &Eff, prices: &dyn Lookup) -> Vec<Block> {
    let c = eff.c;
    let q20 = cond!("Quality", ">=", "20");
    let cats = [
        (Cat::Gemexc, cond!("BaseType", "", "Enlighten Support", "Empower Support", "Enhance Support")),
        (Cat::Gemawk, cond!("BaseType", "", "Awakened ")),
        (Cat::Gemtrans, cond!("TransfiguredGem", "", "True")),
        (Cat::Gemvaal, cond!("BaseType", "", "Vaal ")),
        (Cat::Gemsup, cond!("Class", "==", "Support Gems")),
        (Cat::Gemskill, cond!("Class", "==", "Skill Gems")),
    ];
    // Auto: neither always nor off.
    let mode: Vec<Mode> = cats
        .iter()
        .map(|(cat, _)| match c.mode(*cat) {
            Mode::Off => Mode::Off,
            Mode::Always if matches!(cat, Cat::Gemexc | Cat::Gemawk | Cat::Gemtrans) => Mode::Always,
            _ => Mode::Auto,
        })
        .collect();
    let last = mode.iter().rposition(|m| *m != Mode::Auto).map_or(0, |i| i + 1);
    let g = recipe_step(eff, "gem20", prices);
    let plain = look(g, Cat::Gemskill, c, None);
    let mut head = lv::gate_conds(&eff.cx, c);
    head.push(cond!("Class", "==", "Skill Gems", "Support Gems"));
    let with = |more: &[&Cond]| head.iter().chain(more.iter().copied()).cloned().collect::<Vec<_>>();
    let mut out = vec![];
    for (i, (cat, own)) in cats.iter().enumerate().take(last) {
        let all = mode[i + 1..].contains(&Mode::Always);
        let id = cat.as_str();
        match mode[i] {
            Mode::Always => out.push(block(1, with(&[own]), &format!("{id}, always"), Some(&look(1, *cat, c, None)), None)),
            Mode::Off if all => out.push(block(0, with(&[own]), &format!("{id}, off"), None, None)),
            Mode::Off if g > 0 => out.push(block(0, with(&[own, &q20]), &format!("{id}, off"), None, None)),
            Mode::Auto if g > 0 => out.push(block(g, with(&[own, &q20]), &format!("{id}, 20% quality"), Some(&plain), None)),
            _ => {}
        }
    }
    if g > 0 {
        out.push(block(g, with(&[&q20]), "gems at 20% quality", Some(&plain), None));
    }
    out
}

// ---- into the skeleton ----------------------------------------------------------------

/// Louder rules first, the hiding ones after.
fn loudest_first(blocks: Vec<Block>) -> Vec<Block> {
    let (mut shown, rest): (Vec<Block>, Vec<Block>) = blocks.into_iter().partition(|b| b.shows() && b.tier != FAINT);
    shown.sort_by_key(|b| std::cmp::Reverse(shown_step(b)));
    shown.extend(rest);
    shown
}

fn normal_maps(eff: &Eff, doc: &mut Doc, items: &[&Row], faint: bool) {
    let Some(at) = map_floor::plain_maps(doc) else { return };
    if items.is_empty() {
        return;
    }
    // Priced maps keep their tier's look.
    let looks: Edits = items
        .iter()
        .map(|r| {
            let mut e = eff.edit(&r.name).cloned().unwrap_or_default();
            let band = Patch { icon: Some(Some(look::map_icon())), ..look::map_band(map_tier(&r.name).unwrap_or(16)) };
            e.look = Some(match &e.look {
                Some(own) => band.under(own),
                None => band,
            });
            (r.name.clone(), e)
        })
        .collect();
    let blocks = compile(&Eff { items: &looks, ..eff.clone() }, items, Opts { faint, ..Opts::default() });
    doc.insert(at, blocks);
}

/// A special map shows at least as well as the plain map it is.
fn with_plain_floor(blocks: Vec<Block>, r: &Row, eff: &Eff, twins: &mut u32) -> Vec<Block> {
    let e = eff.edit(&r.name);
    if e.is_some_and(|e| e.step.is_some() || e.look.is_some()) || eff.forced_hidden(r) {
        return blocks;
    }
    let step = |b: &Block| if b.shows() { shown_step(b) } else { 0 };
    // Of rules with the same conditions, only the loudest does anything.
    let keep: Vec<bool> = blocks
        .iter()
        .enumerate()
        .map(|(i, b)| step(b) == 0 || !blocks.iter().enumerate().any(|(j, x)| j != i && x.conditions == b.conditions && (step(x) > step(b) || (step(x) == step(b) && j < i))))
        .collect();
    let mut out = vec![];
    for (mut b, _) in blocks.into_iter().zip(keep).filter(|x| x.1) {
        let s = step(&b);
        if (1..4).contains(&s) {
            let named: Vec<i64> = b.cond("BaseType").into_iter().flat_map(|c| &c.values).filter_map(|v| map_tier(v)).filter(|t| *t > 0).collect();
            for (start, to, plain) in [(11, None, 4), (6, Some(11), 3)] {
                let from = eff.c.map_from.max(start);
                if s >= plain || to.is_some_and(|to| from >= to) || (!named.is_empty() && !named.iter().any(|t| *t >= from && to.is_none_or(|to| *t < to))) {
                    continue;
                }
                if b.twin == 0 {
                    *twins += 1;
                    b.twin = *twins;
                }
                let mut conds = b.conditions.clone();
                conds.push(cond!("MapTier", ">=", from));
                if let Some(to) = to {
                    conds.push(cond!("MapTier", "<", to));
                }
                out.push(Block { twin: b.twin, ..block(plain, conds, &format!("{}, as a plain tier {start}+ map", r.cat.as_str()), Some(&look(plain, r.cat, eff.c, None)), Some(r.cat)) });
            }
        }
        out.push(b);
    }
    out
}
fn special_maps(eff: &Eff, items: &[&Row], faint: bool) -> Vec<Block> {
    let mut all = vec![];
    let mut twins = 0;
    for r in items.iter().filter(|r| r.cat != Cat::Mapnormal) {
        let mut blocks = compile(eff, &[r], Opts { faint, ..Opts::default() });
        if r.est && !r.own && !eff.forced_hidden(r) {
            // A guess never hides a map.
            let under = |b: &Block| b.tier == FAINT || b.comment.ends_with(": under the line");
            let first = blocks.iter().find(|b| under(b)).map(|b| b.conditions.clone());
            blocks.retain(|b| !under(b));
            if let Some(mut conds) = first {
                if eff.c.map_from > 1 {
                    conds.push(cond!("MapTier", ">=", eff.c.map_from.min(17)));
                }
                blocks.push(block(1, conds, &format!("{}, guessed, under the line", r.cat.as_str()), Some(&look(1, r.cat, eff.c, None)), None));
            }
        }
        all.extend(with_plain_floor(blocks, r, eff, &mut twins));
    }
    loudest_first(all)
}

/// Whether everything special row `a` takes, row `b` takes too.
fn row_inside(a: &SetRow, b: &SetRow) -> bool {
    let all = |x: &[&str], y: &[&str]| !x.is_empty() && x.iter().all(|v| y.contains(v));
    let split = |s: &'static str| s.split('|').collect::<Vec<_>>();
    let strs = |l: &'static [Str]| l.iter().map(|s| s.as_str()).collect::<Vec<&str>>();
    if !b.cls.is_empty() && (a.cls.is_empty() || !all(&split(&a.cls), &split(&b.cls))) {
        return false;
    }
    if !b.bts.is_empty() && !all(&strs(a.bts), &strs(b.bts)) {
        return false;
    }
    let (ca, cb) = (conds(a.conds), conds(b.conds));
    cb.iter().all(|y| ca.iter().any(|x| x.key == y.key && x.op == y.op && x.count == y.count && if y.op.is_empty() { !x.values.is_empty() && x.values.iter().all(|v| y.values.contains(v)) } else { x.values == y.values }))
}
/// Loudest first, but a row set quieter than a wider one goes above that one,
/// or it would never decide. Nothing is hidden but a row you hid by hand.
fn special_gear(eff: &Eff, items: &[&Row]) -> Vec<Block> {
    let parts: Vec<(Option<&SetRow>, Vec<Block>, f64)> = items
        .iter()
        .map(|r| {
            let mut blocks = compile(eff, &[r], Opts::default());
            let loud = |b: &Block| b.shows() && b.tier != FAINT;
            let step = blocks.iter().filter(|b| loud(b)).map(shown_step).max().unwrap_or(0);
            if eff.edit(&r.name).and_then(|e| e.step) != Some(0) {
                blocks.retain(loud);
            }
            (t::SPECIAL_ROWS.iter().find(|x| *x.name == r.name), blocks, step as f64)
        })
        .collect();
    let place = |x: &(Option<&SetRow>, Vec<Block>, f64)| {
        let over = parts.iter().filter(|w| w.2 > x.2 && x.0.zip(w.0).is_some_and(|(a, b)| row_inside(a, b))).map(|w| w.2).reduce(f64::max);
        over.map_or(x.2, |o| o + 0.5)
    };
    let mut at: Vec<(f64, usize)> = parts.iter().enumerate().map(|(i, x)| (place(x), i)).collect();
    at.sort_by(|a, b| b.0.total_cmp(&a.0));
    at.into_iter().flat_map(|(_, i)| parts[i].1.clone()).collect()
}

/// Special gear shows over what the rare weights would hide.
fn over_weights(doc: &mut Doc, shown: &[Block]) {
    let ours = |b: &Block| b.kind == weight_settings::TYPE;
    if doc.at(ours).is_none() {
        return;
    }
    let id_hide = |b: &Block| ours(b) && b.tier == "s0" && b.comment.ends_with(": the rest") && b.conditions.iter().any(|c| c.key == "Identified" && c.first() == "True");
    let has_ids = doc.at(id_hide).is_some();
    let copy = |b: &Block, rarity: Vec<Str>, identified: bool| {
        let mut x = b.clone();
        x.comment = format!("{}, over the rare weights", b.comment).into();
        x.conditions.retain(|c| c.key != "Rarity" && !(identified && c.key == "Identified"));
        x.conditions.push(cond!("Rarity", "", ..rarity));
        if identified {
            x.conditions.push(cond!("Identified", "", "True"));
        }
        x
    };
    let (mut top, mut ids) = (vec![], vec![]);
    for b in shown {
        if b.cond("Class").is_some_and(|c| !c.values.iter().any(|v| t::GEAR_CLASSES.contains(v))) {
            continue;
        }
        let rarity = b.cond("Rarity").map_or(vec![l!("Normal"), l!("Magic"), l!("Rare")], |c| c.values.clone());
        let low: Vec<Str> = rarity.iter().filter(|r| *r == "Normal" || *r == "Magic").cloned().collect();
        if !low.is_empty() {
            top.push(copy(b, low, false));
        }
        if has_ids && rarity.contains(&l!("Rare")) && b.cond("Identified").is_none_or(|c| c.first() != "False") {
            ids.push(copy(b, vec![l!("Rare")], true));
        }
    }
    if let Some(at) = doc.at(id_hide) {
        doc.insert(at, ids);
    }
    if let Some(at) = doc.at(ours) {
        doc.insert(at, top);
    }
}

// PoE 2: uniques with a second corruption, an extra socket or high quality.
fn exceptional_kinds(c: &Currency) -> Vec<(f64, &'static str, Vec<Vec<Cond>>)> {
    let quality = |n: &'static str| vec![vec![cond!("Quality", ">=", n)]];
    let sockets = |corrupted: Cond| t::OVERSOCKET.iter().map(|(n, cls)| vec![corrupted.clone(), cond!("Sockets", ">=", *n), cond!("Class", "==", ..*cls)]).collect::<Vec<_>>();
    let mut v = vec![
        ("twice", 50.0, "twice corrupted", vec![vec![cond!("TwiceCorrupted", "", "True")]]),
        ("socket", 25.0, "extra socket", sockets(cond!("Corrupted", "", "False"))),
        ("q28", 20.0, "28%+ quality", quality("28")),
        ("socketc", 12.0, "extra socket, corrupted", sockets(cond!("Corrupted", "", "True"))),
        ("q25", 12.0, "25%+ quality", quality("25")),
        ("q23", 8.0, "23%+ quality", quality("23")),
        ("q21", 5.0, "21%+ quality", quality("21")),
    ]
    .into_iter()
    .map(|(id, m, label, conds)| (c.exceptional.get(id).copied().unwrap_or(m), label, conds))
    .collect::<Vec<_>>();
    v.sort_by(|a, b| b.0.total_cmp(&a.0));
    v
}
fn exceptional(eff: &Eff, items: &[&Row]) -> Vec<Block> {
    let mut head = lv::gate_conds(&eff.cx, eff.c);
    head.push(cond!("Rarity", "", "Unique"));
    let floor = if eff.level <= 5 { 1 } else { 0 };
    let mut out = vec![];
    for (mult, label, conds) in exceptional_kinds(eff.c) {
        let mut by: Vec<(u8, Vec<Str>)> = vec![];
        for r in items {
            let worth = r.top_price() * mult;
            let s = (eff.starts(r.cat).iter().filter(|x| worth >= **x).count() as u8).max(floor);
            match by.iter_mut().find(|x| x.0 == s) {
                Some(x) => x.1.extend_from_slice(r.bases()),
                None => by.push((s, r.bases().to_vec())),
            }
        }
        let mut sizes: Vec<(u8, usize)> = by.iter().map(|x| (x.0, x.1.len())).collect();
        sizes.sort_by(|x, y| y.1.cmp(&x.1).then(y.0.cmp(&x.0)));
        let common = sizes.first().map_or(floor, |x| x.0);
        by.sort_by(|x, y| y.0.cmp(&x.0));
        let note = format!("exceptional unique, {label} (×{})", js::num(mult));
        let mut put = |s: u8, more: &[Cond], bases: Option<Cond>| {
            let all = head.iter().chain(more).cloned().chain(bases).collect();
            out.push(block(s, all, &note, Some(&look(s, Cat::Uniqplain, eff.c, None)), Some(Cat::Uniqplain)));
        };
        for c in &conds {
            for (s, bases) in by.iter().filter(|x| x.0 != common && x.0 != 0) {
                let mut b = js::unique(bases.iter().cloned());
                b.sort();
                put(*s, c, Some(cond!("BaseType", "==", ..b)));
            }
            if common > 0 {
                put(common, c, None);
            }
        }
    }
    out
}
fn uniques(eff: &Eff, items: &[&Row], faint: bool) -> Vec<Block> {
    let lvl = lv::conds(&eff.cx, eff.c, None).map(|conds| LvFloor { step: lv::UNIQUE_STEP, conds, names: None, stack: HashMap::new() });
    let mut blocks = compile(eff, items, Opts { faint, lvl: lvl.into_iter().collect(), ..Opts::default() });
    for b in blocks.iter_mut().filter(|b| b.hidden() && b.cond("Foulborn").is_none()) {
        b.conditions.push(cond!("Foulborn", "", "False"));
    }
    let mut out = if eff.cx.poe2() { exceptional(eff, items) } else { vec![] };
    let no_quality = !out.is_empty();
    let (loud, quiet): (Vec<Block>, Vec<Block>) = blocks.into_iter().partition(|b| b.shows() && shown_step(b) >= 3);
    out.extend(loud);
    for mut b in own_base::unique_specials(&eff.cx) {
        if no_quality && matches!(b.tier.as_str(), "own2xcorrupted" | "ownoverqual") {
            continue;
        }
        b.comment = format!("$type->{TYPE} $tier->u-{0} woke: currency weights, NeverSink's {0} uniques kept above the priced ones", b.tier).into();
        b.kind = l!("woke->currency");
        b.tier = format!("u-{}", b.tier).into();
        let mut conds = lv::gate_conds(&eff.cx, eff.c);
        conds.append(&mut b.conditions);
        b.conditions = conds;
        (b.dirty, b.added, b.inherited) = (true, true, true);
        out.push(b);
    }
    out.extend(quiet);
    out
}

/// What a build reads besides the settings.
pub struct Prices<'a> {
    pub look: &'a dyn Lookup,
    pub extra: Extra<'a>,
}

/// Puts every section's rules in, and gives the rows they were made from.
/// `adjust`: changes the priced rows first (holding a price's step).
pub fn apply<'c>(cx: &Ctx<'c>, doc: &mut Doc, c: &'c Currency, items: &'c Edits, start: Option<usize>, prices: &Prices, adjust: &mut dyn FnMut(Vec<Row>, &Eff) -> Vec<Row>) -> Vec<Row> {
    if !c.on {
        return vec![];
    }
    let level = own_base::level_in(doc.strictness.as_deref());
    let eff = Eff::new(*cx, c, items, level, start);
    let all = adjust(rows(cx, prices.look, items, &prices.extra), &eff);
    let faint = eff.faint();
    let opts = || Opts { faint, ..Opts::default() };
    let pick = |f: &dyn Fn(&Row) -> bool| all.iter().filter(|r| f(r)).collect::<Vec<&Row>>();
    let bottom = |doc: &Doc| own_base::bottom(doc).unwrap_or(doc.chunks.len());

    let plain = pick(&|r| r.cls != UNIQUE_CLS && !matches!(r.kind.as_str(), "gems" | "maps" | "gold" | "jewels" | "league" | "special" | "flasks") );
    let mut top = compile(&eff, &plain, Opts { faint, lvl: currency_floors(&eff, &plain), ..Opts::default() });
    let gems = pick(&|r| r.kind == "gems");
    if !gems.is_empty() {
        top.extend(compile(&eff, &gems, Opts { faint, floors: gem_floors(&eff, prices.look), lvl: gem_lv_floors(&eff) }));
    }
    top.extend(compile(&eff, &pick(&|r| r.kind == "gold"), opts()));
    let first = doc.first().unwrap_or(doc.chunks.len());
    doc.insert(first, top);

    if !cx.poe2() {
        let (link6, others): (Vec<Block>, Vec<Block>) = recipe_blocks(&eff, prices.look).into_iter().partition(|b| b.comment.ends_with(": recipe: 6-link"));
        let at = bottom(doc);
        doc.insert(at, link6);
        doc.insert(at, others);
        let replicas = pick(&|r| r.cat == Cat::Uniqrep);
        doc.insert(bottom(doc), compile(&eff, &replicas, opts()));
    }
    let on_base = pick(&|r| r.cls == UNIQUE_CLS && r.cat != Cat::Uniqrep);
    if !on_base.is_empty() {
        let blocks = uniques(&eff, &on_base, faint);
        doc.insert(bottom(doc), blocks);
    }
    let maps = pick(&|r| r.kind == "maps");
    let blocks = special_maps(&eff, &maps, faint);
    doc.insert(bottom(doc), blocks);
    if c.map_normal == Some(Mode::Auto) {
        normal_maps(&eff, doc, &maps.iter().copied().filter(|r| r.cat == Cat::Mapnormal && !eff.map_own(&r.name)).collect::<Vec<_>>(), faint);
    }
    let each = |list: Vec<&Row>| list.iter().flat_map(|r| compile(&eff, &[r], Opts { faint, ..Opts::default() })).collect::<Vec<Block>>();
    doc.insert(bottom(doc), loudest_first(each(pick(&|r| r.kind == "jewels" && r.cat != Cat::Jewclus))));
    let enchant = |r: &Row| own_conds(r).iter().any(|c| c.key == "EnchantmentPassiveNode");
    doc.insert(bottom(doc), loudest_first(each(pick(&|r| r.cat == Cat::Jewclus && enchant(r)))));
    doc.insert(bottom(doc), loudest_first(each(pick(&|r| r.cat == Cat::Jewclus && !enchant(r)))));
    let recipe = doc.at(|b| b.kind == TYPE && b.comment.contains(": recipe: ")).unwrap_or(bottom(doc));
    doc.insert(recipe, loudest_first(each(pick(&|r| r.kind == "flasks"))));
    let league = pick(&|r| r.kind == "league");
    let mut blocks = each(league.iter().copied().filter(|r| r.conds.is_some() && r.level.is_none()).collect());
    for (_, list) in grouped(league.iter().copied().filter(|r| r.conds.is_none() || r.level.is_some()), |r| (r.cat, r.level.clone())) {
        blocks.extend(compile(&eff, &list, opts()));
    }
    let first = doc.first().unwrap_or(doc.chunks.len());
    doc.insert(first, loudest_first(blocks));
    let special = pick(&|r| r.kind == "special");
    if !special.is_empty() {
        let shown = special_gear(&eff, &special);
        doc.insert(bottom(doc), shown.clone());
        over_weights(doc, &shown);
    }
    all
}
