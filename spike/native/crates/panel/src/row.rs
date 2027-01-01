//! One mod: a tooltip line, and once ticked a framed row with its min and max.
use woke_ui::places::{self, Placed as _};
use super::edits::Fact;
use super::numbers::{End2, NumberBox};
use super::by_name::priced_tip;
use super::item_tip::inspect::{kept_by, with_menu};
use super::item_tip::named::Shop;
use super::{Drag, Panel};
use gpui::{AnyElement, ClickEvent, Context, HighlightStyle, MouseButton, MouseDownEvent, MouseMoveEvent, Rgba, StyledText, Window, div, prelude::*, px, relative};
use woke_core::parser::mods::Eldritch;
use woke_price::actions::{self, Fracture, Keys};
use woke_price::actions::rolls::{self, RollPreset};
use woke_price::look::kind::{self, Kind};
use woke_price::look::order::Line;
use woke_price::look::slider::{self, End};
use woke_price::look::text::{self, Part, Word};
use woke_price::*;
use woke_ui::look;
use woke_ui::theme::*;
use woke_ui::text_input::show_number;
use woke_ui::widgets::{chip, item_picture, picture, tip};

pub fn kind_colour(k: Kind) -> Rgba {
    match k {
        Kind::Local => NORMAL,
        Kind::Pseudo => MOD_PSEUDO,
        Kind::Enchant => MOD_ENCHANT,
        Kind::Implicit | Kind::Explicit => MAGIC,
        Kind::Crafted => MOD_CRAFTED,
        Kind::Fractured => MOD_FRACTURED,
        Kind::Scourge => MOD_SCOURGE,
        Kind::Foulborn => MOD_FOULBORN,
        Kind::Vestigial => MOD_VESTIGIAL,
        Kind::Desecrated => MOD_DESECRATED,
        Kind::Cultivated => MOD_CULTIVATED,
    }
}

pub(crate) fn word_colour(w: Word) -> Rgba {
    c(match w {
        Word::Fire => 0xe05a3a,
        Word::Cold => 0x5aa8e8,
        Word::Lightning => 0xe8c84a,
        Word::Chaos => 0xc060c8,
        Word::Physical => 0xc8c0b0,
        Word::Life => 0xe0605a,
        Word::Mana => 0x6e8ef0,
        Word::EnergyShield => 0x78c8d0,
        Word::Poison => 0x7cc060,
        Word::Bleed => 0xd0584a,
    })
}

/// A line of mod text in its colours, wrapping as one text.
pub fn coloured(parts: &[(String, Part)], top: bool) -> StyledText {
    let mut line = String::new();
    let mut runs = Vec::new();
    for (text, part) in parts {
        let from = line.len();
        line.push_str(text);
        let colour = match part {
            Part::Word(w) => word_colour(*w),
            Part::Range => FAINT,
            Part::Roll if top => GOLD_HI,
            _ => continue,
        };
        runs.push((from..line.len(), HighlightStyle { color: Some(colour.into()), ..Default::default() }));
    }
    StyledText::new(line).with_highlights(runs)
}

/// The altar's glyph and a pip for each tier up to Perfect.
fn eldritch(m: &kind::EldritchMark) -> AnyElement {
    let ink = if m.source == Eldritch::Exarch { c(0xe8743a) } else { c(0x4fc2b0) };
    let glyph = match m.source {
        Eldritch::Exarch => icon('\u{f005}', px(10.)).text_color(ink),
        Eldritch::Eater => div().size(px(10.)).rounded_full().border(px(3.)).border_color(ink),
    };
    div().flex().items_center().gap(px(4.)).child(glyph)
        .child(div().flex().gap(px(2.)).children((1..=6).map(|i| div().size(px(5.)).rounded(px(1.)).bg(if i <= m.rank { ink } else { c(0x2a2218) }))))
        .into_any_element()
}

/// The item a row's own words name: a skill's or a mercenary's gem.
pub(crate) fn named_item(f: &StatFilter) -> Option<String> {
    f.mercenary.as_ref().filter(|m| m.icon.is_some()).map(|_| f.text.clone()).or_else(|| f.item_tip.clone())
}

