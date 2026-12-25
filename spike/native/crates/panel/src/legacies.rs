//! PoE 2's Mageblood lookup (MagebloodLookup.vue): folded to one line of its
//! picks; open, each legacy as the PoE 1 flask it is named after, and a last
//! tile for extra copies.
use woke_ui::parts::moves::Folds as _;
use woke_ui::places::Placed as _;
use super::Panel;
use super::picker::{frame, tick};
use gpui::{AnyElement, Context, MouseButton, ObjectFit, Stateful, div, prelude::*, px, relative};
use woke_price::MagebloodFilter;
use woke_price::filters::poe2::{LEGACIES, LEGACY_SLOTS, max_extra};
use woke_ui::look;
use woke_ui::theme::*;
use woke_ui::widgets::tip;

fn flask(name: &str, w: f32, h: f32) -> AnyElement {
    match woke_ui::art::image(&format!("legacy/{}.png", name.to_lowercase())) {
        Some(img) => gpui::img(img).w(px(w)).h(px(h)).object_fit(ObjectFit::Contain).flex_none().into_any_element(),
        None => div().w(px(w)).h(px(h)).flex_none().into_any_element(),
    }
}

impl Panel {
    fn change_legacies(&mut self, cx: &mut Context<Self>, change: impl FnOnce(&mut MagebloodFilter)) {
        if let Some(f) = &mut self.preset_mut().filters.mageblood { change(f) }
        self.changed(cx);
    }

    pub(crate) fn legacies(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let f = self.preset().filters.mageblood.clone()?;
        let (open, on) = (self.legacies_open, !f.disabled);
        let turn = |d: Stateful<gpui::Div>| d.cursor_pointer().on_click(cx.listener(|this, _, _, cx| { this.legacies_open = !this.legacies_open; cx.notify() }));
        let small = || div().text_size(px(12.)).text_color(DIM);
        let picked = LEGACIES.iter().filter(|l| f.picks.contains(&l.0));
        let summary = (!open).then(|| turn(div().placed("legacies-line")).min_w_0().overflow_hidden().whitespace_nowrap().flex().items_center().gap(px(8.)).text_size(px(12.)).text_color(ACCENT).when(!on, |d| d.opacity(0.5))
            .tooltip(tip("Open the lookup to change the legacies"))
            .children(picked.map(|l| div().flex().items_center().gap(px(2.)).child(flask(l.1, 9., 18.)).child(l.1)))
            .when(f.picks.is_empty(), |d| d.child(small().child("No legacies ticked")))
            .when(f.shown_extra() > 0, |d| d.child(div().px(px(4.)).border_1().border_dashed().border_color(LINE_STRONG).rounded(px(3.)).child(format!("+{} {}", f.shown_extra(), if f.is_any() { "any" } else { "extra" })))));
        let head = div().flex().items_center().gap(px(6.)).px(px(8.)).py(px(3.)).min_w_0().when(open, |d| d.border_b_1().border_color(LINE))
            .child(turn(div().placed("legacies-fold")).folds(open).flex_none().w(px(16.)).text_color(DIM).hover(|s| s.text_color(FG)).tooltip(tip(if open { "Fold the lookup to one line" } else { "Open the lookup to change the legacies" }))
                .child(icon(if open { '\u{f0d7}' } else { '\u{f0da}' }, px(12.))))
            .child(tick("legacies-on", on, "Mage's Legacies").tooltip(tip("Search by the legacies below. Off, the search ignores legacies."))
                .on_click(cx.listener(|this, _, _, cx| this.change_legacies(cx, |f| f.disabled = !f.disabled))))
            .children(summary).child(div().flex_1())
            .child(small().flex_none().child(format!("{}/{LEGACY_SLOTS}", f.picks.len())));
        let mut out = frame().relative().child(head).children(super::flash::mark("mageblood-lookup"));
        if open {
            let mut tiles: Vec<AnyElement> = LEGACIES.iter().map(|&l| self.legacy_tile(&f, l, cx)).collect();
            tiles.push(self.copies_tile(&f, cx));
            let mut rows = Vec::new();
            let mut tiles = tiles.into_iter().peekable();
            while tiles.peek().is_some() { rows.push(div().flex().gap(px(3.)).children(tiles.by_ref().take(5).collect::<Vec<_>>())) }
            out = out.child(div().flex().flex_col().gap(px(3.)).px(px(8.)).pt(px(5.)).pb(px(3.)).when(!on, |d| d.opacity(0.5)).children(rows))
                .child(small().px(px(8.)).pb(px(4.)).text_color(ACCENT).when(!on, |d| d.opacity(0.5)).child(f.words()));
        }
        Some(out.into_any_element())
    }

