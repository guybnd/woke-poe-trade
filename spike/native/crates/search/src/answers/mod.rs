//! Answers: cards that lookups give for what was typed. Each kind is a function
//! in a list; the other tools' come from their own crates (`Offers`).
use crate::Ask;
use crate::world::World;
use woke_search_rows::{Card, Cx, Offers, Section, Action};

mod cards;
mod classes;
mod craft;
mod farm;
mod gear;
mod gems;
mod jewels;
mod keywords;
mod league;
mod passives;
mod poe2;
mod pool;
mod quality;
mod quest;
mod skills;
pub mod small;
mod stash;
mod sums;
mod times;
mod trade;
mod uniques;
mod worth;

/// What it's asked for, and in what order the cards come.
pub struct Kind { pub id: &'static str, pub order: i32, pub look: Look }
type Look = fn(&World, &str, &Ask) -> Vec<Card>;
const fn k(order: i32, id: &'static str, look: Look) -> Kind { Kind { id, order, look } }

const POE1: &[Kind] = &[
    k(0, "calc", sums::calc), k(10, "currency", sums::currency), k(20, "countdowns", times::poe1),
    k(50, "vaults", league::vaults), k(70, "div-cards", cards::sets), k(80, "map-cards", cards::by_map), k(90, "recipes", league::recipes),
    k(100, "flips", farm::flips), k(110, "crafts", craft::look_up), k(120, "map-bonus", farm::map_bonus), k(130, "beast-recipes", craft::beasts),
    k(140, "gems", gems::sources), k(150, "vaal-gems", gems::vaal),
    k(160, "passive-lists", passives::lists), k(170, "passive-tree", passives::look_up), k(180, "ring-anoints", passives::rings), k(190, "anoints", passives::anoints),
    k(200, "megalo", jewels::searcher), k(210, "forbidden", jewels::forbidden), k(220, "watchers-eye", jewels::watchers_eye), k(230, "pantheon", gems::pantheon),
    k(260, "betrayal", league::betrayal), k(270, "viscera", league::viscera), k(340, "valdo", league::valdo),
    k(350, "unique-lists", uniques::look_up), k(360, "gear-lists", gear::look_up), k(370, "skill-lists", skills::look_up),
    k(380, "keywords", keywords::look_up), k(390, "trade-words", trade::words), k(400, "affix-names", trade::affixes),
    k(410, "quality", quality::look_up), k(420, "regex-words", stash::look_up),
    k(430, "sums", sums::others), k(431, "history", worth::history), k(432, "compare", worth::compare), k(440, "quest-items", quest::look_up),
    k(450, "keys", small::keys), k(460, "web", small::web),
];
/// After every tool's (100, unless it says otherwise).
const LAST: i32 = 1000;
const POE2: &[Kind] = &[
    k(-20, "calc", sums::calc), k(-10, "currency", sums::currency),
    k(10, "items", |w, typed, ask| items(w, typed, &ask.cx)), k(20, "mod-tiers", poe2::mod_tiers::look_up), k(24, "exchange", poe2::exchange::look_up), k(26, "atlas", poe2::maps::atlas), k(28, "maps", poe2::maps::look_up), k(30, "uncut-gems", poe2::uncut::look_up), k(30, "web", small::web), k(40, "answers", times::poe2),
    k(40, "omens", poe2::omens::look_up), k(42, "essences", poe2::essences::look_up), k(44, "corruption", poe2::corruption::look_up), k(45, "socketables", poe2::socketables::look_up), k(52, "juice", poe2::waystones::juice),
    k(55, "unique-lists", uniques::look_up), k(56, "gear-lists", gear::look_up), k(57, "skill-lists", skills::look_up),
    k(58, "trade-words", trade::words), k(59, "affix-names", trade::affixes), k(59, "charms", poe2::charms::look_up), k(60, "trials", poe2::trials::look_up), k(60, "unid", poe2::unid::look_up), k(60, "waystone-mods", poe2::waystones::look_up),
    k(61, "quality", quality::look_up), k(62, "regex-words", stash::look_up), k(63, "price-1", sums::others), k(63, "price-2", worth::history), k(63, "price-3", worth::compare),
    k(65, "instill", passives::anoints), k(65, "keywords", keywords::look_up), k(65, "mechanics", poe2::mechanics::look_up), k(70, "quest-items", quest::look_up), k(70, "tree", passives::look_up), k(75, "megalo", jewels::searcher), k(76, "mageblood", jewels::mageblood),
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
pub fn items(w: &World, typed: &str, cx: &Cx) -> Vec<Card> { poe2::items::look_up(w, typed, cx) }
/// Things to try, in the empty box.
pub fn examples(w: &World, ask: &Ask) -> Vec<Card> { small::examples(w, ask) }
pub use cards::card_page;
pub use small::placeholder;
/// The group of the cards that wait for `Ask::exchange`.
pub use league::viscera_text;
pub use poe2::exchange::GROUP as EXCHANGE;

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
