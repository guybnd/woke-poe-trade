//! What the tools' page holds of the settings (crates/app/src/held.rs; the app
//! itself only builds for Windows): a page that loads again never undoes what
//! changed here since its first start.
#[path = "../../app/src/held.rs"]
#[allow(dead_code)]
mod held;
use held::{Due, HUNG, Held, PATIENCE};
use serde_json::{Value, json};

/// What each game keeps under a name of its own, and what both share.
fn start(game: &str) -> Value {
    json!({ "fontSize": 16, "woke": { "game": game, "priceUnit": { "poe1": "chaos", "poe2": "exalted" } }, "widgets": [{ "wmId": 1, "wmType": "woke-net-worth", "wmWants": "hide", "tab": "stash" }] })
}
fn with(mut v: Value, change: impl Fn(&mut Value)) -> Value { change(&mut v); v }

#[test]
fn a_setting_changed_here_survives_a_reload_and_the_next_save() {
    for game in ["poe1", "poe2"] {
        let first = start(game);
        let mut held = Held::new(first.clone());
        assert!(!held.loads(&first) && held.up());
        // Changed here, and the page heard of it.
        let ours = with(first.clone(), |v| { v["fontSize"] = 20.into(); v["woke"]["priceUnit"][game] = "divine".into() });
        assert_eq!(held.pass(&ours).map(|t| t.contents), Some(ours.to_string()));
        held.taken(1);
        // It loads again, with those and not its first ones.
        assert!(held.loads(&ours));
        assert!(!held.ready() && held.up() && !held.differs(&ours));
        // And saves something of its own.
        let theirs = with(ours.clone(), |v| v["widgets"][0]["tab"] = "sales".into());
        let (now, owed) = held.saved(&ours, theirs.clone(), 1);
        assert_eq!((&now, owed), (&theirs, false));
        assert_eq!((&now["fontSize"], &now["woke"]["priceUnit"][game]), (&json!(20), &json!("divine")));
    }
}

#[test]
fn a_change_while_it_loads_isnt_lost_either() {
    for game in ["poe1", "poe2"] {
        let first = start(game);
        let mut held = Held::new(first.clone());
        held.loads(&first);
        held.up();
        held.loads(&first);
        // It has asked and isn't up: it can't hear this one, so it counts as not told.
        let ours = with(first.clone(), |v| v["woke"]["priceUnit"][game] = "divine".into());
        assert_eq!(held.pass(&ours), None);
        assert!(held.differs(&ours));
        // Its first save, from before it hears: both are kept.
        held.up();
        let theirs = with(first.clone(), |v| v["fontSize"] = 18.into());
        let (now, _) = held.saved(&ours, theirs, 0);
        assert_eq!((&now["fontSize"], &now["woke"]["priceUnit"][game]), (&json!(18), &json!("divine")));
        assert_eq!(held.pass(&now).map(|t| t.contents), Some(now.to_string()));
    }
}

#[test]
fn a_reload_forgets_what_the_old_page_was_owed() {
    let first = start("poe1");
    let mut held = Held::new(first.clone());
    held.up();
    let ours = with(first.clone(), |v| v["fontSize"] = 20.into());
    held.pass(&ours);
    // Sent before it took them in: the newer one stays, and it hears so.
    let (now, owed) = held.saved(&ours, with(first.clone(), |v| v["widgets"][0]["tab"] = "sales".into()), 0);
    assert!(owed && now["fontSize"] == 20 && now["widgets"][0]["tab"] == "sales");
    // Loaded again meanwhile: what it saves now is its own, also taking the font size back.
    held.loads(&now);
    held.up();
    let (last, owed) = held.saved(&now, with(now.clone(), |v| v["fontSize"] = 16.into()), 0);
    assert!(!owed && last["fontSize"] == 16);
}

