//! The price check drawn as the item's own tooltip: a second way to see and touch the same search. Off unless the
//! player turns it on, and only for items it knows how to draw: the rest keep the usual layout.
use super::numbers::{End2, NumberBox};
use super::tooltip_range::Card;
use super::{Drag, Panel};
use gpui::{AnyElement, Bounds, ElementId, InteractiveElement, ParentElement, Stateful, Context, MouseDownEvent, MouseMoveEvent, Pixels, Point, Window, div, prelude::*, px};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use woke_core::parser::meta::ItemCategory;
use woke_price::actions::{Action, rarity::Step};
use woke_price::look::reach::{Goes, Reach, pushed};
use woke_price::look::slider::End;
use woke_price::look::tooltip::Tip;
use woke_price::*;
use woke_ui::places::Placed as _;

/// Placed, and found by the same name in this module's tests.
pub(crate) trait Marked: InteractiveElement + ParentElement {
    fn marked(self, id: impl Into<ElementId>) -> Stateful<Self> { let id = id.into(); let name = id.to_string(); self.placed(id).debug_selector(move || name) }
}
impl<E: InteractiveElement + ParentElement> Marked for E {}

/// What a line of it stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum LineId { Row(RowId), /** One of the item's own numbers: item level, required level. */ Head(super::numbers::Num), /** A mod added by hand, by its place. */ Added(usize), Group(u32), /** A Mageblood's legacy. */ Legacy(u32), /** How many duplicates it has. */ Duplicates }
impl LineId {
    pub fn number(self, end: End2) -> NumberBox {
        use super::numbers::AddBox;
        let min = end == End2::Min;
        match self {
            LineId::Row(id) => NumberBox::Row(id, end),
            // The level needed is asked as at most.
            LineId::Head(n) => NumberBox::Head(n, !min && n != super::numbers::Num::RequiredLevel),
            LineId::Added(i) => NumberBox::Add(if min { AddBox::Min(i) } else { AddBox::Max(i) }),
            LineId::Group(g) => NumberBox::Add(if min { AddBox::GroupMin(g) } else { AddBox::GroupMax(g) }),
            // Without a number: no mod stands there.
            LineId::Legacy(_) | LineId::Duplicates => NumberBox::Add(if min { AddBox::Min(usize::MAX) } else { AddBox::Max(usize::MAX) }),
        }
    }
}
/// What is open over it, one at a time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Pop { Number(LineId), Rarity, /** How many mods are ticked. */ Ticks, /** "Add a mod". */ Add, /** The saved searches the bar has no room for. */ Farms, /** The types a group can have. */ Kind(u32), /** The types of tablet. */ Tablets, /** The bases a unique comes on. */ Bases, /** "Stop showing", over what stands on this line. */ Stop(super::runes_in::Shown, &'static str) }

/// Where the mouse went down for a drag along a line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Grab { /** The line: its number moves by as much as the mouse does. */ Line, /** A number, which moves by as much as the mouse does. */ Number(End2), /** The slider of the open box. */ Slider }

/// A min and a max.
pub(crate) type Ends = [Option<f64>; 2];

