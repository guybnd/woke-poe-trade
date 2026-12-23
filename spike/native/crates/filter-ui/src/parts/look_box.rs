//! The look box: a label as it was and as it will be, with its size, colours,
//! sound, beam and map icon to change (LookBox.vue).
use super::bits::{COLOURS, NONE, SHAPES, Spot, css, game_colour, glyph, icon_button};
use super::label::{SIZE, label, numbered, sound_name};
use super::popup::{Entry, Popups, item, menu};
use super::slider::{Range, slider};
use super::{On, on};
use gpui::{AnyElement, App, Div, Entity, SharedString, Stateful, Window, div, prelude::*, px};
use woke_loot::Str;
use woke_loot::style::{Colour, Effect, Icon, Patch, Sound};
use crate::look::*;
use woke_ui::widgets::tip;

pub struct LookBox {
    pub id: SharedString,
    pub text: SharedString,
    /// Without your change, your change, and the look as it will really be when
    /// that isn't just the two together.
    pub base: Patch,
    pub own: Option<Patch>,
    pub after: Option<Patch>,
    /// "every item in Orbs", and what a reset goes back to.
    pub scope: SharedString,
    pub back_to: SharedString,
}
/// Colours to pick from: the game has no picker of its own here, so a small table.
const INKS: [u32; 24] = [
    0xffffff, 0xc8c8c8, 0x8888ff, 0xffff77, 0xaf6025, 0x1ba29b, 0xaa9e82, 0x4ae63a, 0xff0000, 0xff8000, 0xffd700, 0xe0453a,
    0x4bc35b, 0x4a7fe0, 0x4ad8e0, 0xf07ac8, 0xa45ae0, 0x9a6a3a, 0x7fb5d6, 0x5a4020, 0x2a1a00, 0x141414, 0x400000, 0x000000,
];

