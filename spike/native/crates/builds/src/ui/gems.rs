//! A gem's name wherever a build has one: in its colour, with its picture, the
//! game's tooltip at that level, and how yours compares.
use super::BuildsWindow;
use super::bits::colour;
use crate::character::Have;
use crate::feature::Shown;
use crate::open::Open;
use gpui::{AnyElement, ElementId, Rgba, SharedString, Stateful, div, prelude::*, px};
use woke_pob::gems::{Gems, ways_to};
use woke_pob::model::{chain, ordered};
use woke_pob::parse::{Gem, Group};
use woke_ui::parts::item::{self, Named, names};
use woke_ui::parts::look::*;
use woke_ui::places::{Placed as _, word};

/// "Inspiration" is "Inspiration Support" in the game's data.
pub fn full_name(name: &str, poe2: bool) -> String { if poe2 { name.into() } else { Gems::load().find(name).map_or_else(|| name.into(), |k| k.name) } }
fn letter(name: &str, s: &Shown) -> String {
    if s.poe2 { s.gems2.as_ref().map_or('w', |g| g.colour(name)).to_string() } else { Gems::load().find(name).map_or("w", |k| k.colour).to_string() }
}
fn ink(letter: &str) -> Rgba { match letter { "r" => gpui::rgb(0xea6f5f), "g" => gpui::rgb(0x72cf64), "b" => gpui::rgb(0x7fa8f2), _ => gpui::rgb(0xe6e2d8) } }

#[derive(Default)]
pub struct How {
    pub level: Option<f64>,
    pub quality: Option<f64>,
    /// In place of where to get it.
    pub note: Option<String>,
    pub off: bool,
    pub struck: bool,
    /// Its row says the level at its end, yours too.
    pub column: bool,
    pub small: bool,
}
/// Yours is lower or missing. None: it's there, or it isn't compared.
pub enum Yours { Lower(Have), Missing }
impl Yours {
    pub fn text(&self) -> String { match self { Yours::Lower(h) => h.short.clone(), Yours::Missing => "none".into() } }
    pub fn ink(&self) -> Rgba { match self { Yours::Lower(_) => WARN, Yours::Missing => ACCENT } }
}
/// Whether the gems are marked by your character's.
pub fn marks(s: &Shown) -> bool { !s.poe2 && s.character.signed_in && s.character.gems.is_some() && s.mine()["characterGemMarks"] == true }
pub fn yours(s: &Shown, name: &str, level: Option<f64>, quality: Option<f64>) -> Option<Yours> {
    if !marks(s) { return None }
    match s.character.gems.as_ref()?.have(name, level, quality) { None => Some(Yours::Missing), Some(h) if h.behind.is_empty() => None, Some(h) => Some(Yours::Lower(h)) }
}
/// The tooltip's last line.
fn yours_note(s: &Shown, name: &str, how: &How) -> Option<String> {
    if !marks(s) || how.off || how.struck { return None }
    let who = s.character.read.as_ref().map_or("Your character", |r| &r.name);
    Some(match s.character.gems.as_ref()?.have(name, how.level, how.quality) {
        None => format!("{who} doesn't socket it"),
        Some(h) => format!("Yours ({who}): {}{}", if h.yours.is_empty() { "socketed" } else { &h.yours }, if h.behind.is_empty() { String::new() } else { format!(" · {}", h.behind) }),
    })
}

impl BuildsWindow {
    pub(super) fn gem(&self, s: &Shown, o: &Open, id: impl Into<ElementId>, name: &str, how: How) -> Stateful<gpui::Div> {
        let whole = full_name(name, s.poe2);
        let level = how.level.unwrap_or(1.);
        let mut variant = match how.quality.filter(|q| *q > 0.) { Some(q) => format!("{level}/{q}"), None => level.to_string() };
        // Those are always corrupted.
        if name.starts_with("Vaal ") { variant.push('c') }
        let place = || (!s.poe2).then(|| Gems::load().find(name).map(|_| ways_to(name, &o.class).join("\n"))).flatten();
        let note = [how.note.clone().or_else(place), yours_note(s, name, &how)].into_iter().flatten().collect::<Vec<_>>().join("\n");
        let mut named = Named::new(whole).kind(Some("SkillGem")).variant(Some(variant));
        if !note.is_empty() { named = named.note(note) }
        let (size, text) = (if how.small { 16. } else { 20. }, SharedString::from(name.to_string()));
        let mine = if how.off || how.struck || how.column { None } else { yours(s, name, how.level, how.quality) };
        let art = item::art(&named, size, ' ');
        let d = div().placed(id).flex().items_center().gap(px(5.)).min_w_0().max_w_full().text_color(ink(&letter(name, s))).when(how.off, |d| d.opacity(0.5)).child(art)
            .child(div().min_w_0().truncate().when(how.struck, |d| d.line_through()).children(word(|| text.clone())).child(text))
            .children(mine.map(|m| div().flex_none().num(XS).text_color(m.ink()).child(m.text())));
        names(d, named, &self.at.popups, Vec::new)
    }
    /// The gems of one link under each other, joined as sockets are. PoB knows the group and no sockets, so the dots have the gems' colours.
    pub(super) fn chain(&self, s: &Shown, o: &Open, id: impl Into<ElementId>, g: &Group) -> AnyElement {
        let all = chain(g);
        let on = |i: usize| g.enabled && all.get(i).is_some_and(|x| x.enabled);
        let line = |(i, x): (usize, &&Gem)| {
            let c = colour(&letter(&x.name, s));
            let mine = if x.enabled { yours(s, &x.name, x.level, x.quality) } else { None };
            let level = x.level.map(|l| div().ml_auto().flex().flex_none().num(XS).text_color(FAINT)
                .children(mine.map(|m| div().text_color(m.ink()).child(m.text())).map(|d| div().flex().child(d).child(div().px(px(3.)).child("·")))).child(format!("{l}/{}", x.quality.unwrap_or(0.))));
            div().relative().flex().items_center().gap(px(6.)).min_w_0().h(woke_ui::look::tall(20.))
                .child(div().flex_none().size(px(8.)).rounded_full().map(|d| if on(i) { d.bg(c) } else { d.border_1().border_color(FAINT) }))
                .when(on(i) && on(i + 1), |d| d.child(div().absolute().left(px(3.)).w(px(2.)).top(woke_ui::look::tall(14.)).h(woke_ui::look::tall(12.)).bg(FAINT)))
                .child(self.gem(s, o, ("gem", i), &x.name, How { level: x.level, quality: x.quality, off: !x.enabled, struck: !x.enabled, column: true, small: true, ..How::default() })).children(level)
        };
        div().id(id).flex().flex_col().min_w_0().when(!g.enabled, |d| d.opacity(0.5)).children((!g.label.is_empty()).then(|| super::bits::dim(g.label.clone())))
            .children(all.iter().enumerate().map(line)).into_any_element()
    }
}
/// A link's skills, and what supports them, each gem once.
pub fn split(g: &Group) -> (Vec<&Gem>, Vec<&Gem>) { ordered(g).partition(|x| !x.support) }
/// The colours of a link's gems, for its dots.
pub fn colours(g: &Group, s: &Shown) -> Vec<String> { ordered(g).map(|x| letter(&x.name, s)).collect() }
