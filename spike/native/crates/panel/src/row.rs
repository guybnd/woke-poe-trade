//! One mod: a tooltip line, and once ticked a framed row with its min and max.
use super::numbers::{End2, NumberBox};
use super::{Drag, Panel};
use gpui::{AnyElement, ClickEvent, Context, HighlightStyle, MouseButton, MouseMoveEvent, Rgba, StyledText, Window, div, prelude::*, px, relative};
use woke_core::parser::mods::Eldritch;
use woke_price::look::kind::{self, Kind};
use woke_price::look::text::{self, Part, Word};
use woke_price::*;
use woke_ui::theme::*;
use woke_ui::widgets::{picture, tip};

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

    fn tier_mark(&self, f: &StatFilter) -> gpui::Div {
        let d = div().flex_none().min_w(px(20.)).whitespace_nowrap().num(XS).semibold().text_color(FAINT);
        if let Some(m) = kind::eldritch_mark(f) { return d.child(eldritch(&m)) }
        let t = kind::tier(f);
        d.when(kind::is_top_tier(&t), |d| d.text_color(GOLD_HI)).child(t)
    }

    /// The picture or diamond before the text.
    fn lead(look: &kind::Look) -> Option<AnyElement> {
        if let Some(file) = look.icon { return Some(picture(file, 18.)) }
        look.corrupted.then(|| icon('\u{f219}', px(9.)).text_color(MOD_CORRUPTED).into_any_element())
    }

    fn click_row(&mut self, id: RowId, e: &ClickEvent, cx: &mut Context<Self>) {
        // The end of a sweep isn't a click.
        if matches!(self.drag, Some(Drag::Paint { moved: true, .. })) { return }
        if e.modifiers().control { self.only(id, cx) } else { self.toggle(id, cx) }
    }

    /// Ticks or unticks every row the held mouse passes, as the first one.
    fn sweep(&mut self, id: RowId, e: &MouseMoveEvent, cx: &mut Context<Self>) {
        let Some(Drag::Paint { first, on, moved }) = &mut self.drag else { return };
        if e.pressed_button != Some(MouseButton::Left) || (*first == id && !*moved) { return }
        let (start, on) = (*first, *on);
        if !std::mem::replace(moved, true) { self.tick(start, on, cx) }
        if self.row(id).is_some_and(|r| r.disabled == on) { self.tick(id, on, cx) }
    }

    pub(crate) fn mod_row(&mut self, f: &StatFilter, faded: bool, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let id = f.id;
        let on = !f.disabled;
        let row = div().id(("row", id.0 as usize))
            .when(faded, |d| d.opacity(0.5).hover(|s| s.opacity(0.85)))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, _| this.drag = Some(Drag::Paint { first: id, on: !on, moved: false })))
            .on_mouse_move(cx.listener(move |this, e, _, cx| this.sweep(id, e, cx)));
        if on { self.ticked(row, f, window, cx) } else { self.line(row, f, cx) }
    }

    fn line(&self, row: gpui::Stateful<gpui::Div>, f: &StatFilter, cx: &mut Context<Self>) -> AnyElement {
        let (id, look) = (f.id, kind::look(f));
        row.relative().flex().justify_center().mx(px(6.)).py(px(3.)).px(px(67.)).rounded(px(2.)).cursor_pointer()
            .hover(|s| s.bg(ACCENT_SOFT))
            .on_click(cx.listener(move |this, e, _, cx| this.click_row(id, e, cx)))
            .child(div().absolute().left(px(6.)).top_0().bottom_0().flex().items_center().child(self.tier_mark(f)))
            .child(div().flex().min_w_0().items_center().gap(px(6.)).label(LG).line_height(relative(1.35)).text_center().text_color(kind_colour(look.kind))
                .children(Self::lead(&look))
                .when(f.not, |d| d.child(not_tag()))
                .child(div().min_w_0().child(self.mod_text(f)))
                .children(ring_spot(f)))
            .into_any_element()
    }

    fn ticked(&mut self, row: gpui::Stateful<gpui::Div>, f: &StatFilter, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let (id, look) = (f.id, kind::look(f));
        let boxes = f.roll.is_some() && f.option.is_none();
        let mut ends = div().flex().flex_none().gap(px(1.));
        if boxes {
            for (end, hint) in [(End2::Min, "min"), (End2::Max, "max")] {
                let b = self.box_of(NumberBox::Row(id, end), hint, GOLD_HI, window, cx);
                ends = ends.child(woke_ui::text_input::well(false).w(px(48.)).h(px(24.)).flex().items_center().num(MD).semibold().child(b.w_full()));
            }
        }
        let bar = (!f.not).then(|| self.roll_bar(f, cx)).flatten();
        row.mx(px(6.)).my(px(2.)).pl(px(4.)).pr(px(8.)).py(px(6.)).flex().flex_col().border_1().border_color(FRAME).rounded(px(2.))
            .bg(vertical(ca(0xd4a64a, 0.10), ca(0xd4a64a, 0.04))).shadow(bevel_shadow())
            .child(div().flex().items_start()
                .child(div().flex_1().flex().pt(px(3.)).child(self.tier_mark(f)))
                .child(div().id("text").flex().min_w_0().justify_center().items_start().gap(px(5.)).px(px(4.)).label(LG).line_height(relative(1.3)).text_center()
                    .text_color(kind_colour(look.kind)).cursor_pointer().tooltip(tip(look.label.clone()))
                    .on_click(cx.listener(move |this, e, _, cx| this.click_row(id, e, cx)))
                    .children(Self::lead(&look))
                    .when(f.not, |d| d.child(not_tag()))
                    .child(div().min_w_0().child(self.mod_text(f)))
                    .children(ring_spot(f)))
                .child(div().flex_1().flex().justify_end().child(ends)))
            .when_some(bar, |d, bar| d.child(div().flex().items_center().gap(px(8.)).mt(px(4.)).pl(px(20.)).child(bar).children(self.roll_pick(f, cx))))
            .children(f.reminder_text.as_ref().map(|t| div().ml(px(20.)).body(MD).italic().text_color(DIM).truncate().child(t.clone())))
            .into_any_element()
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
