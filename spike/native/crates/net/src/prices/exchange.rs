//! PoE 2's Currency Exchange as poe.ninja reads it: what a currency trades at
//! against Divine, Exalted and Chaos Orbs. Bought with one and sold for another
//! it can come back worth more: a flip.
use super::poe2::per_primary;
use crate::js::encode_uri_component;
use serde_json::Value;

/// The orbs it's traded against.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Orb { Divine, Exalted, Chaos }
impl Orb {
    pub const ALL: [Orb; 3] = [Orb::Divine, Orb::Exalted, Orb::Chaos];
    fn id(self) -> &'static str { match self { Orb::Divine => "divine", Orb::Exalted => "exalted", Orb::Chaos => "chaos" } }
    pub fn name(self) -> &'static str { match self { Orb::Divine => "Divine Orb", Orb::Exalted => "Exalted Orb", Orb::Chaos => "Chaos Orb" } }
    pub fn short(self) -> &'static str { match self { Orb::Divine => "div", Orb::Exalted => "ex", Orb::Chaos => "c" } }
}
/// `rate`: how many orbs one trades for. `volume`: what goes through it a day, in divines.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pair { pub orb: Orb, pub rate: f64, pub volume: f64 }
#[derive(Clone, Debug, PartialEq)]
pub struct Traded { pub name: String, pub pairs: Vec<Pair> }
/// `divines`: what each orb is worth, as `Orb::ALL`.
#[derive(Clone, Debug, PartialEq)]
pub struct Exchange { pub items: Vec<Traded>, pub divines: [f64; 3] }

/// Under so many divines a day a rate means nothing: a pair read "+235%" through 1.4.
pub const THIN: f64 = 10.;
/// A flip worth a look, before the exchange's gold fee.
pub const WORTH: f64 = 0.05;
/// How many of the busiest are read.
const BUSIEST: usize = 25;
/// How long a reading stands (ms).
pub const KEEP: f64 = 15. * 60_000.;

#[derive(Clone, Copy, Debug)]
pub struct Flip { pub buy: Pair, pub sell: Pair, pub gain: f64 }

impl Exchange {
    /// `ask`: a path of poe.ninja's, its answer. One after the other, so it isn't asked 25 times at once.
    pub fn read(league: &str, mut ask: impl FnMut(&str) -> Result<Value, String>) -> Result<Exchange, String> {
        const BASE: &str = "/poe2/api/economy/exchange/current";
        let league = encode_uri_component(league);
        let all = ask(&format!("{BASE}/overview?league={league}&type=Currency"))?;
        let core = &all["core"];
        let worth = |o: Orb| { let (orb, div) = (per_primary(core, o.id())?, per_primary(core, "divine")?); Some(div / orb) };
        let [Some(d), Some(e), Some(c)] = Orb::ALL.map(worth) else { return Err("no divine rates".into()) };
        // Volume is in the orb the answer is priced in.
        let volume = per_primary(core, "divine").unwrap_or(0.);
        let mut busy: Vec<&Value> = all["lines"].as_array().into_iter().flatten().collect();
        busy.sort_by(|a, b| b["volumePrimaryValue"].as_f64().unwrap_or(0.).total_cmp(&a["volumePrimaryValue"].as_f64().unwrap_or(0.)));
        let items = all["items"].as_array().map_or(&[][..], |i| i);
        let known = busy.into_iter().filter(|l| l["id"] != "divine").filter_map(|l| { let i = items.iter().find(|i| i["id"] == l["id"])?; Some((i["name"].as_str()?, i["detailsId"].as_str()?)) });
        let read = |v: &Value| v["pairs"].as_array().into_iter().flatten().filter_map(|p| {
            let orb = Orb::ALL.into_iter().find(|o| p["id"] == o.id())?;
            Some(Pair { orb, rate: p["rate"].as_f64().filter(|r| *r > 0.)?, volume: p["volumePrimaryValue"].as_f64().unwrap_or(0.) * volume })
        }).collect();
        let items: Vec<Traded> = known.take(BUSIEST).filter_map(|(name, id)| ask(&format!("{BASE}/details?league={league}&type=Currency&id={}", encode_uri_component(id))).ok().map(|v| Traded { name: name.into(), pairs: read(&v) })).collect();
        if items.is_empty() { Err("no pairs read".into()) } else { Ok(Exchange { items, divines: [d, e, c] }) }
    }
    pub fn divines(&self, orb: Orb) -> f64 { self.divines[orb as usize] }
    /// Bought where it's cheapest and sold where it's dearest, both with enough traded.
    pub fn flip(&self, t: &Traded) -> Option<Flip> {
        let at = |p: &Pair| p.rate * self.divines(p.orb);
        let mut legs: Vec<&Pair> = t.pairs.iter().filter(|p| p.volume >= THIN && p.orb.name() != t.name).collect();
        legs.sort_by(|a, b| at(a).total_cmp(&at(b)));
        let [buy, .., sell] = &legs[..] else { return None };
        Some(Flip { buy: **buy, sell: **sell, gain: at(sell) / at(buy) - 1. })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn a_flip_is_bought_cheap_and_sold_dear() {
        // Priced in exalts: 400 a divine, 2 a chaos.
        let ask = |path: &str| Ok(if path.contains("/overview") {
            json!({ "core": { "primary": "exalted", "rates": { "divine": 0.0025, "chaos": 0.5 } }, "items": [{ "id": "divine", "name": "Divine Orb", "detailsId": "divine-orb" }, { "id": "annul", "name": "Orb of Annulment", "detailsId": "orb-of-annulment" }],
                "lines": [{ "id": "divine", "volumePrimaryValue": 9e9 }, { "id": "annul", "volumePrimaryValue": 1e6 }] })
        } else {
            assert!(path.ends_with("&id=orb-of-annulment"));
            json!({ "pairs": [{ "id": "divine", "rate": 0.2, "volumePrimaryValue": 40000 }, { "id": "exalted", "rate": 64, "volumePrimaryValue": 40000 }, { "id": "chaos", "rate": 90, "volumePrimaryValue": 400 }] })
        });
        let e = Exchange::read("Standard", ask).unwrap();
        assert_eq!((e.divines, e.items.len()), ([1., 0.0025, 0.005], 1));
        let f = e.flip(&e.items[0]).unwrap();
        assert_eq!((f.buy.orb, f.sell.orb, (f.gain * 1000.).round()), (Orb::Exalted, Orb::Divine, 250.));
        assert!(Exchange::read("Standard", |_| Ok(json!({}))).is_err());
    }
}
