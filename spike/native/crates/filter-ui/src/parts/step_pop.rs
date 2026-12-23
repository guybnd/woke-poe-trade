//! A step's settings, under its name on the ruler (StepPopover.vue).
use super::bits::{COLOURS, NONE, SHAPES, control, game_colour, glyph, icon_button, switch, toggle};
use super::label::{NAMED, PACK, label, numbered, sound_name};
use super::number::number;
use super::popup::Popups;
use super::ruler::{RulerOpts, eye_does, size_of, step_look};
use super::slider::{Range, bias, slider};
use super::{On, on};
use crate::edit::{self, Do, Ruler, Scope};
use crate::model::Filter;
use crate::names;
use crate::price::{Label, round};
use gpui::{AnyElement, App, Div, Entity, SharedString, Window, div, prelude::*, px};
use woke_loot::Str;
use woke_loot::currency::{Currency, STEP_NAMES};
use woke_loot::js;
use woke_loot::look::{cat_colour, full};
use woke_loot::style::{Effect, Icon, Patch, Sound};
use woke_ui::theme::*;
use woke_ui::widgets::tip;

const SIZES: [(&str, f64, &str); 3] = [("S", 2., "Small"), ("M", 1., "Medium"), ("L", 0., "Large")];
fn size_word(v: f64) -> &'static str { SIZES.iter().find(|s| s.1 == v).map_or("", |s| s.0) }
#[derive(Clone, Copy, PartialEq)]
enum Fold { None, Bias, Sound, Beam, Icon }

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
    let own_cat = matches!(o.scope, Scope::Section(_));
    let own_bias = match o.scope { Scope::Section(c) => Some(edit::bias(&cur, c)), _ => None };
    let open = *fold.read(cx);
    let flip = |to: Fold| { let fold = fold.clone(); move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| fold.update(cx, |x, cx| { *x = if *x == to { Fold::None } else { to }; cx.notify() }) };
    let put = { let act = act.clone(); on(move |p: Patch, w, cx| act(Do::StepLook(s, Some(p)), w, cx)) };
    let built_words = format!("size {}, sound {}, beam {}, map icon {}", js::num(size_of(&built)),
        built.sound.as_ref().and_then(|x| x.as_ref()).map_or("none".into(), |x| format!("{} {}", sound_name(&x.id), js::num(x.volume))),
        built.effect.as_ref().and_then(|x| x.as_ref()).map_or("none", |e| if e.temp { "on drop" } else { "on" }),
        built.icon.as_ref().and_then(|x| x.as_ref()).map_or("none", |i| SIZES.iter().find(|z| z.1 == i.size).map_or("", |z| z.2)));

    let main_switch = if s == 0 {
        let act = act.clone();
        Some(switch("faint", cur.faint.on).tooltip(tip(if cur.faint.on && !faint_now { "Faint: on, not at this Strictness" } else { "Faint: piles under the line, small and see-through" })).on_click(move |_, w, cx| act(Do::Faint(!cur.faint.on), w, cx)))
    } else if s < 5 {
        let (act, what) = (act.clone(), eye_does(&r, s));
        Some(switch("on", is_on).tooltip(tip(if is_on { format!("{name}: on · click to turn off") } else { format!("{name}: off · click to turn on") })).on_click(move |_, w, cx| act(what.clone(), w, cx)))
    } else { None };
    let sample = o.samples[s as usize].clone().unwrap_or_else(|| name.into());
    let top = div().flex().flex_wrap().items_center().gap(px(7.)).children(main_switch)
        .child(div().max_w(px(208.)).overflow_hidden().child(label(sample, &look, 0.85, false)))
        .child(div().label(MD).text_color(GOLD_HI).whitespace_nowrap().child(format!("{head}{name}")))
        .when(custom, |d| d.child(div().id("custom").flex().items_center().gap(px(4.)).px(px(6.)).border_1().border_color(ACCENT).rounded(px(2.)).label(XS).text_color(GOLD_HI)
            .child(div().size(px(6.)).rounded_full().bg(GOLD_HI)).child("Custom").tooltip(tip(format!("Built-in: {built_words}. The look is {name}'s for every section")))))
        .when_some(own_bias, |d, b| d.child(control("bias").cursor_pointer().when(b != 100., |d| d.border_color(ACCENT).text_color(GOLD_HI)).when(open == Fold::Bias, |d| d.border_color(FRAME))
            .tooltip(tip(format!("Price bias for every item in {}: {}%", o.name.clone().unwrap_or_default(), js::num(b)))).child(icon('\u{f337}', XS)).child("Price bias").child(div().text_color(GOLD_HI).child(format!("{}%", js::num(b)))).on_click(flip(Fold::Bias))))
        .child(div().flex_1())
        .when(s > 0, |d| {
            let act = act.clone();
            d.child(icon_button("back", '\u{f0e2}', if custom { format!("{name} back to built-in, every section: {built_words}") } else { "Same as built-in".into() })
                .when(!custom, |d| d.opacity(0.35)).when(custom, |d| d.on_click(move |_, w, cx| act(Do::StepLook(s, None), w, cx))))
        })
        .child({ let popups = popups.clone(); icon_button("close", '\u{f00d}', "Close (Esc)").on_click(move |_, _, cx| popups.update(cx, |p, cx| p.close(cx))) });

    let mut rows: Vec<AnyElement> = vec![top.into_any_element()];
    let box_ = || div().flex().flex_col().gap(px(6.)).p(px(6.)).bg(c(0x100c08)).border_1().border_color(FRAME).rounded(px(2.));
    if let Some(b) = own_bias.filter(|_| open == Fold::Bias) {
        let act = act.clone();
        rows.push(box_().child(bias("step-bias", "Price bias", b, false, on(move |n, w, cx| act(Do::Bias(n), w, cx)), window, cx)).into_any_element());
    }
    if s == 0 {
        let until = [1., 1.25, 1.55, 1.95, 2.45, 99.];
        rows.push(div().flex().flex_wrap().items_center().gap(px(6.)).num(XS).when(!cur.faint.on, |d| d.text_color(FAINT)).child("while Strictness is under").children(until.map(|v| {
            let act = act.clone();
            pick(SharedString::from(format!("until-{v}")), if v >= 99. { "always".into() } else { format!("×{v:.2}") }, (cur.faint.until - v).abs() < 0.13).on_click(move |_, w, cx| act(Do::FaintUntil(v), w, cx))
        })).into_any_element());
        return frame(rows);
    }

    // From, size, and the three parts with a switch each.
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
            .child(div().text_color(if moved { c(0xffe196) } else { GOLD_HI }).child(number("step-from", n, set, window, cx))).when(!gold, |d| d.child(unit.as_str()))
            .when(moved, |d| d.child(div().id("was").line_through().text_color(FAINT).cursor_pointer().hover(|s| s.text_color(FG)).child(js::num(was_n).to_string())
                .tooltip(tip(format!("{}: {}{}. Click to go back", o.built_in, js::num(was_n), if gold { "" } else { unit.as_str() }))).on_click(move |_, w, cx| back(Do::Start(i, was), w, cx))))
    };
    let (size, track) = slider("step-size", size_of(&look), Range { min: 18., max: 45., step: 1. }, false, { let put = put.clone(); on(move |n, w, cx| put(Patch { font_size: Some(n), ..Patch::default() }, w, cx)) }, window, cx);
    let (sound, beam, mark) = (look.sound.clone().flatten(), look.effect.clone().flatten(), look.icon.clone().flatten());
    let part = |id: &'static str, to: Fold, is_on: bool, sign: char, word: &'static str, now: String, next: Patch| {
        let put = put.clone();
        control(id).px(px(4.)).when(open == to, |d| d.border_color(FRAME)).when(!is_on, |d| d.text_color(FAINT))
            .child(switch("switch", is_on).on_click(move |_, w, cx| put(next.clone(), w, cx)))
            .child(div().id("open").flex().items_center().gap(px(5.)).cursor_pointer().on_click(flip(to)).child(icon(sign, XS)).child(word)
                .child(div().text_color(if is_on { GOLD_HI } else { FAINT }).child(now))
                .when(to == Fold::Icon, |d| d.children(mark.as_ref().map(|m| div().text_color(game_colour(&m.color)).child(glyph(&m.shape)))))
                .child(icon('\u{f0d7}', XS).opacity(0.6)))
    };
    let of_cat = cat_colour(o.cat, &cur);
    let next_sound = if sound.is_some() { None } else { Some(built.sound.clone().flatten().unwrap_or(Sound { id: "2".into(), volume: 300. })) };
    let next_beam = if beam.is_some() { None } else { Some(built.effect.clone().flatten().unwrap_or(Effect { color: of_cat.color.clone(), temp: false })) };
    let next_mark = if mark.is_some() { None } else { Some(built.icon.clone().flatten().unwrap_or(Icon { size: 1., color: of_cat.color.clone(), shape: of_cat.shape.clone() })) };
    let mut chips = div().flex().flex_wrap().items_center().gap(px(6.)).child(from)
        .child(control("size").tooltip(tip(format!("Text size on the ground. Size, sound, beam and map icon are {name}'s for every section"))).child(icon('\u{f034}', XS)).child("Size").child(div().flex().w(px(70.)).child(track)).child(div().text_color(GOLD_HI).child(js::num(size).to_string())));
    if !gold { chips = chips.child(part("sound", Fold::Sound, sound.is_some(), '\u{f028}', "Sound", sound.as_ref().map_or("none".into(), |x| sound_name(&x.id)), Patch { sound: Some(next_sound), ..Patch::default() })) }
    chips = chips.child(part("beam", Fold::Beam, beam.is_some(), '\u{f30c}', "Beam", beam.as_ref().map_or("none".into(), |e| format!("{}{}", e.color.to_lowercase(), if e.temp { ", on drop" } else { "" })), Patch { effect: Some(next_beam), ..Patch::default() }))
        .child(part("icon", Fold::Icon, mark.is_some(), '\u{f3c5}', "Map icon", mark.as_ref().map_or("none".into(), |i| size_word(i.size).into()), Patch { icon: Some(next_mark), ..Patch::default() }));
    rows.push(chips.into_any_element());

    let line = |word: &'static str| div().flex().flex_wrap().items_center().gap(px(4.)).child(div().w(px(40.)).num(XS).text_color(DIM).child(word));
    let inks = |word: &'static str, act: &On<Do>| line(word).children(COLOURS.iter().map(|(n, ink)| { let act = act.clone(); pick(*n, "●".into(), *of_cat.color == **n).text_color(*ink).tooltip(tip(*n)).on_click(move |_, w, cx| act(Do::Colour(n), w, cx)) }));
    match open {
        Fold::Sound if !gold => {
            let volume = sound.as_ref().map_or(300., |x| x.volume);
            let one = |id: SharedString, words: String, to: Option<&str>| {
                let (put, to) = (put.clone(), to.map(|id| Sound { id: Str::from(id), volume }));
                pick(id, words, sound.as_ref().map(|x| &*x.id) == to.as_ref().map(|x| &*x.id)).on_click(move |_, w, cx| put(Patch { sound: Some(to.clone()), ..Patch::default() }, w, cx))
            };
            let head = |t: &'static str| div().w_full().num(XS).text_color(DIM).child(t);
            let mut body = box_().child(div().id("sounds").flex().flex_wrap().gap(px(3.)).max_h(px(170.)).overflow_y_scroll().child(one("none".into(), "None".into(), None))
                .child(head("NeverSink's sound pack")).children(PACK.iter().map(|p| one(p.0.into(), p.1.into(), Some(p.0))))
                .child(head("Game sounds")).children((1..=16).map(|n| { let id = n.to_string(); one(id.clone().into(), numbered(&id), Some(&id)) })).children(NAMED.iter().map(|n| one((*n).into(), n.to_string(), Some(n)))));
            if let Some(x) = sound.clone() {
                let put = put.clone();
                let (now, track) = slider("volume", x.volume, Range { min: 0., max: 300., step: 10. }, false, on(move |v, w, cx| put(Patch { sound: Some(Some(Sound { volume: v, ..x.clone() })), ..Patch::default() }, w, cx)), window, cx);
                body = body.child(line("Volume").child(track).child(div().num(XS).text_color(GOLD_HI).child(js::num(now).to_string())));
            }
            rows.push(body.into_any_element());
        }
        Fold::Beam => {
            let temp = beam.as_ref().is_some_and(|e| e.temp);
            let (put, e) = (put.clone(), beam.clone().unwrap_or(Effect { color: "White".into(), temp }));
            rows.push(box_().when(own_cat && s != 5, |d| d.child(inks("Colour", &act)))
                .child(toggle("temp", temp, "Only on drop", on(move |v, w, cx| put(Patch { effect: Some(Some(Effect { temp: v, ..e.clone() })), ..Patch::default() }, w, cx))).num(XS).tooltip(tip("A temporary beam shows for a few seconds when the item drops")))
                .into_any_element());
        }
        Fold::Icon => {
            let cur = mark.clone().unwrap_or(Icon { size: 1., color: "White".into(), shape: "Circle".into() });
            rows.push(box_().when(own_cat && s != 5, |d| d
                    .child(line("Shape").children(SHAPES.iter().map(|(n, g)| { let act = act.clone(); pick(*n, g.to_string(), *of_cat.shape == **n).text_color(game_colour(&of_cat.color)).tooltip(tip(*n)).on_click(move |_, w, cx| act(Do::Shape(n), w, cx)) })))
                    .child(inks("Colour", &act)))
                .child(line("Size").children(SIZES.map(|(k, v, word)| { let (put, i) = (put.clone(), Icon { size: v, ..cur.clone() }); pick(k, k.into(), mark.as_ref().is_some_and(|m| m.size == v)).tooltip(tip(format!("{word} map icon"))).on_click(move |_, w, cx| put(Patch { icon: Some(Some(i.clone())), ..Patch::default() }, w, cx)) })))
                .into_any_element());
        }
        _ => {}
    }
    if !o.others.is_empty() {
        let art = |c: &woke_loot::cats::Cat| names::art(*c);
        let rest = o.others.iter().skip(3).map(art).collect::<Vec<_>>();
        rows.push(div().flex().flex_wrap().items_center().gap(px(6.)).pt(px(6.)).border_t_1().border_color(LINE)
            .children(o.others.iter().take(3).map(|x| label(art(x), &full(s, *x, &cur, None, None, false), 0.6, false)))
            .when(!rest.is_empty(), |d| d.child(div().id("more").num(XS).text_color(FAINT).child(format!("+{}", rest.len())).tooltip(tip(rest.join(", ")))))
            .into_any_element());
    }
    frame(rows)
}
fn frame(rows: Vec<AnyElement>) -> AnyElement {
    div().w(px(470.)).flex().flex_col().gap(px(7.)).px(px(10.)).py(px(8.)).bg(vertical(c(0x211a12), c(0x15110c))).border_1().border_color(FRAME).rounded(px(2.)).num(SM).text_color(FG)
        .shadow(vec![shadow(0., 0., 0., 1., c(0), false), shadow(0., 10., 28., 0., ca(0, 0.7), false)]).children(rows).into_any_element()
}
/// One of a row of small choices.
fn pick(id: impl Into<SharedString>, words: String, lit: bool) -> gpui::Stateful<Div> {
    div().id(id.into()).flex().items_center().justify_center().min_w(px(20.)).h(px(20.)).px(px(5.)).border_1().rounded(px(2.)).num(XS).cursor_pointer().hover(|s| s.bg(ca(0xffffff, 0.05)))
        .border_color(if lit { ACCENT } else { NONE }).text_color(if lit { GOLD_HI } else { FG }).child(words)
}
