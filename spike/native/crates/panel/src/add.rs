//! Mods the item doesn't have, searched for on top of its own: the search line
//! with its list, and the trade site's groups they sit in. Nothing here searches.
use woke_ui::beside::Beside as _;
use woke_ui::places::Placed as _;
use super::numbers::{AddBox, NumberBox};
use super::row::kind_colour;
use super::Panel;
use super::tooltip::Pop;
use super::tooltip_add::{PREFIX, SUFFIX};
use gpui::{AnyElement, Context, Entity, Focusable, KeyDownEvent, MouseButton, MouseDownEvent, Rgba, ScrollHandle, SharedString, Subscription, Window, div, prelude::*, px};
use std::sync::Arc;
use woke_price::actions::{Action, runes};
use woke_price::add::{self, GROUP_TYPES, Gear, Hit, KINDS};
use woke_price::add_list::{Ask, List, Look, Row, live_side, side_word};
use woke_price::look::kind::Kind;
use woke_price::suggest::{self, Known};
use woke_price::*;
use woke_ui::parts::scrollbar::scrollbar;
use woke_ui::text_input::{Field, FieldEvent, show_number, well};
use woke_ui::look;
use woke_ui::theme::*;
use woke_ui::widgets::{item_picture, tip};

/// One "Add a mod" line: the only group's, or each group's own.
struct AddLine {
    field: Entity<Field>,
    _events: Subscription,
    wanted: Option<AddedModKind>,
    counts: [usize; KINDS.len()],
    hits: Vec<Hit>,
    /// The heading each line of `hits` is under, where they have one.
    heads: Vec<SharedString>,
    /// Each of them as the item's whole list has it.
    rows: Vec<Arc<Row>>,
    /// Prefixes or suffixes only, and how many there are of each.
    side: Option<char>,
    sides: [usize; 2],
    scroll: ScrollHandle,
    /// What those went by: the stats on the list, and those of them ticked.
    went_by: Option<(Vec<String>, Vec<String>)>,
    /// None until you point or press an arrow, so a stray Enter adds nothing.
    sel: Option<usize>,
    /// Esc put the suggestions away.
    dismissed: bool,
}
impl AddLine {
    /// The kind shown: All when the picked one has no match.
    fn kind(&self) -> Option<AddedModKind> { self.wanted.filter(|k| self.counts[*k as usize] > 0) }
    fn show(&mut self, look: Look) {
        self.sides = look.sides;
        // One side only: its chip is lit already.
        self.heads = if live_side(self.side, self.sides).is_some() { vec![] } else { look.sections.iter().flat_map(|s| s.rows.iter().map(|_| SharedString::from(s.head.clone()))).collect() };
        self.rows = look.sections.into_iter().flat_map(|s| s.rows).collect();
        self.hits = self.rows.iter().map(|r| r.hit.clone()).collect();
        self.scroll.set_offset(Default::default());
    }
}

/// What a key over the check did, see [`Panel::key_typed`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Typed { Nothing, /** It is in the list of mods. */ Added, /** The check is to close. */ Leaves }

#[derive(Default)]
pub(crate) struct Adding {
    lines: Vec<(u32, AddLine)>,
    gear: Option<Arc<Gear>>,
    /// The group whose type list is open.
    pub(crate) menu: Option<u32>,
    /// "+ group" with nothing added yet shows the first group.
    opened: bool,
    /// What the empty box offers, read each time it's clicked into: the build may have changed.
    known: Option<Known>,
    /// All it can have, where nothing is known to sell on it.
    list: Option<Arc<List>>,
    asked: bool,
    /// None until the app said so. Asked again with each group that needs it.
    signed_in: Option<bool>,
    needing: usize,
}

pub(crate) fn colour(kind: AddedModKind) -> Rgba {
    kind_colour(match kind {
        AddedModKind::Pseudo => Kind::Pseudo,
        AddedModKind::Crafted => Kind::Crafted,
        AddedModKind::Fractured => Kind::Fractured,
        AddedModKind::Enchant | AddedModKind::Rune => Kind::Enchant,
        AddedModKind::Implicit | AddedModKind::Explicit => Kind::Explicit,
    })
}
/// As tall as the twelve lines of a search.
const ROWS: f32 = 320.;
/// "10-15".
pub(crate) fn span(a: f64, b: f64) -> String { if a == b { show_number(a) } else { format!("{}{}{}", show_number(a), if b < 0. { " to " } else { "-" }, show_number(b)) } }
/// "All 12", "Prefixes 7", "Suffixes 5": which side, how many, and its colour.
pub(crate) fn side_chips([p, s]: [usize; 2]) -> [(Option<char>, String, Rgba); 3] {
    [(None, format!("All {}", p + s), DIM), (Some('P'), format!("{} {p}", side_word('P')), PREFIX), (Some('S'), format!("{} {s}", side_word('S')), SUFFIX)]
}
/// The side Tab goes to, of those with a mod.
pub(crate) fn next_side(now: Option<char>, sides: [usize; 2], back: bool) -> Option<char> {
    let live: Vec<_> = [None, Some('P'), Some('S')].into_iter().enumerate().filter(|(i, _)| *i == 0 || sides[i - 1] > 0).map(|x| x.1).collect();
    live[(live.iter().position(|s| *s == now).unwrap_or(0) + if back { live.len() - 1 } else { 1 }) % live.len()]
}
fn ground() -> gpui::Background {
    gpui::linear_gradient(90., gpui::linear_color_stop(ca(0xaf8c50, 0.28), 0.), gpui::linear_color_stop(ca(0xaf8c50, 0.06), 1.))
}

