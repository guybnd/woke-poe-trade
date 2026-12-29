//! Number boxes: the header's chips and a row's min and max. Type, scroll or
//! drag sideways.
use woke_ui::places::Placed as _;
use super::{Drag, Panel};
use gpui::{Context, Focusable, MouseButton, MouseDownEvent, MouseMoveEvent, Rgba, ScrollDelta, ScrollEvent, SharedString, Window, div, prelude::*, px};
use std::collections::HashMap;
use woke_price::actions::number::{self, limit};
use woke_price::look::order::{is_socket_box, is_uses_box};
use woke_price::look::slider::{self, End};
use woke_price::*;
use woke_ui::look;
use woke_ui::text_input::wheel;
use woke_ui::theme::*;
use woke_price::filters::waystone::{asks_top_tier, top_tier_changed};
use woke_ui::widgets::tip;

/// The header's numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Num { Links, MapTier, AreaLevel, SentinelCharge, Sockets, Uses, ItemLevel, RequiredLevel, Stock, WhiteSockets, GemLevel, /** A gem's levels without corruption. */ OwnLevel, /** Those from it. */ VaalLevel, Quality, Red, Green, Blue }

impl Num {
    /// The mod row a box stands for.
    fn is_row(self, r: &StatFilter) -> bool {
        match self { Num::Sockets => is_socket_box(r), Num::Uses => is_uses_box(r), _ => false }
    }

    /// In the order the chips stand.
    pub const CHIPS: [Num; 12] = [
        Num::Links, Num::MapTier, Num::AreaLevel, Num::SentinelCharge, Num::Sockets, Num::Uses, Num::ItemLevel, Num::RequiredLevel,
        Num::Stock, Num::WhiteSockets, Num::GemLevel, Num::Quality,
    ];
    pub const COLOURS: [Num; 3] = [Num::Red, Num::Green, Num::Blue];

