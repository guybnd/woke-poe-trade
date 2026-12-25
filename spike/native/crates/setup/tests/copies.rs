//! Everything that holds the settings at once, as in the app: the native windows, the tools'
//! page, the setup window, a tool of ours that holds none, and the preferences beside them.
//! Each changes something of its own before it has heard of the others.
#[path = "../../app/src/held.rs"]
#[allow(dead_code)]
mod page;
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use woke_setup::held::{Held, Copied};
use woke_setup::{Desk, Game, Places, Setup};

struct Quiet;
impl Desk for Quiet {
    fn places(&self) -> Places { Places::default() }
    fn version(&self) -> String { "0".into() }
}
fn with(v: &Value, change: impl Fn(&mut Value)) -> Value { let mut v = v.clone(); change(&mut v); v }

#[test]
fn what_each_changes_at_once_survives() {
    for (game, league) in [(Game::Poe1, "league"), (Game::Poe2, "poe2")] {
        let kept = std::env::temp_dir().join(format!("woke-setup-copies-{league}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&kept);
        let heard: Arc<Mutex<usize>> = Arc::default();
        let a = Setup::new(&kept, Arc::new(Quiet), Arc::new(|_: &str, _: Value| {}));
        a.start(&[game]);
        let count = heard.clone();
        a.on_settings(move |_| *count.lock().unwrap() += 1);

        let mut own = Copied::default();
        let mut native = own.start(&a);
        let mut page = page::Held::new(native.clone());
        page.loads(&native);
        page.up();
        let first = a.settings();
        let mut setup = Held::new(first.clone());

        // The setup window picks a league and switches a tool off.
        let picked = with(&first, |v| { v["woke"]["off"] = json!(["campaign"]); v["woke"][league] = json!({ "picked": "Mirage" }) });
        setup.begins(None);
        setup.saved(&a, picked.clone(), &picked.to_string(), true);
        // A tool without a copy keeps something, and a preference is changed.
        assert!(a.edit(|v| v["woke"]["kept"] = 7.into()));
        a.change_prefs(&json!({ "autoUpdate": false })).unwrap();
        // The dock moves a window, unsaved, when the page saves its own older settings whole.
        native["widgets"][0]["moved"] = 5.into();
        let theirs = with(&first, |v| { v["fontSize"] = 21.into(); v["widgets"][0]["note"] = "x".into() });
        native = page.saved(&native, theirs, Instant::now()).0;
        own.save(&a, &native);

        let whole = |v: &Value, who: &str| {
            assert_eq!(v["woke"]["off"], json!(["campaign"]), "{who}");
            assert_eq!((&v["woke"][league]["picked"], &v["woke"]["kept"], &v["fontSize"]), (&json!("Mirage"), &json!(7), &json!(21)), "{who}");
            assert_eq!((&v["widgets"][0]["moved"], &v["widgets"][0]["note"]), (&json!(5), &json!("x")), "{who}");
        };
        whole(&a.settings(), "the owner");
        // Then each hears of it, and has it all.
        native = own.take(&a, &native);
        whole(&native, "the native windows");
        let told = page.pass(&native, Instant::now()).expect("news for the page");
        whole(&serde_json::from_str(&told).unwrap(), "the page");
        let told = setup.news(&a.settings()).expect("news for the setup window");
        whole(&serde_json::from_str(&told).unwrap(), "the setup window");

        // A change not saved yet isn't lost to news that comes first.
        native["fontSize"] = 16.into();
        a.edit(|v| v["woke"]["kept"] = 8.into());
        native = own.take(&a, &native);
        own.save(&a, &native);
        assert_eq!((&a.settings()["fontSize"], &a.settings()["woke"]["kept"]), (&json!(16), &json!(8)));

        // Nothing changed: nothing is saved, and nobody hears.
        let before = *heard.lock().unwrap();
        assert!(!a.edit(|v| v["fontSize"] = 16.into()));
        assert_eq!(*heard.lock().unwrap(), before);
        assert!(!a.prefs().auto_update);
        a.store_flushed();
        let file: Value = serde_json::from_str(&std::fs::read_to_string(kept.join("apt-data/config.json")).unwrap()).unwrap();
        assert_eq!(file, *a.settings());
        let _ = std::fs::remove_dir_all(kept);
    }
}

/// A tool of ours that breaks in the middle of a change takes only that change with it.
#[test]
fn a_change_that_breaks_holds_up_no_other() {
    let kept = std::env::temp_dir().join(format!("woke-setup-breaks-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&kept);
    let a = Setup::new(&kept, Arc::new(Quiet), Arc::new(|_: &str, _: Value| {}));
    a.start(&[Game::Poe1]);
    let was = a.settings();
    let broke = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| a.edit(|v| { v["fontSize"] = 99.into(); panic!("a tool broke") })));
    assert!(broke.is_err() && a.settings() == was);
    assert!(a.edit(|v| v["fontSize"] = 21.into()));
    a.save_with(|now| with(now, |v| v["woke"]["kept"] = 1.into()));
    assert_eq!((&a.settings()["fontSize"], &a.settings()["woke"]["kept"]), (&json!(21), &json!(1)));
    a.store_flushed();
    let _ = std::fs::remove_dir_all(kept);
}
