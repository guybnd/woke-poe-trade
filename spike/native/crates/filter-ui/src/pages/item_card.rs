//! What opens under a clicked row: its section's or its own state, its price,
//! bias, stack floor and look (CurrencyCard.vue, in-row). The needle on its
//! ruler comes with the Alt + F card; here the bias is a slider.
use super::PageCx;
use crate::edit::{self, Show};
use crate::facts::price_tag;
use crate::names;
use crate::parts::bits::{Spot, empty, icon_button, info};
use crate::parts::item::picture;
use crate::parts::label::label;
use crate::parts::look_box::{LookBox, look_box, opener};
use crate::parts::number::shown;
use crate::parts::popup::{Entry, item, menu};
use crate::parts::slider::bias;
use crate::parts::state_chip::{Choice, MODES, state_chip};
use crate::parts::{On, on};
use crate::price::grouped;
use crate::look::*;
use gpui::{AnyElement, App, SharedString, Window, div, prelude::*, px};
use woke_loot::cats::Mode;
use woke_loot::currency::{ItemEdit, STEP_NAMES};
use woke_loot::js;
use woke_loot::look::full;
use woke_loot::rows::Row;
use woke_loot::steps::fixed_of;
use woke_loot::style::Patch;
use woke_ui::widgets::tip;

const fn at(step: u8, label: &'static str, says: &'static str) -> Choice<Show> { Choice { value: Show::At(step), label, says, ink: UP, sign: '\u{f06e}' } }
static ITEM: [Choice<Show>; 8] = [
    Choice { value: Show::Off, label: MODES[0].label, says: MODES[0].says, ink: DOWN, sign: MODES[0].sign },
    Choice { value: Show::Auto, label: MODES[1].label, says: MODES[1].says, ink: GOLD, sign: MODES[1].sign },
    Choice { value: Show::Always, label: MODES[2].label, says: MODES[2].says, ink: UP, sign: MODES[2].sign },
    at(1, "Always show · Small", "Always looks Small, whatever the price."), at(2, "Always show · Normal", "Always looks Normal, whatever the price."),
    at(3, "Always show · Decent", "Always looks Decent, whatever the price."), at(4, "Always show · Big", "Always looks Big, whatever the price."), at(5, "Always show · Tink", "Always looks Tink, whatever the price."),
];
const MODE_HELP: &str = "What this level does with the item:\n- **By price estimate**: its price picks the step on the ruler.\n- **Always show**: at least Small, whatever the price, or at a step you pick.\n- **Always hide**: never shows in maps.";
const PRICE_HELP: &str = "The price the filter uses: poe.ninja's, yours if you set one, or a guess when nobody lists it.\n- A stack counts for more than one, up to a full stack.\n- Click it to type your own; ↺ goes back.\n- The bias changes what it counts as.";

