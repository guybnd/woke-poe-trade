//! What a unique base can be (can-be.ts, CanBeList.vue): every unique on it with
//! its chance, price and the step that price gets, and the average the filter
//! prices the base by between them.
use woke_ui::places::Placed as _;
use super::PageCx;
use crate::look::*;
use crate::parts::bits::info;
use crate::parts::item::{name_tip, picture};
use crate::parts::on;
use crate::parts::tick::tick;
use crate::price::Rates;
use gpui::{AnyElement, App, Div, SharedString, Window, div, prelude::*, px};
use woke_loot::currency::STEP_NAMES;
use woke_loot::economy::{DropUnique, drop_weight};
use woke_loot::{Str, js};
use woke_ui::widgets::tip;

const HELP: &str = "Every unique this base can drop as, with its chance, price and the step that price gets.\n- The base is priced by the average drop, shown between the rows at its price.\n- Untick a unique to leave it out of the average (a special drop you never see).\n- A chase unique is never in the average: the base shows in Chase uniques.\n- A boss-only unique is left out. Tick it while you farm that boss to count it in.";

/// `of` None: the average.
#[derive(Debug, Clone, PartialEq)]
pub struct CanBe { pub of: Option<DropUnique>, pub chaos: f64, pub step: u8, pub chance: String }

/// `avg`: what the base is priced at, after its bias; `mult`: that bias, so each
/// unique's price reads the same way.
pub fn rows(list: &[DropUnique], avg: f64, mult: f64, step_at: impl Fn(f64) -> u8) -> Vec<CanBe> {
    if list.iter().all(|u| u.no_drop) { return vec![] }
    let sum: f64 = list.iter().filter(|u| u.counted).map(|u| drop_weight(u.tier)).sum();
    let row = |u: &DropUnique| {
        let p = if sum > 0. && u.counted { drop_weight(u.tier) / sum * 100. } else { 0. };
        let chance = if p >= 10. { js::round(p) } else { js::precision(p, 1) };
        CanBe { chaos: u.chaos * mult, step: step_at(u.chaos * mult), chance: format!("{}%", js::num(chance)), of: Some(u.clone()) }
    };
    let (mut rest, mut drops): (Vec<CanBe>, Vec<CanBe>) = list.iter().map(row).partition(|r| r.of.as_ref().is_some_and(|u| u.no_drop));
    drops.sort_by(|a, b| b.chaos.total_cmp(&a.chaos));
    rest.sort_by(|a, b| { let boss = |r: &CanBe| r.of.as_ref().is_some_and(|u| u.boss); boss(b).cmp(&boss(a)).then(b.chaos.total_cmp(&a.chaos)) });
    // One unique in the average is its own price: no line to repeat it.
    if list.iter().filter(|u| u.counted && !u.no_drop).count() != 1 {
        let at = drops.iter().position(|r| r.chaos < avg).unwrap_or(drops.len());
        drops.insert(at, CanBe { of: None, chaos: avg, step: step_at(avg), chance: String::new() });
    }
    drops.extend(rest);
    drops
}
/// Puts a name in the list, or takes it out; kept in order.
fn toggle(list: &mut Vec<Str>, name: &str) {
    if let Some(i) = list.iter().position(|n| n == name) { list.remove(i); } else { list.push(name.into()) }
    list.sort();
}

