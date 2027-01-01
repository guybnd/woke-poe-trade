//! The price check of an item. Of a map or a waystone it has the map box.
use crate::Ask;
use gpui::*;
use std::sync::Arc;
use woke_core::parse;

pub fn price(ask: &Ask, cx: &mut App) -> AnyView {
    let (data, dir) = (ask.data(), ask.public.join("data"));
    let item = Arc::new(parse(&data, &ask.text()).unwrap_or_else(|_| panic!("can't read the item {}", ask.item)));
    let tables = woke_price::tables::Tables::load(&dir, ask.game()).unwrap();
    let presets = woke_price::filters::create_presets(&data, &tables, &item, &woke_price::filters::Options { map_search: true, ..woke_price::filters::Options::new("Standard") }).unwrap();
    let kit = Arc::new(woke_panel::Kit::new(data, tables, &dir, &ask.kept));
    if let Ok(t) = woke_price::actions::Tiers::load(&dir, kit.data.game) { let _ = kit.tiers.set(t); }
    cx.new(|cx| woke_panel::Panel::new(kit, woke_price::filters::Check { item, presets }, "Standard".into(), cx)).into()
}

/// The same with the list of past searches open beside it: a few made-up ones, to point at and click.
pub fn past(ask: &Ask, window: &mut Window, cx: &mut App) -> AnyView {
    use woke_panel::past::sample;
    let (data, dir) = (ask.data(), ask.public.join("data"));
    let read = |name: &str| std::fs::read_to_string(ask.public.join("../../testing/fixtures").join(name)).unwrap();
    let texts: Vec<String> = if ask.poe2 { ["poe2/RareRingResLife.txt", "poe2/BowThreeAugments.txt", "poe2/UniqueItem.txt", "poe2/RareMap.txt"] } else { ["items/unique-headhunter.txt", "items/rare-sword-ele-chaos.txt", "items/gem-enlighten.txt", "items/map-rare-t16.txt"] }.map(read).to_vec();
    let item = Arc::new(parse(&data, &ask.text()).unwrap_or_else(|_| panic!("can't read the item {}", ask.item)));
    let tables = woke_price::tables::Tables::load(&dir, ask.game()).unwrap();
    let presets = woke_price::filters::create_presets(&data, &tables, &item, &woke_price::filters::Options::new("Standard")).unwrap();
    let kit = Arc::new(woke_panel::Kit::new(data, tables, &dir, &ask.kept));
    if let Ok(t) = woke_price::actions::Tiers::load(&dir, kit.data.game) { let _ = kit.tiers.set(t); }
    let (shelf, market) = (sample::shelf(), sample::market(&kit, &ask.kept, &dir));
    sample::fill(&kit, &shelf, &texts);
    cx.new(|cx| sample::Beside::new(kit, woke_price::filters::Check { item, presets }, shelf, market, window, cx)).into()
}
