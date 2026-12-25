//! What Scrying needs of the rest of the app: the trade site's prices of Scrying Orbs, and
//! the ids its areas have there.
use crate::boss_runs::{self, Asks};
use crate::host::{Host, lock};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock, Weak};
use woke_core::{GameData, Namespace};
use woke_feature::Played;
use woke_net::client::{Client, trade_link};
use woke_net::prices::unid::{Shop, UnidPrices, Wares};
use woke_scrying::feature::{Do, Outside, Scrying};
use woke_scrying::scry::{Quote, label, trade_query};

/// The trade site as PoE 1 is played, and its orbs' prices once they are asked for.
struct Open { client: Client, host: Weak<Host>, orbs: OnceLock<Arc<UnidPrices>> }
static OPEN: Mutex<Option<Open>> = Mutex::new(None);

const ORBS: Wares = Wares { files: ["orb-prices.json"; 2], search: |data, map| Some((trade_query(&area(data, label(map))?), 1)) };
fn area(data: &GameData, name: &str) -> Option<String> { data.items_by_ref(Namespace::Area, name)?.first()?.trade_disc.clone() }

pub fn market_is(client: &Client, host: &Arc<Host>) {
    let open = (!client.options().poe2).then(|| Open { client: client.clone(), host: Arc::downgrade(host), orbs: OnceLock::new() });
    // The last one's end waits for nobody, but not with the lock held.
    let _last = std::mem::replace(&mut *lock(&OPEN), open);
}
fn orbs() -> Option<Arc<UnidPrices>> {
    let open = lock(&OPEN);
    let Open { client, host, orbs } = open.as_ref()?;
    Some(orbs.get_or_init(|| {
        let host = host.clone();
        Arc::new(UnidPrices::of(ORBS, client, crate::paths::kept(), move || if let Some(h) = host.upgrade().and_then(|h| h.features.get::<Scrying>()) { h.act(Do::Quoted) }))
    }).clone())
}

/// The game's items are found the same way as for Boss runs.
pub struct Trade(pub Asks);
impl Trade {
    fn shop(&self, played: &Played) -> Option<Shop> { Some(Shop { data: self.0.data(played.game)?, league: played.league.to_string(), worth: boss_runs::worth()? }) }
}
impl Outside for Trade {
    fn areas(&self, played: &Played, names: &[String]) -> Option<HashMap<String, String>> {
        let data = self.0.data(played.game)?;
        Some(names.iter().filter_map(|n| Some((n.clone(), area(&data, n)?))).collect())
    }
    fn quote(&self, played: &Played, map: &str) -> Option<Quote> {
        let q = orbs()?.get(&played.league, None, map)?;
        Some(Quote { chaos: q.chaos?, listings: q.listings, ninja: false, at: q.ts })
    }
    fn is_none_listed(&self, played: &Played, map: &str) -> bool { orbs().is_some_and(|o| o.none_listed(&played.league, map)) }
    fn is_asked(&self, map: &str) -> bool { orbs().is_some_and(|o| o.is_pending(map)) }
    fn look_up(&self, played: &Played, maps: &[String]) {
        if let (Some(orbs), Some(at)) = (orbs(), self.shop(played)) { orbs.request(&at, &maps.iter().map(String::as_str).collect::<Vec<_>>()) }
    }
    fn ask(&self, played: &Played, map: &str) { if let (Some(orbs), Some(at)) = (orbs(), self.shop(played)) { orbs.ask(&at, map) } }
    fn stop(&self) { if let Some(o) = lock(&OPEN).as_ref().and_then(|o| o.orbs.get().cloned()) { o.stop() } }
    fn page(&self, played: &Played, area: &str) -> Option<String> {
        let client = lock(&OPEN).as_ref()?.client.clone();
        Some(trade_link(&client.options(), &played.league, &trade_query(area), None))
    }
}