impl Panel {
    fn on_map(&self) -> bool { self.item.category == Some(woke_core::parser::meta::ItemCategory::Map) }

    /// Anything with a rarity has mods the trade site can search for, unless it
    /// sells on the currency exchange (a scarab, a rune). An old Logbook has its
    /// areas' mods.
    pub(crate) fn can_add(&self) -> bool {
        (self.item.info.trade_tag.is_none() || self.item.logbook_area_mods.as_ref().is_some_and(|a| !a.is_empty()))
            && self.item.rarity.is_some() && self.item.category != Some(woke_core::parser::meta::ItemCategory::CapturedBeast) && self.presets.active != "filters.preset_bulk"
    }
    pub(crate) fn added(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        // On a map the strip's mod list holds this.
        if self.on_strip() { div().into_any_element() } else { self.add_part(window, cx) }
    }
    pub(crate) fn add_part(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        if !self.can_add() { return div().into_any_element() }
        let groups = add::groups_of(&self.preset().filters);
        let shown = add::is_shown(&self.preset().filters, self.adding.opened);
        let one = groups.len() == 1;
        let mut out = div().flex().flex_col();
        if shown {
            let line = || div().flex_1().h(px(1.)).bg(GOLD_FADE).opacity(0.6);
            out = out.child(div().mt(px(4.)).px(px(6.)).flex().items_center().gap(px(8.)).label(MD).text_color(GOLD).child(line()).child("Added").child(line()));
            for g in &groups { out = out.child(self.group(g, &groups, window, cx)) }
        }
        let first = groups[0].id;
        out.child(div().relative().children(super::flash::mark("add-mod")).flex().items_start().justify_end().gap(px(6.))
            .when(one, |d| d.child(div().flex_1().min_w_0().child(self.add_line(first, "Add a mod to search for\u{2026}", window, cx))))
            .child(div().placed("new-group").flex_none().mt(px(5.)).px(px(8.)).border_1().border_dashed().border_color(GOLD_FADE).map(|d| if self.on_strip() { d.num(XS) } else { d.label(MD) }).text_color(GOLD).cursor_pointer()
                .hover(|s| s.text_color(GOLD_HI)).tooltip(tip("Another group, like the trade site's: Not, Count, Weighted sum\u{2026}")).child("+ group")
                .on_click(cx.listener(|this, _, _, cx| this.new_group(cx)))))
            .into_any_element()
    }

