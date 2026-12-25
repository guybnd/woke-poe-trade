//! What a price is in chaos, whatever orb of either game it asks for. Your own
//! listings and sales count in every orb ([`Worth::from_book`]). Other sellers' count
//! in fewer, as today's app has it: [`Worth::of_listings`] and [`Worth::plain`].
use super::book::{PriceBook, Query};
use super::tags::{POE1_TAGS, POE2_TAGS, is_listed};
use super::units::{PriceUnit, Rates};
use crate::trade::listing::Listing;
use std::collections::HashMap;

/// What one of each orb is worth, by the trade site's tag. For a league that
/// isn't poe.ninja's there are no rates, and only chaos has a value.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Worth {
    pub rates: Rates,
    /// Chaos for one of the others, exalts too.
    pub other: HashMap<String, f64>,
}

impl Worth {
    /// What the price check goes by: the rates of `book`, when the prices are
    /// from its league. With no price for a divine only chaos counts, so a
    /// verdict never rests on the few listings in other orbs.
    pub fn from_book(book: &PriceBook, pick: PriceUnit, league: &str) -> Worth {
        let mut worth = Worth::of_sales(book, pick, league);
        if book.divine.is_none() { worth.other.clear() }
        worth
    }
    /// What sales and your own listings go by: every orb with a price counts,
    /// also while a divine has none.
    pub fn of_sales(book: &PriceBook, pick: PriceUnit, league: &str) -> Worth {
        if book.league != league {
            // The unit itself stays: exalts are still PoE 2's small unit.
            return Worth { rates: Rates { divine: None, ..book.rates(pick) }, other: HashMap::new() };
        }
        let mut other = book.orbs.get_or_init(|| orbs(book)).clone();
        // The last rate stays when its row is missing.
        if let Some(e) = book.exalt { other.entry("exalted".into()).or_insert(e); }
        Worth { rates: book.rates(pick), other }
    }

    /// For the estimate of others' listings: an ask in an orb it doesn't count has no value.
    pub fn of_listings(book: &PriceBook, pick: PriceUnit, league: &str) -> Worth {
        let mut all = Worth::from_book(book, pick, league);
        all.other.retain(|tag, _| is_listed(tag, book.poe2));
        all
    }

    /// An ask in chaos, divines or PoE 2's exalts. In anything else it has no say in a
    /// suggested price, nor in what an unidentified unique sells for.
    pub fn plain(&self, l: &Listing) -> Option<f64> {
        let rate = match l.price_currency.as_str() {
            "chaos" => Some(1.0),
            "divine" => self.rates.divine,
            "exalted" => self.rates.exalt,
            _ => None,
        };
        rate.map(|r| r * l.price_amount).filter(|c| *c > 0.0)
    }

    pub fn chaos(&self, amount: f64, currency: &str) -> Option<f64> {
        let rate = match currency {
            "chaos" => Some(1.0),
            "divine" => self.rates.divine,
            _ => self.other.get(currency).copied(),
        };
        rate.filter(|r| *r > 0.0 && amount > 0.0).map(|r| amount * r)
    }

    pub fn listing(&self, l: &Listing) -> Option<f64> {
        self.chaos(l.price_amount, &l.price_currency)
    }

    /// "≈ 40 c" beside a price listed in another unit than the player's.
    pub fn your_unit(&self, amount: f64, currency: &str) -> Option<String> {
        let text = self.rates.price(self.chaos(amount, currency)?);
        let listed = match currency {
            "chaos" => "c",
            "divine" => "div",
            "exalted" => "ex",
            _ => "",
        };
        (text.rsplit(' ').next() != Some(listed)).then(|| format!("≈ {text}"))
    }
}

