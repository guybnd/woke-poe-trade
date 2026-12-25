//! What the Ctrl + Space search finds: prices, items, tools, settings and
//! answers for the words typed, in either game. No window code. `Search` keeps
//! what it read between two keys pressed; the window asks it on a thread of its own.
macro_rules! re {
    ($text:expr) => {{
        static RE: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new($text).expect("a fixed pattern"));
        &*RE
    }};
}

pub mod answers;
pub mod found;
pub mod groups;
pub mod items;
pub mod kept;
pub mod lines;
pub mod menu;
pub mod mods;
pub use woke_search_rows::text;
pub mod world;

use found::{Entry, Section, grouped};
use groups::{CLOSEST, WEB};
use items::{Corrupted, Stock};
use lines::{HELP, Lines};
use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use text::{MIN_QUERY, Typed, letters, letters_of, norm};
use woke_net::prices::list::List;
use woke_search_rows::{Card, Cx, Offers};
use woke_settings::Settings;
use world::World;

/// Something read from a site once it's asked for: whoever draws the search
/// starts it when it sees a card that waits for it (`answers::EXCHANGE`).
#[derive(Clone, Default)]
pub enum Reading<T> { #[default] Waiting, Failed, Read(Arc<T>) }

/// Everything a search is answered from, beside the game's data.
pub struct Ask<'a> {
    pub cx: Cx<'a>,
    pub settings: &'a Settings,
    /// The other tools' rows.
    pub offers: &'a [Arc<dyn Offers>],
    pub corrupted: Corrupted,
    /// PoE 2's Currency Exchange.
    pub exchange: Reading<woke_net::prices::exchange::Exchange>,
    pub version: &'a str,
    /// In percent.
    pub ui_size: u32,
}

pub struct Search { pub world: World, stock: Mutex<Option<(Arc<List>, Arc<Stock>)>> }
impl Search {
    pub fn new(world: World) -> Search { Search { world, stock: Mutex::default() } }

    /// The price list ready to be searched, made again for each new one.
    pub fn stock(&self, list: &Arc<List>) -> Arc<Stock> {
        let mut had = self.stock.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((of, s)) = &*had && Arc::ptr_eq(of, list) { return s.clone() }
        let made = Arc::new(Stock::new(list));
        *had = Some((list.clone(), made.clone()));
        made
    }

    /// Every group of a search, in order, each in full.
    pub fn find(&self, typed: &str, ask: &Ask) -> Vec<Section> {
        let cx = &ask.cx;
        let stock = self.stock(&cx.prices.list);
        let examples = || grouped(answers::examples(&self.world, ask));
        if typed.trim() == HELP { return examples() }
        if letters_of(typed) < MIN_QUERY {
            let entry = ask.settings.widget("woke-search");
            let mut out = Lines::read(entry, cx.poe2).sections(cx, &stock, &|n| answers::items(&self.world, n, cx));
            out.extend(examples());
            return out;
        }
        let q = Typed::new(typed);
        let (mut answer, mut cards, mut web) = (vec![], vec![], vec![]);
        for s in grouped(answers::all(&self.world, typed, ask)) {
            match s.label.as_str() { "Answer" => answer.push(s), WEB => web.push(s), _ => cards.push(s) }
        }
        let (mut items, bases) = items::sections(&self.world, cx, &stock, ask.corrupted, typed);
        let tools = menu::tools(ask.settings, &q);
        // An item named just what was typed keeps its price first.
        let exact = items.iter().flat_map(|s| &s.entries).any(|e| norm(&e.name) == q.norm);
        let lead = !exact && menu::leads(&tools, &q);
        let tools = Section::new("Tools", tools);
        items.extend(cards);
        items.retain(|s| !s.entries.is_empty());
        exact_first(typed, &q, &mut items);
        // A command and a setting of the same name: the command does more.
        let does = menu::commands(ask, &q);
        let mut rows = menu::settings(ask.settings, typed);
        let named: HashSet<String> = does.entries.iter().map(|e| e.name.to_lowercase()).collect();
        rows.entries.retain(|e| !named.contains(&e.name.to_lowercase()));
        let (first, last) = if lead { (Some(tools), None) } else { (None, Some(tools)) };
        let mut out: Vec<Section> = answer.into_iter().chain(first).chain(items).chain(last).chain([does, rows]).chain(web).filter(|s| !s.entries.is_empty()).collect();
        out = items::tuck_under_bases(&self.world, &bases, out);
        // Only pages on the web: the name a letter or two away comes first.
        if out.iter().all(|s| s.label == WEB) && let Some(near) = items::nearest(&self.world, cx, &stock, typed, |n| answers::items(&self.world, n, cx)) { out.insert(0, near) }
        out
    }
}

/// Nothing found but a guess at the name, and pages on the web.
pub fn no_match(sections: &[Section]) -> bool { !sections.is_empty() && sections.iter().all(|s| s.label == WEB || s.label == CLOSEST) }

/// The group with exactly the name typed goes ahead of groups that only have
/// the words inside others: the map "Hive" before "The Hive of Knowledge".
fn exact_first(typed: &str, q: &Typed, sections: &mut [Section]) {
    let Some(at) = sections.iter().position(|s| s.entries.iter().any(|e| norm(&e.name) == q.norm)) else { return };
    let start = letters(typed);
    let inside = |e: &Entry| q.on(&e.name) == Some(2) && !letters(&e.name).starts_with(&start);
    let to = sections[..at].iter().rposition(|s| !s.entries.iter().all(inside)).map_or(0, |i| i + 1);
    sections[to..=at].rotate_right(1);
}

/// The answers of one kind, for a test.
pub fn cards(search: &Search, typed: &str, ask: &Ask) -> Vec<Card> { answers::all(&search.world, typed, ask) }
