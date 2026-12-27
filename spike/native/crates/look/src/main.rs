//! One of the app's windows on its own, to see it while working on it:
//! `woke-look <price|filter|card|dock|notes> [poe1|poe2] [item]`. The item is a file
//! of testing/fixtures/items (poe2 for PoE 2), or a path. Saved prices, no network, and
//! nothing of the real app's settings or filters. look.sh drives it. With LOOK_WHERE set it
//! says where everything is, as the app does for a test (`overlay where`).
mod filter;

use gpui::*;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use woke_core::{Game, GameData, parse};

/// What to show, from the command line.
pub struct Ask { poe2: bool, item: String, public: PathBuf, kept: PathBuf }
impl Ask {
    fn game(&self) -> Game { if self.poe2 { Game::Poe2 } else { Game::Poe1 } }
    fn data(&self) -> Arc<GameData> { Arc::new(GameData::load(&self.public, self.game()).expect("the game data")) }
    fn text(&self) -> String {
        let named = self.public.join(format!("../../testing/fixtures/{}/{}.txt", if self.poe2 { "poe2" } else { "items" }, self.item));
        std::fs::read_to_string(if named.exists() { &named } else { Path::new(&self.item) }).unwrap_or_else(|e| panic!("item {}: {e}", self.item))
    }
}

/// Enough for the dock's find box: a range, a cheap one, a gem and a card.
const PRICES: &str = r#"{"lines":[{"type":"Currency","lines":[{"name":"Divine Orb","chaos":200},{"name":"Exalted Orb","chaos":0.5},{"name":"Orb of Augmentation","chaos":0.01},{"name":"Orb of Alchemy","chaos":0.1}]},{"type":"UniqueAccessory","lines":[{"name":"Mageblood","variant":"4 Flasks","chaos":40000},{"name":"Mageblood","variant":"5 Flasks","chaos":90000}]},{"type":"SkillGem","lines":[{"name":"Minion Damage Support","variant":"20/20","chaos":12}]},{"type":"DivinationCard","lines":[{"name":"The Mage","chaos":3}]}]}"#;

/// What is looked at, its width when it isn't the window's (the price check), its zoom.
struct Stage(AnyView, Option<Pixels>, f32);
impl Render for Stage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let view = div().h_full().child(if self.1.is_some() { woke_ui::look::check(self.2, self.0.clone()) } else { woke_ui::look::window(self.2, self.0.clone()) });
        div().size_full().bg(rgb(0x30363c)).text_color(woke_ui::theme::FG).font_family("Inter").child(match self.1 { Some(w) => view.w(w), None => view.w_full() }).children(woke_ui::places::told())
    }
}

fn price(ask: &Ask, cx: &mut App) -> AnyView {
    let (data, dir) = (ask.data(), ask.public.join("data"));
    let item = Arc::new(parse(&data, &ask.text()).unwrap_or_else(|_| panic!("can't read the item {}", ask.item)));
    let tables = woke_price::tables::Tables::load(&dir, ask.game()).unwrap();
    let presets = woke_price::filters::create_presets(&data, &tables, &item, &woke_price::filters::Options::new("Standard")).unwrap();
    let kit = Arc::new(woke_panel::Kit::new(data, tables, &dir, &ask.kept));
    cx.new(|cx| woke_panel::Panel::new(kit, woke_price::filters::Check { item, presets }, "Standard".into(), cx)).into()
}

/// A few tools pinned, two of them open. In place of an item: "flat", "welcome"
/// (first run) and "names" (the openings after it), joined with a "+".
fn dock(ask: &Ask, window: &mut Window, cx: &mut App) -> AnyView {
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

/// The icon row while the overlay is open, with a note in each of its places.
fn notes(ask: &Ask, cx: &mut App) -> AnyView {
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

fn main() {
    env_logger::builder().filter_level(log::LevelFilter::Warn).parse_default_env().init();
    // dx starts the window without arguments of ours.
    let mut words: Vec<String> = std::env::args().skip(1).collect();
    if words.is_empty() { words = std::env::var("LOOK").unwrap_or_default().split_whitespace().map(str::to_string).collect() }
    let what = words.first().cloned().unwrap_or("price".into());
    let poe2 = words.iter().any(|w| w == "poe2");
    let own = words.into_iter().skip(1).find(|w| w != "poe1" && w != "poe2");
    let folder = |name: &str| PathBuf::from(std::env::var_os(name).unwrap_or_else(|| panic!("{name} isn't set")));
    let (public, assets) = (folder("WOKE_NATIVE_DATA"), folder("WOKE_NATIVE_ASSETS"));
    let usual = match (what.as_str(), poe2) { ("card", false) => "currency-divine", (_, false) => "rare-body-armour-es", (_, true) => "ArmourHighValueRareItem" };
    let ask = Ask { poe2, item: own.unwrap_or(usual.into()), public, kept: std::env::temp_dir().join(format!("woke-look-{}", std::process::id())) };
    let icons = ask.public.join("../../testing/fixtures/icons");
    woke_ui::art::set_fetch(move |url| std::fs::read(icons.join(url.split_once("poecdn.com/")?.1)).ok());
    woke_panel::item_tip::set_data_root(ask.public.clone());
    let (w, h, inner) = match what.as_str() {
        "price" => (520., 860., Some(px(woke_panel::WIDTH))),
        "filter" => (woke_filter_ui::SIZE.0, woke_filter_ui::SIZE.1, None),
        "card" => (460., 640., None),
        "dock" | "notes" => (1600., 900., None),
        other => panic!("{other}? One of price, filter, card, dock"),
    };
    // Settings › Look: LOOK_SET="woke.textScale=150 woke.uiSize=160".
    let look = woke_ui::look::Look::from_env();
    let zoom = if what == "price" { look.check_zoom(16.) } else { look.panel_zoom(1080.) };
    let (w, h, inner) = if what == "dock" || what == "notes" { (w, h, inner) } else { (w * zoom, h * zoom, inner.map(|v| v * zoom)) };
    gpui_platform::application().run(move |cx| {
        woke_ui::init(assets.as_ref(), cx);
        if std::env::var_os("LOOK_WHERE").is_some() { woke_ui::places::on() }
        woke_ui::look::set(look, cx);
        cx.open_window(WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds(point(px(0.), px(0.)), size(px(w), px(h))))),
            titlebar: Some(TitlebarOptions { title: Some(format!("woke-look {what}").into()), ..Default::default() }), ..Default::default()
        }, move |window, cx| {
            let view = match what.as_str() { "filter" => filter::editor(&ask, window, cx), "card" => filter::card(&ask, window, cx), "dock" => dock(&ask, window, cx), "notes" => notes(&ask, cx), _ => price(&ask, cx) };
            cx.new(|_| Stage(view, inner, zoom))
        }).detach();
    });
}