    fn legacy_tile(&self, f: &MagebloodFilter, (id, name, grants): (u32, &'static str, &'static str), cx: &mut Context<Self>) -> AnyElement {
        let on = f.picks.contains(&id);
        let off = !on && f.is_full();
        div().placed(("legacy", id as usize)).relative().flex_1().min_w_0().h(look::tall(42.)).flex().items_center().justify_center().border_1().border_color(if on { ACCENT } else { LINE }).rounded(px(3.))
            .bg(if on { ca(0xd4a64a, 0.16) } else { ca(0, 0.25) }).when(off, |d| d.opacity(0.4))
            .tooltip(tip(format!("Legacy of {name}: {grants}.{}", if off { " A belt has 4 legacies: untick one first." } else { "" })))
            .when(!off, |d| d.cursor_pointer().when(!on, |d| d.hover(|s| s.border_color(DIM))).on_click(cx.listener(move |this, _, _, cx| this.change_legacies(cx, |f| f.toggle(id)))))
            .child(flask(name, 18., 35.))
            .when(on, |d| d.child(div().absolute().top(px(2.)).right(px(2.)).p(px(1.)).rounded(px(2.)).bg(ACCENT).text_color(c(0x111111)).child(icon('\u{f00c}', px(8.)))))
            .into_any_element()
    }

    /// Extra copies on the belt: how many, and of what.
    fn copies_tile(&self, f: &MagebloodFilter, cx: &mut Context<Self>) -> AnyElement {
        let (n, any, some) = (f.shown_extra(), f.is_any(), !f.picks.is_empty());
        let step = |id: &'static str, sign: char, help: &'static str, to: u32, off: bool| div().placed(id).px(px(3.)).text_color(DIM).when(off, |d| d.opacity(0.3))
            .when(!off, |d| d.cursor_pointer().hover(|s| s.text_color(FG)).tooltip(tip(help)).on_click(cx.listener(move |this, _, _, cx| this.change_legacies(cx, |f| f.set_extra(to))))).child(icon(sign, px(9.)));
        div().placed("copies").flex_1().min_w_0().h(look::tall(42.)).flex().flex_col().items_center().justify_center().gap(px(1.)).line_height(relative(1.2)).border_1().rounded(px(3.))
            .map(|d| if any { d.border_color(ACCENT) } else { d.border_dashed().border_color(LINE_STRONG) })
            .tooltip(tip("Extra copies on the belt. - and + set how many; click the words below them, or right-click the tile, to switch between copies of your picks and copies of any legacy."))
            .when(some, |d| d.on_mouse_down(MouseButton::Right, cx.listener(|this, _, _, cx| { cx.stop_propagation(); this.change_legacies(cx, MagebloodFilter::toggle_any) })))
            .child(div().flex().items_center().gap(px(2.)).child(step("fewer-copies", '\u{f068}', "Fewer extra copies", n.saturating_sub(1), n == 0))
                .child(div().min_w(px(24.)).flex().justify_center().text_color(ACCENT).semibold().child(format!("+{n}")))
                .child(step("more-copies", '\u{2b}', "More extra copies", n + 1, n >= max_extra(f))))
            .child(div().placed("copies-of").flex().items_center().gap(px(4.)).whitespace_nowrap().text_size(px(11.)).text_color(DIM)
                .when(some, |d| d.cursor_pointer().hover(|s| s.text_color(FG)).on_click(cx.listener(|this, _, _, cx| this.change_legacies(cx, MagebloodFilter::toggle_any))))
                .child(if any { "any legacy" } else { "your picks" }).child(icon('\u{f362}', px(9.))))
            .into_any_element()
    }
}