/// The part of a panel this look has for itself.
#[derive(Default)]
pub(crate) struct Tooltip {
    /// Tests and pictures: the look on or off, and Alt held.
    pub style: Option<bool>,
    pub alt: Option<bool>,
    /// Pictures: the line under the mouse.
    pub hover: Option<RowId>,
    pub tip: Option<Rc<Tip>>,
    pub pop: Option<Pop>,
    /// Where the open box was drawn, and each thing that opens one.
    pub pop_at: Rc<Cell<Bounds<Pixels>>>,
    pub spots: Rc<RefCell<HashMap<Pop, Bounds<Pixels>>>>,
    /// Where each number stands now.
    pub cells: Rc<RefCell<Vec<(LineId, Bounds<Pixels>)>>>,
    /// Where the item was drawn.
    pub item_at: Rc<Cell<Bounds<Pixels>>>,
    /// "Add a mod" as it was last open, and what it knows of the item.
    pub finder: Option<super::tooltip_add::Finder>,
    pub mods: Option<super::tooltip_add::Known>,
    /// A map's own mods, by the rows they are drawn on, and its saved searches with no room on the bar.
    pub map_rows: super::tooltip_map::MapRows,
    pub farms: Vec<woke_price::maps::board::Farm>,
    /// The mods stand as they were rolled, before a catalyst: each number that went down for it, as it was and as it is.
    pub raw: Option<HashMap<RowId, [Ends; 2]>>,
    /// The texts of the skills are read, or on their way.
    pub skills_asked: bool,
    /// What each mod of a tablet was before all were switched off.
    pub tablet_was: Vec<(usize, woke_price::maps::tablet::Want)>,
    /// The gem in hand: what it is searched as, and what a Vaal Orb can do to it.
    pub gem: Option<Rc<woke_price::vaal_gem::VaalGem>>,
    /// The line the mouse is on.
    pub at: Option<LineId>,
    /// A number was dragged since the button went down. By the time a bar hears its click, the drag is let go of.
    pub slid: bool,
    /// Where each line's bar was drawn.
    pub bars: Rc<RefCell<HashMap<LineId, Bounds<Pixels>>>>,
    /// The runes added to it.
    pub runes: super::runes_in::Added,
    /// What moved last.
    pub motion: Rc<super::motion::Motion>,
    /// Lines taken off with their x.
    pub gone: Vec<RowId>,
    /// The runes' lines that were searched since they were last folded: those stay in sight.
    pub runes_out: std::collections::HashSet<RowId>,
    /// The word under the mouse: one that only Alt or its own filter shows stays while it's clicked.
    pub held: Option<&'static str>,
    /// The line whose bar is every tier now.
    pub tier_line: Option<LineId>,
    /// The tiers that boxes stand on while each can be pressed: a press on the box is for the one under it.
    pub under_box: Vec<(LineId, End2, (f64, f64))>,
    /// The tier last pressed on a line: what its empty box says.
    pub tier_asked: HashMap<LineId, (f64, f64)>,
    /// The box the wheel turns, and where the mouse was as it began: it slides away under it.
    pub wheel_on: Option<(LineId, End2, Point<Pixels>)>,
    pub box_wide: f32,
    /// What Alt adds stands beside the item.
    pub wide_out: bool,
    /// Its prefixes and suffixes stand apart.
    pub sided: bool,
    pub half: Option<End>,
    pub card: Option<Card>,
    /// The rarity last searched for: what its word says while any will do.
    pub rarity_was: Option<Step>,
}

/// About a click's worth of movement: under it the mouse didn't drag.
const DRAG_FROM: f32 = 4.;