/// What letting go makes the row under it. `framed`: a ticked row, whose boxes stand where the sign would.
fn sweep_mark(to: bool, framed: bool) -> gpui::Div {
    let edge = if to { GOLD } else { Rgba { a: 0.7, ..DIM } };
    div().absolute().inset_0().flex().items_center().justify_end().pr(px(6.)).rounded(px(4.)).border_1().border_color(edge)
        .when(to, |d| d.bg(Rgba { a: 0.12, ..GOLD })).label(XS).bold().text_color(if to { GOLD_HI } else { DIM })
        .when(!framed, |d| d.child(if to { icon('\u{f00c}', XS) } else { div().child("\u{2013}") }))
}

/// What the Fractured chip searches now, and what a click makes of it.
pub(crate) fn fracture_help(at: Fracture) -> &'static str {
    match at {
        Fracture::Only => "Only with this mod fractured\n[[Click]] for any copy",
        Fracture::Any => "Fractured or not\n[[Click]] to leave out fractured items",
        Fracture::Not => "No fractured items\n[[Click]] for only fractured ones",
    }
}

impl Panel {
    pub(crate) fn shop(&self) -> Option<Shop> {
        Some(Shop { market: self.market.clone()?, league: self.preset().filters.trade.league.clone(), unit: self.kit.unit() })
    }
    /// What hovering a row's words shows: a skill's or a mercenary's gem. The mod's tiers open from its tier alone.
    pub(crate) fn words_on_hover(&self, d: gpui::Stateful<gpui::Div>, f: &StatFilter, or: Option<gpui::SharedString>) -> gpui::Stateful<gpui::Div> {
        match named_item(f) { Some(gem) => d.tooltip(kept_by(self.tip_keeps(), with_menu(priced_tip(&self.data, gem, self.shop())))), None => match or { Some(t) => d.tooltip(tip(t)), None => d } }
    }
    /// On the item itself Alt shows its details, so there a tooltip stays only once it is clicked.
    pub(crate) fn tip_keeps(&self) -> gpui::TipKeeps { if self.as_tooltip() { gpui::TipKeeps::Click } else { gpui::TipKeeps::Alt } }
    /// "Grants Skill: Level 18 Malice": the skill at that level.
    pub(crate) fn skill_on_hover(&self, d: gpui::Stateful<gpui::Div>, line: &str) -> gpui::Stateful<gpui::Div> {
        use super::item_tip::{here, inspect};
        let (line, own, poe2) = (line.to_owned(), self.item.raw_text.lines().map(String::from).collect::<Vec<_>>(), self.data.is_poe2());
        let plain = priced_tip(&self.data, woke_price::look::tooltip::skill_name(&line), self.shop());
        d.tooltip(kept_by(self.tip_keeps(), with_menu(move |w, cx| match here::granted_on(&line, &own, poe2).and_then(|g| here::skill_view(&g, w, cx)) { Some(v) => inspect::wrap(v, poe2, cx), None => plain(w, cx) })))
    }
    /// A row's words on one line, cut at its end, with the numbers in their own font.
    pub(crate) fn mod_line(&self, f: &StatFilter) -> AnyElement {
        let shown = text::row_text(f).replace('\n', " ");
        let parts = text::line(&shown, f.roll.as_ref().map(|r| r.value), text::roll_pair(f), None, self.data.is_poe2());
        let Some(end) = parts.iter().rposition(|p| p.1 == Part::Roll) else { return div().truncate().child(coloured(&parts, false)).into_any_element() };
        div().flex().items_baseline().min_w_0().overflow_hidden().whitespace_nowrap()
            .children(parts[..=end].iter().enumerate().map(|(i, p)| div().map(|d| if i == end { d.min_w_0().truncate() } else { d.flex_none() }).when(p.1 == Part::Roll, |d| d.font_family(NUM).semibold()).child(p.0.clone())))
            .child(div().flex_1().min_w_0().truncate().child(coloured(&parts[end + 1..], false))).into_any_element()
    }
    pub(crate) fn mod_text(&self, f: &StatFilter) -> StyledText {
        let ranges = text::line_ranges(f, &self.item);
        let shown = text::row_text(f);
        let parts = text::line(&shown, f.roll.as_ref().map(|r| r.value), text::roll_pair(f), ranges.as_ref(), self.data.is_poe2());
        coloured(&parts, ranges.is_some_and(|r| r.top))
    }

