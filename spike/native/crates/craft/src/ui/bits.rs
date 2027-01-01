//! What several parts of the Craft window draw with: mod lines in colour, chips, the boxes and their heads.
use crate::actions::{Action, Group};
use super::U;
use crate::Str;
use crate::bench::Slots;
use crate::colour::{Tone, radius_split, text_parts};
use crate::feature::{Do, Fold};
use crate::focus::Part;
use gpui::{AnyElement, Div, ElementId, Entity, FontWeight, HighlightStyle, Pixels, Rgba, SharedString, Stateful, StyledText, div, prelude::*, px};
use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;
use std::time::Duration;
use woke_net::prices::units::Show;
use woke_panel::item_tip::{explained_in, skill_tip};
use woke_ui::parts::item::{Named, art, tipped, tipped_in_hand};
use woke_ui::parts::look::*;
use woke_ui::parts::price::window_price;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::places::{Placed as _, word};
use woke_ui::text_input::Field;
use woke_ui::widgets::tip;

pub const PREFIX: Rgba = c(0xc9a45a);
pub const SUFFIX: Rgba = c(0x7fb0c9);
pub const RUNE: Rgba = c(0x8fd8ff);
pub const ESSENCE: Rgba = c(0xc98bff);
pub const BLOOD: Rgba = c(0xd0605a);
pub const MARK: Rgba = c(0xe0624f);
/// A side with no room left.
pub const FULL: Rgba = c(0xc06a4a);
pub const LOCK: Rgba = c(0xc9a070);
pub const HEAD_GROUND: Rgba = c(0x17130d);
pub const BOX_GROUND: Rgba = ca(0, 0.28);
/// The line between two rows.
pub const ROW_LINE: Rgba = ca(0xffffff, 0.05);
pub const ROW_LIT: Rgba = ca(0xffffff, 0.04);
pub const NONE: Rgba = ca(0, 0.);

/// What lies over the card and the lists: nothing shows through it.
pub const SOLID: Rgba = c(0x0a0806);
pub fn dim(ink: Rgba, a: f32) -> Rgba { Rgba { a: ink.a * a, ..ink } }
pub fn lord_ink(lord: Option<&str>) -> Rgba { match lord { Some("Ulaman") => c(0x7fd0ff), Some("Amanamu") => c(0xff8a6a), Some("Kurgal") => c(0xc58bff), Some(crate::rows::OTHERWORLDLY) => c(0xe57ac0), _ => MOD_DESECRATED } }

pub fn tone_ink(t: Tone) -> Rgba {
    match t {
        Tone::Number => c(0xf2ead8), Tone::Range => c(0x7d745f), Tone::Physical => c(0xd8cfbc), Tone::Fire => c(0xff7a52), Tone::Cold => c(0x6cc0ff), Tone::Lightning => c(0xffd84a), Tone::Chaos => c(0xd77bff),
        Tone::Elemental => c(0xffb3e6), Tone::Life => c(0xff6b7d), Tone::Mana => c(0x7f97ff), Tone::Shield => c(0x7fe6f0), Tone::Defence => c(0xe2c48c), Tone::Speed => c(0xf5e7c0), Tone::Crit => c(0xffb347),
        Tone::Attribute => c(0x8fe08a), Tone::Rarity => c(0xffd27a),
    }
}
type Marked = (SharedString, Rc<[(Range<usize>, Tone)]>);
/// More different lines than any item has.
const KEPT: usize = 6000;
/// The line as it's written, and the stretches that have a colour.
fn marked(text: &str) -> Marked {
    thread_local! { static ALL: RefCell<HashMap<String, Marked>> = RefCell::default() }
    ALL.with_borrow_mut(|all| {
        if let Some(m) = all.get(text) { return m.clone() }
        if all.len() >= KEPT { all.clear() }
        let (mut out, mut runs) = (String::new(), vec![]);
        for (part, tone) in text_parts(text) {
            let from = out.len();
            out += &part;
            if let Some(t) = tone { runs.push((from..out.len(), t)) }
        }
        let m: Marked = (out.into(), runs.into());
        all.insert(text.to_owned(), m.clone());
        m
    })
}
/// A mod's line, its numbers and what they're about in their colours.
pub fn line(text: &str) -> StyledText { let (text, inks) = coloured(text); StyledText::new(text).with_highlights(inks) }
fn coloured(text: &str) -> (SharedString, Vec<(Range<usize>, HighlightStyle)>) {
    let (text, runs) = marked(text);
    (text, runs.iter().map(|(r, t)| (r.clone(), HighlightStyle { color: Some(tone_ink(*t).into()), font_weight: (*t != Tone::Range).then_some(FontWeight::SEMIBOLD), ..HighlightStyle::default() })).collect())
}
/// Every line of a mod, with the game's words in it underlined: each has its meaning on hover, a skill its tooltip.
pub fn told_lines(id: &str, text: &str, poe2: bool) -> Div {
    div().flex().flex_col().min_w_0().children(text.split('\n').enumerate().map(|(i, l)| {
        if radius_split(l).is_some() { return mod_line(i, l, false) }
        let (words, inks) = coloured(l);
        div().relative().min_w_0().children(said(l)).child(explained_in(SharedString::from(format!("{id}-{i}")), words, inks, &[], poe2)).into_any_element()
    }))
}
/// A mod's row on hover: the tooltip of the skill it gives, or else `hint`.
pub fn says(d: Stateful<Div>, text: &str, poe2: bool, hint: Option<SharedString>) -> Stateful<Div> {
    match (skill_tip(text, poe2), hint) { (Some(skill), _) => d.tooltip(skill), (None, Some(h)) => d.tooltip(tip(h)), _ => d }
}
/// Its words, for a test to find it by.
fn said(text: &str) -> Option<impl IntoElement + use<>> { word(|| marked(text).0) }
/// Every line of a mod's text, one under the other.
pub fn lines(text: &str) -> Div { div().flex().flex_col().min_w_0().children(text.split('\n').map(|l| div().relative().children(said(l)).child(line(l)))) }
/// The same on one line.
pub fn one_line(text: &str) -> String { text.replace('\n', " / ") }

