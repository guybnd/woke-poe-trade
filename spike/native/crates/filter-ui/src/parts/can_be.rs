//! What a unique base can be (can-be.ts, CanBeList.vue): every unique on it
//! with its chance, price and step, and the average the filter prices it by.
use super::bits::info;
use super::item::{name_tip, picture};
use crate::look::*;
use crate::model::Filter;
use gpui::{AnyElement, App, Entity, SharedString, div, prelude::*, px};
use woke_loot::Str;
use woke_loot::currency::STEP_NAMES;
use woke_loot::economy::{DropUnique, drop_weight};
use woke_ui::widgets::tip;

const HELP: &str = "Every unique this base can drop as, with its chance, price and the step that price gets.\n- The base is priced by the average drop, shown between the rows at its price.\n- Untick a unique to leave it out of the average (a special drop you never see).\n- A chase unique is never in the average: the base shows in Chase uniques.\n- A boss-only unique is left out. Tick it while you farm that boss to count it in.";

#[derive(Debug, Clone, PartialEq)]
pub struct CanBe { pub of: Option<DropUnique>, pub chance: String, pub chaos: f64, pub step: usize }
/// `avg`: what the filter prices the base by. None in `of`: that average.
pub fn can_be(list: &[DropUnique], avg: f64, starts: &[f64; 5]) -> Vec<CanBe> {
    if list.iter().all(|u| u.no_drop) { return vec![] }
    let step = |v: f64| starts.iter().rposition(|s| v >= *s).map_or(0, |i| i + 1);
    let sum: f64 = list.iter().filter(|u| u.counted).map(|u| drop_weight(u.tier)).sum();
    let row = |u: &DropUnique| {
        let p = if sum > 0. && u.counted { drop_weight(u.tier) / sum * 100. } else { 0. };
        CanBe { chance: if p >= 10. { format!("{}%", p.round()) } else { format!("{}%", woke_loot::js::precision(p, 1)) }, chaos: u.chaos, step: step(u.chaos), of: Some(u.clone()) }
    };
    let (mut rest, mut drops): (Vec<&DropUnique>, Vec<&DropUnique>) = list.iter().partition(|u| u.no_drop);
    drops.sort_by(|a, b| b.chaos.total_cmp(&a.chaos));
    rest.sort_by(|a, b| b.boss.cmp(&a.boss).then(b.chaos.total_cmp(&a.chaos)));
    let one = drops.iter().filter(|u| u.counted).count() == 1;
    let mut out: Vec<CanBe> = drops.into_iter().map(row).collect();
    // One unique in the average is its own price.
    if !one {
        let at = out.iter().position(|u| u.chaos < avg).unwrap_or(out.len());
        out.insert(at, CanBe { of: None, chance: String::new(), chaos: avg, step: step(avg) });
    }
    out.extend(rest.into_iter().map(row));
    out
}

