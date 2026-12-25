//! A box that finds an item: what matches stands under it, with its picture
//! and its price. The arrows move, Enter takes the lit one, Esc shuts it
//! (WItemPicker).
use super::bits::Spot;
use super::item::{Named, art, tipped};
use super::look::*;
use super::popup::Popups;
use super::price::price_text;
use super::search::search;
use super::{On, on};
use crate::places::Placed as _;
use crate::text_input::{Field, FieldEvent};
use gpui::{AnyElement, App, Entity, KeyDownEvent, ScrollHandle, SharedString, Subscription, Window, div, prelude::*, px};

/// One that matches. `price`: as it's shown, "2.1 div".
#[derive(Clone, Default)]
pub struct Found { pub of: Named, pub price: Option<SharedString> }
struct Picker { found: Vec<Found>, lit: usize, pick: On<usize>, spot: Spot, scroll: ScrollHandle, poe2: bool, _heard: Subscription }

/// `found`: what matches the field now, best first, the most you want to show; look it up
/// when the field changes, not in every draw. `pick` gets its place in `found`; the text
/// in the field is yours to clear. A width of 0 fills the row.
#[allow(clippy::too_many_arguments)]
pub fn picker(id: impl Into<SharedString>, field: &Entity<Field>, width: f32, found: Vec<Found>, poe2: bool, popups: &Entity<Popups>, pick: On<usize>, w: &mut Window, cx: &mut App) -> AnyElement {
    let id: SharedString = id.into();
    let state = {
        let (field, popups, id, pick) = (field.clone(), popups.clone(), id.clone(), pick.clone());
        w.use_keyed_state(SharedString::from(format!("{id}-picker")), cx, move |w, cx| {
            let me = cx.entity().downgrade();
            let heard = cx.subscribe_in(&field, w, move |p: &mut Picker, field, e: &FieldEvent, w, cx| match e {
                FieldEvent::Changed => {
                    p.lit = 0;
                    p.scroll.set_offset(Default::default());
                    let any = !field.read(cx).text().trim().is_empty();
                    let (me, at) = (me.clone(), p.spot.under());
                    popups.update(cx, |all, cx| if any { let inner = cx.entity(); all.show(id.clone(), at, cx, move |_, cx| me.upgrade().map_or_else(|| div().into_any_element(), |p| list(&p, &inner, cx))) } else if all.is_open(&id) { all.close(cx) });
                }
                FieldEvent::Submit if popups.read(cx).is_open(&id) && p.lit < p.found.len() => {
                    popups.update(cx, |all, cx| all.close(cx));
                    let (pick, i) = (p.pick.clone(), p.lit);
                    w.defer(cx, move |w, cx| pick(i, w, cx));
                }
                _ => {}
            });
            Picker { found: vec![], lit: 0, pick, spot: Spot::default(), scroll: ScrollHandle::new(), poe2, _heard: heard }
        })
    };
    let spot = state.update(cx, |p, _| { p.lit = p.lit.min(found.len().saturating_sub(1)); (p.found, p.pick, p.poe2) = (found, pick, poe2); p.spot.clone() });
    let (popups, open) = (popups.clone(), id.clone());
    div().placed(id).relative().map(|d| if width > 0. { d.flex_none() } else { d.flex_1().min_w_0() })
        .capture_key_down(move |e: &KeyDownEvent, _, cx| {
            let by = match e.keystroke.key.as_str() { "down" => 1, "up" => -1, _ => return };
            if !popups.read(cx).is_open(&open) { return }
            cx.stop_propagation();
            state.update(cx, |p, cx| if let Some(to) = p.lit.checked_add_signed(by).filter(|i| *i < p.found.len()) { p.lit = to; p.scroll.scroll_to_item(to); cx.notify() });
            popups.update(cx, |_, cx| cx.notify());
        })
        .child(spot.mark()).child(search(field, width, w, cx)).into_any_element()
}
fn list(state: &Entity<Picker>, popups: &Entity<Popups>, cx: &mut App) -> AnyElement {
    let p = state.read(cx);
    if p.found.is_empty() { return div().into_any_element() }
    let rows = p.found.iter().enumerate().map(|(i, f)| {
        let (popups, pick, me) = (popups.clone(), p.pick.clone(), state.clone());
        let take: On<()> = on(move |(), w: &mut Window, cx: &mut App| { popups.update(cx, |all, cx| all.close(cx)); pick(i, w, cx) });
        let row = div().id(("found", i)).flex().flex_none().items_center().gap(px(8.)).h(crate::look::row_height()).px(px(12.)).border_b_1().border_color(LINE_SOFT).cursor_pointer().when(i == p.lit, |d| d.bg(ACCENT_SOFT))
            .on_mouse_move(move |_, w, cx| if me.read(cx).lit != i { me.update(cx, |p, _| p.lit = i); w.refresh() }).on_click(move |_, w, cx| take((), w, cx))
            .child(art(&f.of, 20., '\u{f03e}'))
            .child(div().relative().flex().flex_1().min_w_0().gap(px(4.)).overflow_hidden().children(crate::places::word(|| f.of.name.clone())).child(div().min_w_0().truncate().child(f.of.name.clone())).children(f.of.variant.clone().map(|v| div().min_w_0().truncate().text_color(DIM).child(v))))
            .children(f.price.as_ref().map(|t| price_text(t, 13., p.poe2).digits().flex_none()));
        tipped(row, f.of.clone())
    });
    div().id("picks").track_scroll(&p.scroll).w(p.spot.get().size.width.max(crate::look::wide(260.))).max_h(px(320.)).overflow_y_scroll().py(px(4.)).flex().flex_col().bg(ca(0x0a0806, 0.98)).border_1().border_color(LINE_STRONG).rounded(px(4.))
        .shadow(vec![shadow(0., 10., 30., 0., ca(0, 0.6), false)]).body(MD).text_color(FG).children(rows).into_any_element()
}