impl Panel {
    /// The new look is on, and the item is one it draws.
    pub(crate) fn as_tooltip(&self) -> bool { self.tooltip.style.unwrap_or_else(|| self.kit.player().tooltip_look) && self.fits_tooltip() }
    /// Picked in the window: this check changes at once, the next ones follow the settings.
    pub(crate) fn wear_tooltip(&mut self, on: bool, cx: &mut Context<Self>) {
        if self.kit.player().tooltip_look == on && self.tooltip.style.is_none() { return }
        // Nothing stays changed that only that look can show.
        if !on { self.put_runes(0); self.with_catalyst(cx); self.put_back(cx); self.leave_gem(); self.tooltip.pop = None }
        let mut player = self.kit.player();
        player.tooltip_look = on;
        self.kit.set_player(player);
        self.tooltip.style = None;
        self.changes = Default::default();
        self.pick_gem();
        cx.emit(super::PanelEvent::Tooltip(on));
        self.changed(cx);
    }
    /// "Animations" in the look menu.
    pub(crate) fn move_tooltip(&mut self, on: bool, cx: &mut Context<Self>) {
        let mut player = self.kit.player();
        if std::mem::replace(&mut player.tooltip_moves, on) == on { return }
        self.kit.set_player(player);
        cx.emit(super::PanelEvent::TooltipMoves(on));
        cx.notify();
    }
    /// A line's number is on the move: what the mouse passes on the way has no part in it.
    pub(crate) fn moves_number(&self) -> bool { matches!(self.drag, Some(Drag::Along { moved: true, .. })) }
    fn fits_tooltip(&self) -> bool {
        use ItemCategory::*;
        let it = &self.item;
        let gear = it.category.as_ref().is_some_and(|c| c.is_weapon() || matches!(c, Helmet | BodyArmour | Gloves | Boots | Shield | Focus | Buckler | Quiver | Amulet | Belt | Ring | Jewel | AbyssJewel | ClusterJewel | Trap | Sceptre | Flask | Tincture | Charm | SanctumRelic | HeistTool | HeistBrooch | HeistGear | HeistCloak | Idol | Trinket));
        // A map's own box has to know it: without it, or for its name alone, it keeps the usual layout.
        let map = it.category == Some(Map) && self.maps.board.as_ref().is_some_and(|b| !b.by_name && !b.bulk);
        // One from a list or a search box, known by its name.
        let named = it.raw_text == woke_price::filters::presets::VIRTUAL;
        let gem = it.category == Some(Gem) && it.info.gem.is_some() && self.presets.active != "filters.preset_bulk" && !self.by_exchange();
        (gear || map || gem || self.maps.tablet_facts.is_some()) && !it.mods_lost && (named || it.raw_text.contains("--------"))
    }
    /// Its mods say their tier in the lines: with Alt that stands beside the item, where there is room.
    pub(crate) fn says_tiers(&self, alt: bool) -> bool { alt || self.kit.player().tiers_always }
    /// How high a line is, for each line of its words.
    pub(crate) fn line_high(&self) -> f32 { if self.kit.player().tight { super::tooltip_line::TIGHT } else { super::tooltip_line::LINE } }
    pub(crate) fn alt_held(&self, w: &Window) -> bool { self.tooltip.alt.unwrap_or_else(|| w.modifiers().alt) }

    /// The item's lines, made once after each change.
    pub(crate) fn tip(&mut self) -> Rc<Tip> {
        if let Some(t) = &self.tooltip.tip { return t.clone() }
        let opened = self.act(|p| p.open_totals());
        let tip = Rc::new(look::tooltip::tooltip(&self.data, self.item_shown(), self.stats(), &opened, self.hidden_too, self.tooltip.raw.is_some()));
        self.tooltip.tip = Some(tip.clone());
        tip
    }
    /// The rows a sweep can cover, as they stand.
    pub(crate) fn tip_rows(&self) -> Vec<RowId> {
        self.tooltip.tip.iter().flat_map(|t| t.lines()).filter_map(|l| self.stats().get(l.row?)).filter(|s| matches!(s, FilterOrGroup::Row(_))).map(|s| s.head().id).filter(|id| !self.tooltip.gone.contains(id) && !self.folded_away(*id)).collect()
    }

    // ---- the boxes over it ----

    pub(crate) fn open_pop(&mut self, pop: Pop, w: &mut Window, cx: &mut Context<Self>) {
        self.shut_menu();
        self.tooltip.pop = Some(pop);
        w.focus(&self.menu_focus, cx);
        cx.notify();
    }
    /// A menu is open over the box: a mod's rating, an item's own.
    pub(crate) fn has_menu(&self) -> bool { self.maps.menu.is_some() || self.item_menu.is_some() }
    /// Shuts it and nothing else. False: none was open.
    pub(crate) fn shut_pop(&mut self, w: &mut Window, cx: &mut Context<Self>) -> bool {
        let open = self.tooltip.pop.take().is_some();
        if open { w.blur(cx); cx.notify() }
        open
    }
    /// Any press in the window while a box is open. It only shuts the box, unless it is in it or on another number.
    pub(crate) fn press_beside(&mut self, e: &MouseDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        let Some(open) = self.tooltip.pop else { return };
        // A menu opened from it can reach past it.
        if self.tooltip.pop_at.get().contains(&e.position) || self.has_menu() { return }
        let on = self.tooltip.cells.borrow().iter().find(|(_, b)| b.contains(&e.position)).map(|s| Pop::Number(s.0));
        self.shut_pop(w, cx);
        if e.button != gpui::MouseButton::Left || on.is_none_or(|p| p == open) { cx.stop_propagation() }
    }

