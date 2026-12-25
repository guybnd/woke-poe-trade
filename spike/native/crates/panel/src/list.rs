//! The mods: their heading, the tiles over them and the rows in order.
use woke_ui::places::Placed as _;
use super::{Panel, by_name::priced_tip, details::sources};
use gpui::{AnyElement, ClickEvent, Context, MouseButton, MouseDownEvent, Rgba, Window, div, prelude::*, px, relative};
use woke_price::actions::rolls::{self, RollPreset};
use woke_price::actions::{AllState, Keys, can_exclude};
use woke_price::look::order::{AffixSide, Line, SideSlots};
use woke_price::look::tiles::{self, Cell, Paint};
use woke_price::*;
use woke_ui::look;
use woke_ui::parts::choose;
use woke_ui::theme::*;
use woke_ui::widgets::{separator, tip};

fn paint(p: Paint) -> Rgba {
    c(match p {
        Paint::Plain => 0xa8884f,
        Paint::Phys | Paint::Armour => 0xc9c4ba,
        Paint::Fire => 0xe0613f,
        Paint::Cold => 0x5f9fe0,
        Paint::Lightning => 0xe8c94c,
        Paint::Ele => 0xe0a050,
        Paint::Chaos => 0xc06ad8,
        Paint::Evasion => 0x6fbf73,
        Paint::EnergyShield => 0x7fb0e8,
        Paint::Ward => 0xd9a35f,
    })
}

/// What a number tile says on hover: its range on this item, and what a click does.
fn cell_help(cell: &Cell, on: bool) -> String {
    let (name, text) = (cell.name, &cell.text);
    let max = cell.range.as_ref().map_or(String::new(), |r| if r.at_max {
        format!("{name} {text} is at its max: {}.\n", r.note)
    } else {
        format!("{name} {text}, from {} to {} on this item. Max: {}.\n", r.min, r.max, r.note)
    });
    if cell.row.is_none() { return format!("{max}{name}: nothing on this item can change it") }
    if cell.fixed && !on { return format!("{name} is the same on every copy unless a corruption, enchant or quality raised it. Click to search at least yours.") }
    let click = if on { format!("Click to stop searching {name}.") } else { format!("Click to search {name}. Searches only when you press Search.") };
    max + &click + if cell.fill.is_none() { " No bar: nothing on this item can roll it." } else { " Bar: how close its rolls came to their max." }
}

impl Panel {
    pub(crate) fn mods(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let layout = self.layout.clone();
        // A map whose numbers and mods all sit on the strip has no rows here: just the presets.
        let bare = self.on_strip() && self.stats().iter().all(|s| self.maps.owned.contains(&s.head().id));
        let unknown = self.has_unknown();
        let unread_unique = unknown && self.item.rarity == Some(woke_core::parser::item::ItemRarity::Unique);
        let rowless = self.stats().is_empty() && self.on_strip() || bare;
        if rowless && self.searches().len() > 1 {
            return div().flex().items_center().min_h(px(32.)).pb(px(4.)).border_b_1().border_color(LINE).children(self.search_tabs(cx)).into_any_element()
        }
        if rowless || (self.stats().is_empty() && !unread_unique && !self.has_lookup() && !self.can_add() && self.searches().len() < 2) { return div().into_any_element() }
        let head = self.list_head(cx);
        if !self.list_open { return div().child(head).into_any_element() }
        let rows: Vec<FilterOrGroup> = self.stats().to_vec();
        let mut list: Vec<AnyElement> = Vec::new();
        list.extend(cx.part_if_any(self, window, |t, _, cx| t.legacies(cx)));
        list.extend(cx.part_if_any(self, window, |t, w, cx| t.picker_box(w, cx)));
        for line in &layout.lines {
            match line {
                Line::Separator => list.push(separator().into_any_element()),
                Line::Heading { side, slots, empty } => list.push(self.side_head(*side, *slots, *empty, cx)),
                Line::Row { at, faded } => {
                    if let FilterOrGroup::Group(g) = &rows[*at] { list.push(self.stat_group(g, *faded, window, cx)); continue }
                    list.push(self.mod_row(rows[*at].head(), *faded, window, cx));
                    if self.details && let Some(s) = self.facts.sources.get(&rows[*at].head().id) { list.push(sources(rows[*at].head(), s, *faded)) }
                }
            }
        }
        if unknown { list.extend(self.unknown_lines()) } else if !layout.lines.iter().any(|l| matches!(l, Line::Row { .. })) && self.preset().filters.mageblood.is_none() && self.preset().filters.picker.is_none() {
            list.push(div().px(px(6.)).py(px(8.)).border_b_1().border_color(c(0x4a5568)).body(px(14.)).child("No relevant stats were found").into_any_element());
        }
        let added = self.added(window, cx);
        let foot = self.tip_line(cx);
        div().flex().flex_col()
            .child(head)
            .child(div().mx(px(-6.)).pt(px(8.)).pb(px(6.)).flex().flex_col().bg(PANEL_SOLID).border_1().border_color(CHIP_LINE).rounded(px(2.)).shadow(vec![shadow(0., 0., 0., 1., c(0), true)])
                .children(self.tiles(cx)).children(list).child(added))
            .children(foot)
            .into_any_element()
    }

