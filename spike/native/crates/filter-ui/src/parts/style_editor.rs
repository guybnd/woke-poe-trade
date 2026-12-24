//! The one style editor: a rule, a step, a section and an item all open this
//! one (StyleEditor.vue): size, colours, sound, beam and map icon.
use woke_ui::places::Placed as _;
use super::bits::{COLOURS, NONE, SHAPES, Spot, css, game_colour, glyph, icon_button, switch};
use super::choose::{segmented, select};
use super::ink;
use super::label::{NAMED, PACK, SIZE, label, numbered, sound_name};
use super::popup::{Entry, Popups, item, menu};
use super::reach::ByKey;
use super::slider::{Range, slider};
use super::{On, on};
use crate::look::*;
use crate::model::Filter;
use crate::sound;
use gpui::{AnyElement, App, Div, Entity, Rgba, SharedString, Stateful, Window, div, prelude::*, px};
use std::collections::HashMap;
use std::sync::Arc;
use woke_loot::Str;
use woke_loot::doc::{Doc, Visibility};
use woke_loot::names::group_label;
use woke_loot::style::{Colour, Effect, Icon, Patch, Sound};
use woke_ui::widgets::tip;

/// What it edits. A rule has Show / Hide too. A step has no colours: they are
/// each section's own. A section's text colour and map icon tint its steps,
/// which keep their own icon sizes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edits { Rule, Step, Section, Item }

/// Who the change is for ("Chaos Orb only"), with its reset: `custom` when
/// there is something to reset, `back_to` what it goes back to.
pub struct Reach { pub says: SharedString, pub back_to: SharedString, pub custom: bool, pub reset: On<()> }

pub struct StyleEditor {
    pub id: SharedString,
    pub text: SharedString,
    pub look: Patch,
    pub edits: Edits,
    /// How the label really draws, when that isn't just `look` (a section's
    /// colour tints its steps).
    pub drawn: Option<Patch>,
    /// The look without your change: what a part switched back on starts from.
    pub base: Patch,
    pub reach: Option<Reach>,
    /// Gold's steps never play a sound.
    pub no_sound: bool,
    pub visibility: Visibility,
    /// The game takes Minimal in a Ruthless filter only.
    pub ruthless: bool,
}
impl StyleEditor {
    pub fn new(edits: Edits, id: impl Into<SharedString>, text: impl Into<SharedString>, look: Patch) -> StyleEditor {
        StyleEditor { id: id.into(), text: text.into(), look, edits, drawn: None, base: Patch::default(), reach: None, no_sound: false, visibility: Visibility::Show, ruthless: false }
    }
}
/// Your own sound files, and what the filter plays each sound for.
#[derive(Default)]
pub struct Sounds { pub own: Vec<String>, pub uses: HashMap<Str, Vec<String>> }
impl Sounds {
    /// Reads the folder: not on the window's thread.
    pub fn of(doc: &Doc, folder: &std::path::Path) -> Sounds {
        let mut uses: HashMap<Str, Vec<String>> = HashMap::new();
        for b in doc.blocks().filter(|b| !b.disabled && b.visibility != Visibility::Hide) {
            let Some(id) = b.actions.iter().find(|a| matches!(a.key.as_str(), "PlayAlertSound" | "PlayAlertSoundPositional" | "CustomAlertSound" | "CustomAlertSoundOptional")).and_then(|a| a.args.first()) else { continue };
            let list = uses.entry(id.clone()).or_default();
            let name = if b.kind.is_empty() { "Other rules".into() } else { group_label(&b.kind) };
            if !list.contains(&name) { list.push(name) }
        }
        Sounds { own: sound::own(folder), uses }
    }
    fn words(&self, id: &str, name: String) -> String {
        match self.uses.get(id) { Some(u) => format!("{name} · {}", u.iter().take(3).cloned().collect::<Vec<_>>().join(", ")), None => name }
    }
}
/// What is folded out, what each part was before it was switched off, and a
/// colour still being dragged.
#[derive(Default)]
struct Mem { open: Option<u8>, was: Patch, drag: Option<(usize, Colour)>, sounds: Arc<Sounds> }

