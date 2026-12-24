//! The boss of the arena you stand in: its drops, what they're worth, and your
//! own runs. After boss-runs/calc.ts and the icon's card in WidgetBossRuns.vue.
use super::super::facts::{Boss, Drop, Facts};
use super::super::look::{Choice, Look};
use super::super::view::Ink;
use super::super::zone::{Kind, Zone};
use super::super::{Id, PlayEvent, Tool, World};
use gpui::{AnyElement, div, prelude::*};
use serde_json::{Value, json};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use woke_net::prices::book::{PriceBook, Row};
use woke_net::prices::trust;
use woke_ui::theme::*;
use crate::{DIM, FAINT};

const KIND: &str = "woke-boss-runs";
const CARD_DROPS: usize = 8;
/// With this many kills logged your own rates count instead of the community's; from 5 where there are no others.
const OWN_RATE: usize = 20;
const OWN_RATE_LEAST: usize = 5;

/// The bosses fought here. The log doesn't say which of two fights in one arena
/// it is, its level does: uber ones are 85, normal ones 83 or 84.
pub fn here<'a>(f: &'a Facts, z: &Zone) -> Vec<&'a Boss> {
    if f.poe2 { return f.bosses.iter().filter(|b| b.areas.contains(&z.area) && b.min_level.is_none_or(|l| z.level.unwrap_or(0) >= l)).collect() }
    if z.kind != Some(Kind::Boss) { return vec![] }
    let ids = f.arenas.areas.get(&z.area.to_lowercase()).or_else(|| f.arenas.names.get(&z.name)).map_or(&[][..], |l| l);
    let all: Vec<&Boss> = f.bosses.iter().filter(|b| ids.iter().any(|i| **i == b.id)).collect();
    let Some(level) = z.level else { return all };
    let tier = if level >= 85 { "uber" } else { "pinnacle" };
    let own: Vec<&Boss> = all.iter().copied().filter(|b| b.tier == tier).collect();
    if own.is_empty() { all } else { own }
}

/// Every row of an item known by its name alone.
fn rows(book: &PriceBook, name: &str) -> Vec<Row> {
    ["ITEM", "UNIQUE", "DIVINATION_CARD", "CAPTURED_BEAST", "GEM"].iter().flat_map(|ns| {
        let plain = book.find(&woke_net::prices::book::Query::new(ns, name, None)).map(|f| f.row);
        plain.into_iter().chain(book.variants(ns, name))
    }).collect()
}
/// The variant asked for, else the plain row, else the cheapest, so values lean low.
fn row<'a>(rows: &'a [Row], variant: Option<&str>) -> Option<&'a Row> {
    if let Some(r) = variant.and_then(|v| rows.iter().find(|r| r.variant.as_deref() == Some(v))) { return Some(r) }
    if let Some(r) = rows.iter().find(|r| r.variant.as_deref().is_none_or(str::is_empty)) { return Some(r) }
    let runic = |r: &&Row| r.variant.as_deref().is_some_and(woke_net::prices::book::is_runic_base);
    let least = |a: &&Row, b: &&Row| a.chaos.total_cmp(&b.chaos);
    rows.iter().filter(|r| !runic(r)).min_by(least).or_else(|| rows.iter().min_by(least))
}
fn thin(r: &Row, days: usize) -> bool { trust::graph_gaps(&r.graph, days) >= trust::THIN_GAPS }

pub struct Line { pub name: String, pub chance: Option<f64>, pub price: Option<f64>, value: f64 }
pub struct Result { pub lines: Vec<Line>, pub has_rates: bool, pub kills: usize, /** None: part of it has no price. */ pub entry: Option<f64>, pub mine: Option<f64>, /** Once its rates and entry are known. */ pub profit: Option<f64> }

