//! What Boss runs, Net worth and Trades need of the rest of the app: the trade site, its
//! prices of unidentified uniques, which the price check looks up and keeps too, and PoE 2's tables.
use crate::host::lock;
use crate::items;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, Weak};
use woke_boss_runs::feature::{BossRuns, Do, Outside};
use woke_boss_runs::prices::Quote;
use woke_core::GameData;
use woke_feature::{Features, Played};
use woke_net::client::Client;
use woke_net::prices::store::Prices;
use woke_net::prices::unid::{Shop, UnidPrices, trade_url};
use woke_net::prices::units::PriceUnit;
use woke_net::prices::worth::Worth;
use woke_play::areas::Table;
use woke_settings::Game;

/// The trade site of the game played, as the overlay has it. Not held any longer than there.
struct Open { poe2: bool, client: Client, unid: Weak<UnidPrices>, prices: Weak<Prices> }
static OPEN: Mutex<Option<Open>> = Mutex::new(None);

pub fn market_is(client: &Client, unid: &Arc<UnidPrices>, prices: &Arc<Prices>) {
    *lock(&OPEN) = Some(Open { poe2: client.options().poe2, client: client.clone(), unid: Arc::downgrade(unid), prices: Arc::downgrade(prices) });
}
/// A price was looked up, by whoever asked for it.
pub fn looked_up(all: &Features) { if let Some(h) = all.get::<BossRuns>() { h.act(Do::Quoted) } }

/// What orbs are worth now, for prices of the trade site.
pub fn worth() -> Option<Worth> {
    let prices = lock(&OPEN).as_ref()?.prices.upgrade()?;
    let book = prices.book();
    Some(Worth::from_book(&book, PriceUnit::default(), &book.league))
}

/// `root`: where that game's data is.
pub struct Asks { pub root: fn(Game) -> PathBuf }
impl Asks {
    fn unid(&self, poe2: bool) -> Option<Arc<UnidPrices>> { lock(&OPEN).as_ref().filter(|o| o.poe2 == poe2)?.unid.upgrade() }
    pub fn data(&self, game: Game) -> Option<Arc<GameData>> { items::of(game, self.root) }
}
impl woke_jewels::feature::Outside for Asks {
    fn data(&self, game: Game) -> Option<Arc<GameData>> { self.data(game) }
    fn client(&self, poe2: bool) -> Option<Client> { Some(lock(&OPEN).as_ref().filter(|o| o.poe2 == poe2)?.client.clone()) }
}
impl woke_trades::feature::Outside for Asks {
    fn data(&self, game: Game) -> Option<Arc<GameData>> { self.data(game) }
    fn client(&self, poe2: bool) -> Option<Client> { Some(lock(&OPEN).as_ref().filter(|o| o.poe2 == poe2)?.client.clone()) }
}
impl woke_builds::feature::Outside for Asks {
    fn data(&self, game: Game) -> Option<Arc<GameData>> { self.data(game) }
    fn pictures(&self) -> std::path::PathBuf { crate::paths::data() }
}
impl Outside for Asks {
    fn uniques(&self) -> Option<Vec<u8>> { std::fs::read((self.root)(Game::Poe2).join("data/poe2/uniques.json")).ok() }
    fn quote(&self, played: &Played, name: &str) -> Option<Quote> {
        let q = self.unid(played.poe2())?.get(&played.league, played.league_start.map(|t| t as f64), name)?;
        Some(Quote { chaos: q.chaos?, listings: q.listings as f64, at: q.ts })
    }
    fn too_few(&self, played: &Played, name: &str) -> Option<f64> { self.unid(played.poe2())?.too_few(&played.league, played.league_start.map(|t| t as f64), name) }
    fn check(&self, played: &Played, name: &str) {
        let (Some(unid), Some(data), Some(worth)) = (self.unid(played.poe2()), self.data(played.game), worth()) else { return };
        unid.ask(&Shop { data, league: played.league.to_string(), worth }, name);
    }
    fn is_asked(&self, name: &str) -> bool { let unid = lock(&OPEN).as_ref().and_then(|o| o.unid.upgrade()); unid.is_some_and(|u| u.is_pending(name)) }
    fn look_up(&self, played: &Played, names: &[String]) {
        let (Some(unid), Some(data)) = (self.unid(played.poe2()), self.data(played.game)) else { return };
        let Some(worth) = worth() else { return };
        unid.request(&Shop { data, league: played.league.to_string(), worth }, &names.iter().map(String::as_str).collect::<Vec<_>>());
    }
    fn stop(&self) { let unid = lock(&OPEN).as_ref().and_then(|o| o.unid.upgrade()); if let Some(u) = unid { u.stop() } }
    fn unid_page(&self, played: &Played, name: &str) -> Option<String> {
        let client = lock(&OPEN).as_ref().filter(|o| o.poe2 == played.poe2())?.client.clone();
        Some(trade_url(&client, &*self.data(played.game)?, &played.league, name, false))
    }
}
impl woke_net_worth::feature::Outside for Asks {
    fn data(&self, game: Game) -> Option<Arc<GameData>> { Asks::data(self, game) }
    fn areas(&self) -> Option<Table> { Table::read(&std::fs::read((self.root)(Game::Poe2).join("data/poe2/areas.json")).ok()?).ok() }
    fn client(&self, game: Game) -> Option<Client> { lock(&OPEN).as_ref().filter(|o| o.poe2 == (game == Game::Poe2)).map(|o| o.client.clone()) }
    fn unid(&self, name: &str, league: &str, start: Option<i64>) -> Option<f64> { Asks::unid(self, false)?.get(league, start.map(|t| t as f64), name)?.chaos }
}
