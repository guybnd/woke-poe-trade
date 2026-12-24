//! What the Loot tab does with one of its rows: the step it lands on, and why,
//! in a few words (loot-answer.ts). The Alt+F card and the row's own say it.
use crate::edit;
use crate::names;
use crate::price::Rates;
use woke_loot::cats::{Cat, Kind, Mode};
use woke_loot::currency::{Currency, Eff, ItemEdit, STEP_NAMES};
use woke_loot::js;
use woke_loot::rows::Row;
use woke_loot::steps::{Stacks, fixed_of, pile_worth};

/// Who decides a row: the item itself, its section or All loot.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Layer { Item, Section, All }
pub fn layer(c: &Currency, cat: Cat, e: &ItemEdit, always: bool) -> Layer {
    let key = cat.as_str();
    if e.mult.is_some() || e.price.is_some() || e.look.is_some() || e.step.is_some() || always || e.min.is_some() { Layer::Item }
    else if c.cat_mode.contains_key(key) || c.mode(cat) != Mode::Auto || c.rulers.contains_key(key) || c.bias.contains_key(key) || c.off_by.contains_key(key) { Layer::Section }
    else { Layer::All }
}
fn step_names(steps: &[u8]) -> String { steps.iter().map(|n| STEP_NAMES[*n as usize]).collect::<Vec<_>>().join(if steps.len() == 2 { " and " } else { ", " }) }

/// A price bias held under the mouse, in %, on the item or its whole section.
#[derive(Debug, Clone, Copy, Default)]
pub struct Drag { pub pct: Option<f64>, pub section: bool }

#[derive(Debug, Clone)]
pub struct Answer {
    pub edit: ItemEdit,
    pub section: &'static str,
    /// Its section's mode, and what the item itself says: hide, by price or show.
    pub mode: Mode,
    pub says: Mode,
    pub fixed: Option<u8>,
    pub layer: Layer,
    pub normal_map: bool,
    pub item_pct: f64,
    pub sec_pct: f64,
    /// One of it without a bias, what the pile counts for with it, and the bias.
    pub base: f64,
    pub worth: f64,
    pub mult: f64,
    pub starts: [f64; 5],
    pub stacks: Stacks,
    pub off: Vec<u8>,
    pub floor_at: f64,
    /// The step it shows at (0 hides), and the one its worth reaches, turned off or not.
    pub shown: u8,
    pub pile_step: u8,
    pub faint: bool,
    pub off_who: &'static str,
    pub verdict: String,
    pub why: String,
    pub decides: String,
}
impl Answer {
    fn raw_step(&self, v: f64) -> u8 { (1..=5u8).rev().find(|s| v >= self.starts[*s as usize - 1]).unwrap_or(0) }
    /// The step a worth gets by price alone; a step turned off hides it.
    pub fn step_at(&self, v: f64) -> u8 { if v < self.floor_at { 0 } else { Some(self.raw_step(v)).filter(|s| !self.off.contains(s)).unwrap_or(0) } }
}

