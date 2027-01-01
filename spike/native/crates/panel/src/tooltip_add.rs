//! "Add a mod" of the tooltip look: the list under the item, with what a mod can be about down its left. What it finds
//! and adds is the usual search's (`woke_price::add`, `add_list`).
use super::Panel;
use super::add::{colour, next_side, side_chips, span};
use super::numbers::{AddBox, NumberBox};
use super::row::word_colour;
use super::tooltip::{LineId, Marked as _, Pop};
use super::tooltip_box::button;
use super::tooltip_item::inked;
use super::tooltip_line::{Tag, TipRow, chip_width, num_width, tag_chip};
use gpui::{AnyElement, Bounds, Context, Entity, Focusable, HighlightStyle, KeyDownEvent, Pixels, Rgba, ScrollHandle, SharedString, StyledText, Subscription, Window, anchored, canvas, deferred, div, point, prelude::*, px};
use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use woke_core::ParsedItem;
use woke_price::add::{self, GROUP_TYPES, KINDS};
use woke_price::add_list::{self, Ask, Cat, List, Look, Row, live_side, vaal_kind};
use woke_price::look::text::{self, Part as Piece};
use woke_price::*;
use woke_ui::beside::Beside as _;
use woke_ui::parts::scrollbar::scrollbar;
use woke_ui::text_input::{Field, FieldEvent, show_number, well};
use woke_ui::theme::*;
use woke_ui::widgets::{picture, tip};

pub(crate) const PREFIX: Rgba = c(0xb98cc6);
pub(crate) const SUFFIX: Rgba = c(0x7fa5d8);
pub(crate) const TALL: f32 = 430.;
pub(crate) const LEAST: f32 = 230.;

/// The list while it is open.
pub(crate) struct Finder {
    pub field: Entity<Field>,
    _events: Subscription,
    pub ask: Ask,
    /// The heading of a tablet's mods that is picked. None: all.
    pub part: Option<String>,
    pub group: u32,
    /// Still on what it opened with: what the item can have may only be known a moment later.
    fresh: bool,
    look: Look,
    /// None until you point or press an arrow, so a stray Enter adds nothing.
    pub sel: Option<usize>,
    pub rows: ScrollHandle,
    /// Where it was drawn, and how far the item has grown since it opened.
    top: Rc<Cell<Option<Pixels>>>,
    pub grown: Rc<Cell<f32>>,
}
/// What can be added to this item: kept, for how far an added mod's number goes.
pub(crate) type Known = (Arc<ParsedItem>, Arc<List>);

impl Panel {
    fn is_map(&self) -> bool { self.item.category == Some(woke_core::parser::meta::ItemCategory::Map) }
    /// Opens it on the suggestions, or for a group on the item's own lines.
    pub(crate) fn open_adding(&mut self, group: u32, w: &mut Window, cx: &mut Context<Self>) {
        let first = add::groups_of(&self.preset().filters)[0].id;
        let hint = if self.data.is_poe2() && !self.is_map() && self.tablet_tip().is_none() { "Find a mod, rune or soul core" } else { "Find a Mod" };
        let field = cx.new(|cx| Field::new(hint, w, cx));
        let events = cx.subscribe_in(&field, w, |this: &mut Panel, _, e: &FieldEvent, w, cx| match e {
            FieldEvent::Changed => this.typed_mod(cx),
            FieldEvent::Submit => this.enter_mod(w, cx),
            _ => cx.notify(),
        });
        let ask = Ask { words: String::new(), kind: None, cat: if group == first { self.start_cat() } else { Cat::Own }, side: None };
        self.tooltip.finder = Some(Finder { field: field.clone(), _events: events, ask, part: None, group, fresh: true, look: Look::default(), sel: None, rows: ScrollHandle::new(), top: Rc::default(), grown: Rc::default() });
        self.open_pop(Pop::Add, w, cx);
        w.focus(&field.focus_handle(cx), cx);
        if self.tablet_tip().is_none() { self.know_mods(cx) }
        self.look_for_mods(cx);
    }
    /// Reads what the item can have, off the window's thread. The build may have changed since the last time.
    fn know_mods(&mut self, cx: &mut Context<Self>) {
        let (kit, item, map) = (self.kit.clone(), self.item.clone(), self.is_map());
        if !map && kit.tiers.get().is_none() { self.when_tiers_are_read(Self::know_mods, cx) }
        let read = cx.background_spawn({ let item = item.clone(); async move { kit.mod_list(&item, map) } });
        cx.spawn(async move |this, cx| {
            let list = Arc::new(read.await);
            let _ = this.update(cx, |this, cx| {
                if !Arc::ptr_eq(&this.item, &item) { return }
                let start = list.start();
                this.tooltip.mods = Some((item, list));
                if let Some(f) = this.tooltip.finder.as_mut().filter(|f| f.fresh && f.ask.cat == Cat::First) { f.ask.cat = start }
                this.look_for_mods(cx);
            });
        }).detach();
    }
    fn known_mods(&self) -> Option<Arc<List>> { self.tooltip.mods.as_ref().filter(|m| Arc::ptr_eq(&m.0, &self.item)).map(|m| m.1.clone()) }
    fn start_cat(&self) -> Cat { self.known_mods().map_or(Cat::First, |l| l.start()) }
    fn typed_mod(&mut self, cx: &mut Context<Self>) {
        let Some(f) = &mut self.tooltip.finder else { return };
        f.ask.words = f.field.read(cx).text().to_string();
        f.fresh = false;
        if f.ask.cat != Cat::Own || !f.ask.words.trim().is_empty() { f.ask.cat = Cat::First }
        self.look_for_mods(cx);
    }
    /// Makes the list again, from its start.
    pub(crate) fn look_for_mods(&mut self, cx: &mut Context<Self>) {
        let (list, map) = (self.known_mods(), self.is_map());
        let (have, picked) = self.stats_had();
        let kit = self.kit.clone();
        let Some(f) = &mut self.tooltip.finder else { return };
        fn all(v: &[String]) -> Vec<&str> { v.iter().map(String::as_str).collect() }
        if let Some(list) = list { f.look = list.look(kit.add_index(map), &f.ask, &all(&have), &all(&picked)) }
        f.sel = (!f.ask.words.trim().is_empty()).then_some(0);
        f.rows.set_offset(point(px(0.), px(0.)));
        f.grown.set(0.);
        cx.notify();
    }
    /// The item's own stats, and those of them that are picked.
    fn stats_had(&self) -> (Vec<String>, Vec<String>) {
        let rows = || self.stats().iter().flat_map(FilterOrGroup::rows);
        (rows().map(|r| r.stat_ref.clone()).collect(), rows().filter(|r| !r.disabled).map(|r| r.stat_ref.clone()).collect())
    }