/// What the page needs to put back a save that crosses the settings on their way (crates/pages/src/unsaved.js).
#[test]
fn it_is_told_which_of_its_saves_are_in_them() {
    for game in ["poe1", "poe2"] {
        let first = start(game);
        let mut held = Held::new(first.clone());
        held.loads(&first);
        held.up();
        let ours = with(first.clone(), |v| v["fontSize"] = 20.into());
        let t = held.pass(&ours).unwrap();
        assert_eq!((t.had, t.from), (0, Some(first.to_string())));
        // Its save crossed them: it puts the two together itself, as here, and isn't sent them again.
        let (now, owed) = held.saved(&ours, with(first.clone(), |v| v["woke"]["priceUnit"][game] = "divine".into()), 0);
        assert!(owed && now["fontSize"] == 20 && now["woke"]["priceUnit"][game] == "divine");
        assert_eq!((held.pass(&now), held.heard()), (None, 1));
        let more = with(now.clone(), |v| v["fontSize"] = 24.into());
        let t = held.pass(&more).unwrap();
        assert_eq!((t.had, t.nth, t.from), (1, 2, None));
        // Loaded again, it counts anew.
        held.loads(&now);
        held.up();
        let t = held.pass(&ours).unwrap();
        assert_eq!((t.had, t.from), (0, Some(now.to_string())));
    }
}

/// Two saves in a row before it took ours in: the second is as much the player's as the first.
#[test]
fn saves_that_cross_the_settings_all_count() {
    for game in ["poe1", "poe2"] {
        let first = start(game);
        let mut held = Held::new(first.clone());
        held.up();
        let mut ours = with(first.clone(), |v| v["fontSize"] = 20.into());
        held.pass(&ours);
        for unit in ["divine", "mirror"] {
            let owed;
            (ours, owed) = held.saved(&ours, with(first.clone(), |v| v["woke"]["priceUnit"][game] = unit.into()), 0);
            assert!(owed && ours["fontSize"] == 20 && ours["woke"]["priceUnit"][game] == unit, "{game} {unit}");
        }
    }
}
/// It took the first of two in and saved: the second isn't undone by that.
#[test]
fn a_save_only_counts_against_what_it_had_seen() {
    for game in ["poe1", "poe2"] {
        let first = start(game);
        let mut held = Held::new(first.clone());
        held.up();
        let one = with(first.clone(), |v| v["fontSize"] = 20.into());
        let two = with(one.clone(), |v| v["woke"]["priceUnit"][game] = "divine".into());
        assert_eq!((held.pass(&one).unwrap().nth, held.pass(&two).unwrap().nth), (1, 2));
        held.taken(1);
        let (now, owed) = held.saved(&two, with(one, |v| v["widgets"][0]["tab"] = "sales".into()), 1);
        assert!(owed && now["woke"]["priceUnit"][game] == "divine" && now["widgets"][0]["tab"] == "sales", "{now}");
        held.taken(2);
        let (last, owed) = held.saved(&now, with(now.clone(), |v| v["fontSize"] = 16.into()), 2);
        assert!(!owed && last["fontSize"] == 16);
    }
}

/// A page that hangs: no pile of settings is kept for it, and once it goes on it has the newest,
/// with what it saves meanwhile and nothing undone.
#[test]
fn a_page_that_hangs_gets_the_newest_when_it_goes_on() {
    for game in ["poe1", "poe2"] {
        let first = start(game);
        let mut held = Held::new(first.clone());
        held.loads(&first);
        held.up();
        let mut now = first.clone();
        let mut sent = vec![];
        for n in 0..500 {
            now["fontSize"] = n.into();
            sent.extend(held.pass(&now));
        }
        assert_eq!((sent.len(), held.behind()), (8, true));
        // It took the first three in, then saves with something of its own.
        let mut page: Value = serde_json::from_str(&sent[2].contents).unwrap();
        page["woke"]["priceUnit"][game] = "divine".into();
        (now, _) = held.saved(&now, page, 3);
        assert_eq!((&now["fontSize"], &now["woke"]["priceUnit"][game]), (&json!(499), &json!("divine")));
        let last = held.pass(&now).expect("the newest");
        assert_eq!((last.contents, last.had), (now.to_string(), 1));
    }
}
#[test]
fn a_silent_page_is_done_without_then_asked_again_then_ended() {
    let mut all = vec![Due::GoOn];
    while let Some(next) = all.last().unwrap().next() { all.push(next) }
    assert_eq!(all, [Due::GoOn, Due::AskAgain, Due::End]);
    assert_eq!(all.iter().map(|d| d.after()).collect::<Vec<_>>(), [PATIENCE, HUNG, HUNG]);
}
