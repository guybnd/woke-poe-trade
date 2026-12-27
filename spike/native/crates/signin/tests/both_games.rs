//! The app's own trade client and background work, each game's, on the one
//! login: what they see of it as it comes, ends and goes.
mod rig;
mod site;
use rig::*;
use serde_json::{Value, json};
use site::*;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use woke_background::{Background, Game, PcClock, Signed};
use woke_net::client::Search;
use woke_net::{Client, ClientOptions};
use woke_signin::*;

struct App { client: Client, back: Arc<Background>, said: Arc<Mutex<Vec<(String, Value)>>> }

fn app(r: &Rig, game: Game) -> App {
    let said = Arc::new(Mutex::new(vec![]));
    let to = said.clone();
    let events = move |name: &str, v: Value| to.lock().unwrap().push((name.to_string(), v));
    let signed = Signed { transport: r.login.transport(), login: Arc::new(r.login.clone()), clock: Arc::new(PcClock) };
    let back = Arc::new(Background::new(r.dir.join("kept"), game, Arc::new(events)).signed(signed));
    App { client: Client::on(ClientOptions { poe2: game == Game::Poe2, ..Default::default() }, r.login.transport(), Default::default()), back, said }
}
impl App {
    fn ask(&self, op: &str, args: Value) -> Value { self.back.answer(op, &args).expect("one of its ops").expect("an answer") }
    fn who(&self) -> Value { self.ask("stash-auth-status", json!({})) }
    /// A trade search's first listing: signed in, it comes with a travel pass.
    fn pass(&self) -> Option<String> {
        self.client.clear_trade_cache();
        let found = self.client.search(Search { body: json!({ "query": {} }), league: "L".into(), fresh: true, ..Default::default() }).wait().unwrap();
        let rows = self.client.fetch(found.id.clone(), found.result.clone(), true).wait().unwrap();
        rows[0].hideout_token.as_ref().map(|t| t.to_string())
    }
}
const GAMES: [(Game, &str); 2] = [(Game::Poe1, "/api/trade/"), (Game::Poe2, "/api/trade2/")];

#[test]
fn a_sign_in_from_net_worth_is_everyones() {
    for (game, trade) in GAMES {
        let r = start(&Site::new(), folder("net-worth"), QUICK);
        let a = Arc::new(app(&r, game));
        assert_eq!(a.who()["signedIn"], false);
        assert_eq!(a.pass(), None);
        let it = a.clone();
        let over = std::thread::spawn(move || it.ask("stash-sign-in", json!({})));
        r.window(1);
        r.site.session("new", Some("Made#0001"));
        r.shown.says(Seen::Login("new".into()));
        assert_eq!(over.join().unwrap(), json!({ "signedIn": true, "account": "Made#0001" }));
        assert_eq!(a.ask("stash-auth-status", json!({ "verify": true })), json!({ "signedIn": true, "account": "Made#0001" }));
        // Trade, sales and the character all go with it.
        std::thread::sleep(Duration::from_millis(20));
        assert_eq!(a.pass().as_deref(), Some("made.up.pass"));
        assert!(r.site.asked(trade).iter().rev().take(2).all(|c| c.cookie.as_deref() == Some("new")));
        let sales = a.ask("trade-history", json!({ "league": "L", "read": "manual" }));
        assert!(sales["error"].is_null(), "{sales}");
        a.ask("character-sync", json!({ "read": "now" }));
        for path in ["/history/", "/character-window/"] {
            let calls = r.site.asked(path);
            assert!(!calls.is_empty() && calls.iter().all(|c| c.cookie.as_deref() == Some("new")), "{path} {calls:?}");
        }
        // Net worth's sign-out is everyone's too.
        assert_eq!(a.ask("stash-sign-out", json!({})), json!({ "signedIn": false, "account": null }));
        assert_eq!((r.login.status(), a.pass(), r.kept()), (Status::Out, None, None));
    }
}

