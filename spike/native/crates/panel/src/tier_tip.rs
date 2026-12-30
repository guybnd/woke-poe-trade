//! The tooltip of a mod row: every tier of its mod with the item's own lit
//! (mod-tip-hover.ts and GameTooltip.vue's mod card). Worked out when it opens.
use super::Panel;
use super::item_tip::ladder_tip;
use super::item_tip::text::{FOOT_FACE, Face, LINE_FACE};
use gpui::{AnyView, App, Div, Rgba, Stateful, Window, prelude::*};
use std::time::Duration;
use woke_price::StatFilter;
use woke_price::actions::tiers::{TierTable, may_have_tiers};
use woke_ui::theme::*;

fn draw(t: &TierTable, poe2: bool, window: &mut Window, cx: &mut App) -> AnyView {
    let rows: Vec<([String; 3], Rgba)> = t.steps.iter().map(|s| {
        // The row's own tier lit; tiers above the item's level fainter.
        let color = if s.tier == t.mine { c(0xffffff) } else if s.level.zip(t.item_level).is_some_and(|(need, has)| need > has) { Rgba { a: 0.6, ..FAINT } } else { FAINT };
        ([s.label.map_or_else(|| format!("T{}", s.tier), str::to_owned), s.range.clone(), s.level.map(|l| format!("ilvl {l}")).unwrap_or_default()], color)
    }).collect();
    let notes: Vec<(String, Rgba, Face)> = [t.raised.clone(), t.note().map(str::to_owned), t.reach()].into_iter().flatten().map(|n| (n, DIM, FOOT_FACE)).collect();
    let bench = t.bench.as_ref().map_or(vec![], |b| vec![(format!("Bench: {}", b.text), MOD_CRAFTED, LINE_FACE), (format!("{} \u{b7} {}", b.cost, b.place), DIM, FOOT_FACE)]);
    ladder_tip(poe2, &t.title, &t.sub, &rows, [notes, bench], window, cx)
}

impl Panel {
    /// The tables are read and one of them is this row's.
    pub(crate) fn has_tiers(&self, f: &StatFilter) -> bool {
        may_have_tiers(f) && self.kit.tiers.get().is_some_and(|t| t.may_have(&self.item, f))
    }
    /// The tiers themselves, for a card.
    pub(crate) fn tiers_view(&self, f: &StatFilter, window: &mut Window, cx: &mut App) -> Option<AnyView> {
        if !self.has_tiers(f) { return None }
        self.kit.tiers.get()?.table(&self.kit.tables, &self.item, f).map(|t| draw(&t, self.kit.data.is_poe2(), window, cx))
    }
    /// Opens at once.
    pub(crate) fn tiers_on_hover(&self, d: Stateful<Div>, f: &StatFilter) -> Stateful<Div> {
        self.tiers_after(d, f, Duration::ZERO)
    }
    /// The same after a moment, for words you also click.
    pub(crate) fn tiers_after(&self, d: Stateful<Div>, f: &StatFilter, wait: Duration) -> Stateful<Div> {
        if !self.has_tiers(f) { return d }
        let on_item = self.as_tooltip();
        let (kit, item, row) = (self.kit.clone(), self.item.clone(), std::rc::Rc::new(f.clone()));
        d.tooltip_show_delay(wait).tooltip(move |window, cx| {
            // On the item itself a click on the tier opens them to stay.
            if on_item { gpui::tooltip_keeps(gpui::TipKeeps::Never) }
            match kit.tiers.get().and_then(|t| t.table(&kit.tables, &item, &row)) {
                Some(t) => draw(&t, kit.data.is_poe2(), window, cx),
                None => cx.new(|_| gpui::EmptyView).into(),
            }
        })
    }
}
