//! A tooltip looked at with Alt held, as the game's own inspect: it stays, and a
//! word or number under the pointer says more: what a keyword means, or how
//! Armour, Evasion, Energy Shield, Ward and Physical Damage come together.
use super::text::*;
use super::{Look, MIN};
use gpui::{AnyElement, AnyView, AvailableSpace, Bounds, MouseButton, MouseDownEvent, MouseMoveEvent, Pixels, Window, canvas, div, point, prelude::*, px};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use woke_base::num::half_up;
use woke_core::data::ArmourInfo;
use woke_ui::kept::{self, WordCard, alt};
use woke_ui::theme::*;

#[derive(Debug, PartialEq)]
pub enum Say { Keyword { term: String, means: String }, Steps(Vec<Step>), /** What a skill an item gives does. */ Skill(super::Granted) }
impl Say {
    /// What the tests find it by.
    pub(super) fn name(&self) -> Option<String> { match self { Say::Keyword { term, .. } => Some(format!("keyword {term}")), Say::Skill(s) => Some(format!("skill {}", s.name)), Say::Steps(_) => None } }
}
#[derive(Debug, PartialEq)]
pub struct Step { label: String, value: String, total: bool }

/// A word's card in the window; `kept`: the word is in a kept tooltip. `skill`: a skill's own tooltip, made once.
struct Open { say: Arc<Say>, skill: Option<AnyView>, word: Bounds<Pixels>, card: Option<Bounds<Pixels>>, kept: bool }
thread_local! { static OPEN: RefCell<Option<Open>> = const { RefCell::new(None) } }

#[cfg(test)]
pub(crate) fn open() -> Option<Arc<Say>> { OPEN.with_borrow(|o| o.as_ref().map(|o| o.say.clone())) }

/// A word that says more, where it stands in this frame.
pub(super) fn word(say: &Arc<Say>, at: Bounds<Pixels>, w: &Window) {
    if !alt(w) || !at.contains(&w.mouse_position()) || kept::is_covered(w) { return }
    OPEN.with_borrow_mut(|o| {
        // Its card may lie over other words.
        if o.as_ref().is_some_and(|o| Arc::ptr_eq(&o.say, say) || o.card.is_some_and(|c| c.contains(&w.mouse_position()))) { return }
        *o = Some(Open { say: say.clone(), skill: None, word: at, card: None, kept: kept::is_kept() });
    });
}
/// Whether the pointer is on the word, its card, or the strip between them.
fn keeps(o: &Open, p: gpui::Point<Pixels>) -> bool {
    let (Some(c), at) = (o.card, o.word) else { return o.word.contains(&p) };
    if at.contains(&p) || c.contains(&p) { return true }
    let between = |a: Pixels, b: Pixels, v: Pixels| v >= a - px(1.) && v <= b + px(1.);
    let across = between(at.left(), at.right(), p.x) && (between(c.bottom(), at.top(), p.y) || between(at.bottom(), c.top(), p.y));
    across || between(at.top(), at.bottom(), p.y) && (between(c.right(), at.left(), p.x) || between(at.right(), c.left(), p.x))
}
/// Where a card goes: above its word, as the game puts it, so it never lands under the pointer; else under it, or beside it where it's too tall for both.
fn spot(word: Bounds<Pixels>, card: gpui::Size<Pixels>, all: gpui::Size<Pixels>) -> gpui::Point<Pixels> {
    let (edge, gap) = (px(8.), px(6.));
    let inside = |at: Pixels, long: Pixels, room: Pixels| at.min(room - long - edge).max(edge);
    let (above, under) = (word.top() - gap - card.height, word.bottom() + gap);
    let x = inside(word.left(), card.width, all.width);
    if above >= edge { return point(x, above) }
    if under + card.height + edge <= all.height { return point(x, under) }
    let (left, right) = (word.left() - gap - card.width, word.right() + gap);
    let y = inside(word.top(), card.height, all.height);
    if right + card.width + edge <= all.width { point(right, y) } else if left >= edge { point(left, y) } else { point(x, inside(under, card.height, all.height)) }
}