#[test]
fn a_sign_in_from_a_price_check_is_net_worths_too() {
    for (game, _) in GAMES {
        // As after the first start with a login kept from before.
        let r = signed_in("price-check");
        let a = app(&r, game);
        assert_eq!(a.who()["signedIn"], false);
        r.login.tell(&a.back);
        assert_eq!(a.who(), json!({ "signedIn": true, "account": "Made#0001" }));
        assert_eq!(a.ask("personal-flag", json!({}))["signedIn"], true);
        // Told again it says nothing more.
        let n = a.said.lock().unwrap().len();
        r.login.tell(&a.back);
        assert_eq!(a.said.lock().unwrap().len(), n);
        // Ended, then good again, then out.
        r.site.end("good");
        r.login.check();
        r.login.tell(&a.back);
        assert_eq!(a.who()["signedIn"], false);
        assert_eq!(a.ask("stash-reader-status", json!({}))["error"]["kind"], "signed-out");
        r.site.session("good", Some("Made#0001"));
        r.login.check();
        r.login.tell(&a.back);
        assert_eq!(a.who()["signedIn"], true);
        r.login.sign_out().unwrap();
        r.login.tell(&a.back);
        assert_eq!((a.who()["signedIn"].clone(), a.ask("personal-flag", json!({}))["signedIn"].clone()), (json!(false), json!(false)));
    }
}

#[test]
fn a_private_profile_is_not_signed_out() {
    for (game, _) in GAMES {
        let r = signed_in("private");
        let a = app(&r, game);
        r.login.tell(&a.back);
        r.site.set(|w| w.private = true);
        a.ask("stash-reader-config", json!({ "league": "L" }));
        let c = a.ask("character-sync", json!({ "read": "now" }));
        assert_eq!(c["error"], "pathofexile.com answered 403.");
        let list = a.ask("stash-tab-list", json!({}));
        assert_eq!(list["error"], "pathofexile.com answered 403.");
        assert_eq!((a.who()["signedIn"].clone(), r.login.status()), (json!(true), me()));
        // The same answers once the login has ended.
        r.site.end("good");
        // A question from just before may still be under way: its answer is of then.
        until("noticed", || r.login.check() == Status::Expired);
        a.ask("stash-tab-list", json!({}));
        assert_eq!(a.who()["signedIn"], false);
        assert_eq!(a.pass(), None);
    }
}

#[test]
fn every_kind_of_call_on_a_site_that_stalls() {
    const WORDS: &str = "pathofexile.com did not answer.";
    for ((game, _), how) in GAMES.into_iter().flat_map(|g| STALLS.map(|s| (g, s))) {
        let site = Site::new();
        let dir = folder("stalled");
        keep(&dir, "good");
        site.session("good", Some("Made#0001"));
        let short = || site.wire_for(Duration::from_millis(300));
        let r = start_on(&site, dir, QUICK, short(), short());
        assert_eq!(r.login.check(), me());
        let a = app(&r, game);
        r.login.tell(&a.back);
        a.ask("stash-reader-config", json!({ "league": "L" }));
        site.set(|w| w.stalls = Some(("/".into(), how)));
        for (op, args) in [("stash-tab-list", json!({})), ("character-sync", json!({ "read": "now" }))] {
            // Refused, or an answer with the words in it, as today's app does for each.
            let said = a.back.answer(op, &args).expect("one of its ops").map_or_else(Value::from, |v| v["error"].clone());
            assert_eq!(said, WORDS, "{op} {game:?} {how:?}");
        }
        let sales = a.ask("trade-history", json!({ "league": "L", "read": "manual" }));
        assert_eq!((&sales["error"]["kind"], &sales["error"]["message"]), (&json!("failed"), &json!(WORDS)), "{sales}");
        assert_eq!(a.client.leagues().wait().map(|l| l.len()), Err(WORDS.into()));
        a.client.travel("made.up.pass").expect("a request").wait().unwrap();
        assert_eq!(a.client.trips().get("made.up.pass"), Some(woke_net::travel::Trip::Failed("No answer from the trade site".into())));
        // A search gives up sooner, with its own words.
        a.client.set_patience(woke_net::trade::ask::Patience { again: Duration::from_millis(50), limit: Duration::from_millis(100) });
        let search = Search { body: json!({ "query": {} }), league: "L".into(), fresh: true, ..Default::default() };
        assert_eq!(a.client.search(search).wait().map(|_| ()), Err(woke_net::trade::ask::NO_ANSWER.into()));
        // Nobody is signed out for it.
        assert_eq!((a.who()["signedIn"].clone(), r.login.is_good(), r.kept().as_deref()), (json!(true), true, Some("good")));
    }
}

