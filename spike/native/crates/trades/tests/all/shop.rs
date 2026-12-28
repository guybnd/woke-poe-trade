//! A made-up trade site: your ring that is up for too little, and twelve like it that ask more.
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use woke_net::client::{Client, ClientOptions, Clock};
use woke_net::http::{Request, Response, Transport};

pub const ASKS: [f64; 12] = [48., 52., 55., 55., 60., 62., 65., 70., 75., 80., 90., 120.];
/// Two hundred times as quick, so the site's rules don't hold anything up.
struct Fast(Instant);
impl Clock for Fast {
    fn now(&self) -> f64 { self.0.elapsed().as_secs_f64() * 200_000. }
    fn wall(&self) -> f64 { 1_797_854_400_000. + self.now() }
    fn sleep(&self, ms: f64) { std::thread::sleep(Duration::from_secs_f64(ms / 200_000.)) }
}
/// The ring as the site sends an item.
pub fn ring(id: &str) -> Value {
    json!({ "id": id, "name": "Storm Circle", "typeLine": "Iron Ring", "baseType": "Iron Ring", "frameType": 2, "rarity": "Rare", "icon": "", "ilvl": 81, "identified": true,
        "implicitMods": ["Adds 1 to 4 Physical Damage to Attacks"], "explicitMods": ["+94 to maximum Life", "+31 to maximum Mana", "+38% to Fire Resistance", "+35% to Lightning Resistance"] })
}
/// `asked`: every search it got. `held`: while a test has it, no answer comes.
#[derive(Clone, Default)]
pub struct Shop { pub poe2: bool, pub asked: Arc<Mutex<Vec<Value>>>, pub held: Arc<Mutex<()>> }
impl Shop {
    pub fn unit(&self) -> &'static str { if self.poe2 { "exalted" } else { "chaos" } }
    pub fn client(&self) -> Client { Client::with(ClientOptions { poe2: self.poe2, account_name: "me#1".into(), ..Default::default() }, Box::new(self.clone()), Box::new(Fast(Instant::now()))) }
}
impl Transport for Shop {
    fn send(&self, req: &Request) -> Result<Response, String> {
        drop(self.held.lock().unwrap());
        let body = if req.path.contains("/search/") {
            let q: Value = serde_json::from_str(req.body.as_deref().unwrap_or_default()).map_err(|e| e.to_string())?;
            let own = !q["query"]["filters"]["trade_filters"]["filters"]["account"].is_null();
            self.asked.lock().unwrap().push(q);
            let ids: Vec<String> = if own { vec!["own".into()] } else { std::iter::once("own".into()).chain((0..ASKS.len()).map(|i| format!("like{i}"))).collect() };
            json!({ "id": "Q", "total": ids.len(), "result": ids })
        } else {
            let ids = req.path.split("/fetch/").nth(1).and_then(|p| p.split('?').next()).unwrap_or_default();
            json!({ "result": ids.split(',').map(|id| {
                let nth = id.strip_prefix("like").and_then(|n| n.parse::<usize>().ok());
                let (price, who) = nth.map_or((15., "me#1".to_string()), |n| (ASKS[n], format!("seller{n}#1")));
                json!({ "id": id, "item": ring(id), "listing": { "indexed": woke_base::time::iso(woke_base::time::now_ms() - (nth.unwrap_or(0) as i64 * 5 + 3) * 3_600_000), "stash": { "name": "Sale", "x": 0, "y": 15 }, "price": { "type": "~price", "amount": price, "currency": self.unit() }, "account": { "name": who, "lastCharacterName": "c", "online": {} } } })
            }).collect::<Vec<_>>() })
        };
        Ok(Response { status: 200, body: body.to_string().into_bytes(), ..Default::default() })
    }
}
