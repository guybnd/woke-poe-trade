//! Where the Loot rules start, and what shows while levelling (levelling.ts).

use crate::currency::Currency;
use crate::doc::Cond;
use crate::lists::has_rune;
use crate::{Ctx, Str, cond, tables_gen as t};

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
fn list(cx: &Ctx) -> &'static [(Str, u8, Option<f64>)] {
    if cx.poe2() { t::LV_CURRENCY2 } else { t::LV_CURRENCY }
}
fn on(c: &Currency, key: &str) -> bool {
    c.switch(key) != Some(0.0)
}

// ---- what the Levelling page shows and changes ----

/// The items the list names, and the stack that shows a step higher.
pub fn listed(cx: &Ctx) -> impl Iterator<Item = (&'static Str, Option<f64>)> {
    list(cx).iter().map(|x| (&x.0, x.2))
}
pub fn is_on(c: &Currency) -> bool {
    on(c, "lvon")
}
pub fn essences(c: &Currency) -> bool {
    on(c, "lvess")
}
pub fn sockets(c: &Currency) -> bool {
    on(c, "lvsock")
}
pub fn set_switch(c: &mut Currency, key: &str, to: Option<i64>) {
    match to {
        Some(n) => {
            c.cat_mode.insert(key.into(), n.into());
        }
        None => {
            c.cat_mode.shift_remove(key);
        }
    }
}
pub fn set_essences(c: &mut Currency, to: bool) {
    set_switch(c, "lvess", (!to).then_some(0));
}
/// Drops every soul core's and rune's own say with it.
pub fn set_sockets(cx: &Ctx, c: &mut Currency, to: bool) {
    c.cat_mode.retain(|k, _| !k.strip_prefix("lv:").is_some_and(|n| socket(cx, n)));
    set_switch(c, "lvsock", (!to).then_some(0));
}
/// On with no say of its own.
pub fn is_default(cx: &Ctx, c: &Currency, name: &str) -> bool {
    list(cx).iter().any(|x| x.0 == name) || (essence(cx, name) && essences(c)) || (socket(cx, name) && sockets(c))
}
pub fn set_currency(cx: &Ctx, c: &mut Currency, name: &str, to: bool) {
    let own = (to != is_default(cx, c, name)).then_some(i64::from(to));
    set_switch(c, &format!("lv:{name}"), own);
}
/// Items you added that the list doesn't name.
pub fn added(cx: &Ctx, c: &Currency) -> Vec<Str> {
    let mut out: Vec<Str> = c.cat_mode.iter().filter(|(_, v)| v.as_f64() == Some(1.0)).filter_map(|(k, _)| k.strip_prefix("lv:")).filter(|n| !is_default(cx, c, n)).map(Str::from).collect();
    out.sort();
    out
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
