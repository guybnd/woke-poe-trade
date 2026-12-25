//! The long lists: only the rows in sight are made, and a row may be as tall as its text needs.
use super::bits::*;
use crate::poe2::Tip;
use crate::poe2::trials::Danger;
use crate::token::cost;
use gpui::{AnyElement, App, Entity, ListAlignment, ListState, MouseButton, MouseDownEvent, Rgba, SharedString, Window, div, list, prelude::*, px};
use std::rc::Rc;
use woke_price::maps::settings::Rating;
use woke_ui::parts::item::{Named, art};
use woke_ui::parts::look::*;
use woke_ui::parts::popup::{Entry, Popups, item, open_menu};
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::{On, on};
use woke_ui::places::{Placed as _, word};
use woke_ui::widgets::tip;

/// A number of a row, under its column's picture.
#[derive(Clone, Debug, PartialEq)]
pub struct Cell { pub text: SharedString, pub pic: Option<Pic>, pub ink: Rgba, pub light: f32, pub wide: f32, pub title: SharedString }
/// How the stash search finds the mod.
#[derive(Clone, Debug, PartialEq)]
pub enum Found { By(SharedString), Trimmed, Not }
#[derive(Clone, Debug, PartialEq)]
pub struct Mod {
    pub key: String,
    /// It has a name of its own.
    pub name: Option<SharedString>,
    pub text: SharedString,
    /// After the text: only on tier 17, desecrated, an upside.
    pub tag: Option<(SharedString, Rgba, bool)>,
    pub tip: Tip,
    pub rating: Rating,
    pub cells: Vec<Cell>,
    /// None: the list has no column for it.
    pub found: Option<Found>,
    /// At its end: what rolls it, and what it adds.
    pub tablets: Option<Vec<SharedString>>,
    pub rewards: Vec<(crate::poe2::Reward, f64)>,
    /// Which list its rating is in, where one tab shows two.
    pub second: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Trial { pub key: String, pub name: SharedString, pub line: SharedString, pub tag: Option<&'static str>, pub tip: Tip, /** What the app says. */ pub new: Danger, pub own: Option<Danger> }
#[derive(Clone, Debug, PartialEq)]
pub enum Row { Head(SharedString, Rgba), Mod(Box<Mod>), Trial(Box<Trial>), Words(SharedString) }
impl Row {
    fn is(&self) -> (u8, &str) { match self { Row::Head(..) => (0, ""), Row::Mod(m) => (1 + u8::from(m.second), &m.key), Row::Trial(t) => (3, &t.key), Row::Words(w) => (4, w) } }
}
/// The mods with a heading over each rating, as `order` has them: not always the ratings shown, so that a row stays under the mouse.
pub fn by_rating(mods: Vec<Mod>, order: impl Fn(&str) -> Rating, most: usize) -> Vec<Row> {
    let of: Vec<Rating> = mods.iter().map(|m| order(&m.key)).collect();
    let mut rows = vec![];
    if of.iter().all(|r| *r == Rating::Ok) { rows.extend(mods.into_iter().map(|m| Row::Mod(m.into()))) } else {
        let mut mods: Vec<Option<Mod>> = mods.into_iter().map(Some).collect();
        for r in [Rating::Deadly, Rating::Warn, Rating::Good, Rating::Ok] {
            let n = of.iter().filter(|o| **o == r).count();
            if n == 0 { continue }
            rows.push(Row::Head(format!("{} · {n}", heading(r)).into(), ink(r)));
            rows.extend(mods.iter_mut().zip(&of).filter(|(_, o)| **o == r).filter_map(|(m, _)| m.take()).map(|m| Row::Mod(m.into())));
        }
    }
    let over = rows.iter().skip(most).filter(|r| matches!(r, Row::Mod(_))).count();
    rows.truncate(most);
    if over > 0 { rows.push(Row::Words(format!("{over} more. Search to narrow the list.").into())) }
    rows
}

/// About how high a row is, for how far down the scroll bar shows: the real heights take its place as they are drawn.
const NEAR: f32 = 32.;
pub struct Rows { state: ListState, all: Rc<Vec<Row>> }
impl Default for Rows { fn default() -> Rows { Rows { state: ListState::new(0, ListAlignment::Top, px(200.)), all: Rc::default() } } }
/// What a row does.
#[derive(Clone)]
pub struct Does { pub rate: On<(bool, String, Rating)>, pub trial: On<(String, Danger)>, pub profile: Option<SharedString>, pub popups: Entity<Popups> }
impl Rows {
    pub fn set(&mut self, all: Vec<Row>) {
        if *self.all == all { return }
        // The same rows with other ratings stay where they are.
        let same = self.all.len() == all.len() && self.all.iter().zip(&all).all(|(a, b)| a.is() == b.is());
        if !same { self.state.reset_with_uniform_height(all.len(), px(NEAR)) }
        self.all = Rc::new(all);
    }
    /// How much of what is over the list a scroll bar takes from the list.
    pub fn bar(&self) -> gpui::Pixels { if self.state.has_bar() { woke_ui::look::BAR } else { px(0.) } }
    pub fn is_empty(&self) -> bool { self.all.is_empty() }
    pub fn draw(&self, does: Does) -> AnyElement {
        let all = self.all.clone();
        list(self.state.clone(), move |i, w, cx| all.get(i).map_or_else(|| div().into_any_element(), |r| draw(i, r, &does, w, cx))).flex_1().min_h_0().into_any_element()
    }
}
pub fn line() -> gpui::Div { div().flex().w_full().items_center().gap(px(8.)).px(px(PAD)).py(px(3.)).border_b_1().border_color(LINE_SOFT) }
fn draw(i: usize, row: &Row, does: &Does, _: &mut Window, _: &mut App) -> AnyElement {
    match row {
        Row::Head(words, ink) => div().px(px(PAD)).pt(px(6.)).pb(px(3.)).body(XS).semibold().text_color(*ink).children(word(|| words.clone())).child(words.clone()).into_any_element(),
        Row::Words(words) => div().p(px(8.)).body(XS).text_color(DIM).text_center().child(words.clone()).into_any_element(),
        Row::Mod(m) => {
            let (rate, key, second) = (does.rate.clone(), m.key.clone(), m.second);
            let set = on(move |r: Rating, w: &mut Window, cx: &mut App| rate((second, key.clone(), r), w, cx));
            let quiet = m.rating == Rating::Ok;
            line().child(rate_chip(("rate", i), m.rating, does.profile.as_deref(), &does.popups, set))
                .child(text(i, m.name.clone(), &m.text, quiet, m.tag.as_ref(), &m.tip))
                .children((!m.cells.is_empty()).then(|| div().flex().flex_none().gap(px(8.)).children(m.cells.iter().enumerate().map(|(n, c)| div().id(("cell", i * 10 + n)).flex().flex_none().items_center().justify_end().gap(px(2.)).w(px(c.wide)).num(SM).text_color(c.ink).opacity(c.light)
                    .children(c.pic.map(|p| p.draw(15.))).child(c.text.clone()).tooltip(tip(c.title.clone()))))))
                .children(m.found.as_ref().map(|f| found(i, f)))
                .children(m.tablets.as_ref().map(|all| div().flex().flex_none().gap(px(8.)).body(XS).text_color(DIM).whitespace_nowrap().map(|d| if all.is_empty() { d.items_center().gap(px(3.)).child(icon('\u{f5fd}', XS)).child("Any tablet") }
                    else { d.children(all.iter().map(|t| div().flex().items_center().gap(px(3.)).child(art(&Named::new(format!("{t} Tablet")), 15., '\u{f5fd}')).child(t.clone()))) })))
                .when(!m.rewards.is_empty(), |d| d.child(rewards(format!("adds-{i}"), m.rewards.iter().copied())))
                .into_any_element()
        }
        Row::Trial(t) => line().child(danger(i, t, does)).child(text(i, Some(t.name.clone()), &t.line, t.own.is_none(), None, &t.tip)).children(t.tag.map(|w| div().flex_none().body(XS).text_color(FAINT).child(w))).into_any_element(),
    }
}
fn text(i: usize, name: Option<SharedString>, words: &SharedString, quiet: bool, tag: Option<&(SharedString, Rgba, bool)>, t: &Tip) -> AnyElement {
    let one_line = name.is_some();
    let d = div().placed(("mod", i)).flex_1().min_w_0().body(MD).line_height(px(17.5)).children(word(|| words.clone())).tooltip(woke_panel::mod_tip(t.head.clone(), &t.text.join("\n"), t.notes.clone()));
    let tag = tag.map(|(w, ink, boxed)| div().flex_none().body(XS).line_height(px(15.)).text_color(*ink).when(*boxed, |d| d.px(px(4.)).rounded(px(2.)).border_1().border_color(Rgba { a: 0.45, ..*ink })).child(w.clone()));
    let ink = if quiet { DIM } else { FG };
    if one_line {
        d.flex().items_baseline().gap(px(8.)).children(name.map(|n| div().flex_none().semibold().text_color(MOD_CRAFTED).child(n))).child(div().min_w_0().truncate().text_color(ink).child(words.clone())).children(tag).into_any_element()
    } else { d.flex().items_center().gap(px(6.)).child(div().min_w_0().text_color(ink).child(words.clone())).children(tag).into_any_element() }
}
pub const FOUND: f32 = 58.;
fn found(i: usize, f: &Found) -> AnyElement {
    let d = div().id(("found", i)).flex_none().w(px(FOUND)).truncate().body(XS);
    match f {
        Found::By(t) => d.mono(XS).text_color(FAINT).child(t.clone()).tooltip(tip(format!("Searched as \"{t}\", {} characters", cost(t)))).into_any_element(),
        Found::Trimmed => d.text_color(WARN).child("trimmed").tooltip(tip("Left out to fit the search")).into_any_element(),
        Found::Not => d.into_any_element(),
    }
}
/// A trial's chip: the app's word for it, or the player's with a gold corner.
fn danger(i: usize, t: &Trial, does: &Does) -> AnyElement {
    let wide = px(48.4);
    if t.new == Danger::Trade {
        return div().id(("trade-off", i)).flex().flex_none().justify_center().w(wide).body(XS).line_height(px(16.5)).border_1().border_color(LINE).rounded(px(2.)).text_color(DIM).child("Trade-off").tooltip(tip("A wager trades rewards for danger: nothing to rate")).into_any_element();
    }
    let now = t.own.unwrap_or(t.new);
    let how = "Click for the next: Mild, Care, Deadly; right-click to pick";
    let title = if t.own.is_some() { format!("{}: your rating, on every tier (the default is {}). {how}, or go back to the default", now.word(), t.new.word()) } else { format!("{}: the default rating, at the top tier. {how}; a pick holds on every tier", now.word()) };
    let look = match now { Danger::Mild => Rating::Good, Danger::Care => Rating::Warn, _ => Rating::Deadly };
    let (set, key, popups) = (does.trial.clone(), t.key.clone(), does.popups.clone());
    let (pick, picked, own, new) = (set.clone(), key.clone(), t.own, t.new);
    woke_panel::rating_box(div().placed(("rate", i)), look).relative().w(wide).flex().justify_center().cursor_pointer().reach().tooltip(tip(title)).child(now.word())
        .when(own.is_some(), |d| d.child(div().absolute().top(px(-1.)).right(px(-1.)).size(px(5.)).bg(GOLD_HI).rounded_bl(px(5.))))
        .on_click(move |_, w, cx| { cx.stop_propagation(); set((key.clone(), now.next()), w, cx) })
        .on_mouse_down(MouseButton::Right, move |e: &MouseDownEvent, _, cx| {
            cx.stop_propagation();
            let mut all: Vec<Entry> = Danger::OWN.into_iter().map(|x| { let (pick, key) = (pick.clone(), picked.clone()); item(x.word(), on(move |(), w: &mut Window, cx: &mut App| if own != Some(x) { pick((key.clone(), x), w, cx) })).checked(own == Some(x)).into() }).collect();
            let (pick, key) = (pick.clone(), picked.clone());
            // The same one again takes it off.
            all.push(item(format!("Default ({})", new.word()), on(move |(), w: &mut Window, cx: &mut App| if let Some(x) = own { pick((key.clone(), x), w, cx) })).checked(own.is_none()).into());
            open_menu("rate", all, e.position, &popups, cx);
        }).into_any_element()
}
