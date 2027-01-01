//! The pictures on the tiles' chips: a rune line's rune and a granted skill's icon.
use woke_ui::places::Placed as _;
use super::Panel;
use gpui::{AnyElement, Bounds, Context, Pixels, anchored, deferred, div, point, prelude::*, px};
use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use woke_price::filters::types::Origin;
use woke_price::RowId;
use woke_price::actions::{runes, runes_in};
use woke_price::look::tiles::{self, Chip};
use woke_ui::art;
use woke_ui::theme::*;
use woke_ui::widgets::{item_picture, picture, tip_frame};

impl Panel {
    /// Reads the whole item list, so away from the window's thread.
    pub(crate) fn load_rune_art(&mut self, cx: &mut Context<Self>) {
        if !self.data.is_poe2() { return }
        // Those of every search of the item: the one for its base has none, and another can be opened later.
        // What was found before stays until this is read.
        let all: Vec<Vec<(RowId, String, Option<f64>)>> = self.presets.presets.iter().map(|p| p.stats.iter().map(|s| s.head())
            .filter(|r| r.origin == Some(Origin::Rune)).map(|r| (r.id, r.stat_ref.clone(), r.roll.as_ref().map(|r| r.value))).collect()).collect();
        if self.item.rune_mods.as_ref().is_none_or(Vec::is_empty) { self.offer_runes(Some(0)) }
        if all.iter().all(Vec::is_empty) && self.knows_runes() { return }
        let (data, item, of) = (self.data.clone(), self.item.clone(), self.item.clone());
        let read = cx.background_spawn(async move {
            let lines = runes::lines_on(&data, &item).0;
            let (mut art, mut names) = (HashMap::new(), HashMap::new());
            for rows in all {
                let on: Vec<(String, Option<f64>)> = rows.iter().map(|(_, line, v)| (line.clone(), *v)).collect();
                for ((id, line, _), rune) in rows.iter().zip(runes::runes_for(&lines, &on)) {
                    if let Some(l) = rune { art.insert(*id, l.icon.clone()); }
                    // The one it has the picture of comes first.
                    let mut from: Vec<&str> = rune.map(|l| &*l.rune).into_iter().collect();
                    for l in lines.iter().filter(|l| l.stat_ref == *line) { if !from.contains(&&*l.rune) { from.push(&l.rune) } }
                    if !from.is_empty() { names.insert(*id, from.into_iter().map(String::from).collect()); }
                }
            }
            (art, names, runes_in::used(&lines, &item))
        });
        cx.spawn(async move |this, cx| {
            let found = read.await;
            let _ = this.update(cx, |this, cx| { if Arc::ptr_eq(&this.item, &of) { this.offer_runes(found.2) } (this.extras.rune_art, this.extras.rune_names, this.extras.runes_read) = (found.0, found.1, true); cx.notify() });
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
                    .child(given).child(div().text_color(DIM).child(woke_ui::parts::help::line("[[Click]] to search with it again"))))))).with_priority(5).into_any_element())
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
