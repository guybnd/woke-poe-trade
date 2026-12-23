//! One mod: a tooltip line, and once ticked a framed row with its min and max.
use super::edits::Fact;
use super::numbers::{End2, NumberBox};
use super::{Drag, Panel};
use gpui::{AnyElement, ClickEvent, Context, HighlightStyle, MouseButton, MouseDownEvent, MouseMoveEvent, Rgba, StyledText, Window, div, prelude::*, px, relative};
use woke_core::parser::modifiers::ModifierType;
use woke_core::parser::mods::Eldritch;
use woke_price::actions::Keys;
use woke_price::actions::rolls::{self, RollPreset};
use woke_price::look::kind::{self, Kind};
use woke_price::look::slider::{self, End};
use woke_price::look::text::{self, Part, Word};
use woke_price::*;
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
    }
}

fn word_colour(w: Word) -> Rgba {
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

impl Panel {
    pub(crate) fn mod_text(&self, f: &StatFilter) -> StyledText {
        let ranges = text::line_ranges(f, &self.item);
        let shown = text::row_text(f);
        let parts = text::line(&shown, f.roll.as_ref().map(|r| r.value), text::roll_pair(f), ranges.as_ref(), self.data.is_poe2());
        coloured(&parts, ranges.is_some_and(|r| r.top))
    }

    /// The tier at the row's left; on a total it opens the mods behind it.
    fn tier_mark(&self, f: &StatFilter, fact: &Fact, cx: &mut Context<Self>) -> AnyElement {
        let d = div().flex_none().min_w(px(20.)).whitespace_nowrap().num(XS).semibold().text_color(FAINT);
        let on = !f.disabled && f.is_kind(ModifierType::Pseudo);
        let t = kind::tier(f);
        let top = kind::is_top_tier(&t);
        if let Some(open) = fact.split {
            let id = f.id;
            let words = if t.is_empty() { format!("\u{d7}{}", f.sources.len()) } else { t };
            return d.child(div().id(("open", id.0 as usize)).flex().items_center().gap(px(3.)).border_b_1().border_dashed().border_color(if top { GOLD_HI } else { DIM })
                .text_color(if top { GOLD_HI } else { DIM }).cursor_pointer().hover(|s| s.text_color(GOLD_HI)).child(words)
                .child(icon(if open { '\u{f0d8}' } else { '\u{f0d7}' }, px(9.)))
                .tooltip(tip(if open { "Fold its mods back into the total" } else if on && f.sources.iter().any(|s| s.modifier.info.kind == ModifierType::Fractured) {
                    "Show the mods behind this line. One of them is fractured: its row has the fractured switch."
                } else { "Show the mods behind this line" }))
                .on_click(cx.listener(move |this, _, _, cx| { this.drag = None; cx.stop_propagation(); this.split(id, cx) }))).into_any_element()
        }
        if let Some(m) = kind::eldritch_mark(f) { return d.child(eldritch(&m)).into_any_element() }
        d.when(top, |d| d.text_color(GOLD_HI)).child(t).into_any_element()
    }

    /// "Q20": a catalyst raised this line.
    fn quality_tag(&self, f: &StatFilter, fact: &Fact, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (q, on) = fact.quality?;
        Some(div().id(("q", f.id.0 as usize)).flex_none().num(XS).px(px(4.)).rounded(px(2.)).border_1().cursor_pointer()
            .border_color(if on { MAGIC } else { CHIP_LINE }).text_color(if on { MAGIC } else { DIM })
            .tooltip(tip(if on { "Only items with this catalyst quality or more. Click to search any quality." } else { "A catalyst raised this line. Click to only find items with the same catalyst quality." }))
            .on_click(cx.listener(|this, _, _, cx| { cx.stop_propagation(); this.edit(cx, |p| p.toggle_catalyst()) }))
            .child(format!("Q{q}")).into_any_element())
    }

    /// The picture or diamond before the text.
    fn lead(look: &kind::Look) -> Option<AnyElement> {
        if let Some(file) = look.icon { return Some(picture(file, 18.)) }
        look.corrupted.then(|| icon('\u{f219}', px(9.)).text_color(MOD_CORRUPTED).into_any_element())
    }

    fn click_row(&mut self, id: RowId, e: &ClickEvent, cx: &mut Context<Self>) {
        // The end of a sweep isn't a click.
        if matches!(self.drag, Some(Drag::Paint { moved: true, .. })) { return }
        self.click(id, Keys { ctrl: e.modifiers().control, alt: e.modifiers().alt }, cx);
    }

    /// Ticks or unticks every row the held mouse passes, as the first one.
    fn sweep(&mut self, id: RowId, e: &MouseMoveEvent, cx: &mut Context<Self>) {
        let Some(Drag::Paint { first, on, moved }) = &mut self.drag else { return };
        if e.pressed_button != Some(MouseButton::Left) || (*first == id && !*moved) { return }
        let (start, on, fresh) = (*first, *on, !std::mem::replace(moved, true));
        self.edit(cx, |p| for id in if fresh { vec![start, id] } else { vec![id] } {
            if p.can_sweep(id) && p.row(id).is_some_and(|r| r.disabled == on) { p.tick(id) }
        });
    }

    pub(crate) fn mod_row(&mut self, f: &StatFilter, faded: bool, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let id = f.id;
        let on = !f.disabled;
        let fact = self.facts.of(id);
        let row = div().id(("row", id.0 as usize))
            .when(self.filters_here(id), |d| d.shadow(vec![shadow(2., 0., 0., 0., INFO, true)]))
            .when(faded, |d| d.opacity(0.5))
            .when(fact.child, |d| d.ml(px(28.)))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, _| this.drag = Some(Drag::Paint { first: id, on: !on, moved: false })))
            .on_mouse_down(MouseButton::Right, cx.listener(move |this, e: &MouseDownEvent, w, cx| {
                this.open_menu(id, e.position, cx);
                w.focus(&this.menu_focus, cx);
            }))
            .on_mouse_move(cx.listener(move |this, e, _, cx| this.sweep(id, e, cx)));
        if on { self.ticked(row, f, &fact, window, cx) } else { self.line(row, f, &fact, cx) }
    }

    fn line(&self, row: gpui::Stateful<gpui::Div>, f: &StatFilter, fact: &Fact, cx: &mut Context<Self>) -> AnyElement {
        let (id, look) = (f.id, kind::look(f));
        row.relative().flex().justify_center().items_center().gap(px(6.)).mx(px(6.)).py(px(3.)).px(px(67.)).rounded(px(2.)).cursor_pointer()
            .hover(|s| s.bg(ACCENT_SOFT).opacity(1.))
            .when_some(fact.hybrid, |d, (first, last)| d.ml(px(28.)).rounded(px(0.)).bg(ca(0xd4a64a, 0.05)).border_dashed().border_color(FRAME_HI).border_l_1().border_r_1()
                .when(first, |d| d.border_t_1().rounded_t(px(2.))).when(last, |d| d.border_b_1().rounded_b(px(2.)))
                .tooltip(tip("One hybrid mod. Click to search it: each of its lines at the bottom of its tier.")))
            .when(fact.child && fact.hybrid.is_none(), |d| d.ml(px(28.)))
            .on_click(cx.listener(move |this, e, _, cx| this.click_row(id, e, cx)))
            .child(div().absolute().left(px(6.)).top_0().bottom_0().flex().items_center().child(self.tier_mark(f, fact, cx)))
            .child(div().flex().min_w_0().items_center().gap(px(6.)).label(LG).line_height(relative(1.35)).text_center().text_color(kind_colour(look.kind))
                .when(fact.split == Some(true), |d| d.opacity(0.55))
                .when(f.removed_mod, |d| d.line_through().opacity(0.55))
                .children(Self::lead(&look)).children(gem_icon(f))
                .when(f.not, |d| d.child(not_tag()))
                .child(div().min_w_0().child(self.mod_text(f)))
                .children(ring_spot(f)))
            .when(!fact.name.is_empty(), |d| d.child(div().flex_none().body(XS).whitespace_nowrap().text_color(if fact.hybrid.is_some() { GOLD } else { FAINT }).child(fact.name.clone())))
            .children(self.quality_tag(f, fact, cx))
            .into_any_element()
    }

    fn ticked(&mut self, row: gpui::Stateful<gpui::Div>, f: &StatFilter, fact: &Fact, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let (id, look) = (f.id, kind::look(f));
        let boxes = f.roll.is_some() && f.option.is_none() && f.oils.is_empty();
        let mut ends = div().group("boxes").relative().flex().flex_none().gap(px(1.));
        if boxes {
            for (end, hint) in [(End2::Min, "min"), (End2::Max, "max")] {
                let b = self.box_of(NumberBox::Row(id, end), hint, GOLD_HI, window, cx);
                ends = ends.child(woke_ui::text_input::well(false).id((hint, id.0 as usize)).tooltip(tip(Self::box_help(f, end == End2::Min))).w(px(48.)).h(px(24.)).flex().items_center().num(MD).semibold().child(b.w_full()));
            }
            ends = ends.children(self.empty_boxes(f, cx));
        }
        let bar = (!f.not).then(|| self.roll_bar(f, cx)).flatten();
        let pick = (!f.not).then(|| self.roll_pick(f, cx)).flatten();
        let fractured = fact.fractured.filter(|_| f.swap_pick.is_none()).map(|on| chip(("frac", id.0 as usize), on).h(px(20.)).px(px(7.)).when(!on, |d| d.line_through()).child("fractured")
            .tooltip(tip(if on { "Fractured copies only: click for any copy" } else { "Any copy: click for fractured only" }))
            .on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.edit(cx, |p| p.set_fractured_only(id, !on)) })));
        let past = slider_note(f);
        let hidden = f.hidden.map(|why| div().id("why").flex_none().child(icon('\u{f070}', px(11.)).text_color(FAINT)).tooltip(tip(hidden_reason(why))));
        let choice = self.support_choice(f, cx);
        let more = choice.is_some() || bar.is_some() || pick.is_some() || fractured.is_some() || hidden.is_some();
        row.mx(px(6.)).when(fact.child, |d| d.ml(px(28.))).my(px(2.)).pl(px(4.)).pr(px(8.)).py(px(6.)).flex().flex_col().border_1().border_color(FRAME).rounded(px(2.))
            .bg(vertical(ca(0xd4a64a, 0.10), ca(0xd4a64a, 0.04))).shadow(bevel_shadow())
            .child(div().flex().items_start()
                .child(div().flex_1().flex().pt(px(3.)).child(self.tier_mark(f, fact, cx)))
                .child(div().id("text").flex().min_w_0().justify_center().items_start().gap(px(5.)).px(px(4.)).label(LG).line_height(relative(1.3)).text_center()
                    .text_color(kind_colour(look.kind)).cursor_pointer().tooltip(tip(look.label.clone()))
                    .on_click(cx.listener(move |this, e, _, cx| this.click_row(id, e, cx)))
                    .children(Self::lead(&look)).children(gem_icon(f))
                    .when(f.not, |d| d.child(not_tag()))
                    .child(div().min_w_0().child(self.mod_text(f)))
                    .children(ring_spot(f)))
                .child(div().flex_1().flex().justify_end().items_center().gap(px(4.))
                    .children(boxes.then(|| self.compared_at(f)).flatten())
                    .children(self.swap_controls(f, cx))
                    .children(boxes.then(|| self.worth_tag(f)).flatten())
                    .children(self.quality_tag(f, fact, cx))
                    .children(if boxes { Self::roll_signs(f, fact.quality.is_some()) } else { vec![] })
                    .children(self.oil_price(f)).child(ends)))
            .when(more, |d| d.child(div().flex().items_center().gap(px(8.)).mt(px(4.)).pl(px(20.)).children(hidden).children(fractured).children(choice)
                .child(match bar { Some(bar) => bar, None => div().flex_1().into_any_element() }).children(pick)))
            .children(f.reminder_text.as_ref().map(|t| div().ml(px(20.)).body(MD).italic().text_color(DIM).truncate().child(t.clone())))
            .children(past.map(|t| div().ml(px(20.)).body(MD).text_color(MAGIC).child(t)))
            .into_any_element()
    }

    /// Any, Near or Top for one row. Doesn't search.
    fn roll_pick(&self, f: &StatFilter, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !rolls::can_pick(f) { return None }
        let (id, now) = (f.id, rolls::picked(f));
        let options = [
            (RollPreset::Any, "Any", "Any roll: from the bottom of this range up"),
            (RollPreset::Near, "Near", "Near this roll: a tight window around it"),
            (RollPreset::Top, "Top", "Top rolls: the best quarter of this range"),
        ];
        Some(div().flex().flex_none().min_w(px(97.)).border_1().border_color(FRAME).rounded(px(2.)).overflow_hidden().label(MD).line_height(px(16.)).text_color(GOLD)
            .children(options.into_iter().enumerate().map(|(i, (p, word, help))| div().id(word).flex_1().px(px(2.)).text_center().cursor_pointer()
                .when(i > 0, |d| d.border_l_1().border_color(LINE_SOFT)).hover(|s| s.text_color(GOLD_HI))
                .when(now == Some(p), |d| d.bg(ACCENT_SOFT).text_color(GOLD_HI)).tooltip(tip(help)).child(word)
                .on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.roll_one(id, p, cx) })))).into_any_element())
    }
}

