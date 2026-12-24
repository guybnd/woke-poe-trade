//! What the tools' page holds of the settings (crates/app/src/held.rs; the app
//! itself only builds for Windows): a page that loads again never undoes what
//! changed here since its first start.
#[path = "../../app/src/held.rs"]
#[allow(dead_code)]
mod held;
use held::Held;
use serde_json::{Value, json};
use std::time::{Duration, Instant};

const LONG: Duration = Duration::from_secs(60);
/// What each game keeps under a name of its own, and what both share.
fn start(game: &str) -> Value {
    json!({ "fontSize": 16, "woke": { "game": game, "priceUnit": { "poe1": "chaos", "poe2": "exalted" } }, "widgets": [{ "wmId": 1, "wmType": "woke-net-worth", "wmWants": "hide", "tab": "stash" }] })
}
fn with(mut v: Value, change: impl Fn(&mut Value)) -> Value { change(&mut v); v }

#[test]
fn a_setting_changed_here_survives_a_reload_and_the_next_save() {
    for game in ["poe1", "poe2"] {
        let (first, mut at) = (start(game), Instant::now());
        let mut held = Held::new(first.clone());
        assert!(!held.loads(&first) && held.up());
        // Changed here, and the page heard of it.
        let ours = with(first.clone(), |v| { v["fontSize"] = 20.into(); v["woke"]["priceUnit"][game] = "divine".into() });
        assert_eq!(held.pass(&ours, at), Some(ours.to_string()));
        held.taken();
        at += LONG;
        // It loads again, with those and not its first ones.
        assert!(held.loads(&ours));
        assert!(!held.ready() && held.up() && !held.differs(&ours));
        // And saves something of its own.
        let theirs = with(ours.clone(), |v| v["widgets"][0]["tab"] = "sales".into());
        let (now, owed) = held.saved(&ours, theirs.clone(), at);
        assert_eq!((&now, owed), (&theirs, false));
        assert_eq!((&now["fontSize"], &now["woke"]["priceUnit"][game]), (&json!(20), &json!("divine")));
    }
}

#[test]
fn a_change_while_it_loads_isnt_lost_either() {
    for game in ["poe1", "poe2"] {
        let (first, at) = (start(game), Instant::now());
        let mut held = Held::new(first.clone());
        held.loads(&first);
        held.up();
        held.loads(&first);
        // It has asked and isn't up: it can't hear this one, so it counts as not told.
        let ours = with(first.clone(), |v| v["woke"]["priceUnit"][game] = "divine".into());
        assert_eq!(held.pass(&ours, at), None);
        assert!(held.differs(&ours));
        // Its first save, from before it hears: both are kept.
        held.up();
        let theirs = with(first.clone(), |v| v["fontSize"] = 18.into());
        let (now, _) = held.saved(&ours, theirs, at + LONG);
        assert_eq!((&now["fontSize"], &now["woke"]["priceUnit"][game]), (&json!(18), &json!("divine")));
        assert_eq!(held.pass(&now, at + LONG), Some(now.to_string()));
    }
}

#[test]
fn a_reload_forgets_what_the_old_page_was_owed() {
    let (first, at) = (start("poe1"), Instant::now());
    let mut held = Held::new(first.clone());
    held.up();
    let ours = with(first.clone(), |v| v["fontSize"] = 20.into());
    held.pass(&ours, at);
    // Sent before it took them in: the newer one stays, and it hears so.
    let (now, owed) = held.saved(&ours, with(first.clone(), |v| v["widgets"][0]["tab"] = "sales".into()), at);
    assert!(owed && now["fontSize"] == 20 && now["widgets"][0]["tab"] == "sales");
    // Loaded again meanwhile: what it saves now is its own, also taking the font size back.
    held.loads(&now);
    held.up();
    let (last, owed) = held.saved(&now, with(now.clone(), |v| v["fontSize"] = 16.into()), at + Duration::from_millis(1));
    assert!(!owed && last["fontSize"] == 16);
}