    /// At a total's left: what it is, and the way to its mods.
    fn pseudo_mark(&self, f: &StatFilter, open: Option<bool>, cx: &mut Context<Self>) -> AnyElement {
        let (id, n) = (f.id, f.sources.len());
        let d = div().placed(("unfold", id.0 as usize)).debug_selector(|| format!("unfold-{}", id.0)).flex_none().whitespace_nowrap().num(XS).text_color(DIM);
        let what = if n == 1 { "A pseudo total, from one mod".to_owned() } else { format!("A pseudo total: {n} mods added up") };
        let Some(open) = open else { return d.tooltip(tip(what)).child("Pseudo").into_any_element() };
        let (it, them) = if n == 1 { ("mod", "it") } else { ("mods", "them") };
        // The gold arrow without the line round it: it's a quiet word, no button.
        d.cursor(woke_ui::cursors::ROW).hover(|s| s.text_color(GOLD_HI))
            .tooltip(tip(if open { format!("Fold its {it} back into this total") } else { format!("{what}\n[[Click]] to show {them}") }))
            .on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); if !this.sweeping() { this.toggle_unfold(id, cx) } }))
            .child(woke_ui::parts::bits::dotted("Pseudo")).into_any_element()
    }

    /// What stands at the row's left: the tier, and on a total also that it is one, which opens it.
    pub(crate) fn tier_mark(&self, f: &StatFilter, fact: &Fact, cx: &mut Context<Self>) -> AnyElement {
        // Away from the other implicits, one says that it is one.
        if fact.nested && kind::section(f) == kind::Section::Implicit && kind::tier(f).is_empty() { return div().flex_none().whitespace_nowrap().num(XS).text_color(FAINT).child("Implicit").into_any_element() }
        if !actions::is_total(f) { return self.mod_tier(f) }
        let pseudo = self.pseudo_mark(f, fact.unfolded, cx);
        // The tiers of several mods stand on the mods.
        if f.sources.len() > 1 || (kind::tier(f).is_empty() && kind::eldritch_mark(f).is_none()) { return pseudo }
        // With big text one over the other, or a ticked row's words have no room beside them.
        div().flex().flex_none().map(|d| if !f.disabled && look::widened() > 1.2 { d.flex_col().items_start() } else { d.items_center().gap(px(5.)) }).child(pseudo).child(self.mod_tier(f)).into_any_element()
    }
    fn mod_tier(&self, f: &StatFilter) -> AnyElement {
        let d = self.tiers_on_hover(div().placed(("tier", f.id.0 as usize)), f).flex_none().min_w(px(20.)).whitespace_nowrap().num(XS).semibold().text_color(FAINT);
        let t = kind::tier(f);
        let d = d.relative().when(!t.is_empty(), |d| d.children(super::flash::mark("mod-tiers")));
        let top = kind::is_top_tier(&t);
        if let Some(m) = kind::eldritch_mark(f) { return d.child(eldritch(&m)).into_any_element() }
        d.when(top, |d| d.text_color(GOLD_HI)).child(if t.is_empty() { kind::mod_count(f) } else { t }).into_any_element()
    }

    /// "Q20": a catalyst raised this line.
    fn quality_tag(&self, f: &StatFilter, fact: &Fact, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (q, on) = fact.quality?;
        Some(div().placed(("q", f.id.0 as usize)).flex_none().num(XS).px(px(4.)).rounded(px(2.)).border_1().cursor_pointer()
            .border_color(if on { MAGIC } else { CHIP_LINE }).text_color(if on { MAGIC } else { DIM })
            .tooltip(tip(if on { "Only items with this catalyst quality or more\n[[Click]] to search any quality" } else { "A catalyst raised this line\n[[Click]] to only find items with the same catalyst quality" }))
            .on_click(cx.listener(|this, _, _, cx| { cx.stop_propagation(); this.edit(cx, |p| p.toggle_catalyst()) }))
            .child(format!("Q{q}")).into_any_element())
    }

    /// The picture before the text.
    fn lead(&self, f: &StatFilter, look: &kind::Look) -> Option<AnyElement> {
        if let Some(file) = look.icon { return Some(picture(file, 18.)) }
        kind::orb_of(look.kind, look.corrupted).map(|orb| self.gave(orb, f.id.0.to_string(), 18.))
    }

    pub(crate) fn click_row(&mut self, id: RowId, e: &ClickEvent, cx: &mut Context<Self>) {
        // The end of a sweep isn't a click.
        if self.sweeping() { return }
        self.click(id, Keys { ctrl: e.modifiers().control, alt: e.modifiers().alt }, cx);
    }

    /// The button went down on this row.
    pub(crate) fn start_sweep(&mut self, id: RowId) { self.drag = self.row(id).map(|f| Drag::Paint { first: id, last: id, on: f.disabled }) }
    /// The held mouse is over this row: the sweep reaches to it, back or forth. Nothing changes before the button is up.
    pub(crate) fn sweep(&mut self, id: RowId, e: &MouseMoveEvent, cx: &mut Context<Self>) {
        let Some(Drag::Paint { last, .. }) = &mut self.drag else { return };
        // It was let go where the window didn't see it.
        if e.pressed_button != Some(MouseButton::Left) { self.drag = None; return cx.notify() }
        if *last != id { *last = id; cx.notify() }
    }
    /// The held mouse went from one row to another.
    pub(crate) fn sweeping(&self) -> bool { matches!(self.drag, Some(Drag::Paint { first, last, .. }) if first != last) }
    /// The rows a sweep can cover, from the top down. A group takes no part in it.
    pub(crate) fn sweepable(&self) -> Vec<RowId> {
        if self.as_tooltip() { return self.tip_rows() }
        self.layout.lines.iter().filter_map(|l| match l {
            Line::Row { at, .. } => match self.stats().get(*at)? { FilterOrGroup::Row(f) => Some(f.id), _ => None },
            _ => None,
        }).collect()
    }
    /// The button is held since the `from`th row and the mouse is over the `to`th.
    pub(crate) fn hold_sweep(&mut self, from: usize, to: usize) {
        let rows = self.sweepable();
        let (Some(&first), Some(&last)) = (rows.get(from), rows.get(to)) else { return };
        self.drag = self.row(first).map(|r| Drag::Paint { first, last, on: r.disabled });
    }
    /// The rows this sweep covers.
    fn swept(&self) -> Vec<RowId> {
        let Some(Drag::Paint { first, last, .. }) = &self.drag else { return vec![] };
        if first == last { return vec![] }
        let rows = self.sweepable();
        let at = |id: &RowId| rows.iter().position(|r| r == id);
        match (at(first), at(last)) { (Some(a), Some(b)) => rows[a.min(b)..=a.max(b)].to_vec(), _ => vec![] }
    }
    /// What letting go makes this row: ticked or not. None for a row the sweep doesn't cover.
    pub(crate) fn will_be(&self, id: RowId) -> Option<bool> {
        let Some(Drag::Paint { on, .. }) = &self.drag else { return None };
        self.swept().contains(&id).then_some(*on)
    }
    /// The button is up: each row the sweep covers becomes what it was marked with.
    pub(crate) fn finish_sweep(&mut self, cx: &mut Context<Self>) {
        let Some(Drag::Paint { on, .. }) = &self.drag else { return };
        let (on, rows) = (*on, self.swept());
        self.drag = None;
        if rows.is_empty() { return }
        // One at a time: a total takes its parts along.
        self.edit(cx, |p| for id in rows { if p.row(id).is_some_and(|r| r.disabled == on) { p.tick(id) } });
    }

    pub(crate) fn mod_row(&mut self, f: &StatFilter, faded: bool, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        cx.part(self, window, |this, window, cx| this.mod_row_drawn(f, faded, window, cx))
    }
    fn mod_row_drawn(&mut self, f: &StatFilter, faded: bool, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let id = f.id;
        let on = !f.disabled;
        let fact = self.facts.of(id);
        let row = div().placed(("row", id.0 as usize)).debug_selector(|| format!("row-{}", id.0))
            .when(self.filters_here(id), |d| d.shadow(vec![shadow(2., 0., 0., 0., INFO, true)]))
            .when(faded, |d| d.opacity(0.5))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, e: &MouseDownEvent, _, _| if !e.modifiers.modified() { this.drag = Some(Drag::Paint { first: id, last: id, on: !on }) }))
            .on_mouse_down(MouseButton::Right, cx.listener(move |this, e: &MouseDownEvent, w, cx| {
                this.open_menu(id, e.position, cx);
                w.focus(&this.menu_focus, cx);
            }))
            .on_mouse_move(cx.listener(move |this, e, _, cx| this.sweep(id, e, cx)));
        // Laid over the row, so nothing moves under the mouse.
        let row = match self.will_be(id) {
            Some(to) => row.relative().when(!to, |d| d.opacity(0.6)).child(sweep_mark(to, on).children(places::word(|| if to { "will select" } else { "will deselect" }))),
            None => row,
        };
        if on { self.ticked(row, f, &fact, window, cx) } else { self.line(row, f, &fact, cx) }
    }

    fn fracture_chip(&self, id: RowId, at: Fracture, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        chip(("frac", id.0 as usize), at == Fracture::Only).h(look::tall(20.)).px(px(7.)).when(at == Fracture::Any, |d| d.line_through())
            .when(at == Fracture::Not, |d| d.text_color(BAD_FG).border_color(BAD_LINE))
            .child(if at == Fracture::Not { "not fractured" } else { "fractured" }).tooltip(tip(fracture_help(at)))
            .on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.edit(cx, |p| p.turn_fracture(id)) }))
    }

    fn line(&self, row: gpui::Stateful<gpui::Div>, f: &StatFilter, fact: &Fact, cx: &mut Context<Self>) -> AnyElement {
        let (id, look) = (f.id, kind::look(f));
        // The text stands in the middle until it needs the room beside the tier, and wraps only when the whole row is too short.
        let words = self.words_on_hover(div().placed(("words", id.0 as usize)), f, None).flex().min_w_0().items_center().gap(px(6.)).label(LG).line_height(relative(1.35)).text_center().text_color(kind_colour(if actions::is_total(f) { kind::Kind::Pseudo } else { look.kind }))
            .children(self.lead(f, &look)).children(gem_icon(f))
            .when(f.not, |d| d.child(not_tag()))
            .child(div().min_w_0().child(self.mod_text(f)).children(places::word(|| text::row_text(f))))
            .children(ring_spot(f));
        let tier = fact.nested || actions::is_total(f) || kind::eldritch_mark(f).is_some() || !kind::tier(f).is_empty() || !kind::mod_count(f).is_empty();
        row.flex().items_center().mx(px(6.)).py(px(3.)).px(px(2.)).rounded(px(2.)).cursor_pointer()
            .hover(|s| s.bg(ACCENT_SOFT).opacity(1.))
            .on_click(cx.listener(move |this, e, _, cx| this.click_row(id, e, cx)))
            .child(div().flex_1().flex().when(tier, |d| d.pl(px(4.)).pr(px(6.)).child(self.tier_mark(f, fact, cx))))
            .child(div().flex().min_w_0().items_center().gap(px(6.)).child(words).children(self.quality_tag(f, fact, cx)))
            // It goes for the whole item, whether this mod is ticked or not.
            .child(div().flex_1().flex().justify_end().children(fact.fractured.filter(|at| *at == Fracture::Not).map(|at| self.fracture_chip(id, at, cx))))
            .child(woke_ui::cursors::lens_with_ctrl())
            .into_any_element()
    }

    fn ticked(&mut self, row: gpui::Stateful<gpui::Div>, f: &StatFilter, fact: &Fact, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let (id, look) = (f.id, kind::look(f));
        // An empty place's choice is its side: how many is still a number.
        let boxes = f.roll.is_some() && (f.option.is_none() || woke_price::look::order::is_empty_row(f)) && f.oils.is_empty();
        let mut ends = div().group("boxes").relative().flex().flex_none().gap(px(1.));
        if boxes {
            for (end, hint) in [(End2::Min, "min"), (End2::Max, "max")] {
                let b = self.box_of(NumberBox::Row(id, end), hint, GOLD_HI, window, cx);
                ends = ends.child(woke_ui::text_input::well(false).cursor(woke_ui::cursors::NUMBER).placed((hint, id.0 as usize)).tooltip(tip(Self::box_help(f, end == End2::Min))).w(look::tall(48.)).h(look::tall(24.)).flex().items_center().num(MD).semibold().child(b.w_full()));
            }
            ends = ends.children(self.empty_boxes(f, cx));
        }
        let bar = (!f.not).then(|| self.roll_bar(f, cx)).flatten();
        let pick = (!f.not).then(|| self.roll_pick(f, cx)).flatten();
        let fractured = fact.fractured.map(|at| self.fracture_chip(id, at, cx));
        let past = slider_note(f);
        // Why it isn't listed by itself.
        let help = match f.hidden { Some(why) => format!("{}. Not listed by itself: {}", look.label, hidden_reason(why)), None => look.label.clone() };
        let choice = self.support_choice(f, cx);
        let more = choice.is_some() || bar.is_some() || pick.is_some() || fractured.is_some();
        row.mx(px(6.)).my(px(2.)).pl(px(4.)).pr(px(8.)).py(px(6.)).flex().flex_col().border_1().border_color(FRAME).rounded(px(2.))
            .bg(vertical(ca(0xd4a64a, 0.10), ca(0xd4a64a, 0.04))).shadow(bevel_shadow())
            .child(div().flex().items_start()
                .child(div().flex_1().flex().pt(px(3.)).child(self.tier_mark(f, fact, cx)))
                .child(div().placed("text").flex().min_w_0().justify_center().items_start().gap(px(5.)).px(px(4.)).label(LG).line_height(relative(1.3)).text_center()
                    .text_color(kind_colour(if actions::is_total(f) { kind::Kind::Pseudo } else { look.kind })).cursor_pointer().map(|d| self.words_on_hover(d, f, Some(help.into())))
                    .on_click(cx.listener(move |this, e, _, cx| this.click_row(id, e, cx)))
                    .children(self.lead(f, &look)).children(gem_icon(f))
                    .when(f.not, |d| d.child(not_tag()))
                    .child(div().min_w_0().child(self.mod_text(f)).children(places::word(|| text::row_text(f))))
                    .children(ring_spot(f)))
                .child(div().flex_1().flex().justify_end().items_center().gap(px(4.))
                    .children(boxes.then(|| self.compared_at(f)).flatten())
                    .children(boxes.then(|| self.worth_tag(f)).flatten())
                    .children(self.quality_tag(f, fact, cx))
                    .children(if boxes { Self::roll_signs(f, fact.quality.is_some()) } else { vec![] })
                    .children(self.oil_price(f)).child(ends)))
            .when(more, |d| d.child(div().flex().items_center().gap(px(8.)).mt(px(4.)).pl(px(20.)).children(fractured).children(choice)
                .child(match bar { Some(bar) => bar, None => div().flex_1().into_any_element() }).children(pick)))
            .children(f.reminder_text.as_ref().map(|t| div().placed("reminder").ml(px(20.)).body(MD).italic().text_color(DIM).truncate().tooltip(tip(t.clone())).child(t.clone())))
            .children(past.map(|t| div().ml(px(20.)).body(MD).text_color(MAGIC).child(t)))
            .child(woke_ui::cursors::lens_with_ctrl())
            .into_any_element()
    }

    /// Any, Mine or Top for one row. Doesn't search.
    pub(crate) fn roll_pick(&self, f: &StatFilter, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !rolls::can_pick(f) { return None }
        let (id, now) = (f.id, rolls::picked(f));
        let options = [
            (RollPreset::Any, "Any", "Any roll: from the bottom of this range up"),
            (RollPreset::Near, "Mine", "Close to this item's roll: a tight window around it"),
            (RollPreset::Top, "Top", "Top rolls: the best quarter of this range"),
        ];
        Some(div().flex().flex_none().min_w(px(97.)).border_1().border_color(FRAME).rounded(px(2.)).overflow_hidden().label(MD).line_height(px(16.)).text_color(GOLD)
            .children(options.into_iter().enumerate().map(|(i, (p, word, help))| div().placed(word).flex_1().px(px(2.)).text_center().cursor_pointer()
                .when(i > 0, |d| d.border_l_1().border_color(LINE_SOFT)).hover(|s| s.text_color(GOLD_HI))
                .when(now == Some(p), |d| d.bg(ACCENT_SOFT).text_color(GOLD_HI)).tooltip(tip(help)).child(word)
                .on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.roll_one(id, p, cx) })))).into_any_element())
    }
}