/// A mercenary's skill, before its name.
fn gem_icon(f: &StatFilter) -> Option<AnyElement> {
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

fn hidden_reason(key: &'static str) -> &'static str {
    match key {
        "filters.hide_const_roll" => "Roll is not variable",
        "filters.hide_ele_dps" => "Elemental damage is not the main source of DPS",
        "filters.hide_phys_dps" => "Physical damage is not the main source of DPS",
        "filters.hide_ele_res" => "Filtering by exact Elemental Resistance unreasonably increases the price",
        "filters.hide_crafted_chaos" => "Crafted Chaos Resistance without Explicit mod has no value",
        "filters.hide_anointment" => "Buyer will likely change anointment",
        "filters.hide_for_crafting" => "Select only if price-checking as base item for crafting",
        "filters.hide_empty_mod" => "Select only if item has 6 modifiers (1 of which is crafted) or if it has 5 modifiers",
        // Today's app has no words for the rest and shows the key.
        other => other,
    }
}

fn not_tag() -> gpui::Div {
    div().flex_none().num(XS).px(px(4.)).border_1().border_color(BAD_LINE).rounded(px(2.)).text_color(BAD_FG).child("Not")
}

/// How far a cluster jewel's notable is.
fn ring_spot(f: &StatFilter) -> Option<gpui::Div> {
    let (points, side) = f.cluster_spot?;
    let side = side.map_or("", |s| match s { Side::Front => " front", Side::Middle => " middle", Side::Back => " back" });
    Some(div().flex_none().num(XS).text_color(FAINT).child(format!("{points} pts{side}")))
}
