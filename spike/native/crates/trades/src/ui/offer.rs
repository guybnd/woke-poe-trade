//! One offer that closed, on a line: the item's name has all the room there is, and
//! what a click does comes up over the price and the time under the mouse.
use super::item::{name, picture};
use super::{PAD, Tell, small};
use crate::book::{Closed, Dir, Offer};
use crate::feature::Do;
use crate::read::{Tab, price_label};
use gpui::{AnyElement, Bounds, Div, Entity, Rgba, SharedString, canvas, div, fill, point, prelude::*, px, size};
use woke_core::Game;
use woke_ui::parts::look::*;
use woke_ui::parts::popup::{Entry, Popups};
use woke_ui::parts::reach::ByKey as _;
use woke_ui::places::{Placed as _, spot, word};
use woke_ui::widgets::tip;

pub struct Look<'a> { pub now: i64, pub game: Game, pub first: bool, /** Where an item's menu opens. */ pub popups: &'a Entity<Popups> }

/// "0:07", "3h", "2d": since it came, or since it closed.
pub fn age(o: &Offer, now: i64) -> String {
    let s = ((now - o.closed_at.unwrap_or(o.at)) / 1000).max(0);
    if s < 3600 { format!("{}:{:02}", s / 60, s % 60) } else if s < 48 * 3600 { format!("{}h", s / 3600) } else { format!("{}d", s / 86_400) }
}
/// Where the trade stands: a sign, a word and its colour.
pub fn status(o: &Offer, unsent: bool) -> Option<(char, &'static str, Option<Rgba>)> {
    Some(match o.closed {
        _ if o.closed == Some(Closed::Done) || o.traded => ('\u{f00c}', "traded", Some(UP)),
        Some(Closed::Expired) => ('\u{f253}', "expired", None),
        Some(_) => ('\u{f00d}', "dismissed", None),
        None if unsent => ('\u{f071}', "not sent", Some(WARN)),
        None if o.in_area => ('\u{f015}', if o.dir == Dir::Sell { "in your hideout" } else { "with you" }, Some(UP)),
        None if o.offline => ('\u{f186}', "offline", Some(DOWN)),
        None => return None,
    })
}
pub fn tag(ink: Option<Rgba>) -> Div {
    div().flex().flex_none().items_center().justify_center().gap(px(4.)).h(woke_ui::look::tall(16.)).px(px(6.)).text_size(XS).rounded(px(2.)).border_1().border_color(ink.map_or(CHIP_LINE, |i| Rgba { a: 0.45, ..i })).bg(CHIP_GROUND).text_color(ink.unwrap_or(DIM)).whitespace_nowrap()
}

pub fn again(o: &Offer) -> Option<gpui::Stateful<Div>> {
    (o.repeats > 0).then(|| div().id("again").children(spot(|| format!("whispered-{}", o.repeats + 1))).child(tag(None).child(format!("×{}", o.repeats + 1))).tooltip(tip(format!("Whispered {} times", o.repeats + 1))))
}

pub fn offer(o: &Offer, l: Look, tell: &Tell) -> AnyElement {
    let id = SharedString::from(format!("offer-{}", o.id));
    let act = |what: Do| { let tell = tell.clone(); move |_: &gpui::ClickEvent, _: &mut gpui::Window, cx: &mut gpui::App| { cx.stop_propagation(); tell(what.clone()) } };
    let faint = |d: Div| d.opacity(0.55);
    let price = div().flex_none().num(MD).whitespace_nowrap().text_color(if o.dir == Dir::Sell { ACCENT } else { FG }).children(word(|| price_label(o.price.as_ref(), l.game))).child(price_label(o.price.as_ref(), l.game));
    let time = div().flex_none().num(MD).whitespace_nowrap().text_color(FAINT).child(age(o, l.now));
    let item = name(&o.item, o.qty, o.bulk, Some((l.popups, Box::new(Vec::new) as Box<dyn Fn() -> Vec<Entry>>)));
    let over = o.for_history().then(|| div().absolute().top_0().bottom_0().right_0().flex().items_center().gap(px(4.)).pl(px(6.)).group_hover(id.clone(), |s| s.bg(PANEL))
        .child(small("reopen", false).reach_in(id.clone()).px(px(6.)).child("Reopen").tooltip(tip("Put this offer back in the queue")).on_click(act(Do::Reopen(o.id.clone()))))
        .child(small("remove", false).reach_in(id.clone()).px_0().w(woke_ui::look::tall(22.)).child(icon('\u{f00d}', XS)).tooltip(tip("Remove from History")).on_click(act(Do::Remove(o.id.clone())))));
    let line = faint(div().flex().flex_1().min_w_0().items_center().gap(px(6.)))
        .children(picture(&o.item, o.bulk))
        // A place of its own on every row, so that the names line up.
        .child(div().flex().flex_none().justify_center().w(woke_ui::look::tall(20.)).children(status(o, false).map(|(sign, says, ink)| div().id("status").children(spot(|| format!("is {says}"))).child(tag(ink).px_0().w(woke_ui::look::tall(18.)).child(icon(sign, XS))).tooltip(tip(says)))))
        .child(div().min_w_0().truncate().bold().flex_none().max_w(woke_ui::look::wide(112.)).children(word(|| o.who.clone())).child(o.who.clone())).children(again(o))
        .child(item.flex_1().text_color(DIM));
    let under = faint(div().flex().flex_none().items_center().gap(px(8.))).when(over.is_some(), |d| d.group_hover(id.clone(), |s| s.invisible())).child(price).child(time);
    let right = div().relative().flex().flex_none().items_center().justify_end().h_full().child(under).children(over);
    div().placed(id.clone()).group(id).flex().flex_none().items_center().gap(px(8.)).min_h(woke_ui::look::tall(30.)).px(px(PAD)).when(!l.first, |d| d.border_t_1().border_color(LINE)).child(line).child(right).into_any_element()
}

/// The stash tab with the item's place lit: 12 by 12, or a quad tab's 24.
pub fn grid(t: &Tab) -> impl IntoElement {
    const SIDE: f32 = 49.;
    let n = if t.left > 12 || t.top > 12 { 24u32 } else { 12 };
    let lit = (t.left.wrapping_sub(1), t.top.wrapping_sub(1));
    canvas(|_, _, _| (), move |b, _, w, _| {
        let step = (SIDE + 1.) / n as f32;
        for (x, y) in (0..n).flat_map(|y| (0..n).map(move |x| (x, y))) {
            let cell = Bounds { origin: b.origin + point(px(x as f32 * step), px(y as f32 * step)), size: size(px(step - 1.), px(step - 1.)) };
            if (x, y) == lit { continue }
            w.paint_quad(fill(cell, Rgba { a: 0.09, ..FG }));
        }
        // In a quad tab a place is too small to see: its mark is bigger.
        let mark = (step - 1.).max(4.);
        let middle = |i: u32| ((i as f32 + 0.5) * step - mark / 2.).clamp(0., SIDE - mark);
        let cell = Bounds { origin: b.origin + point(px(middle(lit.0)), px(middle(lit.1))), size: size(px(mark), px(mark)) };
        w.paint_drop_shadows(cell, Default::default(), &[shadow(0., 0., 4., 0., ACCENT, false)]);
        w.paint_quad(fill(cell, ACCENT));
    }).flex_none().size(px(SIDE))
}
