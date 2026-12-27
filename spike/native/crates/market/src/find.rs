//! The search of every price, whatever the filters (search.ts, `searchPrices`).
use crate::moves::Corrupted;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use woke_net::prices::list::{Item, List};
use woke_net::related::locale_cmp;
use woke_search_rows::text::Typed;

/// So many items, each with all its variants.
pub const MOST: usize = 30;
/// One item: its prices, the dearest first.
#[derive(Clone, Debug, PartialEq)]
pub struct Found { pub kind: Arc<str>, pub name: Arc<str>, pub variants: Vec<Item> }

/// Enough letters to search by.
pub fn searches(typed: &str) -> bool { typed.trim().encode_utf16().count() >= 2 }

/// The best matches first, then the dearest.
pub fn find(list: &List, typed: &str, corrupted: Corrupted) -> Vec<Found> {
    let typed = Typed::new(typed);
    if typed.is_short() { return vec![] }
    let mut found: Vec<(u8, Found)> = vec![];
    let mut at: HashMap<(&str, &str), usize> = HashMap::new();
    // poe.ninja sends Currency and Fragment in two feeds: a row can be there twice.
    let mut seen = HashSet::new();
    for i in list.items.iter().filter(|i| corrupted.lets(i)) {
        let Some(rank) = typed.on(&i.name) else { continue };
        if !seen.insert(i.key()) { continue }
        let k = *at.entry((&i.kind, &i.name)).or_insert_with(|| { found.push((rank, Found { kind: i.kind.clone(), name: i.name.clone(), variants: vec![] })); found.len() - 1 });
        found[k].1.variants.push(i.clone());
    }
    for (_, f) in &mut found { f.variants.sort_by(|a, b| b.chaos.total_cmp(&a.chaos)) }
    found.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| b.1.variants[0].chaos.total_cmp(&a.1.variants[0].chaos)).then_with(|| locale_cmp(&a.1.name, &b.1.name)));
    found.truncate(MOST);
    found.into_iter().map(|f| f.1).collect()
}