pub fn evaluate(f: &Facts, boss: &Boss, prefs: &Value, book: Option<&PriceBook>) -> Result {
    let none = vec![];
    let kills = prefs["kills"][&boss.id].as_array().unwrap_or(&none);
    let mut drops = boss.drops.clone();
    let logged = kills.iter().flat_map(|k| k["drops"].as_array().into_iter().flatten());
    for d in prefs["extraDrops"][&boss.id].as_array().into_iter().flatten().chain(logged.clone()) {
        let Some(name) = d["name"].as_str().filter(|n| !drops.iter().any(|x| x.name == *n)) else { continue };
        drops.push(Drop { name: name.into(), variant: d["variant"].as_str().map(Into::into), variable: f.variable.iter().any(|v| v == name), ..Default::default() });
    }
    // Nightmare bosses drop several of one: copies a kill, which can pass 1.
    let copies = boss.tier == "nightmare";
    let mut seen: HashMap<&str, f64> = HashMap::new();
    for k in kills {
        let mut once: Vec<&str> = vec![];
        for d in k["drops"].as_array().into_iter().flatten() {
            let name = d["name"].as_str().unwrap_or("");
            if copies { *seen.entry(name).or_default() += d["qty"].as_f64().unwrap_or(1.) } else if !once.contains(&name) { once.push(name); *seen.entry(name).or_default() += 1. }
        }
    }
    let own = |name: &str| seen.get(name).copied().unwrap_or(0.) / kills.len() as f64;
    // PoE 1's prices only: PoE 2 has no such days.
    let days = book.filter(|_| prefs["skipThin"] == true && !f.poe2).map(PriceBook::feed_days);
    let price = |name: &str, variant: Option<&str>, variable: bool| -> Option<f64> {
        let custom = prefs["customPrices"][name].as_f64();
        let mode = prefs["priceModes"][name].as_str().or(variable.then_some("unid"));
        let all = book.map(|b| rows(b, name)).unwrap_or_default();
        let weak = |r: &Row| days.is_some_and(|d| thin(r, d));
        match mode {
            None => custom.or_else(|| row(&all, variant).map(|r| if weak(r) { 0. } else { r.chaos })),
            Some("custom") if custom.is_some() => custom,
            // Nobody has seen its roll: only a search on trade prices it.
            Some("unid") => None,
            Some(m) => {
                let mut sure: Vec<f64> = all.iter().filter(|r| !weak(r)).map(|r| r.chaos).collect();
                sure.sort_by(f64::total_cmp);
                let mid = sure.len() / 2;
                match sure.len() {
                    0 => (!all.is_empty()).then_some(0.),
                    _ if m == "min" => Some(sure[0]),
                    n => Some(if n % 2 == 1 { sure[mid] } else { (sure[mid - 1] + sure[mid]) / 2. }),
                }
            }
        }
    };
    let planned = prefs["plannedRuns"].as_f64().filter(|n| *n > 0.).map_or(0., |n| 1. / n);
    let mut lines: Vec<Line> = drops.iter().map(|d| {
        let (mut chance, mut estimated, mut from_kills) = (prefs["rates"][&boss.id][&d.name].as_f64(), false, false);
        if chance.is_none() {
            if kills.len() >= OWN_RATE || (d.chance.is_none() && kills.len() >= OWN_RATE_LEAST) { (chance, from_kills) = (Some(own(&d.name)), true) }
            else if d.chance.is_some() { chance = d.chance }
            else if let Some(e) = boss.estimates.get(&d.name) { (chance, estimated) = (Some(e / 100.), true) }
        }
        let mut qty = if d.estimate_qty && !estimated { 1. } else { d.qty.unwrap_or(1.) };
        if copies && from_kills && let Some(c) = chance.filter(|c| *c > 1.) { (qty, chance) = (c, Some(1.)) }
        let p = price(&d.name, d.variant.as_deref(), d.variable);
        let counted = prefs["dropToggles"][&boss.id][&d.name].as_bool().unwrap_or(!chance.is_some_and(|c| c > 0. && c < planned));
        Line { name: d.name.clone(), chance, price: p, value: if counted { chance.zip(p).map_or(0., |(c, p)| c * qty * p) } else { 0. } }
    }).collect();
    lines.sort_by(|a, b| b.value.total_cmp(&a.value).then(b.price.unwrap_or(0.).total_cmp(&a.price.unwrap_or(0.))));
    let has_rates = lines.iter().any(|l| l.chance.is_some_and(|c| c > 0.));
    let entry = if prefs["ownEntry"] == true { Some(0.) } else if boss.entry_unknown { None } else {
        boss.entry.iter().map(|e| Some(row(&rows(book?, &e.name), None)?.chaos * e.qty)).sum::<Option<f64>>()
    };
    let loot: f64 = lines.iter().map(|l| l.value).sum();
    let mine = (!kills.is_empty()).then(|| logged.map(|d| {
        let name = d["name"].as_str().unwrap_or("");
        price(name, d["variant"].as_str(), f.variable.iter().any(|v| v == name)).unwrap_or(0.) * d["qty"].as_f64().unwrap_or(1.)
    }).sum::<f64>() / kills.len() as f64);
    // PoE 2 with none of its drops priced yet says nothing rather than a loss.
    let profit = entry.filter(|_| has_rates && (!f.poe2 || loot > 0.)).map(|e| loot - e);
    // The dearest first, so one with no known chance isn't hidden behind cheap ones that have it.
    lines.sort_by(|a, b| b.price.unwrap_or(-1.).total_cmp(&a.price.unwrap_or(-1.)));
    Result { lines, has_rates, kills: kills.len(), entry, mine, profit }
}
fn percent(chance: f64) -> String { let p = chance * 100.; if p >= 10. { format!("{p:.1}%") } else { format!("{p:.2}%") } }

