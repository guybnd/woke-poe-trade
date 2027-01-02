//! What the campaign answers in the Ctrl + Space search, against today's
//! (goldens/campaign/search.golden.ts).
use serde_json::{Value, json};
use std::path::Path;
use std::sync::Arc;
use woke_campaign::feature::TIMER;
use woke_campaign::offers;
use woke_core::data::{Game, GameData};
use woke_net::prices::book::PriceBook;
use woke_search_rows::{Card, Cx, Offers, Prices};

fn read(game: &str) -> Vec<Value> {
    let file = std::fs::File::open(Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../goldens/campaign/search-{game}.json.gz"))).unwrap();
    serde_json::from_reader(flate2::read::GzDecoder::new(file)).unwrap()
}
struct Search { all: Vec<Arc<dyn Offers>>, data: Arc<GameData>, prices: Prices, poe2: bool }
impl Search {
    fn new(poe2: bool) -> Search {
        let data = Arc::new(GameData::load(&Search::root(), if poe2 { Game::Poe2 } else { Game::Poe1 }).unwrap());
        Search { all: offers::all(), data, prices: Prices::new(Arc::new(PriceBook::empty("Mirage", poe2))), poe2 }
    }
    fn root() -> std::path::PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public") }
    fn ask(&self, id: &str, typed: &str, now: f64, timer: &Value) -> Vec<Card> {
        let root = Search::root();
        let tool = |k: &str| (k == TIMER && !timer.is_null()).then(|| json!({ "poe2": timer }));
        let cx = Cx { poe2: self.poe2, league: "", league_start: None, now, prices: &self.prices, rates: self.prices.book.rates(Default::default()), data: &self.data, root: &root, on: &|_| true, unid: &|_| None, checked: &|_| Default::default(), tool: &tool, ran: None };
        self.all.iter().find(|o| o.id() == id).unwrap().look_up(typed, &cx)
    }
}
#[test]
fn as_today() {
    for poe2 in [false, true] {
        let s = Search::new(poe2);
        let (mut wrong, mut found) = (vec![], 0);
        let cases = read(if poe2 { "poe2" } else { "poe1" });
        for c in &cases {
            let (kind, q) = (c[0].as_str().unwrap(), &c[1]);
            let ours = match kind {
                "words" => json!(!s.ask("run-timer", q.as_str().unwrap(), 0., &json!({})).is_empty()),
                "run-timer" => serde_json::to_value(&s.ask("run-timer", "pb", q["at"].as_f64().unwrap(), &q["st"])[0]).unwrap(),
                _ => serde_json::to_value(s.ask(kind, q.as_str().unwrap(), 0., &Value::Null)).unwrap(),
            };
            found += usize::from(ours.as_array().is_some_and(|l| !l.is_empty()));
            if ours != c[2] { wrong.push(format!("{kind} {:.80}\n  ours  {ours}\n  today {}", q.to_string(), c[2])) }
        }
        assert!(wrong.is_empty(), "{} of {} differ\n{}", wrong.len(), cases.len(), wrong.iter().take(6).map(|w| w.chars().take(3000).collect::<String>()).collect::<Vec<_>>().join("\n"));
        assert!(found > 200, "{found}");
        // Nothing of the other game, and no run timer that is off.
        let other = if poe2 { "zones" } else { "campaign" };
        assert!(s.ask(other, "the riverbank", 0., &Value::Null).is_empty() && s.ask(other, "the coast", 0., &Value::Null).is_empty());
        assert!(s.ask("run-timer", "pb", 0., &Value::Null).is_empty());
    }
}
