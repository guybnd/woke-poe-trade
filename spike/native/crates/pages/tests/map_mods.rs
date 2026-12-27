//! Map mods' ratings are one set, changed in the price check and on the Map
//! mods page at once (crates/app/src/map_mods.rs and held.rs; the app itself
//! only builds for Windows).
#[path = "../../app/src/held.rs"]
#[allow(dead_code)]
mod held;
#[path = "../../app/src/map_mods.rs"]
mod map_mods;
use held::Held;
use map_mods::{Kept, keep};
use serde_json::{Value, json};
use woke_price::maps::settings::{MapMods, Rating};
use woke_price::maps::{poe2, shared, valdo};
use woke_settings::{Game, Settings};

const GAMES: [Game; 2] = [Game::Poe1, Game::Poe2];

fn rate(m: &mut MapMods, game: Game, what: &str, to: Rating) {
    if game == Game::Poe2 { poe2::Tab::Waystone.ratings_mut(&mut m.poe2).rate(&[what], to) } else { m.profile_mut().ratings.rate(&[what], to) }
}
/// The page's own ratings, as it writes them.
fn on_page<'a>(v: &'a mut Value, game: Game) -> &'a mut Value {
    let w = v["widgets"].as_array_mut().unwrap().iter_mut().find(|w| w["wmType"] == shared::KIND).unwrap();
    if game == Game::Poe2 { &mut w["poe2"]["waystone"]["ratings"] } else { &mut w["profiles"][0]["ratings"] }
}
fn rated(s: &Settings, game: Game, what: &str) -> Option<Rating> {
    let m = shared::read(s.widget(shared::KIND)).unwrap();
    if game == Game::Poe2 { m.poe2.waystone.ratings.get(what) } else { m.profile().ratings.get(what) }
}
/// Rated in the price check, as the overlay keeps it.
fn check(s: &mut Settings, game: Game, what: &str, to: Rating) -> Kept {
    let was = shared::read(s.widget(shared::KIND)).unwrap_or_default();
    let mut now = was.clone();
    rate(&mut now, game, what, to);
    keep(s, &was, &now)
}
/// Settings with Map mods used once in the price check.
fn used(game: Game) -> Settings {
    let mut s = Settings::new(game, json!({ "widgets": [{ "wmId": 1, "wmType": "price-check" }], "woke": { "off": [] } }));
    assert!(matches!(check(&mut s, game, "First", Rating::Warn), Kept::SetUp));
    s
}

#[test]
fn only_a_click_sets_the_tool_up() {
    for game in GAMES {
        let mut s = Settings::new(game, json!({ "widgets": [] }));
        let was = MapMods::default();
        let mut now = was.clone();
        assert!(valdo::remember(&mut now, ["Players have 5% less Area of Effect".to_owned()]));
        assert!(matches!(keep(&mut s, &was, &now), Kept::No));
        assert_eq!(s.value, json!({ "widgets": [] }));
        // Placed on the dock and never opened: the click fills it in.
        let id = s.place(shared::KIND);
        assert!(matches!(check(&mut s, game, "X", Rating::Good), Kept::SetUp));
        assert_eq!((s.widget(shared::KIND)["wmId"].as_i64(), rated(&s, game, "X"), s.widgets().len()), (Some(id), Some(Rating::Good), 1));
    }
}
