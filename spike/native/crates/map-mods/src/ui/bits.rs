//! What Map mods' tabs and its card share: the rating chip, the pictures of what a mod adds, a map's own numbers.
use super::Tell;
use crate::bonus::Bonus;
use crate::feature::Do;
use crate::poe2::Reward;
use crate::search::Number;
use crate::token::Min;
use gpui::{AnyElement, App, Div, ElementId, Entity, MouseButton, MouseDownEvent, Rgba, SharedString, Stateful, Window, div, prelude::*, px, relative};
use woke_price::maps::num;
use woke_price::maps::settings::Rating;
use woke_ui::parts::item::{Named, art};
use woke_ui::parts::look::*;
use woke_ui::parts::popup::{Popups, item, open_menu};
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::states::{empty_with, sign, skeleton};
use woke_ui::parts::{On, on};
use woke_ui::places::Placed as _;
use woke_ui::widgets::{button, picture, tip};

pub const PAD: f32 = 12.;
/// A chip's width, for rows without one.
pub const CHIP: f32 = 37.4;
const RARITY: Rgba = c(0xe3b95a);
const MONSTERS: Rgba = c(0xb48cff);
const WAYSTONES: Rgba = c(0x9cc2e6);
const REVIVES: Rgba = c(0xe06a6a);

pub fn ink(r: Rating) -> Rgba { match r { Rating::Deadly => DOWN, Rating::Warn => WARN, Rating::Good => UP, Rating::Ok => DIM } }
/// Over the mods with it.
pub fn heading(r: Rating) -> &'static str { if r == Rating::Ok { "Not rated" } else { r.word() } }

/// A mod's rating: a click makes it the next, a right-click picks. `profile`: where it's saved, on hover.
pub fn rate_chip(id: impl Into<ElementId>, now: Rating, profile: Option<&str>, popups: &Entity<Popups>, set: On<Rating>) -> Stateful<Div> {
    let title = format!("{}. Click for the next: Bad, Care, Want, none; right-click to pick{}.", now.title(), profile.map_or(String::new(), |p| format!(". Saved to {p}")));
    let (popups, pick) = (popups.clone(), set.clone());
    let none = now == Rating::Ok;
    woke_panel::rating_box(div().placed(id), now).w(px(CHIP)).flex().justify_center().cursor_pointer().reach().hover(move |s| if none { s.border_color(LINE_STRONG).text_color(FG) } else { s })
        .tooltip(tip(title)).child(now.word()).on_click(move |_, w, cx| { cx.stop_propagation(); set(now.next(), w, cx) })
        .on_mouse_down(MouseButton::Right, move |e: &MouseDownEvent, _, cx| {
            cx.stop_propagation();
            let entries = [Rating::Deadly, Rating::Warn, Rating::Good, Rating::Ok].map(|r| { let pick = pick.clone(); item(heading(r), on(move |(), w: &mut Window, cx: &mut App| if r != now { pick(r, w, cx) })).checked(r == now).into() });
            open_menu("rate", entries.into(), e.position, &popups, cx);
        })
}