    // ---- what a line does ----

    pub(crate) fn reach_of(&mut self, id: LineId) -> Option<Reach> {
        match id {
            LineId::Row(id) => { let raw = self.tooltip.raw.is_some(); self.act(|p| p.row(id).cloned().and_then(|f| p.reach_as(&f, raw))) }
            LineId::Added(at) => if self.tablet_tip().is_some() { self.tablet_reach(at) } else { self.added_reach(at) },
            LineId::Group(g) => self.group_reach(g),
            LineId::Legacy(_) | LineId::Duplicates => None,
            LineId::Head(n) => {
                let v = self.num(n)?.value;
                // What one corruption does, or two.
                if n == super::numbers::Num::VaalLevel { return Some(Reach::count(-2., 2., v)) }
                let most = self.ceiling(n);
                let mut r = Reach::count(if n == super::numbers::Num::Quality { 0. } else { 1. }, if most.is_finite() { most } else { v * 1.25 + 2. }, v);
                // The level needed is asked as at most.
                if n == super::numbers::Num::RequiredLevel { r.goes = Goes::Down }
                Some(r)
            }
        }
    }
    /// A click on a line: picked or not. An excluded one is only no longer excluded.
    pub(crate) fn tip_click(&mut self, id: RowId, only: bool, cx: &mut Context<Self>) {
        if self.dragged() { return }
        use woke_price::maps::State;
        if !only && (self.turn_map_row(id, |now| if now == State::Any { State::Has } else { State::Any }, cx) || self.turn_map_number(id, cx)) { return }
        let (not, off) = self.row(id).map_or((false, false), |f| (f.not, f.disabled));
        let group = self.stats().iter().position(|s| matches!(s, FilterOrGroup::Group(g) if g.meta.id == id));
        // One of a group that asks for nothing yet: the group with it, and this one of it.
        if !only && let Some(g) = self.preset_mut().stats.iter_mut().find_map(|s| match s { FilterOrGroup::Group(g) if g.meta.disabled && g.stats.iter().any(|f| f.id == id) => Some(g), _ => None }) {
            g.meta.disabled = false;
            g.stats.iter_mut().for_each(|f| f.disabled = f.id != id);
            return self.changed(cx);
        }
        self.edit(cx, |p| if only { p.search_only(id) } else if let Some(at) = group { p.click_group(at) } else if not {
            p.run_from_menu(id, Action::Exclude);
            // Left out but switched off, it looks like any other: a click asks for it.
            if let Some(f) = p.row_mut(id) { f.disabled = !off }
        } else if p.row(id).is_some_and(look::tiles::is_header_row) { p.click_tile(id, Default::default()) } else { p.tick(id) });
    }
    /// A middle click: left out, or no longer.
    pub(crate) fn tip_exclude(&mut self, id: RowId, cx: &mut Context<Self>) {
        use woke_price::maps::State;
        if self.turn_map_row(id, |now| if now == State::Not { State::Any } else { State::Not }, cx) { return }
        self.edit(cx, |p| match p.row_mut(id) { Some(f) if f.not && f.disabled => f.disabled = false, _ => p.run_from_menu(id, Action::Exclude) })
    }
    /// The x: the line goes, and with it what it searched.
    pub(crate) fn tip_remove(&mut self, id: RowId, cx: &mut Context<Self>) {
        if !self.turn_map_row(id, |_| woke_price::maps::State::Any, cx) { self.edit(cx, |p| {
            p.drop_not_fractured(id);
            if p.row(id).is_some_and(|f| f.not) { p.run_from_menu(id, Action::Exclude) }
            if let Some(f) = p.row_mut(id) { f.disabled = true }
        }) }
        self.tooltip.gone.push(id);
        cx.notify();
    }
    /// The Q20 chip: what is asked for goes between the roll with the catalyst and the one without.
    pub(crate) fn turn_catalyst(&mut self, cx: &mut Context<Self>) {
        let was = self.tooltip.raw.take();
        let mut kept = HashMap::new();
        for f in self.preset_mut().stats.iter_mut().filter_map(|s| match s { FilterOrGroup::Row(f) => Some(f), _ => None }) {
            let Some(by) = woke_price::actions::scope::raised_by(f).filter(|_| f.sources.len() == 1) else { continue };
            let (id, k) = (f.id, 1. + by / 100.);
            let Some(r) = &mut f.roll else { continue };
            let whole = |v: f64, up: bool| if r.dp { (v * 100.).round() / 100. } else if up { (v + 1e-9).floor() } else { (v - 1e-9).ceil() };
            let now = [r.min, r.max];
            // A number nobody touched goes back to just what it was.
            let to = match &was {
                None => now.map(|v| v.map(|v| whole(v / k, false))),
                Some(was) => match was.get(&id) { Some([before, after]) if *after == now => *before, Some(_) => now.map(|v| v.map(|v| whole(v * k, true))), None => now },
            };
            (r.min, r.max) = (to[0], to[1]);
            if was.is_none() { kept.insert(id, [now, to]); }
        }
        if was.is_none() { self.tooltip.raw = Some(kept) }
        self.changed(cx);
    }
    /// Rolls set for all lines count the catalyst: the numbers are those with it again.
    pub(crate) fn with_catalyst(&mut self, cx: &mut Context<Self>) { if self.tooltip.raw.is_some() { self.turn_catalyst(cx) } }
    /// Does this with the numbers as they are with the catalyst: new rows have them so.
    pub(crate) fn at_full(&mut self, cx: &mut Context<Self>, act: impl FnOnce(&mut Self, &mut Context<Self>)) {
        let raw = self.tooltip.raw.is_some();
        self.with_catalyst(cx);
        act(self, cx);
        if raw { self.turn_catalyst(cx) }
    }
    /// Quality over 20% is asked for from the start: it costs, and few have it.
    pub(crate) fn pick_quality(&mut self) {
        let jewellery = self.item.category.as_ref().is_some_and(|c| c.is_jewellery());
        if !self.as_tooltip() || jewellery { return }
        for p in &mut self.presets.presets { if let Some(q) = p.filters.quality.as_mut().filter(|q| q.disabled && !q.suggested && q.value > 20.) { q.disabled = false } }
    }
    pub(crate) fn put_back(&mut self, cx: &mut Context<Self>) { self.tooltip.gone.clear(); cx.notify() }

