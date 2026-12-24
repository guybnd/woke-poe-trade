//! PoE 1's Wickerman: the Viscera this zone's boss drops. After
//! wickerman/{here,viscera}.ts and WickermanDock.vue.
use super::super::look::Look;
use super::super::view::Ink;
use super::super::{Id, Tool, World};
use gpui::{AnyElement, div, prelude::*};
use serde::Deserialize;
use serde_json::Value;
use woke_net::prices::book::{PriceBook, Row};
use woke_ui::theme::*;
use crate::DIM;

#[derive(Deserialize)]
pub struct Tier { pub label: String, pub text: String }
#[derive(Deserialize)]
pub struct Act { pub n: u32, pub boss: String, pub zone: Option<String>, #[serde(default)] pub unsure: bool }
#[derive(Deserialize)]
pub struct From { pub boss: String, pub map: String, #[serde(default)] pub unsure: bool }
#[derive(Deserialize)]
pub struct Viscera { pub name: String, pub slot: String, pub tiers: Vec<Tier>, pub act: Option<Act>, #[serde(default)] pub maps: Vec<From> }
#[derive(Deserialize)]
pub struct Table { pub viscera: Vec<Viscera> }
pub struct Here<'a> { pub v: &'a Viscera, pub boss: &'a str, pub unsure: bool }

impl Table {
    pub fn packed() -> Table { serde_json::from_str(include_str!("../../../../../../../renderer/public/data/league/viscera.json")).unwrap() }
    /// By the name the log gives the zone. `act` tells the campaign's twice used names apart.
    pub fn here(&self, zone: &str, act: Option<u32>) -> Vec<Here<'_>> {
        let z = zone.trim().to_lowercase();
        if z.is_empty() { return vec![] }
        self.viscera.iter().filter_map(|v| match act {
            Some(n) => v.act.as_ref().filter(|a| a.n == n && a.zone.as_ref().is_some_and(|x| x.to_lowercase() == z)).map(|a| Here { v, boss: &a.boss, unsure: a.unsure }),
            // A unique map stands as "Mao Kun (unique Shore)".
            None => v.maps.iter().find(|m| m.map.split(" (unique ").next().unwrap_or("").trim().to_lowercase() == z).map(|m| Here { v, boss: &m.boss, unsure: m.unsure }),
        }).collect()
    }
}
/// The first line with "#" for its numbers.
fn shape(text: &str) -> String {
    let line: Vec<char> = text.lines().next().unwrap_or("").to_lowercase().chars().collect();
    let mut out = String::new();
    let number = |from: usize| {
        let mut i = from + usize::from(line.get(from) == Some(&'-'));
        let start = i;
        while line.get(i).is_some_and(char::is_ascii_digit) { i += 1 }
        if i == start { return None }
        if line.get(i) == Some(&'.') && line.get(i + 1).is_some_and(char::is_ascii_digit) { i += 1; while line.get(i).is_some_and(char::is_ascii_digit) { i += 1 } }
        Some(i)
    };
    let mut i = 0;
    while i < line.len() {
        // "+" goes before a number.
        if line[i] == '+' && line.get(i + 1).is_some_and(|c| c.is_ascii_digit() || matches!(c, '(' | '#')) { i += 1; continue }
        let range = (line[i] == '(').then(|| number(i + 1)).flatten().filter(|e| line.get(*e) == Some(&'-')).and_then(|e| number(e + 1)).filter(|e| line.get(*e) == Some(&')')).map(|e| e + 1);
        match range.or_else(|| number(i)) { Some(e) => { out.push('#'); i = e } None => { out.push(line[i]); i += 1 } }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}
pub fn price(book: &PriceBook, v: &Viscera, tier: &Tier) -> Option<f64> {
    let name = match tier.label.as_str() { "Low" => format!("Lesser {}", v.name), "High" => format!("Greater {}", v.name), _ => v.name.clone() };
    let mut rows: Vec<Row> = book.variants("ITEM", &name);
    if let Some(plain) = book.find(&woke_net::prices::book::Query::item(&name)) { rows.insert(0, plain.row) }
    if rows.len() <= 1 { return rows.first().map(|r| r.chaos) }
    let want = shape(&tier.text);
    rows.iter().find(|r| r.variant.as_ref().is_some_and(|x| shape(x) == want)).map(|r| r.chaos)
}

pub struct Wickerman(Table);
impl Default for Wickerman { fn default() -> Self { Wickerman(Table::packed()) } }
impl Wickerman {
    fn here(&self, w: &World) -> Vec<Here<'_>> { if w.zone.at_home() { vec![] } else { self.0.here(&w.zone.name, w.zone.act()) } }
}
impl Tool for Wickerman {
    fn id(&self) -> Id { "wickerman" }
    fn look(&self, w: &World) -> Look {
        let n = self.here(w).len();
        let on = w.settings.borrow().module_on("wickerman");
        Look { badge: (n > 1).then(|| n.to_string()), pinnable: true, card_width: 416., ..Look::of(w.facts, "wickerman", "Wickerman", n > 0 && on) }
    }
    fn card(&self, w: &World, ink: &Ink) -> AnyElement {
        let quiet = || div().text_color(DIM).whitespace_nowrap();
        ink.col(6.).px(ink.px(12.)).pt(ink.px(4.)).pb(ink.px(6.)).text_size(ink.px(11.5)).child(ink.name(&w.zone.name)).children(self.here(w).into_iter().map(|h| {
            ink.col(1.).pt(ink.px(4.)).border_t_1().border_color(LINE)
                .child(ink.row(6.).items_baseline().child(div().min_w_0().truncate().child(h.v.name.clone())).child(quiet().child(format!("· {}", h.v.slot)))
                    .child(quiet().ml_auto().when(h.unsure, |d| d.border_b_1().border_dashed().border_color(DIM)).child(h.boss.to_string())))
                .children(h.v.tiers.iter().map(|t| ink.row(8.).items_start()
                    .child(div().flex_none().min_w(ink.px(40.)).label(ink.px(11.5)).text_color(GOLD).child(t.label.clone()))
                    .child(div().flex_1().min_w_0().text_color(MAGIC).child(t.text.clone()))
                    .children(w.prices.as_ref().and_then(|b| price(b, h.v, t)).map(|c| ink.price(Some(c)).ml_auto()))))
        })).into_any_element()
    }
    /// "table": a newer one than the app came with.
    fn told(&mut self, what: &str, v: &Value, _: &mut World) {
        if what == "table" && let Ok(t) = Table::deserialize(v) { self.0 = t }
    }
}
