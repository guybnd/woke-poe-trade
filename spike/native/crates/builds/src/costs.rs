//! What a build costs: its uniques at poe.ninja's prices, and how many rares it
//! needs, since a rare's price is in its mods.
use std::sync::Arc;
use woke_core::parser::item::ItemRarity;
use woke_core::{GameData, ParsedItem, parse};
use woke_net::prices::book::PriceBook;
use woke_net::related::without_runic;
use woke_pob::in_use::real;
use woke_pob::item::Item;
use woke_pob::model::{is_gear, slot_label};
use woke_pob::parse::{Details, Tree};

/// In chaos.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Price { pub low: f64, /** Above `low` when only the name is known and its variants differ. */ pub high: Option<f64> }
#[derive(Clone, Debug)]
pub struct Cost { /** As shown: "Body", or "Tree" for a jewel. */ pub slot: String, pub item: Arc<Item>, /** None: a rare, or a unique poe.ninja has no price for. */ pub price: Option<Price> }
#[derive(Clone, Debug)]
pub struct Stage {
    pub title: String,
    /// Dearest first.
    pub uniques: Vec<Cost>,
    pub unpriced: Vec<Cost>,
    pub rares: Vec<Cost>,
    /// The lowest price of each unique together.
    pub chaos: f64,
    /// Some have a range or no price, so the total is where it starts.
    pub at_least: bool,
}

/// A currency of that name is no Foulborn copy of a unique.
const FOULBORN_ITEMS: [&str; 3] = ["Foulborn Exalted Orb", "Foulborn Orb of Augmentation", "Foulborn Regal Orb"];
pub fn is_foulborn(name: &str) -> bool { name.starts_with("Foulborn ") && !FOULBORN_ITEMS.contains(&name) }

/// A unique's price as the price check finds it, so its links and version count.
/// A Foulborn one goes by its name, which the price check's lookup drops.
pub fn unique_price(book: &PriceBook, data: &GameData, item: &Item) -> Option<Price> {
    let read = parse(data, &item.game_text()).ok();
    let exact = |i: &ParsedItem| (i.rarity == Some(ItemRarity::Unique) && !is_foulborn(&item.name)).then(|| book.for_item(i)).flatten();
    if let Some(found) = read.as_ref().and_then(exact) { return Some(Price { low: found.row.chaos, high: None }) }
    let all = without_runic(book.variants("UNIQUE", &item.name));
    let low = all.iter().map(|r| r.chaos).reduce(f64::min)?;
    let high = all.iter().map(|r| r.chaos).fold(low, f64::max);
    Some(Price { low, high: (high > low).then_some(high) })
}

/// Each set of gear, with the jewels of its tree. Reads every unique as the price check does: not on a window's thread.
pub fn stages(d: &Details, price: impl Fn(&Item) -> Option<Price>) -> Vec<Stage> {
    let (sets, trees) = (real(&d.item_sets), real(&d.trees));
    sets.iter().map(|set| {
        let (mut uniques, mut unpriced, mut rares) = (vec![], vec![], vec![]);
        let mut add = |slot: &str, item: &Arc<Item>| {
            let price = price(item);
            if price.is_some() { &mut uniques } else { &mut unpriced }.push(Cost { slot: slot.into(), item: item.clone(), price });
        };
        for s in set.slots.iter().filter(|s| is_gear(&s.slot)) {
            if s.item.rarity == "RARE" { rares.push(Cost { slot: slot_label(&s.slot).into(), item: s.item.clone(), price: None }) }
            else if s.item.unique() { add(slot_label(&s.slot), &s.item) }
        }
        // Jewels go with the tree of the same name, or the only one.
        let only = || (sets.len() == 1).then(|| trees.iter().find(|t| t.is_active).or(trees.first())).flatten();
        let tree: Option<&&Tree> = trees.iter().find(|t| t.title == set.title).or_else(only);
        for jewel in tree.iter().flat_map(|t| &t.jewels).filter(|j| j.unique()) { add("Tree", jewel) }
        let low = |c: &Cost| c.price.map_or(0., |p| p.low);
        uniques.sort_by(|a, b| low(b).total_cmp(&low(a)));
        Stage {
            title: set.title.clone(), chaos: uniques.iter().map(low).sum(), rares,
            at_least: uniques.iter().any(|c| c.price.is_some_and(|p| p.high.is_some())) || !unpriced.is_empty(), uniques, unpriced,
        }
    }).collect()
}