pub fn can_be_list(filter: &Entity<Filter>, rows: &[CanBe], cx: &App) -> AnyElement {
    let f = filter.read(cx);
    let rates = f.rates();
    let line = |id: SharedString, a: AnyElement, b: AnyElement, name: AnyElement, chance: AnyElement, price: String, step: &'static str| div().id(id).flex().items_center().gap(px(8.)).num(SM)
        .child(div().flex_none().w(px(14.)).child(a)).child(div().flex_none().w(px(28.)).child(b)).child(div().flex_1().min_w_0().truncate().child(name))
        .child(div().flex().flex_none().w(px(74.)).justify_end().child(chance)).child(div().flex().flex_none().w(px(62.)).justify_end().child(price)).child(div().flex_none().w(px(46.)).child(step));
    let none = || div().into_any_element();
    let head = line("head".into(), none(), none(), div().flex().gap(px(4.)).child("Can be").child(info("can-be-help", HELP)).into_any_element(), "Chance".into_any_element(), "Price".into(), "Step").text_color(FAINT);
    let all = rows.iter().map(|r| {
        let price = if r.chaos > 0. { rates.text(r.chaos, None) } else { "–".into() };
        let Some(u) = &r.of else {
            return line("average".into(), none(), none(), "Average".into_any_element(), none(), price, STEP_NAMES[r.step]).py(px(2.)).border_y_1().border_color(LINE).text_color(GOLD_HI).tooltip(tip("The average drop: what the filter prices the base by")).into_any_element();
        };
        let boss = u.boss || u.boss_in;
        let (word, says) = if u.no_drop && u.boss { ("boss only".to_string(), "Only a boss drops it, so it's left out of the average. Tick it while you farm that boss to count it in this base's price.") }
            else if u.no_drop { ("can't drop".into(), "Drops only from a special source, never at random, so it's not in the average") }
            else if u.boss_in { (r.chance.clone(), "A boss drop you count in while you farm that boss") }
            else if u.chase { ("chase".into(), "Chase (T0): never in the average, the base shows in Chase uniques") }
            else if u.out { ("left out".into(), "Left out of the average") } else { (r.chance.clone(), "Counted in the average") };
        let ticked = if u.no_drop { u.boss_in } else { !u.out };
        // Which list of yours a tick goes to; none where it can't change.
        let which = if u.no_drop && !u.boss { None } else if boss { Some(true) } else if u.chase && !u.out { None } else { Some(false) };
        let tick = if u.no_drop && !u.boss { none() } else {
            let (filter, name) = (filter.clone(), u.name.clone());
            div().id("tick").text_color(if which.is_some() { ACCENT } else { FAINT }).child(icon(if ticked { '\u{f14a}' } else { '\u{f0c8}' }, SM)).when_some(which, |d, bosses| d.cursor_pointer().on_click(move |_, _, cx| {
                let name: Str = name.clone();
                filter.update(cx, |f, cx| f.edit_currency(cx, |c| crate::gear::flip(if bosses { &mut c.boss_in } else { &mut c.not_avg }, name)));
            })).into_any_element()
        };
        let name = div().id("name").truncate().text_color(UNIQUE).child(u.name.to_string()).tooltip(name_tip(filter, u.name.to_string(), "unique", None)).into_any_element();
        let chance = div().id("chance").flex().items_center().gap(px(4.)).when(boss, |d| d.text_color(WARN).child(icon('\u{f54c}', XS))).child(word).tooltip(tip(says)).into_any_element();
        line(u.name.to_string().into(), tick, picture(f, &u.name, 28.), name, chance, price, if u.no_drop && !u.boss || r.chaos <= 0. { "" } else { STEP_NAMES[r.step] })
            .when(!u.counted, |d| d.opacity(0.6)).into_any_element()
    }).collect::<Vec<_>>();
    div().flex().flex_none().flex_col().gap(px(2.)).px(px(10.)).py(px(8.)).bg(PANEL_2).rounded(px(2.)).text_color(FG).child(head).children(all).into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn u(name: &str, chaos: f64, tier: u8) -> DropUnique { DropUnique { name: name.into(), chaos, tier: Some(tier), counted: true, chase: false, out: false, no_drop: false, boss: false, boss_in: false } }
    const STARTS: [f64; 5] = [1., 5., 20., 100., 500.];

    #[test]
    fn the_average_stands_at_its_price() {
        let all = can_be(&[u("Cheap", 1., 3), u("Dear", 50., 3), DropUnique { no_drop: true, counted: false, ..u("Never", 900., 0) }], 10., &STARTS);
        let names: Vec<&str> = all.iter().map(|r| r.of.as_ref().map_or("~", |u| u.name.as_str())).collect();
        assert_eq!(names, ["Dear", "~", "Cheap", "Never"]);
        assert_eq!((all[0].chance.as_str(), all[0].step, all[1].step), ("50%", 3, 2));
    }
    #[test]
    fn one_counted_is_its_own_price() {
        assert_eq!(can_be(&[u("Only", 5., 1)], 5., &STARTS).len(), 1);
        assert!(can_be(&[DropUnique { no_drop: true, ..u("Never", 9., 1) }], 5., &STARTS).is_empty());
    }
}