/// A mercenary's skill, before its name.
pub(crate) fn gem_icon(f: &StatFilter) -> Option<AnyElement> {
    Some(item_picture(f.mercenary.as_ref()?.icon.as_ref()?, 18.))
}

/// The search reaches past what the mod rolls without a catalyst.
fn slider_note(f: &StatFilter) -> Option<String> {
    let r = f.roll.as_ref()?;
    let (end, plain) = (slider::only_catalysed(r)?, r.plain?);
    Some(match end {
        End::Min => format!("Above {}: only catalysed items match.", show_number(plain.max)),
        End::Max => format!("Below {}: only catalysed items match.", show_number(plain.min)),
    })
}

pub(crate) fn hidden_reason(key: &'static str) -> &'static str {
    match key {
        "filters.hide_const_roll" => "Roll is not variable",
        "filters.hide_ele_dps" => "Elemental damage is not the main source of DPS",
        "filters.hide_phys_dps" => "Physical damage is not the main source of DPS",
        "filters.hide_ele_res" => "Filtering by exact Elemental Resistance unreasonably increases the price",
        "filters.hide_crafted_chaos" => "Crafted Chaos Resistance without Explicit mod has no value",
        "filters.hide_anointment" => "Buyer will likely change anointment",
        "filters.hide_for_crafting" => "Select only if price-checking as base item for crafting",
        "filters.hide_empty_mod" => "Select only if item has 6 modifiers (1 of which is crafted) or if it has 5 modifiers",
        "filters.hide_greedy" => "This room hardly changes a Chronicle's price",
        other => other,
    }
}

fn not_tag() -> gpui::Div {
    div().flex_none().num(XS).px(px(4.)).border_1().border_color(BAD_LINE).rounded(px(2.)).text_color(BAD_FG).child("Not")
}

/// How far a cluster jewel's notable is, and its place on the ring.
fn ring_spot(f: &StatFilter) -> Option<AnyElement> {
    let ((points, side), (index, slots)) = (f.cluster_spot?, f.cluster_ring?);
    let place = side.map_or("", |s| match s {
        Side::Front => "Front: the nearest notable. ", Side::Middle => "Middle: between the nearest and the farthest notable. ", Side::Back => "Back: the farthest notable. ",
    });
    Some(super::item_tip::spot_box(&woke_price::filters::pseudo::cluster::ClusterSpot { points, side, index, slots }).h(look::tall(18.)).label(XS).child(format!("{points} pts"))
        .placed(("spot", f.id.0 as usize)).tooltip(tip(format!("{place}{points} passives to reach it in PoB, entry included. Grey dot: the entry."))).into_any_element())
}
