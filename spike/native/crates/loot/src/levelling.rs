//! Where the Loot rules start, and what shows while levelling (levelling.ts).

use crate::currency::Currency;
use crate::doc::Cond;
use crate::lists::has_rune;
use crate::{Ctx, cond, tables_gen as t};

pub const HIDEOUT: f64 = 60.0;
pub const GEMS_UNTIL: f64 = 33.0;
/// Every unique shows at Normal while levelling.
pub const UNIQUE_STEP: u8 = 2;

pub fn last(cx: &Ctx) -> f64 {
    if cx.poe2() { 64.0 } else { 67.0 }
}
/// 0: maps only. 1: from Act 8. 2: everywhere.
pub fn gate(cx: &Ctx, c: &Currency) -> u8 {
    match c.switch("lvgate") {
        Some(1.0) if !cx.poe2() => 1,
        Some(0.0) => 0,
        _ => 2,
    }
}
pub fn gate_conds(cx: &Ctx, c: &Currency) -> Vec<Cond> {
    match gate(cx, c) {
        0 => vec![cond!("AreaLevel", ">=", last(cx) + 1.0)],
        1 => vec![cond!("AreaLevel", ">=", HIDEOUT)],
        _ => vec![],
    }
}
pub fn conds(cx: &Ctx, c: &Currency, to: Option<f64>) -> Option<Vec<Cond>> {
    let (g, to) = (gate(cx, c), to.unwrap_or(last(cx)));
    if g == 0 || c.switch("lvon") == Some(0.0) || (g == 1 && to < HIDEOUT) {
        return None;
    }
    Some(vec![cond!("AreaLevel", ">=", if g == 1 { HIDEOUT } else { 2.0 }), cond!("AreaLevel", "<=", to)])
}
fn essence(cx: &Ctx, name: &str) -> bool {
    let tiers: &[&str] = if cx.poe2() { &["Lesser"] } else { &["Whispering", "Muttering", "Weeping", "Wailing"] };
    tiers.iter().any(|t| name.strip_prefix(t).is_some_and(|r| r.starts_with(" Essence of ")))
}
fn socket(cx: &Ctx, name: &str) -> bool {
    cx.poe2() && (name.contains("Soul Core") || has_rune(name))
}
/// The step an item shows at while levelling, and the stack that shows a step higher.
pub fn currency_of(cx: &Ctx, c: &Currency, name: &str) -> Option<(u8, Option<f64>)> {
    let own = if c.cat_mode.is_empty() { None } else { c.switch(&format!("lv:{name}")) };
    if own == Some(0.0) {
        return None;
    }
    let step = if cx.poe2() { 1 } else { 2 };
    let on = |k: &str| c.switch(k) != Some(0.0);
    if let Some(x) = (if cx.poe2() { t::LV_CURRENCY2 } else { t::LV_CURRENCY }).iter().find(|x| x.0 == name) {
        return Some((x.1, x.2));
    }
    ((essence(cx, name) && on("lvess")) || (socket(cx, name) && on("lvsock")) || own == Some(1.0)).then_some((step, None))
}
