//! A step's settings, under its name on the ruler (StepPopover.vue).
use woke_ui::places::Placed as _;
use super::bits::{NONE, control, icon_button, switch};
use super::label::{label, sound_name};
use super::number::lined;
use super::popup::Popups;
use super::ruler::{RulerOpts, eye_does, size_of, step_look};
use super::slider::bias;
use super::style_editor::{Edits, StyleEditor, style_editor};
use super::{On, on};
use crate::edit::{self, Do, Ruler, Scope};
use crate::model::Filter;
use crate::names;
use crate::price::{Label, round};
use gpui::{AnyElement, App, Div, Entity, SharedString, Window, div, prelude::*, px};
use woke_loot::currency::{Currency, STEP_NAMES};
use woke_loot::js;
use woke_loot::look::full;
use woke_loot::style::Patch;
use crate::look::*;
use woke_ui::widgets::tip;

const SIZES: [&str; 3] = ["Large", "Medium", "Small"];
#[derive(Clone, Copy, PartialEq)]
enum Fold { None, Bias }

pub fn step_pop(filter: &Entity<Filter>, popups: &Entity<Popups>, o: &RulerOpts, s: u8, window: &mut Window, cx: &mut App) -> AnyElement {
    let fold = window.use_keyed_state(SharedString::from(format!("fold-{s}")), cx, |_, _| Fold::None);
    let act: On<Do> = { let (f, scope) = (filter.clone(), o.scope); on(move |d, _, cx| f.update(cx, |f, cx| f.ruler_do(scope, d, cx))) };
    let f = filter.read(cx);
    let Some(eff) = f.eff() else { return div().into_any_element() };
    let r = Ruler::new(&eff, o.scope);
    let cur = f.currency().clone();
    let rates = f.rates();
    let look = step_look(f, o.cat, s);
    let faint_now = eff.faint();
    let plain = Currency { steps: Currency::defaults(f.game).steps, ..cur.clone() };
    let built = full(s.max(1), o.cat, &plain, None, None, false);
    let name = if s == 0 { "Faint" } else { STEP_NAMES[s as usize] };
    let head = o.name.as_ref().map(|n| format!("{n}: ")).unwrap_or_default();
    let is_on = !r.off.contains(&s);
    let custom = s > 0 && !cur.steps[s as usize].is_empty();
    let own_bias = match o.scope { Scope::Section(c) => Some(edit::bias(&cur, c)), _ => None };
    let open = *fold.read(cx);
    let flip = |to: Fold| { let fold = fold.clone(); move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| fold.update(cx, |x, cx| { *x = if *x == to { Fold::None } else { to }; cx.notify() }) };
    let put = { let act = act.clone(); on(move |p: Patch, w, cx| act(Do::StepLook(s, Some(p)), w, cx)) };
    let built_words = format!("size {}, sound {}, beam {}, map icon {}", js::num(size_of(&built)),
        built.sound.as_ref().and_then(|x| x.as_ref()).map_or("none".into(), |x| format!("{} {}", sound_name(&x.id), js::num(x.volume))),
        built.effect.as_ref().and_then(|x| x.as_ref()).map_or("none", |e| if e.temp { "on drop" } else { "on" }),
        built.icon.as_ref().and_then(|x| x.as_ref()).map_or("none", |i| SIZES.get(i.size as usize).copied().unwrap_or("")));

    let main_switch = if s == 0 {
        let act = act.clone();
        Some(switch("faint", cur.faint.on).tooltip(tip(if cur.faint.on && !faint_now { "Faint: on, not at this Strictness" } else { "Faint: piles under the line, small and see-through" })).on_click(move |_, w, cx| act(Do::Faint(!cur.faint.on), w, cx)))
    } else if s < 5 {
        let (act, what) = (act.clone(), eye_does(&r, s));
        Some(switch("on", is_on).tooltip(tip(if is_on { format!("{name}: on\n[[Click]] to turn off") } else { format!("{name}: off\n[[Click]] to turn on") })).on_click(move |_, w, cx| act(what.clone(), w, cx)))
    } else { None };
    let sample = o.samples[s as usize].clone().unwrap_or_else(|| name.into());
    let top = div().flex().flex_wrap().items_center().gap(px(7.)).children(main_switch)
        .child(div().max_w(px(208.)).overflow_hidden().child(label(sample, &look, 0.85, false)))
        .child(div().label(MD).text_color(GOLD_HI).whitespace_nowrap().child(format!("{head}{name}")))
        .when(custom, |d| d.child(div().placed("custom").flex().items_center().gap(px(4.)).px(px(6.)).border_1().border_color(ACCENT).rounded(px(2.)).label(XS).text_color(GOLD_HI)
            .child(div().size(px(6.)).rounded_full().bg(GOLD_HI)).child("Custom").tooltip(tip(format!("Built-in: {built_words}. The look is {name}'s for every section")))))
        .when_some(own_bias, |d, b| d.child(control("bias").cursor_pointer().when(b != 100., |d| d.border_color(ACCENT).text_color(GOLD_HI)).when(open == Fold::Bias, |d| d.border_color(FRAME))
            .tooltip(tip(format!("Price bias for every item in {}: {}%", o.name.clone().unwrap_or_default(), js::num(b)))).child(icon('\u{f337}', XS)).child("Price bias").child(div().text_color(GOLD_HI).child(format!("{}%", js::num(b)))).on_click(flip(Fold::Bias))))
        .child(div().flex_1())
        .when(s > 0, |d| {
            let act = act.clone();
            d.child(icon_button("back", '\u{f0e2}', if custom { format!("{name} back to built-in, every section: {built_words}") } else { "Same as built-in".into() })
                .when(!custom, |d| d.opacity(0.35)).when(custom, |d| d.on_click(move |_, w, cx| act(Do::StepLook(s, None), w, cx))))
        })
        .child({ let popups = popups.clone(); icon_button("close", '\u{f00d}', "Close\n[[Esc]]").on_click(move |_, _, cx| popups.update(cx, |p, cx| p.close(cx))) });

    let mut rows: Vec<AnyElement> = vec![top.into_any_element()];
    let box_ = || div().flex().flex_col().gap(px(6.)).p(px(6.)).bg(c(0x100c08)).border_1().border_color(FRAME).rounded(px(2.));
    if let Some(b) = own_bias.filter(|_| open == Fold::Bias) {
        let act = act.clone();
        rows.push(box_().child(bias("step-bias", "Price bias", b, false, on(move |n, w, cx| act(Do::Bias(n), w, cx)), window, cx)).into_any_element());
    }
    if s == 0 {
        let until = [1., 1.25, 1.55, 1.95, 2.45, 99.];
        rows.push(div().flex().flex_wrap().items_center().gap(px(6.)).body(XS).when(!cur.faint.on, |d| d.text_color(FAINT)).child("while Strictness is under").children(until.map(|v| {
            let act = act.clone();
            pick(SharedString::from(format!("until-{v}")), if v >= 99. { "always".into() } else { format!("×{v:.2}") }, (cur.faint.until - v).abs() < 0.13).on_click(move |_, w, cx| act(Do::FaintUntil(v), w, cx))
        })).into_any_element());
        return frame(rows);
    }

    let gold = r.is_gold();
    let (v, was) = (r.shown[s as usize - 1], r.built_in[s as usize - 1]);
    let (n, unit) = if gold { (v.round(), Label::C) } else { rates.ruler(v) };
    let was_n = if gold { was.round() } else { round(rates.to(was, unit)) };
    let moved = was_n != n;
    let unit_word = if gold { "gold" } else { unit.words() };
    let from = {
        let (act, back) = (act.clone(), act.clone());
        let i = s as usize - 1;
        let set = on(move |n: f64, w: &mut Window, cx: &mut App| act(Do::Start(i, if gold { n } else { rates.from(n, unit) }), w, cx));
        control("from").tooltip(tip(format!("{name} starts at this many {unit_word} (the ruler's handle)"))).child("From")
            .child(div().text_color(if moved { c(0xffe196) } else { GOLD_HI }).child(lined("step-from", woke_ui::text_input::show_number(n), n, set, window, cx))).when(!gold, |d| d.child(unit.as_str()))
            .when(moved, |d| d.child(div().placed("was").line_through().text_color(FAINT).cursor_pointer().hover(|s| s.text_color(FG)).child(js::num(was_n).to_string())
                .tooltip(tip(format!("{}: {}{}\n[[Click]] to go back", o.built_in, js::num(was_n), if gold { "" } else { unit.as_str() }))).on_click(move |_, w, cx| back(Do::Start(i, was), w, cx))))
    };
    rows.push(div().flex().child(from).into_any_element());
    let e = StyleEditor { base: built.clone(), no_sound: gold, ..StyleEditor::new(Edits::Step, format!("step-{s}"), name, look.clone()) };
    rows.push(style_editor(e, filter, popups, put, on(|_, _, _| ()), window, cx));
    if !o.others.is_empty() {
        let art = |c: &woke_loot::cats::Cat| names::art(*c);
        let rest = o.others.iter().skip(3).map(art).collect::<Vec<_>>();
        rows.push(div().flex().flex_wrap().items_center().gap(px(6.)).pt(px(6.)).border_t_1().border_color(LINE)
            .children(o.others.iter().take(3).map(|x| label(art(x), &full(s, *x, &cur, None, None, false), 0.6, false)))
            .when(!rest.is_empty(), |d| d.child(div().placed("more").body(XS).text_color(FAINT).child(format!("+{}", rest.len())).tooltip(tip(rest.join(", ")))))
            .into_any_element());
    }
    frame(rows)
}
fn frame(rows: Vec<AnyElement>) -> AnyElement {
    div().w(px(500.)).flex().flex_col().gap(px(7.)).px(px(10.)).py(px(8.)).bg(vertical(c(0x211a12), c(0x15110c))).border_1().border_color(FRAME).rounded(px(2.)).body(SM).text_color(FG)
        .shadow(vec![shadow(0., 0., 0., 1., c(0), false), shadow(0., 10., 28., 0., ca(0, 0.7), false)]).children(rows).into_any_element()
}
/// One of a row of small choices.
fn pick(id: impl Into<SharedString>, words: String, lit: bool) -> gpui::Stateful<Div> {
    div().placed(id.into()).flex().items_center().justify_center().min_w(px(20.)).h(woke_ui::look::tall(20.)).px(px(5.)).border_1().rounded(px(2.)).body(XS).cursor_pointer().hover(|s| s.bg(ca(0xffffff, 0.05)))
        .border_color(if lit { ACCENT } else { NONE }).text_color(if lit { GOLD_HI } else { FG }).child(words)
}