fn orbs(book: &PriceBook) -> HashMap<String, f64> {
    let tags: &[(&str, &str)] = if book.poe2 { &POE2_TAGS } else { &POE1_TAGS };
    let others = tags.iter().filter(|(tag, _)| !matches!(*tag, "chaos" | "divine"));
    others.filter_map(|(tag, name)| Some((tag.to_string(), book.find(&Query::item(name))?.row.chaos))).filter(|o| o.1 > 0.0).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn book(poe2: bool, rows: &[(&str, f64)]) -> PriceBook {
        let lines: Vec<String> = rows.iter().map(|(n, c)| format!(r#"{{"name":{n:?},"chaos":{c},"graph":[0]}}"#)).collect();
        let list = if poe2 { "overviews" } else { "currencyOverviews" };
        PriceBook::read(format!(r#"{{"{list}":[{{"type":"Currency","lines":[{}]}}]}}"#, lines.join(",")), "Now", poe2, 0.0).expect("book")
    }

    #[test]
    fn every_orb_of_both_games() {
        let one = Worth::from_book(&book(false, &[("Divine Orb", 200.0), ("Exalted Orb", 8.0), ("Orb of Alteration", 0.1), ("Mirror of Kalandra", 90_000.0)]), PriceUnit::Chaos, "Now");
        assert_eq!(["chaos", "divine", "exalted", "alt", "mirror"].map(|t| one.chaos(2.0, t)), [Some(2.0), Some(400.0), Some(16.0), Some(0.2), Some(180_000.0)]);
        let two = Worth::from_book(&book(true, &[("Divine Orb", 60.0), ("Exalted Orb", 0.5), ("Hinekora's Lock", 9_000.0), ("Greater Exalted Orb", 2.0)]), PriceUnit::Exalt, "Now");
        assert_eq!(["chaos", "divine", "exalted", "hinekoras-lock", "greater-exalted-orb"].map(|t| two.chaos(2.0, t)), [Some(2.0), Some(120.0), Some(1.0), Some(18_000.0), Some(4.0)]);
        for w in [&one, &two] { assert_eq!((w.chaos(1.0, "mystery"), w.chaos(0.0, "chaos"), w.chaos(1.0, "vaal")), (None, None, None)) }
    }
    /// The store keeps the last rates when a download comes without their rows.
    #[test]
    fn a_missing_row_keeps_the_last_rate() {
        let mut kept = book(true, &[("Vaal Orb", 1.0)]);
        (kept.divine, kept.exalt) = (Some(60.0), Some(0.5));
        let w = Worth::from_book(&kept, PriceUnit::Exalt, "Now");
        assert_eq!(["divine", "exalted", "vaal"].map(|t| w.chaos(1.0, t)), [Some(60.0), Some(0.5), Some(1.0)]);
    }
    #[test]
    fn another_league_or_no_divine_leaves_only_chaos() {
        for poe2 in [false, true] {
            let full = book(poe2, &[("Divine Orb", 200.0), ("Exalted Orb", 8.0)]);
            let bare = book(poe2, &[("Exalted Orb", 8.0)]);
            for w in [Worth::from_book(&full, PriceUnit::Chaos, "Before"), Worth::from_book(&bare, PriceUnit::Chaos, "Now")] {
                assert_eq!(["chaos", "divine", "exalted"].map(|t| w.chaos(3.0, t)), [Some(3.0), None, None]);
            }
        }
    }
    /// As in today's app for sales. Asks for your own listing count them too; today's app takes chaos, divines and exalts there.
    #[test]
    fn sales_count_every_orb_without_a_divine() {
        for (poe2, orb, tag) in [(false, "Orb of Alteration", "alt"), (true, "Greater Exalted Orb", "greater-exalted-orb")] {
            let bare = book(poe2, &[("Exalted Orb", 8.0), (orb, 0.5)]);
            let w = Worth::of_sales(&bare, PriceUnit::Chaos, "Now");
            assert_eq!(["chaos", "divine", "exalted", tag].map(|t| w.chaos(2.0, t)), [Some(2.0), None, Some(16.0), Some(1.0)]);
            let other = Worth::of_sales(&bare, PriceUnit::Chaos, "Before");
            assert_eq!(["chaos", "divine", "exalted", tag].map(|t| other.chaos(2.0, t)), [Some(2.0), None, None, None]);
        }
    }
    /// A suggested price goes by asks in chaos, divines and PoE 2's exalts, whatever else has a rate.
    #[test]
    fn asks_a_suggestion_goes_by() {
        let at = |amount: f64, orb: &str| Listing { id: format!("{amount} {orb}"), price_amount: amount, price_currency: orb.into(), ..Default::default() };
        let all = [at(1.0, "aug"), at(1.0, "regal"), at(4.0, "exalted"), at(3.0, "chaos"), at(1.0, "divine"), at(0.0, "chaos")];
        for (poe2, chaos, first) in [(false, vec![3.0, 200.0], "chaos"), (true, vec![2.0, 3.0, 200.0], "exalted")] {
            let w = Worth::from_book(&book(poe2, &[("Divine Orb", 200.0), ("Exalted Orb", 0.5), ("Orb of Augmentation", 0.01), ("Regal Orb", 0.1)]), PriceUnit::Exalt, "Now");
            assert!(all[..5].iter().all(|l| w.listing(l).is_some()), "each has a rate");
            let found = crate::table::asks::asks(&all, &HashMap::new(), &w);
            assert_eq!((found.chaos, found.cheapest.map(|c| c.currency)), (chaos, Some(first.into())));
        }
    }
}