    fn list_head(&self, cx: &mut Context<Self>) -> AnyElement {
        let l = &self.layout;
        let all = self.facts.all.unwrap_or(AllState::None);
        let none = all == AllState::None;
        let glyph = match all { AllState::Mixed => icon('\u{f146}', px(12.)), _ => tick_box(!none, px(12.)) };
        let hidden = l.hidden;
        let quiet = |d: gpui::Stateful<gpui::Div>| d.cursor_pointer().text_color(DIM).hover(|s| s.text_color(FG));
        div().flex().flex_wrap().items_center().gap_x(px(8.)).gap_y(px(4.)).min_h(px(32.)).pb(px(4.)).label(LG).border_b_1().border_color(LINE)
            .children(self.search_tabs(cx))
            .when(!self.stats().is_empty(), |d| d.child(quiet(div().placed("all").flex().items_center().gap(px(5.)).text_size(px(12.75)))
                .when(!none, |d| d.text_color(FG))
                .child(glyph).child("All")
                .tooltip(tip(if !none { "Untick every mod. Searches only when you press Search." } else { "Tick the mods back. Searches only when you press Search." }))
                .on_click(cx.listener(|this, _, _, cx| { this.beside_strips(|p| p.act(|p| p.toggle_all())); this.changed(cx) }))))
            .child(div().placed("fold").flex().items_center().gap(px(5.)).cursor_pointer().text_color(FG)
                .child(if l.counted > 0 && self.searches().len() > 1 { format!("{} of {}", l.ticked, l.counted) } else if l.counted > 0 { format!("Mods {} of {}", l.ticked, l.counted) } else { "No mods".into() })
                .child(icon(if self.list_open { '\u{f077}' } else { '\u{f078}' }, px(10.)).text_color(DIM))
                .on_click(cx.listener(|this, _, _, cx| { this.list_open = !this.list_open; cx.notify() })))
            .when(self.list_open && !self.facts.sources.is_empty(), |d| d.child(quiet(div().placed("details")).flex().items_center().gap(px(5.)).text_size(px(12.75))
                .when(self.details, |d| d.text_color(GOLD_HI))
                .child(icon(if self.details { '\u{f205}' } else { '\u{f204}' }, px(13.))).child("Mod details")
                .tooltip(tip("Under each total, show the mods it adds up: prefix or suffix, name, tier and what each adds. Doesn't change the search."))
                .on_click(cx.listener(|this, _, _, cx| { this.details = !this.details; cx.notify() }))))
            .children(self.roll_strip(cx))
            .when(self.list_open && hidden > 0, |d| d.child(quiet(div().placed("hidden").ml_auto().text_size(px(12.75)))
                .child(if self.hidden_too { format!("Hide {hidden}") } else { format!("+{hidden} hidden") })
                .tooltip(tip("The filters the price check keeps out of the way, such as rolls that can't vary. Click to show them faded in among the others. Doesn't change the search."))
                .on_click(cx.listener(|this, _, _, cx| { this.hidden_too = !this.hidden_too; this.changed(cx) }))))
            .into_any_element()
    }