    // ---- what is on the item of it ----

    fn stat_of(&self, r: &Row) -> &str { &self.kit.add_index(self.is_map()).entry(&r.hit).stat_ref }
    /// The added mod that is this row, in the group the list is for.
    fn added_of(&self, r: &Row, group: u32) -> Option<usize> {
        let (f, stat) = (&self.preset().filters, self.stat_of(r));
        let groups = add::groups_of(f);
        let first = groups[0].id;
        f.added_mods.iter().position(|m| m.stat_ref == stat && m.kind == r.hit.kind && { let g = if self.stands_out(m, &groups) { first } else { add::home(m, &groups) }; g == group })
    }
    /// The item's own mod that is this row. Only the search itself takes one; a group has its own copy.
    fn own_of(&self, r: &Row, group: u32) -> Option<RowId> {
        if r.hit.kind != AddedModKind::Explicit || r.hit.rune.is_some() || group != add::groups_of(&self.preset().filters)[0].id { return None }
        let stat = self.stat_of(r);
        self.stats().iter().map(|s| s.head()).find(|f| f.stat_ref == stat && f.trade_id.iter().any(|t| t.starts_with("explicit.") || t.starts_with("fractured.") || t.starts_with("crafted."))).map(|f| f.id)
    }
    /// Picked, left out, or neither.
    fn state_of(&self, r: &Row, group: u32) -> Option<bool> {
        if let Some(at) = self.added_of(r, group) {
            let f = &self.preset().filters;
            return Some(!self.stands_out(&f.added_mods[at], &add::groups_of(f))).filter(|_| !f.added_mods[at].disabled)
        }
        self.row(self.own_of(r, group)?).filter(|f| !f.disabled).map(|f| !f.not)
    }
    /// A mod that was left out one by one is drawn as a line of the item, not as a group.
    pub(crate) fn stands_out(&self, m: &AddedMod, groups: &[AddedGroup]) -> bool {
        let home = add::home(m, groups);
        groups.iter().any(|g| g.id == home && g.kind == AddedGroupType::Not) && (self.is_map() || m.before_not.as_ref().is_some_and(|b| b.group == groups[0].id || b.group == 0))
    }

    /// A click on a row: the mod is searched, or no longer. `not`: left out.
    fn press_mod(&mut self, r: &Arc<Row>, not: bool, cx: &mut Context<Self>) -> Option<usize> {
        let group = self.tooltip.finder.as_ref()?.group;
        let now = self.state_of(r, group);
        if let Some(id) = self.own_of(r, group) {
            self.tooltip.gone.retain(|g| *g != id);
            use woke_price::maps::State;
            if not { self.tip_exclude(id, cx) } else if !self.turn_map_row(id, |now| if now == State::Has { State::Any } else { State::Has }, cx) { self.tip_click(id, false, cx) }
            return None
        }
        if let Some(at) = self.added_of(r, group) {
            if now == Some(!not) { self.remove_added(at, cx); return None }
            if group == add::groups_of(&self.preset().filters)[0].id && self.turn_map_added(at, |_| if not { woke_price::maps::State::Not } else { woke_price::maps::State::Has }, cx) { return Some(at) }
            if self.stands_out(&self.preset().filters.added_mods[at].clone(), &add::groups_of(&self.preset().filters)) != not { add::toggle_not(&mut self.preset_mut().filters, at) }
            if let Some(m) = self.preset_mut().filters.added_mods.get_mut(at) { m.disabled = false }
            self.changed(cx);
            return Some(at)
        }
        let before = self.counted_group(group);
        let (kit, data, item, map) = (self.kit.clone(), self.data.clone(), self.item.clone(), self.is_map());
        let gear = self.known_mods()?;
        let at = kit.add_index(map).add(&data, &item, gear.gear(), &r.hit, &mut self.preset_mut().filters, group);
        if not && !(group == add::groups_of(&self.preset().filters)[0].id && self.turn_map_added(at, |_| woke_price::maps::State::Not, cx)) { add::toggle_not(&mut self.preset_mut().filters, at) }
        // Only a corrupted item can have one.
        let vaal = (r.vaal && r.hit.kind == vaal_kind(data.is_poe2())) || add_list::is_named(&self.preset().filters.added_mods[at].trade_id);
        if vaal && let Some(k) = self.preset_mut().filters.corrupted.as_mut().filter(|k| k.search == CorruptedSearch::NotCorrupted) {
            k.search = CorruptedSearch::Any;
            self.set_sanctified(false);
        }
        self.keep_count(group, before);
        self.changed(cx);
        Some(at)
    }
    /// One of the item's own lines goes into the group with its number, and is no longer asked for by itself.
    fn press_own(&mut self, id: RowId, cx: &mut Context<Self>) {
        let Some(group) = self.tooltip.finder.as_ref().map(|f| f.group) else { return };
        let Some(made) = self.row(id).and_then(|f| add_list::own_mod(f, group)) else { return };
        if let Some(at) = self.own_in(&made, group) { return self.remove_added(at, cx) }
        let before = self.counted_group(group);
        self.preset_mut().filters.added_mods.push(made);
        add::numbers_follow(&mut self.preset_mut().filters, group);
        self.keep_count(group, before);
        self.edit(cx, |p| if let Some(f) = p.row_mut(id) { f.disabled = true });
    }
    fn own_in(&self, made: &AddedMod, group: u32) -> Option<usize> {
        let f = &self.preset().filters;
        let groups = add::groups_of(f);
        f.added_mods.iter().position(|m| m.stat_ref == made.stat_ref && m.kind == made.kind && add::home(m, &groups) == group)
    }
    fn counted_group(&self, group: u32) -> usize {
        let f = &self.preset().filters;
        let groups = add::groups_of(f);
        f.added_mods.iter().filter(|m| add::home(m, &groups) == group && !m.disabled).count()
    }
    /// A Count asks for all but one of its mods until another number is typed.
    fn keep_count(&mut self, group: u32, before: usize) {
        let now = self.counted_group(group);
        let Some(g) = add::group_mut(&mut self.preset_mut().filters, group).filter(|g| g.kind == AddedGroupType::Count) else { return };
        let but_one = |n: usize| (n > 0).then(|| (n as f64 - 1.).max(1.));
        if g.min.is_none() || g.min == but_one(before) { g.min = but_one(now) }
    }
    /// Its x: it goes for good, and a group left out on its own with it.
    pub(crate) fn remove_added(&mut self, at: usize, cx: &mut Context<Self>) {
        if self.tablet_tip().is_some() { return self.drop_tablet(at, cx) }
        let f = &self.preset().filters;
        let groups = add::groups_of(f);
        let Some(m) = f.added_mods.get(at) else { return };
        let (group, out) = (add::home(m, &groups), self.stands_out(m, &groups) && (self.is_map() || m.before_not.is_some()));
        if group == groups[0].id || out { if self.turn_map_added(at, |_| woke_price::maps::State::Any, cx) { return self.boxes.retain(|b, _| !matches!(b, NumberBox::Add(_))) } }
        let before = self.counted_group(group);
        if out { add::toggle_not(&mut self.preset_mut().filters, at) }
        self.run_added(at, woke_price::actions::Action::Remove, cx);
        self.keep_count(group, before);
        self.changed(cx);
    }
    pub(crate) fn drop_group(&mut self, group: u32, cx: &mut Context<Self>) {
        let filters = &mut self.preset_mut().filters;
        let groups = add::groups_of(filters);
        // The first one stays: emptied, it is the search itself again.
        if group == groups[0].id { filters.added_mods.retain(|m| add::home(m, &groups) != group); add::set_type(filters, group, AddedGroupType::And) } else { add::remove_group(filters, group) }
        self.boxes.retain(|b, _| !matches!(b, NumberBox::Add(_)));
        let (first, start) = (add::groups_of(&self.preset().filters)[0].id, self.start_cat());
        if let Some(f) = self.tooltip.finder.as_mut().filter(|f| f.group == group) { f.group = first; f.ask.cat = start; self.look_for_mods(cx) }
        self.changed(cx);
    }
    pub(crate) fn make_group(&mut self, kind: AddedGroupType, w: &mut Window, cx: &mut Context<Self>) {
        let f = &mut self.preset_mut().filters;
        let id = add::add_group(f);
        add::set_type(f, id, kind);
        self.boxes.retain(|b, _| !matches!(b, NumberBox::Add(_)));
        self.changed(cx);
        self.aim_at(id, w, cx);
    }
    /// The list adds to this group from now on.
    fn aim_at(&mut self, group: u32, w: &mut Window, cx: &mut Context<Self>) {
        let (first, start) = (add::groups_of(&self.preset().filters)[0].id, self.start_cat());
        let Some(f) = &mut self.tooltip.finder else { return self.open_adding(group, w, cx) };
        f.group = group;
        f.ask.cat = if group == first { start } else { Cat::Own };
        f.ask.words.clear();
        let field = f.field.clone();
        field.update(cx, |f, cx| f.set("", cx));
        self.look_for_mods(cx);
        w.focus(&field.focus_handle(cx), cx);
    }

