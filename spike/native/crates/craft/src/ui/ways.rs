//! "Ways to get it": a right-click on a mod in the lists says what brings it with one use, the best chance first.
use super::U;
use super::bits::*;
use crate::actions::Group;
use crate::feature::Do;
use crate::pool::CraftMod;
use crate::rows::range_text;
use crate::text::pct;
use crate::ways::{By, Chance, Way, up_to, ways};
use gpui::{AnyElement, App, Div, MouseButton, SharedString, Stateful, div, prelude::*, px};
use std::rc::Rc;
use std::sync::Arc;
use woke_ui::parts::look::*;
use woke_ui::parts::popup::menu_under;
use woke_ui::places::Placed as _;
use woke_ui::widgets::tip;

/// How many it lists.
const MOST: usize = 12;

/// `want`: the tiers it's about, the best first. With something in hand the right-click lets that go instead.
pub fn asks(u: &U, d: Stateful<Div>, want: Rc<dyn Fn() -> Vec<Arc<CraftMod>>>) -> Stateful<Div> {
    if u.b.held() || u.own.replaces() { return d }
    let u = u.clone();
    d.on_mouse_down(MouseButton::Right, move |e, _, cx| {
        cx.stop_propagation();
        let want = want();
        if want.is_empty() { return }
        let (b, u, title, at) = (u.b.clone(), u.clone(), one_line(&range_text(want.iter().map(|m| &**m))), e.position);
        // Some rerolls take a while to work out.
        let found = cx.background_executor().spawn(async move { ways(&b.item, &b.pool, &want) });
        cx.spawn(async move |cx| {
            let found = found.await;
            cx.update(|cx| { let popups = u.popups.clone(); popups.update(cx, |p, cx| p.show("craft-ways", at, cx, move |_, _| list(&u, &title, &found))) })
        }).detach();
    })
}
fn list(u: &U, title: &str, all: &[Way]) -> AnyElement {
    // The least likely go when there are too many, never the sure ones at the end.
    let (odds, like): (Vec<&Way>, Vec<&Way>) = all.iter().partition(|w| w.chance != Chance::Like);
    let rows = odds.into_iter().take(MOST - like.len().min(MOST)).chain(like).enumerate().map(|(n, w)| row(u, n, w));
    let top = div().placed("ways").flex().flex_col().gap(px(2.)).px(px(6.)).pt(px(4.)).pb(px(6.))
        .child(div().flex().items_center().gap(px(12.)).pb(px(4.)).border_b_1().border_color(LINE).child(div().flex_1().min_w_0().child(line(title))).child(small("one use").flex_none()))
        .children(rows).when(all.is_empty(), |d| d.child(small("Nothing brings it with one use on the item as it is now.")))
        .when(!all.is_empty(), |d| d.child(small(if u.poe2 { "Click one to pick it up. Omens aren't counted." } else { "Click one to pick it up." }).pt(px(4.))));
    menu_under(Some(top.into_any_element()), &u.popups, vec![])
}
fn row(u: &U, n: usize, w: &Way) -> Stateful<Div> {
    let id = SharedString::from(format!("way-{n}"));
    let d = div().placed(id);
    let (d, face) = match &w.by {
        By::Action(a) if a.group == Group::Craft => { let cost = cost_words(a.cost.iter().copied()); (d.tooltip(tip(if cost.is_empty() { a.text.to_string() } else { format!("{}\nCosts {cost}", a.text) })), face(a, 18.)) }
        By::Action(a) => (to_pick(d, &a.name, 400), face(a, 18.)),
        By::Essence(name, _) => (to_pick(d, name, 400), pic(name, 18., '\u{f0c3}')),
    };
    let most = w.gives.as_ref().map(|t| up_to(t).map_or_else(|| one_line(t), |n| format!("up to {n}")));
    let chance: String = match w.chance { Chance::Always | Chance::Like => "always".into(), Chance::Odds(p) => pct(p), Chance::Unknown => "no odds known".into() };
    let (tell, popups, by, b) = (u.tell.clone(), u.popups.clone(), w.by.clone(), u.b.clone());
    let words: Div = div().flex_1().min_w_0().child(match most { Some(m) => format!("{}: {m}", w.name), None => w.name.clone() });
    d.flex().items_center().gap(px(8.)).px(px(4.)).py(px(3.)).rounded(px(2.)).body(MD).cursor(woke_ui::cursors::ROW).hover(|s| s.bg(ROW_LIT))
        .child(face).child(words).child(div().flex_none().num(SM).text_color(if w.chance == Chance::Unknown { DIM } else { UP }).child(chance))
        .on_click(move |_, _, cx: &mut App| {
            popups.update(cx, |p, cx| p.close(cx));
            // The one that is picked already would be let go of.
            let same = b.pick.as_ref().is_some_and(|p| match &by { By::Action(a) => p.essence.is_none() && p.action.id == a.id, By::Essence(name, side) => p.essence.as_ref().is_some_and(|e| e.essence == *name && e.side == *side) });
            if same { tell(Do::LetGo) }
            tell(match &by { By::Action(a) => Do::PickUp(a.id.clone()), By::Essence(name, side) => Do::Essence(name.clone(), *side) })
        })
}