/// One line in a list. A radius jewel's repeated lead becomes a tag, with the whole wording on hover.
pub fn mod_line(at: usize, text: &str, narrow: bool) -> AnyElement {
    let Some((kind, rest)) = radius_split(text) else { return div().relative().min_w_0().children(said(text)).child(line(text)).into_any_element() };
    let ink = if kind == "Notable" { c(0xe6c27a) } else { c(0xa9a296) };
    div().placed(("radius", at)).flex().items_center().gap(px(if narrow { 4. } else { 6. })).min_w_0().tooltip(tip(text.to_owned()))
        .child(div().flex().flex_none().justify_center().when(!narrow, |d| d.w(woke_ui::look::wide(50.))).px(px(if narrow { 3. } else { 4. })).rounded(px(3.)).border_1().border_color(dim(ink, 0.4)).bg(dim(ink, 0.12)).body(XS).text_color(ink).child(kind))
        .child(div().flex_1().min_w_0().child(line(rest))).into_any_element()
}
pub fn mod_lines(text: &str) -> Div { div().flex().flex_col().min_w_0().children(text.split('\n').enumerate().map(|(i, l)| mod_line(i, l, false))) }

/// A tag in its own colour.
pub fn tag(ink: Rgba) -> Div { div().flex().flex_none().items_center().gap(px(4.)).px(px(6.)).rounded(px(2.)).border_1().border_color(dim(ink, 0.55)).bg(dim(ink, 0.12)).text_color(ink).num(XS).semibold().whitespace_nowrap() }
/// The round "?" with its words on hover.
pub fn help(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Stateful<Div> {
    let text: SharedString = text.into();
    div().placed(id).flex().flex_none().items_center().justify_center().size(px(13.)).rounded_full().border_1().border_color(LINE_STRONG).num(px(9.)).bold().text_color(DIM).hover(|s| s.text_color(FG).border_color(DIM)).cursor(woke_ui::cursors::HELP).child("?").tooltip(tip(text))
}
pub fn caret(open: bool) -> Div { div().flex().flex_none().items_center().justify_center().w(px(13.)).text_color(DIM).child(icon(if open { '\u{f078}' } else { '\u{f054}' }, px(9.))) }
/// The little corner on an icon that has more under it.
pub fn more() -> Div { div().child(icon('\u{f0da}', px(9.))) }
/// Slots as dots: filled taken, hollow open, red when none is.
pub fn pips(s: Slots) -> Div {
    div().flex().flex_none().items_center().gap(px(3.)).children((0..s.limit).map(|n| {
        let d = div().size(px(7.)).rounded_full();
        if n >= s.used { d.border_1().border_color(GOLD_FADE) } else { d.bg(if s.full() { FULL } else { GOLD }) }
    }))
}

pub fn boxed() -> Div { div().flex().flex_col().border_1().border_color(FRAME).rounded(px(3.)).bg(BOX_GROUND) }
/// The gold head of a box.
pub fn head_bar(d: Stateful<Div>, size: Pixels) -> Stateful<Div> {
    d.flex().flex_none().items_center().gap(px(8.)).px(px(12.)).py(px(4.)).label(size).text_color(GOLD).bg(vertical(ca(0xe2bb5e, 0.12), ca(0xe2bb5e, 0.03))).border_b_1().border_color(FRAME)
}
/// How many a search found, in a head.
pub fn count_of(n: usize) -> Div { div().flex_none().num(SM).text_color(if n > 0 { FG } else { FAINT }).child(format!("{n} found")) }
pub fn small(text: impl Into<SharedString>) -> Div { div().body(SM).text_color(DIM).child(text.into()) }
/// The same at the right of a gold heading, in the heading's letters.
pub fn head_note(text: impl Into<SharedString>, size: Pixels) -> Div { div().label(size).text_color(DIM).child(text.into()) }
pub fn grow() -> Div { div().flex_1() }

/// What a source of mods is known by: the item that brings them, with its tooltip, or the bench's hammer.
pub enum Face<'a> { Item(&'a str, char), Hammer }
/// The same head with its picture, in a frame of the source's colour.
pub fn source_head(u: &U, part: &Part, ink: Rgba, title: impl IntoElement, count: usize, face: Face) -> Stateful<Div> {
    let frame = div().placed("face").flex().flex_none().items_center().justify_center().size(px(30.)).border_1().border_color(dim(ink, 0.5)).rounded(px(3.)).bg(WELL);
    let frame = match face { Face::Item(name, instead) => named(frame, name).child(pic(name, 26., instead)), Face::Hammer => frame.child(hammer(26.)) };
    head_of(u, Fold::Part(part.clone()), "head", ink, Some(frame), title, count)
}
/// A little head that folds what is under it: a source of mods, in its colour.
pub fn group_head(u: &U, fold: Fold, id: impl Into<ElementId>, ink: Rgba, title: impl IntoElement, count: usize) -> Stateful<Div> { head_of(u, fold, id, ink, None, title, count) }
fn head_of(u: &U, fold: Fold, id: impl Into<ElementId>, ink: Rgba, face: Option<Stateful<Div>>, title: impl IntoElement, count: usize) -> Stateful<Div> {
    let open = u.s.folds.open(&fold) || !u.own.words.is_empty();
    div().placed(id).flex().flex_none().items_center().gap(px(8.)).px(px(8.)).py(px(3.)).body(MD).bg(dim(ink, 0.12)).border_b_1().border_color(dim(ink, 0.35)).cursor(woke_ui::cursors::ROW).hover(move |s| s.bg(dim(ink, 0.2))).reach().on_click(u.click(move || Do::Fold(fold.clone())))
        .child(caret(open)).children(face).child(div().semibold().text_color(ink).child(title)).child(tag(ink).child(count.to_string()))
}
pub fn group(lit: bool) -> Div {
    div().flex().flex_none().flex_col().border_1().rounded(px(2.)).overflow_hidden().map(|d| if lit { d.bg(c(0x0c0a08)).border_color(dim(ACCENT, 0.8)).shadow(vec![shadow(0., 0., 12., 0., dim(ACCENT, 0.25), false)]) } else { d.border_color(LINE) })
}

