//! The mods: their heading, the tiles over them and the rows in order.
use woke_ui::parts::moves::Folds as _;
use woke_ui::places::Placed as _;
use super::{Panel, by_name::priced_tip, magic_menu::BASE_ITEM, stat_tiles::{self, Fit}};
use gpui::{AnyElement, ClickEvent, Context, MouseButton, MouseDownEvent, Rgba, Window, div, prelude::*, px, relative};
use woke_price::actions::rolls::{self, RollPreset};
use woke_price::actions::{AllState, Keys, can_exclude};
use woke_price::look::order::{AffixSide, Line, SideSlots, side_of};
use woke_price::look::tiles::{self, Cell, Paint};
use woke_price::*;
use woke_ui::look;
use woke_ui::parts::choose;
use woke_ui::theme::*;
use woke_ui::widgets::{picture, separator, tip};

fn paint(p: Paint) -> Rgba {
    c(match p {
        Paint::Plain | Paint::Armour => 0xa8884f,
        Paint::Phys => 0xc9c4ba,
        Paint::Fire => 0xe0613f,
        Paint::Cold => 0x5f9fe0,
        Paint::Lightning => 0xe8c94c,
        Paint::Ele => 0xe0a050,
        Paint::Chaos => 0xc06ad8,
        Paint::Evasion => 0x6fbf73,
        Paint::EnergyShield => 0x4fb8ee,
        Paint::Ward => 0x7fb0e8,
    })
}