/// A small picture: the app's own, an item's, or a sign.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pic { Own(&'static str), Item(&'static str), Sign(char, Rgba) }
impl Pic {
    pub fn draw(self, size: f32) -> AnyElement {
        match self { Pic::Own(p) => picture(p, size), Pic::Item(n) => art(&Named::new(n), size, '\u{f279}'), Pic::Sign(s, ink) => icon(s, px(size * 0.75)).flex_none().text_color(ink).into_any_element() }
    }
}
pub fn bonus_pic(b: Bonus) -> Pic {
    match b {
        Bonus::Drops => Pic::Own("increased.png"), Bonus::Rarity => Pic::Item("Orb of Alchemy"), Bonus::Pack => Pic::Item("Bestiary Scarab of the Herd"), Bonus::Currency => Pic::Own("chaos.png"),
        Bonus::Threads => Pic::Item("Ambush Scarab"), Bonus::Maps => Pic::Own("maps/normal.png"), Bonus::DivCards => Pic::Item("Stacked Deck"), Bonus::Scarabs => Pic::Item("Ambush Scarab of Containment"),
    }
}
/// Quality has none: a letter stands for it.
pub fn min_pic(m: Min) -> Option<Pic> {
    Some(bonus_pic(match m { Min::Quantity => Bonus::Drops, Min::Rarity => Bonus::Rarity, Min::PackSize => Bonus::Pack, Min::Currency => Bonus::Currency, Min::Scarabs => Bonus::Threads, Min::Maps => Bonus::Maps, Min::DivCards => Bonus::DivCards, Min::Quality => return None }))
}
pub fn reward_ink(r: Reward) -> Rgba { match r { Reward::Rarity => RARITY, Reward::Pack => UP, Reward::Monsters => MONSTERS, Reward::Effect => DOWN, Reward::Waystones => WAYSTONES } }
pub fn reward_pic(r: Reward) -> Pic { Pic::Sign(match r { Reward::Rarity => '\u{f3a5}', Reward::Pack => '\u{f0c0}', Reward::Monsters => '\u{f005}', Reward::Effect => '\u{f54c}', Reward::Waystones => '\u{f279}' }, reward_ink(r)) }
pub fn number_pic(n: Number) -> Pic { match n { Number::Rarity => reward_pic(Reward::Rarity), Number::Pack => reward_pic(Reward::Pack), Number::Waystones => reward_pic(Reward::Waystones), Number::Revives => Pic::Sign('\u{f004}', REVIVES) } }
/// What a waystone mod adds, as pictures with their numbers.
pub fn rewards(id: impl Into<SharedString>, all: impl Iterator<Item = (Reward, f64)>) -> Div {
    let id: SharedString = id.into();
    div().flex().flex_none().gap(px(6.)).num(XS).text_color(DIM).whitespace_nowrap().children(all.enumerate().map(|(i, (r, n))| {
        div().id((id.clone(), i)).flex().items_center().gap(px(2.)).child(reward_pic(r).draw(13.)).child(format!("{}%", num(n))).tooltip(tip(format!("{}% more {}", num(n), r.word())))
    }))
}

/// A heading of a part: small capitals, quiet.
pub fn group(words: impl Into<SharedString>) -> Div { div().flex_none().label(MD).text_color(GOLD).child(words.into()) }
/// A small round tag.
pub fn pill(id: impl Into<ElementId>, tone: Option<Rgba>) -> Stateful<Div> {
    div().placed(id).flex().flex_none().items_center().gap(px(4.)).max_w_full().px(px(7.)).num(XS).line_height(px(17.)).rounded_full().border_1().whitespace_nowrap()
        .map(|d| match tone { Some(t) => d.text_color(t).border_color(Rgba { a: 0.45, ..t }).bg(Rgba { a: 0.1, ..t }), None => d.text_color(DIM).border_color(LINE) })
}
pub fn warn() -> Div { icon('\u{f071}', XS) }
/// How full something is, of 1.
pub fn meter(part: f32, high: f32, tone: Rgba) -> Div { div().flex_1().h(px(high)).rounded(px(2.)).bg(PANEL_3).overflow_hidden().child(div().h_full().rounded(px(2.)).bg(tone).w(relative(part.clamp(0., 1.)))) }
/// A small button of the app's own look.
pub fn small(id: impl Into<ElementId>, sign: Option<char>, words: impl Into<SharedString>, lit: bool, off: bool) -> Stateful<Div> {
    button(id).h(woke_ui::look::tall(22.)).gap(px(5.)).label(SM).when(lit, |d| d.bg(BEVEL_PRIMARY).border_color(FRAME_LIT).text_color(GOLD_HI)).children(sign.map(|s| icon(s, XS))).child(words.into())
        .map(|d| if off { d.opacity(0.45).cursor_default() } else { d.reach() })
}
/// A list while its file is read, or when that failed.
pub fn waiting(failed: bool, what: &str, tell: &Tell) -> Div {
    if !failed { return skeleton("map-mods-loading", 8) }
    let tell = tell.clone();
    empty_with(Some(sign('\u{f071}')), format!("Couldn't load {what}."), vec![small("try-again", Some('\u{f01e}'), "Try again", false, false).on_click(move |_, _, _| tell(Do::Again)).into_any_element()])
}
/// The right-hand side of a tab: parts under each other, a line between them.
pub fn part(first: bool) -> Div { div().flex().flex_col().flex_none().gap(px(7.)).px(px(PAD)).py(px(10.)).when(!first, |d| d.border_t_1().border_color(LINE)) }
pub fn hint(words: impl Into<SharedString>) -> Div { div().num(XS).line_height(relative(1.4)).text_color(DIM).child(words.into()) }
/// "P" or "S", a prefix or a suffix.
pub fn affix(prefix: bool) -> Div {
    let tone = if prefix { INFO } else { UNIQUE };
    div().flex().flex_none().justify_center().min_w(px(15.)).num(XS).line_height(px(14.)).font_weight(gpui::FontWeight::BOLD).rounded(px(2.)).border_1().border_color(tone).text_color(tone).child(if prefix { "P" } else { "S" })
}
