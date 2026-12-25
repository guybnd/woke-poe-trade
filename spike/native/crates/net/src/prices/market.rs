//! Every row the Market lists, at the price the windows count: one that looks
//! fake counts at its usual price, or not at all.
use super::book::{PriceBook, Row};
use super::trust::{CardChances, Category, category_gaps, category_of_type, held_price, league_days, with_drop_rate};
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct Counted {
    pub kind: Arc<str>,
    /// As poe.ninja has it.
    pub row: Row,
    pub chaos: f64,
    /// Of the last 7 days, those without a price.
    pub gaps: u32,
}

/// PoE 1. In the book's order, which settles who comes first of the same name.
pub fn counted(book: &PriceBook, cards: Option<&CardChances>) -> Vec<Counted> {
    let blocks: Vec<(Arc<str>, Vec<Row>)> = book.blocks.iter().filter(|b| !b.lookup_only && b.kind != "BaseType").map(|b| (b.kind.as_str().into(), book.rows(b))).collect();
    let days = blocks.iter().map(|b| league_days(&b.1)).max().unwrap_or(0);
    let deck = blocks.iter().flat_map(|b| &b.1).find(|r| r.name == "Stacked Deck" && r.chaos > 0.0).map(|r| r.chaos);
    let mut out = vec![];
    for (kind, rows) in blocks {
        let own = league_days(&rows).min(days);
        let category = category_of_type(&kind);
        for row in rows {
            let mut chaos = row.chaos;
            if category != Category::Gear {
                let mut held = held_price(&row, own, category, false);
                if category == Category::Cards && let Some(cards) = cards {
                    held = with_drop_rate(chaos, held, cards.chance(&row.name), deck);
                }
                match held.map(|h| h.chaos) {
                    Some(Some(usual)) if usual > 0.0 => chaos = usual,
                    Some(_) => continue,
                    None => {}
                }
            }
            out.push(Counted { kind: kind.clone(), gaps: category_gaps(&row.graph, own, days), chaos, row });
        }
    }
    out
}
