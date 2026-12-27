//! One offer (OfferRow.vue): a line, or all of it with what can be sent. In a
//! folded line the item's name has all the room there is, and what a click does
//! comes up over the price and the time under the mouse.
use woke_ui::parts::moves::Folds as _;
use super::item::{name, picture};
use super::{PAD, Tell, chip, small};
use crate::book::{Closed, Dir, Offer, Reply, Step, StepState, steps};
use crate::desk::Rows;
use crate::feature::{Do, Row};
use crate::read::{Tab, price_label};
use crate::replies;
use gpui::{AnyElement, Bounds, Div, Entity, Rgba, SharedString, canvas, div, fill, point, prelude::*, px, size};
use woke_core::Game;
use woke_ui::parts::bits::keys;
use woke_ui::parts::look::*;
use woke_ui::parts::popup::{Entry, Popups};
use woke_ui::parts::reach::ByKey as _;
use woke_ui::places::{Placed as _, spot, word};
use woke_ui::widgets::{Act, tip, tip_acts, whole};

pub struct Look<'a> { pub now: i64, pub game: Game, pub rows: Rows, pub first: bool, /** All of it is shown. */ pub open: bool, /** The next step's key, on the offer it is for. */ pub key: Option<&'a str>, /** Where an item's menu opens. */ pub popups: Option<&'a Entity<Popups>> }

