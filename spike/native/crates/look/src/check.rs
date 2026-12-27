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
    cx.new(|cx| woke_panel::Panel::new(kit, woke_price::filters::Check { item, presets }, "Standard".into(), cx)).into()
}