/// `set(None)`: back to what it was.
pub fn look_box(b: LookBox, popups: &Entity<Popups>, set: On<Option<Patch>>, window: &mut Window, cx: &mut App) -> AnyElement {
    let shown = b.after.clone().unwrap_or_else(|| b.base.clone().under(&b.own.clone().unwrap_or_default()));
    let changed = b.own.as_ref().is_some_and(|p| !p.is_empty());
    let put = { let set = set.clone(); on(move |p: Patch, w, cx| set(Some(p), w, cx)) };
    let size = shown.font_size.unwrap_or(SIZE);
    let (at, track) = slider(SharedString::from(format!("{}-size", b.id)), size, Range { min: 18., max: 45., step: 1. }, false, { let put = put.clone(); on(move |n, w, cx| put(Patch { font_size: Some(n), ..Patch::default() }, w, cx)) }, window, cx);
    let inks = [("Text", "Text colour", shown.text.clone()), ("Edge", "Edge colour", shown.border.clone().flatten()), ("Ground", "Ground colour", shown.background.clone())];
    let swatch = |(i, (short, title, now)): (usize, (&'static str, &'static str, Option<Colour>))| {
        let (spot, put) = (Spot::default(), put.clone());
        let opens = opener(&spot, popups, format!("{}-ink-{i}", b.id), move |pop| ink_table(pop, i, put.clone()));
        div().id(short).flex().items_center().gap(px(4.)).num(XS).text_color(DIM).cursor_pointer().tooltip(tip(title)).on_click(opens)
            .child(div().relative().w(px(20.)).h(px(18.)).border_1().border_color(LINE).bg(now.as_ref().map_or(NONE, css)).child(spot.mark())).child(short)
    };
    let chip = |id: &'static str, lit: bool| div().id(id).relative().flex().items_center().gap(px(5.)).px(px(7.)).py(px(1.)).border_1().rounded(px(2.)).num(XS).cursor_pointer().hover(|s| s.text_color(FG))
        .border_color(if lit { ACCENT } else { LINE }).text_color(if lit { FG } else { DIM });
    let ban = || icon('\u{f05e}', XS);
    let (sound, beam, mark) = (shown.sound.clone().flatten(), shown.effect.clone().flatten(), shown.icon.clone().flatten());
    let with = |d: Stateful<Div>, name: &str, make: Box<dyn Fn(&Entity<Popups>) -> AnyElement>| {
        let spot = Spot::default();
        d.child(spot.mark()).on_click(opener(&spot, popups, format!("{}-{name}", b.id), move |pop| make(pop)))
    };
    let sounds = { let (put, sound) = (put.clone(), sound.clone()); Box::new(move |pop: &Entity<Popups>| sound_menu(pop, &sound, put.clone())) };
    let beams = { let (put, beam) = (put.clone(), beam.clone()); Box::new(move |pop: &Entity<Popups>| beam_menu(pop, &beam, put.clone())) };
    let marks = { let (put, mark) = (put.clone(), mark.clone()); Box::new(move |pop: &Entity<Popups>| icon_menu(pop, &mark, put.clone())) };
    div().flex().flex_col().gap(px(6.)).px(px(8.)).py(px(6.)).border_1().border_color(ACCENT).rounded(px(2.)).bg(PANEL_2)
        .child(div().flex().items_center().gap(px(8.))
            .child(label(b.text.clone(), &b.base, 0.6, false)).child(icon('\u{f061}', XS).text_color(FAINT)).child(label(b.text.clone(), &shown, 0.6, false))
            .child(div().flex_1()).child(div().num(XS).text_color(FAINT).child(b.scope.clone()))
            .child(icon_button("reset", '\u{f0e2}', format!("Back to {}", b.back_to)).when(!changed, |d| d.opacity(0.35)).when(changed, |d| d.on_click(move |_, w, cx| set(None, w, cx)))))
        .child(div().flex().flex_wrap().items_center().gap_x(px(12.)).gap_y(px(6.))
            .child(div().id("size").flex().items_center().gap(px(4.)).num(XS).text_color(DIM).tooltip(tip("Text size")).child(icon('\u{f034}', XS)).child(div().flex().w(px(112.)).child(track)).child(woke_loot::js::num(at).to_string()))
            .children(inks.into_iter().enumerate().map(swatch)))
        .child(div().flex().flex_wrap().items_center().gap_x(px(12.)).gap_y(px(6.))
            .child(with(chip("sound", sound.is_some()), "sound", sounds).child(icon('\u{f028}', XS)).child(sound.as_ref().map_or("None".into(), |s| sound_name(&s.id)))
                .tooltip(tip(sound.as_ref().map_or("Sound: none".into(), |s| format!("Sound: {}", sound_name(&s.id))))))
            .child(with(chip("beam", beam.is_some()), "beam", beams).child(beam.as_ref().map_or_else(|| ban().into_any_element(), |e| div().w(px(4.)).h(px(12.)).bg(game_colour(&e.color)).into_any_element())).child("Beam")
                .tooltip(tip(beam.as_ref().map_or("Beam: none".into(), |e| format!("Beam: {}", e.color)))))
            .child(with(chip("icon", mark.is_some()), "icon", marks).child(mark.as_ref().map_or_else(|| ban().into_any_element(), |m| div().text_color(game_colour(&m.color)).child(glyph(&m.shape)).into_any_element())).child("Map icon")
                .tooltip(tip(mark.as_ref().map_or("Map icon: none".into(), |m| format!("Map icon: {} {}", m.color, m.shape))))))
        .into_any_element()
}

