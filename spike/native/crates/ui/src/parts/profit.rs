//! A line of a list that adds up to a sum: loot, costs, what you own. Its number
//! is clicked to set your own, it can be left out of the sum and count again,
//! and it says so the same way in every tool: the same words, in the same
//! order, by mouse and by key.
use super::item::{self, Named};
use super::look::*;
use super::popup::{Entry, Popups, item as line};
use super::reach::{ByKey as _, hold};
use super::{On, on};
use crate::places::Placed as _;
use crate::widgets::tip;
use gpui::{App, ClickEvent, Div, ElementId, Entity, KeyDownEvent, MouseButton, MouseDownEvent, SharedString, Stateful, Window, div, prelude::*, px};

/// What the player asked of a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask { /** Opens the box for your own number. */ Edit, /** Back to the number as it was. */ Reset, /** Left out, or counted again. */ Out(bool), Remove }

/// How a line stands, and what can be done to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Profit {
    pub out: bool,
    /// Its number is the player's own.
    pub mine: bool,
    pub edits: bool,
    pub leaves: bool,
    pub removes: bool,
    /// In its menu: for the box, and for the way back.
    pub words: (&'static str, &'static str),
}
impl Profit {
    /// One whose number is a price poe.ninja gives.
    pub fn priced(out: bool, mine: bool) -> Profit { Profit { out, mine, edits: true, leaves: true, removes: false, words: (if mine { "Change My Price…" } else { "Set My Price…" }, "Back to poe.ninja's price") } }
    /// One read from the game: how many of it, and its price.
    pub fn read(out: bool, mine: bool) -> Profit { Profit { removes: true, words: ("Edit How Many and the Price", "Back to as Read"), ..Profit::priced(out, mine) } }

