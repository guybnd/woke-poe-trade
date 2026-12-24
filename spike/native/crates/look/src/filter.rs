//! The loot filter's window and its Alt + F card, on the prices its checks use.
use crate::Ask;
use gpui::*;
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use woke_filter_ui::{Disk, Editor, Filter, ItemCard, Market};
use woke_loot::Str;
use woke_loot::clusters::NinjaLine;
use woke_loot::compose::Snapshot;
use woke_loot::economy::{Price, Prices2};
use woke_loot::tuning::Game;

type Line = (Str, Str, Str, f64, f64);
#[derive(serde::Deserialize)]
struct One { items: Vec<Line>, clusters: Vec<NinjaLine> }
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Two { divine_chaos: f64, items: Vec<Line> }

fn prices(public: &Path, poe2: bool) -> Snapshot {
    if poe2 {
        let d: Two = woke_loot::ranks::json(&public.join("data/poe2/day1-prices.json")).unwrap();
        let item: HashMap<Str, f64> = d.items.iter().filter(|r| r.2.is_empty()).map(|r| (r.1.clone(), r.3 * d.divine_chaos)).collect();
        let unique = item.iter().map(|(k, v)| (k.clone(), vec![(Str::new(), *v)])).collect();
        return Snapshot { divine: Some(d.divine_chaos), two: Prices2 { item, unique }, ..Default::default() };
    }
    let c: One = serde_json::from_slice(&std::fs::read(public.join("../../testing/fixtures/drops/poe1-prices.json")).unwrap()).unwrap();
    let items = c.items.into_iter().map(|(kind, name, variant, chaos, gaps)| Price { kind, name, variant, chaos, gaps: Some(gaps), ..Price::default() }).collect();
    Snapshot { divine: Some(174.), items, clusters: woke_loot::clusters::read(&c.clusters), ..Default::default() }
}
/// Kept in a folder of this run: never the game's.
fn filter(ask: &Ask, cx: &mut App) -> Entity<Filter> {
    let game = if ask.poe2 { Game::Poe2 } else { Game::Poe1 };
    let market = Market { prices: Some(Arc::new(prices(&ask.public, ask.poe2))), league: "Standard".into(), at: Some(1.7e12), start: None, ..Default::default() };
    Filter::open(ask.public.clone(), Disk::new(&ask.kept, game), game, Some(ask.data()), market, cx)
}
pub fn editor(ask: &Ask, window: &mut Window, cx: &mut App) -> AnyView {
    let filter = filter(ask, cx);
    let editor = cx.new(|cx| Editor::new(filter, None, window, cx));
    let tour = editor.read(cx).tour().clone();
    tour.update(cx, |t, cx| t.end(cx));
    editor.into()
}
pub fn card(ask: &Ask, window: &mut Window, cx: &mut App) -> AnyView {
    let filter = filter(ask, cx);
    let text = ask.text();
    let read = woke_core::parse(&ask.data(), &text).ok().map(Arc::new);
    let card = cx.new(|cx| ItemCard::new(filter, None, cx));
    card.update(cx, |c, cx| { c.end_tour(cx); c.show(text, read, cx) });
    window.focus(&card.focus_handle(cx), cx);
    card.into()
}