    // ---- the keyboard ----

    fn shown_rows(&self) -> Vec<Arc<Row>> { self.tooltip.finder.iter().flat_map(|f| &f.look.sections).flat_map(|s| &s.rows).cloned().collect() }
    /// Enter adds the marked mod, with its min ready to type.
    fn enter_mod(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.tablet_tip().is_some() { if let Some(at) = self.tooltip.finder.as_ref().and_then(|f| f.sel) { self.enter_tablet(at, w, cx) } return }
        let Some(row) = self.tooltip.finder.as_ref().filter(|f| f.ask.cat != Cat::Own).and_then(|f| f.sel).and_then(|s| self.shown_rows().get(s).cloned()) else { return };
        let Some(at) = self.press_mod(&row, false, cx) else { return };
        self.shut_pop(w, cx);
        if self.preset().filters.added_mods.get(at).is_some_and(|m| m.stat_ref.contains('#')) {
            let min = self.number_box(NumberBox::Add(AddBox::Min(at)), "min", w, cx);
            w.focus(&min.focus_handle(cx), cx);
            self.tooltip.pop = Some(Pop::Number(LineId::Added(at)));
        }
    }
    fn finder_key(&mut self, e: &KeyDownEvent, cx: &mut Context<Self>) {
        let tablet = self.tablet_found_rows();
        let last = tablet.as_ref().map_or_else(|| self.shown_rows().len(), |t| t.iter().sum()).saturating_sub(1);
        let kinds = self.live_kinds();
        let only = self.known_mods().is_some_and(|l| l.only());
        let Some(f) = &mut self.tooltip.finder else { return };
        match e.keystroke.key.as_str() {
            "down" => f.sel = Some(f.sel.map_or(0, |s| (s + 1).min(last))),
            "up" => f.sel = Some(f.sel.map_or(0, |s| s.saturating_sub(1))),
            "tab" if only => { let to = next_side(live_side(f.ask.side, f.look.sides), f.look.sides, e.keystroke.modifiers.shift); self.to_side_of(to, cx) }
            "tab" if kinds.len() > 1 => {
                let at = kinds.iter().position(|k| *k == f.ask.kind).unwrap_or(0);
                let to = kinds[(at + if e.keystroke.modifiers.shift { kinds.len() - 1 } else { 1 }) % kinds.len()];
                self.to_kind(to, cx);
            }
            _ => return,
        }
        // The marked one stays in sight: each heading is an item of the list too.
        if let Some(f) = &self.tooltip.finder && let Some(s) = f.sel {
            let mut n = 0;
            for (i, rows) in tablet.unwrap_or_else(|| f.look.sections.iter().map(|s| s.rows.len()).collect()).into_iter().enumerate() { if s < n + rows { f.rows.scroll_to_item(s + i + 1); break } n += rows }
        }
        cx.stop_propagation();
        cx.notify();
    }
    fn to_side_of(&mut self, side: Option<char>, cx: &mut Context<Self>) {
        if let Some(f) = &mut self.tooltip.finder { f.ask.side = side }
        self.look_for_mods(cx);
    }
    fn to_kind(&mut self, kind: Option<AddedModKind>, cx: &mut Context<Self>) {
        let vaal = vaal_kind(self.data.is_poe2());
        let Some(f) = &mut self.tooltip.finder else { return };
        f.ask.kind = kind;
        f.fresh = false;
        // Corrupting adds one kind only.
        if f.ask.cat == Cat::Own || f.ask.cat == Cat::Corruption && kind.is_some_and(|k| k != vaal) { f.ask.cat = Cat::First }
        self.look_for_mods(cx);
    }
    /// A second click on a category goes back to all of them.
    fn to_cat(&mut self, cat: Cat, cx: &mut Context<Self>) {
        let Some(f) = &mut self.tooltip.finder else { return };
        f.ask.cat = if f.ask.cat == cat { Cat::First } else { cat };
        f.fresh = false;
        self.look_for_mods(cx);
    }
    /// All, and each kind with something to show.
    fn live_kinds(&self) -> Vec<Option<AddedModKind>> {
        if self.is_map() { return vec![None] }
        let Some(f) = &self.tooltip.finder else { return vec![None] };
        std::iter::once(None).chain(add::chips(false, self.data.is_poe2()).into_iter().filter(|k| f.look.kinds[*k as usize] > 0).map(Some)).collect()
    }

