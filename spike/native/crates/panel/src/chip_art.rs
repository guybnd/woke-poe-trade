//! The pictures on the tiles' chips: a rune line's rune and a granted skill's icon.
use woke_ui::places::Placed as _;
use super::Panel;
use gpui::{AnyElement, Bounds, Context, Pixels, anchored, deferred, div, point, prelude::*, px};
use std::cell::Cell;
use std::rc::Rc;
use woke_price::filters::types::Origin;
use woke_price::RowId;
use woke_price::actions::runes;
use woke_price::look::tiles::{self, Chip};
use woke_ui::art;
use woke_ui::theme::*;
use woke_ui::widgets::{item_picture, picture, tip_frame};

impl Panel {
    /// Reads the whole item list, so away from the window's thread.
    pub(crate) fn load_rune_art(&mut self, cx: &mut Context<Self>) {
        self.extras.rune_art.clear();
        self.extras.rune_names.clear();
        self.extras.runes_read = false;
        if !self.data.is_poe2() { return }
        let rows: Vec<(RowId, String, Option<f64>)> = self.stats().iter().map(|s| s.head())
            .filter(|r| r.origin == Some(Origin::Rune)).map(|r| (r.id, r.stat_ref.clone(), r.roll.as_ref().map(|r| r.value))).collect();
        if rows.is_empty() { return }
        let (data, item) = (self.data.clone(), self.item.clone());
        let read = cx.background_spawn(async move {
            let lines = runes::lines_on(&data, &item).0;
            let art = rows.iter().filter_map(|(id, line, v)| Some((*id, runes::icon_for(&lines, line, *v)?.to_owned()))).collect();
            let names = rows.iter().filter_map(|(id, line, v)| {
                // The one it has the picture of comes first.
                let mut from: Vec<&str> = runes::rune_for(&lines, line, *v).map(|l| &*l.rune).into_iter().collect();
                for l in lines.iter().filter(|l| l.stat_ref == *line) { if !from.contains(&&*l.rune) { from.push(&l.rune) } }
                (!from.is_empty()).then(|| (*id, from.into_iter().map(String::from).collect()))
            }).collect();
            (art, names)
        });
        cx.spawn(async move |this, cx| {
            let found = read.await;
            let _ = this.update(cx, |this, cx| { (this.extras.rune_art, this.extras.rune_names, this.extras.runes_read) = (found.0, found.1, true); cx.notify() });
        }).detach();
    }

    /// What a left out line's chip says, over the window: each rune that gives it has its own tooltip.
    pub(crate) fn runes_card(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (id, at) = self.extras.runes_open.as_ref()?;
        let names = self.extras.rune_names.get(id)?;
        let full = tiles::chip(self.row(*id).filter(|r| r.not && !r.disabled)?).full;
        let more = names.len().saturating_sub(8);
        let mut given = div().flex().flex_wrap().gap_x(px(4.)).child("Given by");
        for (i, n) in names.iter().take(8).enumerate() {
            let last = i + 1 == names.len().min(8);
            given = given.child(div().flex().child(self.names_item(div().placed(("rune", i)), n.clone()).text_color(CURRENCY).child(n.clone()))
                .child(if !last { "," } else if more == 0 { "." } else { "" }));
        }
        let given = given.when(more > 0, |d| d.child(format!("and {more} more.")));
        let b = at.get();
        // It starts right under the chip, so the mouse can go from one to the other.
        Some(deferred(anchored().position(point(b.origin.x, b.origin.y + b.size.height)).snap_to_window_with_margin(px(4.)).child(self.frame.reaches(
            div().placed("runes-card").occlude().pt(px(2.)).on_hover(cx.listener(|this, on: &bool, _, cx| this.runes_hover(None, *on, cx)))
                .child(tip_frame().max_w(px(360.)).flex().flex_col().child(full).child("Leaves out listings with this line from a rune or soul core.")
                    .child(given).child("Click or Alt + Click to search with it again."))))).with_priority(5).into_any_element())
    }
    /// The mouse is on a left out chip (`on_chip`) or its card, or left it: a moment to cross over.
    pub(crate) fn runes_hover(&mut self, on_chip: Option<(RowId, Rc<Cell<Bounds<Pixels>>>)>, on: bool, cx: &mut Context<Self>) {
        if on {
            self.extras.runes_shut = None;
            if on_chip.is_some() { self.extras.runes_open = on_chip; cx.notify() }
            return;
        }
        // The next chip was entered before this one was left.
        if let Some((id, _)) = on_chip && self.extras.runes_open.as_ref().is_some_and(|(open, _)| *open != id) { return }
        self.extras.runes_shut = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(std::time::Duration::from_millis(150)).await;
            let _ = this.update(cx, |this, cx| { this.extras.runes_open = None; cx.notify() });
        }));
    }

    pub(crate) fn chip_art(&self, id: RowId, chip: &Chip) -> Option<AnyElement> {
        if chip.kind.is_empty() { return None }
        let round = |p: AnyElement| div().flex_none().size(px(20.)).rounded_full().overflow_hidden().child(p).into_any_element();
        if let Some(rune) = self.extras.rune_art.get(&id) { return Some(round(item_picture(rune, 20.))) }
        let skill = chip.item_tip.as_ref().map(|gem| {
            let slug = gem.split(|ch: char| !ch.is_ascii_alphanumeric()).filter(|p| !p.is_empty()).collect::<Vec<_>>().join("-");
            format!("poe2-skill-icons/{slug}.webp")
        });
        Some(match skill.filter(|p| art::image(p).is_some()) {
            Some(own) => round(picture(&own, 20.)),
            None => icon('\u{f3a5}', px(12.)).text_color(MOD_ENCHANT).into_any_element(),
        })
    }
}