pub fn plain_text() -> Colour { Colour::new([200., 200., 200.], 255.) }
pub fn plain_ground() -> Colour { Colour::new([0., 0., 0.], 240.) }

/// A patch of one colour: text, edge or ground.
fn inked(which: usize, c: Colour) -> Patch { match which { 0 => Patch { text: Some(c), ..Patch::default() }, 1 => Patch { border: Some(Some(c)), ..Patch::default() }, _ => Patch { background: Some(c), ..Patch::default() } } }

pub fn style_editor(s: StyleEditor, filter: &Entity<Filter>, popups: &Entity<Popups>, patch: On<Patch>, seen: On<Visibility>, window: &mut Window, cx: &mut App) -> AnyElement {
    let mem = window.use_keyed_state(SharedString::from(format!("{}-mem", s.id)), cx, |_, cx| {
        let f = filter.read(cx);
        if let Some((job, folder)) = f.job().map(|j| (j, f.folder())) {
            let read = cx.background_spawn(async move { Sounds::of(&job.built.doc, &folder) });
            cx.spawn(async move |this: gpui::WeakEntity<Mem>, cx| { let s = read.await; let _ = this.update(cx, |m, cx| { m.sounds = Arc::new(s); cx.notify() }); }).detach();
        }
        Mem::default()
    });
    let compact = s.edits != Edits::Rule;
    let (sound, beam, mark) = (s.look.sound.clone().flatten(), s.look.effect.clone().flatten(), s.look.icon.clone().flatten());
    mem.update(cx, |m, _| {
        if sound.is_some() { m.was.sound = Some(sound.clone()) }
        if beam.is_some() { m.was.effect = Some(beam.clone()) }
        if mark.is_some() { m.was.icon = Some(mark.clone()) }
    });
    let (open, was, drag, list) = { let m = mem.read(cx); (m.open, s.base.clone().under(&m.was), m.drag, m.sounds.clone()) };
    let drawn = s.drawn.clone().unwrap_or_else(|| s.look.clone());
    let shown = drag.map_or_else(|| drawn.clone(), |(i, c)| drawn.clone().under(&inked(i, c)))
;
    let put_sound = {
        let (patch, filter) = (patch.clone(), filter.clone());
        on(move |v: Option<Sound>, w: &mut Window, cx: &mut App| {
            patch(Patch { sound: Some(v.clone()), ..Patch::default() }, w, cx);
            if let Some(v) = v.filter(|v| sound::can_play(&v.id)) { filter.update(cx, |f, cx| { f.play(&v.id, v.volume, cx); f.install_sound(&v.id, cx) }) }
        })
    };
    let put_beam = { let patch = patch.clone(); on(move |v: Option<Effect>, w, cx| patch(Patch { effect: Some(v), ..Patch::default() }, w, cx)) };
    let put_mark = { let patch = patch.clone(); on(move |v: Option<Icon>, w, cx| patch(Patch { icon: Some(v), ..Patch::default() }, w, cx)) };

    let mut ways = vec![(Visibility::Show, "Show", Some('\u{f06e}'), UP)];
    if s.ruthless || s.visibility == Visibility::Minimal { ways.push((Visibility::Minimal, "Minimal", Some('\u{f2a8}'), FG)) }
    ways.push((Visibility::Hide, "Hide", Some('\u{f070}'), DOWN));

    let (size, track) = {
        let patch = patch.clone();
        slider(SharedString::from(format!("{}-size", s.id)), s.look.font_size.unwrap_or(SIZE), Range { min: 18., max: 45., step: 1. }, false, on(move |n, w, cx| patch(Patch { font_size: Some(n), ..Patch::default() }, w, cx)), window, cx)
    };
    let shown = if s.drawn.is_some() && size == s.look.font_size.unwrap_or(SIZE) { shown } else { Patch { font_size: Some(size), ..shown } };
    let of = drag.map_or_else(|| s.look.clone(), |(i, c)| s.look.clone().under(&inked(i, c)));
    let colours = [if s.edits == Edits::Section { ("colour", "Colour", Some(of.text.unwrap_or_else(plain_text))) } else { ("text", "Text", Some(of.text.unwrap_or_else(plain_text))) }, ("border", "Border", of.border.flatten()), ("back", "Background", Some(of.background.unwrap_or_else(plain_ground)))];
    let swatches = colours.into_iter().enumerate().map(|(i, (short, name, now))| {
        let spot = Spot::default();
        let (moved, m) = (mem.clone(), mem.clone());
        let save = patch.clone();
        let opens = ink::opens(&spot, popups, format!("{}-ink-{i}", s.id), now.unwrap_or(Colour::new([0., 0., 0.], 255.)),
            on(move |c, _, cx| moved.update(cx, |m, cx| { m.drag = Some((i, c)); cx.notify() })),
            on(move |c, w, cx| { m.update(cx, |m, _| m.drag = None); save(inked(i, c), w, cx) }));
        let words = now.map_or("none".into(), |c| c.rgb().map(|n| woke_loot::js::num(n).to_string()).join(" "));
        let none = patch.clone();
        div().flex().items_center().gap(px(4.))
            .child(div().placed(name).relative().size(px(22.)).border_1().border_color(LINE_STRONG).bg(now.as_ref().map_or(c(0), css)).cursor_pointer().child(spot.mark()).tooltip(tip(words)).on_click(opens))
            .child(div().num(XS).text_color(DIM).child(short))
            .when(i == 1 && now.is_some(), |d| d.child(icon_button("no-border", '\u{f00d}', "No border").on_click(move |_, w, cx| none(Patch { border: Some(None), ..Patch::default() }, w, cx))))
    });
    let name = |t: &'static str| div().w(px(56.)).flex_none().text_color(DIM).child(t);

    // One extra line at a time keeps the rest in view.
    let fold = |n: u8, title: &'static str, now: AnyElement, is_on: bool, flip: On<bool>| {
        let mem = mem.clone();
        div().flex().items_center().gap(px(6.)).pr(px(6.)).bg(PANEL_2).rounded(px(2.))
            .child(div().placed(title).flex().flex_1().min_w_0().items_center().gap(px(6.)).px(px(6.)).py(px(3.)).border_1().border_color(NONE).rounded(px(2.)).num(SM).text_color(DIM).cursor_pointer().hover(|s| s.border_color(LINE)).reach()
                .child(icon(if open == Some(n) { '\u{f078}' } else { '\u{f054}' }, px(9.))).child(div().flex_none().child(title)).child(div().flex().flex_auto().min_w_0().justify_end().child(now))
                .on_click(move |_, _, cx| mem.update(cx, |m, cx| { m.open = if m.open == Some(n) { None } else { Some(n) }; cx.notify() })))
            .child(switch(SharedString::from(format!("{title}-on")), is_on).tooltip(tip(format!("Turn {} {}", title.to_lowercase(), if is_on { "off" } else { "on" }))).on_click(move |_, w, cx| flip(!is_on, w, cx)))
    };
    let body = || div().px(px(6.)).pt(px(2.)).pb(px(6.)).num(SM).flex().flex_col().gap(px(4.));
    let words = |t: String| div().min_w_0().truncate().num(XS).child(t).into_any_element();

    let sounds = (!s.no_sound).then(|| {
        let (put, was) = (put_sound.clone(), was.sound.clone().flatten());
        let flip = on(move |yes: bool, w: &mut Window, cx: &mut App| put(yes.then(|| was.clone().unwrap_or(Sound { id: "2".into(), volume: 300. })), w, cx));
        let line = sound.as_ref().map_or("None".into(), |x| format!("{}, {}", sound_name(&x.id), woke_loot::js::num(x.volume)));
        let head = fold(0, "Sound", words(line), sound.is_some(), flip);
        let mut more = None;
        if open == Some(0) {
            let (now, list, put) = (sound.clone(), list.clone(), put_sound.clone());
            let text = sound.as_ref().map_or("None".into(), |x| list.words(&x.id, shown_name(&x.id)));
            // In a popover already: its list lies open.
            let mut b = body().child(if s.edits == Edits::Step { sound_list(&now, &list, &put) } else { select(format!("{}-sound", s.id), text, popups, move |pop| sound_menu(pop, &now, &list, put.clone())).w_full().into_any_element() });
            if let Some(x) = sound.clone() {
                let (f, id, vol) = (filter.clone(), x.id.clone(), x.volume);
                let put = put_sound.clone();
                let keep = x.id.clone();
                let (at, track) = slider(SharedString::from(format!("{}-volume", s.id)), x.volume, Range { min: 0., max: 300., step: 10. }, false, on(move |n, w, cx| put(Some(Sound { id: keep.clone(), volume: n }), w, cx)), window, cx);
                let can = sound::can_play(&x.id);
                b = b.child(div().flex().items_center().gap(px(8.))
                    .child(icon_button("play", '\u{f04b}', if can { "Play" } else { "This sound can't be played here" }).when(!can, |d| d.opacity(0.45)).on_click(move |_, _, cx| f.update(cx, |f, cx| {
                        if can { f.play(&id, vol, cx) } else { cx.emit(crate::FilterEvent::Toast(format!("{} can't be played here", sound_name(&id)).into())) }
                    })))
                    .child(div().placed("volume").flex().flex_1().min_w_0().tooltip(tip(format!("Volume {}", woke_loot::js::num(at)))).child(track)).child(div().num(XS).text_color(FAINT).child(woke_loot::js::num(at).to_string())));
            }
            more = Some(b);
        }
        (head, more)
    });
    let beams = {
        let (put, was) = (put_beam.clone(), was.effect.clone().flatten());
        let flip = on(move |yes: bool, w: &mut Window, cx: &mut App| put(yes.then(|| was.clone().unwrap_or(Effect { color: "White".into(), temp: false })), w, cx));
        let line = div().flex().items_center().gap(px(6.)).num(XS).children(beam.as_ref().map(|b| bar(game_colour(&b.color)))).child(beam.as_ref().map_or("None".into(), |b| format!("{}{}", b.color, if b.temp { ", on drop" } else { "" })));
        let head = fold(1, "Beam", line.into_any_element(), beam.is_some(), flip);
        let mut more = None;
        if open == Some(1) {
            let temp = beam.as_ref().is_some_and(|b| b.temp);
            let none = put_beam.clone();
            let step = s.edits == Edits::Step;
            more = Some(body().child(div().flex().flex_wrap().items_center().gap(px(4.)).when(step, |d| d.child(div().num(XS).text_color(FAINT).child("Colour: each section's own.")))
                .when(!step, |d| d.child(dot("no-beam", beam.is_none(), "No beam").text_color(FAINT).child(icon('\u{f05e}', XS)).on_click(move |_, w, cx| none(None, w, cx)))
                .children(COLOURS.iter().map(|(n, ink)| { let put = put_beam.clone(); dot(*n, beam.as_ref().is_some_and(|b| *b.color == **n), *n).child(bar(*ink)).on_click(move |_, w, cx| put(Some(Effect { color: (*n).into(), temp }), w, cx)) })))
                .children(beam.clone().map(|b| { let put = put_beam.clone(); super::bits::toggle("on-drop", b.temp, "Only on drop", on(move |t, w, cx| put(Some(Effect { temp: t, ..b.clone() }), w, cx))).num(XS).ml(px(6.)).tooltip(tip("A temporary beam shows for a few seconds when the item drops")) }))));
        }
        (head, more)
    };
    let marks = {
        let (put, was) = (put_mark.clone(), was.icon.clone().flatten());
        let plain = Icon { size: 1., color: "White".into(), shape: "Circle".into() };
        let base = plain.clone();
        let flip = on(move |yes: bool, w: &mut Window, cx: &mut App| put(yes.then(|| was.clone().unwrap_or(base.clone())), w, cx));
        let size_name = |n: f64| ["Large", "Medium", "Small"].get(n as usize).copied().unwrap_or_default();
        let line = div().flex().min_w_0().items_center().gap(px(6.)).num(XS).children(mark.as_ref().map(|m| div().text_color(game_colour(&m.color)).child(glyph(&m.shape)))).child(div().min_w_0().truncate().child(mark.as_ref().map_or("None".into(), |m| if s.edits == Edits::Section { m.color.to_lowercase() } else { format!("{} {}", size_name(m.size), m.color.to_lowercase()) })));
        let head = fold(2, "Map icon", line.into_any_element(), mark.is_some(), flip);
        let mut more = None;
        if open == Some(2) {
            let cur = mark.clone().unwrap_or(plain);
            let to = |i: Option<Icon>| { let put = put_mark.clone(); move |_: &gpui::ClickEvent, w: &mut Window, cx: &mut App| put(i.clone(), w, cx) };
            let ink = mark.as_ref().map_or(DIM, |m| game_colour(&m.color));
            let mut b = body().child(div().flex().items_center().gap(px(4.))
                .child(dot("no-icon", mark.is_none(), "No minimap icon").text_color(FAINT).child(icon('\u{f05e}', XS)).on_click(to(None)))
                .children([15., 11., 8.].into_iter().enumerate().filter(|_| s.edits != Edits::Section).map(|(i, big)| dot(size_name(i as f64), mark.as_ref().is_some_and(|m| m.size == i as f64), format!("{} icon", size_name(i as f64))).text_size(px(big)).text_color(ink).child(glyph(&cur.shape)).on_click(to(Some(Icon { size: i as f64, ..cur.clone() }))))));
            if s.edits == Edits::Step { b = b.child(div().num(XS).text_color(FAINT).child("Shape and colour: each section's own.")) } else if mark.is_some() {
                b = b.child(div().flex().flex_wrap().gap(px(4.)).children(COLOURS.iter().map(|(n, ink)| dot(*n, *cur.color == **n, *n).child(div().size(px(10.)).rounded_full().bg(*ink)).on_click(to(Some(Icon { color: (*n).into(), ..cur.clone() }))))))
                    .child(div().flex().flex_wrap().gap(px(4.)).children(SHAPES.iter().map(|(n, g)| dot(*n, *cur.shape == **n, *n).text_size(px(13.)).text_color(ink).child(*g).on_click(to(Some(Icon { shape: (*n).into(), ..cur.clone() }))))));
            }
            more = Some(b);
        }
        (head, more)
    };
    let hidden = s.visibility == Visibility::Hide;
    let play = { let f = filter.clone(); on(move |(id, v): (Str, f64), _: &mut Window, cx: &mut App| f.update(cx, |f, cx| f.play(&id, v, cx))) };
    let head: AnyElement = match s.reach {
        Some(r) => div().flex().items_center().gap(px(8.)).child(label(s.text.clone(), &shown, 0.75, false)).child(div().flex_1()).child(div().num(XS).text_color(FAINT).child(r.says))
            .child(icon_button("reset", '\u{f0e2}', format!("Back to {}", r.back_to)).when(!r.custom, |d| d.opacity(0.35)).when(r.custom, |d| d.on_click(move |_, w, cx| (r.reset)((), w, cx)))).into_any_element(),
        None if !compact => div().flex().flex_col().gap(px(10.))
            .child(div().flex().items_center().justify_center().gap(px(6.)).min_h(px(56.)).p(px(10.)).bg(c(0x2b2a26)).rounded(px(2.)).child(label(s.text.clone(), &shown, 1.3, hidden)).when(!hidden, |d| d.child(super::label::extras_heard(&shown, Some(play)))))
            .child(segmented("seen", s.visibility, &ways, seen)).into_any_element(),
        None => div().into_any_element(),
    };
    let folds: Vec<(Div, Option<Div>)> = sounds.into_iter().chain([beams, marks]).collect();
    // Beside other settings: sound, beam and map icon side by side, the open one under them.
    let folds = if compact {
        let (heads, more): (Vec<Div>, Vec<Option<Div>>) = folds.into_iter().unzip();
        div().flex().flex_col().gap(px(4.)).child(div().flex().gap(px(4.)).children(heads.into_iter().map(|h| h.flex_auto().min_w(px(126.))))).children(more.into_iter().flatten())
    } else { div().flex().flex_col().gap(px(10.)).children(folds.into_iter().map(|(h, more)| div().flex().flex_col().gap(px(4.)).child(h).children(more))) };
    div().flex().flex_col().gap(px(if compact { 6. } else { 10. })).child(head)
        .child(div().flex().flex_col().gap(px(8.)).num(SM)
            .child(div().flex().items_center().gap(px(10.)).child(name("Size")).child(div().flex().flex_1().child(track)).child(div().w(px(18.)).child(woke_loot::js::num(size).to_string())))
            .when(s.edits != Edits::Step, |d| d.child(div().flex().items_center().gap(px(10.)).child(name("Colours")).child(div().flex().flex_wrap().items_center().gap_x(px(10.)).gap_y(px(4.)).children(swatches)))))
        .child(folds).into_any_element()
}
fn bar(ink: Rgba) -> Div { div().w(px(4.)).h(px(16.)).rounded(px(2.)).bg(ink) }
fn dot(id: &'static str, lit: bool, title: impl Into<SharedString>) -> Stateful<Div> {
    div().placed(id).size(px(20.)).flex().flex_none().items_center().justify_center().border_1().rounded(px(2.)).bg(c(0x1b1a17)).cursor_pointer()
        .border_color(if lit { ACCENT } else { LINE }).when(lit, |d| d.shadow(vec![shadow(0., 0., 0., 1., ACCENT, false)])).when(!lit, |d| d.hover(|s| s.border_color(LINE_STRONG))).tooltip(tip(title.into()))
}
/// A sound as its own list shows it.
fn shown_name(id: &str) -> String {
    match PACK.iter().find(|p| p.0.eq_ignore_ascii_case(id)) { Some(p) => p.1.into(), None if sound::is_file(id) => id.into(), None => numbered(id) }
}
fn sounds_in(list: &Sounds) -> Vec<(&'static str, Vec<(String, String)>)> {
    let mut out = vec![("NeverSink's sound pack (plays here)", PACK.iter().map(|(f, l)| (f.to_string(), l.to_string())).collect())];
    if !list.own.is_empty() { out.push(("Your sounds in the filter folder", list.own.iter().map(|f| (f.clone(), f.clone())).collect())) }
    out.push(("Game sounds (from your game install)", (1..=16).map(|n: u8| n.to_string()).chain(NAMED.iter().map(|n| n.to_string())).map(|id| { let w = list.words(&id, numbered(&id)); (id, w) }).collect()));
    out
}
fn sound_list(now: &Option<Sound>, list: &Sounds, put: &On<Option<Sound>>) -> AnyElement {
    let volume = now.as_ref().map_or(300., |s| s.volume);
    let one = |id: &str, words: String, to: Option<Sound>| {
        let (put, lit) = (put.clone(), now.as_ref().map(|s| &s.id) == to.as_ref().map(|s| &s.id));
        div().placed(SharedString::from(id.to_string())).flex().items_center().h(woke_ui::look::tall(20.)).px(px(5.)).border_1().rounded(px(2.)).num(XS).cursor_pointer().hover(|s| s.bg(ca(0xffffff, 0.05)))
            .border_color(if lit { ACCENT } else { NONE }).text_color(if lit { GOLD_HI } else { FG }).child(words).on_click(move |_, w, cx| put(to.clone(), w, cx))
    };
    div().placed("sounds").flex().flex_wrap().gap(px(3.)).max_h(px(170.)).overflow_y_scroll().child(one("none", "None".into(), None))
        .children(sounds_in(list).into_iter().flat_map(|(head, all)| {
            std::iter::once(div().w_full().num(XS).text_color(DIM).child(head).into_any_element()).chain(all.into_iter().map(|(id, words)| one(&id, words, Some(Sound { id: id.as_str().into(), volume })).into_any_element())).collect::<Vec<_>>()
        })).into_any_element()
}
fn sound_menu(pop: &Entity<Popups>, now: &Option<Sound>, list: &Sounds, put: On<Option<Sound>>) -> AnyElement {
    let volume = now.as_ref().map_or(300., |s| s.volume);
    let one = |id: &str, name: String| -> Entry {
        let (put, v) = (put.clone(), Sound { id: id.into(), volume });
        item(name, on(move |(), w: &mut Window, cx: &mut App| put(Some(v.clone()), w, cx))).checked(now.as_ref().is_some_and(|s| *s.id == *id)).into()
    };
    let none = put.clone();
    let mut out: Vec<Entry> = vec![item("None", on(move |(), w: &mut Window, cx: &mut App| none(None, w, cx))).checked(now.is_none()).into()];
    for (head, all) in sounds_in(list) {
        out.push(Entry::Head(head.into()));
        out.extend(all.into_iter().map(|(id, words)| one(&id, words)));
    }
    menu(pop, out)
}