    fn side_head(&self, side: AffixSide, slots: Option<SideSlots>, empty: Option<usize>, cx: &mut Context<Self>) -> AnyElement {
        div().flex().items_center().gap(px(6.)).pt(px(4.)).pb(px(1.)).px(px(10.)).label(XS).text_color(DIM)
            .child(side.label())
            .children(slots.map(|s| div().num(XS).opacity(0.8).child(format!("{}/{}", s.used, s.max))))
            .child(div().flex_1().h(px(1.)).bg(LINE))
            .children(empty.zip(slots).map(|(at, s)| {
                let row = self.stats()[at].head();
                let (id, on) = (row.id, !row.disabled);
                div().placed(("empty", id.0 as usize)).px(px(6.)).line_height(relative(1.35)).rounded(px(2.)).border_1().border_color(FRAME_HI).text_color(GOLD).cursor_pointer()
                    .when(!on, |d| d.border_dashed()).when(on, |d| d.bg(CHIP_ON).text_color(GOLD_HI))
                    .hover(|h| h.bg(CHIP_ON).text_color(GOLD_HI))
                    .tooltip(tip(self.empty_help(side, s.open)))
                    .child(format!("{} {} empty", if on { "\u{2713}" } else { "+" }, s.open))
                    .on_click(cx.listener(move |this, _, _, cx| this.edit(cx, |p| p.tick(id))))
            }))
            .into_any_element()
    }

    fn empty_help(&self, side: AffixSide, open: usize) -> String {
        let side = if side == AffixSide::Prefix { "prefix" } else { "suffix" };
        let what = if self.data.is_poe2() { "open" } else { "open (or crafted)" };
        format!("This item has {open} {what} {side} slot{}. Click to search for copies with room for a {side} too; click again to take that line off.", if open == 1 { "" } else { "s" })
    }

    fn tiles(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let l = &self.layout;
        if l.tiles.is_none() && l.chips.is_empty() { return None }
        let groups = l.tiles.iter().flat_map(|t| &t.groups).map(|g| {
            let in_strip = g.len() > 1;
            div().flex().flex_grow(1.).when(in_strip, |d| d.w_full())
                .children(g.iter().enumerate().map(|(i, cell)| self.tile(cell, i > 0, cx)))
        }).collect::<Vec<_>>();
        let chips = l.chips.iter().map(|at| self.chip(*at, cx)).collect::<Vec<_>>();
        Some(div().flex().flex_wrap().gap(px(4.)).mx(px(6.)).mb(px(4.)).pb(px(6.)).border_b_1().border_color(GOLD_FADE)
            .children(groups).children(chips).into_any_element())
    }

