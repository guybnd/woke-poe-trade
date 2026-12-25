//! Today's pages on the one login, put together as the app does it
//! (crates/app/src/host.rs), in both games: what a loaded page hears while no
//! window is open, and that Net worth's and Trades' calls are all answered.
mod rig;
mod site;
use rig::*;
use serde_json::{Value, json};
use site::*;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::sync::{Arc, Mutex, OnceLock, Weak};
use std::time::Duration;
use woke_background::{Background, Game, PcClock, Signed};
use woke_net::client::{Search, Trade, Watch};
use woke_net::http::Headers;
use woke_net::{Client, ClientOptions};
use woke_pages::{Pages, Part};
use woke_signin::*;

struct NoDesk;
impl woke_pages::desk::Desk for NoDesk {
    fn open_link(&self, _: &str) -> Result<(), String> { Ok(()) }
    fn open_folder(&self, _: &std::path::Path) -> Result<(), String> { Ok(()) }
    fn copy(&self, _: &str) -> Result<(), String> { Ok(()) }
    fn system(&self) -> String { "a test".into() }
    fn player(&self) -> (Option<String>, Option<String>) { (None, None) }
    fn processes(&self) -> Vec<woke_pages::desk::Process> { vec![] }
}
struct Back(Arc<Background>);
impl Part for Back {
    fn answer(&self, op: &str, args: &Value) -> Option<Result<Value, String>> { self.0.answer(op, args) }
}
/// Counts what the client passes on.
struct Counted(Arc<Background>, Arc<AtomicUsize>);
impl Watch for Counted {
    fn started(&self) -> u64 { self.1.fetch_add(1, SeqCst); self.0.trade_started() }
    fn ended(&self, token: u64, _: Option<(Trade, u16, &Headers)>, _: bool, _: Option<&str>) { self.0.trade_ended(token, None, woke_background::Tool::PriceCheck, None) }
}

struct App { client: Client, pages: Arc<Pages>, heard: Arc<Mutex<Vec<Value>>>, counted: Arc<AtomicUsize>, /** What a page that asks the moment it hears "signed in" is told. */ at_once: Arc<Mutex<Vec<Value>>> }
fn app(r: &Rig, game: Game) -> App {
    let (heard, counted) = (Arc::new(Mutex::new(vec![])), Arc::<AtomicUsize>::default());
    let client = Client::on(ClientOptions { poe2: game == Game::Poe2, ..Default::default() }, r.login.transport(), Default::default());
    let to = heard.clone();
    let say = move |words: String| to.lock().unwrap().push(serde_json::from_str(&words).unwrap());
    let page = say.clone();
    let (at_once, me) = (Arc::new(Mutex::new(vec![])), Arc::new(OnceLock::<Weak<Background>>::new()));
    let (asks, it) = (at_once.clone(), me.clone());
    let events = move |name: &str, v: Value| {
        let is_in = v["topic"] == "personal" && v["data"]["signedIn"] == true;
        page(woke_pages::event(name, v));
        if is_in && let Some(b) = it.get().and_then(Weak::upgrade) {
            let Some(Ok(who)) = b.answer("stash-auth-status", &json!({})) else { panic!("no answer") };
            asks.lock().unwrap().push(who);
        }
    };
    let back = Arc::new(Background::new(r.dir.join("kept"), game, Arc::new(events)).signed(Signed { transport: r.login.transport(), login: Arc::new(r.login.clone()), clock: Arc::new(PcClock) }));
    let _ = me.set(Arc::downgrade(&back));
    r.login.follow(&back);
    client.watch(Arc::new(Counted(back.clone(), counted.clone())));
    let pages = Pages::new(woke_pages::Options {
        page: r.dir.join("page"), kept: r.dir.join("kept"), poe2: game == Game::Poe2, version: "0".into(), http: Some(client.clone()), desk: Arc::new(NoDesk),
        config: Arc::new(|| json!({})), ask_about_crashes: Box::new(|| false), log: None, perf: None, heard: Default::default(),
    }, Arc::new(say));
    pages.join(Arc::new(Back(back)));
    App { client, pages, heard, counted, at_once }
}
impl App {
    fn ask(&self, op: &str, args: Value) -> Value { serde_json::from_str(&self.pages.answer(op, &args).unwrap_or_else(|e| panic!("{op}: {e}"))).unwrap() }
    /// The newest news of a topic.
    fn news(&self, topic: &str) -> Option<Value> {
        self.heard.lock().unwrap().iter().rev().find(|m| m["name"] == "MAIN->CLIENT::woke-event" && m["payload"]["topic"] == topic).map(|m| m["payload"]["data"].clone())
    }
    fn deaf(&self) { self.heard.lock().unwrap().clear() }
}
const GAMES: [Game; 2] = [Game::Poe1, Game::Poe2];

