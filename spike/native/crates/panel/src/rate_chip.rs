//! The title bar's divine rate, and the ladder of divine fractions under it.
use woke_ui::places::Placed as _;
use super::Market;
use super::ninja::{coin_file, price_text};
use woke_ui::widgets::key_cap;
use gpui::{Bounds, Context, EventEmitter, MouseButton, MouseDownEvent, Pixels, Point, Window, anchored, canvas, deferred, div, point, prelude::*, px};
use std::cell::Cell;
use std::rc::Rc;
use woke_net::prices::card::{DivRate, div_rate};
use woke_net::prices::units::PriceUnit;
use woke_ui::look;
use woke_ui::theme::*;
use woke_ui::widgets::picture;

/// How much of the chip has room beside the league's name.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fit {
    Full,
    /// Only the rate, without the divine and "=".
    Short,
    Hidden,
}

pub enum RateEvent {
    /// Right-clicked here: open the price unit menu.
    UnitMenu(Point<Pixels>),
}

pub struct RateChip {
    market: Market,
    poe2: bool,
    unit: PriceUnit,
    fit: Fit,
    hovered: bool,
    at: Rc<Cell<Bounds<Pixels>>>,
}
impl EventEmitter<RateEvent> for RateChip {}

impl RateChip {
    pub fn new(market: Market, poe2: bool, unit: PriceUnit) -> Self {
        RateChip { market, poe2, unit, fit: Fit::Full, hovered: false, at: Rc::default() }
    }
    pub fn set_unit(&mut self, unit: PriceUnit, cx: &mut Context<Self>) {
        self.unit = unit;
        cx.notify();
    }
    pub fn set_fit(&mut self, fit: Fit, cx: &mut Context<Self>) {
        if self.fit != fit {
            self.fit = fit;
            cx.notify();
        }
    }
    /// The most that fits left of `edge`, where the league's plaque starts.
    /// Uses where the chip was last drawn.
    pub fn fit_before(&self, edge: Pixels) -> Fit {
        let Some(v) = self.rate() else { return Fit::Full };
        // Its words grow with the text size, its two pictures don't.
        let text = gpui::text_scale();
        let digits = v.text.trim_end_matches(|ch: char| !ch.is_ascii_digit()).chars().count() as f32 * 7.6 * text + 14.;
        let left = self.at.get().origin.x;
        if left + px(digits + 26. + 10. * text) <= edge { Fit::Full } else if left + px(digits) <= edge { Fit::Short } else { Fit::Hidden }
    }
    /// Shows or hides the ladder.
    pub fn show_ladder(&mut self, on: bool, cx: &mut Context<Self>) {
        self.hovered = on;
        cx.notify();
    }
    fn rate(&self) -> Option<DivRate> {
        div_rate(&self.market.prices.book().rates(self.unit))
    }

    fn ladder(&self, v: &DivRate) -> impl IntoElement + use<> {
        let poe2 = self.poe2;
        let divine = move |size: f32| picture(coin_file("div", poe2), size);
        div().px(px(10.)).pt(px(6.)).pb(px(7.)).bg(TIP_BG).border_1().border_color(FRAME).rounded(px(2.))
            .shadow(vec![shadow(0., 0., 0., 1., c(0), false), shadow(0., 10., 30., 0., ca(0, 0.6), false)])
            .text_color(FG).num(SM).line_height(px(16.7)).whitespace_nowrap()
            .child(div().flex().items_center().gap(px(5.)).pb(px(4.)).mb(px(3.)).border_b_1().border_color(LINE).child(divine(13.8))
                .child(div().label(SM).text_color(GOLD).child("Divine Orb")).child(div().flex_1()).child(price_text(&v.text, 11.5, poe2).pl(px(14.))))
            .children(v.ladder.iter().map(|r| div().flex().items_center()
                .child(div().flex().flex_1().items_center().justify_end().child(r.div.to_string()).child(div().ml(px(1.)).child(divine(12.))))
                .child(div().px(px(8.)).text_color(FAINT).child("→"))
                .child(div().flex().flex_1().justify_end().child(price_text(&r.text, 11.5, poe2)))))
            .child(div().mt(px(4.)).pt(px(4.)).border_t_1().border_color(LINE).flex().items_center().gap(px(10.)).text_size(XS).text_color(FAINT)
                .child("From poe.ninja").child(div().flex_1()).child(div().flex().items_center().gap(px(4.)).child(key_cap("Right-click")).child("unit")))
    }
}

impl Render for RateChip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(v) = self.rate() else {
            return if self.market.prices.is_loading() {
                div().px(px(8.)).child(icon('\u{f110}', px(12.)).text_color(DIM)).into_any_element()
            } else {
                div().w(px(32.)).into_any_element()
            };
        };
        let (at, poe2) = (self.at.clone(), self.poe2);
        let spot = canvas(move |b, _, _| at.set(b), |_, _, _, _| ()).absolute().size_full();
        if self.fit == Fit::Hidden { return div().relative().size(px(1.)).child(spot).into_any_element() }
        let b = self.at.get();
        div().placed("divine-rate").relative().flex().flex_none().items_center().gap(px(4.)).h(look::tall(24.)).px(px(4.)).ml(px(-4.)).num(MD).text_color(DIM).whitespace_nowrap()
            .hover(|s| s.text_color(FG)).child(spot)
            .when(self.fit == Fit::Full, |d| d.child(picture(coin_file("div", poe2), 14.3)).child(div().opacity(0.7).child("=")))
            .child(price_text(&v.text, 13., poe2))
            .on_hover(cx.listener(|this, on: &bool, _, cx| this.show_ladder(*on, cx)))
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| this.show_ladder(false, cx)))
            .on_mouse_down(MouseButton::Right, cx.listener(|this, e: &MouseDownEvent, _, cx| {
                this.show_ladder(false, cx);
                cx.emit(RateEvent::UnitMenu(e.position));
            }))
            .when(self.hovered, |d| d.child(deferred(
                anchored().position(point(b.origin.x, b.origin.y + b.size.height + px(6.))).snap_to_window_with_margin(px(6.)).child(self.ladder(&v)),
            ).with_priority(2)))
            .into_any_element()
    }
}
