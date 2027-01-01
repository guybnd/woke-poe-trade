//! For tests: a price check window of a real item in either game, over a trade
//! site made up by the test and poe.ninja as saved in testing/fixtures.
//! A file for each view: `cargo test -p woke-panel testing::listings` runs one.
use super::{Kit, Market, Panel, Sources};
use gpui::{Context, Entity, TestAppContext, VisualTestContext};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use woke_core::{Game, GameData, parse};
use woke_net::Client;
use woke_net::client::{Clock, ClientOptions};
use woke_net::http::{Request, Response, Transport};
use woke_net::prices::history::History;
use woke_net::prices::store::Prices;
use woke_net::prices::unid::UnidPrices;

use woke_price::tables::Tables;
use woke_price::{Check, Options, create_presets};

mod add;
mod allowance;
mod asked_for;
mod beside;
mod by_name;
mod card;
mod chart;
mod chips;
mod drawing;
mod item_menu;
mod item_tip;
mod leagues;
mod listed;
mod listing_tip;
mod listings;
mod look_rows;
mod maps;
mod past;
mod pickers;
mod related;
mod rows;
mod runes_in;
mod saving;
mod searches;
mod tablet_box;
mod tooltip;
mod tooltip_range;
mod tooltip_gem;
mod unid;
mod unique_base;
mod waystone_box;

pub(crate) type Trade = Arc<dyn Fn(&Request) -> Result<Response, String> + Send + Sync>;

pub(crate) fn public() -> PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().map(|p| p.join("renderer/public")).find(|p| p.is_dir()).expect("renderer/public")
}
pub(crate) fn fixtures() -> PathBuf { public().join("../../testing/fixtures") }
pub(crate) fn item(game: Game, name: &str) -> String {
    let dir = if game == Game::Poe2 { "poe2" } else { "items" };
    std::fs::read_to_string(fixtures().join(dir).join(format!("{name}.txt"))).unwrap()
}
pub(crate) fn json(status: u16, body: serde_json::Value) -> Result<Response, String> {
    Ok(Response { status, body: body.to_string().into_bytes(), ..Default::default() })
}
/// A trade site with nothing for sale.
pub(crate) fn empty() -> Trade { Arc::new(|_| json(200, serde_json::json!({ "id": "Q", "total": 0, "result": [] }))) }

struct Fake { trade: Trade }
impl Transport for Fake {
    fn send(&self, req: &Request) -> Result<Response, String> {
        if req.host.contains("pathofexile.com") { return (self.trade)(req) }
        let saved = if req.path.contains("/dense/overviews") { Some("http/poe.ninja/poe1/api/economy/current/dense/overviews.json".to_owned()) }
            else if req.path.starts_with("/poe2") && !req.path.contains("/details") { req.path.split("type=").nth(1).and_then(|k| k.split('&').next()).map(|k| format!("poe2-ninja/{k}.json")) }
            else { None };
        match saved.and_then(|f| std::fs::read(fixtures().join(f)).ok()) {
            Some(body) => Ok(Response { status: 200, body, ..Default::default() }),
            None => Ok(Response { status: 404, ..Default::default() }),
        }
    }
}

/// Two hundred times as quick, so the site's rules don't hold the tests up.
struct Fast(Instant);
impl Clock for Fast {
    fn now(&self) -> f64 { self.0.elapsed().as_secs_f64() * 200_000. }
    fn wall(&self) -> f64 { 1_797_854_400_000. + self.now() }
    fn sleep(&self, ms: f64) { std::thread::sleep(Duration::from_secs_f64(ms / 200_000.)) }
}

/// A game's data, read once for all tests: each on its own took most of their time, and gigabytes.
pub(crate) fn game_data(game: Game) -> Arc<GameData> {
    static BOTH: [std::sync::OnceLock<Arc<GameData>>; 2] = [const { std::sync::OnceLock::new() }; 2];
    BOTH[(game == Game::Poe2) as usize].get_or_init(|| Arc::new(GameData::load(&public(), game).unwrap())).clone()
}