/// "0:07", "3h", "2d": since it came, or since it closed.
pub fn age(o: &Offer, now: i64) -> String {
    let s = ((now - o.closed_at.unwrap_or(o.at)) / 1000).max(0);
    if s < 3600 { format!("{}:{:02}", s / 60, s % 60) } else if s < 48 * 3600 { format!("{}h", s / 3600) } else { format!("{}d", s / 86_400) }
}
/// Where the trade stands: a sign, a word and its colour.
fn status(o: &Offer, unsent: bool) -> Option<(char, &'static str, Option<Rgba>)> {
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
fn tag(ink: Option<Rgba>) -> Div {
    div().flex().flex_none().items_center().justify_center().gap(px(4.)).h(woke_ui::look::tall(16.)).px(px(6.)).text_size(XS).rounded(px(2.)).border_1().border_color(ink.map_or(CHIP_LINE, |i| Rgba { a: 0.45, ..i })).bg(CHIP_GROUND).text_color(ink.unwrap_or(DIM)).whitespace_nowrap()
}

/// `r`: what is said next to an offer of today; one of the history has none.
pub fn offer(o: &Offer, r: Option<&Row>, l: Look, tell: &Tell) -> AnyElement {
    let id = SharedString::from(format!("offer-{}", o.id));
    let act = |what: Do| { let tell = tell.clone(); move |_: &gpui::ClickEvent, _: &mut gpui::Window, cx: &mut gpui::App| { cx.stop_propagation(); tell(what.clone()) } };
    let (closed, one_line) = (!o.is_open(), l.rows != Rows::Full && !l.open);
    let unsent = r.and_then(|r| r.unsent.as_deref());
    let status = status(o, unsent.is_some());
    let faint = |d: Div| if closed { d.opacity(0.55) } else { d };
    let price = || div().flex_none().num(MD).whitespace_nowrap().text_color(if o.dir == Dir::Sell { ACCENT } else { FG }).children(word(|| price_label(o.price.as_ref(), l.game))).child(price_label(o.price.as_ref(), l.game));
    let time = || div().flex_none().num(MD).whitespace_nowrap().text_color(FAINT).child(age(o, l.now));
    let again = (o.repeats > 0).then(|| div().id("again").children(spot(|| format!("whispered-{}", o.repeats + 1))).child(tag(None).child(format!("×{}", o.repeats + 1))).tooltip(tip(format!("Whispered {} times", o.repeats + 1))));
    let item_name = || name(&o.item, o.qty, o.bulk, l.popups.map(|p| (p, Box::new(Vec::new) as Box<dyn Fn() -> Vec<Entry>>)));
    let who = || div().min_w_0().truncate().bold().children(word(|| o.who.clone())).child(o.who.clone());

    // What a click does, over the row's end while the mouse is on it.
    let ends = |all: Vec<AnyElement>| div().absolute().top_0().bottom_0().right_0().flex().items_center().gap(px(4.)).children(all);
    let closed_ends = || o.for_history().then(|| ends(vec![
        small("reopen", false).reach_in(id.clone()).px(px(6.)).child("Reopen").tooltip(tip("Put this offer back in the queue")).on_click(act(Do::Reopen(o.id.clone()))).into_any_element(),
        small("remove", false).reach_in(id.clone()).px_0().w(woke_ui::look::tall(22.)).child(icon('\u{f00d}', XS)).tooltip(tip("Remove from History")).on_click(act(Do::Remove(o.id.clone()))).into_any_element(),
    // Wider than what it covers: the name ends where it begins.
    ]).pl(px(6.)).group_hover(id.clone(), |s| s.bg(PANEL)));
    let next = |s: Step| small("next", true).px(px(6.)).child(replies::name(s)).children(l.key.map(keys)).tooltip(tip(format!("{} {}", replies::name(s), o.who))).on_click(act(Do::Reply(o.id.clone(), Reply::Step(s))));

    let head = if one_line {
        let step = o.next().filter(|_| !closed);
        let line = faint(div().flex().flex_1().min_w_0().items_center().gap(px(6.)))
            .children(picture(&o.item, o.bulk))
            // A place of its own on every row, so that the names line up.
            .child(div().flex().flex_none().justify_center().w(woke_ui::look::tall(20.)).children(status.map(|(sign, says, ink)| div().id("status").children(spot(|| format!("is {says}"))).child(tag(ink).px_0().w(woke_ui::look::tall(18.)).child(icon(sign, XS))).tooltip(tip(says)))))
            .child(who().flex_none().max_w(woke_ui::look::wide(112.))).children(again)
            .child(item_name().flex_1().text_color(DIM));
        let right = match step {
            Some(s) if l.rows == Rows::Button => div().flex().flex_none().items_center().gap(px(8.)).child(price()).child(next(s)),
            step => {
                let over = step.map(|s| ends(vec![next(s).reach_in(id.clone()).into_any_element()])).or_else(closed_ends);
                let under = faint(div().flex().flex_none().items_center().gap(px(8.))).when(over.is_some(), |d| d.group_hover(id.clone(), |s| s.invisible())).child(price()).child(time());
                div().relative().flex().flex_none().items_center().justify_end().h_full().children(Some(under)).children(over)
            }
        };
        div().flex().items_center().gap(px(8.)).min_h(woke_ui::look::tall(22.)).child(line).child(right)
    } else {
        let over = closed_ends();
        let delta = r.and_then(|r| r.delta).filter(|d| d.abs() >= 0.03).map(|d| {
            // Paid over the going price is good when you sell.
            let good = if o.dir == Dir::Buy { d <= 0. } else { d >= 0. };
            div().id("delta").flex_none().num(XS).text_color(super::signed(good)).child(format!("{}{}%", if d > 0. { "+" } else { "−" }, woke_base::num::half_up(d.abs() * 100.)))
                .tooltip(tip(format!("{} poe.ninja's value for the same items", if d < 0. { "Under" } else { "Over" })))
        });
        let time = div().relative().flex().flex_none().items_center().justify_end().ml_auto().child(time().when(over.is_some(), |d| d.group_hover(id.clone(), |s| s.invisible()))).children(over);
        div().flex().flex_col().gap(px(2.))
            .child(div().flex().items_center().gap(px(6.)).min_h(woke_ui::look::tall(20.)).child(faint(div().flex().min_w_0().items_center().gap(px(6.))).child(who()).children(status.map(|(sign, says, ink)| tag(ink).children(spot(|| format!("is {says}"))).child(icon(sign, XS)).child(says))).children(again)).child(time))
            .child(faint(div().flex().items_center().gap(px(6.)).min_h(woke_ui::look::tall(20.))).children(picture(&o.item, o.bulk)).child(item_name()).child(price().ml_auto()).children(delta))
    };
    let head = div().id("head").child(head).when(!closed, |d| d.folds(l.open).cursor_pointer().reach().on_click(act(Do::Expand(o.id.clone()))));
    div().placed(id.clone()).group(id).flex().flex_none().flex_col().gap(px(2.)).px(px(PAD)).py(px(4.)).when(!l.first, |d| d.border_t_1().border_color(LINE)).child(head)
        .when(l.open && !closed, |d| d.children(all_of_it(o, r, &l, tell))).into_any_element()
}

/// Where it is in the stash, what else they wrote, and every line you can send.
fn all_of_it(o: &Offer, r: Option<&Row>, l: &Look, tell: &Tell) -> Vec<AnyElement> {
    let act = |what: Do| { let tell = tell.clone(); move |_: &gpui::ClickEvent, _: &mut gpui::Window, _: &mut gpui::App| tell(what.clone()) };
    let send = |x: Reply| act(Do::Reply(o.id.clone(), x));
    let mut out: Vec<AnyElement> = vec![];
    let worth = r.and_then(|r| r.value.as_ref()).map(|v| div().id("worth").flex_none().num(XS).text_color(FAINT).whitespace_nowrap().child(format!("≈ {v}")).tooltip(tip("Today's poe.ninja value of the price")));
    match &o.tab {
        Some(t) => out.push(div().flex().items_center().gap(px(8.)).pt(px(2.)).text_size(SM).text_color(DIM).child(grid(t))
            .child(div().min_w_0().child(div().flex().gap(px(4.)).child("Tab").child(whole("tab-name", format!("\"{}\"", t.name)).bold().text_color(FG))).child(format!("left {}, top {}", t.left, t.top)))
            .children(worth.map(|w| w.ml_auto())).into_any_element()),
        None => out.extend(worth.map(|w| w.into_any_element())),
    }
    let said = |id: gpui::ElementId, text: String| whole(id, text).text_size(XS).text_color(DIM).into_any_element();
    if !o.note.is_empty() { out.push(said("note".into(), format!("\"{}\"", o.note))) }
    out.extend(o.messages.iter().enumerate().map(|(i, m)| said(("said", i).into(), format!("› {m}"))));
    // The steps as a path: gold up to where you are, and any can still be clicked.
    let mut path = div().flex().items_center().pt(px(4.)).min_w_0();
    let mut before = None;
    for s in steps(o.dir) {
        let state = o.state(*s);
        if let Some(was) = before { path = path.child(div().flex_1().min_w(px(6.)).max_w(px(18.)).h(px(2.)).bg(if was == StepState::Done { GOLD } else { LINE_STRONG })) }
        before = Some(state);
        let (name, now) = (replies::name(*s), state == StepState::Now);
        // Where it stands, for a test: "now Trade".
        let stands = spot(|| format!("{} {name}", match state { StepState::Done => "done", StepState::Now => "now", StepState::Missed => "missed", _ => "later" }));
        let step = small(name, now).children(stands).children(match state { StepState::Done => Some(icon('\u{f00c}', XS).text_color(GOLD)), StepState::Missed => Some(icon('\u{f071}', XS)), _ => None }).child(name).children(l.key.filter(|_| now).map(keys))
            .map(|d| match state {
                StepState::Done => d.text_color(DIM).border_color(Rgba { a: 0.4, ..GOLD }).tooltip(tip_acts(format!("{name}: done"), vec![(Act::Click, "Send again".into())], None)),
                StepState::Missed => d.text_color(WARN).border_color(Rgba { a: 0.45, ..WARN }).tooltip(tip(format!("{name}: not sent"))),
                StepState::Now if l.key.is_some() => d.tooltip(tip("Next step for the top offer")),
                _ => d,
            }).on_click(send(Reply::Step(*s)));
        // Of its own: the button's look under the mouse is taken.
        path = path.child(div().flex_none().when(state == StepState::Done, |d| d.opacity(0.75).hover(|s| s.opacity(1.))).child(step));
    }
    out.push(path.into_any_element());
    if let Some(why) = r.and_then(|r| r.unsent.clone()) { out.push(div().text_size(XS).text_color(WARN).child(why).into_any_element()) }
    let others: &[(Reply, &'static str, &'static str)] = match o.dir {
        Dir::Sell => &[(Reply::Busy, "Busy", "Tell them you will invite soon"), (Reply::Still, "Still?", "Ask if they still want it"), (Reply::Sold, "Sold", "Tell them it is sold, and remove the offer")],
        Dir::Buy => &[(Reply::Again, "Again", "Send your whisper again")],
    };
    let sell = o.dir == Dir::Sell;
    out.push(div().flex().flex_wrap().items_center().gap(px(4.)).pt(px(2.)).children(others.iter().map(|(x, name, says)| chip(*name).child(*name).tooltip(tip(*says)).on_click(send(*x)))).child(div().ml_auto())
        .child(small("traded", false).child(icon('\u{f00c}', XS)).tooltip(tip(if sell { "Log it as sold without a trade window seen" } else { "Log it as bought" })).on_click(act(Do::Traded(o.id.clone()))))
        .child(small("dismiss", false).child(icon('\u{f00d}', XS)).tooltip(tip("Remove this offer")).on_click(act(Do::Dismiss(o.id.clone())))).into_any_element());
    out
}

/// The stash tab with the item's place lit: 12 by 12, or a quad tab's 24.
fn grid(t: &Tab) -> impl IntoElement {
    const SIDE: f32 = 49.;
    let n = if t.left > 12 || t.top > 12 { 24u32 } else { 12 };
    let lit = (t.left.wrapping_sub(1), t.top.wrapping_sub(1));
    canvas(|_, _, _| (), move |b, _, w, _| {
        let step = (SIDE + 1.) / n as f32;
        for (x, y) in (0..n).flat_map(|y| (0..n).map(move |x| (x, y))) {
            let cell = Bounds { origin: b.origin + point(px(x as f32 * step), px(y as f32 * step)), size: size(px(step - 1.), px(step - 1.)) };
            if (x, y) == lit { w.paint_drop_shadows(cell, Default::default(), &[shadow(0., 0., 4., 0., ACCENT, false)]) }
            w.paint_quad(fill(cell, if (x, y) == lit { ACCENT } else { Rgba { a: 0.09, ..FG } }));
        }
    }).flex_none().size(px(SIDE))
}