/// The picture of what is called so.
pub fn pic(name: &str, size: f32, instead: char) -> AnyElement { art(&Named::new(name.to_owned()), size, instead) }
/// A line after the picture of the orb that gave it.
pub fn after_orb(orb: &str, id: impl Into<ElementId>, words: impl IntoElement) -> Div {
    div().relative().flex().justify_center().items_center().gap(px(5.)).child(named(div().placed(id).flex_none(), orb).child(pic(orb, 18., '\u{f219}'))).child(div().min_w_0().child(words))
}
/// Something of an item's: its tooltip on hover.
pub fn named(d: Stateful<Div>, name: &str) -> Stateful<Div> { tipped(d, Named::new(name.to_owned())) }
/// One to pick: its tooltip waits `ms`, so it isn't in the way of picking, and shows with a currency in hand too.
pub fn to_pick(d: Stateful<Div>, name: &str, ms: u64) -> Stateful<Div> { tipped_in_hand(d, Named::new(name.to_owned()), Duration::from_millis(ms)) }
/// 17500 as "17,500".
fn thousands(n: i32) -> String { if n < 1000 { n.to_string() } else { format!("{},{:03}", n / 1000, n % 1000) } }
pub const HAMMER: char = '\u{f6e3}';
/// What an action is drawn as: itself, or the first thing it takes; the crafting bench is a hammer.
pub fn face(a: &Action, size: f32) -> AnyElement {
    if a.group == Group::Craft && a.cost.is_empty() { return hammer(size) }
    pic(a.art(), size, '\u{f51e}')
}
pub fn hammer(size: f32) -> AnyElement { div().flex().flex_none().items_center().justify_center().size(px(size)).text_color(GOLD).child(icon(HAMMER, px(size * 0.62))).into_any_element() }
/// "300× Primal Crystallised Lifeforce and 1× Sacred Crystallised Lifeforce".
pub fn cost_words<'a>(all: impl IntoIterator<Item = (i32, &'a str)>) -> String { all.into_iter().map(|(n, of)| format!("{}× {of}", thousands(n))).collect::<Vec<_>>().join(" and ") }
/// So many of each, each with its picture and its tooltip.
pub fn cost_row(id: &str, all: &[(i32, &str)], size: f32) -> Div {
    div().flex().flex_none().items_center().gap(px(6.)).children(all.iter().enumerate().map(|(n, (many, of))| named(div().placed(SharedString::from(format!("{id}-{n}"))), of).flex().flex_none().items_center().gap(px(3.)).num(SM).text_color(DIM).child(thousands(*many)).child(pic(of, size, '\u{f51e}'))))
}
/// The item's own name, with its tooltip.
pub fn name_of(id: impl Into<ElementId>, name: &str) -> Stateful<Div> { named(name_alone(id, name), name) }
/// The same without its tooltip.
pub fn name_alone(id: impl Into<ElementId>, name: &str) -> Stateful<Div> { let text = name.to_owned(); div().placed(id).min_w_0().truncate().children(word(move || text)).child(name.to_owned()) }

