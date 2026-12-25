//! Maps by tier: the slider over the Maps page, and PoE 2's Waystones page
//! which is only that (MapsTab.vue).
use woke_ui::places::Placed as _;
use super::PageCx;
use crate::look::*;
use crate::parts::bits::{NAME, info};
use crate::parts::on;
use crate::parts::slider::{Range, slider};
use gpui::{AnyElement, AnyView, App, Context, Window, div, prelude::*, px};

const MAPS: &str = "Normal maps show by tier, not price: most are worth under a chaos.\n- Maps under the tier you pick hide. Past tier 16, only special maps show.\n- **Endgame**, **Guardian and Citadel** and **Blighted** maps are priced by poe.ninja.\n- **Originator**, **Content mods** and **Corrupted** have no price: they start from a guess (**est.**), and you set the step or price.\n- A guess under the line never hides a map: it shows small in its colour from your tier.\n\nUnique maps stay with Uniques, and Valdo maps always show.";
const WAYSTONES: &str = "Waystones show by tier: most are worth little.\n- Waystones under the tier you pick hide. Past tier 16, plain waystones hide.\n- A waystone above the map you're in (an upgrade) shows louder.\n- A corrupted waystone with 7 mods, or an enchanted one, always shows.\n- From Uber strict, normal and magic waystones 5 tiers under your map hide (4 on Uber plus).";

struct Page { p: PageCx }
pub fn view(p: &PageCx, _: &mut Window, cx: &mut App) -> AnyView {
    let p = p.clone();
    cx.new(|cx| { cx.observe(&p.filter, |_, _, cx| cx.notify()).detach(); Page { p } }).into()
}
impl Render for Page {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().placed("waystones").flex().flex_col().size_full().overflow_y_scroll().px(px(12.)).py(px(10.)).child(map_from(&self.p, window, cx))
    }
}

pub fn tier_words(from: i64, poe2: bool) -> String {
    match from { ..=1 => "every tier".into(), 17.. => if poe2 { "none".into() } else { "none (special maps only)".into() }, n => format!("tier {n}") }
}
pub fn note(is_on: bool, from: i64, poe2: bool) -> String {
    match (poe2, is_on, from) {
        (true, false, _) => "Off: waystones show by their tier. At Uber strict and up, Strictness still hides normal and magic ones far under your map.".into(),
        (true, _, ..=1) => "Every waystone shows.".into(),
        (true, _, 17..) => "Plain waystones hide. Corrupted 7-mod and enchanted ones still show.".into(),
        (true, _, n) => format!("Waystones under tier {n} hide. Corrupted 7-mod and enchanted ones still show."),
        (false, false, _) => "Off: the filter's plain map rules decide.".into(),
        (false, _, ..=1) => "Every map shows.".into(),
        (false, _, 17..) => "Every normal map hides. Special maps still show.".into(),
        (false, _, n) => format!("Normal maps under tier {n} hide. Special maps still show."),
    }
}

pub fn map_from(p: &PageCx, window: &mut Window, cx: &mut App) -> AnyElement {
    let f = p.filter.read(cx);
    let (is_on, from, poe2) = (f.currency().on, f.currency().map_from, f.poe2());
    let filter = p.filter.clone();
    let set = on(move |n: f64, _: &mut Window, cx: &mut App| filter.update(cx, |f, cx| f.edit_currency(cx, |c| c.map_from = n as i64)));
    let (now, track) = slider("map-from", from as f64, Range { min: 1., max: 17., step: 1. }, false, set, window, cx);
    let now = now as i64;
    div().flex().flex_col().flex_none().gap(px(6.))
        .child(div().flex().flex_wrap().items_center().gap(px(10.)).px(px(10.)).py(px(6.)).border_1().border_color(LINE).rounded(px(2.)).bg(PANEL_2)
            .child(div().body(SM).text_color(NAME).child(if poe2 { "Show waystones from" } else { "Show normal maps from" })).child(info("map-info", if poe2 { WAYSTONES } else { MAPS }))
            .child(div().flex().w(px(352.)).child(track)).child(div().body(SM).semibold().text_color(ACCENT).min_w(px(58.)).child(tier_words(now, poe2))))
        .child(div().flex().flex_wrap().gap(px(3.)).children((1..=16).map(|t| {
            div().w(px(26.)).flex().justify_center().py(px(2.)).border_1().border_color(c(0xc8c8c8)).bg(c(0x141414)).text_color(c(0xebebeb)).body(XS).when(t < now, |d| d.opacity(0.35).line_through()).child(t.to_string())
        })))
        .child(div().body(SM).text_color(DIM).child(note(is_on, now, poe2))).into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn words_for_a_tier() {
        assert_eq!((tier_words(1, false), tier_words(12, true), tier_words(17, false), tier_words(17, true)), ("every tier".into(), "tier 12".into(), "none (special maps only)".into(), "none".into()));
        assert_eq!(note(true, 14, false), "Normal maps under tier 14 hide. Special maps still show.");
        assert_eq!(note(false, 14, false), "Off: the filter's plain map rules decide.");
        assert_eq!(note(true, 17, true), "Plain waystones hide. Corrupted 7-mod and enchanted ones still show.");
    }
}
