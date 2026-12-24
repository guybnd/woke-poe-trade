//! The pictures on the tiles' chips: a rune line's rune and a granted skill's icon.
use super::Panel;
use gpui::{AnyElement, Context, div, prelude::*, px};
use woke_price::RowId;
use woke_price::actions::runes;
use woke_price::look::tiles::{self, Chip};
use woke_ui::art;
use woke_ui::theme::*;
use woke_ui::widgets::{item_picture, picture};

impl Panel {
    /// Reads the whole item list, so away from the window's thread.
    pub(crate) fn load_rune_art(&mut self, cx: &mut Context<Self>) {
        self.extras.rune_art.clear();
        self.extras.rune_names.clear();
        if !self.data.is_poe2() { return }
        let rows: Vec<(RowId, String, Option<f64>)> = self.stats().iter().map(|s| s.head())
            .filter(|r| matches!(tiles::chip(r).kind, "Rune" | "Not")).map(|r| (r.id, r.stat_ref.clone(), r.roll.as_ref().map(|r| r.value))).collect();
        if rows.is_empty() { return }
        let (data, item) = (self.data.clone(), self.item.clone());
        let read = cx.background_spawn(async move {
            let lines = runes::lines_on(&data, &item).0;
            let art = rows.iter().filter_map(|(id, line, v)| Some((*id, runes::icon_for(&lines, line, *v)?.to_owned()))).collect();
            let names = rows.iter().filter_map(|(id, line, _)| {
                let mut from: Vec<&str> = Vec::new();
                for l in lines.iter().filter(|l| l.stat_ref == *line) { if !from.contains(&&*l.rune) { from.push(&l.rune) } }
                let more = if from.len() > 8 { format!(" and {} more", from.len() - 8) } else { String::new() };
                (!from.is_empty()).then(|| (*id, format!("Given by {}{more}.", from[..from.len().min(8)].join(", "))))
            }).collect();
            (art, names)
        });
        cx.spawn(async move |this, cx| {
            let found = read.await;
            let _ = this.update(cx, |this, cx| { (this.extras.rune_art, this.extras.rune_names) = found; cx.notify() });
        }).detach();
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
