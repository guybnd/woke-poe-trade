//! The trade sites' short names for currency ("listed for 120 divine").
use woke_base::text::trim;
use woke_core::Game;
use woke_net::prices::tags::{POE1_TAGS, POE2_TAGS, orb};

/// The full name of a tag; what is no tag comes back as it is. PoE 1's are known in
/// PoE 2 as well: people type them there too.
pub fn name(tag: &str, game: Game) -> String {
    let tag = trim(tag);
    let low = tag.to_lowercase();
    orb(&POE1_TAGS, &low).or_else(|| orb(&POE2_TAGS, &low).filter(|_| game == Game::Poe2)).unwrap_or(tag).into()
}

/// The short unit after a price: "div", "c", "ex" in PoE 2, a short tag, else the name.
pub fn unit(currency: &str, game: Game) -> &str {
    let tag = |list: &[(&'static str, &'static str)]| list.iter().find(|t| t.1 == currency).map(|t| t.0);
    match (currency, game) {
        ("Divine Orb", _) => "div",
        ("Chaos Orb", _) => "c",
        ("Exalted Orb", Game::Poe2) => "ex",
        (_, Game::Poe1) => tag(&POE1_TAGS).unwrap_or(currency),
        (_, Game::Poe2) => tag(&POE2_TAGS).filter(|t| !t.contains('-')).unwrap_or(currency),
    }
}