pub fn card(p: &PageCx, r: &Row, window: &mut Window, cx: &mut App) -> AnyElement {
    let sec_level = window.use_keyed_state(SharedString::from(format!("card-level-{}", r.name)), cx, |_, _| false);
    let look_open = window.use_keyed_state(SharedString::from(format!("card-look-{}", r.name)), cx, |_, _| false);
    let (by_sec, open) = (*sec_level.read(cx), *look_open.read(cx));
    let f = p.filter.read(cx);
    let Some(eff) = f.eff() else { return empty("").into_any_element() };
    let (st, off) = (eff.stacks(r), eff.off_steps(r));
    let (own, rates, poe2, coin) = (f.currency().clone(), f.rates(), f.poe2(), picture(f, &r.name, 20.));
    let c = &own;
    let (cat, name) = (r.cat, r.name.clone());
    let sec = names::sections(cat.kind(), poe2).and_then(|s| s.iter().find(|s| s.cat == cat)).map_or("Other", |s| s.name);
    let mode = c.mode(cat);
    let e = c.items.get(&name).cloned().unwrap_or_default();
    let fixed = fixed_of(r, &e, mode).is_some();
    // Every change of the item goes through here.
    let put = { let (filter, name) = (p.filter.clone(), name.clone()); move |change: &dyn Fn(&mut ItemEdit), cx: &mut App| filter.update(cx, |f, cx| f.edit_currency(cx, |c| { let mut e = c.items.get(&name).cloned().unwrap_or_default(); change(&mut e); edit::set_item(&mut c.items, &name, Some(e)) })) };

    let step = (1..=5u8).rev().find(|k| st[*k as usize - 1].is_some_and(|n| n <= 1.)).filter(|k| !off.contains(k)).unwrap_or(0);
    let look = |s: u8, own: bool| { let l = full(s.max(1), cat, c, r.conds.as_deref(), Some(&name), s == 0); match &e.look { Some(o) if own && s > 0 => l.under(o), _ => l } };

    let crumb = |id: &'static str, words: String, lit: bool, dot: bool| div().id(id).flex().items_center().gap(px(4.)).px(px(5.)).rounded(px(2.)).border_1().border_color(if lit { ACCENT } else { ca(0, 0.) }).text_color(if lit { GOLD_HI } else { DIM }).child(words).when(dot, |d| d.child(div().size(px(6.)).rounded_full().bg(ACCENT)));
    let to = |sec: bool| { let l = sec_level.clone(); move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| l.update(cx, |l, cx| { *l = sec; cx.notify() }) };
    let sec_custom = edit::is_custom(c, edit::Scope::Section(cat)) || c.cat_mode.contains_key(cat.as_str()) || c.cats.contains_key(cat.as_str());
    let path = div().flex().items_center().gap(px(5.)).num(XS)
        .child(div().id("all").flex().items_center().gap(px(4.)).text_color(FAINT).child(icon('\u{f023}', px(9.))).child("All loot").tooltip(tip("All loot: its steps and Strictness change on the Loot tab")))
        .child("›").child(div().text_color(FAINT).child(names::page_name(cat.kind()))).child("›")
        .child(crumb("sec", sec.into(), by_sec, sec_custom).cursor_pointer().tooltip(tip(format!("Change every item in {sec}{}", if sec_custom { " (Custom)" } else { "" }))).on_click(to(true))).child("›")
        .child(crumb("item", name.to_string(), !by_sec, e != ItemEdit::default()).cursor_pointer().tooltip(tip(format!("Change just {name}{}", if e != ItemEdit::default() { " (Custom)" } else { "" }))).on_click(to(false)));

    let chip = if by_sec {
        let filter = p.filter.clone();
        state_chip("show-sec", "Show it", Some(mode), &MODES, mode != cat.mode(), &p.popups, on(move |m, _, cx: &mut App| filter.update(cx, |f, cx| f.edit_currency(cx, |c| edit::set_mode(c, cat, m)))))
    } else {
        let now = edit::own_show(&e).unwrap_or(match mode { Mode::Off => Show::Off, Mode::Auto => Show::Auto, Mode::Always => Show::Always });
        let put = put.clone();
        state_chip("show-item", "Show it", Some(now), &ITEM, now != Show::Auto, &p.popups, on(move |to, _, cx: &mut App| put(&|e| edit::set_show(e, to, mode), cx)))
    };
    let verdict = if step > 0 { format!("Shows · {}", STEP_NAMES[step as usize]) } else { "Hidden".into() };
    let price = if fixed || (r.none && e.price.is_none()) { div().text_color(FAINT).child("no price").into_any_element() } else {
        let unit = rates.label(r.chaos, Some(&name));
        // Three figures to type over; left as they are they change nothing.
        let n = js::precision(rates.to(r.chaos, unit), 3);
        let set = put.clone();
        shown(format!("price-{name}"), format!("~{} each", rates.text(r.chaos, Some(&name))), n, on(move |v: f64, _, cx: &mut App| if v > 0. && v != n { let v = rates.from(v, unit).clamp(0.0001, 1e7); set(&|e| e.price = Some(v), cx) }), window, cx)
    };
    let from = if e.price.is_some() { "yours".into() } else if r.none { "not on poe.ninja".into() } else { price_tag(r, fixed, &rates).filter(|t| t != "est.").unwrap_or_else(|| if r.est { "a guess".into() } else { "poe.ninja".into() }) };
    let back = e.price.map(|_| { let put = put.clone(); div().id("price-back").text_color(ACCENT).cursor_pointer().child(if r.est { "↺ guess" } else { "↺ poe.ninja" }).on_click(move |_, _, cx| put(&|e| e.price = None, cx)) });
    let answer = div().flex().flex_wrap().items_center().gap(px(8.)).child(chip).child(info("mode", MODE_HELP)).child(label(name.to_string(), &look(step, true), 0.6, step == 0))
        .child(div().num(SM).semibold().text_color(if step > 0 { UP } else { DOWN }).child(verdict)).child(div().flex_1()).child(price).child(div().num(XS).text_color(FAINT).child(from)).children(back).child(info("price-help", PRICE_HELP));

    let spot = Spot::default();
    let floor = e.supply.filter(|n| *n > 1.);
    let floors = (r.full > 1.).then(|| {
        let (put, full) = (put.clone(), r.full);
        let draw = move |pop: &gpui::Entity<crate::parts::popup::Popups>| {
            let go = |n: Option<f64>| -> On<()> { let put = put.clone(); on(move |(), _: &mut Window, cx: &mut App| put(&|e| e.supply = n.or(e.supply.filter(|s| *s == 1.)), cx)) };
            let mut all = vec![Entry::Head("Always shows from".into()), item("Off", go(None)).checked(floor.is_none()).into()];
            all.extend(edit::floors(full).into_iter().map(|n| Entry::from(item(if n == full { format!("{} (a full stack)", grouped(n)) } else { format!("{}+", grouped(n)) }, go(Some(n))).checked(floor == Some(n)))));
            menu(pop, all)
        };
        let title = floor.map_or("Stack floor: off. Click to always show it from a stack size".to_string(), |n| format!("Always shows from {}: a stack this big shows as at least Small", grouped(n)));
        let mut b = icon_button("floor", '\u{f5fd}', title).relative().child(spot.mark()).when(floor.is_some(), |d| d.text_color(ACCENT).w(px(48.)).gap(px(4.)));
        if let Some(n) = floor { b = b.child(div().num(XS).child(format!("{}+", grouped(n)))) }
        b.on_click(opener(&spot, &p.popups, format!("floor-{name}"), draw))
    });
    let has_look = if by_sec { c.cats.contains_key(cat.as_str()) } else { e.look.is_some() };
    let who = if by_sec { sec.to_string() } else { name.to_string() };
    let palette = icon_button("look", '\u{f53f}', if has_look { format!("Custom look: {who} has its own look. Click to change it") } else { format!("Custom look: {who} looks like its step{}. Click to give it its own", if by_sec { "s" } else { "" }) })
        .when(has_look || open, |d| d.text_color(ACCENT)).on_click({ let l = look_open.clone(); move |_, _, cx| l.update(cx, |l, cx| { *l = !*l; cx.notify() }) });
    let pct = if by_sec { edit::bias(c, cat) } else { js::round(e.mult.unwrap_or(1.) * 100.) };
    let dead = c.rulers.contains_key(cat.as_str()) || (!by_sec && (e.step.is_some() || fixed || edit::own_show(&e).is_some_and(|s| s != Show::Auto)));
    let set_bias = { let (put, filter) = (put.clone(), p.filter.clone()); on(move |n: f64, _, cx: &mut App| if by_sec { filter.update(cx, |f, cx| f.edit_currency(cx, |c| edit::set_bias(c, cat, n))) } else { put(&|e| e.mult = (n != 100.).then_some(n / 100.), cx) }) };
    let reset = (e != ItemEdit::default()).then(|| { let put = put.clone(); icon_button("reset", '\u{f0e2}', "Let the price decide again: clears your Show it, price, price bias, stack floor and look").on_click(move |_, _, cx| put(&|e| *e = ItemEdit::default(), cx)) });

    let look_part = open.then(|| if by_sec {
        let mut plain = c.clone();
        plain.cats.shift_remove(cat.as_str());
        let base = full(2, cat, &plain, r.conds.as_deref(), Some(&name), false);
        (LookBox { id: format!("card-look-{}", cat.as_str()).into(), text: name.to_string().into(), base, own: c.cats.get(cat.as_str()).cloned(), after: Some(look(2, false)), scope: format!("every item in {sec}").into(), back_to: "the section's steps".into() }, { let filter = p.filter.clone(); on(move |to: Option<Patch>, _: &mut Window, cx: &mut App| filter.update(cx, |f, cx| f.edit_currency(cx, |c| edit::patch_look(c, cat, to.as_ref())))) })
    } else {
        (LookBox { id: format!("card-look-{name}").into(), text: name.to_string().into(), base: look(step, false), own: e.look.clone(), after: None, scope: format!("{name} only").into(), back_to: "its step's look".into() }, { let put = put.clone(); on(move |to: Option<Patch>, _: &mut Window, cx: &mut App| put(&|e| e.look = to.as_ref().map(|p| e.look.clone().unwrap_or_default().under(p)), cx)) })
    });
    let bias_row = div().flex().w(px(250.)).child(bias("card-bias", "Price bias", pct, dead, set_bias, window, cx));
    let look_part = look_part.map(|(b, set)| look_box(b, &p.popups, set, window, cx));
    div().ml(px(26.)).mt(px(2.)).mb(px(6.)).px(px(8.)).py(px(6.)).flex().flex_col().gap(px(6.)).border_l_2().border_color(ACCENT).bg(PANEL_2).num(SM).text_color(FG)
        .child(path).child(div().flex().items_center().gap(px(8.)).child(coin).child(div().flex_1().child(answer)))
        .child(div().flex().flex_wrap().items_center().gap(px(6.)).children(floors).child(palette).children(reset).child(div().flex_1()).child(div().num(XS).text_color(DIM).child("Price bias")).child(bias_row))
        .children(look_part).into_any_element()
}