#[test]
fn a_page_with_no_window_open_hears_of_it() {
    // One game's page, then both at once.
    for games in [&GAMES[..1], &GAMES[1..], &GAMES[..]] {
        let r = start(&Site::new(), folder("pages"), QUICK);
        let apps: Vec<App> = games.iter().map(|g| app(&r, *g)).collect();
        let each = |what: &str, f: &dyn Fn(&App) -> bool| until(what, || apps.iter().all(f));
        for a in &apps { assert_eq!(a.ask("personal-flag", json!({}))["signedIn"], false) }

        // Signed in from a price check.
        r.site.session("new", Some("Made#0001"));
        let over = r.asks();
        r.window(1);
        r.shown.says(Seen::Login("new".into()));
        assert_eq!(over.join().unwrap(), Ended::Done("Made#0001".into()));
        each("the sign-in", &|a| a.news("personal").is_some_and(|n| n["signedIn"] == true));
        let who = json!({ "signedIn": true, "account": "Made#0001" });
        for a in &apps { assert_eq!(a.ask("stash-auth-status", json!({})), who) }
        each("the answer", &|a| !a.at_once.lock().unwrap().is_empty());
        for a in &apps { assert_eq!(a.at_once.lock().unwrap()[..], [who.clone()]) }

        // The site ends it, and a trade call notices.
        apps.iter().for_each(App::deaf);
        r.site.end("new");
        let _ = apps[0].client.travel("made.up.pass").expect("a request").wait();
        each("the end", &|a| a.news("stash-reader").is_some_and(|n| n["error"]["kind"] == "signed-out"));
        assert_eq!(r.login.status(), Status::Expired);

        // Good again, then signed out from the command line or another window.
        apps.iter().for_each(App::deaf);
        r.site.session("new", Some("Made#0001"));
        r.login.check();
        each("the return", &|a| a.ask("stash-auth-status", json!({}))["signedIn"] == true);
        apps.iter().for_each(App::deaf);
        r.login.sign_out().unwrap();
        each("the sign-out", &|a| a.news("personal").is_some_and(|n| n["signedIn"] == false));
        for a in &apps { assert_eq!(a.ask("personal-flag", json!({}))["signedIn"], false) }
        // And no message to a page ever held the login.
        for a in &apps { assert!(a.heard.lock().unwrap().iter().all(|m| !m.to_string().contains("\"new\""))) }
    }
}

/// A game that starts later hears at once how things are.
#[test]
fn a_game_started_later_knows() {
    for game in GAMES {
        let r = signed_in("later");
        let a = app(&r, game);
        until("told", || a.ask("personal-flag", json!({}))["signedIn"] == true);
        // The games changed: the old one is let go, and the new one told.
        drop(a);
        let b = app(&r, if game == Game::Poe1 { Game::Poe2 } else { Game::Poe1 });
        until("told", || b.ask("stash-auth-status", json!({}))["signedIn"] == true);
    }
}