impl U {
    pub fn worth(&self, name: &str) -> Option<f64> { self.s.worth.get(name).copied() }
    /// What all of these cost; None when one has no price.
    pub fn sum(&self, all: &[Str]) -> Option<f64> { all.iter().map(|n| self.worth(n)).sum() }
    /// What so many of each cost.
    pub fn cost<'a>(&self, all: impl IntoIterator<Item = (i32, &'a str)>) -> Option<f64> { all.into_iter().map(|(n, of)| self.worth(of).map(|w| w * n as f64)).sum() }
    /// What a step took.
    pub fn spent(&self, s: &crate::sim::Step) -> Option<f64> { if !s.cost.is_empty() { self.cost(s.cost.iter().map(|c| (c.0, &*c.1))) } else if s.uses.is_empty() { self.worth(s.used.as_ref()?) } else { self.sum(&s.uses) } }
    /// A price, or a dash that says there is none. `of`: a Divine Orb's own is in chaos.
    pub fn money(&self, id: impl Into<ElementId>, chaos: Option<f64>, of: &str) -> Stateful<Div> {
        let d = div().placed(id).flex().flex_none().num(SM).text_color(FG);
        match chaos {
            Some(v) => d.child(window_price(&self.s.rates.format(v, if of == "Divine Orb" { Show::Chaos } else { Show::Auto }, of == "Exalted Orb"), SM.into(), self.poe2)),
            None => d.text_color(FAINT).child("–").tooltip(tip("No price on poe.ninja")),
        }
    }
}
/// The box a field stands in, as wide as its row.
pub fn field_box(field: &Entity<Field>, focused: bool) -> Div { woke_ui::text_input::well(focused).flex().items_center().h(woke_ui::look::tall(24.)).px(px(7.)).child(div().flex_1().min_w_0().child(field.clone())) }
/// The gold button.
pub fn primary(id: impl Into<ElementId>) -> Stateful<Div> { woke_ui::widgets::button(id).reach() }
pub trait Off { /** Pale, with no hand over it. */ fn off(self, off: bool) -> Self; }
impl Off for Stateful<Div> { fn off(self, off: bool) -> Self { self.when(off, |d| d.opacity(0.4).cursor_default()) } }
/// The head of a box under the card: a caret, a picture and its name; a click folds it.
pub fn fold_head(u: &U, fold: Fold, id: &'static str, icon: &str, instead: char, title: &'static str, count: Option<usize>) -> Stateful<Div> {
    let open = u.s.folds.open(&fold);
    head_bar(div().placed(id), MD).gap(px(6.)).px(px(8.)).when(!open, |d| d.border_color(NONE)).cursor_pointer().hover(|s| s.text_color(GOLD_HI)).reach().on_click(u.click(move || Do::Fold(fold.clone())))
        .child(caret(open)).child(pic(icon, 18., instead)).child(title).children(count.map(|n| div().num(XS).text_color(FAINT).child(n.to_string()))).child(grow())
}
/// A place in a range, as a bar.
pub fn part_of(p: f64, most: f64, least: f32) -> f32 { if p > 0. && most > 0. { ((p / most) as f32).max(least) } else { 0. } }