/// What it was worked out from, and the answer: a book is a megabyte of text to look through.
type Kept = (String, usize, Value, Rc<Result>);
#[derive(Default)]
pub struct Bosses(RefCell<Vec<Kept>>);
impl Bosses {
    fn result(&self, w: &World, b: &Boss, prefs: &Value) -> Rc<Result> {
        let book = w.prices.as_ref().map_or(0, |b| Arc::as_ptr(b) as usize);
        let mut kept = self.0.borrow_mut();
        if let Some(k) = kept.iter().find(|k| k.0 == b.id && k.1 == book && k.2 == *prefs) { return k.3.clone() }
        kept.retain(|k| k.0 != b.id && k.1 == book);
        let r = Rc::new(evaluate(w.facts, b, prefs, w.prices.as_deref()));
        kept.push((b.id.clone(), book, prefs.clone(), r.clone()));
        r
    }
    fn prefs(&self, w: &World) -> Value { let s = w.settings.borrow(); let own = s.widget(KIND); if w.poe2() { own["poe2"].clone() } else { own.clone() } }
    /// The window opens on this arena's boss: your pick when it's one of them, else the first with a drop list.
    fn pick(&self, w: &mut World) {
        let list = here(w.facts, &w.zone);
        let prefs = self.prefs(w);
        let Some(b) = list.iter().find(|b| prefs["selected"] == b.id.as_str()).or_else(|| list.iter().find(|b| !b.drops.is_empty())).or(list.first()) else { return };
        let (id, tier, poe2) = (b.id.clone(), b.tier.clone(), w.poe2());
        w.change(|s| if let Some(own) = s.widget_mut(KIND) {
            if poe2 { own["poe2"]["selected"] = id.into() } else {
                own["selected"] = id.into();
                // The list's own filter must not hide it.
                if own["tier"] != "all" && own["tier"] != tier { own["tier"] = "all".into() }
            }
        });
    }
}
impl Tool for Bosses {
    fn id(&self) -> Id { "boss-runs" }
    fn look(&self, w: &World) -> Look {
        let list = here(w.facts, &w.zone);
        let on = w.settings.borrow().widget_on(KIND);
        let kills = match list.as_slice() { [b] => self.prefs(w)["kills"][&b.id].as_array().map(Vec::len).filter(|n| *n > 0), _ => None };
        Look { badge: kills.map(|n| n.to_string()), wm_id: super::window(w, KIND), card_width: 352., menu: vec![Choice::new("Log a kill", "fas fa-plus", "log")], ..Look::of(w.facts, "boss-runs", "Boss runs", on && !list.is_empty()) }
    }
    fn card(&self, w: &World, ink: &Ink) -> AnyElement {
        let prefs = self.prefs(w);
        let small = |t: String| div().text_size(ink.px(11.5)).text_color(FAINT).child(t);
        let pair = |name: &str, value: AnyElement| ink.row(0.).justify_between().child(div().text_color(DIM).child(name.to_string())).child(value);
        ink.col(8.).px(ink.px(12.)).pt(ink.px(4.)).pb(ink.px(6.)).num(ink.px(13.)).children(here(w.facts, &w.zone).into_iter().map(|b| {
            let r = self.result(w, b, &prefs);
            let more = r.lines.len().saturating_sub(CARD_DROPS);
            ink.col(2.).child(ink.name(&b.name)).children(r.lines.iter().take(CARD_DROPS).map(|l| {
                ink.row(6.).child(div().flex_1().min_w_0().truncate().child(l.name.clone()))
                    .child(div().w(ink.px(46.)).flex_none().text_right().text_color(if l.chance.is_some() { DIM } else { FAINT }).child(l.chance.map_or("?".into(), percent)))
                    .child(ink.row(0.).w(ink.px(58.)).flex_none().justify_end().child(ink.price(l.price)))
            }))
                .when(r.lines.is_empty(), |d| d.child(small("No drop list for this boss yet.".into())))
                .when(more > 0, |d| d.child(small(format!("+{more} more"))))
                .when(!r.lines.is_empty() && !r.has_rates, |d| d.child(small("Drop chances aren't known yet.".into())))
                .when(r.kills > 0, |d| d
                    .child(pair("Entry", ink.price(r.entry.map(|e| -e)).text_color(DOWN).into_any_element()).mt(ink.px(4.)))
                    .child(pair("Your average drop", ink.price(r.mine).into_any_element()))
                    .children(r.profit.map(|p| pair("Per run", ink.price(Some(p)).text_color(if p >= 0. { UP } else { DOWN }).into_any_element())))
                    .child(small(format!("{} kill{} logged", r.kills, if r.kills == 1 { "" } else { "s" })).text_color(DIM)))
        })).into_any_element()
    }
    fn act(&mut self, act: &str, _: &str, w: &mut World) {
        if !matches!(act, "activate" | "log") { return }
        self.pick(w);
        // The form is the window's own.
        if act == "log" {
            w.say(PlayEvent::Page(json!({ "id": "boss-runs", "do": "log" })));
            if let Some(id) = super::window(w, KIND) { w.say(PlayEvent::Open(id)) }
        }
    }
}