/// The calls in renderer/src/web/woke/net-worth and trade, and what they lead to.
#[test]
fn net_worth_and_trades_have_all_their_answers() {
    let calls = [
        ("doc-get", json!({ "db": "a", "store": "b", "key": "c" })), ("doc-get-strict", json!({ "db": "a", "store": "b", "key": "c" })), ("doc-list", json!({ "db": "a", "store": "b" })), ("doc-put", json!({ "db": "a", "store": "b", "key": "c", "value": 1 })),
        ("game", json!({})), ("game-log-range", json!({ "from": 0, "to": 1 })), ("game-log-tail", json!({ "bytes": 10 })),
        ("market-at", json!({})), ("market-daily-date", json!({})), ("market-daily-item", json!({})), ("market-daily-prices", json!({})), ("market-latest", json!({})), ("market-series", json!({})),
        ("market-save", json!({})), ("market-import", json!({})), ("market-import-done", json!({})), ("market-import-status", json!({})),
        ("poe2-stash", json!({})), ("poe2-stash-history", json!({})), ("poe2-stash-sync-set", json!({})), ("poe2-stash-sync-pause", json!({})), ("poe2-sync-exclusions", json!({})), ("poe2-stash-tabs", json!({})),
        ("personal-flag", json!({})), ("personal-set", json!({ "on": true })), ("trade-allowance", json!({})), ("character-sync", json!({ "read": "now" })),
        ("stash-reader-config", json!({ "league": "L" })), ("stash-auth-status", json!({})), ("stash-cache", json!({})), ("stash-reader-status", json!({})), ("stash-reader-read", json!(null)),
        ("stash-tab-list", json!({})), ("stash-tab-choice", json!({ "league": "L" })), ("stash-tab-set-save", json!({ "league": "L" })), ("stash-tab-set-delete", json!({ "league": "L" })),
        ("trade-history", json!({ "league": "L" })), ("stash-sign-in", json!({})),
        ("offer-history-add", json!({})), ("offer-history-delete", json!({})), ("offer-history-list", json!({})), ("trades-add", json!({})), ("trades-delete", json!({})), ("trades-list", json!({})),
        ("stash-sign-out", json!({})),
    ];
    for game in GAMES {
        let r = signed_in("calls");
        let a = app(&r, game);
        // Refused for its made-up arguments is an answer too.
        for (op, args) in &calls { let _ = a.pages.answer(op, args); }
        assert_eq!(a.pages.missing(), Vec::<String>::new());
    }
}

/// The client's calls are counted once each, and the background's own not by it.
#[test]
fn a_call_is_counted_once() {
    for game in GAMES {
        let r = signed_in("counted");
        let a = app(&r, game);
        until("told", || a.ask("stash-auth-status", json!({}))["signedIn"] == true);
        let found = a.client.search(Search { body: json!({ "query": {} }), league: "L".into(), fresh: true, ..Default::default() }).wait().unwrap();
        a.client.fetch(found.id.clone(), found.result.clone(), true).wait().unwrap();
        assert_eq!(a.counted.load(SeqCst), 2);
        a.ask("trade-history", json!({ "league": "L", "read": "manual" }));
        std::thread::sleep(Duration::from_millis(50));
        assert!(!r.site.asked("/history/").is_empty());
        assert_eq!(a.counted.load(SeqCst), 2);
    }
}

/// Signed in, though the site won't tell us as whom: Net worth reads all the
/// same, and a busy site isn't called a sign-out.
#[test]
fn a_login_without_a_name_is_net_worths_too() {
    for game in GAMES {
        let r = start(&Site::new(), folder("nameless"), QUICK);
        let a = app(&r, game);
        a.ask("stash-reader-config", json!({ "league": "L" }));
        r.site.session("new", Some("Made#0001"));
        r.site.set(|w| w.account_mood = Some(Mood::Challenge));
        let over = r.asks();
        r.window(1);
        r.shown.says(Seen::Login("new".into()));
        r.shown.says(Seen::Account);
        assert_eq!(over.join().unwrap(), Ended::Unsure);
        until("told", || a.ask("personal-flag", json!({}))["signedIn"] == true);
        for (mood, said) in [(Mood::Challenge, "pathofexile.com did not answer."), (Mood::Down, "pathofexile.com did not answer."), (Mood::Limited, "pathofexile.com asked us to slow down. The rest is read later.")] {
            r.site.set(|w| w.account_mood = Some(mood));
            assert_eq!(a.ask("stash-tab-list", json!({}))["error"], said, "{mood:?}");
        }
        assert_eq!(r.login.status(), Status::Kept);
    }
}