    // ---- how it looks ----

    /// Under the bar, over the listings. It keeps its rows where they are on the screen while the item over it grows.
    pub(crate) fn finder_layer(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.tooltip.pop != Some(Pop::Add) { return None }
        let wide = self.tip_wide() - 16.;
        let body = self.finder_body(wide, window, cx)?;
        let f = self.tooltip.finder.as_ref()?;
        let (top, grown, rows, at) = (f.top.clone(), f.grown.clone(), f.rows.clone(), self.tooltip.pop_at.clone());
        let follow = canvas(move |b: Bounds<Pixels>, _, _| {
            if let Some(was) = top.replace(Some(b.top())) {
                let by = f32::from(b.top() - was);
                if by != 0. {
                    grown.set((grown.get() + by).max(0.));
                    let to = rows.offset().y - px(by);
                    rows.set_offset(point(px(0.), to.min(px(0.))));
                }
            }
        }, |_, _, _, _| ()).absolute().size_full();
        // Where it starts is known before it is drawn, so its rows are right in the same drawing.
        Some(div().relative().h(px(0.)).child(follow).child(deferred(anchored().snap_to_window_with_margin(px(4.)).child(self.frame.reaches(self.tooltip.motion.came("add comes", woke_ui::parts::moves::opens,
            div().marked("tip-add").ml(px(8.)).mt(px(3.)).relative().occlude().w(px(wide)).bg(c(0x0a0807)).border_1().border_color(FRAME_HI).shadow(vec![shadow(0., 8., 24., 0., c(0), false)]).text_color(FG)
                .child(canvas(move |b, _, _| at.set(b), |_, _, _, _| ()).absolute().size_full())
                .on_key_down(cx.listener(|this, e: &KeyDownEvent, _, cx| this.finder_key(e, cx)))
                .child(body).shuts_beside(cx, |this, _| !this.has_menu() && this.tooltip.pop.take().is_some()))))).with_priority(8)).into_any_element())
    }
    fn finder_body(&mut self, wide: f32, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.tablet_tip().is_some() { return self.tablet_finder(window, cx) }
        let (poe2, map) = (self.data.is_poe2(), self.is_map());
        let list = self.known_mods();
        let f = self.tooltip.finder.as_ref()?;
        let (ask, group, look, sel, field, rows) = (f.ask.clone(), f.group, f.look.clone(), f.sel, f.field.clone(), f.rows.clone());
        // As much lower as the item grew, so its end stays where it is.
        let grown = f.grown.get();
        let tall = (TALL - grown).max(LEAST);
        let groups = add::groups_of(&self.preset().filters);
        let only = list.as_ref().is_some_and(|l| l.only());
        let sides = only.then(|| div().flex().flex_wrap().gap(px(4.)).children(side_chips(look.sides).into_iter().enumerate().map(|(i, (s, word, ink))| {
            div().marked(("tip-side", i)).px(px(7.)).h(px(18.)).flex().items_center().num(px(12.)).rounded(px(2.)).border_1().border_color(c(0x2c241a)).text_color(ink).cursor_pointer().hover(|d| d.border_color(ink))
                .when(s == live_side(ask.side, look.sides), |d| d.border_color(ink).bg(c(0x201b15))).child(word).on_click(cx.listener(move |this, _, _, cx| this.to_side_of(s, cx)))
        })));
        let chips = (!map && !only).then(|| div().flex().flex_wrap().gap(px(4.)).children(std::iter::once(None).chain(add::chips(false, poe2).into_iter().map(Some)).enumerate().map(|(i, k)| {
            let ink = k.map_or(GOLD, colour);
            let none = k.is_some_and(|k| look.kinds[k as usize] == 0);
            div().marked(("tip-kind", i)).px(px(7.)).h(px(18.)).flex().items_center().num(px(12.)).rounded(px(2.)).border_1().border_color(c(0x2c241a)).text_color(ink).cursor_pointer().hover(|s| s.border_color(ink))
                .when(k == ask.kind, |d| d.border_color(ink).bg(c(0x201b15))).when(none, |d| d.opacity(0.35))
                .tooltip(tip(k.map_or("Every kind", |k| KINDS[k as usize].2))).child(k.map_or("All", add::label))
                .on_click(cx.listener(move |this, _, _, cx| { let on = this.tooltip.finder.as_ref().is_some_and(|f| f.ask.kind == k); this.to_kind(k.filter(|_| !on), cx) }))
        })));
        let bad = self.map_tip().filter(|t| self.keeps() && t.unwanted.1 > 0).map(|t| div().flex().child(button("tip-rated-bad", false).num(px(11.5)).line_height(px(16.)).px(px(6.)).py(px(0.)).flex().items_center().gap(px(5.))
            .child(icon('\u{f54c}', px(9.)).text_color(c(0xe0675a))).child(format!("Exclude {} Bad Mod{}", t.unwanted.1, if t.unwanted.1 == 1 { "" } else { "s" })).on_click(cx.listener(|this, _, _, cx| this.leave_bad_out(cx)))));
        let head = div().flex().flex_col().gap(px(6.)).p(px(8.)).pb(px(7.)).border_b_1().border_color(c(0x2c241a))
            .child(well(true).h(px(25.)).num(px(12.5)).child(field)).children(chips).children(sides).children(bad);
        let is_group = group != groups[0].id;
        let cats = list.as_ref().map_or(vec![], |l| l.cats(is_group));
        let own = self.own_lines();
        let added: Vec<Cat> = self.lit_cats(group);
        let rail = div().flex_none().w(px(128.)).py(px(3.)).border_r_1().border_color(c(0x2c241a)).id("tip-rail").overflow_y_scroll().children(cats.into_iter().map(|cat| {
            let n = if cat == Cat::Own { own.len() } else { look.cats.iter().find(|x| x.0 == cat).map_or(0, |x| x.1) };
            let word = if cat == Cat::First { list.as_ref().map_or(String::new(), |l| l.first(&ask)) } else { cat.label().to_owned() };
            let on = cat == ask.cat;
            div().marked(SharedString::from(format!("cat-{cat:?}"))).relative().flex().items_center().gap(px(6.)).h(px(23.)).px(px(7.)).label(px(13.)).whitespace_nowrap().text_color(if on { GOLD_HI } else { c(0xb5aa96) }).cursor_pointer()
                .hover(|s| s.bg(ca(0xd4a64a, 0.08))).when(on, |d| d.bg(ca(0xd4a64a, 0.18)).child(div().absolute().left_0().top_0().bottom_0().w(px(2.)).bg(ACCENT))).when(n == 0, |d| d.opacity(0.35))
                .child(self.cat_art(cat, word.starts_with("All"))).child(div().flex_1().min_w_0().text_ellipsis().overflow_hidden().child(word))
                .child(div().num(px(10.5)).text_color(if added.contains(&cat) { GOLD_HI } else { c(0x6a6256) }).child(n.to_string()))
                .on_click(cx.listener(move |this, _, _, cx| this.to_cat(cat, cx)))
        }));
        let room = wide - 130.;
        let mut lines: Vec<AnyElement> = vec![];
        if ask.cat == Cat::Own {
            lines.push(heading("On This Item", true));
            lines.extend(own.into_iter().map(|(id, words, on)| self.own_line(id, words, on, room, cx)));
        }
        let mut at = 0;
        for (i, s) in look.sections.iter().enumerate().filter(|_| ask.cat != Cat::Own) {
            lines.push(heading(&s.head, i == 0));
            for r in &s.rows { lines.push(self.found_line(at, r, group, sel == Some(at), s.head.starts_with("Unusual"), map, cx)); at += 1 }
        }
        if lines.is_empty() && list.is_some() { lines.push(heading("No mods found", true)) }
        let body = div().flex().h(px(tall)).child(rail.h_full()).child(div().relative().flex_1().min_w_0().h_full().overflow_hidden()
            .child(div().marked("tip-mods").size_full().overflow_y_scroll().track_scroll(&rows).children(lines)
                // Room to keep the rows where they are at the list's end.
                .when(grown > 0., |d| d.child(div().flex_none().h(px(grown)))))
            .child(scrollbar("tip-mods-bar", &rows, window, cx)));
        Some(div().flex().flex_col().child(head).child(body).child(self.finder_foot(group, &groups, cx)).into_any_element())
    }
    /// Which group it adds to, and new ones.
    fn finder_foot(&self, group: u32, groups: &[AddedGroup], cx: &mut Context<Self>) -> AnyElement {
        let f = &self.preset().filters;
        let small = |id: gpui::ElementId, on: bool| button(id, on).num(px(11.5)).line_height(px(16.)).px(px(5.)).py(px(0.));
        let boxes: Vec<&AddedGroup> = groups.iter().filter(|g| g.id == groups[0].id || self.is_box(g, groups)).collect();
        div().flex().flex_wrap().gap(px(4.)).items_center().px(px(8.)).py(px(5.)).border_t_1().border_color(c(0x2c241a)).num(px(11.5)).text_color(c(0x8f8778))
            .when(boxes.len() == 1, |d| d.child("Add to")).children(boxes.into_iter().map(|g| {
                let id = g.id;
                let word = if id == groups[0].id { "Search".to_owned() } else { format!("{} \u{b7} {}", GROUP_TYPES[g.kind as usize].1, f.added_mods.iter().filter(|m| add::home(m, groups) == id).count()) };
                small(("tip-to", id as usize).into(), id == group).child(word).on_click(cx.listener(move |this, _, w, cx| this.aim_at(id, w, cx)))
            }))
            .child(div().flex_1()).child("New").children(GROUP_TYPES.iter().map(|&(kind, name, _, help)| {
                let word = match kind { AddedGroupType::Weight => "Sum", AddedGroupType::Weight2 => "Sum v2", _ => name };
                small(SharedString::from(format!("new-{word}")).into(), false).bg(c(0x0a0807)).border_dashed().text_color(c(0xb5aa96)).tooltip(tip(format!("{name}: {help}"))).child(word)
                    .on_click(cx.listener(move |this, _, w, cx| this.make_group(kind, w, cx)))
            })).into_any_element()
    }
    fn cat_art(&self, cat: Cat, all: bool) -> AnyElement {
        if cat == Cat::Corruption { return self.orb("Vaal Orb", 16.) }
        if matches!(cat, Cat::Own | Cat::First) { return div().flex_none().w(px(16.)).flex().justify_center().text_color(GOLD_HI).child(icon(if cat == Cat::Own { '\u{f70b}' } else if all { '\u{f0ca}' } else { '\u{f521}' }, px(12.))).into_any_element() }
        div().flex_none().size(px(16.)).rounded_full().overflow_hidden().border_1().border_color(FRAME).child(picture(&format!("tag-icons/{}/{}.webp", if self.data.is_poe2() { "poe2" } else { "poe1" }, cat.art()), 14.)).into_any_element()
    }
    /// The categories with a mod you added.
    fn lit_cats(&self, group: u32) -> Vec<Cat> {
        let Some(l) = self.known_mods() else { return vec![] };
        let f = &self.preset().filters;
        let (groups, index) = (add::groups_of(f), self.kit.add_index(self.is_map()));
        f.added_mods.iter().filter(|m| add::home(m, &groups) == group).filter_map(|m| l.row_of(&m.stat_ref, m.kind, index)).map(|r| if r.vaal { Cat::Corruption } else { r.cat }).collect()
    }
    fn found_line(&self, at: usize, r: &Arc<Row>, group: u32, sel: bool, unusual: bool, map: bool, cx: &mut Context<Self>) -> AnyElement {
        let state = self.state_of(r, group);
        let ink = colour(r.hit.kind);
        let words = r.text.replace('\n', " ");
        let range = r.range.map(|(a, b)| span(a, b));
        let mut help = words.clone();
        for t in &r.tiers { help += &format!("\nT{}   {}", t.tier, span(t.min, t.max)) }
        if !r.by.is_empty() { help += &format!("\n{}", r.by.join("\n")) }
        let (row, press, middle) = (r.clone(), r.clone(), r.clone());
        let line = div().marked(("tip-mod", at)).relative().flex_none().flex().items_center().gap(px(if map { 4. } else { 8. })).min_h(px(24.)).px(px(8.)).label(px(14.)).line_height(px(18.)).text_color(ink).cursor_pointer()
            .hover(|s| s.bg(ca(0xd4a64a, 0.12))).when(sel, |d| d.bg(ca(0xd4a64a, 0.12))).when(unusual, |d| d.opacity(0.7))
            .when_some(state, |d, on| { let (edge, bg) = if on { (ACCENT, ca(0xd4a64a, 0.17)) } else { (MOD_CORRUPTED, ca(0xd23a2a, 0.17)) }; d.bg(bg).child(div().absolute().left_0().top_0().bottom_0().w(px(3.)).bg(edge)) })
            .child(div().flex_1().min_w_0().py(px(3.)).child(painted(&words, self.data.is_poe2())))
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation());
        // How you rated it, and a right click to change that.
        let rated = self.maps.list.as_ref().filter(|_| map && self.keeps()).and_then(|l| l.find(&[], self.stat_of(r)).map(|m| (m.key.clone(), l.rating(m, &self.kit.maps.set()))));
        let line = match rated {
            Some((key, now)) => line.children(super::tooltip_map::rated_as(now).map(|(art, ink)| div().marked(("tip-mod-rated", at)).flex_none().text_color(ink).child(icon(art, px(10.))).tooltip(tip(format!("You rated it {}", super::map_board::rating_word(now))))))
                .on_mouse_down(gpui::MouseButton::Right, cx.listener(move |this, e: &gpui::MouseDownEvent, _, cx| { cx.stop_propagation(); this.open_rating(key.clone(), now, e.position, cx) })),
            None => line,
        };
        let line = if map {
            let choice = |id: &'static str, word: &'static str, not: bool, on: bool| button((id, at), on && !not).num(px(11.5)).line_height(px(15.)).px(px(6.)).py(px(0.)).when(on && not, |d| d.bg(c(0x3a1713)).border_color(MOD_CORRUPTED).text_color(BAD_FG)).child(word)
                .on_click(cx.listener({ let row = row.clone(); move |this, _, _, cx| { cx.stop_propagation(); this.press_mod(&row, not, cx); } }));
            line.child(choice("tip-want", "Want", false, state == Some(true))).child(choice("tip-not-want", "Not", true, state == Some(false)))
        } else if let Some(first) = r.by.first() {
            line.child(self.names_item(div().marked(("tip-by", at)), first.clone()).flex_none().max_w(px(112.)).overflow_hidden().text_ellipsis().whitespace_nowrap().num(XS).text_color(c(0xc9a96a)).child(if r.by.len() > 1 { format!("{first} +{}", r.by.len() - 1) } else { first.clone() }))
        } else {
            line.children(range.map(|r| div().flex_none().num(XS).text_color(c(0x77705f)).child(r)))
                .child(div().flex_none().w(px(9.)).num(XS).semibold().children(r.side.map(|s| div().text_color(if s == 'P' { PREFIX } else { SUFFIX }).child(s.to_string()))))
        };
        line.tooltip(tip(help))
            .on_mouse_down(gpui::MouseButton::Middle, cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.press_mod(&middle, true, cx); }))
            .on_click(cx.listener(move |this, _, _, cx| { this.press_mod(&press, false, cx); })).into_any_element()
    }
    /// The item's own lines a group can have, and whether this one does.
    fn own_lines(&self) -> Vec<(RowId, String, bool)> {
        let Some(group) = self.tooltip.finder.as_ref().map(|f| f.group) else { return vec![] };
        self.stats().iter().filter(|s| matches!(s, FilterOrGroup::Row(_))).map(|s| s.head()).filter(|f| !f.not).filter_map(|f| {
            let made = add_list::own_mod(f, group)?;
            Some((f.id, text::row_text(f).replace('\n', " "), self.own_in(&made, group).is_some()))
        }).collect()
    }
    fn own_line(&self, id: RowId, words: String, on: bool, _room: f32, cx: &mut Context<Self>) -> AnyElement {
        let f = self.row(id);
        let ink = f.map_or(FG, |f| super::row::kind_colour(woke_price::look::kind::look(f).kind));
        div().marked(("tip-own", id.0 as usize)).relative().flex().items_center().min_h(px(24.)).px(px(8.)).label(px(14.)).line_height(px(18.)).text_color(ink).cursor_pointer().hover(|s| s.bg(ca(0xd4a64a, 0.12)))
            .when(on, |d| d.bg(ca(0xd4a64a, 0.17)).child(div().absolute().left_0().top_0().bottom_0().w(px(3.)).bg(ACCENT)))
            .child(div().flex_1().min_w_0().py(px(3.)).child(painted(&words, self.data.is_poe2()))).tooltip(tip(words))
            .on_click(cx.listener(move |this, _, _, cx| this.press_own(id, cx))).into_any_element()
    }

    // ---- on the item ----

    /// The mods added to the search itself, those left out one by one with them, and each group with its own.
    pub(crate) fn added_lines(&mut self, alt: bool, w: &Window, cx: &mut Context<Self>) -> (Vec<TipRow>, Vec<GroupBox>) {
        let f = &self.preset().filters;
        if !add::is_shown(f, false) { return (vec![], vec![]) }
        let (groups, mods) = (add::groups_of(f), f.added_mods.clone());
        if groups.iter().any(|g| add::is_weighted(g.kind)) { self.ask_signed_in(cx) }
        let first = &groups[0];
        let loose = |p: &Self, m: &AddedMod| p.stands_out(m, &groups) || add::home(m, &groups) == first.id && !p.is_box(first, &groups);
        let mut alone = vec![];
        for (at, m) in mods.iter().enumerate() { if loose(self, m) { let out = self.stands_out(m, &groups); alone.push(self.added_line(at, m, None, out, alt, w, cx)) } }
        let mut boxes = vec![];
        for g in &groups {
            if !self.is_box(g, &groups) { continue }
            let not = g.kind == AddedGroupType::Not;
            let mut rows = vec![];
            for (at, m) in mods.iter().enumerate() { if add::home(m, &groups) == g.id && !loose(self, m) { rows.push(self.added_line(at, m, Some(g.kind), not, alt, w, cx)) } }
            boxes.push(GroupBox { head: self.group_line(g, rows.len(), w, cx), rows, not });
        }
        (alone, boxes)
    }
    /// `group`: the type of the box it stands in.
    fn added_line(&mut self, at: usize, m: &AddedMod, group: Option<AddedGroupType>, not: bool, alt: bool, w: &Window, cx: &mut Context<Self>) -> TipRow {
        let mut pieces = vec![];
        text::words(&m.stat_ref.replace('\n', " "), &mut pieces);
        let id = LineId::Added(at);
        let on = !m.disabled;
        let known = self.known_mods().and_then(|l| l.row_of(&m.stat_ref, m.kind, self.kit.add_index(self.is_map())).cloned());
        let mut tags: Vec<Tag> = vec![];
        if group.is_none() && self.map_tip().is_some() {
            let (key, rating) = self.added_rating(at).unzip();
            let rating = rating.unwrap_or(woke_price::maps::settings::Rating::Ok);
            let chip = self.map_chip(("added-map", at), self.added_state(at), rating, key, alt, w, cx, move |this, to, cx| { this.turn_map_added(at, |_| to, cx); });
            tags.push((Self::chip_room(rating, alt, w), chip.map_or_else(|| div().into_any_element(), |c| c.1)));
        } else if not && group.is_none() {
            tags.push((chip_width("Not", w), tag_chip(("added-not", at), "Not", BAD_FG, BAD_LINE).on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.exclude_added(at, cx) })).into_any_element()));
        }
        tags.push((7., div().marked(("added-mark", at)).num(px(12.)).semibold().text_color(c(0xa8884f)).child("+").tooltip(tip("Added by you")).into_any_element()));
        if m.kind != AddedModKind::Explicit {
            let word = add::label(m.kind);
            tags.push((num_width(word, 11., w).ceil(), div().marked(("added-kind", at)).num(XS).semibold().text_color(colour(m.kind)).child(word).tooltip(tip(KINDS[m.kind as usize].2)).into_any_element()));
        }
        if group.is_some_and(add::is_weighted) {
            let field = self.weight_box(at, cx);
            tags.push((40., field));
        }
        let nums = m.stat_ref.contains('#').then_some([m.min, m.max]);
        let reach = if on && !not && nums.is_some() { self.reach_of(id) } else { None };
        let ranges = known.as_ref().and_then(|r| r.range).filter(|_| self.shows_ranges(on || not)).map(|(a, b)| if a == b { show_number(a) } else { format!("{}-{}", show_number(a), show_number(b)) });
        TipRow { id: Some(id), on, not: not && on, nums, reach, tags, ranges, help: Some(help_of(m, known.as_deref())), ..TipRow::plain(inked(pieces, colour(m.kind), not && on)) }
    }
    /// How many times a mod counts in a sum.
    fn weight_box(&mut self, at: usize, cx: &mut Context<Self>) -> AnyElement {
        let id = NumberBox::Add(AddBox::Weight(at));
        let field = self.boxes.get(&id).map(|b| b.0.clone());
        div().marked(("weight", at)).flex().items_center().gap(px(2.)).num(px(11.5)).semibold().text_color(c(0xa0978a)).child("\u{d7}")
            .child(div().w(px(30.)).h(px(16.)).px(px(2.)).flex().items_center().rounded(px(2.)).border_1().border_color(FRAME).bg(WELL).text_color(GOLD_HI).children(field))
            .tooltip(tip("Weight: this mod counts this many times in the total"))
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation()).on_click(|_, _, cx| cx.stop_propagation())
            .on_scroll(cx.listener(move |this, e, _, cx| this.wheel(id, e, cx))).into_any_element()
    }
    /// The boxes of the weights have to be made before they are drawn.
    pub(crate) fn make_weights(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let f = &self.preset().filters;
        let groups = add::groups_of(f);
        let of: Vec<usize> = f.added_mods.iter().enumerate().filter(|(_, m)| { let h = add::home(m, &groups); groups.iter().any(|g| g.id == h && add::is_weighted(g.kind)) }).map(|m| m.0).collect();
        for at in of { let field = self.number_box(NumberBox::Add(AddBox::Weight(at)), "1", w, cx); field.update(cx, |f, _| { f.set_colour(GOLD_HI); f.set_align(gpui::TextAlign::Center) }) }
    }
    /// A group's own line: its type, what it asks for, and its range.
    fn group_line(&mut self, g: &AddedGroup, n: usize, w: &Window, cx: &mut Context<Self>) -> TipRow {
        let (id, on) = (g.id, self.counted_group(g.id));
        let name = match g.kind { AddedGroupType::Weight => "Sum", AddedGroupType::Weight2 => "Sum v2", k => GROUP_TYPES[k as usize].1 };
        let (ink, edge) = if g.kind == AddedGroupType::Not { (BAD_FG, BAD_LINE) } else { (GOLD_HI, FRAME_HI) };
        let chip = tag_chip(("tip-type", id as usize), name, ink, edge).semibold().child(icon('\u{f078}', px(8.))).tooltip(tip(GROUP_TYPES[g.kind as usize].3));
        let mut tags: Vec<Tag> = vec![(chip_width(name, w) + 11., self.opens(Pop::Kind(id), chip, cx)),
            (16., div().marked(("tip-into", id as usize)).size(px(16.)).flex().items_center().justify_center().rounded(px(2.)).border_1().border_dashed().border_color(FRAME).text_color(GOLD).num(px(12.)).semibold().cursor_pointer().hover(|s| s.border_color(FRAME_LIT).text_color(GOLD_HI)).child("+")
                .tooltip(tip("Add mods to this group")).on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(cx.listener(move |this, _, w, cx| { cx.stop_propagation(); this.aim_at(id, w, cx); if this.tooltip.pop != Some(Pop::Add) { this.open_adding(id, w, cx) } })).into_any_element())];
        if add::is_weighted(g.kind) && !self.is_signed_in() {
            tags.push((12., div().marked(("tip-key", id as usize)).text_color(c(0xa8884f)).child(icon('\u{f084}', px(10.))).tooltip(tip("Needs pathofexile.com sign-in\nNet Worth settings, Stash reader")).into_any_element()));
        }
        let words = match g.kind {
            _ if n == 0 => "Empty: pick its mods".to_owned(),
            AddedGroupType::And => format!("All of these {on}"),
            AddedGroupType::Not => format!("None of these {on}"),
            AddedGroupType::If => "Only if it has them".into(),
            AddedGroupType::Count => format!("Of these {on}"),
            _ => format!("Total of these {on}"),
        };
        let nums = add::has_range(g.kind).then_some([g.min, g.max]);
        let reach = nums.and_then(|_| self.group_reach(id));
        TipRow { id: Some(LineId::Group(id)), on: true, head: true, nums, reach, tags, ..TipRow::plain(vec![super::item_tip::text::span(words, super::item_tip::text::LINE_FACE, if n == 0 { c(0x8f8778) } else { c(0xd9c08a) })]) }
    }
    /// A click on an added mod: searched or not. One left out is only no longer left out.
    pub(crate) fn click_added(&mut self, at: usize, only: bool, cx: &mut Context<Self>) {
        if self.dragged() || self.click_tablet(at, only, cx) { return }
        if self.preset().filters.added_mods.get(at).is_none() { return }
        if only { return self.run_added(at, woke_price::actions::Action::SearchOnly, cx) }
        // One the map mustn't have goes back to what you want, off.
        if self.added_state(at) == woke_price::maps::State::Not && self.turn_map_added(at, |_| woke_price::maps::State::Has, cx) {
            if let Some(m) = self.preset_mut().filters.added_mods.get_mut(at) { m.disabled = true }
            return self.changed(cx)
        }
        let f = &self.preset().filters;
        let Some(m) = f.added_mods.get(at) else { return };
        if self.stands_out(m, &add::groups_of(f)) && !m.disabled {
            add::toggle_not(&mut self.preset_mut().filters, at);
            if let Some(m) = self.preset_mut().filters.added_mods.get_mut(at) { m.disabled = false }
        }
        self.tick_added(at, cx);
    }
    pub(crate) fn exclude_added(&mut self, at: usize, cx: &mut Context<Self>) {
        if self.exclude_tablet(at, cx) { return }
        use woke_price::maps::State;
        let loose = self.preset().filters.added_mods.get(at).is_some_and(|m| { let g = add::groups_of(&self.preset().filters); add::home(m, &g) == g[0].id || self.stands_out(m, &g) });
        if loose && self.turn_map_added(at, |now| if now == State::Not { State::Has } else { State::Not }, cx) { return }
        self.run_added(at, woke_price::actions::Action::Exclude, cx)
    }

    // ---- the numbers of what was added ----

    /// How far an added mod's number goes: over what it can roll, where that is known.
    pub(crate) fn added_reach(&self, at: usize) -> Option<woke_price::look::reach::Reach> {
        let m = self.preset().filters.added_mods.get(at)?;
        let list = self.known_mods()?;
        let own = list.row_of(&m.stat_ref, m.kind, self.kit.add_index(self.is_map()));
        // One nobody knows the rolls of goes around what is typed.
        let range = own.and_then(|r| r.range).or_else(|| self.row_range(&m.stat_ref)).or_else(|| m.min.or(m.max).map(|v| (v, v)))?;
        Some(woke_price::look::reach::Reach::new(Some(range), range.0, own.map_or(vec![], |r| r.tiers.clone()), [m.min, m.max], range.0.fract() != 0. || range.1.fract() != 0., woke_price::look::reach::Goes::Up))
    }
    /// What the item's own line of this stat rolls, for its copy in a group.
    fn row_range(&self, stat: &str) -> Option<(f64, f64)> { self.stats().iter().map(|s| s.head()).find(|f| f.stat_ref == stat)?.roll.as_ref()?.bounds.map(|b| (b.min, b.max)).filter(|b| b.1 < 1e9) }
    pub(crate) fn group_reach(&self, group: u32) -> Option<woke_price::look::reach::Reach> {
        let f = &self.preset().filters;
        let g = f.added_groups.iter().find(|g| g.id == group && g.kind == AddedGroupType::Count)?;
        let n = self.counted_group(group).max(1) as f64;
        (n > 1.).then(|| woke_price::look::reach::Reach { own: (1., n), ..woke_price::look::reach::Reach::count(1., n, g.min.unwrap_or(1.)) })
    }
    /// A group that has a box of its own under the mods.
    pub(crate) fn is_box(&self, g: &AddedGroup, groups: &[AddedGroup]) -> bool {
        let f = &self.preset().filters;
        let mut mods = f.added_mods.iter().filter(|m| add::home(m, groups) == g.id).peekable();
        if g.id == groups[0].id { return g.kind != AddedGroupType::And }
        mods.peek().is_none() || mods.any(|m| !self.stands_out(m, groups))
    }

    #[cfg(test)]
    pub(crate) fn finder_words(&self) -> Vec<(String, Vec<String>)> { self.tooltip.finder.iter().flat_map(|f| &f.look.sections).map(|s| (s.head.clone(), s.rows.iter().map(|r| r.text.clone()).collect())).collect() }
    /// For off-screen drawing and tests: the list open, on these words, a category or a kind.
    pub(crate) fn finder_step(&mut self, what: &str, text: &str, w: &mut Window, cx: &mut Context<Self>) {
        if self.tooltip.pop != Some(Pop::Add) { self.open_adding(add::groups_of(&self.preset().filters)[0].id, w, cx) }
        // A picture doesn't wait for it.
        if self.known_mods().is_none() && self.tablet_tip().is_none() { self.tooltip.mods = Some((self.item.clone(), Arc::new(self.kit.mod_list(&self.item, self.is_map())))); self.look_for_mods(cx) }
        match what {
            "find" => { let f = self.tooltip.finder.as_ref().unwrap().field.clone(); f.update(cx, |f, cx| f.set(SharedString::from(text.to_owned()), cx)); self.typed_mod(cx) }
            "find-cat" => { let cat = add_list::ON_GEAR.into_iter().chain(add_list::ON_MAPS).chain([Cat::Corruption, Cat::Own]).find(|c| c.label() == text); if let (Some(f), Some(c)) = (&mut self.tooltip.finder, cat) { f.ask.cat = c } self.look_for_mods(cx) }
            "find-group" => if let Some(g) = GROUP_TYPES.iter().find(|g| g.1 == text) { self.make_group(g.0, w, cx) },
            // One of the rows by its words; "not " before them leaves it out.
            "find-pick" => { let (not, text) = text.strip_prefix("not ").map_or((false, text), |t| (true, t)); if let Some(r) = self.shown_rows().into_iter().find(|r| r.text.contains(text)) { self.press_mod(&r, not, cx); } }
            _ => if let Some(id) = self.own_lines().into_iter().find(|l| l.1.contains(text)).map(|l| l.0) { self.press_own(id, cx) },
        }
    }
}
/// A group as it is drawn: a frame around its own line and its mods.
pub(crate) struct GroupBox { pub head: TipRow, pub rows: Vec<TipRow>, pub not: bool }
/// What a mod says on hover: all of it, its tiers and the runes that give it.
fn help_of(m: &AddedMod, known: Option<&Row>) -> String {
    let mut out = m.stat_ref.replace('\n', " ");
    for t in known.iter().flat_map(|r| &r.tiers) { out += &format!("\nT{}   {}-{}", t.tier, show_number(t.min), show_number(t.max)) }
    if let Some(r) = known.filter(|r| !r.by.is_empty()) { out += &format!("\n{}", r.by.join("\n")) }
    out
}
pub(crate) fn heading(words: &str, first: bool) -> AnyElement {
    div().flex_none().px(px(8.)).pt(px(4.)).label(px(12.)).line_height(px(20.)).text_color(c(0x8f8778)).when(!first, |d| d.border_t_1().border_color(c(0x1f1912))).child(words.to_owned()).into_any_element()
}
/// A mod's words in the app's colours, over the line's own.
pub(crate) fn painted(words: &str, _poe2: bool) -> StyledText {
    let mut pieces = vec![];
    text::words(words, &mut pieces);
    let (mut all, mut marks) = (String::new(), vec![]);
    for (t, p) in pieces {
        let from = all.len();
        all += &t;
        if let Piece::Word(w) = p { marks.push((from..all.len(), HighlightStyle { color: Some(word_colour(w).into()), ..Default::default() })) }
    }
    StyledText::new(all).with_highlights(marks)
}