/// Opens a popup under `spot` on a click.
pub fn opener(spot: &Spot, popups: &Entity<Popups>, id: String, draw: impl Fn(&Entity<Popups>) -> AnyElement + 'static) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static {
    let (spot, popups, draw) = (spot.clone(), popups.clone(), std::rc::Rc::new(draw));
    move |_, _, cx| {
        cx.stop_propagation();
        let (draw, inner) = (draw.clone(), popups.clone());
        popups.update(cx, |p, cx| p.toggle(id.clone(), spot.under(), cx, move |_, _| draw(&inner)));
    }
}
/// `which`: 0 the text, 1 the edge, 2 the ground.
pub fn ink_table(pop: &Entity<Popups>, which: usize, put: On<Patch>) -> AnyElement {
    div().w(px(186.)).p(px(6.)).flex().flex_wrap().gap(px(4.)).bg(BEVEL).border_1().border_color(FRAME).rounded(px(2.)).children(INKS.iter().enumerate().map(|(i, hex)| {
        let (pop, put, hex) = (pop.clone(), put.clone(), *hex);
        div().id(i).size(px(18.)).bg(c(hex)).border_1().border_color(LINE_STRONG).cursor_pointer().hover(|s| s.border_color(GOLD_HI)).on_click(move |_, w, cx| {
            let ink = Colour::new([(hex >> 16) as f64, (hex >> 8 & 255) as f64, (hex & 255) as f64], 255.);
            pop.update(cx, |p, cx| p.close(cx));
            put(match which { 0 => Patch { text: Some(ink), ..Patch::default() }, 1 => Patch { border: Some(Some(ink)), ..Patch::default() }, _ => Patch { background: Some(ink), ..Patch::default() } }, w, cx);
        })
    })).into_any_element()
}
pub fn sound_menu(pop: &Entity<Popups>, now: &Option<Sound>, put: On<Patch>) -> AnyElement {
    let volume = now.as_ref().map_or(300., |s| s.volume);
    let pick = |s: Option<Sound>| { let put = put.clone(); on(move |(), w: &mut Window, cx: &mut App| put(Patch { sound: Some(s.clone()), ..Patch::default() }, w, cx)) };
    let mut out: Vec<Entry> = vec![item("None", pick(None)).checked(now.is_none()).into()];
    out.extend((1..=16).map(|n| { let id = n.to_string(); item(numbered(&id), pick(Some(Sound { id: Str::from(id.as_str()), volume }))).checked(now.as_ref().is_some_and(|s| *s.id == *id)).into() }));
    menu(pop, out)
}
fn beam_menu(pop: &Entity<Popups>, now: &Option<Effect>, put: On<Patch>) -> AnyElement {
    let temp = now.as_ref().is_some_and(|e| e.temp);
    let pick = |e: Option<Effect>| { let put = put.clone(); on(move |(), w: &mut Window, cx: &mut App| put(Patch { effect: Some(e.clone()), ..Patch::default() }, w, cx)) };
    let mut out: Vec<Entry> = vec![item("None", pick(None)).checked(now.is_none()).into()];
    out.extend(COLOURS.iter().map(|(n, ink)| item(*n, pick(Some(Effect { color: Str::from(*n), temp }))).ink(*ink).checked(now.as_ref().is_some_and(|e| *e.color == **n)).into()));
    menu(pop, out)
}
fn icon_menu(pop: &Entity<Popups>, now: &Option<Icon>, put: On<Patch>) -> AnyElement {
    let cur = now.clone().unwrap_or(Icon { size: 1., color: "White".into(), shape: "Circle".into() });
    let pick = |i: Option<Icon>| { let put = put.clone(); on(move |(), w: &mut Window, cx: &mut App| put(Patch { icon: Some(i.clone()), ..Patch::default() }, w, cx)) };
    let mut out: Vec<Entry> = vec![item("None", pick(None)).checked(now.is_none()).into(), Entry::Line, Entry::Head("Colour".into())];
    out.extend(COLOURS.iter().map(|(n, ink)| item(*n, pick(Some(Icon { color: Str::from(*n), ..cur.clone() }))).ink(*ink).checked(now.as_ref().is_some_and(|i| *i.color == **n)).into()));
    out.extend([Entry::Line, Entry::Head("Shape".into())]);
    out.extend(SHAPES.iter().map(|(n, g)| item(format!("{g} {n}"), pick(Some(Icon { shape: Str::from(*n), ..cur.clone() }))).checked(now.as_ref().is_some_and(|i| *i.shape == **n)).into()));
    menu(pop, out)
}