/// The reader is off while you sign in, and turned on later.
#[test]
fn a_reader_turned_on_later_knows() {
    for game in GAMES {
        let r = signed_in("turned-on");
        std::fs::create_dir_all(r.dir.join("kept/apt-data")).unwrap();
        std::fs::write(r.dir.join("kept/apt-data/woke-app.json"), r#"{"stashReader":false,"stashReaderChosen":true}"#).unwrap();
        let a = app(&r, game);
        assert_eq!(a.ask("personal-flag", json!({}))["on"], false);
        a.ask("personal-set", json!({ "on": true }));
        until("told", || a.ask("personal-flag", json!({}))["signedIn"] == true);
        // Whose it is was known first, also for a page that asks right on hearing it.
        let who = json!({ "signedIn": true, "account": "Made#0001" });
        assert_eq!(a.ask("stash-auth-status", json!({})), who);
        until("asked", || !a.at_once.lock().unwrap().is_empty());
        assert_eq!(a.at_once.lock().unwrap()[..], [who]);
    }
}

/// A page that was still loading when it was said (its words went nowhere)
/// asks as it starts, and gets what is true by then.
#[test]
fn a_page_that_missed_it_asks_and_knows() {
    for game in GAMES {
        let r = signed_in("missed");
        let a = app(&r, game);
        let knows = |on: bool| {
            until("told", || a.ask("stash-auth-status", json!({}))["signedIn"] == on);
            a.deaf();
        };
        knows(true);
        assert_eq!(a.ask("personal-flag", json!({}))["signedIn"], true);
        r.site.end("good");
        assert_eq!(r.login.check(), Status::Expired);
        knows(false);
        assert_eq!(a.ask("stash-reader-status", json!({}))["error"]["kind"], "signed-out");
        r.site.session("good", Some("Made#0001"));
        assert_eq!(r.login.check(), me());
        knows(true);
        assert!(a.ask("stash-reader-status", json!({}))["error"].is_null());
        r.login.sign_out().unwrap();
        knows(false);
        assert_eq!(a.ask("personal-flag", json!({}))["signedIn"], false);
    }
}

/// While a new login is written to a slow disk nobody waits for it, and a
/// sign-out in the middle of it is the last word.
#[test]
fn a_slow_save_holds_nobody_up_and_no_sign_out_back() {
    for game in GAMES {
        for sign_out in [false, true] {
            let r = start(&Site::new(), folder("slow-save"), QUICK);
            let a = Arc::new(app(&r, game));
            r.site.session("new", Some("Made#0001"));
            let slow = r.dir.join("slow");
            std::fs::write(&slow, "").unwrap();
            let over = r.asks();
            r.window(1);
            r.shown.says(Seen::Login("new".into()));
            until("the writing", || r.dir.join("writing").exists());
            // What a window's thread asks. Were it to wait, it would be for good.
            assert_eq!((r.login.status(), r.login.is_signing_in()), (me(), true));
            assert_eq!(r.carries().as_deref(), Some("new"));
            // Nobody is told it's done before it is kept.
            assert!(!over.is_finished() && r.kept().is_none());
            let out = sign_out.then(|| {
                let it = a.clone();
                let out = std::thread::spawn(move || it.ask("stash-sign-out", json!({})));
                until("signed out", || r.login.status() == Status::Out);
                assert_eq!(r.carries(), None);
                out
            });
            std::fs::remove_file(&slow).unwrap();
            let how = over.join().unwrap();
            if let Some(out) = out {
                assert_eq!(out.join().unwrap(), json!({ "signedIn": false, "account": null }));
                assert_eq!(how, Ended::Closed);
                assert_eq!((r.login.status(), r.kept(), r.carries()), (Status::Out, None, None));
                assert!(!r.dir.join("sign-out-unfinished").exists());
                assert_eq!(r.again().login.status(), Status::Out);
            } else {
                assert_eq!((how, r.kept().as_deref()), (Ended::Done("Made#0001".into()), Some("new")));
                assert_eq!(r.again().login.check(), me());
            }
        }
    }
}

/// Signed out from Net worth while a file is in use: the player is told, and the next start finishes it.
#[test]
fn an_unfinished_sign_out_is_said() {
    for game in GAMES {
        let r = signed_in("said");
        let a = app(&r, game);
        let lock = r.dir.join("web/locked");
        std::fs::write(&lock, "").unwrap();
        assert_eq!(a.ask("stash-sign-out", json!({}))["signedIn"], false);
        assert_eq!(r.events.lock().unwrap().iter().filter(|e| **e == Event::Note(FINISHES_LATER)).count(), 1);
        std::fs::remove_file(&lock).unwrap();
        drop(a);
        let r = r.again();
        until("finished", || !r.dir.join("sign-out-unfinished").exists() && !r.dir.join("web").exists());
        assert!(!r.events.lock().unwrap().iter().any(|e| matches!(e, Event::Note(_))));
    }
}
