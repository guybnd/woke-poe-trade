//! Which sellers, how long ago, which league and which currency a search asks
//! for: the menu under the listings' "Merchant Only".
use woke_ui::beside::Beside as _;
use woke_ui::places::Placed as _;
use super::Panel;
use std::time::Duration;
use gpui::{AnyElement, Bounds, Context, Pixels, SharedString, anchored, canvas, deferred, div, prelude::*, px};
use std::{cell::Cell, rc::Rc};
use woke_price::TradeOptions;
use woke_ui::look;
use woke_ui::theme::*;

const LISTED: [(Option<&str>, &str); 7] = [
    (None, "Listed: Any Time"), (Some("1day"), "1 Day Ago"), (Some("3days"), "3 Days Ago"), (Some("1week"), "1 Week Ago"),
    (Some("2weeks"), "2 Weeks Ago"), (Some("1month"), "1 Month Ago"), (Some("2months"), "2 Months Ago"),
];
const COINS: [(Option<&str>, &str); 4] = [(None, "Any Currency"), (Some("chaos"), "Chaos Orb"), (Some("divine"), "Divine Orb"), (Some("chaos_divine"), "Both Orbs")];
const COINS_POE2: [(Option<&str>, &str); 5] = [
    (None, "Any Currency"), (Some("exalted"), "Exalted Orb"), (Some("divine"), "Divine Orb"), (Some("chaos"), "Chaos Orb"), (Some("exalted_divine"), "Exalted or Divine Orbs"),
];

/// How long the mouse may be off both, on its way from the button to the menu.
const CROSSING: Duration = Duration::from_millis(300);
/// Between the button and the menu, a pixel of it on the button: the place is rounded to whole pixels. It counts as the menu, so the way there never leaves both.
const GAP: Pixels = px(5.);

/// `under`: the button.
pub(crate) struct Online { under: Bounds<Pixels>, bulk: bool }
/// Where the button was last drawn.
pub(crate) type Spot = Rc<Cell<Bounds<Pixels>>>;
/// Drawn in the button: keeps its place in `at`.
pub(crate) fn keeps_spot(at: &Spot) -> impl IntoElement + use<> {
    let at = at.clone();
    canvas(move |b, _, _| at.set(b), |_, _, _, _| ()).absolute().top_0().left_0().size_full()
}
/// Where the mouse is: on the button, between it and the menu, on the menu.
#[derive(Clone, Copy, Default)]
pub(crate) struct Hover { button: bool, gap: bool, menu: bool }

