//! PoE 2's Mageblood: each legacy is a line of the item, once, to click on or off. Under them how many duplicates
//! it has at least, whichever they are of, and "Add a legacy", which opens the flasks the belt doesn't have.
use super::Panel;
use super::item_tip::text::{LINE_FACE, brighter, lay, span};
use super::row::kind_colour;
use super::tooltip::{LineId, Marked as _};
use super::tooltip_line::TipRow;
use gpui::{AnyElement, Context, MouseButton, ObjectFit, Window, div, prelude::*, px, relative};
use woke_price::look::kind::Kind;
use woke_price::MagebloodFilter;
use woke_price::filters::poe2::{LEGACIES, LEGACY_SLOTS, own_legacies};
use woke_ui::theme::*;
use woke_ui::widgets::tip;

/// Flasks in a row of the picker.
const IN_ROW: usize = 6;
/// A number of the duplicates line.
const NUMBER: f32 = 22.;
const FULL: &str = "A belt has 4 legacies, duplicates included. Turn one off first.";

fn flask(name: &str, w: f32, h: f32) -> AnyElement {
    match woke_ui::art::image(&format!("legacy/{}.png", name.to_lowercase())) {
        Some(img) => gpui::img(img).w(px(w)).h(px(h)).object_fit(ObjectFit::Contain).flex_none().into_any_element(),
        None => div().w(px(w)).h(px(h)).flex_none().into_any_element(),
    }
}
/// Whether this is the item's own line of a legacy, which this part says itself.
pub(crate) fn is_legacy(line: &str) -> bool { line.starts_with("Legacy of ") }

impl Panel {
    fn change_legacies(&mut self, cx: &mut Context<Self>, change: impl FnOnce(&mut MagebloodFilter)) {
        if let Some(f) = &mut self.preset_mut().filters.mageblood { change(f) }
        self.changed(cx);
    }
    pub(crate) fn click_legacy(&mut self, id: u32, cx: &mut Context<Self>) { self.change_legacies(cx, |f| f.toggle(id)) }
    /// Off, or back to as many as the belt has.
    pub(crate) fn click_duplicates(&mut self, cx: &mut Context<Self>) {
        let own = own_legacies(&self.item);
        let mut once = own.clone();
        once.sort_unstable();
        once.dedup();
        let has = (own.len() - once.len()).max(1) as u32;
        self.change_legacies(cx, |f| f.set_duplicates(if f.duplicates() > 0 { 0 } else { has.min(f.room()) }));
    }

    pub(crate) fn legacies(&mut self, wide: f32, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let f = self.preset().filters.mageblood.clone()?;
        // The belt's own in its order, then the added ones.
        let mut shown: Vec<u32> = vec![];
        for id in own_legacies(&self.item).into_iter().chain(f.picks.iter().copied()) { if !shown.contains(&id) { shown.push(id) } }
        let ink = kind_colour(Kind::Explicit);
        let mut rows = vec![];
        for (id, name, grants) in shown.iter().filter_map(|id| LEGACIES.iter().find(|l| l.0 == *id)) {
            let on = f.lit().contains(id);
            let full = !on && f.lit().len() as u32 >= LEGACY_SLOTS;
            rows.push(TipRow {
                id: Some(LineId::Legacy(*id)), on, before: Some((11., flask(name, 11., 20.))),
                help: Some(format!("Legacy of {name}: {grants}.{}", if full { format!(" {FULL}") } else { String::new() })),
                ..TipRow::plain(vec![span(format!("Legacy of {name}"), LINE_FACE, ink)])
            });
        }
        rows.push(self.duplicates_line(&f, ink, window, cx));
        let lines: Vec<AnyElement> = rows.into_iter().map(|r| self.drawn_line(r, wide, window, cx)).collect();
        let open = self.legacies_open;
        let button = div().marked("add-legacy").flex().items_center().h(px(22.)).px(px(10.)).border_1().rounded(px(2.)).cursor_pointer().label(px(13.))
            .map(|d| if open { d.border_color(ACCENT).bg(ca(0xd4a64a, 0.14)).text_color(GOLD_HI) } else { d.border_dashed().border_color(LINE_STRONG).text_color(GOLD).hover(|s| s.border_color(ACCENT).text_color(GOLD_HI)) })
            .child("+ Add a legacy").on_click(cx.listener(|this, _, _, cx| { this.legacies_open = !this.legacies_open; cx.notify() }));
        let mut out = div().relative().w(px(wide)).flex().flex_col().children(lines).child(div().flex().justify_center().py(px(4.)).child(button)).children(super::flash::mark("mageblood-lookup"));
        if open {
            let mut tiles = LEGACIES.iter().filter(|l| !shown.contains(&l.0)).map(|l| legacy_tile(*l, f.is_full(), cx)).peekable();
            while tiles.peek().is_some() {
                let mut row: Vec<AnyElement> = tiles.by_ref().take(IN_ROW).collect();
                row.resize_with(IN_ROW, || div().flex_1().into_any_element());
                out = out.child(div().flex().gap(px(4.)).px(px(12.)).pb(px(4.)).children(row));
            }
        }
        Some(out.into_any_element())
    }