    fn tile(&self, cell: &Cell, joined: bool, cx: &mut Context<Self>) -> AnyElement {
        let row = cell.row.map(|at| self.stats()[at].head());
        let on = row.is_some_and(|r| !r.disabled);
        let id = row.map(|r| r.id);
        let (from, to) = match cell.paint[..] { [] | [Paint::Plain] => (FRAME, GOLD_HI), [one] => (paint(one), paint(one)), [first, .., last] => (paint(first), paint(last)) };
        div().placed(cell.key).relative().flex().items_center().gap(px(5.)).min_h(px(28.)).px(px(7.)).pb(px(4.))
            .bg(ca(0xffffff, 0.025)).border_1().border_color(CHIP_LINE).rounded(px(2.))
            .flex_grow(1.).when(joined, |d| d.ml(px(-1.)))
            .when(on, |d| d.border_color(GOLD_HI).bg(ACCENT_SOFT))
            .tooltip(tip(cell_help(cell, on)))
            .child(div().num(px(16.)).font_weight(gpui::FontWeight::MEDIUM).text_color(if on { GOLD_HI } else { FG }).child(cell.text.clone()))
            .child(div().num(XS).semibold().text_color(DIM).child(cell.label.to_uppercase()))
            .when_some(cell.fill.filter(|_| !cell.fixed), |d, k| d.child(
                div().absolute().left_0().right_0().bottom_0().h(px(4.)).bg(c(0x2a2114))
                    .child(div().absolute().left_0().top_0().bottom_0().w(relative(k as f32)).bg(gpui::linear_gradient(90.,
                        gpui::linear_color_stop(from, 0.), gpui::linear_color_stop(to, 1.))))
                    .child(div().absolute().top(px(-2.)).bottom_0().left(relative(k as f32)).ml(px(-2.)).w(px(2.)).bg(c(0xf4ead2)))))
            .when_some(id, |d, id| d.cursor_pointer().hover(|s| s.border_color(FRAME_HI))
                .on_click(cx.listener(move |this, e: &ClickEvent, _, cx| {
                    let keys = Keys { ctrl: e.modifiers().control, alt: e.modifiers().alt };
                    this.edit(cx, |p| p.click_tile(id, keys));
                }))
                .on_mouse_down(MouseButton::Right, cx.listener(move |this, e: &MouseDownEvent, w, cx| { this.open_menu(id, e.position, cx); w.focus(&this.menu_focus, cx) })))
            .into_any_element()
    }

    fn chip(&self, at: usize, cx: &mut Context<Self>) -> AnyElement {
        let row = self.stats()[at].head();
        let (id, on, not) = (row.id, !row.disabled, row.not && !row.disabled);
        let chip = tiles::chip(row);
        let gem = chip.item_tip.clone().filter(|_| !not);
        // What gives a left out line opens as a card, for the tooltips of its runes.
        let runes = not && self.extras.rune_names.contains_key(&id);
        let spot = std::rc::Rc::new(std::cell::Cell::new(gpui::Bounds::default()));
        div().placed(("chip", id.0 as usize)).relative().flex().items_center().gap(px(4.)).min_h(px(28.)).px(px(6.)).pb(px(4.)).num(MD)
            .bg(ca(0xffffff, 0.025)).border_1().border_color(CHIP_LINE).rounded(px(2.)).cursor_pointer().text_color(if on { GOLD_HI } else { FG })
            .when(on, |d| d.border_color(GOLD_HI).bg(ACCENT_SOFT)).when(not, |d| d.border_color(BAD_LINE).text_color(BAD_FG))
            .map(|d| if let Some(gem) = gem { d.tooltip(super::item_tip::inspect::with_menu(priced_tip(&self.data, gem, self.shop()))) } else if runes {
                let at = spot.clone();
                d.child(gpui::canvas(move |b, _, _| at.set(b), |_, _, _, _| ()).absolute().size_full())
                    .on_hover(cx.listener(move |this, on: &bool, _, cx| this.runes_hover(Some((id, spot.clone())), *on, cx)))
            } else { d.tooltip(tip(if not {
                format!("{}\nLeaves out listings with this line from a rune or soul core.\nClick or Alt + Click to search with it again.", chip.full)
            } else if on { format!("{}\nClick to stop searching for it.", chip.full) } else {
                let more = if can_exclude(row) { " Alt + Click or right-click: leave it out." } else { "" };
                format!("{}\nClick to search for it. Searches when you press Search.{more}", chip.full)
            })) })
            .when(not, |d| d.child("Not"))
            .children(self.chip_art(id, &chip))
            .when(!chip.num.is_empty(), |d| d.child(div().when(not, |d| d.line_through()).child(chip.num.clone())))
            .on_click(cx.listener(move |this, e: &ClickEvent, _, cx| {
                let keys = Keys { ctrl: e.modifiers().control, alt: e.modifiers().alt };
                this.edit(cx, |p| p.click_chip(id, keys));
            }))
            .on_mouse_down(MouseButton::Right, cx.listener(move |this, e: &MouseDownEvent, w, cx| { this.open_menu(id, e.position, cx); w.focus(&this.menu_focus, cx) }))
            .into_any_element()
    }

