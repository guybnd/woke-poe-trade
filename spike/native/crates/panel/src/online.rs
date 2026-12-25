//! Which sellers, how long ago, which league and which currency a search asks
//! for: the menu under the listings' "Merchant Only".
use woke_ui::places::Placed as _;
use super::Panel;
use std::time::Duration;
use gpui::{AnyElement, Context, Pixels, Point, SharedString, anchored, deferred, div, prelude::*, px};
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

pub(crate) struct Online { at: Point<Pixels>, bulk: bool }
/// Where the mouse is: on the button, on the menu.
#[derive(Clone, Copy, Default)]
pub(crate) struct Hover { button: bool, menu: bool }

impl Panel {
    /// The words on the button, and whether the search is narrower than most would want.
    pub(crate) fn who(&self, bulk: bool) -> (SharedString, bool) {
        let t = &self.preset().filters.trade;
        let word = if t.offline { "Offline" } else if t.merchant_only && !bulk { "Merchant Only" } else { "Online" };
        let league = if t.league == self.title { String::new() } else { format!(", {}", t.league) };
        let narrow = matches!(t.listed.as_deref(), Some("1day" | "3days" | "1week")) || t.currency.as_deref().is_some_and(|c| c != "chaos_divine");
        (format!("{word}{league}").into(), narrow)
    }
    pub(crate) fn open_online(&mut self, at: Point<Pixels>, bulk: bool, cx: &mut Context<Self>) {
        self.online = Some(Online { at, bulk });
        cx.notify();
    }
    /// Pointing at the button opens the menu; leaving both shuts it.
    pub(crate) fn hover_who(&mut self, on: bool, bulk: bool, at: Point<Pixels>, cx: &mut Context<Self>) {
        self.who_hover.button = on;
        if !on { return self.leave_online(cx) }
        if self.online.is_some() { return }
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_millis(80)).await;
            let _ = this.update(cx, |this, cx| if this.who_hover.button && this.online.is_none() { this.open_online(at, bulk, cx) });
        }).detach();
    }
    #[cfg(test)]
    pub(crate) fn online_is_bulk(&self) -> Option<bool> { self.online.as_ref().map(|o| o.bulk) }
    fn leave_online(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_millis(200)).await;
            let _ = this.update(cx, |this, cx| if !this.who_hover.button && !this.who_hover.menu { this.shut_online(cx); });
        }).detach();
    }
    pub(crate) fn shut_online(&mut self, cx: &mut Context<Self>) -> bool {
        self.who_hover = Hover::default();
        let open = self.online.take().is_some();
        if open { cx.notify() }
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
        Some(deferred(anchored().position(o.at).snap_to_window_with_margin(px(8.)).child(
            div().placed("online-menu").occlude().p(px(8.)).flex().gap(px(32.)).body(MD)
                .bg(ca(0x0a0806, 0.98)).border_1().border_color(LINE_STRONG).rounded(px(4.)).shadow(vec![shadow(0., 10., 30., 0., ca(0, 0.6), false)])
                .on_hover(cx.listener(|this, on: &bool, _, cx| { this.who_hover.menu = *on; if !on { this.leave_online(cx) } }))
                .on_mouse_down_out(cx.listener(|this, _, _, cx| { this.shut_online(cx); }))
                .child(div().flex().flex_col().gap(px(4.)).children(left)).child(div().flex().flex_col().gap(px(4.)).children(right)))).with_priority(10).into_any_element())
    }
}