    /// The highest the game has.
    fn limit(self) -> Option<f64> {
        Some(match self {
            Num::Links => limit::LINKS,
            Num::Sockets | Num::WhiteSockets | Num::Red | Num::Green | Num::Blue => limit::SOCKETS,
            Num::Uses => limit::USES,
            Num::MapTier => limit::MAP_TIER,
            Num::AreaLevel => limit::AREA_LEVEL,
            Num::ItemLevel => limit::ITEM_LEVEL,
            Num::RequiredLevel => limit::REQUIRED_LEVEL,
            Num::GemLevel => limit::GEM_LEVEL,
            Num::Quality => limit::QUALITY,
            Num::SentinelCharge | Num::Stock | Num::OwnLevel | Num::VaalLevel => return None,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NumberBox { Head(Num, bool), Row(RowId, End2), Add(AddBox), /** An item picker's. */ Pick(End2),
    /** A line of a picked mod: the pick, its line. */ PickLine(usize, usize, End2),
    /** A number of the map search, by its tile. */ Map(&'static str), /** How many a bulk seller has at least. */ Bulk }
/// The boxes of the mods added by hand, by their place, and of their groups.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AddBox { Min(usize), Max(usize), Weight(usize), GroupMin(u32), GroupMax(u32) }
/// `End`, as a map key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum End2 { Min, Max }

/// How far the mouse goes for one step: a number with few values takes more, one in percent less.
fn pace(id: NumberBox) -> f64 {
    match id { NumberBox::Map("Revives") => 28., NumberBox::Map(_) => 4., NumberBox::Bulk => 12., _ => number::DRAG_STEP_PX }
}

impl From<End2> for End {
    fn from(e: End2) -> End {
        match e { End2::Min => End::Min, End2::Max => End::Max }
    }
}
impl From<End> for End2 {
    fn from(e: End) -> End2 {
        match e { End::Min => End2::Min, End::Max => End2::Max }
    }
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
            Num::OwnLevel | Num::VaalLevel => return self.gem_part(n),
            Num::Quality => f.quality,
            Num::Red => f.socket_colours.map(|c| c[0]),
            Num::Green => f.socket_colours.map(|c| c[1]),
            Num::Blue => f.socket_colours.map(|c| c[2]),
            Num::Sockets | Num::Uses => self.stats().iter().map(FilterOrGroup::head).find(|r| n.is_row(r)).map(|r| FilterNumeric {
                value: r.roll.as_ref().and_then(|r| r.min).unwrap_or(0.), max: None, disabled: r.disabled, suggested: false,
            }),
        }
    }

    pub(crate) fn edit_num(&mut self, n: Num, change: impl FnOnce(&mut FilterNumeric)) {
        if matches!(n, Num::Sockets | Num::Uses) {
            let Some(mut now) = self.num(n) else { return };
            change(&mut now);
            let row = self.preset_mut().stats.iter_mut().map(FilterOrGroup::head_mut).find(|r| n.is_row(r));
            if let Some(row) = row {
                row.disabled = now.disabled;
                if let Some(r) = &mut row.roll { r.min = Some(now.value) }
            }
            return;
        }
        if matches!(n, Num::OwnLevel | Num::VaalLevel) {
            let Some(mut now) = self.num(n) else { return };
            change(&mut now);
            return self.set_gem_part(n, now.max.unwrap_or(now.value));
        }
        // One number: its other end goes along.
        let just = self.is_just(n);
        let top = asks_top_tier(&self.preset().filters);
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
            Num::Sockets | Num::Uses | Num::OwnLevel | Num::VaalLevel => return,
        };
        if let Some(at) = at {
            let was = at.value;
            change(at);
            if just { if at.value == was && let Some(m) = at.max { at.value = m } at.max = Some(at.value) }
        }
        let now = asks_top_tier(&self.preset().filters);
        if now != top {
            top_tier_changed(self.preset_mut(), now);
        }
    }

    /// The item in hand always fits, whatever the game's highest is.
    pub(crate) fn start_ceilings(&self) -> HashMap<Num, f64> {
        Num::CHIPS.into_iter().chain(Num::COLOURS)
            .filter_map(|n| {
                let limit = if n == Num::MapTier && self.data.is_poe2() { Some(limit::WAYSTONE_TIER) } else { n.limit() };
                self.num(n).map(|f| (n, number::ceiling(limit, &f)))
            })
            .collect()
    }

    pub(crate) fn number(&self, id: NumberBox) -> Option<f64> {
        match id {
            NumberBox::Head(n, max) => self.num(n).and_then(|f| if max { f.max } else { Some(f.value) }),
            NumberBox::Row(row, end) => {
                let roll = self.row(row)?.roll.as_ref()?;
                if end == End2::Min { roll.min } else { roll.max }
            }
            NumberBox::Add(b) => {
                let f = &self.preset().filters;
                let of = |id| f.added_groups.iter().find(move |g| g.id == id);
                match b {
                    AddBox::Min(i) => f.added_mods.get(i)?.min,
                    AddBox::Max(i) => f.added_mods.get(i)?.max,
                    AddBox::Weight(i) => f.added_mods.get(i)?.weight,
                    AddBox::GroupMin(id) => of(id)?.min,
                    AddBox::GroupMax(id) => of(id)?.max,
                }
            }
            NumberBox::Pick(end) => {
                let (min, max) = self.preset().filters.picker.as_ref()?.num?;
                if end == End2::Min { min } else { max }
            }
            NumberBox::PickLine(pick, line, end) => {
                let (key, line) = self.pick_line(pick, line)?;
                let r = self.preset().filters.picker.as_ref()?.range(&key, &line.id)?;
                if end == End2::Min { r.min } else { r.max }
            }
            // One the map hasn't got starts at what's usual.
            NumberBox::Map(label) => {
                let t = self.map_numbers().iter().find(|t| t.label == label)?;
                Some(t.min.filter(|_| t.on).or(t.value.filter(|v| *v > 0.)).unwrap_or_else(|| woke_price::maps::board::gentle(label, self.data.is_poe2())))
            }
            NumberBox::Bulk => Some(f64::from(self.kit.maps.bulk_least())),
        }
    }

    /// Changing a number switches it on.
    pub(crate) fn set_number(&mut self, id: NumberBox, v: Option<f64>, cx: &mut Context<Self>) {
        self.changes.number = true;
        match id {
            // Below 0 where corruption took a level.
            NumberBox::Head(Num::VaalLevel, _) => if let Some(v) = v { self.set_gem_part(Num::VaalLevel, v) },
            NumberBox::Head(n, max) => {
                let top = self.ceiling(n);
                self.edit_num(n, |f| {
                    number::set_chip(f, if max { End::Max } else { End::Min }, v, top);
                    if v.is_some() { f.disabled = false }
                });
            }
            NumberBox::Row(row, end) => if let Some(r) = self.row_mut(row) {
                if let Some(roll) = &mut r.roll { if end == End2::Min { roll.min = v } else { roll.max = v } }
                r.disabled = false;
            },
            NumberBox::Add(b) => {
                let f = &mut self.preset_mut().filters;
                match b {
                    AddBox::Min(i) => if let Some(m) = f.added_mods.get_mut(i) { m.min = v },
                    AddBox::Max(i) => if let Some(m) = f.added_mods.get_mut(i) { m.max = v },
                    AddBox::Weight(i) => if let Some(m) = f.added_mods.get_mut(i) { m.weight = v },
                    AddBox::GroupMin(id) => if let Some(g) = woke_price::add::group_mut(f, id) { g.min = v },
                    AddBox::GroupMax(id) => if let Some(g) = woke_price::add::group_mut(f, id) { g.max = v },
                }
            }
            NumberBox::Pick(end) => if let Some((min, max)) = self.preset_mut().filters.picker.as_mut().and_then(|p| p.num.as_mut()) {
                *(if end == End2::Min { min } else { max }) = v;
            },
            NumberBox::PickLine(pick, line, end) => if let Some((key, line)) = self.pick_line(pick, line) && let Some(p) = &mut self.preset_mut().filters.picker {
                p.set_range(&key, &line, |r| *(if end == End2::Min { &mut r.min } else { &mut r.max }) = v);
            },
            NumberBox::Map(label) => if let Some(v) = v { self.strip_edit(|s, at| s.drag_min(at, label, v)); },
            NumberBox::Bulk => return self.set_bulk_least(v.unwrap_or(0.), cx),
        }
        self.changed(cx);
    }

    /// A header number left empty reads 0 and is off, unless its max still asks for something.
    pub(crate) fn left_box(&mut self, id: NumberBox, cx: &mut Context<Self>) {
        self.settle(id, cx);
        if self.typed == Some(id) { self.typed = None }
        let NumberBox::Head(n, false) = id else { return };
        if self.num(n).is_some_and(|f| !f.disabled && (f.max.is_none() || self.is_just(n))) && self.boxes.get(&id).is_some_and(|b| b.0.read(cx).value().is_none()) {
            self.edit_num(n, |f| { f.value = 0.; f.disabled = true });
            self.changed(cx);
        }
    }

    pub(crate) fn ceiling(&self, n: Num) -> f64 {
        self.ceilings.get(&n).copied().unwrap_or(f64::INFINITY)
    }
    fn nudge(&mut self, n: Num, max: bool, by: f64, cx: &mut Context<Self>) {
        self.changes.number = true;
        if n == Num::VaalLevel { let v = self.num(n).map(|f| f.value + by); return self.set_number(NumberBox::Head(n, false), v, cx) }
        let top = self.ceiling(n);
        let push = self.as_tooltip();
        self.edit_num(n, |f| {
            // The other end is no stop there: it goes along.
            let other = f.max.filter(|_| push && !max);
            if other.is_some() { f.max = None }
            number::nudge_chip(f, if max { End::Max } else { End::Min }, by, top);
            if let Some(m) = other { f.max = Some(m.max(f.value)) }
        });
        self.changed(cx);
    }
    pub(crate) fn wheel(&mut self, id: NumberBox, e: &ScrollEvent, cx: &mut Context<Self>) {
        // The header's chips don't scroll, so theirs is always meant for them.
        if !matches!(id, NumberBox::Head(..)) {
            if let Some(up) = wheel::notch(id, e, cx) { self.step(id, up, cx) }
            return;
        }
        let y = match e.delta { ScrollDelta::Lines(l) => l.y, ScrollDelta::Pixels(p) => p.y.into() };
        cx.stop_propagation();
        if y != 0. { self.step(id, y > 0., cx) }
    }
    /// One up or down, by the wheel or the arrow keys.
    pub(crate) fn step(&mut self, id: NumberBox, up: bool, cx: &mut Context<Self>) {
        match id {
            NumberBox::Head(n, max) => self.nudge(n, max, if up { 1. } else { -1. }, cx),
            NumberBox::Row(row, end) => self.wheel_row(row, end.into(), up, cx),
            NumberBox::Add(AddBox::Weight(_)) if self.as_tooltip() => {
                let next = number::wheel(&number::WheelBox { value: self.number(id).or(Some(1.)), step: Some(1.), min: Some(0.), ..Default::default() }, up);
                if next.is_some() { self.set_number(id, next, cx) }
            }
            NumberBox::Add(b) if self.as_tooltip() => {
                use super::tooltip::LineId;
                let (line, end) = match b { AddBox::Min(i) => (LineId::Added(i), End::Min), AddBox::Max(i) => (LineId::Added(i), End::Max), AddBox::GroupMin(g) => (LineId::Group(g), End::Min), AddBox::GroupMax(g) => (LineId::Group(g), End::Max), AddBox::Weight(_) => return };
                let next = match self.reach_of(line) {
                    Some(r) => r.wheel(self.number(id), if end == End::Min { r.own.0 } else { r.own.1 }, 1., up),
                    None => number::wheel(&number::WheelBox { value: self.number(id), step: Some(1.), ..Default::default() }, up),
                };
                if next.is_some() { self.push_number(line, end, next, cx) }
            }
            NumberBox::Add(_) | NumberBox::Pick(_) => {
                let min = matches!(id, NumberBox::Pick(_)).then_some(0.);
                let next = number::wheel(&number::WheelBox { value: self.number(id), step: Some(1.), min, ..Default::default() }, up);
                if next.is_some() { self.set_number(id, next, cx) }
            }
            // An empty box starts at that end of what the mod rolls.
            NumberBox::PickLine(pick, line, end) => {
                let from = self.pick_line(pick, line).map(|(_, l)| if end == End2::Min { l.low } else { l.high });
                let next = number::wheel(&number::WheelBox { value: self.number(id), from, ..Default::default() }, up);
                if next.is_some() { self.set_number(id, next, cx) }
            }
            NumberBox::Map(_) | NumberBox::Bulk => { let v = self.number(id).map(|v| v + if up { 1. } else { -1. }); self.set_number(id, v, cx) }
        }
    }
    /// The wheel over Search bulk, or over Bulk beside the listings.
    pub(crate) fn wheel_bulk(&mut self, e: &ScrollEvent, cx: &mut Context<Self>) {
        cx.stop_propagation();
        let y = match e.delta { ScrollDelta::Lines(l) => l.y, ScrollDelta::Pixels(p) => p.y.into() };
        if y != 0. { self.step(NumberBox::Bulk, y > 0., cx) }
    }
    pub(crate) fn switch_num(&mut self, n: Num, cx: &mut Context<Self>) { if self.switch_gem(n, cx) { return } self.edit_num(n, |f| f.disabled = !f.disabled); self.changed(cx) }
    /// A header number turns on as it's clicked or tabbed into.
    pub(crate) fn enter_box(&mut self, id: NumberBox, cx: &mut Context<Self>) {
        let NumberBox::Head(n, _) = id else { return };
        if self.num(n).is_none_or(|f| !f.disabled) { return }
        self.edit_num(n, |f| f.disabled = false);
        self.changed(cx);
    }
    pub(crate) fn press(&mut self, id: NumberBox, e: &MouseDownEvent, cx: &mut Context<Self>) {
        let start = match id {
            NumberBox::Head(..) | NumberBox::Add(_) | NumberBox::Pick(_) | NumberBox::PickLine(..) | NumberBox::Map(_) | NumberBox::Bulk => self.number(id).unwrap_or(0.),
            NumberBox::Row(row, _) => self.row(row).and_then(number::drag_start).unwrap_or(0.),
        };
        self.drag = Some(Drag::Number { target: id, from: e.position, start, drag: number::Drag::default() });
        cx.stop_propagation();
        cx.notify();
    }

    /// A number's drag goes on past the window's edge: the ones on the right have no room there.
    pub(crate) fn drag_beyond(&self, cx: &mut Context<Self>) -> Option<impl gpui::IntoElement + use<>> {
        if !matches!(self.drag, Some(Drag::Number { .. } | Drag::Along { .. })) { return None }
        // The box with the slider covers the window, which doesn't hear the mouse over it.
        let covered = matches!(self.drag, Some(Drag::Along { .. })) && self.tooltip.pop.is_some() || self.moves_number();
        let panel = cx.entity().downgrade();
        Some(gpui::canvas(|_, _, _| (), move |bounds, _, window, _| window.on_mouse_event(move |e: &MouseMoveEvent, phase, _, cx| {
            if phase == gpui::DispatchPhase::Bubble && (covered || !bounds.contains(&e.position)) { let _ = panel.update(cx, |p, cx| p.drag_to(e, cx)); }
        })).absolute().inset_0())
    }
    pub(crate) fn drag_to(&mut self, e: &MouseMoveEvent, cx: &mut Context<Self>) {
        // It was let go where the window didn't see it, over the game.
        if e.pressed_button.is_none() && self.drag.is_some() { self.drag = None; return cx.notify() }
        if self.drag_moves(e, cx) { return }
        match &mut self.drag {
            Some(Drag::Number { target, from, start, drag }) => {
                let Some(steps) = drag.steps_of(f64::from(f32::from(e.position.x - from.x)), pace(*target)) else { return };
                let (id, start) = (*target, *start);
                match id {
                    NumberBox::Head(n, max) => {
                        let now = self.number(id).unwrap_or(0.);
                        self.nudge(n, max, start + steps - now, cx);
                    }
                    // Only the min box drags.
                    NumberBox::Row(row, End2::Min) => {
                        if let Some(r) = self.row_mut(row) { number::drag_row(r, start, steps) }
                        self.changed(cx);
                    }
                    NumberBox::Map(_) | NumberBox::Bulk => self.set_number(id, Some(start + steps), cx),
                    NumberBox::Row(..) | NumberBox::Add(_) | NumberBox::Pick(_) | NumberBox::PickLine(..) => {}
                }
            }
            Some(Drag::Slide { row, end, track, moved }) => {
                *moved = true;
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
        if matches!(self.drag, Some(Drag::Paint { .. })) { self.finish_sweep(cx); return cx.notify() }
        let drag = self.drag.take();
        if let Some(Drag::Along { id, grab, moved, .. }) = drag { return self.drop_along(id, grab, moved, window, cx) }
        // The roll bar leaves you in the box of the end it set, to type over it.
        if let Some(Drag::Slide { row, end, moved: true, .. }) = drag {
            let id = NumberBox::Row(row, if end == End::Min { End2::Min } else { End2::Max });
            let v = self.number(id);
            if let Some((field, _)) = self.boxes.get(&id) {
                field.update(cx, |f, cx| { f.set_value(v, cx); f.select_all_text(cx) });
                window.focus(&field.focus_handle(cx), cx);
            }
        }
        else if let Some(Drag::Number { target: NumberBox::Bulk, drag, .. }) = drag { if !drag.moved { self.search(true, false, cx) } }
        // On one that's off it turns it on.
        else if let Some(Drag::Number { target: NumberBox::Map(label), drag, .. }) = drag {
            if drag.moved { return cx.notify() }
            if self.map_numbers().iter().any(|t| t.label == label && !t.on) { self.press_number(label, cx) }
            else if let Some((field, _)) = self.maps.mins.get(label) {
                let field = field.clone();
                window.focus(&field.focus_handle(cx), cx);
                field.update(cx, |f, cx| f.select_all_text(cx));
            }
        }
        // A press on a number that didn't move types in it.
        else if let Some(Drag::Number { target, drag, .. }) = drag && !drag.moved && let Some((field, _)) = self.boxes.get(&target) {
            let field = field.clone();
            if let NumberBox::Row(row, end) = target {
                if let Some(r) = self.row_mut(row) { number::focus_row(r, end.into()) }
                self.changed(cx);
                let v = self.number(target);
                field.update(cx, |f, cx| f.set_value(v, cx));
            }
            window.focus(&field.focus_handle(cx), cx);
            field.update(cx, |f, cx| f.select_all_text(cx));
        }
        cx.notify();
    }

    /// The box itself, with a cover that takes drags until it's typed in.
    pub(crate) fn box_of(&mut self, id: NumberBox, placeholder: &'static str, ink: Rgba, window: &mut Window, cx: &mut Context<Self>) -> gpui::Div {
        let field = self.number_box(id, placeholder, window, cx);
        field.update(cx, |f, _| { f.set_colour(ink); f.set_align(gpui::TextAlign::Center) });
        let typing = field.read(cx).is_focused(window);
        div().relative().on_scroll(cx.listener(move |this, e, _, cx| this.wheel(id, e, cx)))
            .child(field)
            .when(!typing, |d| d.child(div().absolute().inset_0().cursor(woke_ui::cursors::NUMBER)
                .on_mouse_down(MouseButton::Left, cx.listener(move |this, e, _, cx| this.press(id, e, cx)))))
    }

    /// "Quality 20": the word switches it, ‹ and › show while pointed at.
    pub(crate) fn num_chip(&mut self, n: Num, slim: bool, window: &mut Window, cx: &mut Context<Self>) -> Option<gpui::AnyElement> {
        // A tablet's box has a chip for it.
        if n == Num::Uses && self.maps.tablet_facts.is_some() { return None }
        let f = self.num(n)?;
        let (h, text) = if slim { (look::tall(16.), px(12.)) } else { (look::tall(24.), MD) };
        let on = !f.disabled;
        let ink = if on { GOLD_HI } else { c(0x8f897e) };
        let both = matches!(n, Num::ItemLevel | Num::RequiredLevel) && self.num(Num::ItemLevel).is_some() && self.num(Num::RequiredLevel).is_some();
        let word = match n {
            Num::Links => "Links:",
            Num::MapTier if f.max.is_some() => "Tiers",
            Num::MapTier if self.data.is_poe2() => "Waystone Tier",
            Num::MapTier => "Map Tier:",
            Num::AreaLevel => "Area Level:",
            Num::SentinelCharge => "Charge:",
            Num::Sockets => "",
            Num::Uses => "Uses",
            Num::ItemLevel => "iLvl",
            Num::RequiredLevel => "Req",
            Num::Stock => "Stock:",
            Num::WhiteSockets => "White:",
            Num::GemLevel => "Level:",
            Num::Quality => "Quality:",
            Num::Red => "R", Num::Green => "G", Num::Blue => "B",
            // Lines of the tooltip look, never a chip.
            Num::OwnLevel | Num::VaalLevel => return None,
        }.trim_end_matches(':');
        let help = match n {
            Num::Sockets => "Augmentable sockets, for runes and soul cores.\nClick to turn on or off. Scroll or type to change it.",
            Num::Uses => "Uses left: tablets with this many uses or more.",
            Num::ItemLevel => "Item level: items of this level or higher.",
            Num::RequiredLevel => "Level requirement: items that need this level or lower.",
            _ => "Click to turn on or off. Scroll, drag or type to change it.",
        };
        let id = NumberBox::Head(n, false);
        let wide = |v: Option<f64>| look::tall((0.6 + v.map_or(1, |v| v.to_string().len()) as f32) * 7.6) + px(2.);
        let arrow = |key: &'static str, sign: &'static str, by: f64, cx: &mut Context<Self>| {
            div().placed(key).w(px(12.)).text_center().num(MD).bold().text_color(GOLD).opacity(0.).group_hover("num", |s| s.opacity(1.))
                .hover(|s| s.text_color(GOLD_HI)).cursor_pointer().child(sign)
                .on_click(cx.listener(move |this, _, _, cx| this.nudge(n, false, by, cx)))
        };
        let less = arrow("less", "\u{2039}", -1., cx);
        let more = arrow("more", "\u{203a}", 1., cx);
        let value = self.box_of(id, "", ink, window, cx).w(wide(Some(f.value)));
        let tiles = n == Num::Links && self.item.sockets.as_ref().is_some_and(|s| s.colours.r + s.colours.g + s.colours.b > 0);
        let shut = tiles && self.preset().filters.socket_colours.is_none();
        let letter = match n { Num::Red => Some(c(0xe0645c)), Num::Green => Some(c(0x7fc94f)), Num::Blue => Some(c(0x6f9cf0)), _ => None };
        let help: SharedString = if tiles { format!("{help}\nRight-click: {}", if shut { "Socket colour tiles" } else { "Socket colour tiles: show or hide" }).into() } else { help.into() };
        let max = f.max.is_some().then(|| self.box_of(NumberBox::Head(n, true), "\u{2026}", ink, window, cx).w(wide(f.max)));
        let spot = match n { Num::Sockets => "socket-box", Num::Uses => "uses-box", Num::Links => "links-box", Num::ItemLevel | Num::RequiredLevel => "req-level", _ => "" };
        Some(div().placed(("num", n as usize)).relative().children(super::flash::mark(spot)).group("num").flex().flex_none().items_center().gap(px(1.)).h(h).pl(px(if shut { 21. } else { 8. })).pr(px(2.))
            .label(text).text_color(ink).bg(c(0x0f0b07)).border_1().rounded(px(2.)).shadow(vec![shadow(0., 1., 2., 0., c(0), true)])
            .border_color(if on { c(0xc8a25a) } else { c(0x3a2c18) })
            .when(f.suggested && !on, |d| d.border_dashed())
            .on_scroll(cx.listener(move |this, e, _, cx| this.wheel(id, e, cx)))
            .when(tiles, |d| d.relative().on_mouse_down(MouseButton::Right, cx.listener(|this, _, _, cx| { cx.stop_propagation(); this.toggle_colour_tiles(cx) })))
            .when(shut, |d| d.child(div().absolute().left(px(6.)).top_0().bottom_0().flex().items_center().gap(px(1.))
                .children([0xe0645c, 0x7fc94f, 0x6f9cf0].map(|dot| div().size(px(3.)).rounded_full().bg(c(dot))))))
            .child(div().placed("word").when_some(letter, |d, ink| d.text_color(ink)).pr(px(2.)).cursor_pointer().hover(|s| s.text_color(GOLD_HI)).tooltip(tip(help))
                .on_click(cx.listener(move |this, _, _, cx| { this.edit_num(n, |f| f.disabled = !f.disabled); this.changed(cx) }))
                .map(|d| if n == Num::Sockets { d.child(div().when(!on, |d| d.opacity(0.55)).child(self.orb("Artificer's Orb", 18.))) } else { d.child(word) })
                // The labels' font has neither sign.
                .when_some(match n { Num::Uses => Some("\u{2265}"), Num::ItemLevel if both => Some("\u{2265}"), Num::RequiredLevel => Some("\u{2264}"), _ => None },
                    |d, sign| d.flex().gap(px(3.)).child(div().font_family(NUM).child(sign))))
            .when(both, |d| d.child(div().placed("swap").px(px(2.)).cursor_pointer().text_color(FAINT).hover(|s| s.text_color(GOLD_HI))
                .tooltip(tip(if n == Num::RequiredLevel { "Swap to item level" } else { "Swap to level requirement" }))
                .child(icon('\u{f362}', px(9.)))
                .on_click(cx.listener(move |this, _, _, cx| this.swap_level(n, cx)))))
            .child(div().flex_1()).child(less)
            .child(value.num(MD).semibold())
            .children(max.map(|m| div().flex().items_center().num(MD).child("\u{2013}").child(m.semibold())))
            .child(more)
            .into_any_element())
    }

    /// Right-click on Links: a tile for each socket colour, or none again. Tiles
    /// that search for something stay.
    pub(crate) fn toggle_colour_tiles(&mut self, cx: &mut Context<Self>) {
        let Some(colours) = self.item.sockets.as_ref().map(|s| s.colours) else { return };
        let tiles = &mut self.preset_mut().filters.socket_colours;
        match tiles {
            None => *tiles = Some(woke_price::filters::item_filters::socket_colour_filters(&colours, false)),
            Some(t) if t.iter().all(|t| t.disabled) => *tiles = None,
            Some(_) => return,
        }
        self.ceilings = self.start_ceilings();
        self.changed(cx);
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

    pub fn submit(&mut self, cx: &mut Context<Self>) {
        self.search(false, false, cx);
    }
}
