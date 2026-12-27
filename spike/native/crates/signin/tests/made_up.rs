//! A test's start with saved answers and a player who doesn't exist: what the
//! parts of tools/test that need a login stand on. Nothing leaves this PC.
mod rig;
mod site;
use rig::*;
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use woke_background::{Background, Clock, Game, PcClock, Signed, Stopped};
use woke_net::client::Search;
use woke_net::saved::Saved;
use woke_net::trade::allowance::{Kind, Tool, Traffic};
use woke_net::{Client, ClientOptions};
use woke_signin::*;

const LEAGUE: &str = "Forbidden Rites";

/// The first minute of waits between calls is over at once. A longer wait is a real one.
#[derive(Default)]
struct Ahead(Mutex<f64>);
impl Clock for Ahead {
    fn now(&self) -> f64 { PcClock.now() + *self.0.lock().unwrap() }
    fn sleep(&self, ms: f64, stopped: &Stopped) {
        let mut by = self.0.lock().unwrap();
        if *by < 60_000. { return *by += ms }
        drop(by);
        stopped.wait(ms);
    }
}

#[test]
fn stash_sync_runs_and_leaves_price_checks_their_room() {
    // Its own test program: nobody else reads this.
    unsafe { std::env::set_var("WOKE_SAVED_LIMIT", "12:300:60") }
    let dir = folder("made-up");
    let kept = dir.join("kept");
    std::fs::create_dir_all(kept.join("apt-data")).unwrap();
    std::fs::write(kept.join("apt-data/woke-app.json"), json!({ "stashReader": true, "stashReaderChosen": true, "stashSignedIn": true, "poe2StashSync": true, "poe2StashExclude": [], "poe2StashExcludeChosen": true }).to_string()).unwrap();
    let web: Arc<dyn woke_net::http::Transport> = Arc::new(Saved::at(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../testing/fixtures")));
    // The price lists the app reads at its start: they take nothing from the trade site's allowance.
    for _ in 0..5 { let _ = web.send(&woke_net::http::Request { host: "poe.ninja".into(), path: "/poe2/api/economy/exchange/current/overview?type=Runes".into(), body: None, headers: vec![], stay: false }); }
    let login = Signin::new(Parts { disk: Disk::on(kept.clone(), STAND_IN, rig::FILES), open: None, main: web.clone(), probe: web, times: Times::default(), hear: Box::new(|_| ()) }).made_up("MadeUp#0001");
    let back = Arc::new(Background::new(kept, Game::Poe2, Arc::new(|_: &str, _: Value| ())).signed(Signed { transport: login.transport(), login: Arc::new(login.clone()), clock: Arc::new(Ahead::default()) }));
    login.follow(&back);
    std::thread::sleep(Duration::from_millis(200));
    let ask = |op: &str, args: Value| -> Value { back.answer(op, &args).expect("one of its ops").expect("an answer") };
    // As Net worth asks when it opens. The site's account page has no saved answer: what was known stays.
    assert_eq!(ask("stash-auth-status", json!({ "verify": true })), json!({ "signedIn": true, "account": "MadeUp#0001" }));

    let begun = ask("poe2-stash", json!({ "league": LEAGUE, "read": "manual" }));
    assert_eq!(begun["running"], true, "{begun}");
    // A third of the twelve is its share: there it waits, running.
    let used = || Traffic::from(&ask("trade-allowance", json!({})));
    let synced = |t: &Traffic| t.card(Kind::Search).map_or(0, |c| c.tools.iter().filter(|t| t.0 == Tool::StashSync).map(|t| t.1).sum());
    let there = (0..500).map(|_| { std::thread::sleep(Duration::from_millis(20)); synced(&used()) }).find(|n| *n >= 4);
    assert_eq!(there, Some(4));
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!((synced(&used()), used().uses.bar().is_some()), (4, false));
    // A price check still goes out.
    let client = Client::on(ClientOptions { poe2: true, ..Default::default() }, login.transport(), Default::default());
    assert!(client.search(Search { body: json!({ "query": {} }), league: LEAGUE.into(), fresh: true, ..Default::default() }).wait().is_ok());
}

/// The file as tools/test's price-check.mjs leaves it: what a tooltip's "You have" counts, also with nobody signed in.
#[test]
fn a_saved_stash_is_read_while_the_sync_is_on() {
    for on in [true, false] {
        let kept = folder("made-up-saved").join("kept");
        let put = |file: &str, v: Value| { let f = kept.join(file); std::fs::create_dir_all(f.parent().unwrap()).unwrap(); std::fs::write(f, v.to_string()).unwrap() };
        put("apt-data/woke-app.json", json!({ "stashReader": true, "stashReaderChosen": true, "poe2StashSync": on }));
        put(&format!("woke-personal-poe2/poe2-stash/{LEAGUE}.json"), json!({ "version": 1, "league": LEAGUE, "items": [{ "name": "", "typeLine": "Divine Orb", "stack": 34 }], "readAt": 1 }));
        let web: Arc<dyn woke_net::http::Transport> = Arc::new(Saved::at("nowhere"));
        let login = Signin::new(Parts { disk: Disk::on(kept.clone(), STAND_IN, rig::FILES), open: None, main: web.clone(), probe: web, times: Times::default(), hear: Box::new(|_| ()) });
        let back = Arc::new(Background::new(kept, Game::Poe2, Arc::new(|_: &str, _: Value| ())).signed(Signed { transport: login.transport(), login: Arc::new(login.clone()), clock: Arc::new(PcClock) }));
        login.follow(&back);
        std::thread::sleep(Duration::from_millis(100));
        let said = back.answer("poe2-stash", &json!({ "league": LEAGUE })).unwrap().unwrap();
        assert_eq!((said["items"][0]["stack"] == 34, said["league"] == LEAGUE, said["off"] == true), (on, on, !on), "{said}");
    }
}