    /// "At least 1 2 3 duplicates": a number to click, or the line to turn it off.
    fn duplicates_line(&self, f: &MagebloodFilter, ink: gpui::Rgba, window: &mut Window, cx: &mut Context<Self>) -> TipRow {
        let (n, room) = (f.duplicates(), f.room());
        let numbers = (1..LEGACY_SLOTS).map(|k| {
            let (picked, fits) = (k == n, k <= room);
            div().marked(("duplicates", k as usize)).w(px(NUMBER)).h_full().flex().items_center().justify_center().when(k > 1, |d| d.border_l_1().border_color(LINE_STRONG))
                .map(|d| if picked { d.bg(ACCENT).text_color(c(0x111111)) } else { d.text_color(FG) }).when(!fits, |d| d.opacity(0.3))
                .when(fits && !picked, |d| d.hover(|s| s.bg(ca(0xd4a64a, 0.2))))
                .when(!fits, |d| d.tooltip(tip(if room == 0 && f.lit().is_empty() { "Turn a legacy on first: duplicates are of the ones that are on." } else { FULL })))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); if fits { this.change_legacies(cx, |f| f.set_duplicates(k)) } }))
                .child(k.to_string())
        });
        let numbers = div().h(px(18.)).flex().border_1().border_color(LINE_STRONG).rounded(px(3.)).overflow_hidden().bg(WELL).text_size(px(13.)).line_height(relative(1.)).children(numbers);
        // Room for the longer word, so the numbers never move.
        let said = |word: &str| std::rc::Rc::new(lay(&[super::item_tip::text::Span { color: if n > 0 { brighter(ink.into()) } else { ink.into() }, ..span(word, LINE_FACE, ink) }], LINE_FACE, f32::MAX, true, window));
        let (word, longest) = (said(if n == 1 { " duplicate" } else { " duplicates" }), said(" duplicates").w);
        let wide = 6. + NUMBER * (LEGACY_SLOTS - 1) as f32 + 2. + longest;
        let after = div().pl(px(6.)).h(px(22.)).flex().items_center().child(numbers).child(div().w(px(word.w)).h(px(word.h)).child(word.draw()));
        TipRow {
            id: Some(LineId::Duplicates), on: n > 0, after: Some((wide, after.into_any_element())),
            help: Some("How many of its 4 lines at least repeat a legacy that is on, whichever one.".into()),
            ..TipRow::plain(vec![span("At least", LINE_FACE, ink)])
        }
    }
}

/// A flask the belt doesn't have.
fn legacy_tile((id, name, grants): (u32, &'static str, &'static str), full: bool, cx: &mut Context<Panel>) -> AnyElement {
    div().marked(("legacy", id as usize)).flex_1().min_w_0().h(px(58.)).flex().flex_col().items_center().justify_center().gap(px(2.)).border_1().border_color(LINE).rounded(px(3.)).bg(ca(0, 0.25))
        .text_size(px(11.)).line_height(relative(1.2)).text_color(DIM).whitespace_nowrap().when(full, |d| d.opacity(0.4))
        .tooltip(tip(format!("Legacy of {name}: {grants}.{}", if full { format!(" {FULL}") } else { String::new() })))
        .when(!full, |d| d.cursor_pointer().hover(|s| s.border_color(ACCENT).text_color(FG)).on_click(cx.listener(move |this, _, _, cx| { this.legacies_open = false; this.click_legacy(id, cx) })))
        .child(flask(name, 18., 35.)).child(name).into_any_element()
}