/// A side's edge, its heading's word and its heading's line (Guy's pick, 25 December 2026).
#[derive(Clone, Copy)]
pub(super) struct Tones { edge: Rgba, word: Rgba, line: Rgba }
/// The same for each lord whose mods a Grip of Kulemak has.
pub(super) fn lord_tones(lord: &str) -> Option<Tones> {
    let of = |edge, word, line| Some(Tones { edge: c(edge), word: c(word), line: c(line) });
    match lord {
        "Amanamu" => of(0xc9803c, 0xe6b27c, 0x634224),
        "Kurgal" => of(0x3fa3a3, 0x84cfcf, 0x265252),
        "Ulaman" => of(0xc25a5a, 0xe39a9a, 0x603030),
        _ => None,
    }
}
/// Whose mods these are, and them, as a side's are.
pub(super) fn under_name(name: &str, tones: Option<Tones>, rows: Vec<AnyElement>) -> AnyElement {
    let head = div().flex().items_center().gap(px(6.)).pt(px(4.)).pb(px(1.)).px(px(10.)).label(XS).text_color(DIM)
        .child(div().when_some(tones, |d, t| d.text_color(t.word)).child(name.to_owned()))
        .child(div().flex_1().h(px(1.)).bg(tones.map_or(LINE, |t| t.line)));
    div().relative().flex().flex_col().child(head).children(rows)
        .children(tones.map(|t| div().absolute().left_0().top_0().bottom_0().w(px(3.)).bg(t.edge))).into_any_element()
}
fn tones(side: AffixSide) -> Option<Tones> {
    let of = |edge, word, line| Some(Tones { edge: c(edge), word: c(word), line: c(line) });
    match side {
        AffixSide::Prefix => of(0xb26cc4, 0xd3a0df, 0x573a62),
        AffixSide::Suffix => of(0x5f93d8, 0x93b9ec, 0x33496b),
        AffixSide::Both => None,
    }
}
/// A side's heading and rows, with its colour down their left.
fn edged((side, rows): (AffixSide, Vec<AnyElement>)) -> AnyElement {
    div().relative().flex().flex_col().children(rows)
        .children(tones(side).map(|t| div().absolute().left_0().top_0().bottom_0().w(px(3.)).bg(t.edge))).into_any_element()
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
        let bare = self.on_strip() && self.stats().iter().all(|s| self.maps.owned.contains(&s.head().id) || self.maps.tablet_facts.is_some() && woke_price::look::order::is_header_box(s.head()));
        let unknown = self.has_unknown();
        let unread_unique = unknown && self.item.rarity == Some(woke_core::parser::item::ItemRarity::Unique);
        let rowless = self.stats().is_empty() && self.on_strip() || bare;
        if rowless || (self.stats().is_empty() && !unread_unique && !self.has_lookup() && !self.can_add() && self.searches().len() < 2) { return div().into_any_element() }
        let own_line = (self.tab_fit == TabFit::Apart).then(|| div().flex().flex_wrap().items_center().gap(px(5.)).pt(px(6.))
            .children(self.filter_chip.clone()).child(div().ml_auto().children(self.roll_strip(false, cx))));
        // Folded, they are all there is.
        if !self.list_open {
            let line = div().flex().items_center().gap(px(8.)).h(look::tall(22.)).mx(px(-6.)).px(px(7.)).label(MD).bg(PANEL_SOLID).border_1().border_color(CHIP_LINE).rounded(px(2.));
            return div().children(own_line).pt(look::tall(6.)).child(line.children(self.tab_parts(self.tab_fit, cx))).into_any_element()
        }
        let rows: Vec<FilterOrGroup> = self.stats().to_vec();
        let mut list: Vec<AnyElement> = Vec::new();
        list.extend(cx.part_if_any(self, window, |t, _, cx| t.legacies(cx)));
        list.extend(cx.part_if_any(self, window, |t, w, cx| t.picker_box(w, cx)));
        // The prefixes and the suffixes each keep an edge of their own colour.
        let mut side: Option<(AffixSide, Vec<AnyElement>)> = None;
        for line in &layout.lines {
            let nested = matches!(line, Line::Row { at, .. } if layout.nested.contains(at));
            let of = match line {
                _ if nested => side.as_ref().map(|s| s.0),
                Line::Heading { side, .. } => Some(*side),
                Line::Row { at, .. } => match &rows[*at] { FilterOrGroup::Row(f) => side_of(f), _ => None }.filter(|_| side.is_some()),
                Line::Separator => None,
            }.filter(|s| *s != AffixSide::Both);
            if side.as_ref().map(|s| s.0) != of {
                list.extend(side.take().map(edged));
                side = of.map(|s| (s, vec![]));
            }
            let list = side.as_mut().map_or(&mut list, |s| &mut s.1);
            match line {
                Line::Separator => list.push(separator().into_any_element()),
                Line::Heading { side, slots, empty } => list.push(self.side_head(*side, *slots, *empty, cx)),
                Line::Row { at, faded } => {
                    if let FilterOrGroup::Group(g) = &rows[*at] { list.push(self.stat_group(g, *faded, window, cx)); continue }
                    let row = self.mod_row(rows[*at].head(), *faded, window, cx);
                    // Set in, on a thin line that comes down from the total.
                    list.push(if nested { div().ml(px(16.)).border_l_1().border_color(LINE_STRONG).child(row).into_any_element() } else { row });
                }
            }
        }
        list.extend(side.map(edged));
        if unknown { list.extend(self.unknown_lines()) } else if !layout.lines.iter().any(|l| matches!(l, Line::Row { .. })) && layout.chips.is_empty() && layout.tiles.is_none() && self.preset().filters.mageblood.is_none() && self.preset().filters.picker.is_none() {
            list.push(div().px(px(6.)).py(px(8.)).border_b_1().border_color(c(0x4a5568)).label(px(14.)).debug_selector(|| "no-stats".into()).child("No relevant stats were found").into_any_element());
        }
        let added = self.added(window, cx);
        let foot = self.tip_line(cx);
        let edge = |d: gpui::Div| d.absolute().left_0().flex().items_center().whitespace_nowrap().bg(PANEL_SOLID).label(px(12.));
        // It takes the reminder's place while the mouse is over the mods, and moves nothing.
        let tab = edge(div()).top_0().h(look::tall(18.)).px(self.tab_fit.gap()).gap(self.tab_fit.gap()).border_1().border_color(CHIP_LINE).rounded(px(2.))
            .opacity(0.).group_hover("mods", |s| s.opacity(1.)).children(self.tab_parts(self.tab_fit, cx));
        let told = self.reminder();
        let told = (!told.is_empty()).then(|| edge(div()).top(look::tall(1.)).left(px(4.)).h(look::tall(14.)).px(px(6.)).gap(px(8.)).text_color(DIM)
            .group_hover("mods", |s| s.opacity(0.)).children(told));
        div().flex().flex_col()
            .children(own_line)
            .child(div().group("mods").relative().pt(look::tall(9.))
                .child(div().mx(px(-6.)).pt(look::tall(8.)).pb(px(6.)).flex().flex_col().bg(PANEL_SOLID).border_1().border_color(CHIP_LINE).rounded(px(2.)).shadow(vec![shadow(0., 0., 0., 1., c(0), true)])
                    .children(self.tiles(window, cx)).children(list).child(added))
                .children(told).child(tab))
            .children(foot)
            .into_any_element()
    }

    /// What rests on the box's edge: mods left out of view, and the roll button that is
    /// on, unless the check opened with it. Both can change the price.
    pub(crate) fn reminded(&self) -> Vec<String> {
        let hidden = self.layout.hidden;
        let lit = self.roll_now().filter(|_| self.tab_fit != TabFit::Apart);
        (hidden > 0 && !self.hidden_too).then(|| format!("+{hidden} hidden")).into_iter().chain(lit.filter(|_| lit != self.opened_with()).map(Into::into)).collect()
    }
    fn reminder(&self) -> Vec<AnyElement> {
        self.reminded().into_iter().map(|word| div().children(woke_ui::places::word(|| word.clone())).when(!word.starts_with('+'), |d| d.text_color(GOLD)).child(word).into_any_element()).collect()
    }

    /// All, how many mods are ticked, the hidden ones, and the roll buttons where they fit.
    fn tab_parts(&self, fit: TabFit, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let l = &self.layout;
        let some_off = self.preset().filters.picker.as_ref().is_some_and(|p| p.kind.is_mods() && !p.disabled && !p.off.is_empty());
        let all = match self.facts.all.unwrap_or(AllState::None) { AllState::None => AllState::None, _ if some_off => AllState::Mixed, all => all };
        let none = all == AllState::None;
        let glyph = match all { AllState::Mixed => icon('\u{f146}', px(11.)), _ => tick_box(!none, px(11.)) };
        let hidden = l.hidden;
        let quiet = |d: gpui::Stateful<gpui::Div>| d.flex_none().cursor_pointer().text_color(DIM).hover(|s| s.text_color(FG));
        let mut out = vec![];
        if !self.stats().is_empty() {
            out.push(quiet(div().placed("all").flex().items_center().gap(px(5.))).when(!none, |d| d.text_color(FG)).child(glyph).child("All")
                .tooltip(tip(if !none { "Untick every mod. Searches only when you press Search." } else { "Tick the mods back. Searches only when you press Search." }))
                .on_click(cx.listener(|this, _, _, cx| { this.beside_strips(|p| p.act(|p| p.toggle_all())); this.changed(cx) })).into_any_element());
        }
        out.push(div().placed("fold").folds(self.list_open).flex().flex_none().items_center().gap(px(5.)).cursor_pointer().text_color(FG)
            .child(self.counted()).child(icon(if self.list_open { '\u{f077}' } else { '\u{f078}' }, px(9.)).text_color(DIM))
            .tooltip(tip(if self.list_open { "Fold the mods away. Doesn't change the search." } else { "Show the mods" }))
            .on_click(cx.listener(|this, _, _, cx| { this.list_open = !this.list_open; cx.notify() })).into_any_element());
        if self.list_open && hidden > 0 {
            let more = match fit { TabFit::Short | TabFit::Tight => "", _ => " hidden" };
            out.push(quiet(div().placed("hidden")).child(if self.hidden_too { format!("Hide {hidden}") } else { format!("+{hidden}{more}") })
                .tooltip(tip("Hidden filters, such as rolls that can't vary. Click to show them. Doesn't change the search."))
                .on_click(cx.listener(|this, _, _, cx| { this.hidden_too = !this.hidden_too; this.changed(cx) })).into_any_element());
        }
        if fit != TabFit::Apart { out.extend(self.roll_strip(true, cx)) }
        out
    }
    fn counted(&self) -> String {
        let (mut ticked, mut counted) = (self.layout.ticked, self.layout.counted);
        // A picker counts as one mod; one that lists its mods as lines, as each of them.
        if let Some(p) = self.preset().filters.picker.as_ref().filter(|p| p.kind.is_mods() && !p.picks.is_empty()) {
            if !p.disabled { ticked = ticked - 1 + p.searched().len() }
            counted = counted - 1 + p.picks.len();
        }
        if counted == 0 { "No mods".into() } else if self.searches().len() > 1 { format!("{ticked} of {counted}") } else { format!("Mods {ticked} of {counted}") }
    }
    /// Whether the roll buttons fit on the box's edge. Measured again only when a word on it changed.
    pub(crate) fn fit_tab(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let words = self.roll_words();
        let key = (gpui::text_scale().to_bits(), self.frame.inner().to_bits(), format!("{}{:?}{}{}{words:?}", self.counted(), self.layout.hidden, self.hidden_too, self.list_open));
        if self.tab_key.as_ref() == Some(&key) { return }
        self.tab_key = Some(key);
        self.tab_fit = TabFit::Whole;
        if words.is_empty() { return }
        let room = px(self.frame.inner() - 4.);
        self.tab_fit = [TabFit::Whole, TabFit::Short, TabFit::Tight].into_iter().find(|fit| {
            let mut tab = div().flex().whitespace_nowrap().px(fit.gap() + px(1.)).gap(fit.gap()).label(px(12.)).children(self.tab_parts(*fit, cx)).into_any_element();
            tab.layout_as_root(gpui::size(gpui::AvailableSpace::MaxContent, gpui::AvailableSpace::MaxContent), window, cx).width <= room
        }).unwrap_or(TabFit::Apart);
    }

    fn side_head(&self, side: AffixSide, slots: Option<SideSlots>, empty: Option<usize>, cx: &mut Context<Self>) -> AnyElement {
        // The rows a check makes itself are of an item that can still take a mod.
        let has_button = empty.is_some() && slots.is_some_and(|s| s.open > 0) && !self.item.is_corrupted && !self.item.is_mirrored;
        let word = if side == AffixSide::Prefix { "full-prefix" } else { "full-suffix" };
        div().flex().items_center().gap(px(6.)).pt(px(4.)).pb(px(1.)).px(px(10.)).label(XS).text_color(DIM)
            .child(div().when_some(tones(side), |d, t| d.text_color(t.word)).child(side.label()))
            .children(slots.map(|s| {
                let used = div().num(XS).child(format!("{}/{}", s.used, s.max));
                // A side with room has its own button for this.
                if has_button || !matches!(side, AffixSide::Prefix | AffixSide::Suffix) { return used.opacity(0.8).into_any_element() }
                let on = empty.is_some_and(|at| !self.stats()[at].head().disabled);
                used.placed(word).debug_selector(|| word.into()).underline().cursor_pointer().text_color(if on { GOLD_HI } else { GOLD }).hover(|s| s.text_color(GOLD_HI))
                    .tooltip(tip(self.full_help(side, s.open, on)))
                    .on_click(cx.listener(move |this, _, _, cx| this.edit(cx, |p| p.toggle_empty(side)))).into_any_element()
            }))
            .child(div().flex_1().h(px(1.)).bg(tones(side).map_or(LINE, |t| t.line)))
            .children(empty.zip(slots).filter(|_| has_button).map(|(at, s)| {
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

    /// The same where the item has no room, or can't take a mod.
    fn full_help(&self, side: AffixSide, open: usize, on: bool) -> String {
        let side = if side == AffixSide::Prefix { "prefix" } else { "suffix" };
        if on { return format!("Click to stop searching for an empty {side}.") }
        let own = if open > 0 { format!("Nothing can be added to this item any more.") } else { format!("This item has every {side} it can have.") };
        let what = if self.data.is_poe2() { "an empty" } else { "an empty (or crafted)" };
        format!("{own} Click to search for copies with {what} {side} instead.")
    }

    fn tiles(&self, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let l = &self.layout;
        if l.tiles.is_none() && l.chips.is_empty() { return None }
        let words: Vec<(String, bool)> = l.chips.iter().map(|at| {
            let chip = tiles::chip(self.stats()[*at].head());
            (if chip.kind == "Not" { format!("Not {}", chip.num) } else { chip.num }, !chip.kind.is_empty())
        }).collect();
        // The box these stand in is a line narrower on each side.
        let fit = stat_tiles::fit(l.tiles.as_ref().map_or(&[], |t| &t.groups), &words, self.frame.inner() - 2., window);
        let groups = l.tiles.iter().flat_map(|t| &t.groups).map(|g| {
            // Where they don't all fit, a weapon with three damage types has a line for its DPS.
            div().flex().flex_none().flex_grow(1.).when(g.len() > 3 && !fit.one_line, |d| d.w_full())
                .children(g.iter().enumerate().map(|(i, cell)| self.tile(cell, i > 0, fit, cx)))
        }).collect::<Vec<_>>();
        let chips = l.chips.iter().map(|at| self.chip(*at, cx)).collect::<Vec<_>>();
        Some(div().flex().flex_wrap().gap(px(stat_tiles::BETWEEN)).mx(px(6.)).mb(px(4.)).pb(px(6.)).border_b_1().border_color(GOLD_FADE)
            .children(groups).children(chips).into_any_element())
    }

    fn tile(&self, cell: &Cell, joined: bool, fit: Fit, cx: &mut Context<Self>) -> AnyElement {
        let row = cell.row.map(|at| self.stats()[at].head());
        let on = row.is_some_and(|r| !r.disabled);
        let id = row.map(|r| r.id);
        let (from, to) = match cell.paint[..] { [] | [Paint::Plain | Paint::Armour] => (FRAME, GOLD_HI), [one] => (paint(one), paint(one)), [first, .., last] => (paint(first), paint(last)) };
        div().placed(cell.key).relative().flex().items_center().gap(px(fit.gap())).min_h(px(28.)).px(px(fit.side())).pb(px(4.))
            .bg(ca(0xffffff, 0.025)).border_1().border_color(CHIP_LINE).rounded(px(2.))
            .flex_grow(1.).when(joined, |d| d.ml(px(-1.)))
            .when(on, |d| d.border_color(GOLD_HI).bg(ACCENT_SOFT))
            .tooltip(tip(cell_help(cell, on)))
            .children(stat_tiles::icon_of(cell).map(|i| div().flex_none().ml(px(-2.)).child(picture(i, stat_tiles::ICON))))
            .child(div().num(px(16.)).font_weight(gpui::FontWeight::MEDIUM).text_color(if on { GOLD_HI } else { FG }).child(cell.text.clone()))
            .when(fit.word(cell), |d| d.child(div().num(XS).semibold().text_color(DIM).child(cell.label.to_uppercase())))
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

    /// The item's searches: its mods, as a base on gear to craft on, Bulk on a
    /// chart, or an Expedition Logbook's areas, I to III.
    pub(crate) fn searches(&self) -> Vec<&'static str> { self.presets.presets.iter().map(|p| p.id).collect() }
    pub(crate) fn search_tabs(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let ids = self.searches();
        // The base search is a step of the name.
        (ids.len() > 1 && !self.has_base_search()).then(|| choose::switch_frame().children(ids.into_iter().enumerate().map(|(i, id)| {
            let (word, help) = match id {
                "filters.preset_pseudo" => ("Pseudo", "Search by its mods and totals"),
                "filters.preset_bulk" => ("Bulk", "Search it as one of many: its kind and tier, not its mods"),
                area => (area, ""),
            };
            choose::switch_part(div().placed(word), i == 0, self.presets.active == id).child(word).when(!help.is_empty(), |d| d.tooltip(tip(help))).on_click(cx.listener(move |this, _, _, cx| this.switch_preset(id, cx)))
        })).into_any_element())
    }

    /// The buttons there are to set every ticked mod, in both games.
    pub(crate) fn roll_words(&self) -> Vec<&'static str> {
        let stats = self.stats();
        // The base search is one already.
        let base = self.presets.active != BASE_ITEM && !self.item.is_unidentified && woke_net::prices::lookup::is_valuable_base(&self.item);
        if !base && !rolls::can_use_presets(stats) { return vec![] }
        [(BASE, base), (ANY, true), (NEAR, true), (TOP, rolls::can_use_top(stats)), (BY_VALUE, self.has_worth() || self.wanted_mods().is_some())].into_iter().filter(|w| w.1).map(|w| w.0).collect()
    }
    /// The one that is on.
    pub(crate) fn roll_now(&self) -> Option<&'static str> {
        if self.facts.base { return Some(BASE) }
        if self.is_by_value() { return Some(BY_VALUE) }
        rolls::active(self.stats()).map(|p| match p { RollPreset::Any => ANY, RollPreset::Near => NEAR, RollPreset::Top => TOP })
    }
    /// Base, Any, Near, Top and By value for every ticked mod.
    fn roll_strip(&self, on_edge: bool, cx: &mut Context<Self>) -> Option<AnyElement> {
        let now = self.roll_now();
        let options: Vec<_> = self.roll_words().into_iter().map(|word| {
            let help = match word {
                BASE => "Price it as its base: base, item level, influence, quality over 20; mods off. Click again to undo.",
                ANY => "Any roll of each ticked mod. Runs the search.",
                NEAR => "Close to this item's rolls (map stats: this roll or better). Runs the search.",
                TOP => "The best quarter of each ticked mod's range. Runs the search.",
                _ if self.has_worth() => super::worth::BY_VALUE,
                _ => super::worth::BY_WANTED,
            };
            segment(word, now == Some(word), on_edge).when(word == BY_VALUE, |d| d.gap(px(4.)).child(div().font_family(NUM).child("\u{2248}"))).tooltip(tip(help))
                .on_click(cx.listener(move |this, _, _, cx| match word {
                    BASE => this.price_as_base(cx),
                    ANY => this.roll_all(RollPreset::Any, cx),
                    NEAR => this.roll_all(RollPreset::Near, cx),
                    TOP => this.roll_all(RollPreset::Top, cx),
                    _ => this.roll_by_value(cx),
                }))
        }).collect();
        (!options.is_empty()).then(|| strip(options, on_edge))
    }
}

/// How the roll buttons fit on the mod box's edge: beside "+1 hidden", beside "+1", the same closer together, or not, and then on their own line.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub(crate) enum TabFit { #[default] Whole, Short, Tight, Apart }
impl TabFit {
    fn gap(self) -> gpui::Pixels { px(if self == TabFit::Tight { 3. } else { 7. }) }
}

const BASE: &str = "Base";
const ANY: &str = "Any";
const NEAR: &str = "Near";
const TOP: &str = "Top";
const BY_VALUE: &str = "By value";

fn segment(word: &'static str, on: bool, on_edge: bool) -> gpui::Stateful<gpui::Div> {
    let d = div().placed(gpui::SharedString::from(format!("all-{word}"))).flex().items_center().cursor_pointer();
    if on_edge { d.h(look::tall(16.)).px(px(6.)) } else { d.h(look::tall(22.)).px(px(8.)).label(MD) }
        .map(|d| if on { d.bg(vertical(c(0xe8c470), c(0xa8792a))).text_color(c(0x1a1209)) } else { d.when(!on_edge, |d| d.bg(vertical(c(0x211a12), c(0x16110c)))).text_color(c(0x8f897e)).hover(|s| s.text_color(c(0xe8dcc0))) }).child(word)
}
/// Joined buttons that set every ticked mod, the one they all have lit (poe-mode.css, `[data-roll-presets]`).
fn strip(options: Vec<gpui::Stateful<gpui::Div>>, on_edge: bool) -> AnyElement {
    div().flex().flex_none().when(!on_edge, |d| d.h(look::tall(24.)).rounded(px(2.)).border_1().border_color(c(0x3a2c18)).bg(c(0x0f0b07)).overflow_hidden())
        .children(options.into_iter().enumerate().map(|(i, o)| o.when(i > 0, |d| d.border_l_1().border_color(c(0x2a2014))))).into_any_element()
}