    /// What its menu offers now, in order.
    pub fn asks(self) -> Vec<Ask> {
        [(Ask::Edit, self.edits && !self.out), (Ask::Reset, self.mine && !self.out), (Ask::Out(!self.out), self.leaves), (Ask::Remove, self.removes)].into_iter().filter(|a| a.1).map(|a| a.0).collect()
    }
    pub fn menu(self, act: &On<Ask>) -> Vec<Entry> {
        self.asks().into_iter().map(|a| {
            let act = act.clone();
            let (words, sign) = match a { Ask::Edit => (self.words.0, '\u{f304}'), Ask::Reset => (self.words.1, '\u{f0e2}'), Ask::Out(true) => ("Leave Out", '\u{f05e}'), Ask::Out(false) => ("Count It Again", '\u{f0e2}'), Ask::Remove => ("Remove", '\u{f1f8}') };
            let l = line(words, on(move |(), w: &mut Window, cx: &mut App| act(a, w, cx))).sign(sign);
            if a == Ask::Remove { l.ink(DOWN) } else { l }.into()
        }).collect()
    }
    /// What a key does to the line that has the keyboard.
    pub fn key(self, key: &str) -> Option<Ask> {
        let a = match key { "enter" => Ask::Edit, "delete" => Ask::Out(!self.out), _ => return None };
        self.asks().contains(&a).then_some(a)
    }
    /// The row: put its cells in. Tab reaches it, Enter and Delete work on it, and
    /// the right button opens the item's menu with the line's own under it.
    pub fn row(self, id: impl Into<SharedString>, of: Named, popups: &Entity<Popups>, act: &On<Ask>, w: &mut Window, cx: &mut App) -> Stateful<Div> {
        let id: SharedString = id.into();
        // The row's own hold: a press on it must not take the keyboard from what is typed in it.
        let held = hold(SharedString::from(format!("{id}-keys")), w, cx);
        let (keys, right, popups) = (act.clone(), act.clone(), popups.clone());
        div().placed(id.clone()).group(id).relative().flex().flex_none().items_center().hover(|s| s.bg(ACCENT_SOFT)).reach().track_focus(&held)
            .on_key_down(move |e: &KeyDownEvent, w, cx| {
                if !held.is_focused(w) || e.keystroke.modifiers.modified() { return }
                if let Some(a) = self.key(&e.keystroke.key) { cx.stop_propagation(); keys(a, w, cx) }
            })
            .on_mouse_down(MouseButton::Right, move |e: &MouseDownEvent, w, cx| { cx.stop_propagation(); item::menu(&of, self.menu(&right), e.position, &popups, w, cx) })
    }
    /// Its buttons, over the end of the cell they are put in (`relative`) while the
    /// mouse is on the row `id`: leave out, and the rest of the menu when there is more.
    pub fn acts(self, id: impl Into<SharedString>, of: Named, popups: &Entity<Popups>, act: &On<Ask>) -> Div {
        let button = |id: &'static str, sign: char, says: &'static str| div().placed(id).px(px(1.)).text_color(DIM).cursor_pointer().hover(|s| s.text_color(GOLD)).child(icon(sign, XS)).tooltip(tip(says));
        let (id, leave, more, popups): (SharedString, _, _, _) = (id.into(), act.clone(), act.clone(), popups.clone());
        let from = SharedString::from(format!("more of {id}"));
        let rest = self.asks().iter().any(|a| !matches!(a, Ask::Out(_)));
        div().absolute().right_0().top_0().bottom_0().flex().items_center().invisible().group_hover(id, |s| s.visible()).child(
            div().flex().items_center().gap(px(6.)).pl(px(6.)).pr(px(4.)).py(px(3.)).rounded(px(2.)).bg(PANEL_SOLID).shadow(vec![shadow(-10., 0., 8., 2., PANEL_SOLID, false), shadow(0., 0., 0., 1., LINE, false)])
                .children(self.leaves.then(|| if self.out { button("back", '\u{f0e2}', "Count It Again") } else { button("leave", '\u{f05e}', "Leave out: it stops counting") }.on_click(move |_, w, cx| { cx.stop_propagation(); leave(Ask::Out(!self.out), w, cx) })))
                .children(rest.then(|| button("more", '\u{f141}', "More").on_click(move |e: &ClickEvent, w, cx| { cx.stop_propagation();
                    // A second click shuts it.
                    if popups.update(cx, |p, cx| p.shut_by(&from, cx)) { return }
                    item::menu(&of, self.menu(&more), e.position(), &popups, w, cx);
                    popups.update(cx, |p, _| p.came_from(from.clone()));
                }))))
    }
    /// Its number: a click opens the box for your own, which is gold with a pin. Left out it is struck.
    pub fn number(self, id: impl Into<ElementId>, shown: impl IntoElement, act: &On<Ask>) -> Stateful<Div> {
        let act = act.clone();
        div().placed(id).flex().flex_none().items_center().whitespace_nowrap().text_color(if self.out { DIM } else if self.mine { GOLD } else { FG })
            .when(self.mine && !self.out, |d| d.child(icon('\u{f08d}', px(9.)).mr(px(3.)).opacity(0.85)))
            .child(div().when(self.out, |d| d.line_through()).child(shown))
            .when(self.edits && !self.out, |d| d.border_b_1().border_dashed().border_color(LINE_STRONG).cursor_text().hover(|s| s.border_color(GOLD).text_color(GOLD)).on_click(move |_, w, cx| { cx.stop_propagation(); act(Ask::Edit, w, cx) }))
    }
    /// After the name of one that is left out.
    pub fn tag(self) -> Option<Div> { self.out.then(|| div().flex_none().body(XS).text_color(DIM).px(px(4.)).border_1().border_dashed().border_color(LINE_STRONG).rounded(px(2.)).child("left out")) }
}
/// The note after it, which has an Undo. `Edit` and `Reset` say nothing: the row shows it.
pub fn said(a: Ask, name: &str) -> Option<SharedString> {
    Some(match a { Ask::Out(true) => format!("Left out {name}"), Ask::Out(false) => format!("{name} counts again"), Ask::Remove => format!("Removed {name}"), Ask::Edit | Ask::Reset => return None }.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_line_offers_what_can_be_done_to_it() {
        assert_eq!(Profit::priced(false, false).asks(), [Ask::Edit, Ask::Out(true)]);
        assert_eq!(Profit::priced(false, true).asks(), [Ask::Edit, Ask::Reset, Ask::Out(true)]);
        assert_eq!(Profit::priced(true, true).asks(), [Ask::Out(false)], "left out it only comes back");
        assert_eq!(Profit::read(true, false).asks(), [Ask::Out(false), Ask::Remove]);
        assert_eq!((Profit::priced(false, false).key("enter"), Profit::priced(true, false).key("enter")), (Some(Ask::Edit), None));
        assert_eq!((Profit::priced(false, false).key("delete"), Profit::priced(true, false).key("delete")), (Some(Ask::Out(true)), Some(Ask::Out(false))));
        assert_eq!(Profit { leaves: false, ..Profit::priced(false, false) }.key("delete"), None);
        assert_eq!((said(Ask::Out(true), "The Doctor").unwrap().as_ref(), said(Ask::Edit, "x")), ("Left out The Doctor", None));
    }
}