    /// The item's searches: its mods, Base item on gear to craft on, Bulk on a
    /// rare map, or an Expedition Logbook's areas, I to III.
    pub(crate) fn searches(&self) -> Vec<&'static str> { self.presets.presets.iter().map(|p| p.id).collect() }
    fn search_tabs(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let ids = self.searches();
        (ids.len() > 1).then(|| choose::switch_frame().children(ids.into_iter().enumerate().map(|(i, id)| {
            let (word, help) = match id {
                "filters.preset_pseudo" => ("Pseudo", "Search by its mods and totals"),
                "filters.preset_base_item" => ("Base item", "Search it as a base to craft on: this base and item level"),
                "filters.preset_bulk" => ("Bulk", "Search it as one of many: its kind and tier, not its mods"),
                area => (area, ""),
            };
            choose::switch_part(div().placed(word), i == 0, self.presets.active == id).child(word).when(!help.is_empty(), |d| d.tooltip(tip(help))).on_click(cx.listener(move |this, _, _, cx| this.switch_preset(id, cx)))
        })).into_any_element())
    }

    /// Base, Any, Near, Top and By value for every ticked mod (PoE 1).
    fn roll_strip(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.data.is_poe2() { return None }
        let stats = self.stats();
        // The Base item search is one already.
        let base = self.presets.active != "filters.preset_base_item" && !self.item.is_unidentified && woke_net::prices::lookup::is_valuable_base(&self.item);
        if !base && !rolls::can_use_presets(stats) { return None }
        let by_value = self.is_by_value();
        let now = if self.facts.base || by_value { None } else { rolls::active(stats) };
        let mut options = Vec::new();
        if base {
            options.push(segment("Base", self.facts.base).tooltip(tip("Price it as its base: base, item level, influence, quality over 20; mods off. Click again to undo."))
                .on_click(cx.listener(|this, _, _, cx| this.price_as_base(cx))));
        }
        let rolls = [
            (RollPreset::Any, "Any", "Any roll of each ticked mod. Runs the search."),
            (RollPreset::Near, "Near", "Close to this item's rolls (map stats: this roll or better). Runs the search."),
            (RollPreset::Top, "Top", "The best quarter of each ticked mod's range. Runs the search."),
        ];
        for (p, word, help) in rolls {
            if p == RollPreset::Top && !rolls::can_use_top(stats) { continue }
            options.push(segment(word, now == Some(p)).tooltip(tip(help)).on_click(cx.listener(move |this, _, _, cx| this.roll_all(p, cx))));
        }
        if self.item.rarity == Some(woke_core::parser::item::ItemRarity::Rare) {
            options.push(segment("By value", by_value).gap(px(4.)).child(div().font_family(NUM).child("\u{2248}"))
                .tooltip(tip(super::worth::BY_VALUE))
                .on_click(cx.listener(|this, _, _, cx| this.roll_by_value(cx))));
        }
        Some(div().ml_auto().child(strip(options)).into_any_element())
    }
}

fn segment(word: &'static str, on: bool) -> gpui::Stateful<gpui::Div> {
    div().placed(word).h(look::tall(22.)).flex().items_center().px(px(12.)).label(MD).cursor_pointer()
        .map(|d| if on { d.bg(vertical(c(0xe8c470), c(0xa8792a))).text_color(c(0x1a1209)) } else { d.bg(vertical(c(0x211a12), c(0x16110c))).text_color(c(0x8f897e)).hover(|s| s.text_color(c(0xe8dcc0))) }).child(word)
}
/// Joined buttons that set every ticked mod, the one they all have lit (poe-mode.css, `[data-roll-presets]`).
fn strip(options: Vec<gpui::Stateful<gpui::Div>>) -> AnyElement {
    div().flex().flex_none().h(look::tall(24.)).rounded(px(2.)).border_1().border_color(c(0x3a2c18)).bg(c(0x0f0b07)).overflow_hidden()
        .children(options.into_iter().enumerate().map(|(i, o)| o.when(i > 0, |d| d.border_l_1().border_color(c(0x2a2014))))).into_any_element()
}