    // ---- drags ----

    /// The mouse went from one line to another, or moved a number: letting go is no click.
    pub(crate) fn dragged(&self) -> bool { self.sweeping() || matches!(self.drag, Some(Drag::Along { moved: true, .. })) }
    pub(crate) fn grab_line(&mut self, id: LineId, grab: Grab, end: End, e: &MouseDownEvent, track: Option<Bounds<Pixels>>, cx: &mut Context<Self>) {
        let right = e.button == gpui::MouseButton::Right;
        let reach = self.reach_of(id);
        let first = self.number(id.number(end.into()));
        let Some(reach) = reach else {
            if let (Grab::Line, LineId::Row(row)) = (grab, id) && !right { self.drag = Some(Drag::Paint { first: row, last: row, on: false }) }
            if matches!(grab, Grab::Number(_)) { self.drag = Some(Drag::Along { id, end, grab, right, from: e.position, track: Bounds::default(), beside: px(0.), reach: None, first, moved: false }) }
            return
        };
        let track = track.unwrap_or_else(|| self.track(id));
        // Taken beside its middle a handle keeps that far from the pointer: it doesn't jump.
        let beside = if grab == Grab::Slider { on_handle(&reach, end, first, e.position, track) } else { None };
        let from = e.position + gpui::point(beside.unwrap_or_default(), px(0.));
        self.drag = Some(Drag::Along { id, end, grab, right, from, beside: beside.unwrap_or_default(), track, reach: Some(Rc::new(reach)), first, moved: false });
        if grab == Grab::Slider && beside.is_none() { self.drag_along(e.position, cx) }
        cx.notify();
    }
    /// Which end a drag along a line moves: the min from the item's left half, the max from its right one or by the right button.
    /// A line with one number has just that.
    pub(crate) fn end_here(&mut self, id: LineId, exact: bool, e: &MouseDownEvent) -> End {
        let end = if e.button == gpui::MouseButton::Right { End::Max } else { End::Min };
        if exact || id == LineId::Head(super::numbers::Num::RequiredLevel) { return self.reach_of(id).map_or(end, |r| r.end_of(end)) }
        if self.on_right(e.position) { End::Max } else { end }
    }
    pub(crate) fn on_right(&self, at: Point<Pixels>) -> bool { let b = self.tooltip.item_at.get(); b.size.width > px(0.) && at.x > b.center().x }
    /// A line's own bar. One without, such as the sockets with their rings: across the item but for its ends.
    fn track(&self, id: LineId) -> Bounds<Pixels> {
        if let Some(b) = self.tooltip.bars.borrow().get(&id) { return *b }
        let b = self.tooltip.item_at.get();
        Bounds::new(gpui::point(b.origin.x + px(BAR_SIDE), b.origin.y), gpui::size(b.size.width - px(2. * BAR_SIDE), px(3.)))
    }
    /// The held mouse is at this place.
    pub(crate) fn drag_along(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        let line_high = self.line_high();
        let Some(Drag::Along { id, end, grab, right, from, beside, track, reach, first, moved }) = &mut self.drag else { return };
        let at = at + gpui::point(*beside, px(0.));
        let (dx, dy) = (f32::from(at.x - from.x), f32::from(at.y - from.y));
        if !*moved && *grab != Grab::Slider {
            // Straight down or up, off the line: that marks them, as in the usual layout. A little askew it's still its number.
            if *grab == Grab::Line && !*right && dy.abs() >= line_high && dx.abs() < DRAG_FROM && let LineId::Row(row) = *id {
                self.drag = Some(Drag::Paint { first: row, last: row, on: false });
                return cx.notify()
            }
            // On a bar too: a click that shakes a little is still a click.
            if dx.abs() < DRAG_FROM { return }
        }
        let Some(reach) = reach.clone() else { return };
        *moved = true;
        self.tooltip.slid = true;
        let (id, end, grab, wide) = (*id, *end, *grab, f32::from(track.size.width).max(1.));
        let first = *first;
        let v = if grab == Grab::Slider { reach.value(f64::from(f32::from(at.x - track.left()) / wide), end) } else {
            self.tooltip.pop = None;
            let other = self.number(id.number(if end == End::Min { End2::Max } else { End2::Min }));
            let roll = self.roll_of(id, &reach);
            // Pulled in and out again in one go it keeps a number too: only a right click empties a box.
            let kept = || self.number(id.number(end.into())).map(|_| roll.number(if end == End::Min { 0. } else { 1. }, f64::from(wide), end));
            roll.moved_with(first, other, f64::from(dx), f64::from(wide), end).or_else(kept)
        };
        if self.number(id.number(end.into())) != v { self.push_number(id, end, v, cx) }
        cx.notify();
    }
    /// Sets one end of a line, and takes the other along when it is in the way.
    pub(crate) fn push_number(&mut self, id: LineId, end: End, v: Option<f64>, cx: &mut Context<Self>) {
        let (at, other) = (id.number(end.into()), id.number(if end == End::Min { End2::Max } else { End2::Min }));
        let was = self.number(other);
        let (min, max) = if end == End::Min { pushed(None, was, end, v) } else { pushed(was, None, end, v) };
        let to = if end == End::Min { max } else { min };
        self.set_number(at, v, cx);
        if other != at && to != was { self.set_number(other, to, cx) }
    }
    /// A number was typed: the other end goes along if it is in the way. Not with every key, as "1" is on the way to "120".
    pub(crate) fn settle(&mut self, id: NumberBox, cx: &mut Context<Self>) {
        use super::numbers::{AddBox, Num};
        if !self.as_tooltip() { return }
        let (line, end) = match id {
            NumberBox::Row(id, end) => (LineId::Row(id), end),
            NumberBox::Head(n, max) if n != Num::RequiredLevel => (LineId::Head(n), if max { End2::Max } else { End2::Min }),
            NumberBox::Add(AddBox::Min(at)) => (LineId::Added(at), End2::Min),
            NumberBox::Add(AddBox::Max(at)) => (LineId::Added(at), End2::Max),
            NumberBox::Add(AddBox::GroupMin(g)) => (LineId::Group(g), End2::Min),
            NumberBox::Add(AddBox::GroupMax(g)) => (LineId::Group(g), End2::Max),
            _ => return,
        };
        let (min, max) = (self.number(line.number(End2::Min)), self.number(line.number(End2::Max)));
        if let (Some(min), Some(max)) = (min, max) && min > max { let v = if end == End2::Min { min } else { max }; self.set_number(line.number(if end == End2::Min { End2::Max } else { End2::Min }), Some(v), cx) }
    }
    /// The button is up. A press on a number that didn't move opens its box.
    pub(crate) fn drop_along(&mut self, id: LineId, grab: Grab, moved: bool, w: &mut Window, cx: &mut Context<Self>) {
        if let (Grab::Number(end), false) = (grab, moved) {
            if let Some((.., (from, to))) = self.tooltip.under_box.iter().find(|b| (b.0, b.1) == (id, end)).copied() { return self.ask_tier(id, from, to, cx) }
            if let LineId::Row(row) = id && self.row(row).is_some_and(|f| f.disabled) { self.tip_click(row, false, cx) }
            // An empty one asks for the number it says, ready to type over.
            if !self.cement_at(id, end, cx) { self.open_pop(Pop::Number(id), w, cx) }
            if let Some((field, _)) = self.boxes.get(&id.number(end)) {
                let field = field.clone();
                w.focus(&gpui::Focusable::focus_handle(&field, cx), cx);
                field.update(cx, |f, cx| f.select_all_text(cx));
            }
        }
        cx.notify();
    }
    pub(crate) fn drag_moves(&mut self, e: &MouseMoveEvent, cx: &mut Context<Self>) -> bool {
        let along = matches!(self.drag, Some(Drag::Along { .. }));
        if along { self.drag_along(e.position, cx) }
        along
    }

    /// The window's part for the item: its tooltip and the bar under it.
    pub(crate) fn tooltip_view(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let item = self.tooltip_item(window, cx);
        let (bar, extras) = (self.tooltip_bar(window, cx), self.tooltip_extras(window, cx));
        let finder = self.finder_layer(window, cx);
        let alt = self.alt_held(window);
        let card = self.card_layer(alt, cx);
        div().mx(px(-16.)).mt(px(-5.)).flex().flex_col().child(self.wheel_stays(cx)).child(item).child(bar).children(finder).children(extras).children(card).into_any_element()
    }
}
/// How far from the pointer the middle of that end's handle is, if the pointer is on it.
pub(crate) fn on_handle(r: &Reach, end: End, v: Option<f64>, at: Point<Pixels>, track: Bounds<Pixels>) -> Option<Pixels> {
    let k = v.map_or(if end == End::Min { 0. } else { 1. }, |v| r.at(v)) as f32;
    let off = track.left() + track.size.width * k - at.x;
    (f32::from(off).abs() <= HANDLE).then_some(off)
}
/// So far from a handle's middle it can be taken.
const HANDLE: f32 = 9.;
/// How far a line's bar is from its left end, at least.
pub(crate) const BAR_SIDE: f32 = 62.;
