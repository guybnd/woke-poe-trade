//! Number boxes: the header's chips and a row's min and max. Type, scroll or
//! drag sideways.
use super::{Drag, Panel, PanelEvent};
use gpui::{Context, Focusable, MouseButton, MouseDownEvent, MouseMoveEvent, Rgba, ScrollDelta, ScrollEvent, Window, div, prelude::*, px};
use std::collections::HashMap;
use woke_price::look::order::is_socket_box;
use woke_price::look::slider::{self, End};
use woke_price::*;
use woke_ui::theme::*;
use woke_ui::widgets::{picture, tip};

/// The header's numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Num { Links, MapTier, AreaLevel, SentinelCharge, Sockets, ItemLevel, RequiredLevel, Stock, WhiteSockets, GemLevel, Quality, Red, Green, Blue }

impl Num {
    /// In the order the chips stand.
    pub const CHIPS: [Num; 11] = [
        Num::Links, Num::MapTier, Num::AreaLevel, Num::SentinelCharge, Num::Sockets, Num::ItemLevel, Num::RequiredLevel,
        Num::Stock, Num::WhiteSockets, Num::GemLevel, Num::Quality,
    ];
    pub const COLOURS: [Num; 3] = [Num::Red, Num::Green, Num::Blue];

    /// The highest the game has.
    fn limit(self) -> f64 {
        match self {
            Num::Links | Num::Sockets | Num::WhiteSockets | Num::Red | Num::Green | Num::Blue => 6.,
            Num::MapTier => 17.,
            Num::AreaLevel => 86.,
            Num::ItemLevel | Num::RequiredLevel => 100.,
            Num::GemLevel => 21.,
            Num::Quality => 30.,
            Num::SentinelCharge | Num::Stock => f64::INFINITY,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NumberBox { Head(Num, bool), Row(RowId, End2) }
/// `End`, as a map key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum End2 { Min, Max }

impl From<End> for End2 {
    fn from(e: End) -> End2 {
        match e { End::Min => End2::Min, End::Max => End2::Max }
    }
}

/// A row's wheel and drag step: a hundredth, a tenth or one, by its size.
fn row_step(r: &RowRoll) -> f64 {
    if !r.dp || r.value.abs() >= 10. { 1. } else if r.value.abs() < 2.3 { 0.01 } else { 0.1 }
}

impl Panel {
    pub(crate) fn num(&self, n: Num) -> Option<FilterNumeric> {
        let f = &self.preset().filters;
        match n {
            Num::Links => f.linked_sockets,
            Num::MapTier => f.map_tier,
            Num::AreaLevel => f.area_level,
            Num::SentinelCharge => f.sentinel_charge,
            Num::ItemLevel => f.item_level,
            Num::RequiredLevel => f.required_level,
            Num::Stock => f.stack_size,
            Num::WhiteSockets => f.white_sockets,
            Num::GemLevel => f.gem_level,
            Num::Quality => f.quality,
            Num::Red => f.socket_colours.map(|c| c[0]),
            Num::Green => f.socket_colours.map(|c| c[1]),
            Num::Blue => f.socket_colours.map(|c| c[2]),
            Num::Sockets => self.stats().iter().map(FilterOrGroup::head).find(|r| is_socket_box(r)).map(|r| FilterNumeric {
                value: r.roll.as_ref().and_then(|r| r.min).unwrap_or(0.), max: None, disabled: r.disabled, suggested: false,
            }),
        }
    }

    fn edit_num(&mut self, n: Num, change: impl FnOnce(&mut FilterNumeric)) {
        if n == Num::Sockets {
            let Some(mut now) = self.num(n) else { return };
            change(&mut now);
            let row = self.preset_mut().stats.iter_mut().map(FilterOrGroup::head_mut).find(|r| is_socket_box(r));
            if let Some(row) = row {
                row.disabled = now.disabled;
                if let Some(r) = &mut row.roll { r.min = Some(now.value) }
            }
            return;
        }
        let f = &mut self.preset_mut().filters;
        let at = match n {
            Num::Links => &mut f.linked_sockets,
            Num::MapTier => &mut f.map_tier,
            Num::AreaLevel => &mut f.area_level,
            Num::SentinelCharge => &mut f.sentinel_charge,
            Num::ItemLevel => &mut f.item_level,
            Num::RequiredLevel => &mut f.required_level,
            Num::Stock => &mut f.stack_size,
            Num::WhiteSockets => &mut f.white_sockets,
            Num::GemLevel => &mut f.gem_level,
            Num::Quality => &mut f.quality,
            Num::Red | Num::Green | Num::Blue => {
                let i = Num::COLOURS.iter().position(|c| *c == n).unwrap_or(0);
                if let Some(c) = &mut f.socket_colours { change(&mut c[i]) }
                return;
            }
            Num::Sockets => return,
        };
        if let Some(at) = at { change(at) }
    }

    /// The item in hand always fits, whatever the game's highest is.
    pub(crate) fn start_ceilings(&self) -> HashMap<Num, f64> {
        Num::CHIPS.into_iter().chain(Num::COLOURS)
            .filter_map(|n| self.num(n).map(|f| (n, n.limit().max(f.value).max(f.max.unwrap_or(0.)))))
            .collect()
    }

    pub(crate) fn number(&self, id: NumberBox) -> Option<f64> {
        match id {
            NumberBox::Head(n, max) => self.num(n).and_then(|f| if max { f.max } else { Some(f.value) }),
            NumberBox::Row(row, end) => {
                let roll = self.row(row)?.roll.as_ref()?;
                if end == End2::Min { roll.min } else { roll.max }
            }
        }
    }

    /// Changing a number switches it on.
    pub(crate) fn set_number(&mut self, id: NumberBox, v: Option<f64>, cx: &mut Context<Self>) {
        match id {
            NumberBox::Head(n, max) => {
                let top = self.ceilings.get(&n).copied().unwrap_or(f64::INFINITY);
                let v = v.map(|v| v.clamp(0., top));
                self.edit_num(n, |f| {
                    if max { f.max = v } else if let Some(v) = v { f.value = v }
                    if v.is_some() { f.disabled = false }
                });
            }
            NumberBox::Row(row, end) => if let Some(r) = self.row_mut(row) {
                if let Some(roll) = &mut r.roll { if end == End2::Min { roll.min = v } else { roll.max = v } }
                r.disabled = false;
            },
        }
        self.changed(cx);
    }

    /// A header number left empty reads 0 and is off.
    pub(crate) fn left_box(&mut self, id: NumberBox, cx: &mut Context<Self>) {
        let NumberBox::Head(n, false) = id else { return };
        if self.boxes.get(&id).is_some_and(|b| b.0.read(cx).value().is_none()) {
            self.edit_num(n, |f| { f.value = 0.; f.disabled = true });
            self.changed(cx);
        }
    }

    fn step_of(&self, id: NumberBox) -> f64 {
        match id {
            NumberBox::Head(..) => 1.,
            NumberBox::Row(row, _) => self.row(row).and_then(|r| r.roll.as_ref()).map_or(1., row_step),
        }
    }
    /// Where a wheel or drag starts: the box's number, else the one it would search by default.
    fn from_of(&self, id: NumberBox) -> f64 {
        self.number(id).unwrap_or_else(|| match id {
            NumberBox::Row(row, end) => self.row(row).and_then(|r| r.roll.as_ref())
                .map_or(0., |r| if end == End2::Min { r.default.min } else { r.default.max }),
            _ => 0.,
        })
    }
    pub(crate) fn step(&mut self, id: NumberBox, by: i32, cx: &mut Context<Self>) {
        let step = self.step_of(id);
        self.set_number(id, Some(on_step(self.from_of(id) + by as f64 * step, step)), cx);
    }
    fn wheel(&mut self, id: NumberBox, e: &ScrollEvent, cx: &mut Context<Self>) {
        let y = match e.delta { ScrollDelta::Lines(l) => l.y, ScrollDelta::Pixels(p) => p.y.into() };
        if y != 0. { self.step(id, if y > 0. { 1 } else { -1 }, cx) }
        cx.stop_propagation();
    }
    fn press(&mut self, id: NumberBox, e: &MouseDownEvent, cx: &mut Context<Self>) {
        self.drag = Some(Drag::Number { target: id, from: e.position, start: self.from_of(id), steps: 0, moved: false });
        cx.stop_propagation();
        cx.notify();
    }

    pub(crate) fn drag_to(&mut self, e: &MouseMoveEvent, cx: &mut Context<Self>) {
        match &mut self.drag {
            Some(Drag::Number { target, from, start, steps, moved }) => {
                let dx = f32::from(e.position.x - from.x);
                if !*moved && dx.abs() < 3. { return }
                *moved = true;
                let now = (dx / 8.).trunc() as i32;
                if now == *steps { return }
                *steps = now;
                let (id, start) = (*target, *start);
                let step = self.step_of(id);
                self.set_number(id, Some(on_step(start + now as f64 * step, step)), cx);
            }
            Some(Drag::Slide { row, end, track }) => {
                let k = f64::from((e.position.x - track.left()) / track.size.width).clamp(0., 1.);
                let (row, end) = (*row, *end);
                self.slide(row, end, k, cx);
            }
            _ => {}
        }
    }
    pub(crate) fn slide(&mut self, row: RowId, end: End, k: f64, cx: &mut Context<Self>) {
        let Some(r) = self.row_mut(row) else { return };
        r.disabled = false;
        if let Some(roll) = &mut r.roll && let Some(b) = roll.bounds {
            let v = slider::value_at(k, b, end, roll.dp);
            slider::edit(roll, end, v);
        }
        self.changed(cx);
    }
    pub(crate) fn drop_drag(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // A press on a number that didn't move types in it.
        if let Some(Drag::Number { target, moved: false, .. }) = self.drag.take() && let Some((field, _)) = self.boxes.get(&target) {
            let field = field.clone();
            window.focus(&field.focus_handle(cx), cx);
            field.update(cx, |f, cx| f.select_all_text(cx));
        }
        cx.notify();
    }

    /// The box itself, with a cover that takes drags until it's typed in.
    pub(crate) fn box_of(&mut self, id: NumberBox, placeholder: &'static str, ink: Rgba, window: &mut Window, cx: &mut Context<Self>) -> gpui::Div {
        let field = self.number_box(id, placeholder, window, cx);
        field.update(cx, |f, _| f.set_colour(ink));
        let typing = field.read(cx).is_focused(window);
        div().relative().on_scroll(cx.listener(move |this, e, _, cx| this.wheel(id, e, cx)))
            .child(field)
            .when(!typing, |d| d.child(div().absolute().inset_0().cursor_ew_resize()
                .on_mouse_down(MouseButton::Left, cx.listener(move |this, e, _, cx| this.press(id, e, cx)))))
    }

    /// "Quality 20": the word switches it, ‹ and › show while pointed at.
    pub(crate) fn num_chip(&mut self, n: Num, slim: bool, window: &mut Window, cx: &mut Context<Self>) -> Option<gpui::AnyElement> {
        let f = self.num(n)?;
        let (h, text) = if slim { (px(17.), px(12.)) } else { (px(24.), MD) };
        let on = !f.disabled;
        let ink = if on { GOLD_HI } else { c(0x8f897e) };
        let both = matches!(n, Num::ItemLevel | Num::RequiredLevel) && self.num(Num::ItemLevel).is_some() && self.num(Num::RequiredLevel).is_some();
        let word = match n {
            Num::Links => "Links:",
            Num::MapTier if self.data.is_poe2() => "Waystone Tier",
            Num::MapTier => "Map Tier:",
            Num::AreaLevel => "Area Level:",
            Num::SentinelCharge => "Charge:",
            Num::Sockets => "",
            Num::ItemLevel if both => "iLvl \u{2265}",
            Num::ItemLevel => "iLvl",
            Num::RequiredLevel => "Req \u{2264}",
            Num::Stock => "Stock:",
            Num::WhiteSockets => "White:",
            Num::GemLevel => "Level:",
            Num::Quality => "Quality:",
            Num::Red => "R", Num::Green => "G", Num::Blue => "B",
        }.trim_end_matches(':');
        let help = match n {
            Num::Sockets => "Augmentable sockets, for runes and soul cores.\nClick to turn on or off. Scroll or type to change it.",
            Num::ItemLevel => "Item level: items of this level or higher.",
            Num::RequiredLevel => "Level requirement: items that need this level or lower.",
            _ => "Click to turn on or off. Scroll, drag or type to change it.",
        };
        let id = NumberBox::Head(n, false);
        let wide = |v: Option<f64>| px((0.6 + v.map_or(1, |v| v.to_string().len()) as f32) * 7.6 + 2.);
        let arrow = |key: &'static str, sign: &'static str, by: i32, cx: &mut Context<Self>| {
            div().id(key).w(px(12.)).text_center().num(MD).bold().text_color(GOLD).opacity(0.).group_hover("num", |s| s.opacity(1.))
                .hover(|s| s.text_color(GOLD_HI)).cursor_pointer().child(sign)
                .on_click(cx.listener(move |this, _, _, cx| this.step(id, by, cx)))
        };
        let less = arrow("less", "\u{2039}", -1, cx);
        let more = arrow("more", "\u{203a}", 1, cx);
        let value = self.box_of(id, "", ink, window, cx).w(wide(Some(f.value)));
        let max = f.max.is_some().then(|| self.box_of(NumberBox::Head(n, true), "\u{2026}", ink, window, cx).w(wide(f.max)));
        Some(div().id(("num", n as usize)).group("num").flex().flex_none().items_center().gap(px(1.)).h(h).pl(px(8.)).pr(px(2.))
            .label(text).text_color(ink).bg(c(0x0f0b07)).border_1().rounded(px(2.)).shadow(vec![shadow(0., 1., 2., 0., c(0), true)])
            .border_color(if on { c(0xc8a25a) } else { c(0x3a2c18) })
            .when(f.suggested && !on, |d| d.border_dashed())
            .on_scroll(cx.listener(move |this, e, _, cx| this.wheel(id, e, cx)))
            .child(div().id("word").pr(px(2.)).cursor_pointer().hover(|s| s.text_color(GOLD_HI)).tooltip(tip(help))
                .on_click(cx.listener(move |this, _, _, cx| { this.edit_num(n, |f| f.disabled = !f.disabled); this.changed(cx) }))
                .map(|d| if n == Num::Sockets { d.child(picture("currency/artificers-orb.png", 18.)) } else { d.child(word) }))
            .when(both, |d| d.child(div().id("swap").px(px(2.)).cursor_pointer().text_color(FAINT).hover(|s| s.text_color(GOLD_HI))
                .tooltip(tip(if n == Num::RequiredLevel { "Swap to item level" } else { "Swap to level requirement" }))
                .child(icon('\u{f362}', px(9.)))
                .on_click(cx.listener(move |this, _, _, cx| this.swap_level(n, cx)))))
            .child(div().flex_1()).child(less)
            .child(value.num(MD).semibold())
            .children(max.map(|m| div().flex().items_center().num(MD).child("\u{2013}").child(m.semibold())))
            .child(more)
            .into_any_element())
    }

    /// Item level or level requirement: one at a time, on if the other was.
    fn swap_level(&mut self, from: Num, cx: &mut Context<Self>) {
        let to = if from == Num::ItemLevel { Num::RequiredLevel } else { Num::ItemLevel };
        let off = self.num(from).is_none_or(|f| f.disabled);
        self.edit_num(from, |f| f.disabled = true);
        self.edit_num(to, |f| f.disabled = off);
        self.level = to;
        self.changed(cx);
    }
    /// The level chip to show: one that's on, else the one picked last.
    pub(crate) fn level_shown(&self) -> Num {
        match (self.num(Num::ItemLevel), self.num(Num::RequiredLevel)) {
            (Some(i), Some(_)) if !i.disabled => Num::ItemLevel,
            (Some(_), Some(r)) if !r.disabled => Num::RequiredLevel,
            (Some(_), Some(_)) => self.level,
            (None, Some(_)) => Num::RequiredLevel,
            _ => Num::ItemLevel,
        }
    }

    pub(crate) fn submit(&mut self, cx: &mut Context<Self>) {
        cx.emit(PanelEvent::Search);
    }
}

/// Rounded to the step, so 0.1 steps don't collect float noise.
fn on_step(v: f64, step: f64) -> f64 {
    let scale = (1. / step).round();
    (v * scale).round() / scale
}