pub fn list(p: &PageCx, rows: Vec<CanBe>, rates: &Rates, _: &mut Window, cx: &mut App) -> AnyElement {
    let price = |v: f64| { let l = rates.label(v, None); let n = rates.to(v, l); format!("{}{}", js::num(if n >= 10. { js::round(n) } else { js::precision(n, 2) }), l.as_str()) };
    let boss_red = c(0xc4524a);
    // The tick, the art, the name, its chance, price and step.
    let line = |ticked: Option<AnyElement>, art: Option<AnyElement>, name: AnyElement, chance: AnyElement, price: AnyElement, step: AnyElement| -> Div {
        div().flex().items_center().gap(px(6.)).py(px(1.)).child(div().flex().flex_none().w(px(16.)).children(ticked)).child(div().flex().flex_none().w(px(28.)).children(art))
            .child(div().flex_1().min_w_0().child(name)).child(div().flex().flex_none().justify_end().min_w(px(64.)).num(XS).text_color(DIM).child(chance))
            .child(div().flex().flex_none().justify_end().w(px(44.)).num(XS).text_color(DIM).child(price)).child(div().flex_none().w(px(44.)).body(XS).text_color(FG).child(step))
    };
    let word = |s: &str| div().child(SharedString::from(s.to_string())).into_any_element();
    let head = line(None, None, div().flex().items_center().gap(px(4.)).body(XS).child("Can be").child(info("can-be-info", HELP)).into_any_element(), word("Chance"), word("Price"), word("Step")).text_color(FAINT);
    let lines: Vec<AnyElement> = rows.into_iter().enumerate().map(|(i, r)| {
        let Some(u) = r.of else {
            return line(None, None, div().placed("average").text_color(FG).child("Average").tooltip(tip("The average drop: what the filter prices the base by")).into_any_element(), word(""), word(&price(r.chaos)), word(STEP_NAMES[r.step as usize]))
                .border_t_1().border_b_1().border_dashed().border_color(LINE).into_any_element();
        };
        let boss = u.boss_in || (u.no_drop && u.boss);
        let ticked = if u.no_drop && !u.boss { None } else {
            let is_on = if boss { u.boss_in } else { !u.out };
            let set = (boss || !u.chase || u.out).then(|| {
                let (filter, name) = (p.filter.clone(), u.name.clone());
                on(move |_: bool, _: &mut Window, cx: &mut App| filter.update(cx, |f, cx| f.edit_currency(cx, |c| toggle(if boss { &mut c.boss_in } else { &mut c.not_avg }, &name))))
            });
            Some(tick("tick", is_on, set).into_any_element())
        };
        let says = if u.no_drop && u.boss { Some("Only a boss drops it, so it's left out of the average. Tick it while you farm that boss to count it in this base's price.") }
            else if u.no_drop { None }
            else if u.boss_in { Some("A boss drop you count in while you farm that boss") }
            else if u.chase { Some("Chase (T0): never in the average, the base shows in Chase uniques") }
            else if u.out { Some("Left out of the average") } else { Some("Counted in the average") };
        let skull = |words: &str| div().flex().items_center().gap(px(4.)).text_color(boss_red).child(icon('\u{f54c}', px(10.))).child(SharedString::from(words.to_string())).into_any_element();
        let chance = if u.no_drop && u.boss { skull("boss only") }
            else if u.no_drop { div().placed("cant").px(px(5.)).border_1().border_color(LINE).rounded(px(2.)).text_color(FAINT).child("can't drop").tooltip(tip("Drops only from a special source, never at random, so it's not in the average")).into_any_element() }
            else { let w = if u.chase { "chase" } else if u.out { "left out" } else { r.chance.as_str() }; if u.boss_in { skull(w) } else { word(w) } };
        let struck = !u.no_drop && !u.counted;
        let name = div().placed("name").truncate().text_color(if u.no_drop { DIM } else if struck { FAINT } else { c(0xaf6025) }).when(struck, |d| d.line_through()).child(SharedString::from(u.name.to_string()))
            .tooltip(name_tip(&p.filter, u.name.to_string(), "unique", None)).into_any_element();
        let has = !u.no_drop || r.chaos > 0.;
        let step = if has && (!u.no_drop || u.boss) { STEP_NAMES[r.step as usize] } else { "" };
        let el = line(ticked, Some(picture(p.filter.read(cx), &u.name, 28.)), name, chance, if has { word(&price(r.chaos)) } else { word("–") }, word(step));
        div().placed(i).child(el).when_some(says, |d, s| d.tooltip(tip(s))).into_any_element()
    }).collect();
    div().placed("can-be").flex().flex_col().gap(px(1.)).body(SM).child(head).children(lines).into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn unique(name: &str, chaos: f64, tier: u8) -> DropUnique { DropUnique { name: name.into(), chaos, tier: Some(tier), counted: true, chase: false, out: false, no_drop: false, boss: false, boss_in: false } }
    fn names(r: &[CanBe]) -> Vec<&str> { r.iter().map(|r| r.of.as_ref().map_or("avg", |u| u.name.as_str())).collect() }
    #[test]
    fn the_average_sits_at_its_price() {
        let boss = DropUnique { counted: false, no_drop: true, boss: true, ..unique("Boss", 500., 1) };
        let never = DropUnique { counted: false, no_drop: true, ..unique("Never", 900., 1) };
        let list = [unique("Cheap", 1., 5), never, unique("Dear", 40., 1), boss];
        let r = rows(&list, 5., 1., |v| if v >= 10. { 4 } else { 1 });
        assert_eq!(names(&r), ["Dear", "avg", "Cheap", "Boss", "Never"]);
        assert_eq!((r[0].chance.as_str(), r[2].chance.as_str()), ("3%", "97%"));
        assert_eq!((r[0].step, r[1].step), (4, 1));
        assert_eq!(names(&rows(&list, 5., 100., |_| 1)).len(), 5);
    }
    #[test]
    fn one_unique_needs_no_average() {
        assert_eq!(names(&rows(&[unique("Only", 4., 3)], 4., 1., |_| 1)), ["Only"]);
        assert!(rows(&[DropUnique { no_drop: true, counted: false, ..unique("Never", 4., 3) }], 4., 1., |_| 1).is_empty());
    }
    #[test]
    fn a_name_in_and_out() {
        let mut l = vec![Str::from("b")];
        toggle(&mut l, "a");
        assert_eq!(l, ["a", "b"]);
        toggle(&mut l, "b");
        assert_eq!(l, ["a"]);
    }
}