/// `n`: the pile it answers for. `r`: the row with your edits on it.
pub fn answer(eff: &Eff, rates: &Rates, r: &Row, n: f64, drag: Drag) -> Answer {
    let (c, cat, kind, poe2) = (eff.c, r.cat, r.cat.kind(), rates.poe2);
    let edit = c.items.get(&r.name).cloned().unwrap_or_default();
    let e = &edit;
    let mode = c.mode(cat);
    let fixed = fixed_of(r, e, mode);
    // A step set by hand (1 to 5) is Always show at that step.
    let says = if e.step == Some(0) || fixed == Some(0) { Mode::Off } else if (e.supply == Some(1.) && e.step.is_none()) || e.step.is_some() || fixed.is_some() { Mode::Always } else { Mode::Auto };
    let normal_map = cat == Cat::Mapnormal;
    // A normal map's price takes no bias, but for one held at an older price.
    let own_mult = if normal_map && (e.price.is_some() || r.held.is_none()) { 1. } else { e.mult.unwrap_or(1.) };
    let base = e.price.unwrap_or(r.chaos / own_mult);
    let (item_pct, sec_pct) = (js::round(e.mult.unwrap_or(1.) * 100.), edit::bias(c, cat));
    let mult = match drag.pct { Some(p) if drag.section => item_pct / 100. * p / sec_pct, Some(p) => p / 100., None => item_pct / 100. };
    let starts = eff.starts(cat);
    let section = names::sections(kind, poe2).and_then(|s| s.iter().find(|s| s.cat == cat)).map_or("Other", |s| s.name);
    let (stacks, off) = (eff.stacks(r), eff.off_steps(r));
    let mut a = Answer {
        section, mode, says, fixed, layer: layer(c, cat, e, says == Mode::Always), normal_map, item_pct, sec_pct, base, mult, starts, stacks,
        worth: pile_worth(base * mult, r.full, n.min(r.full).max(1.), eff.from[1]),
        floor_at: if r.kind == "gold" { 0. } else { starts[0] * if poe2 { r.slots().sqrt() } else { r.slots() } },
        off_who: if c.off_by.contains_key(cat.as_str()) { section } else if c.off_by.contains_key(kind.as_str()) { names::page_name(kind) } else { "All loot" },
        faint: eff.faint() && !eff.forced_hidden(r), shown: 0, pile_step: 0, verdict: String::new(), why: String::new(), decides: String::new(), off, edit: ItemEdit::default(),
    };
    let dragging = drag.pct.is_some();
    a.shown = if dragging && says == Mode::Auto && mode != Mode::Off && e.step.is_none() { a.step_at(a.worth) } else { eff.step_of(r, n) };
    a.pile_step = if dragging { a.raw_step(a.worth) } else { (1..=5u8).rev().find(|s| a.stacks[*s as usize - 1].is_some_and(|k| n >= k)).unwrap_or(0) };
    let sec_hides = mode == Mode::Off && a.stacks.iter().all(Option::is_none);
    let (s, named) = (a.shown, STEP_NAMES[a.shown as usize]);
    let text = |v: f64| rates.text(v, None);

    a.verdict = if normal_map { if s > 0 { "Shows" } else { "Hidden" }.into() }
        else if says == Mode::Off || sec_hides { "Hidden".into() }
        else if s > 0 { format!("Shows · {named}") }
        else if a.pile_step == 0 && a.faint { "Faint".into() } else { "Hidden".into() };
    // A normal map the Maps slider hides, not its own switch or price.
    let under_slider = normal_map && e.step.is_none() && c.map_normal != Some(Mode::Auto) && !eff.map_on(&r.name);
    a.why = {
        let reached = a.raw_step(a.worth);
        let counts = format!("Counts {}{}", text(a.worth), if mult != 1. || sec_pct != 100. { " with bias" } else { "" });
        let start = eff.start.is_some() && r.kind != "gold" && matches!(kind, Kind::Currency | Kind::Fragments);
        if says == Mode::Off { "Always hide".into() } else if sec_hides { format!("{section}: Always hide") }
        else if fixed.is_some() { if s > 0 { format!("Set step: {named} (no price can judge it)") } else { String::new() } }
        else if e.step.is_some() { if s > 0 { format!("Set to {named}") } else { String::new() } }
        else if s > 0 && (reached == 0 || a.off.contains(&reached)) { format!("{}: at least {named}", if start { "League start" } else { "Always show" }) }
        else if s > 0 { format!("{counts} → {named}") }
        else if a.pile_step > 0 { format!("{counts} → {}, which {} turns off", STEP_NAMES[a.pile_step as usize], a.off_who) }
        else if under_slider {
            let from = eff.map_from();
            let what = if poe2 { "Waystones" } else { "Normal maps" };
            if from > 16 { format!("{what} are all hidden") } else { format!("{what} show from tier {from}") }
        }
        else if eff.forced_hidden(r) { "Hidden unless you turn it on".into() }
        else {
            // Clears Small's price, but not what its size, or a card or unique, needs.
            let least = eff.kind_min(cat);
            let over = if reached == 0 { 0. } else { a.floor_at.max(least) };
            let need = if over <= a.worth { format!("Small ({})", text(starts[0])) }
                else if over == least { format!("the {} {} needs at this Strictness", text(least), if kind == Kind::Uniques { "a unique" } else { "a card" }) }
                else { format!("Small for its size ({})", text(over)) };
            format!("{counts}, under {need}{}", if a.faint { ": faint" } else { "" })
        }
    };
    a.decides = if under_slider { format!("the {} slider", if poe2 { "Waystones" } else { "Maps" }) } else { match a.layer {
        Layer::Item => {
            let bits: Vec<String> = [
                (says == Mode::Always && e.supply == Some(1.)).then(|| "Always show".into()), e.price.map(|v| format!("your {} price", text(v))), e.mult.map(|_| format!("your {}% bias", js::num(item_pct))),
                e.step.map(|s| if s == 0 { "Always hide".into() } else { format!("set to {}", STEP_NAMES[s as usize]) }), e.min.map(|_| "Collecting".into()),
                e.supply.filter(|n| *n > 1.).map(|n| format!("always from a stack of {}", js::num(n))), e.look.as_ref().map(|_| "a custom look".into()),
            ].into_iter().flatten().collect();
            format!("{} ({})", r.name, if bits.is_empty() { "your settings".into() } else { bits.join(", ") })
        }
        Layer::Section => {
            let bits: Vec<String> = [
                match mode { Mode::Auto => None, Mode::Off => Some("Always hide".into()), Mode::Always => Some("Always show".into()) }, c.rulers.contains_key(cat.as_str()).then(|| "custom step prices".into()),
                c.bias.contains_key(cat.as_str()).then(|| format!("a {}% bias", js::num(sec_pct))), c.off_by.get(cat.as_str()).filter(|l| !l.is_empty()).map(|l| format!("{} off", step_names(l))),
            ].into_iter().flatten().collect();
            format!("{section} ({})", if bits.is_empty() { "custom settings".into() } else { bits.join(", ") })
        }
        Layer::All => if s == 0 && !a.off.is_empty() { format!("{} ({} off)", a.off_who, step_names(&a.off)) } else { "All loot".into() },
    } };
    a.edit = edit;
    a
}

#[cfg(test)]
mod tests {
    use super::*;
    use woke_loot::tuning::Game;
    #[test]
    fn who_decides() {
        let mut c = Currency::defaults(Game::Poe1);
        let plain = ItemEdit::default();
        assert_eq!(layer(&c, Cat::Orbs, &plain, false), Layer::All);
        assert_eq!(layer(&c, Cat::Orbs, &ItemEdit { mult: Some(1.5), ..Default::default() }, false), Layer::Item);
        assert_eq!(layer(&c, Cat::Orbs, &plain, true), Layer::Item);
        edit::set_bias(&mut c, Cat::Orbs, 120.);
        assert_eq!(layer(&c, Cat::Orbs, &plain, false), Layer::Section);
    }
    #[test]
    fn steps_in_words() { assert_eq!((step_names(&[1, 2]).as_str(), step_names(&[1, 2, 3]).as_str()), ("Small and Normal", "Small, Normal, Decent")) }
}
