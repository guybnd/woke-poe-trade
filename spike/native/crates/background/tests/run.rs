//! What a run of the app keeps, whatever game starts in between, and what
//! several questions at once may not undo. On a made-up site and clock.
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, mpsc::channel};
use std::time::{Duration, Instant};
use woke_background::{Background, Clock, Events, Game, Login, LoginNow, SignIn, Signed, Stopped};
use woke_net::http::{Headers, Request, Response, Transport};

const GAMES: [Game; 2] = [Game::Poe1, Game::Poe2];
const T0: f64 = 1_797_000_000_000.;
const HIDEOUT: &str = r#"2026/12/20 17:00:00 1 abc [DEBUG Client 1] Generating level 75 area "HideoutFelled" with seed 1"#;
const ME: &str = "<title>View Profile - Path of Exile - exile0#1000</title>";

type Answer = Box<dyn Fn(&Request) -> Response + Send + Sync>;
type Hook = Arc<dyn Fn(&str, &Value) + Send + Sync>;

/// The site, the login, the time and the windows.
struct World {
    asked: Mutex<Vec<String>>,
    answer: Answer,
    now: Mutex<f64>,
    signing_out: Duration,
    signed_out: Mutex<usize>,
    hook: Mutex<Option<Hook>>,
}

fn reply(status: u16, headers: &[(&'static str, &str)], body: &str) -> Response {
    Response { status, headers: Headers::new(headers.iter().map(|(k, v)| (*k, v.to_string()))), body: body.into() }
}

impl World {
    fn new(answer: impl Fn(&Request) -> Response + Send + Sync + 'static) -> World {
        World { asked: Mutex::default(), answer: Box::new(answer), now: Mutex::new(T0), signing_out: Duration::ZERO, signed_out: Mutex::default(), hook: Mutex::default() }
    }
    fn calls(&self) -> usize {
        self.asked.lock().unwrap().len()
    }
}
impl Transport for World {
    fn send(&self, req: &Request) -> Result<Response, String> {
        self.asked.lock().unwrap().push(req.path.clone());
        Ok((self.answer)(req))
    }
}
impl Login for World {
    fn sign_in(&self) -> SignIn {
        SignIn::Closed
    }
    fn close(&self) {}
    fn sign_out(&self) {
        std::thread::sleep(self.signing_out);
        *self.signed_out.lock().unwrap() += 1;
    }
}
impl Clock for World {
    fn now(&self) -> f64 {
        *self.now.lock().unwrap()
    }
    fn sleep(&self, ms: f64, _: &Stopped) {
        *self.now.lock().unwrap() += ms.max(0.);
    }
}
struct Heard(Arc<World>);
impl Events for Heard {
    fn send(&self, name: &str, payload: Value) {
        // Let go of first: what it does may say something too.
        let hook = self.0.hook.lock().unwrap().clone();
        if let Some(h) = hook {
            h(name, &payload);
        }
    }
}

fn folder(name: &str, game: Game) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("woke-run-{name}-{game:?}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}
fn put(dir: &Path, file: &str, text: &str) {
    let file = dir.join(file);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, text).unwrap();
}
fn read(dir: &Path, file: &str) -> Value {
    serde_json::from_slice(&std::fs::read(dir.join(file)).unwrap()).unwrap()
}
fn signed_in(dir: &Path) {
    put(dir, "woke-personal/account.json", r#"{"account":"exile0#1000"}"#);
    put(dir, "apt-data/woke-app.json", r#"{"stashReader":true,"stashReaderChosen":true,"stashSignedIn":true,"poe2StashSync":true,"poe2StashExclude":[]}"#);
}
fn app(dir: &Path, game: Game, w: &Arc<World>) -> Arc<Background> {
    let signed = Signed { transport: w.clone(), login: w.clone(), clock: w.clone() };
    Arc::new(Background::new(dir.into(), game, Arc::new(Heard(w.clone()))).signed(signed))
}
fn ask(app: &Background, op: &str, args: Value) -> Value {
    app.answer(op, &args).unwrap().unwrap()
}
fn wait(what: &str, ok: impl Fn() -> bool) {
    let end = Instant::now() + Duration::from_secs(60);
    while !ok() {
        assert!(Instant::now() < end, "{what}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// An hour's "slow down" holds for every game started within it, also the
/// other one, for each part that asks the site.
#[test]
fn a_game_started_again_still_waits_what_the_site_said() {
    let dir = folder("slow", Game::Poe1);
    signed_in(&dir);
    put(&dir, "woke-personal/tabs.json", r#"{"Standard":{"choice":{"template":"league","ids":[]},"sets":[]}}"#);
    put(&dir, "woke-personal-poe2/tabs.json", r#"{"Standard":{"choice":{"template":"league","ids":[]},"sets":[]}}"#);
    let w = Arc::new(World::new(|_| reply(429, &[("retry-after", "3600")], "")));
    for (n, game) in [Game::Poe1, Game::Poe1, Game::Poe2, Game::Poe1, Game::Poe2].into_iter().enumerate() {
        let app = app(&dir, game, &w);
        ask(&app, "stash-reader-config", json!({ "league": "Standard" }));
        ask(&app, "trade-history", json!({ "league": "Standard", "read": "manual" }));
        ask(&app, "stash-reader-read", Value::Null);
        ask(&app, "character-sync", json!({ "read": "now" }));
        ask(&app, "poe2-stash", json!({ "league": "Standard", "read": "manual" }));
        wait("the sync ends", || ask(&app, "poe2-stash", json!({ "league": "Standard" }))["running"] == false);
        assert_eq!(w.calls(), 4, "start {n}: {:?}", w.asked.lock().unwrap());
        *w.now.lock().unwrap() += 10. * 60_000.;
    }
    // The hour over, it asks again.
    *w.now.lock().unwrap() += 3_600_000.;
    ask(&app(&dir, Game::Poe1, &w), "trade-history", json!({ "league": "Standard", "read": "manual" }));
    assert_eq!(w.calls(), 5);
    let _ = std::fs::remove_dir_all(dir);
}

/// A quiet read is due every half hour, not at every start of the game.
#[test]
fn a_game_started_again_keeps_the_time_of_the_last_quiet_read() {
    for game in GAMES {
        let dir = folder("quiet", game);
        signed_in(&dir);
        let w = Arc::new(World::new(|_| reply(200, &[], r#"{"result":[]}"#)));
        for _ in 0..4 {
            *w.now.lock().unwrap() += 6. * 60_000.;
            ask(&app(&dir, game, &w), "trade-history", json!({ "league": "Standard", "read": "auto" }));
        }
        assert_eq!(w.calls(), 1);
        *w.now.lock().unwrap() += 30. * 60_000.;
        ask(&app(&dir, game, &w), "trade-history", json!({ "league": "Standard", "read": "auto" }));
        assert_eq!(w.calls(), 2);
        let _ = std::fs::remove_dir_all(dir);
    }
}

/// The allowance card counts this run's calls once each, whichever game made them.
#[test]
fn the_allowance_goes_on_over_a_new_start() {
    let dir = folder("allowance", Game::Poe1);
    let w = Arc::new(World::new(|_| reply(200, &[], "{}")));
    let headers = Headers::new([("x-rate-limit-rules", "Ip"), ("x-rate-limit-ip", "8:3600:60"), ("x-rate-limit-ip-state", "1:3600:0")]);
    for (n, game) in [Game::Poe1, Game::Poe1, Game::Poe2].into_iter().enumerate() {
        let app = app(&dir, game, &w);
        let token = app.trade_started();
        app.trade_ended(token, Some((woke_background::TradeKind::Search, 200, &headers)), woke_background::Tool::PriceCheck, Some("Rings"));
        assert_eq!(ask(&app, "trade-allowance", Value::Null)["usage"][0]["bySource"]["overlay"]["searches"], n + 1);
    }
    let _ = std::fs::remove_dir_all(dir);
}

/// Something may still hold the last game's: it doesn't read beside the new one.
#[test]
fn the_one_before_goes_quiet_when_a_game_starts() {
    let dir = folder("before", Game::Poe1);
    signed_in(&dir);
    put(&dir, "Client.txt", "old\n");
    let w = Arc::new(World::new(|_| reply(200, &[], r#"{"result":[]}"#)));
    let heard = Arc::new(Mutex::new(0));
    let count = heard.clone();
    *w.hook.lock().unwrap() = Some(Arc::new(move |name, _| *count.lock().unwrap() += usize::from(name.ends_with("::game-log"))));
    let log = dir.join("Client.txt");
    let (old, new) = (app(&dir, Game::Poe1, &w), app(&dir, Game::Poe2, &w));
    for a in [&old, &new] {
        ask(a, "trade-history", json!({ "league": "Standard" }));
        a.start();
        a.follow_log(log.to_str());
        a.answer("game-log-tail", &Value::Null);
    }
    // The setup window still sends its settings to the one it knew.
    old.config(&json!({ "clientLog": log.to_str() }));
    old.game_started();
    wait("the log opens", || new.log_path().is_some());
    std::thread::sleep(Duration::from_millis(300));
    std::io::Write::write_all(&mut std::fs::OpenOptions::new().append(true).open(&log).unwrap(), b"new\n").unwrap();
    std::thread::sleep(Duration::from_millis(600));
    assert_eq!(*heard.lock().unwrap(), 1, "the line is told once");
    old.lines(&[HIDEOUT.into()]);
    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(w.calls(), 0);
    new.lines(&[HIDEOUT.into()]);
    wait("the new one reads", || w.calls() == 1);
    // A question is still answered.
    assert_eq!(ask(&old, "personal-flag", Value::Null)["on"], true);
    drop((old, new));
    let _ = std::fs::remove_dir_all(dir);
}

/// Signing out clears the browser's folder, which can take seconds.
#[test]
fn turning_it_off_holds_up_nothing_else_and_quitting_waits_for_it() {
    for game in GAMES {
        let dir = folder("off", game);
        signed_in(&dir);
        let w = Arc::new(World { signing_out: Duration::from_millis(900), ..World::new(|_| reply(200, &[], "{}")) });
        let app = app(&dir, game, &w);
        ask(&app, "personal-flag", Value::Null);
        let off = { let app = app.clone(); std::thread::spawn(move || ask(&app, "personal-set", json!({ "on": false }))) };
        let from = Instant::now();
        wait("it is off", || ask(&app, "personal-flag", Value::Null)["on"] == false);
        app.lines(&[HIDEOUT.into()]);
        ask(&app, "experimental-set", json!({ "unlocked": true }));
        assert!(from.elapsed() < Duration::from_millis(600), "{:?}", from.elapsed());
        assert!(app.flush(Duration::from_secs(60)));
        assert_eq!(*w.signed_out.lock().unwrap(), 1, "the login is gone before the app ends");
        assert_eq!(read(&dir, "woke-personal/account.json")["account"], Value::Null);
        let saved = read(&dir, "apt-data/woke-app.json");
        assert_eq!((&saved["stashReader"], &saved["experimental"]), (&json!(false), &json!(true)));
        off.join().unwrap();
        let _ = std::fs::remove_dir_all(dir);
    }
}

/// The answer to "who is signed in" comes while the player signs out: some
/// times over, each a little later in it.
#[test]
fn a_late_answer_does_not_sign_you_in_again() {
    let dir = folder("late", Game::Poe1);
    signed_in(&dir);
    let (tell, told) = channel();
    let tell = Mutex::new(tell);
    let w = Arc::new(World::new(move |_| {
        let _ = tell.lock().unwrap().send(());
        reply(200, &[], ME)
    }));
    let app = app(&dir, Game::Poe1, &w);
    ask(&app, "personal-flag", Value::Null);
    for round in 0..20 {
        app.login_now(LoginNow::Kept);
        let it = app.clone();
        let asking = std::thread::spawn(move || ask(&it, "stash-auth-status", json!({ "verify": true })));
        told.recv_timeout(Duration::from_secs(5)).expect("the site was asked");
        let from = Instant::now();
        while from.elapsed() < Duration::from_micros(round * 15) {
            std::hint::spin_loop();
        }
        ask(&app, "stash-sign-out", Value::Null);
        asking.join().unwrap();
        assert_eq!(read(&dir, "woke-personal/account.json")["account"], Value::Null, "round {round}");
        assert_eq!(ask(&app, "stash-auth-status", Value::Null)["signedIn"], false, "round {round}");
    }
    let _ = std::fs::remove_dir_all(dir);
}

/// The same without luck: the sign-out comes while the answer is being taken
/// in, and has to wait for the end of that, or its half would be undone.
#[test]
fn a_sign_out_waits_for_an_answer_being_taken_in() {
    for game in GAMES {
        for (op, args) in [("stash-auth-status", json!({ "verify": true })), ("stash-tab-list", Value::Null)] {
            let dir = folder("between", game);
            put(&dir, "apt-data/woke-app.json", r#"{"stashReader":true,"stashReaderChosen":true,"stashSignedIn":true}"#);
            let w = Arc::new(World::new(|_| reply(200, &[], ME)));
            let app = app(&dir, game, &w);
            ask(&app, "stash-reader-config", json!({ "league": "Standard" }));
            app.login_now(LoginNow::Kept);
            let (to, out) = (Arc::downgrade(&app), Arc::new(Mutex::new(None)));
            let (going, (tell, told)) = (out.clone(), channel());
            let (told, between) = (Mutex::new(told), Arc::new(Mutex::new(vec![])));
            let seen = between.clone();
            *w.hook.lock().unwrap() = Some(Arc::new(move |_, p| {
                if p["topic"] != "stash-reader" { return }
                if p["data"]["account"].is_null() { return tell.send(()).unwrap_or(()) }
                let app = to.upgrade().unwrap();
                *going.lock().unwrap() = Some(std::thread::spawn(move || ask(&app, "stash-sign-out", Value::Null)));
                // The windows hear nothing of it before this is over.
                seen.lock().unwrap().push(told.lock().unwrap().recv_timeout(Duration::from_millis(300)).is_ok());
            }));
            ask(&app, op, args);
            out.lock().unwrap().take().expect("the name was told").join().unwrap();
            *w.hook.lock().unwrap() = None;
            assert_eq!(*between.lock().unwrap(), [false], "{op}: it came in between");
            assert_eq!(ask(&app, "stash-auth-status", Value::Null)["signedIn"], false, "{op}");
            assert_eq!(ask(&app, "stash-reader-status", Value::Null)["account"], Value::Null, "{op}");
            assert_eq!(ask(&app, "stash-reader-status", Value::Null)["error"]["kind"], "signed-out", "{op}");
            assert_eq!(read(&dir, "woke-personal/account.json")["account"], Value::Null, "{op}");
            let _ = std::fs::remove_dir_all(dir);
        }
    }
}

/// Who hears "signed in" can ask who it is.
#[test]
fn the_name_is_there_when_the_login_is_told() {
    for game in GAMES {
        let dir = folder("name", game);
        let w = Arc::new(World::new(|_| reply(200, &[], "{}")));
        let app = app(&dir, game, &w);
        ask(&app, "personal-flag", Value::Null);
        let to = Arc::downgrade(&app);
        let seen = Arc::new(Mutex::new(vec![]));
        let said = seen.clone();
        *w.hook.lock().unwrap() = Some(Arc::new(move |_, p| {
            if p["topic"] == "personal" && p["data"]["signedIn"] == true {
                let app = to.upgrade().unwrap();
                said.lock().unwrap().push(std::thread::spawn(move || ask(&app, "stash-auth-status", Value::Null)).join().unwrap());
            }
        }));
        app.login_now(LoginNow::In("exile0#1000"));
        assert_eq!(*seen.lock().unwrap(), [json!({ "signedIn": true, "account": "exile0#1000" })]);
        *w.hook.lock().unwrap() = None;
        let _ = std::fs::remove_dir_all(dir);
    }
}

/// A stash file without its time, which today's app takes too.
#[test]
fn a_poe2_stash_file_without_its_time_is_no_end_of_the_app() {
    for game in GAMES {
        let dir = folder("time", game);
        signed_in(&dir);
        let own = if game == Game::Poe2 { "woke-personal-poe2" } else { "woke-personal" };
        put(&dir, &format!("{own}/poe2-stash/Standard.json"), r#"{"version":1,"league":"Standard","account":"exile0#1000","items":[{"id":"a","category":"currency"},5]}"#);
        let w = Arc::new(World::new(|_| reply(200, &[], r#"{"id":"q","total":0,"result":[]}"#)));
        let app = app(&dir, game, &w);
        ask(&app, "poe2-stash", json!({ "league": "Standard", "read": "manual" }));
        wait("the sync ends", || ask(&app, "poe2-stash", json!({ "league": "Standard" }))["running"] == false);
        assert!(read(&dir, &format!("{own}/poe2-stash/Standard.json"))["readAt"].is_number());
        let _ = std::fs::remove_dir_all(dir);
    }
}

/// Your pick of tabs is each account's own, and told with the stash; what was read stays in it.
#[test]
fn the_tabs_picked_are_told_with_the_poe2_stash() {
    let dir = folder("tabs", Game::Poe2);
    signed_in(&dir);
    let items = json!([{ "id": "a", "category": "currency", "tab": "~b/o 14 exalted" }, { "id": "b", "category": "currency", "tab": "Shop" }]);
    put(&dir, "woke-personal-poe2/poe2-stash/Standard.json", &json!({ "version": 1, "league": "Standard", "account": "exile0#1000", "items": items, "readAt": 1 }).to_string());
    let w = Arc::new(World::new(|_| reply(200, &[], "{}")));
    let choice = json!({ "out": ["~b/o 14 exalted"], "known": ["~b/o 14 exalted", "Shop"] });
    {
        let app = app(&dir, Game::Poe2, &w);
        let stash = ask(&app, "poe2-stash", json!({ "league": "Standard" }));
        assert_eq!((&stash["tabChoice"], stash.as_object().unwrap().contains_key("tabChoice")), (&Value::Null, true));
        let mut args = choice.clone();
        args["league"] = "Standard".into();
        assert_eq!(ask(&app, "poe2-stash-tabs", args), choice);
        assert_eq!(ask(&app, "poe2-stash-tabs", json!({ "league": "Hardcore" })), Value::Null);
    }
    // Kept over a restart.
    let stash = ask(&app(&dir, Game::Poe2, &w), "poe2-stash", json!({ "league": "Standard" }));
    assert_eq!((&stash["tabChoice"], &stash["items"]), (&choice, &items));
    put(&dir, "woke-personal/account.json", r#"{"account":"other#1"}"#);
    assert_eq!(ask(&app(&dir, Game::Poe2, &w), "poe2-stash-tabs", json!({ "league": "Standard" })), Value::Null);
    assert_eq!(w.calls(), 0);
    let _ = std::fs::remove_dir_all(dir);
}

/// More single items than a search shows, so the currency is never seen whole: a stack that went still goes.
#[test]
fn a_poe2_stack_that_went_isnt_counted_for_ever() {
    let dir = folder("gone", Game::Poe2);
    signed_in(&dir);
    let item = |id: &str, name: &str, stack: u32, x: u32, at: f64| json!({ "id": id, "category": "currency", "tab": "$CUR", "typeLine": name, "stack": stack, "x": x, "y": 0, "readAt": at });
    let old = T0 - 3_600_000.;
    let items = json!([
        item("divine-old", "Divine Orb", 200, 7, old), item("divine", "Divine Orb", 423, 7, old + 1.),
        item("shard-old", "Regal Shard", 1, 23, old), item("shard", "Regal Shard", 1, 23, old + 1.), item("unseen", "Orb of Chance", 1, 9, old),
    ]);
    put(&dir, "woke-personal-poe2/poe2-stash/Standard.json", &json!({ "version": 1, "league": "Standard", "account": "exile0#1000", "items": items, "readAt": old }).to_string());
    let w = Arc::new(World::new(|req| {
        if req.path.contains("/fetch/") { return reply(200, &[], r#"{"result":[]}"#) }
        let q: Value = serde_json::from_str(req.body.as_deref().unwrap()).unwrap();
        let f = &q["query"]["filters"];
        let (kind, sale, stack) = (&f["type_filters"]["filters"]["category"]["option"], &f["trade_filters"]["filters"]["sale_type"]["option"], &f["misc_filters"]["filters"]["stack_size"]);
        let (total, ids): (u32, &[&str]) = match (kind.as_str(), sale.as_str(), stack["min"].as_f64()) {
            (None, ..) => (75, &["divine"]),
            (Some("currency"), Some("any"), None) => (75, &["divine"]),
            (Some("currency"), Some("unpriced"), None) => (75, &["divine"]),
            (Some("currency"), Some("unpriced"), Some(1.)) => (74, &["shard"]),
            (Some("currency"), Some("unpriced"), Some(100.)) => (1, &["divine"]),
            _ => (0, &[]),
        };
        reply(200, &[], &json!({ "id": "q", "total": total, "result": ids }).to_string())
    }));
    let app = app(&dir, Game::Poe2, &w);
    ask(&app, "poe2-stash", json!({ "league": "Standard", "read": "manual" }));
    wait("the sync ends", || ask(&app, "poe2-stash", json!({ "league": "Standard" }))["running"] == false);
    let left = read(&dir, "woke-personal-poe2/poe2-stash/Standard.json");
    let ids: Vec<&str> = left["items"].as_array().unwrap().iter().filter_map(|i| i["id"].as_str()).collect();
    assert_eq!(ids, ["divine", "shard", "unseen"], "one that may only not be shown stays");
    let _ = std::fs::remove_dir_all(dir);
}

/// A sale saved by today's app and read again is one sale, to the millisecond.
#[test]
fn a_sale_is_saved_once() {
    for game in GAMES {
        let dir = folder("sale", game);
        signed_in(&dir);
        let own = if game == Game::Poe2 { "woke-personal-poe2" } else { "woke-personal" };
        let at = 1_766_210_401_001i64;
        put(&dir, &format!("{own}/sales/Standard.json"), &json!({ "version": 1, "league": "Standard", "readAt": 1, "sales": [{ "id": "i", "at": at }] }).to_string());
        let w = Arc::new(World::new(|_| {
            reply(200, &[], r#"{"result":[{"item_id":"i","time":"2025-12-20T06:00:01.001Z","item":{"typeLine":"Ring"},"price":{"amount":1,"currency":"chaos"}}]}"#)
        }));
        let got = ask(&app(&dir, game, &w), "trade-history", json!({ "league": "Standard", "read": "manual" }));
        assert_eq!((got["sales"].as_array().unwrap().len(), &got["sales"][0]["at"], &got["sales"][0]["typeLine"]), (1, &json!(at), &json!("Ring")));
        let _ = std::fs::remove_dir_all(dir);
    }
}

/// Asked one after another from threads of their own, the last save stays.
#[test]
fn saves_keep_the_order_they_came_in() {
    let dir = folder("order", Game::Poe1);
    let app = Arc::new(Background::new(dir.clone(), Game::Poe1, Arc::new(|_: &str, _: Value| ())));
    for round in 0..2 {
        let saves: Vec<_> = (0..12)
            .map(|n| {
                let app = app.clone();
                let args = json!({ "deaths": [n], "runs": vec![round; 20_000] });
                let one = std::thread::spawn(move || ask(&app, "death-recap-write", args));
                std::thread::sleep(Duration::from_millis(4));
                one
            })
            .collect();
        saves.into_iter().for_each(|s| drop(s.join().unwrap()));
        assert_eq!(read(&dir, "woke-death-recap/deaths.json")["deaths"], json!([11]), "round {round}");
    }
    let _ = std::fs::remove_dir_all(dir);
}

/// Whoever saves a game's records, the others with that game open know of it, and the other game never has it.
#[test]
fn a_game_s_files_are_one_for_everybody() {
    let dir = folder("one", Game::Poe1);
    let w = Arc::new(World::new(|_| reply(200, &[], "")));
    for (game, other) in [(Game::Poe1, Game::Poe2), (Game::Poe2, Game::Poe1)] {
        let (mine, theirs) = (app(&dir, game, &w), app(&dir, other, &w));
        let list = |a: &Background| ask(a, "sessions-list", Value::Null).as_array().unwrap().len();
        assert_eq!((list(&mine), list(&theirs)), (0, 0));
        woke_background::files_of(&dir, game, "sessions-save", &json!({ "session": { "id": "a", "startedAt": 1 } })).unwrap().unwrap();
        assert_eq!((list(&mine), list(&theirs)), (1, 0));
        ask(&mine, "sessions-delete", json!({ "id": "a" }));
        assert_eq!(woke_background::files_of(&dir, game, "sessions-list", &Value::Null).unwrap().unwrap(), "[]");
    }
    assert!(woke_background::files_of(&dir, Game::Poe1, "stash-reader-read", &Value::Null).is_none());
    let _ = std::fs::remove_dir_all(dir);
}

/// A read that ends in a panic: who waited for it is told so, and the next one runs.
#[test]
fn a_read_that_broke_off_is_over() {
    use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
    for (game, op, args) in [
        (Game::Poe1, "trade-history", json!({ "league": "Standard", "read": "manual" })),
        (Game::Poe2, "trade-history", json!({ "league": "Standard", "read": "manual" })),
        (Game::Poe1, "stash-reader-read", Value::Null),
        (Game::Poe1, "character-sync", json!({ "read": "now" })),
        (Game::Poe2, "poe2-stash", json!({ "league": "Standard", "read": "manual" })),
    ] {
        let dir = folder(&format!("broke-{op}"), game);
        signed_in(&dir);
        put(&dir, "woke-personal/tabs.json", r#"{"Standard":{"choice":{"template":"league","ids":[]},"sets":[]}}"#);
        let w = Arc::new(World::new(|_| {
            // Time for the other one to come and wait.
            std::thread::sleep(Duration::from_millis(300));
            resume_unwind(Box::new(()))
        }));
        let app = app(&dir, game, &w);
        ask(&app, "stash-reader-config", json!({ "league": "Standard" }));
        let one = || catch_unwind(AssertUnwindSafe(|| app.answer(op, &args)));
        let (done, over) = channel();
        std::thread::scope(|s| {
            for _ in 0..2 {
                let (done, one) = (done.clone(), &one);
                s.spawn(move || {
                    let _ = done.send(one());
                });
                wait("the first asks", || w.calls() == 1);
            }
            let said: Vec<_> = (0..2).map(|_| over.recv_timeout(Duration::from_secs(10)).expect(op)).collect();
            if op != "poe2-stash" {
                assert_eq!(said.iter().filter(|s| s.is_err()).count(), 1, "{op}");
                let other = format!("{:?}", said.iter().find_map(|s| s.as_ref().ok()));
                assert!(other.contains("Something went wrong"), "{op}: {other}");
            }
        });
        if op == "poe2-stash" {
            wait("the sync ends", || ask(&app, op, json!({ "league": "Standard" }))["running"] == false);
        }
        *w.now.lock().unwrap() += 24. * 3_600_000.;
        let _ = one();
        wait(op, || w.calls() == 2);
        drop(app);
        let _ = std::fs::remove_dir_all(dir);
    }
}
