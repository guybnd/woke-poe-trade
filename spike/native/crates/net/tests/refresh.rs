//! Prices kept fresh while the player only plays, against a stand-in
//! poe.ninja and a clock the tests move.

use woke_settings::played::Played;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use woke_net::client::Clock;
use woke_net::http::{Headers, Request, Response, Transport};
use woke_net::prices::book::Query;
use woke_net::prices::store::Prices;
use woke_net::{Client, ClientOptions};

const MINUTE: u64 = 60_000;
const START: f64 = 1_797_854_400_000.0;

#[derive(Clone, Default)]
struct FakeClock(Arc<AtomicU64>, f64);
impl Clock for FakeClock {
    fn now(&self) -> f64 {
        self.0.load(Ordering::SeqCst) as f64 - self.1
    }
    fn wall(&self) -> f64 {
        START + self.0.load(Ordering::SeqCst) as f64
    }
    fn sleep(&self, ms: f64) {
        self.0.fetch_add(ms.ceil() as u64, Ordering::SeqCst);
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Says {
    TooMany,
    Prices(u32),
    Error,
    /// The first half of the list.
    CutShort,
    /// A good answer with no prices in it.
    Empty,
}

#[derive(Clone)]
struct Ninja {
    asked: Arc<Mutex<Vec<String>>>,
    says: Arc<Mutex<Says>>,
}
impl Transport for Ninja {
    fn send(&self, req: &Request) -> Result<Response, String> {
        assert_eq!(req.host, "poe.ninja");
        self.asked.lock().unwrap().push(req.path.clone());
        let says = *self.says.lock().unwrap();
        let price = if let Says::Prices(p) = says { p } else { 1 };
        let mut body = if req.path.starts_with("/poe1/") {
            match says {
                Says::Empty => r#"{"currencyOverviews":[],"itemOverviews":[]}"#.to_string(),
                _ => format!(r#"{{"currencyOverviews":[{{"type":"Currency","lines":[{{"name":"Divine Orb","chaos":{price},"graph":[0,1,2,2,3,4,5]}}]}}],"itemOverviews":[]}}"#),
            }
        } else if says != Says::Empty && req.path.ends_with("&type=Currency") {
            format!(
                r#"{{"core":{{"items":[],"rates":{{"exalted":{price},"chaos":50}},"primary":"divine","secondary":"chaos"}},
                "lines":[{{"id":"exalted","primaryValue":{},"volumePrimaryValue":900,"sparkline":{{"data":[0,1,2],"totalChange":2}}}},{{"id":"divine","primaryValue":1,"volumePrimaryValue":900,"sparkline":{{"data":[0,1,2],"totalChange":2}}}}],
                "items":[{{"id":"exalted","name":"Exalted Orb","detailsId":"exalted-orb"}},{{"id":"divine","name":"Divine Orb","detailsId":"divine-orb"}}]}}"#,
                1.0 / f64::from(price)
            )
        } else {
            r#"{"core":{"items":[],"rates":{},"primary":"divine"},"lines":[],"items":[]}"#.to_string()
        };
        if says == Says::CutShort {
            body.truncate(body.len() / 2);
        }
        Ok(Response { status: match says { Says::Error => 503, Says::TooMany => 429, _ => 200 }, headers: Headers::default(), body: body.into_bytes() })
    }
}

fn until(what: &str, mut is: impl FnMut() -> bool) {
    let end = Instant::now() + Duration::from_secs(10);
    while !is() {
        assert!(Instant::now() < end, "never: {what}");
        std::thread::sleep(Duration::from_millis(1));
    }
}

struct Rig {
    client: Client,
    ninja: Ninja,
    clock: FakeClock,
    prices: Prices,
    dir: PathBuf,
    poe2: bool,
}
impl Drop for Rig {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}
fn played(league: &str, poe2: bool) -> Played { Played::new(if poe2 { woke_settings::Game::Poe2 } else { woke_settings::Game::Poe1 }, league) }
impl Rig {
    fn new(name: &str, poe2: bool) -> Rig {
        let dir = std::env::temp_dir().join(format!("woke-refresh-{name}-{poe2}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let ninja = Ninja { asked: Arc::default(), says: Arc::new(Mutex::new(Says::Prices(180))) };
        let clock = FakeClock::default();
        let client = Client::with(ClientOptions { poe2, ..Default::default() }, Box::new(ninja.clone()), Box::new(clock.clone()));
        let prices = Prices::new(&client, dir.clone(), dir.clone(), || {});
        Rig { client, ninja, clock, prices, dir, poe2 }
    }
    fn league(&self, league: &str) {
        self.prices.play(&played(league, self.poe2));
        self.settle();
    }
    fn settle(&self) {
        // Its thread looks before it starts a download.
        std::thread::sleep(Duration::from_millis(15));
        until("the download ends", || !self.prices.is_loading());
    }
    /// Plays on, looked in on every minute as the store's own thread is every four.
    fn play(&self, minutes: u64) {
        for _ in 0..minutes {
            self.clock.0.fetch_add(MINUTE, Ordering::SeqCst);
            self.prices.look();
            self.settle();
        }
    }
    fn says(&self, says: Says) {
        *self.ninja.says.lock().unwrap() = says;
    }
    /// Whole refreshes asked for: PoE 2's come as one request per category.
    fn asked(&self) -> usize {
        let asked = self.ninja.asked.lock().unwrap();
        asked.iter().filter(|p| p.starts_with("/poe1/") || p.ends_with("/overview?league=Covens&type=Currency") || p.ends_with("/overview?league=Standard&type=Currency")).count()
    }
    fn total(&self) -> usize {
        self.ninja.asked.lock().unwrap().len()
    }
    /// The price the stand-in was told to give.
    fn price(&self) -> Option<u32> {
        let book = self.prices.book();
        if !self.poe2 {
            return book.find(&Query::item("Divine Orb")).map(|f| f.row.chaos.round() as u32);
        }
        let (d, e) = (book.find(&Query::item("Divine Orb"))?.row.chaos, book.find(&Query::item("Exalted Orb"))?.row.chaos);
        Some((d / e).round() as u32)
    }
}

fn both(test: impl Fn(bool)) {
    test(false);
    test(true);
}

/// A PC's: it moves a part of a millisecond each time it's looked at.
#[derive(Clone, Default)]
struct Moving(Arc<AtomicU64>);
impl Clock for Moving {
    fn now(&self) -> f64 { self.0.fetch_add(1, Ordering::SeqCst) as f64 * 0.37 }
    fn wall(&self) -> f64 { START }
    fn sleep(&self, _: f64) {}
}
/// Saved prices are named by it and looked for by it as a whole number.
#[test]
fn prices_are_of_a_whole_millisecond() {
    both(|poe2| {
        let dir = std::env::temp_dir().join(format!("woke-refresh-whole-{poe2}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let ninja = Ninja { asked: Arc::default(), says: Arc::new(Mutex::new(Says::Prices(180))) };
        let client = Client::with(ClientOptions { poe2, ..Default::default() }, Box::new(ninja), Box::new(Moving::default()));
        let prices = Prices::new(&client, dir.clone(), dir.clone(), || {});
        prices.play(&played("Covens", poe2));
        until("the prices", || prices.book().updated_at.is_some());
        let at = prices.book().updated_at.unwrap();
        assert!(at.fract() == 0. && (at - START).abs() < 1000., "{at}");
        drop(prices);
        let _ = std::fs::remove_dir_all(dir);
    });
}

#[test]
fn a_kept_league_is_refreshed_with_nothing_open() {
    both(|poe2| {
        let r = Rig::new("kept", poe2);
        r.prices.keep(true);
        r.league("Covens");
        assert_eq!((r.asked(), r.price()), (1, Some(180)));
        r.says(Says::Prices(200));
        r.play(30);
        assert_eq!((r.asked(), r.price()), (1, Some(180)), "good for 31 minutes");
        r.play(6);
        assert_eq!((r.asked(), r.price()), (2, Some(200)), "then asked for again");
        r.play(6 * 60 - 36);
        // Looks fall every 4 minutes, so a refresh comes every 32.
        assert_eq!(r.asked(), 1 + 6 * 60 / 32, "six hours of play");
    });
}

#[test]
fn nothing_is_asked_for_when_no_tool_follows_prices() {
    both(|poe2| {
        let r = Rig::new("off", poe2);
        r.league("Covens");
        r.play(180);
        assert_eq!(r.asked(), 1, "only the league's first load");
        r.prices.keep(true);
        r.settle();
        assert_eq!(r.asked(), 2, "a tool switched on gets them at once");
        r.prices.keep(false);
        r.play(180);
        assert_eq!(r.asked(), 2);
    });
}

#[test]
fn windows_opening_and_closing_ask_for_nothing_more() {
    both(|poe2| {
        let r = Rig::new("windows", poe2);
        r.prices.keep(true);
        r.league("Covens");
        for _ in 0..64 {
            for _ in 0..20 {
                r.prices.want();
            }
            r.prices.keep(true);
            r.prices.play(&played("Covens", poe2));
            r.play(1);
        }
        assert_eq!(r.asked(), 3, "at 0, 31 and 62 minutes");
    });
}

#[test]
fn a_bad_refresh_keeps_the_last_good_prices() {
    both(|poe2| {
        for bad in [Says::Error, Says::CutShort, Says::Empty] {
            let r = Rig::new("bad", poe2);
            r.prices.keep(true);
            r.league("Covens");
            r.says(bad);
            r.play(32);
            assert_eq!((r.asked(), r.price()), (2, Some(180)), "{bad:?}");
            r.play(40);
            assert_eq!(r.price(), Some(180), "{bad:?}");
            assert!(r.asked() <= 12, "{bad:?}: once a look, no more: {}", r.asked());
            r.says(Says::Prices(220));
            r.play(8);
            assert_eq!(r.price(), Some(220), "{bad:?}: back within two looks");
        }
    });
}

/// "Try again" doesn't wait for the next turn, but for poe.ninja's pause it does.
#[test]
fn another_try_is_made_at_once() {
    both(|poe2| {
        let r = Rig::new("again", poe2);
        r.says(Says::Error);
        r.league("Covens");
        assert_eq!((r.asked(), r.price()), (1, None));
        r.prices.want();
        r.settle();
        assert_eq!(r.asked(), 1, "not its turn yet");
        r.says(Says::Prices(200));
        r.prices.again();
        r.settle();
        assert_eq!((r.asked(), r.price()), (2, Some(200)));
        r.prices.again();
        r.settle();
        assert_eq!(r.asked(), 2, "fresh ones stay");

        let r = Rig::new("paused", poe2);
        r.says(Says::TooMany);
        r.league("Covens");
        let asked = r.total();
        assert_eq!(r.client.pause_text(), "60000");
        r.says(Says::Prices(200));
        r.prices.again();
        r.settle();
        assert_eq!((r.total(), r.price()), (asked, None));
        r.clock.0.fetch_add(MINUTE, Ordering::SeqCst);
        assert_eq!(r.client.pause_text(), "0");
        r.prices.again();
        r.settle();
        assert_eq!(r.price(), Some(200));
    });
}

#[test]
fn going_back_to_a_league_asks_for_nothing_new() {
    both(|poe2| {
        let r = Rig::new("league", poe2);
        r.prices.keep(true);
        r.league("Covens");
        r.play(10);
        r.says(Says::Prices(90));
        r.prices.play(&played("Standard", poe2));
        assert_ne!(r.price(), Some(180), "another league's prices go at once");
        r.settle();
        assert_eq!((r.asked(), r.price()), (2, Some(90)));
        r.league("Covens");
        assert_eq!((r.asked(), r.price()), (2, Some(180)), "its prices are 10 minutes old");
        r.play(20);
        assert_eq!(r.asked(), 2);
        r.play(5);
        assert_eq!((r.asked(), r.price()), (3, Some(90)), "they count from when they were loaded");
        // A private or Ruthless league has none.
        r.prices.play(&Played { priced: None, ..played("Standard", poe2) });
        r.play(120);
        assert_eq!(r.asked(), 3);
        assert_eq!(r.price(), None);
    });
}

#[test]
fn a_game_started_again_goes_on_with_its_prices() {
    both(|poe2| {
        let r = Rig::new("again", poe2);
        r.prices.keep(true);
        r.league("Covens");
        r.play(12);
        r.prices.stop();
        let last = r.prices.last();
        r.play(60);
        assert_eq!(r.asked(), 1, "a stopped store asks for nothing");

        // The next client's clock starts from nothing.
        let next = |last, after: u64| {
            r.clock.0.fetch_add(after, Ordering::SeqCst);
            let clock = FakeClock(r.clock.0.clone(), r.clock.0.load(Ordering::SeqCst) as f64);
            let client = Client::with(ClientOptions { poe2, ..Default::default() }, Box::new(r.ninja.clone()), Box::new(clock));
            let p = Prices::new(&client, r.dir.clone(), r.dir.clone(), || {});
            p.go_on(last);
            p.keep(true);
            p.play(&played("Covens", poe2));
            until("loaded", || !p.is_loading());
            p
        };
        let p = next(last, 0);
        assert_eq!(r.asked(), 2, "72 minutes old: loaded anew");
        p.stop();
        let p = next(p.last(), 5 * MINUTE);
        assert_eq!(r.asked(), 2, "5 minutes old: still good");
        assert!(p.book().divine.is_some());
        // The other game never gets them.
        p.play(&played("Covens", !poe2));
        assert!(p.book().find(&Query::item("Divine Orb")).is_none());
        until("the other game's", || !p.is_loading());
        assert_eq!(p.book().poe2, !poe2);
        // And back: this game's own again, never the other's of the same league.
        p.play(&played("Covens", poe2));
        assert_eq!(p.book().poe2, poe2);
        until("this game's", || !p.is_loading());
        assert_eq!((p.book().poe2, p.book().divine.is_some()), (poe2, true));
    });
}

/// What today's page asks the app to pass on.
fn page_asks(r: &Rig, league: &str) {
    let paths: Vec<String> = if r.poe2 {
        let mut all = r.ninja.asked.lock().unwrap().clone();
        all.sort();
        all.dedup();
        all
    } else {
        vec![format!("/poe1/api/economy/current/dense/overviews?league={league}&language=en")]
    };
    for p in paths {
        assert!(r.client.send(&Request::get("poe.ninja", p)).unwrap().ok());
    }
}

#[test]
fn the_page_and_the_native_windows_share_one_refresh() {
    both(|poe2| {
        let r = Rig::new("page", poe2);
        r.prices.keep(true);
        r.league("Covens");
        let (first, lists) = (r.total(), r.total());
        r.play(3);
        page_asks(&r, "Covens");
        assert_eq!(r.total(), first, "the page gets what is there");

        // The page's own half hour is up first.
        r.play(27);
        r.says(Says::Prices(210));
        page_asks(&r, "Covens");
        assert_eq!(r.total(), first + lists);
        r.play(1);
        assert_eq!((r.total(), r.price()), (first + lists, Some(210)), "native takes the page's");
        r.play(29);
        assert_eq!(r.total(), first + lists, "and counts from it");
    });
}

#[test]
fn a_league_written_the_browsers_way_is_the_same() {
    let r = Rig::new("marks", false);
    r.prices.keep(true);
    r.league("Guy's Best (PL1)");
    page_asks(&r, "Guy%27s%20Best%20%28PL1%29");
    page_asks(&r, "Guy's%20Best%20(PL1)");
    assert_eq!(r.total(), 1);
}

#[test]
fn a_refresh_doesnt_hold_up_a_price_check() {
    both(|poe2| {
        let r = Rig::new("busy", poe2);
        r.prices.keep(true);
        r.league("Covens");
        let mut worst = Duration::ZERO;
        for _ in 0..20 {
            r.clock.0.fetch_add(33 * MINUTE, Ordering::SeqCst);
            r.prices.look();
            for _ in 0..200 {
                let start = Instant::now();
                assert!(r.price().is_some());
                worst = worst.max(start.elapsed());
            }
            r.settle();
        }
        println!("poe2 {poe2}: slowest look at a price during 20 refreshes: {worst:?}");
    });
}