impl Panel {
    /// The words on the button, and whether the search is narrower than most would want.
    pub(crate) fn who(&self, bulk: bool) -> (SharedString, bool) {
        let t = &self.preset().filters.trade;
        let word = if t.offline { "Offline" } else if t.merchant_only && !bulk { "Merchant Only" } else { "Online" };
        let league = if t.league == self.title { String::new() } else { format!(", {}", t.league) };
        let narrow = matches!(t.listed.as_deref(), Some("1day" | "3days" | "1week")) || t.currency.as_deref().is_some_and(|c| c != "chaos_divine");
        (format!("{word}{league}").into(), narrow)
    }
    pub(crate) fn open_online(&mut self, under: Bounds<Pixels>, bulk: bool, cx: &mut Context<Self>) {
        self.online = Some(Online { under, bulk });
        cx.notify();
    }
    /// Pointing at the button opens the menu; leaving both shuts it.
    pub(crate) fn hover_who(&mut self, on: bool, bulk: bool, under: Bounds<Pixels>, cx: &mut Context<Self>) {
        self.who_hover.button = on;
        if !on { return self.leave_online(cx) }
        if self.online.is_some() { return }
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_millis(80)).await;
            let _ = this.update(cx, |this, cx| if this.who_hover.button && this.online.is_none() { this.open_online(under, bulk, cx) });
        }).detach();
    }
    #[cfg(test)]
    pub(crate) fn online_is_bulk(&self) -> Option<bool> { self.online.as_ref().map(|o| o.bulk) }
    fn leave_online(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(CROSSING).await;
            let _ = this.update(cx, |this, cx| if matches!(this.who_hover, Hover { button: false, gap: false, menu: false }) { this.shut_online(cx); });
        }).detach();
    }
    pub(crate) fn shut_online(&mut self, cx: &mut Context<Self>) -> bool {
        self.who_hover = Hover::default();
        let open = self.online.take().is_some();
        if open {
            self.frame.menu.set(None);
            cx.emit(super::PanelEvent::MenuMoved);
            cx.notify()
        }
        open
    }
    #[cfg(test)]
    pub(crate) fn search_in(&mut self, league: &str, cx: &mut Context<Self>) { self.set_trade(cx, |t| t.league = league.into()) }
    fn set_trade(&mut self, cx: &mut Context<Self>, set: impl FnOnce(&mut TradeOptions)) {
        let trade = &mut self.preset_mut().filters.trade;
        let was = trade.clone();
        set(trade);
        if *trade != was { self.trade_changed(cx) }
        cx.notify();
    }

    pub(crate) fn online_menu(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let o = self.online.as_ref()?;
        let t = &self.preset().filters.trade;
        let poe2 = self.data.is_poe2();
        type Set = Box<dyn Fn(&mut TradeOptions)>;
        let pick = |id: SharedString, mark: char, on: bool, word: SharedString, set: Set, cx: &mut Context<Self>| {
            div().placed(id).flex().items_center().gap(px(5.)).h(look::tall(22.)).cursor_pointer().whitespace_nowrap().text_color(if on { GOLD_HI } else { DIM }).hover(|s| s.text_color(FG))
                .child(icon(mark, px(12.))).children(woke_ui::places::word(|| word.to_string())).child(word).on_click(cx.listener(move |this, _, _, cx| this.set_trade(cx, |t| set(t)))).into_any_element()
        };
        let radio = |on: bool| if on { '\u{f058}' } else { '\u{f111}' };
        let toggle = |on: bool| if on { '\u{f205}' } else { '\u{f204}' };
        let bulk = o.bulk;
        let mut left = vec![pick("offline".into(), toggle(t.offline), t.offline, "Offline & Online".into(), Box::new(move |t| {
            t.offline = !t.offline;
            if !bulk { t.listed = t.offline.then(|| "2months".into()) }
        }), cx)];
        let mut right = vec![];
        if t.offline { right.push(div().h(look::tall(22.)).into_any_element()) }
        else if bulk { right.push(pick("in-league".into(), toggle(t.online_in_league), t.online_in_league, "In League".into(), Box::new(|t| t.online_in_league = !t.online_in_league), cx)) }
        else { right.push(pick("merchant".into(), toggle(t.merchant_only), t.merchant_only, "Merchant Only".into(), Box::new(|t| t.merchant_only = !t.merchant_only), cx)) }
        for (i, league) in self.leagues.iter().enumerate() {
            let on = *league == t.league;
            let to = league.clone();
            right.push(pick(format!("league-{i}").into(), radio(on), on, league.clone().into(), Box::new(move |t| t.league = to.clone()), cx));
        }
        if !bulk {
            for (value, word) in LISTED {
                let on = t.listed.as_deref() == value;
                left.push(pick(word.into(), radio(on), on, word.into(), Box::new(move |t| t.listed = value.map(Into::into)), cx));
            }
            right.push(div().h(px(12.)).into_any_element());
            // PoE 1's "Both Orbs" means any currency in PoE 2.
            let now = t.currency.as_deref().filter(|c| !(poe2 && *c == "chaos_divine"));
            for (value, word) in if poe2 { &COINS_POE2[..] } else { &COINS[..] }.iter().copied() {
                let on = now == value;
                right.push(pick(word.into(), radio(on), on, word.into(), Box::new(move |t| t.currency = value.map(Into::into)), cx));
            }
        }
        // The app feels the mouse on the menu too, where it reaches past the window.
        let (drawn, me) = (self.frame.menu.clone(), cx.weak_entity());
        let tells = canvas(move |b, w, cx| if drawn.replace(Some(b)) != Some(b) {
            w.defer(cx, move |_, cx| { let _ = me.update(cx, |_, cx| cx.emit(super::PanelEvent::MenuMoved)); });
        }, |_, _, _, _| ()).absolute().top_0().left_0().size_full();
        Some(deferred(anchored().position(o.under.bottom_left() - gpui::point(px(0.), px(1.))).snap_to_window_with_margin(px(8.)).child(woke_ui::parts::moves::came("list comes", woke_ui::parts::moves::popover_comes,
            div().relative().pt(GAP).child(tells).child(woke_ui::widgets::on_sheet(div().placed("online-menu").debug_selector(|| "online-menu".into()).p(px(8.)).flex().gap(px(32.)).body(MD)
                .child(div().flex().flex_col().gap(px(4.)).children(left)).child(div().flex().flex_col().gap(px(4.)).children(right)))
                // The sheet keeps the mouse from all behind it, what it lies in too, so each is heard by itself. Nothing in it may do the same.
                .id("online-sheet").on_hover(cx.listener(|this, on: &bool, _, cx| { this.who_hover.menu = *on; if !on { this.leave_online(cx) } })))
                .id("online-way").on_hover(cx.listener(|this, on: &bool, _, cx| { this.who_hover.gap = *on; if !on { this.leave_online(cx) } })).shuts_beside(cx, |this, cx| this.shut_online(cx))))).with_priority(10).into_any_element())
    }
}
