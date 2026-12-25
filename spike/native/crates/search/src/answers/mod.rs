//! Answers: cards that lookups give for what was typed. Each kind is a function
//! in a list; the other tools' come from their own crates (`Offers`).
use crate::Ask;
use crate::world::World;
use woke_search_rows::{Card, Cx, Offers, Section, Action};

mod classes;
mod league;
mod quality;
mod small;
mod sums;
mod times;

/// What it's asked for, and in what order the cards come.
pub struct Kind { pub id: &'static str, pub order: i32, pub look: Look }
type Look = fn(&World, &str, &Ask) -> Vec<Card>;
const fn k(order: i32, id: &'static str, look: Look) -> Kind { Kind { id, order, look } }

const POE1: &[Kind] = &[
    k(0, "calc", sums::calc), k(10, "currency", sums::currency), k(20, "countdowns", times::poe1),
    k(50, "vaults", league::vaults), k(90, "recipes", league::recipes),
    k(260, "betrayal", league::betrayal), k(270, "viscera", league::viscera), k(340, "valdo", league::valdo),
    k(410, "quality", quality::look_up), k(430, "sums", sums::others),
    k(450, "keys", small::keys), k(460, "web", small::web),
];
/// After every tool's (100, unless it says otherwise).
const LAST: i32 = 1000;
const POE2: &[Kind] = &[
    k(-20, "calc", sums::calc), k(-10, "currency", sums::currency), k(30, "web", small::web), k(40, "answers", times::poe2),
    k(100, "quality", quality::look_up), k(100, "sums", sums::others),
    k(LAST + 10, "keys", small::keys),
];

pub fn all(w: &World, typed: &str, ask: &Ask) -> Vec<Card> {
    enum One<'a> { Own(&'a Kind), Tool(&'a dyn Offers) }
    let poe2 = ask.cx.poe2;
    let own = if poe2 { POE2 } else { POE1 };
    let mut list: Vec<(i32, &str, One)> = own.iter().map(|k| (k.order, k.id, One::Own(k))).chain(ask.offers.iter().map(|o| (o.order(poe2), o.id(), One::Tool(&**o)))).collect();
    list.sort_by_key(|l| (l.0, l.1));
    list.iter().flat_map(|l| match &l.2 { One::Own(k) => (k.look)(w, typed, ask), One::Tool(o) => o.look_up(typed, &ask.cx) }).collect()
}
/// PoE 2's item cards for a name.
pub fn items(_w: &World, _typed: &str, _cx: &Cx) -> Vec<Card> { vec![] }
/// Things to try, in the empty box.
pub fn examples(w: &World, ask: &Ask) -> Vec<Card> { small::examples(w, ask) }
pub use small::placeholder;

/// A table of today's app that isn't in the game's files (goldens/search/tables.golden.ts).
fn table<T: serde::de::DeserializeOwned>(poe2: bool, name: &str) -> T {
    static ALL: [std::sync::OnceLock<std::collections::HashMap<String, Box<serde_json::value::RawValue>>>; 2] = [const { std::sync::OnceLock::new() }; 2];
    let text = if poe2 { "{}" } else { include_str!("../../data/answers-poe1.json") };
    let all = ALL[poe2 as usize].get_or_init(|| serde_json::from_str(text).expect("the tables"));
    all.get(name).and_then(|t| serde_json::from_str(t.get()).ok()).unwrap_or_else(|| panic!("no table {name}"))
}
/// The address of a page on the game's database site.
fn db_page(poe2: bool, name: &str) -> String {
    format!("https://{}/us/{}", if poe2 { "poe2db.tw" } else { "poedb.tw" }, woke_net::js::encode_uri_component(&name.replace('\'', "").replace(' ', "_")))
}