pub(crate) struct Open<'a> { pub panel: Entity<Panel>, pub cx: &'a mut VisualTestContext }

/// The window with room beside it, as the app has it on the screen.
pub(crate) struct Stands(pub gpui::Entity<Panel>);
impl gpui::Render for Stands {
    fn render(&mut self, _: &mut gpui::Window, _: &mut Context<Self>) -> impl gpui::IntoElement {
        use gpui::prelude::*;
        gpui::div().size_full().child(gpui::div().h_full().w(gpui::px(crate::WIDTH)).child(woke_ui::look::check(1., self.0.clone())))
    }
}
/// `with`: what the app would add before the market. The check has not searched yet.
pub(crate) fn open<'a>(game: Game, text: &str, trade: Trade, with: impl FnOnce(Panel, &mut Context<Panel>) -> Panel + 'static, cx: &'a mut TestAppContext) -> Open<'a> {
    open_made(game, |data| parse(data, text).unwrap(), trade, with, cx)
}
/// The same for an item with no copied text.
pub(crate) fn open_made<'a>(game: Game, made: impl FnOnce(&Arc<GameData>) -> woke_core::ParsedItem, trade: Trade, with: impl FnOnce(Panel, &mut Context<Panel>) -> Panel + 'static, cx: &'a mut TestAppContext) -> Open<'a> {
    cx.executor().allow_parking();
    super::item_tip::set_data_root(public());
    let data = game_data(game);
    let folder = public().join("data");
    static COUNT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let kept = std::env::temp_dir().join(format!("woke-panel-{}-{}", std::process::id(), COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
    let league = "Standard";
    let kit = Arc::new(Kit::new(data.clone(), Tables::load(&folder, game).unwrap(), &folder, &kept));
    let client = Client::with(ClientOptions { poe2: game == Game::Poe2, ..Default::default() }, Box::new(Fake { trade }), Box::new(Fast(Instant::now())));
    let prices = Prices::new(&client, kept.clone(), folder.clone(), || {});
    prices.play(&woke_settings::played::Played::new(if game == Game::Poe2 { woke_settings::Game::Poe2 } else { woke_settings::Game::Poe1 }, league));
    let end = Instant::now() + Duration::from_secs(20);
    while prices.book().is_empty() && Instant::now() < end { std::thread::sleep(Duration::from_millis(5)) }
    let sources = Sources { history: History::new(&client, &kept), unid: Arc::new(UnidPrices::new(&client, kept.clone(), || {})), chances: None, league_start: None, leagues: Arc::new([league.into()]) };
    let item = Arc::new(made(&data));
    let presets = create_presets(&data, &kit.tables, &item, &Options { map_search: true, ..Options::new(league) }).unwrap();
    let market = Market { client, prices: Arc::new(prices) };
    let (panel, cx) = cx.add_window_view(|_, cx| with(Panel::new(kit, Check { item, presets }, league.into(), cx), cx).with_market(market).with_prices(sources, cx));
    let _ = std::fs::remove_dir_all(kept);
    Open { panel, cx }
}
impl Open<'_> {
    pub fn step(&mut self, step: &str) {
        self.panel.update_in(self.cx, |p, w, cx| p.show(step, w, cx));
        self.cx.run_until_parked();
    }
    pub fn note(&self) -> Option<String> { self.panel.read_with(self.cx, |p, _| p.note.as_ref().map(|n| n.to_string())) }
    /// Waits for work on other threads.
    pub fn until(&mut self, what: &str, done: impl Fn(&Panel, &gpui::App) -> bool) {
        let end = Instant::now() + Duration::from_secs(20);
        while !self.panel.read_with(self.cx, |p, cx| done(p, cx)) {
            assert!(Instant::now() < end, "never: {what}");
            std::thread::sleep(Duration::from_millis(3));
            self.cx.run_until_parked();
        }
    }
}
