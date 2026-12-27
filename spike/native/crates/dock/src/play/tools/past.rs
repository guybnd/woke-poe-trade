//! Your last searches in the price check: the last one's item and price on the icon, five in its card.
//! It comes with your first search and stays until you dismiss it, which holds until the next one.
use super::super::look::{Choice, Look};
use super::super::view::Ink;
use super::super::{Id, PlayEvent, Tool, World};
use gpui::{AnyElement, Rgba, div, prelude::*};
use serde::Deserialize;
use serde_json::Value;
use woke_ui::parts::item::{Named, art, names, picture};
use woke_ui::places::{Placed as _, word};
use woke_ui::theme::*;
use woke_ui::widgets::{Act, tip_acts};
use crate::FAINT;

pub const ID: Id = "last-searches";
pub const NAME: &str = "Last searches";
/// How many its card shows.
pub const SHOWN: usize = 5;

/// One as the price check keeps it.
#[derive(Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Entry { ts: f64, name: String, ref_name: String, rarity: String, mods: String, price: Option<String> }
impl Entry {
    fn named(&self) -> Named { Named::new(self.ref_name.clone()) }
}
#[derive(Default)]
pub struct LastSearches { /** Newest first. */ all: Vec<Entry>, gone: bool }

/// "20:19" on this PC's clock.
fn clock(ts: f64, offset: f64) -> String {
    let min = (ts / 60_000. + offset).floor().rem_euclid(1440.) as u32;
    format!("{:02}:{:02}", min / 60, min % 60)
}

impl Tool for LastSearches {
    fn id(&self) -> Id { ID }
    fn look(&self, w: &World) -> Look {
        let last = self.all.first();
        Look {
            art: last.and_then(|e| picture(&e.named())), icon: "fas fa-history".into(), game_click: true,
            // Of "1 div / 12,000" only the coin's side: it's a corner of an icon.
            price: last.and_then(|e| e.price.clone()).map(|p| p.split(" / ").next().unwrap_or_default().to_string()),
            head: Some(Choice::new("Dismiss until your next search", "fas fa-times", "dismiss")),
            menu: vec![Choice::new("All past searches", "fas fa-history", "all"), Choice::new("Dismiss until your next search", "fas fa-times", "dismiss")],
            ..Look::of(w.facts, ID, NAME, last.is_some() && !self.gone)
        }
    }
    fn card(&self, w: &World, ink: &Ink) -> AnyElement {
        let rows = self.all.iter().take(SHOWN).enumerate().map(|(i, e)| {
            let colour: Rgba = match e.rarity.as_str() { "Magic" => MAGIC, "Rare" => RARE, "Unique" => UNIQUE, _ => FG };
            let text = e.name.clone();
            let name = div().placed(("past", i)).min_w_0().truncate().text_color(colour).children(word(|| text.clone())).child(text.clone());
            let row = ink.row(8.).px(ink.px(12.)).py(ink.px(5.)).border_b_1().border_color(ca(0x8a7040, 0.35)).hover(|s| s.bg(ACCENT_SOFT))
                .child(div().flex_none().w(ink.px(36.)).num(ink.px(12.)).text_color(DIM).child(clock(e.ts, w.offset)))
                .child(art(&e.named(), 24. * ink.z, ' '))
                .child(div().flex_1().min_w_0().flex().flex_col().child(div().flex().child(names(name, e.named(), ink.popups(), Vec::new)))
                    .when(!e.mods.is_empty(), |d| d.child(div().truncate().text_size(ink.px(11.5)).text_color(DIM).child(e.mods.clone()))))
                .child(match &e.price { Some(p) => crate::price(p, w.poe2(), ink.z).flex_none().text_color(GOLD_HI), None => div().flex_none().text_color(FAINT).child("\u{2013}") });
            ink.does(row, ("search", i), "open", &e.ts.to_string())
        });
        let all = ink.row(6.).justify_center().py(ink.px(5.)).text_color(GOLD).hover(|s| s.bg(ACCENT_SOFT).text_color(GOLD_HI)).child(ink.sign("fa-history", 11.)).child("All past searches");
        ink.col(0.).pb(ink.px(2.)).children(rows)
            .child(ink.does(all, "all-searches", "all", "").tooltip(tip_acts("Your last search, with the list of all of them beside it", vec![(Act::Click, "Open".into())], None))).into_any_element()
    }
    fn act(&mut self, act: &str, arg: &str, w: &mut World) {
        let last = self.all.first().map(|e| e.ts);
        let (ts, all) = match act {
            "dismiss" => { self.gone = true; return w.shut(ID) }
            "open" => (arg.parse().ok(), false),
            "all" => (last, true),
            "game-click" | "activate" => (last, false),
            _ => return,
        };
        let Some(ts) = ts else { return };
        // The window grows out of the icon: nothing of ours lies over it.
        w.shut(ID);
        w.say(PlayEvent::Past { ts, all });
    }
    /// "kept": a search was just kept. The last ones, newest first.
    fn told(&mut self, what: &str, v: &Value, _: &mut World) {
        if what == "kept" { *self = LastSearches { all: Vec::deserialize(v).unwrap_or_default(), gone: false } }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_clock_is_this_pcs() {
        assert_eq!(clock(0., 120.), "02:00");
        assert_eq!(clock(60_000. * 5., -10.), "23:55");
    }
}
