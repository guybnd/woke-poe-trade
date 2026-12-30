//! The dock, and the notes over the game.
use crate::Ask;
use gpui::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

/// Enough for the dock's find box: a range, a cheap one, a gem and a card.
const PRICES: &str = r#"{"lines":[{"type":"Currency","lines":[{"name":"Divine Orb","chaos":200},{"name":"Exalted Orb","chaos":0.5},{"name":"Orb of Augmentation","chaos":0.01},{"name":"Orb of Alchemy","chaos":0.1}]},{"type":"UniqueAccessory","lines":[{"name":"Mageblood","variant":"4 Flasks","chaos":40000},{"name":"Mageblood","variant":"5 Flasks","chaos":90000}]},{"type":"SkillGem","lines":[{"name":"Minion Damage Support","variant":"20/20","chaos":12}]},{"type":"DivinationCard","lines":[{"name":"The Mage","chaos":3}]}]}"#;

/// A few tools pinned, two of them open. In place of an item: "flat", "welcome"
/// (first run) and "names" (the openings after it), joined with a "+".
pub fn dock(ask: &Ask, window: &mut Window, cx: &mut App) -> AnyView {
    let game = if ask.poe2 { woke_settings::Game::Poe2 } else { woke_settings::Game::Poe1 };
    let mut s = woke_settings::Settings::new(game, woke_settings::Book::of(game).default.clone());
    s.migrate_dock();
    for kind in ["woke-market-tracker", "woke-boss-runs", "woke-map-mods", "woke-loot-filter", "woke-trade"] {
        if s.book().tool(kind).is_none() { continue }
        let id = s.place(kind);
        if kind != "woke-trade" && !s.pinned().contains(&id) { s.toggle_pin(id) }
        if matches!(kind, "woke-loot-filter" | "woke-trade") { s.set_open(id, true) }
    }
    let with = |word: &str| ask.item.split('+').any(|w| w == word);
    if with("flat") { s.set_dock_flat(true) }
    if with("welcome") || with("names") { s.value["woke"]["welcome"] = serde_json::json!({ "due": with("welcome"), "labelOpens": 3 }) }
    s.value["woke"]["setupDone"] = true.into();
    let data = ask.data();
    let items: woke_dock::Items = Rc::new(move |g| {
        let icon = data.items_by_ref(woke_core::Namespace::Item, &g.name).or_else(|| data.items_by_ref(woke_core::Namespace::Unique, &g.name))?.first()?.icon.clone();
        Some(woke_dock::ItemLook { icon, tip: Rc::new(woke_panel::by_name::name_tip(&data, g.name.clone())) })
    });
    let dock = cx.new(|cx| woke_dock::Dock::new(Rc::new(RefCell::new(s)), window, cx));
    let prices = woke_net::prices::book::PriceBook::read(PRICES.into(), "Standard", ask.poe2, 0.).expect("prices");
    dock.update(cx, |d, cx| d.prices(Some(Arc::new(prices)), Some(items), cx));
    dock.into()
}

/// The icon row with a few icons in it: with the overlay open, or while you play.
pub fn icon_row(ask: &Ask, open: bool, cx: &mut App) -> AnyView {
    let game = if ask.poe2 { woke_settings::Game::Poe2 } else { woke_settings::Game::Poe1 };
    let mut s = woke_settings::Settings::new(game, woke_settings::Book::of(game).default.clone());
    s.value["woke"]["setupDone"] = true.into();
    cx.new(|cx| {
        let s = Rc::new(RefCell::new(s));
        let mut p = woke_dock::play::Play::new(s.clone(), 0., cx);
        p.state(true, open, false, cx);
        let facts = woke_dock::play::facts::Facts::of(game);
        let icon = |id: &str, title: &str, badge: Option<&str>| { let i = facts.icons.get(id); serde_json::json!({ "id": id, "title": title, "show": true, "badge": badge, "icon": i.map(|i| i.fa.clone()), "art": i.and_then(|i| i.art.clone()) }) };
        p.from_page(serde_json::json!({ "icons": [icon("trade", "Trades", Some("2")), icon("boss-runs", "Boss runs", None), icon("market", "Market movers", None), icon("regex-library", "Regex library", None)] }), cx);
        p
    }).into()
}
/// The icon row while the overlay is open, with a note in each of its places.
pub fn notes(ask: &Ask, cx: &mut App) -> AnyView {
    use woke_dock::play::notes::{Own, Place};
    let game = if ask.poe2 { woke_settings::Game::Poe2 } else { woke_settings::Game::Poe1 };
    let mut s = woke_settings::Settings::new(game, woke_settings::Book::of(game).default.clone());
    s.value["woke"]["setupDone"] = true.into();
    cx.new(|cx| {
        let mut p = woke_dock::play::Play::new(Rc::new(RefCell::new(s)), 0., cx);
        p.state(true, true, false, cx);
        p.from_page(serde_json::json!({ "icons": [{ "id": "trade", "title": "Trades", "show": true, "icon": "fas fa-comments-dollar" }, { "id": "boss-runs", "title": "Boss runs", "show": true, "icon": "fas fa-skull" }] }), cx);
        p.page_notes(&serde_json::json!({ "list": [
            { "n": 1, "text": "Removed Ann's offer", "undo": true, "icon": "trade", "ms": 600000 },
            { "n": 2, "text": "Removed \"Leaguestart\" and 12 strategies. They are in the bin until you close the window.", "undo": true, "at": [0.3, 0.45], "ms": 600000 }] }), cx);
        p.say_note("Copied \"Divine Orb\"".into(), std::time::Duration::from_secs(600), Place::Foot, None, cx);
        p.say_note("Opening Market…".into(), std::time::Duration::from_secs(600), Place::Beside, None, cx);
        p.say_note("Taking to the next Remnant: list cleared".into(), std::time::Duration::from_secs(600), Place::Icon("runeshape-scan"), Some(Own::Scan), cx);
        p
    }).into()
}
