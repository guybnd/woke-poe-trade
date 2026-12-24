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
use std::time::{Duration, Instant};
use woke_price::maps::settings::{MapMods, Rating};
use woke_price::maps::{poe2, shared, valdo};
use woke_settings::{Game, Settings};

const LONG: Duration = Duration::from_secs(60);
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
fn both_windows_open_and_the_same_rating() {
    for game in GAMES {
        let mut s = used(game);
        let mut at = Instant::now();
        let mut held = Held::new(s.value.clone());
        held.loads(&s.value);
        held.up();

        // The page first: the price check has it.
        let mut page = s.value.clone();
        on_page(&mut page, game)["Same"] = json!("deadly");
        s.value = held.saved(&s.value, page.clone(), at).0;
        assert_eq!(rated(&s, game, "Same"), Some(Rating::Deadly));

        // Then the price check: the page is told.
        at += LONG;
        assert!(matches!(check(&mut s, game, "Same", Rating::Good), Kept::Yes));
        assert_eq!(held.pass(&s.value, at), Some(s.value.to_string()));
        held.taken();
        page = s.value.clone();
        assert_eq!(on_page(&mut page, game)["Same"], "good");

        // Both before either hears of the other: the other mods are all kept, and the price check's click counts for the same one.
        at += LONG;
        on_page(&mut page, game)["Page"] = json!("warn");
        on_page(&mut page, game)["Same"] = json!("warn");
        check(&mut s, game, "Check", Rating::Deadly);
        check(&mut s, game, "Same", Rating::Deadly);
        s.value = held.saved(&s.value, page, at).0;
        assert_eq!(["First", "Page", "Check", "Same"].map(|m| rated(&s, game, m)), [Some(Rating::Warn), Some(Rating::Warn), Some(Rating::Deadly), Some(Rating::Deadly)]);
    }
}

#[test]
fn a_rating_taken_off_in_one_window_stays_off() {
    for game in GAMES {
        let mut s = used(game);
        let mut held = Held::new(s.value.clone());
        held.loads(&s.value);
        held.up();
        let mut page = s.value.clone();
        on_page(&mut page, game)["Page"] = json!("good");
        check(&mut s, game, "First", Rating::Ok);
        s.value = held.saved(&s.value, page, Instant::now()).0;
        assert_eq!((rated(&s, game, "First"), rated(&s, game, "Page")), (None, Some(Rating::Good)));
    }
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