/// The app's own thirty seconds hold up neither.
#[test]
fn signing_out_and_closing_during_a_stalled_read() {
    for ((game, _), out) in GAMES.into_iter().flat_map(|g| [(g, true), (g, false)]) {
        let r = signed_in("stalled-read");
        let a = app(&r, game);
        r.login.tell(&a.back);
        a.ask("stash-reader-config", json!({ "league": "L" }));
        r.site.set(|w| w.stalls = Some(("/character-window/".into(), Stall::Headers)));
        let back = a.back.clone();
        std::thread::spawn(move || back.answer("character-sync", &json!({ "read": "now" })));
        r.site.until_held();
        let from = std::time::Instant::now();
        if out {
            assert_eq!(a.ask("stash-sign-out", json!({}))["signedIn"], false);
            assert_eq!((r.login.status(), r.kept(), r.carries()), (Status::Out, None, None));
        }
        // What the app does as it closes.
        assert!(a.back.flush(Duration::from_millis(500)));
        drop((a, r));
        assert!(from.elapsed() < Duration::from_secs(2), "{game:?} {out} {:?}", from.elapsed());
    }
}

#[test]
fn travel_goes_with_the_login() {
    for (game, trade) in GAMES {
        let r = signed_in("travel");
        let a = app(&r, game);
        a.client.travel("made.up.pass").expect("a request").wait().unwrap();
        let call = r.site.asked(&format!("{trade}whisper")).pop().expect("a call");
        assert_eq!((call.host.as_str(), call.cookie.as_deref()), ("www.pathofexile.com", Some("good")));
        assert!(matches!(a.client.trips().get("made.up.pass"), Some(woke_net::travel::Trip::Travelling(_))));
    }
}

#[test]
fn both_games_in_turn_on_one_login() {
    let r = signed_in("turns");
    let (one, two) = (app(&r, Game::Poe1), app(&r, Game::Poe2));
    assert!(one.pass().is_some() && two.pass().is_some());
    r.login.sign_out().unwrap();
    assert!(one.pass().is_none() && two.pass().is_none());
}

/// Everything the app does with the login, in both games: `real` counts the
/// connections a start asks for, and the made-up site what came of them.
fn a_start(game: Game, saved: Option<woke_net::saved::Saved>) -> (Rig, usize) {
    let site = Site::new();
    site.session("good", Some("Made#0001"));
    let dir = folder("start");
    keep(&dir, "good");
    let count = std::cell::Cell::new(0);
    let r = start_with(&site, dir, QUICK, |open| start::web(saved, || { count.set(count.get() + 1); Ok(site.wire()) }, open).unwrap());
    let a = app(&r, game);
    r.login.check();
    r.login.follow(&a.back);
    let _ = a.client.leagues().wait();
    a.pass();
    a.ask("stash-reader-config", json!({ "league": "L" }));
    for (op, args) in [("stash-auth-status", json!({ "verify": true })), ("stash-tab-list", json!({})), ("trade-history", json!({ "league": "L", "read": "manual" })), ("character-sync", json!({ "read": "now" }))] { let _ = a.back.answer(op, &args); }
    // A window on the site: whether it opens, and what it asks while it is.
    let p = r.login.pass();
    let _ = (p.waits(), p.is_open(), p.is_nobodys("visitor".into()));
    p.offer("other".into());
    (r, count.get())
}

#[test]
fn a_start_with_saved_answers_makes_no_real_connection() {
    let fixtures = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../testing/fixtures");
    for (game, _) in GAMES {
        let (r, real) = a_start(game, Some(woke_net::saved::Saved::at(&fixtures)));
        assert_eq!((real, r.site.asked("").len()), (0, 0), "{game:?}");
        // No browser either: not to sign in, and not on the trade site.
        assert_eq!((r.login.sign_in(), r.shown.count()), (Ended::Failed(NO_BROWSER.into()), (0, 0)));
        let p = r.login.pass();
        assert!(!p.waits() && !p.is_open());
        // The login kept on this PC is as it was.
        assert_eq!((r.login.status(), r.kept().as_deref()), (Status::Kept, Some("good")));
    }
}

#[test]
fn a_normal_start_still_checks_the_login() {
    for (game, trade) in GAMES {
        let (r, real) = a_start(game, None);
        assert_eq!((real, r.login.status()), (2, me()), "{game:?}");
        assert_eq!(r.site.asked("/my-account")[0].cookie.as_deref(), Some("good"));
        assert!(r.site.asked(trade).iter().any(|c| c.cookie.as_deref() == Some("good")));
        let p = r.login.pass();
        assert!(p.waits() && p.is_open());
        // Signed out, the window to sign in opens.
        r.login.sign_out().unwrap();
        let over = r.asks();
        r.window(1);
        r.login.close();
        assert_eq!(over.join().unwrap(), Ended::Closed);
    }
}