    /// "+ group" in a map's box: Must have and Never are the first two.
    pub(crate) fn new_map_group(&mut self, cx: &mut Context<Self>) {
        self.adding.menu = Some(add::add_group(&mut self.preset_mut().filters));
        self.changed(cx);
    }
    /// A group of a map's box that is neither, with a line of its own to add to it.
    pub(crate) fn board_group(&mut self, g: &AddedGroup, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let all = add::groups_of(&self.preset().filters);
        self.group(g, &all, window, cx)
    }
    fn group(&mut self, g: &AddedGroup, all: &[AddedGroup], window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let id = g.id;
        let (_, name, _, help) = GROUP_TYPES[g.kind as usize];
        let not = g.kind == AddedGroupType::Not;
        let mods: Vec<(usize, AddedMod)> = self.preset().filters.added_mods.iter().enumerate().filter(|(_, m)| add::home(m, all) == id).map(|(i, m)| (i, m.clone())).collect();
        let words = match g.kind {
            AddedGroupType::Count => format!("at least, of {}", mods.iter().filter(|m| !m.1.disabled).count()),
            k if add::is_weighted(k) => "total".into(),
            _ => String::new(),
        };
        let mut head = div().flex().items_center().gap(px(6.)).px(px(6.)).py(px(2.)).border_b_1().border_color(LINE).bg(ca(0, 0.25)).label(MD)
            .child(div().placed(("type", id as usize)).flex_none().flex().items_center().gap(px(5.)).px(px(6.)).border_1().cursor_pointer()
                .border_color(if not { ca(0xc0584a, 0.8) } else { GOLD_FADE }).text_color(if not { c(0xff9b8a) } else { GOLD_HI })
                .tooltip(tip(help)).child(name).child(icon('\u{f0d7}', px(9.)))
                .shuts_again(cx, move |this| this.adding.menu == Some(id))
                .on_click(cx.listener(move |this, _, _, cx| { this.adding.menu = if woke_ui::beside::was_open() || this.adding.menu == Some(id) { None } else { Some(id) }; this.shut_group_menu(cx) })))
            .child(div().flex_1().min_w_0().text_color(DIM).child(words));
        if add::has_range(g.kind) {
            head = head.child(self.add_box(AddBox::GroupMin(id), "min", 52., window, cx)).child(self.add_box(AddBox::GroupMax(id), "max", 52., window, cx));
        }
        if id != all[0].id {
            head = head.child(cross(("drop", id as usize)).tooltip(tip("Remove this group and its mods")).on_click(cx.listener(move |this, _, _, cx| {
                add::remove_group(&mut this.preset_mut().filters, id);
                this.adding.lines.retain(|l| l.0 != id);
                if this.adding.menu == Some(id) { this.adding.menu = None }
                this.boxes.retain(|b, _| !matches!(b, NumberBox::Add(_)));
                this.changed(cx);
            })));
        }
        let mut out = div().my(px(3.)).flex().flex_col().border_1().border_color(if not { ca(0xc0584a, 0.6) } else { LINE }).child(head);
        if self.adding.menu == Some(id) {
            let lines: Vec<AnyElement> = GROUP_TYPES.iter().map(|&(kind, name, hint, help)| {
                div().placed(name).flex().justify_between().gap(px(12.)).px(px(10.)).py(px(2.)).cursor_pointer().tooltip(tip(help))
                    .when(kind == g.kind, |d| d.bg(ground()).text_color(GOLD_HI)).hover(|s| s.bg(ground()).text_color(GOLD_HI))
                    .child(name).child(div().body(px(12.)).text_color(DIM).child(hint))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        add::set_type(&mut this.preset_mut().filters, id, kind);
                        this.adding.menu = None;
                        this.changed(cx);
                    })).into_any_element()
            }).collect();
            out = out.child(div().flex().child(div().mx(px(6.)).mt(px(2.)).mb(px(4.)).border_1().border_color(GOLD_FADE).bg(PANEL_SOLID).label(MD)
                .shuts_beside(cx, |this, cx| { let open = this.adding.menu.take().is_some(); this.shut_group_menu(cx); open }).children(lines)));
        }
        for (n, (at, m)) in mods.iter().enumerate() {
            let row = self.added_row(*at, m, g.kind, window, cx);
            out = out.child(div().when(n > 0, |d| d.border_t_1().border_color(LINE)).child(row));
        }
        if add::is_weighted(g.kind) { self.ask_signed_in(cx) }
        if add::is_weighted(g.kind) && self.adding.signed_in != Some(true) {
            out = out.child(div().id("weighted-sign-in").tooltip(tip("In Net Worth settings, Stash reader")).px(px(8.)).pt(px(2.)).pb(px(3.)).body(px(12.)).text_color(DIM).child("Needs pathofexile.com sign-in"));
        }
        if all.len() > 1 { out = out.child(self.add_line(id, "Add a mod to this group\u{2026}", window, cx)) }
        out.into_any_element()
    }

    pub(crate) fn is_signed_in(&self) -> bool { self.adding.signed_in == Some(true) }
    pub(crate) fn ask_signed_in(&mut self, cx: &mut Context<Self>) {
        let need = self.preset().filters.added_groups.iter().filter(|g| add::is_weighted(g.kind)).count();
        let was = std::mem::replace(&mut self.adding.needing, need);
        if need <= was { return }
        let Some(ask) = self.frame.asks() else { return };
        let said = cx.background_spawn(async move { ask("stash-auth-status", &serde_json::json!({}))?["signedIn"].as_bool() });
        cx.spawn(async move |this, cx| {
            let said = said.await;
            let _ = this.update(cx, |this, cx| if said.is_some() { this.adding.signed_in = said; cx.notify() });
        }).detach();
    }
    fn added_row(&mut self, at: usize, m: &AddedMod, group: AddedGroupType, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let off = m.disabled;
        // The same clicks as on the item's own mods.
        let mut row = div().placed(("added", at)).debug_selector(|| format!("added-{at}"))
            .on_mouse_down(MouseButton::Right, cx.listener(move |this, e: &MouseDownEvent, w, cx| { this.open_added_menu(at, e.position, cx); w.focus(&this.menu_focus, cx) }))
            .flex().items_center().gap(px(6.)).px(px(6.)).py(px(3.))
            .child(div().placed(("tick", at)).flex_none().cursor_pointer().text_color(if off { DIM } else { GOLD_HI })
                .tooltip(tip(if off { "Search with this mod" } else { "Leave this mod out of the search" }))
                .child(tick_box(!off, px(13.)))
                .on_click(cx.listener(move |this, _, _, cx| this.tick_added(at, cx))))
            .child(div().placed(("kind", at)).flex_none().min_w(px(38.)).num(XS).text_color(DIM).tooltip(tip(KINDS[m.kind as usize].2)).child(add::label(m.kind).to_lowercase()));
        let mut text = div().placed(("text", at)).flex_1().min_w_0().text_center().label(LG).line_height(gpui::relative(1.3)).text_color(colour(m.kind)).cursor_pointer().when(off, |d| d.opacity(0.5)).child(m.stat_ref.clone())
            .on_click(cx.listener(move |this, e: &gpui::ClickEvent, _, cx| {
                let keys = e.modifiers();
                if keys.control { this.run_added(at, Action::SearchOnly, cx) } else if keys.alt { this.run_added(at, Action::Exclude, cx) } else { this.tick_added(at, cx) }
            }));
        if m.kind == AddedModKind::Rune {
            let (data, item, line, not) = (self.data.clone(), self.item.clone(), m.stat_ref.clone(), group == AddedGroupType::Not);
            text = text.tooltip(move |w, cx| tip(rune_words(runes::giving(&data, &item, &line), not))(w, cx));
        }
        row = row.child(text);
        if add::is_weighted(group) {
            row = row.child(div().flex_none().text_color(DIM).child("\u{d7}")).child(div().placed(("weight", at)).child(self.add_box(AddBox::Weight(at), "1", 38., window, cx)).tooltip(tip("Weight: this mod's value counts this many times in the sum")));
        }
        row.child(self.add_box(AddBox::Min(at), "min", 52., window, cx)).child(self.add_box(AddBox::Max(at), "max", 52., window, cx))
            .child(cross(("remove", at)).tooltip(tip("Remove")).on_click(cx.listener(move |this, _, _, cx| this.run_added(at, Action::Remove, cx))))
            .into_any_element()
    }

    pub(crate) fn tick_added(&mut self, at: usize, cx: &mut Context<Self>) {
        if let Some(m) = self.preset_mut().filters.added_mods.get_mut(at) { m.disabled = !m.disabled }
        self.changed(cx);
    }
    /// Does a line of its menu.
    pub(crate) fn run_added(&mut self, at: usize, action: Action, cx: &mut Context<Self>) {
        self.act(|p| p.run_added(at, action));
        let left: Vec<u32> = add::groups_of(&self.preset().filters).iter().map(|g| g.id).collect();
        self.adding.lines.retain(|l| left.contains(&l.0));
        self.boxes.retain(|b, _| !matches!(b, NumberBox::Add(_)));
        self.changed(cx);
    }

    fn add_box(&mut self, id: AddBox, hint: &'static str, width: f32, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let field = self.number_box(NumberBox::Add(id), hint, window, cx);
        well(field.read(cx).is_focused(window)).flex_none().w(px(width)).h(look::tall(24.)).child(field).into_any_element()
    }

    /// With the lone first group still an empty And there is nothing to show.
    fn shut_group_menu(&mut self, cx: &mut Context<Self>) {
        if self.adding.menu.is_none() && !add::is_shown(&self.preset().filters, false) { self.adding.opened = false }
        cx.notify();
    }

    fn new_group(&mut self, cx: &mut Context<Self>) {
        let f = &mut self.preset_mut().filters;
        let id = if add::is_shown(f, false) { add::add_group(f) } else { self.adding.opened = true; 0 };
        // Its types open at once: a new group is mostly for another type.
        self.adding.menu = Some(id);
        self.changed(cx);
    }

    // ---- the search line ----

    fn search_line(&mut self, group: u32) -> Option<&mut AddLine> { self.adding.lines.iter_mut().find(|l| l.0 == group).map(|l| &mut l.1) }

    fn make_line(&mut self, group: u32, hint: &'static str, window: &mut Window, cx: &mut Context<Self>) {
        if self.search_line(group).is_none() {
            let field = cx.new(|cx| Field::new(hint, window, cx).centred());
            let events = cx.subscribe_in(&field, window, move |this: &mut Panel, _, e: &FieldEvent, w, cx| match e {
                FieldEvent::Changed => this.look_up(group, cx),
                FieldEvent::Submit => if let Some(sel) = this.search_line(group).and_then(|l| l.sel) { this.pick_added(group, sel, w, cx) },
                _ => cx.notify(),
            });
            self.adding.lines.push((group, AddLine { field, _events: events, wanted: None, counts: [0; KINDS.len()], hits: vec![], heads: vec![], rows: vec![], side: None, sides: [0; 2], scroll: ScrollHandle::new(), went_by: None, sel: None, dismissed: false }));
        }
    }
    fn add_line(&mut self, group: u32, hint: &'static str, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        self.make_line(group, hint, window, cx);
        self.offer(group, window, cx);
        let (map, strip) = (self.on_map(), self.on_strip());
        let poe2 = self.data.is_poe2();
        let kit = self.kit.clone();
        let build = self.adding.known.as_ref().map_or(vec![], |k| k.build.clone());
        let l = self.search_line(group).unwrap();
        let field = l.field.clone();
        let search = field.clone();
        let blank = field.read(cx).text().is_empty();
        let typed = !field.read(cx).text().trim().is_empty();
        let open = field.read(cx).is_focused(window) && (typed || !l.dismissed && !l.hits.is_empty());
        let (kind, sel, counts, hits) = (l.kind(), l.sel, l.counts, if open { l.hits.clone() } else { vec![] });
        let (heads, rows, side, sides, scroll) = (l.heads.clone(), l.rows.clone(), live_side(l.side, l.sides), l.sides, l.scroll.clone());
        let bar = div().flex().items_center().gap(px(6.)).mt(px(2.)).px(px(6.)).h(look::tall(28.)).border_t_1().border_dashed().border_color(LINE).map(|d| if strip { d.num(MD) } else { d.label(LG) })
            .when(open, |d| d.bg(ca(0, 0.45)).border_1().border_color(GOLD_FADE))
            .child(icon('\u{2b}', px(10.)).w(px(20.)).text_color(DIM)).child(div().flex_1().min_w_0().h_full().pr(px(20.)).when(blank, |d| d.italic()).child(field));
        let mut out = div().placed(("add", group as usize)).relative().flex().flex_col()
            .when(add::groups_of(&self.preset().filters)[0].id == group, |d| d.debug_selector(|| "add-line".into()).children(super::flash::mark("add-line")))
            .on_key_down(cx.listener(move |this, e: &KeyDownEvent, _, cx| this.add_key(group, e, cx)))
            .child(bar);
        if open {
            out = out.shuts_with_its_box(&search);
            let only = self.adding.list.as_ref().is_some_and(|l| l.only());
            let all = std::iter::once(None).chain(add::chips(map, poe2).into_iter().map(Some)).filter(|_| !only);
            let mut chips: Vec<AnyElement> = all.enumerate().map(|(i, k)| {
                let n = k.map_or(counts.iter().sum(), |k| counts[k as usize]);
                div().placed(("chip", i)).px(px(7.)).py(px(1.)).border_1().border_color(LINE).label(px(12.)).text_color(DIM).cursor_pointer()
                    .when(k == kind, |d| d.border_color(GOLD).text_color(GOLD_HI)).when(n == 0, |d| d.opacity(0.4))
                    .tooltip(tip(k.map_or("Every kind, each on its own line", |k| KINDS[k as usize].2))).child(k.map_or("All", add::label))
                    .on_click(cx.listener(move |this, _, _, cx| { if let Some(l) = this.search_line(group) { l.wanted = k } this.look_up(group, cx) }))
                    .into_any_element()
            }).collect();
            if only {
                chips.extend(side_chips(sides).into_iter().enumerate().map(|(i, (s, word, ink))| div().placed(("side", i)).px(px(7.)).py(px(1.)).border_1().border_color(LINE).label(px(12.)).cursor_pointer()
                    .text_color(ink).when(s == side, |d| d.border_color(GOLD)).child(word)
                    .on_click(cx.listener(move |this, _, _, cx| this.to_side(group, s, cx))).into_any_element()));
            }
            let index = kit.add_index(map);
            let mut lines: Vec<AnyElement> = Vec::new();
            for (i, h) in hits.iter().enumerate() {
                if let Some(f) = heads.get(i).filter(|f| i == 0 || heads[i - 1] != **f) {
                    lines.push(div().when(i > 0, |d| d.mt(px(2.)).border_t_1().border_color(LINE)).pt(px(4.)).pb(px(2.)).px(px(8.)).label(px(12.)).text_color(match &**f { "Prefixes" => PREFIX, "Suffixes" => SUFFIX, _ => DIM }).child(f.clone()).into_any_element());
                }
                if h.unusual && heads.is_empty() && !(i > 0 && hits[i - 1].unusual) {
                    lines.push(div().placed("unusual").mt(px(2.)).pt(px(4.)).pb(px(2.)).px(px(8.)).border_t_1().border_color(LINE).label(px(12.)).text_color(DIM)
                        .tooltip(tip("Not a prefix or suffix on this kind of item. A unique, a corruption or an older item can have them."))
                        .child("Unusual on this item").into_any_element());
                }
                let mut line = div().placed(("hit", i)).flex().items_center().gap(px(8.)).px(px(8.)).py(px(3.)).cursor(woke_ui::cursors::ROW).body(LG).text_color(colour(h.kind))
                    .when(Some(i) == sel, |d| d.bg(ground()))
                    .on_hover(cx.listener(move |this, on: &bool, _, cx| if *on && let Some(l) = this.search_line(group) { l.sel = Some(i); cx.notify() }))
                    .on_click(cx.listener(move |this, _, w, cx| this.pick_added(group, i, w, cx)));
                let text = div().flex_1().min_w_0().when(h.unusual, |d| d.opacity(0.7));
                line = match &h.rune {
                    Some(r) => line.child(item_picture(&r.icon, 22.)).child(text.flex().flex_wrap().gap_x(px(5.)).child(self.names_item(div().placed(("rune", i)), r.rune.clone()).text_color(GOLD_HI).child(r.rune.clone())).child(format!("\u{b7} {}", r.line))),
                    None => { let e = index.entry(h); line.child(match e.grants() {
                        Some(g) => text.flex().items_center().gap(px(8.)).child(div().flex_none().w(look::tall(146.)).child(e.stat_ref.clone())).child(div().flex_1().min_w_0().body(px(12.)).line_height(look::tall(14.)).text_color(DIM).child(g)),
                        None => text.child(rows.get(i).map_or(&e.stat_ref, |r| &r.text).clone()),
                    }) }
                };
                let mine = h.rune.is_none() && !h.unusual && build.contains(&index.entry(h).stat_ref);
                lines.push(line.when(mine, |d| d.child(div().placed(("mine", i)).flex_none().tooltip(tip("In your build")).child(icon('\u{f4fc}', px(11.)).text_color(GOLD))))
                    .map(|d| match rows.get(i).and_then(|r| Some((r, r.range?))) {
                        Some((r, (a, b))) => d.child(div().flex_none().num(XS).text_color(DIM).child(span(a, b))).when(!r.tiers.is_empty(), |d| d.tooltip(tip(r.tiers.iter().map(|t| format!("T{}   {}", t.tier, span(t.min, t.max))).collect::<Vec<_>>().join("\n")))),
                        None if rows.is_empty() => d.child(div().flex_none().num(XS).text_color(DIM).child(add::label(h.kind).to_lowercase())),
                        None => d,
                    }).into_any_element());
            }
            if typed && hits.is_empty() {
                let word = kind.map_or(String::new(), |k| format!("{} ", add::label(k).to_lowercase()));
                lines.push(div().px(px(8.)).py(px(3.)).body(MD).text_color(DIM).child(format!("No {word}mod matches")).into_any_element());
            }
            out = out.child(div().mx(px(2.)).mb(px(2.)).pb(px(2.)).flex().flex_col().border_1().border_color(GOLD_FADE).bg(PANEL_SOLID)
                .when(typed || only, |d| d.child(div().flex().flex_wrap().gap(px(4.)).px(px(8.)).pt(px(4.)).pb(px(5.)).border_b_1().border_color(LINE).children(chips)))
                .map(|d| if rows.is_empty() { d.children(lines) } else {
                    let held = scroll.clone();
                    d.child(div().relative().on_scroll(move |_, _, cx| if held.max_offset().y > px(0.) { woke_ui::text_input::wheel::elsewhere(); cx.stop_propagation() }).child(div().id(("add-rows", group as usize)).max_h(px(ROWS)).overflow_y_scroll().track_scroll(&scroll).flex().flex_col().children(lines)).child(scrollbar(("add-bar", group as usize), &scroll, window, cx)))
                })
                .child(div().flex().gap(px(12.)).px(px(8.)).pt(px(3.)).border_t_1().border_color(LINE).num(XS).text_color(DIM).when(typed && !only, |d| d.child("Tab kind")).when(only, |d| d.child("Tab prefix/suffix")).child("\u{2191}\u{2193} pick").child("Enter add")));
        }
        out.into_any_element()
    }

    #[cfg(test)]
    pub(crate) fn add_words(&self, cx: &gpui::App) -> Option<String> { self.adding.lines.first().map(|l| l.1.field.read(cx).text().to_owned()) }
    #[cfg(test)]
    pub(crate) fn found_mods(&self) -> Vec<String> { let index = self.kit.add_index(self.on_map()); self.adding.lines.iter().flat_map(|l| &l.1.hits).map(|h| index.entry(h).stat_ref.clone()).collect() }
    #[cfg(test)]
    pub(crate) fn adding_known(&self) -> bool { self.adding.known.is_some() }
    #[cfg(test)]
    pub(crate) fn add_heads(&self) -> Vec<(String, usize)> {
        let mut out: Vec<(String, usize)> = vec![];
        for h in &self.adding.lines[0].1.heads { match out.last_mut().filter(|o| o.0 == **h) { Some(o) => o.1 += 1, None => out.push((h.to_string(), 1)) } }
        out
    }
    /// The empty box's list, while it has the keyboard.
    fn offer(&mut self, group: u32, window: &Window, cx: &mut Context<Self>) {
        if self.on_map() { return }
        let fields: Vec<_> = self.adding.lines.iter().map(|l| l.1.field.clone()).collect();
        if !fields.iter().any(|f| f.read(cx).is_focused(window)) {
            self.adding.asked = false;
            for (_, l) in &mut self.adding.lines { l.dismissed = false; if l.side.take().is_some() { l.went_by = None } }
            return;
        }
        if !self.adding.asked { self.adding.asked = true; self.know_offers(cx) }
        let Some(k) = self.adding.known.clone() else { return };
        let rows = || self.stats().iter().flat_map(FilterOrGroup::rows);
        let added = &self.preset().filters.added_mods;
        let have: Vec<String> = rows().map(|r| r.stat_ref.clone()).chain(added.iter().map(|m| m.stat_ref.clone())).collect();
        let picked: Vec<String> = rows().filter(|r| !r.disabled).map(|r| r.stat_ref.clone()).chain(added.iter().filter(|m| !m.disabled).map(|m| m.stat_ref.clone())).collect();
        let (kit, list) = (self.kit.clone(), self.adding.list.clone());
        let Some(l) = self.search_line(group) else { return };
        let went_by = Some((have, picked));
        if !l.field.read(cx).text().trim().is_empty() || l.went_by == went_by { return }
        l.went_by = went_by;
        let (have, picked) = l.went_by.as_ref().unwrap();
        fn all(v: &[String]) -> Vec<&str> { v.iter().map(String::as_str).collect() }
        let (have, picked) = (all(have), all(picked));
        if let Some(list) = list {
            let mut look = list.look(kit.add_index(false), &Ask { words: String::new(), kind: None, cat: list.start(), side: l.side }, &have, &picked);
            // What it has already is on its own rows.
            for s in &mut look.sections { s.rows.retain(|r| !have.contains(&&*kit.add_index(false).entry(&r.hit).stat_ref)) }
            l.show(look);
        } else {
            let (hits, from): (Vec<_>, Vec<_>) = suggest::suggest(kit.add_index(false), &k, &have, &picked).into_iter().unzip();
            (l.hits, l.heads, l.rows) = (hits, from.iter().map(|f| f.label().into()).collect(), vec![]);
        }
        l.sel = None;
    }
    /// Reads what the item can roll and the build in use, off the window's thread.
    fn know_offers(&mut self, cx: &mut Context<Self>) {
        let (kit, item) = (self.kit.clone(), self.item.clone());
        if kit.tiers.get().is_none() { self.when_tiers_are_read(Self::know_offers, cx) }
        let read = cx.background_spawn({ let item = item.clone(); async move {
            let known = kit.offers(&item);
            let list = known.popular.is_empty().then(|| Arc::new(kit.mod_list_of(&item, false, known.clone())));
            (known, list)
        } });
        cx.spawn(async move |this, cx| {
            let (known, list) = read.await;
            let _ = this.update(cx, |this, cx| {
                if !Arc::ptr_eq(&this.item, &item) { return }
                (this.adding.known, this.adding.list) = (Some(known), list);
                let mut typed = vec![];
                for (id, l) in &mut this.adding.lines { l.went_by = None; if !l.field.read(cx).text().trim().is_empty() { typed.push(*id) } }
                for id in typed { this.look_up(id, cx) }
                cx.notify();
            });
        }).detach();
    }

    /// Right after the start they are still being read: what an item can have is asked again with them.
    pub(crate) fn when_tiers_are_read(&self, then: fn(&mut Panel, &mut Context<Panel>), cx: &mut Context<Self>) {
        let (kit, item) = (self.kit.clone(), self.item.clone());
        cx.spawn(async move |this, cx| {
            for _ in 0..100 {
                cx.background_executor().timer(std::time::Duration::from_millis(200)).await;
                if kit.tiers.get().is_none() { continue }
                let _ = this.update(cx, |this, cx| if Arc::ptr_eq(&this.item, &item) { then(this, cx) });
                return;
            }
        }).detach();
    }

    fn look_up(&mut self, group: u32, cx: &mut Context<Self>) {
        let map = self.on_map();
        let gear = self.adding.gear.get_or_insert_with(|| {
            Arc::new(if map { Gear::default() } else { self.kit.gear(&self.item) })
        }).clone();
        let kit = self.kit.clone();
        let build = self.adding.known.as_ref().map_or(vec![], |k| k.build.clone());
        let list = self.adding.list.clone().filter(|l| l.only());
        let Some(l) = self.search_line(group) else { return };
        let query = l.field.read(cx).text().to_string();
        let index = kit.add_index(map);
        l.counts = index.counts(&query, &gear);
        (l.heads, l.rows) = (vec![], vec![]);
        if let Some(list) = list {
            l.show(list.look(index, &Ask { words: query, kind: None, cat: list.start(), side: l.side }, &[], &[]));
        } else {
            l.hits = index.search(&query, l.kind(), &gear, &build);
        }
        (l.went_by, l.sel) = (None, Some(0));
        cx.notify();
    }

    fn to_side(&mut self, group: u32, side: Option<char>, cx: &mut Context<Self>) {
        let Some(l) = self.search_line(group) else { return };
        // No line is pointed at any more: the new list starts at its top.
        (l.side, l.went_by, l.sel) = (side, None, None);
        if !l.field.read(cx).text().trim().is_empty() { self.look_up(group, cx) }
        cx.notify();
    }

    fn add_key(&mut self, group: u32, e: &KeyDownEvent, cx: &mut Context<Self>) {
        let chips = add::chips(self.on_map(), self.data.is_poe2());
        let only = self.adding.list.as_ref().is_some_and(|l| l.only());
        let Some(l) = self.search_line(group) else { return };
        let typed = !l.field.read(cx).text().trim().is_empty();
        if !typed && (l.dismissed || l.hits.is_empty()) { return }
        let last = l.hits.len().saturating_sub(1);
        match e.keystroke.key.as_str() {
            "down" => l.sel = Some(l.sel.map_or(0, |s| (s + 1).min(last))),
            "up" => l.sel = Some(l.sel.map_or(0, |s| s.saturating_sub(1))),
            "tab" if only => {
                let to = next_side(live_side(l.side, l.sides), l.sides, e.keystroke.modifiers.shift);
                self.to_side(group, to, cx);
            }
            "tab" if typed => {
                // Steps through the kinds that have a match.
                let live: Vec<_> = std::iter::once(None).chain(chips.into_iter().map(Some)).filter(|k| k.map_or(l.counts.iter().any(|n| *n > 0), |k| l.counts[k as usize] > 0)).collect();
                if !live.is_empty() {
                    let at = live.iter().position(|k| *k == l.kind()).unwrap_or(0);
                    let by = if e.keystroke.modifiers.shift { live.len() - 1 } else { 1 };
                    l.wanted = live[(at + by) % live.len()];
                }
                self.look_up(group, cx);
            }
            _ => return,
        }
        // Each heading is an item of the list too.
        if let Some(l) = self.search_line(group) && let Some(s) = l.sel.filter(|s| *s < l.rows.len()) {
            l.scroll.scroll_to_item(s + (0..=s).filter(|i| l.heads.get(*i).is_some_and(|h| *i == 0 || *h != l.heads[i - 1])).count());
        }
        cx.stop_propagation();
        cx.notify();
    }

    fn pick_added(&mut self, group: u32, i: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(l) = self.search_line(group) else { return };
        let Some(hit) = l.hits.get(i).cloned() else { return };
        let field = l.field.clone();
        field.update(cx, |f, cx| f.set("", cx));
        l.hits.clear();
        l.rows.clear();
        l.heads.clear();
        l.went_by = None;
        let (kit, data, item, map) = (self.kit.clone(), self.data.clone(), self.item.clone(), self.on_map());
        let gear = self.adding.gear.clone().unwrap_or_default();
        let at = kit.add_index(map).add(&data, &item, &gear, &hit, &mut self.preset_mut().filters, group);
        self.changed(cx);
        // Its number, ready to type: the most it may be where "reduced" is below zero.
        let low = self.preset().filters.added_mods.get(at).is_some_and(|m| self.data.stat_by_ref(&m.stat_ref).is_some_and(|s| s.stats().iter().any(|s| s.ref_ == m.stat_ref && s.better == woke_core::data::StatBetter::NegativeRoll && s.trade.inverted != Some(true))));
        let (of, hint) = if low { (AddBox::Max(at), "max") } else { (AddBox::Min(at), "min") };
        let field = self.number_box(NumberBox::Add(of), hint, window, cx);
        window.focus(&field.focus_handle(cx), cx);
    }

    /// Esc empties an open search line before it closes anything else.
    pub(crate) fn clear_add_line(&mut self, window: &Window, cx: &mut Context<Self>) -> bool {
        // The suggestions go first, then the box has nothing more to give up.
        if let Some((_, l)) = self.adding.lines.iter_mut().find(|(_, l)| l.field.read(cx).is_focused(window) && l.field.read(cx).text().is_empty() && !l.dismissed && !l.hits.is_empty()) {
            l.dismissed = true;
            cx.notify();
            return true;
        }
        let open = self.adding.lines.iter().map(|l| l.1.field.clone()).find(|f| f.read(cx).is_focused(window) && !f.read(cx).text().is_empty());
        if let Some(f) = &open { f.update(cx, |f, cx| f.set("", cx)); cx.notify() }
        if self.adding.menu.take().is_some() { self.shut_group_menu(cx); return true }
        open.is_some()
    }

    /// A key's character for the check, which has the keyboard. `number`: a box for numbers has it, and no use for a letter.
    /// With "Type to Search Mods" off it goes back to the game, which is where that key was meant for.
    pub fn key_typed(&mut self, c: &str, number: bool, window: &mut Window, cx: &mut Context<Self>) -> Typed {
        let listed = self.tooltip.pop == Some(Pop::Add) || self.maps.finder.is_some() || self.maps.picking.is_some();
        if !number && (listed || self.kit.player().type_adds) { return if self.type_to_add(c, window, cx) { Typed::Added } else { Typed::Nothing } }
        let plain = !c.is_empty() && c.chars().all(|c| if number { c.is_alphabetic() } else { !c.is_control() });
        // A name or a price of yours that isn't saved yet would be lost.
        let naming = number && self.listed.typed.as_ref().is_some_and(|(f, _)| f.read(cx).is_focused(window)) || self.maps.naming.is_some() || self.saving.as_ref().is_some_and(|s| s.read(cx).is_open());
        if plain && !naming && !self.kit.player().type_adds { Typed::Leaves } else { Typed::Nothing }
    }
    /// A key's character with no box in focus: a letter opens "Add a mod" with it, and the list that is open takes any.
    /// Not a digit: that is a stray flask. False: nothing was done.
    pub fn type_to_add(&mut self, c: &str, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let listed = self.tooltip.pop == Some(Pop::Add);
        if c.is_empty() || !c.chars().all(|c| if listed { !c.is_control() } else { c.is_alphabetic() }) || !self.can_type_to_add() { return false }
        if self.tooltip.pop.is_some() && !listed || self.has_list_up(cx) { return false }
        let first = add::groups_of(&self.preset().filters)[0].id;
        let field = if self.as_tooltip() {
            if !listed { self.open_adding(first, window, cx) }
            self.tooltip.finder.as_ref().map(|f| f.field.clone())
        } else if self.maps.tablet_facts.is_some() {
            if self.maps.finder.is_none() { self.open_finder(window, cx) }
            self.show_typed("add-mod", cx);
            self.maps.finder.as_ref().map(|f| f.field.clone())
        } else if self.maps.board.is_some() {
            if self.maps.picking.is_none() { self.open_picking(window, cx) }
            self.show_typed("add-mod", cx);
            self.maps.picking.as_ref().map(|p| p.field.clone())
        } else {
            self.show_typed("add-line", cx);
            self.search_line(first).map(|l| l.field.clone())
        };
        let Some(field) = field else { return false };
        // The gear's tips say it, and lie over the list.
        self.frame.shut();
        let text = format!("{}{c}", field.read(cx).text());
        field.update(cx, |f, cx| { f.set(text, cx); cx.emit(FieldEvent::Changed) });
        window.focus(&field.focus_handle(cx), cx);
        cx.notify();
        true
    }
    /// The classic look's box lies in what scrolls and folds: it is brought into sight.
    fn show_typed(&mut self, spot: &'static str, cx: &mut Context<Self>) {
        self.list_open = true;
        if self.on_strip() && !self.mods_open() { self.open_mods(true, cx) }
        super::flash::reveal(spot, self.scroll.clone());
    }
    /// A menu or a small window over the check, which the next key is for.
    fn has_list_up(&self, cx: &gpui::App) -> bool {
        let m = &self.maps;
        self.has_menu() || self.menu.is_some() || self.magic_menu.is_some() || self.cluster.is_some() || self.online.is_some() || self.adding.menu.is_some() || self.picking.class_open
            || m.kinds_open || m.reward.is_some() || m.naming.is_some() || self.parts.as_ref().is_some_and(|p| p.unit_menu.is_some()) || self.saving.as_ref().is_some_and(|s| s.read(cx).is_open())
    }
    /// Whether that works for this item: not for a Valdo's map, nor a map with no list of its own.
    pub(crate) fn can_type_to_add(&self) -> bool { self.can_add() && !self.asks_which() && (self.as_tooltip() || !self.on_strip() || !self.is_valdo() && (self.maps.board.is_some() || self.maps.tablet_facts.is_some())) }

    /// For off-screen drawing: `group:words` typed and, with `pick`, its first line taken.
    pub(crate) fn type_added(&mut self, text: &str, pick: bool, window: &mut Window, cx: &mut Context<Self>) {
        let group = add::groups_of(&self.preset().filters).last().map_or(0, |g| g.id);
        self.make_line(group, "", window, cx);
        let Some(l) = self.search_line(group) else { return };
        let field = l.field.clone();
        field.update(cx, |f, cx| f.set(SharedString::from(text.to_owned()), cx));
        window.focus(&field.focus_handle(cx), cx);
        self.look_up(group, cx);
        if pick { self.pick_added(group, 0, window, cx) }
    }
    pub(crate) fn group_step(&mut self, kind: &str, cx: &mut Context<Self>) {
        self.new_group(cx);
        let Some(id) = self.adding.menu else { return };
        if let Some(t) = GROUP_TYPES.iter().find(|t| t.1 == kind) {
            add::set_type(&mut self.preset_mut().filters, id, t.0);
            self.adding.menu = None;
        }
        self.changed(cx);
    }
}

pub(super) fn cross(id: impl Into<gpui::ElementId>) -> gpui::Stateful<gpui::Div> {
    div().placed(id).flex_none().px(px(2.)).cursor_pointer().text_color(DIM).hover(|s| s.text_color(FG)).child(icon('\u{f00d}', px(11.)))
}

fn rune_words(names: Vec<String>, not: bool) -> String {
    let head = if not { "Leaves out listings with this line from a rune or soul core." } else { "A line from a rune or soul core in the item's sockets." };
    let by = match &names[..] {
        [] => return head.into(),
        [one] => one.clone(),
        many if many.len() > 8 => format!("{} and {} more", many[..8].join(", "), many.len() - 8),
        [most @ .., last] => format!("{} and {last}", most.join(", ")),
    };
    format!("{head}\nGiven by {by}.")
}