#[derive(IntoElement)]
struct Drawn { say: Arc<Say>, poe2: bool }
impl gpui::RenderOnce for Drawn { fn render(self, w: &mut Window, _: &mut gpui::App) -> impl IntoElement { card(&self.say, self.poe2, true, w) } }
impl gpui::Render for Drawn { fn render(&mut self, w: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement { card(&self.say, self.poe2, true, w) } }
/// What a word means as a tooltip of its own, where its item is drawn in place.
pub(super) fn word_tip(say: Arc<Say>, poe2: bool) -> impl Fn(&mut Window, &mut gpui::App) -> gpui::AnyView + 'static {
    move |w, cx| {
        if let Say::Skill(s) = &*say { return match super::here::skill_view(s, w, cx) { Some(v) => wrap(v, poe2, cx), None => cx.new(|_| gpui::Empty).into() } }
        let view = cx.new(|_| Drawn { say: say.clone(), poe2 }).into();
        wrap(view, poe2, cx)
    }
}
/// The tooltip of the skill a mod gives, for the whole of its row. None where it gives none, or their texts aren't read yet (`warm`).
pub fn skill_tip(text: &str, poe2: bool) -> Option<impl Fn(&mut Window, &mut gpui::App) -> gpui::AnyView + 'static> {
    // Every row asks in every frame: most are done after a look at their words.
    if !["Grants ", "rigger", "upported by", "Curse Enemies with"].iter().any(|w| text.contains(w)) { return None }
    text.split('\n').find_map(|l| super::here::granted(l, poe2)).map(|s| word_tip(Arc::new(Say::Skill(s)), poe2))
}
/// A line of a mod outside a tooltip, in the font and colour around it: the game's keywords underlined, each with its meaning on hover.
pub fn explained(id: impl Into<gpui::ElementId>, text: impl Into<gpui::SharedString>, poe2: bool) -> AnyElement { explained_on(id, text, &[], poe2) }
/// The same with all of its item's lines, which tell apart skills of one name.
pub fn explained_on(id: impl Into<gpui::ElementId>, text: impl Into<gpui::SharedString>, item: &[String], poe2: bool) -> AnyElement { explained_in(id, text, vec![], item, poe2) }
/// The same over a text with colours of its own.
pub fn explained_in(id: impl Into<gpui::ElementId>, text: impl Into<gpui::SharedString>, inks: Vec<(std::ops::Range<usize>, gpui::HighlightStyle)>, item: &[String], poe2: bool) -> AnyElement {
    let text: gpui::SharedString = text.into();
    let mut said = super::keywords(poe2).said(&text);
    if let Some(s) = super::here::granted_on(&text, item, poe2) && let Some(at) = text.find(&s.name) {
        let skill = at..at + s.name.len();
        said.retain(|(r, _)| r.end <= skill.start || r.start >= skill.end);
        let i = said.partition_point(|(r, _)| r.start < skill.start);
        said.insert(i, (skill, Arc::new(Say::Skill(s))));
    }
    if said.is_empty() { return if inks.is_empty() { text.into_any_element() } else { gpui::StyledText::new(text).with_highlights(inks).into_any_element() } }
    let under = gpui::HighlightStyle { underline: Some(gpui::UnderlineStyle { thickness: px(1.), color: None, wavy: false }), ..Default::default() };
    let ranges: Vec<_> = said.iter().map(|s| s.0.clone()).collect();
    let words = gpui::StyledText::new(text).with_highlights(gpui::combine_highlights(inks, ranges.iter().map(|r| (r.clone(), under))));
    let (layout, places) = (words.layout().clone(), said.clone());
    let places = canvas(move |_, w, _| for (r, say) in &places {
        let (Some(name), Some(from), Some(to)) = (say.name(), layout.position_for_index(r.start), layout.position_for_index(r.end)) else { continue };
        if from.y == to.y { woke_ui::places::line(&name, Bounds::from_corners(from, point(to.x, to.y + layout.line_height())), w) }
    }, |_, _, _, _| ()).absolute().size_0();
    let tips = gpui::InteractiveText::new(id, words).tooltip_ranges(ranges).tooltip(move |at, w, cx| said.iter().find(|s| s.0.contains(&at)).map(|s| word_tip(s.1.clone(), poe2)(w, cx)));
    div().relative().child(tips).when(woke_ui::places::is_on(), |d| d.child(places)).into_any_element()
}
fn key(say: &Arc<Say>) -> usize { Arc::as_ptr(say) as usize }
/// A tooltip with the room and the words around it that every item's has.
pub(crate) fn wrap(inner: gpui::AnyView, poe2: bool, cx: &mut gpui::App) -> gpui::AnyView {
    let menu = MENU.get() && crate::ties::menu(cx).is_some_and(|t| t.menu_hint());
    kept::wrap(inner, Some(Rc::new(move |over| layer(poe2, over))), menu, cx)
}
thread_local! { static MENU: Cell<bool> = const { Cell::new(false) } }
/// The tooltip `make` builds is kept by this alone.
pub(crate) fn kept_by(keeps: gpui::TipKeeps, make: impl Fn(&mut Window, &mut gpui::App) -> gpui::AnyView + 'static) -> impl Fn(&mut Window, &mut gpui::App) -> gpui::AnyView + 'static {
    move |w, cx| { let view = make(w, cx); gpui::tooltip_keeps(keeps); view }
}
/// The tooltip `make` builds is of a row with a right-click menu.
pub(crate) fn with_menu(make: impl Fn(&mut Window, &mut gpui::App) -> gpui::AnyView + 'static) -> impl Fn(&mut Window, &mut gpui::App) -> gpui::AnyView + 'static {
    move |w, cx| { MENU.set(true); let view = make(w, cx); MENU.set(false); view }
}

fn card(say: &Say, poe2: bool, kept: bool, w: &Window) -> AnyElement {
    let look = Look::new(poe2, "");
    match say {
        Say::Keyword { term, means } => {
            let head = Rc::new(lay(&[span(term.as_str(), NAME_FACE, c(0xffffff))], NAME_FACE, 380., false, w));
            let paras: Vec<_> = means.split("\n\n").map(|p| Rc::new({
                let mut spans = super::keywords(poe2).spans(&p.replace('\n', " "), LINE_FACE, NORMAL);
                // Its own word opens nothing.
                for s in &mut spans { if s.say.as_deref() == Some(say) { (s.say, s.under) = (None, None) } }
                lay(&spans, LINE_FACE, 402., false, w)
            })).collect();
            let wide = paras.iter().map(|p| p.w + 30.).fold(head.w + 70., f32::max).clamp(200., 432.);
            look.shell(wide).child(div().flex().justify_center().py(px(5.)).border_b_1().border_color(ca(0xc8c8c8, 0.35)).child(head.draw()))
                .child(div().flex().flex_col().items_center().gap(px(6.)).px(px(14.)).pt(px(6.)).pb(px(8.)).children(paras.iter().map(Rich::draw)))
                .when(!kept, |d| d.child(div().pb(px(5.)).flex().justify_center().body(XS).text_color(DIM).child(woke_ui::parts::help::line("[[Alt + Click]] Keep open"))).children(woke_ui::places::spot(|| "word-card"))).into_any_element()
        }
        Say::Steps(steps) => look.shell(MIN).px(px(10.)).py(px(6.)).gap(px(2.)).children(steps.iter().map(|s| {
            let part = |t: &str, color| Rc::new(lay(&[span(t, FOOT_FACE, color)], FOOT_FACE, MIN, true, w)).draw();
            div().flex().justify_between().gap(px(12.)).when(s.total, |d| d.border_t_1().border_color(ca(0xffffff, 0.15)).pt(px(2.)))
                .child(part(&s.label, look.label)).child(part(&s.value, if s.total { MAGIC } else { look.value }))
        })).into_any_element(),
        // It draws itself (`skill_view`).
        Say::Skill(_) => div().into_any_element(),
    }
}
/// The open word's card: the last child of a tooltip, outside its box. `over`: the kept ones.
pub(crate) fn layer(poe2: bool, over: bool) -> AnyElement {
    canvas(move |_, w, cx| {
        let p = w.mouse_position();
        let (say, word, skill) = OPEN.with_borrow_mut(|o| {
            if o.as_ref().is_some_and(|o| o.kept == over && (!alt(w) || !keeps(o, p) || kept::word_kept(key(&o.say), cx))) { *o = None }
            o.as_ref().filter(|o| o.kept == over).map(|o| (o.say.clone(), o.word, o.skill.clone()))
        })?;
        let mut e = if let Say::Skill(s) = &*say {
            let view = match skill { Some(v) => v, None => super::here::skill_view(s, w, cx)? };
            OPEN.with_borrow_mut(|o| if let Some(o) = o { o.skill = Some(view.clone()) });
            let hint = Look::new(poe2, "").shell(0.).w_auto().self_stretch().mt(px(-1.)).py(px(3.)).items_center().body(XS).text_color(DIM).child(woke_ui::parts::help::line("[[Alt + Click]] Keep open"));
            div().relative().flex().flex_col().child(view).child(hint).children(woke_ui::places::spot(|| "word-card")).into_any_element()
        } else { card(&say, poe2, false, w) };
        let size = e.layout_as_root(AvailableSpace::min_size(), w, cx);
        let at = spot(word, size, w.viewport_size());
        w.with_absolute_element_offset(at, |w| e.prepaint(w, cx));
        OPEN.with_borrow_mut(|o| if let Some(o) = o { o.card = Some(Bounds::new(at, size)) });
        Some(e)
    }, move |_, e: Option<AnyElement>, w, cx| {
        w.on_mouse_event(|e: &MouseMoveEvent, phase, w, _| if phase.capture() && (e.modifiers.alt || OPEN.with_borrow(Option::is_some)) { w.refresh() });
        let Some(mut e) = e else { return };
        e.paint(w, cx);
        w.on_mouse_event(move |e: &MouseDownEvent, phase, w, cx| {
            if !phase.capture() || !alt(w) || e.button != MouseButton::Left { return }
            let z = w.zoom();
            let card = OPEN.with_borrow(|o| {
                let o = o.as_ref().filter(|o| o.kept == over && keeps(o, e.position) && !matches!(&*o.say, Say::Steps(_)))?;
                let c = o.card?;
                Some(WordCard { key: key(&o.say), draw: { let (say, skill) = (o.say.clone(), o.skill.clone()); Rc::new(move || match &skill { Some(v) => v.clone().into_any_element(), None => Drawn { say: say.clone(), poe2 }.into_any_element() }) }, layer: Rc::new(move |top| layer(poe2, top)), word: o.word.center() * z, at: c.origin * z, size: Rc::new(Cell::new(c.size.map(|n| n * z))), zoom: z })
            });
            if let Some(card) = card && kept::keep_word(card, over, cx) {
                OPEN.set(None);
                cx.stop_propagation();
                w.refresh();
            }
        });
    }).absolute().size_0().into_any_element()
}

/// What each of a tooltip's numbers is raised by, as the page's number-breakdown.ts.
#[derive(Clone, Copy, PartialEq)]
enum Key { Ar, Ev, Es, Wd, Ph }
fn keys(of: &str) -> &'static [Key] {
    use Key::*;
    match of {
        "Armour" => &[Ar],
        "Evasion Rating" | "Evasion" => &[Ev],
        "Energy Shield" | "maximum Energy Shield" => &[Es],
        "Armour and Evasion" | "Armour and Evasion Rating" => &[Ar, Ev],
        "Armour and Energy Shield" => &[Ar, Es],
        "Evasion and Energy Shield" | "Evasion Rating and Energy Shield" => &[Ev, Es],
        "Armour, Evasion and Energy Shield" => &[Ar, Ev, Es],
        "Ward" => &[Wd],
        "Physical Damage" => &[Ph],
        _ => &[],
    }
}
fn number(t: &str) -> Option<f64> { t.starts_with(|c: char| c.is_ascii_digit()).then(|| t.parse().ok()).flatten() }

/// The steps from the base to the number shown, worked back from it, so they add up.
pub(super) fn steps(label: &str, shown: &str, mods: &[String], quality: f64, base: Option<&ArmourInfo>) -> Option<Say> {
    let key = match label { "Armour" => Key::Ar, "Evasion" | "Evasion Rating" => Key::Ev, "Energy Shield" => Key::Es, "Ward" => Key::Wd, "Physical Damage" => Key::Ph, _ => return None };
    let nums: Vec<f64> = shown.split(|c: char| !c.is_ascii_digit() && c != '.').filter_map(number).collect();
    let first = *nums.first()?;
    let (mut inc, mut from, mut flat) = (0., 0, [0f64; 2]);
    for m in mods.iter().map(|m| m.trim()) {
        if let Some((n, rest)) = m.split_once("% ").and_then(|(n, r)| Some((number(n)?, r))) {
            let (sign, of) = if let Some(of) = rest.strip_prefix("increased ") { (1., of) } else if let Some(of) = rest.strip_prefix("reduced ") { (-1., of) } else { continue };
            if keys(of).contains(&key) { inc += n * sign; from += 1 }
        } else if let Some((n, of)) = m.strip_prefix('+').and_then(|m| m.split_once(" to ")).and_then(|(n, of)| Some((number(n)?, of))) {
            if key != Key::Ph && keys(of).contains(&key) { flat = [flat[0] + n, flat[1] + n] }
        } else if key == Key::Ph && let Some((a, b)) = m.strip_prefix("Adds ").and_then(|m| m.strip_suffix(" Physical Damage")).and_then(|m| m.split_once(" to ")).and_then(|(a, b)| Some((number(a)?, number(b)?))) {
            flat = [flat[0] + a, flat[1] + b];
        }
    }
    // An enchant can say quality doesn't count here.
    let not = if key == Key::Ph { "Quality does not increase Physical Damage" } else { "Quality does not increase Defences" };
    let q = if mods.iter().any(|m| m.trim().starts_with(not)) { 0. } else { quality.max(0.) };
    if inc == 0. && q == 0. && flat == [0.; 2] { return None }
    let more = (1. + inc / 100.) * (1. + q / 100.);
    let two = nums.len() > 1 && key == Key::Ph;
    let low = half_up(first / more - flat[0]);
    let high = if two { half_up(nums[1] / more - flat[1]) } else { low };
    let pair = |a: f64, b: f64| if a == b { a.to_string() } else { format!("{a}-{b}") };
    let rolls = base.and_then(|b| match key { Key::Ar => b.ar, Key::Ev => b.ev, Key::Es => b.es, Key::Wd => b.ward, Key::Ph => None }).filter(|r| r[0] != r[1]);
    let step = |label: &str, value: String| Step { label: label.into(), value, total: false };
    let mut out = vec![step("Base", format!("{}{}", pair(low, high), rolls.map_or(String::new(), |r| format!(" (rolls {}-{})", r[0], r[1]))))];
    if flat != [0.; 2] { out.push(step(if key == Key::Ph { "Added by mods" } else { "Flat from mods" }, format!("+{}", pair(flat[0], flat[1])))) }
    if inc != 0. { out.push(step(&format!("Increased ({from} mod{})", if from == 1 { "" } else { "s" }), format!("{}{inc}% (×{:.2})", if inc > 0. { "+" } else { "" }, 1. + inc / 100.))) }
    if q > 0. { out.push(step("Quality", format!("+{q}% (×{:.2})", 1. + q / 100.))) }
    out.push(Step { total: true, ..step("Shown", if two { format!("{first}-{}", nums[1]) } else { first.to_string() }) });
    Some(Say::Steps(out))
}
