//! One of the app's windows on its own, to see it while working on it:
//! `woke-look <view> [poe1|poe2] [item]`, the views as in VIEWS. The item is a file
//! of testing/fixtures/items (poe2 for PoE 2), or a path. Saved prices, no network, and
//! nothing of the real app's settings or filters. tools/preview.mjs drives it. With LOOK_WHERE set it
//! says where everything is, as the app does for a test (`overlay where`).
#[cfg(feature = "last-searches")]
mod last_searches;
#[cfg(feature = "price")]
mod check;
#[cfg(feature = "dock")]
mod dock;
#[cfg(feature = "filter")]
mod filter;
mod live;
mod outline;
#[cfg(feature = "tools")]
mod tools;

use gpui::*;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use woke_core::{Game, GameData};

/// What to show, from the command line.
#[allow(dead_code)]
pub struct Ask { poe2: bool, item: String, public: PathBuf, kept: PathBuf }
#[allow(dead_code)]
impl Ask {
    fn game(&self) -> Game { if self.poe2 { Game::Poe2 } else { Game::Poe1 } }
    fn data(&self) -> Arc<GameData> { Arc::new(GameData::load(&self.public, self.game()).expect("the game data")) }
    fn text(&self) -> String {
        let named = self.public.join(format!("../../testing/fixtures/{}/{}.txt", if self.poe2 { "poe2" } else { "items" }, self.item));
        std::fs::read_to_string(if named.exists() { &named } else { Path::new(&self.item) }).unwrap_or_else(|e| panic!("item {}: {e}", self.item))
    }
}

/// How a view is opened, and its size: in the zoom of Settings › Look unless it's as big as the screen.
struct View { make: fn(&Ask, &mut Window, &mut App) -> AnyView, size: (f32, f32), /** The price check's width. */ inner: Option<f32>, screen: bool }
fn view(what: &str) -> Option<View> {
    #[allow(unused)]
    let screen = |make| View { make, size: (1600., 900.), inner: None, screen: true };
    #[allow(unused)]
    let tool = |make| View { make, size: (1280., 860.), inner: None, screen: true };
    Some(match what {
        #[cfg(feature = "price")]
        "price" | "map" => View { make: |a, _, cx| check::price(a, cx), size: (520., 860.), inner: Some(woke_panel::WIDTH), screen: false },
        #[cfg(feature = "price")]
        "past" => View { make: check::past, size: (816., 860.), inner: Some(woke_panel::WIDTH + 296.), screen: false },
        #[cfg(feature = "last-searches")]
        "last-searches" => screen(last_searches::view),
        #[cfg(feature = "filter")]
        "filter" => View { make: filter::editor, size: woke_filter_ui::SIZE, inner: None, screen: false },
        #[cfg(feature = "filter")]
        "card" => View { make: filter::card, size: (460., 640.), inner: None, screen: false },
        #[cfg(feature = "dock")]
        "dock" => screen(dock::dock),
        #[cfg(feature = "dock")]
        "notes" => screen(|a, _, cx| dock::notes(a, cx)),
        #[cfg(feature = "dock")]
        "icon-row" => screen(|a, _, cx| dock::icon_row(a, true, cx)),
        #[cfg(feature = "dock")]
        "icon-row-playing" => screen(|a, _, cx| dock::icon_row(a, false, cx)),
        "outline" => View { make: outline::view, size: (720., 420.), inner: None, screen: false },
        #[cfg(feature = "map-mods")]
        "map-mods" => tool(tools::map_mods),
        #[cfg(feature = "settings")]
        "settings" => tool(tools::settings),
        #[cfg(feature = "market")]
        "market" => tool(tools::market),
        #[cfg(feature = "boss-runs")]
        "boss-runs" => tool(tools::boss_runs),
        #[cfg(feature = "net-worth")]
        "net-worth" => tool(tools::net_worth),
        #[cfg(feature = "trades")]
        "trades" => tool(tools::trades),
        _ => return None,
    })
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
    let usual = match (what.as_str(), poe2) { ("map", false) => "map-rare-t16", ("map", true) => "RareWaystoneT15Corrupted", ("card", false) => "currency-divine", (_, false) => "rare-body-armour-es", (_, true) => "ArmourHighValueRareItem" };
    let ask = Ask { poe2, item: own.unwrap_or(usual.into()), public, kept: std::env::temp_dir().join(format!("woke-look-{}", std::process::id())) };
    let icons = ask.public.join("../../testing/fixtures/icons");
    woke_ui::art::set_fetch(move |url| std::fs::read(icons.join(url.split_once("poecdn.com/")?.1)).ok());
    #[cfg(any(feature = "price", feature = "dock", feature = "map-mods", feature = "market", feature = "boss-runs", feature = "net-worth", feature = "trades"))]
    woke_panel::item_tip::set_data_root(ask.public.clone());
    let View { make, size: (w, h), inner, screen } = view(&what).unwrap_or_else(|| panic!("{what}? It isn't a view, or not one this was built with"));
    // Settings › Look: LOOK_SET="woke.textScale=150 woke.uiSize=160".
    let look = woke_ui::look::Look::from_env();
    let zoom = if inner.is_some() { look.check_zoom(16.) } else { look.panel_zoom(1080.) };
    let (w, h) = if screen { (w, h) } else { (w * zoom, h * zoom) };
    let inner = inner.map(|v| px(v * zoom));
    gpui_platform::application().run(move |cx| {
        woke_ui::init(assets.as_ref(), cx);
        if std::env::var_os("LOOK_WHERE").is_some() { woke_ui::places::on() }
        woke_ui::look::set(look, cx);
        live::open(format!("woke-look {what}"), size(px(w), px(h)), cx, move |window, cx| live::Stage::new(make(&ask, window, cx), inner, zoom, cx));
    });
}
