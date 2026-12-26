//! Trades inside a made-up app: the log, the files, the clicks and the other game,
//! with no window open.
use serde_json::{Value, json};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::SeqCst};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use woke_feature::log::Opened;
use woke_feature::*;
use woke_settings::{Game, Settings};
use woke_trades::book::{Reply, Step, StepState};
use woke_net::prices::book::PriceBook;
use woke_trades::feature::{Around, Do, KIND, Shown, Trades};
use woke_trades::sales::Totals;

type Lines = Vec<(String, Option<i64>)>;
#[derive(Default)]
struct Fake { settings: Mutex<Arc<Value>>, asked: Mutex<Vec<(String, Value)>>, offers: Mutex<[Vec<Value>; 2]>, trades: Mutex<[Vec<Value>; 2]>, locked: AtomicBool, logs: Mutex<[Lines; 2]>, chat: Mutex<Vec<String>>, sounds: AtomicU32, faults: AtomicU32, /** The next sound is a fault. */ breaks: AtomicBool, slow: AtomicBool, /** What today's pages were told. */ told: Mutex<Vec<String>> }
impl App for Fake {
    fn settings(&self) -> Arc<Value> { self.settings.lock().unwrap().clone() }
    fn change(&self, f: &mut dyn FnMut(&mut Value)) { let mut s = self.settings.lock().unwrap(); let mut v = (**s).clone(); f(&mut v); *s = Arc::new(v) }
    fn ask(&self, game: Option<Game>, op: &str, args: &Value) -> Asked {
        if self.locked.load(SeqCst) { return Err("held by another program".into()) }
        let g = two(game.expect("a game's file"));
        if op == "offer-history-add" && self.slow.load(SeqCst) { std::thread::sleep(Duration::from_millis(400)) }
        self.asked.lock().unwrap().push((op.into(), args.clone()));
        let (mut offers, mut trades) = (self.offers.lock().unwrap(), self.trades.lock().unwrap());
        Ok(match op {
            "offer-history-list" => json!(offers[g]).to_string(),
            "trades-list" => json!(trades[g]).to_string(),
            "offer-history-add" => { offers[g].retain(|o| o["id"] != args["offer"]["id"]); offers[g].insert(0, args["offer"].clone()); "true".into() }
            "offer-history-delete" => { offers[g].retain(|o| o["id"] != args["id"]); "true".into() }
            "trades-add" => { trades[g].insert(0, args["trade"].clone()); "true".into() }
            "trades-delete" => { trades[g].retain(|o| o["id"] != args["id"]); "true".into() }
            _ => panic!("{op}"),
        })
    }
    /// Each line is ten long.
    fn read_back(&self, path: &str, since: Option<i64>, from: u64, to: u64) -> Lines {
        self.logs.lock().unwrap()[(path == "two") as usize][from as usize / 10..to as usize / 10].iter().filter(|l| since.is_none_or(|s| l.1.is_some_and(|t| t >= s))).cloned().collect()
    }
    fn chat(&self, text: &str) -> u32 { let mut c = self.chat.lock().unwrap(); c.push(text.into()); c.len() as u32 }
    fn search_stash(&self, _: &str) {}
    fn sound(&self, _: Sound) { assert!(!self.breaks.swap(false, SeqCst), "made to break"); self.sounds.fetch_add(1, SeqCst); }
    fn open(&self, _: &str, _: Value) {}
    fn link(&self, _: &str) {}
    fn alert(&self, _: &str, _: &str) {}
    fn tell_page(&self, topic: &str, _: Value) { self.told.lock().unwrap().push(topic.into()) }
    fn log(&self, line: &str) { if line.contains("a fault") { self.faults.fetch_add(1, SeqCst); } }
}
fn book(g: Game) -> Arc<PriceBook> {
    let divine = if g == Game::Poe2 { 300 } else { 200 };
    let text = json!([{ "type": "Currency", "lines": [{ "name": "Divine Orb", "chaos": divine }, { "name": "Exalted Orb", "chaos": 10 }] }]).to_string();
    Arc::new(PriceBook::read(text, "Mirage", g == Game::Poe2, 1.).unwrap())
}
/// The tests' lines have their milliseconds second.
fn written(l: &str) -> Option<i64> { l.split(' ').nth(2)?.parse().ok() }

fn settings(game: Game, on: bool) -> Settings {
    let mut s = Settings::new(game, json!({ "widgets": [{ "wmId": 3, "wmType": KIND }] }));
    let id = s.book().modules.iter().find(|m| m.widgets.iter().any(|w| w == KIND)).unwrap().id.clone();
    s.set_module(&id, on);
    s
}
struct Run { app: Arc<Fake>, all: Features, h: Handle<Trades>, at: [u64; 2], game: Game }
fn run(game: Game, app: Arc<Fake>) -> Run {
    let played = Played::new(game, "Mirage");
    *app.settings.lock().unwrap() = Arc::new(json!({ "widgets": [{ "wmId": 3, "wmType": KIND }] }));
    let all = Features::new(app.clone(), played.clone());
    let around = Around::new(now());
    let h = all.add(move || Trades::new(around.clone()));
    let mut r = Run { app, all, h, at: [0; 2], game };
    let s = settings(game, true);
    r.all.settings(&|k| s.widget_on(k));
    r.all.prices(book(game));
    r.open();
    r
}
fn now() -> i64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64 }
fn two(g: Game) -> usize { (g == Game::Poe2) as usize }
fn line(at: i64, text: &str) -> String { format!("2026/11/04 21:40:00 {at} cff94598 [INFO Client 21088] {text}") }
fn wants(g: Game, who: &str) -> String { format!("@From {who}: Hi, I would like to buy your {} in Standard (stash tab \"Sale\"; position: left 3, top 5)", if g == Game::Poe2 { "Tabula Rasa Garment listed for 60 exalted" } else { "Tabula Rasa Simple Robe listed for 300 chaos" }) }
impl Run {
    fn open(&mut self) {
        let i = two(self.game);
        self.at[i] = self.app.logs.lock().unwrap()[i].len() as u64 * 10;
        self.all.log_opened(Opened { path: ["one", "two"][i].into(), poe2: i == 1, id: i as u64 + 1, at: self.at[i] });
    }
    fn write(&mut self, text: &str) {
        let (i, l) = (two(self.game), line(now(), text));
        self.app.logs.lock().unwrap()[i].push((l.clone(), Some(now())));
        self.at[i] += 10;
        self.all.log_lines(["one", "two"][i], &[l], written, self.at[i]);
    }
    fn switch(&mut self, g: Game) { self.game = g; self.all.played(Played::new(g, "Mirage")); self.open() }
    fn until(&self, what: &str, f: impl Fn(&Shown) -> bool) -> Arc<Shown> {
        let end = Instant::now() + Duration::from_secs(8);
        loop {
            if let Some(s) = self.h.state() && f(&s) { return s }
            assert!(Instant::now() < end, "{what}: {:?}", self.h.state());
            std::thread::sleep(Duration::from_millis(1));
        }
    }
    fn stop(self) -> Arc<Fake> { assert!(self.all.stop(Duration::from_secs(5))); assert_eq!(self.app.faults.load(SeqCst), 0); self.app }
}
fn whos(l: &[Value]) -> Vec<&str> { l.iter().map(|o| o["who"].as_str().unwrap()).collect() }

#[test]
fn a_whisper_is_kept_answered_and_logged_with_no_window() {
    for g in [Game::Poe1, Game::Poe2] {
        let mut r = run(g, Arc::default());
        r.write(&wants(g, "Kaltenhalt"));
        let s = r.until("it came", |s| s.count == 1);
        assert!(s.in_dock && s.lines.len() == 1 && s.front.is_some());
        assert_eq!(s.offers[0].value.as_deref(), Some(if g == Game::Poe2 { "2 div" } else { "1.5 div" }));
        assert_eq!(r.app.sounds.load(SeqCst), 1);
        assert!(r.all.key("woke-trade:3:step"));
        let s = r.until("invited", |s| s.offers[0].offer.step == 1);
        assert_eq!(*r.app.chat.lock().unwrap(), ["/invite Kaltenhalt"]);
        assert!(s.offers[0].unsent.is_none());
        r.all.sent(1, Err(Unsent::Away));
        r.until("taken back", |s| s.offers[0].unsent.is_some() && s.offers[0].offer.state(Step::Invite) == StepState::Now);
        r.write(": Kaltenhalt has joined the area.");
        r.until("here", |s| s.here);
        r.write(": Trade accepted.");
        let s = r.until("sold", |s| s.sales.len() == 1);
        assert_eq!((s.sales[0].league.as_str(), s.sales[0].who.as_str()), ("Mirage", "Kaltenhalt"));
        let end = Instant::now() + Duration::from_secs(8);
        while r.app.told.lock().unwrap().is_empty() { assert!(Instant::now() < end, "Sessions hears of it"); std::thread::sleep(Duration::from_millis(1)) }
        assert_eq!(*r.app.told.lock().unwrap(), ["trades-changed"], "once it's in the file, and only for the trade");
        assert_eq!((s.totals, s.totals.sales), (Totals::of(s.sales.iter()), 1), "the sums go with the list");
        r.h.act(Do::RemoveSale(s.sales[0].id.clone()));
        assert_eq!(r.until("removed", |s| s.sales.is_empty()).totals, Totals::default());
        r.h.act(Do::Undo(r.until("undo", |s| s.note.is_some()).note.as_ref().unwrap().n));
        assert_eq!(r.until("back", |s| s.sales.len() == 1).totals.sales, 1);
        let app = r.stop();
        assert!(app.told.lock().unwrap().iter().all(|t| t == "trades-changed"));
        assert_eq!(app.trades.lock().unwrap()[two(g)].len(), 1);
        assert!(app.trades.lock().unwrap()[1 - two(g)].is_empty());
    }
}

#[test]
fn history_stays_folded_or_open_as_in_the_app_before() {
    for (g, before) in [(Game::Poe1, true), (Game::Poe2, true), (Game::Poe1, false)] {
        let app: Arc<Fake> = Arc::default();
        let tool = |more: Value| { let mut w = json!({ "wmId": 3, "wmType": KIND }); w.as_object_mut().unwrap().extend(more.as_object().unwrap().clone()); Arc::new(json!({ "widgets": [w] })) };
        let start = |now: Value| {
            *app.settings.lock().unwrap() = tool(now);
            let all = Features::new(app.clone(), Played::new(g, "Mirage"));
            let around = Around::after(self::now(), move || before);
            let h = all.add(move || Trades::new(around.clone()));
            all.settings(&|_| true);
            let r = Run { app: app.clone(), all, h, at: [0; 2], game: g };
            let open = r.until("up", |s| s.sales_read).history_open;
            r.h.act(Do::HistoryOpen(!open));
            r.all.settings(&|_| true);
            r.until("the other way", |s| s.history_open != open);
            r.stop();
            open
        };
        assert_eq!(start(json!({})), before);
        // Once it was folded or opened here, that counts.
        assert_eq!(start(json!({ "historyOpen": !before })), !before);
    }
}

#[test]
fn a_restart_reads_the_log_and_the_files() {
    for g in [Game::Poe1, Game::Poe2] {
        let mut r = run(g, Arc::default());
        r.write(&wants(g, "Open"));
        r.write(&wants(g, "Closed"));
        let s = r.until("both", |s| s.count == 2);
        let id = s.offers.iter().find(|o| o.offer.who == "Closed").unwrap().offer.id.clone();
        r.h.act(Do::Dismiss(id));
        r.until("closed", |s| s.count == 1);
        let app = r.stop();
        assert_eq!(whos(&app.offers.lock().unwrap()[two(g)]), ["Closed"]);
        let sounds = app.sounds.load(SeqCst);
        // The log has whole seconds: one in the second the app starts counts as news.
        std::thread::sleep(Duration::from_millis(1100));
        let r = run(g, app);
        let s = r.until("read back", |s| s.count > 0);
        assert_eq!((s.count, s.offers[0].offer.who.as_str(), s.lines.len(), s.older.len()), (1, "Open", 1, 1), "{s:?}");
        assert_eq!(r.stop().sounds.load(SeqCst), sounds, "no sound for old ones");
    }
}

#[test]
fn each_game_has_its_own_offers_and_files() {
    let mut r = run(Game::Poe1, Arc::default());
    r.write(&wants(Game::Poe1, "First"));
    r.until("first", |s| s.count == 1);
    r.switch(Game::Poe2);
    r.until("nothing here", |s| s.game == woke_core::Game::Poe2 && s.offers.is_empty());
    r.write(&wants(Game::Poe2, "Second"));
    let s = r.until("second", |s| s.count == 1);
    r.h.act(Do::Dismiss(s.offers[0].offer.id.clone()));
    r.until("closed", |s| s.count == 0);
    r.switch(Game::Poe1);
    let s = r.until("back", |s| s.game == woke_core::Game::Poe1);
    assert_eq!(s.offers.iter().map(|o| o.offer.who.as_str()).collect::<Vec<_>>(), ["First"]);
    let s = r.until("still one", |s| s.count == 1);
    r.h.act(Do::Reply(s.offers[0].offer.id.clone(), Reply::Sold));
    r.until("sold", |s| s.count == 0);
    let app = r.stop();
    let offers = app.offers.lock().unwrap();
    assert_eq!((whos(&offers[0]), whos(&offers[1])), (vec!["First"], vec!["Second"]));
}

#[test]
fn files_held_for_a_moment_cost_nothing() {
    for g in [Game::Poe1, Game::Poe2] {
        let app = Arc::<Fake>::default();
        // Closed before the restart: only the file knows it.
        let mut r = run(g, app.clone());
        r.write(&wants(g, "Closed"));
        let s = r.until("came", |s| s.count == 1);
        r.h.act(Do::Dismiss(s.offers[0].offer.id.clone()));
        r.until("closed", |s| s.count == 0);
        r.stop();
        app.locked.store(true, SeqCst);
        let mut r = run(g, app.clone());
        r.write(&wants(g, "Live"));
        std::thread::sleep(Duration::from_millis(100));
        assert!(r.h.state().is_none_or(|s| s.count == 0), "it waits for the file");
        app.locked.store(false, SeqCst);
        let s = r.until("read", |s| s.count > 0);
        assert_eq!((s.count, s.offers[0].offer.who.as_str(), s.sales_read), (1, "Live", true), "{s:?}");
        assert_eq!(whos(&app.offers.lock().unwrap()[two(g)]), ["Closed"]);
        r.stop();
    }
}

#[test]
fn a_file_that_stays_shut_says_so_and_offers_still_come() {
    let app = Arc::<Fake>::default();
    app.locked.store(true, SeqCst);
    let mut r = run(Game::Poe1, app);
    r.write(&wants(Game::Poe1, "Live"));
    let s = r.until("after three tries", |s| s.count == 1);
    assert!(s.note.as_ref().is_some_and(|n| n.text.starts_with("Couldn't read the offer history")), "{s:?}");
    assert!(s.sales_error.is_some());
    r.app.locked.store(false, SeqCst);
    r.h.act(Do::ReadSales);
    r.until("read", |s| s.sales_error.is_none() && s.sales_read);
    r.stop();
}

#[test]
fn events_at_startup_dont_use_up_the_tries() {
    let app = Arc::<Fake>::default();
    let mut r = run(Game::Poe1, app.clone());
    r.write(&wants(Game::Poe1, "Closed"));
    let s = r.until("came", |s| s.count == 1);
    r.h.act(Do::Dismiss(s.offers[0].offer.id.clone()));
    r.until("closed", |s| s.count == 0);
    r.stop();
    app.locked.store(true, SeqCst);
    let r = run(Game::Poe1, app.clone());
    for league in ["Standard", "Mirage", "Standard", "Mirage"] { r.all.played(Played::new(Game::Poe1, league)) }
    std::thread::sleep(Duration::from_millis(200));
    app.locked.store(false, SeqCst);
    let s = r.until("read", |s| s.older.len() + s.offers.len() > 0);
    assert_eq!((s.count, &s.note), (0, &None), "{s:?}");
    r.stop();
}

#[test]
fn what_you_did_in_one_game_holds_after_going_to_the_other() {
    for (g, other) in [(Game::Poe1, Game::Poe2), (Game::Poe2, Game::Poe1)] {
        let is = |g: Game| move |s: &Shown| two(g) == (s.game == woke_core::Game::Poe2) as usize;
        let mut r = run(g, Arc::default());
        r.h.act(Do::Window { shown: true, on_offers: true });
        r.write(&wants(g, "Kaltenhalt"));
        let s = r.until("came", |s| s.count == 1);
        r.h.act(Do::Reply(s.offers[0].offer.id.clone(), Reply::Sold));
        r.until("sold", |s| s.count == 0);
        // The line never went out, and says so once you're in the other game.
        r.switch(other);
        r.until("there", is(other));
        r.all.sent(1, Err(Unsent::Away));
        // The window is still open: one that comes in is seen, and removing it can be undone.
        r.write(&wants(other, "Other"));
        let s = r.until("came there", |s| s.count == 1);
        r.h.act(Do::Dismiss(s.offers[0].offer.id.clone()));
        let s = r.until("a note", |s| s.note.is_some());
        let n = s.note.as_ref().unwrap().n;
        r.h.act(Do::Window { shown: false, on_offers: true });
        r.switch(g);
        let s = r.until("back", |s| is(g)(s) && s.count == 1);
        assert!(s.offers[0].unsent.is_some() && s.note.is_none(), "{s:?}");
        // Closed there is closed here.
        r.h.act(Do::Undo(n));
        r.write(&wants(g, "Later"));
        let s = r.until("later", |s| s.count == 2);
        for l in &s.lines { r.h.act(Do::LineClosed(l.key.clone(), l.text.clone())) }
        r.until("not looked at", |s| s.unseen);
        r.switch(other);
        let s = r.until("there again", is(other));
        assert!(s.note.is_none() && s.count == 0, "{s:?}");
        r.stop();
    }
}

#[test]
fn a_fault_right_after_closing_an_offer_doesnt_open_it_again() {
    for g in [Game::Poe1, Game::Poe2] {
        let mut r = run(g, Arc::default());
        r.write(&wants(g, "Closed"));
        let s = r.until("came", |s| s.count == 1);
        r.app.slow.store(true, SeqCst);
        r.h.act(Do::Dismiss(s.offers[0].offer.id.clone()));
        r.until("closed", |s| s.count == 0);
        r.app.breaks.store(true, SeqCst);
        r.write(&wants(g, "Breaks"));
        // That line is lost with the fault; the next comes through.
        let end = Instant::now() + Duration::from_secs(5);
        while r.app.faults.load(SeqCst) == 0 { assert!(Instant::now() < end, "no fault"); std::thread::sleep(Duration::from_millis(1)) }
        assert!(r.app.offers.lock().unwrap()[two(g)].is_empty(), "the disk has it already: the test shows nothing");
        r.write(&wants(g, "Next"));
        let s = r.until("made anew", |s| s.offers.iter().any(|o| o.offer.who == "Next"));
        assert!(!s.offers.iter().any(|o| o.offer.who == "Closed" && o.offer.is_open()), "{s:?}");
        assert!(s.offers.iter().map(|o| &o.offer).chain(&s.older).any(|o| o.who == "Closed"), "{s:?}");
        r.app.faults.store(0, SeqCst);
        assert!(whos(&r.stop().offers.lock().unwrap()[two(g)]).contains(&"Closed"));
    }
}

/// What the player sees in the dock's shelf, top first.
#[test]
fn the_shelf_has_the_newest_on_top_and_shows_a_new_price() {
    use woke_dock::play::Core;
    for g in [Game::Poe1, Game::Poe2] {
        let mut r = run(g, Arc::default());
        let mut dock = Core::new(std::rc::Rc::new(std::cell::RefCell::new(settings(g, true))), now() as f64, 0.);
        let h = r.h.clone();
        let icon = dock.add(Box::new(move |_| Some(Box::new(woke_trades::ui::TradesIcon::new(h.clone())))));
        dock.state(true, false, false);
        let texts = |dock: &Core| dock.lines().0.into_iter().map(|(_, m)| m.text).collect::<Vec<_>>();
        let see = |dock: &mut Core| { std::thread::sleep(Duration::from_millis(3)); dock.tick(now() as f64); dock.changed(icon); dock.see(); texts(dock) };
        r.write(&wants(g, "Live"));
        r.until("it came", |s| s.count == 1);
        assert_eq!(see(&mut dock).len(), 1);
        // The game's other log, with one from before.
        let at = now() - 5 * 60_000;
        r.app.logs.lock().unwrap()[1 - two(g)].push((line(at, &wants(g, "Older")), Some(at)));
        r.all.log_opened(Opened { path: ["two", "one"][two(g)].into(), poe2: g == Game::Poe2, id: 9, at: 10 });
        r.until("both", |s| s.count == 2);
        let up = see(&mut dock);
        assert!(up.len() == 2 && up[0].starts_with("Live: ") && up[1].starts_with("Older: "), "{up:?}");
        // Its x, then another price.
        let older = r.until("its line", |s| s.lines.len() == 2).lines.iter().find(|l| l.text.starts_with("Older: ")).unwrap().key.clone();
        dock.close_line("trade", &older);
        see(&mut dock);
        r.until("closed", |s| s.lines.len() == 1);
        assert_eq!(see(&mut dock).len(), 1);
        // Into the log that is read now.
        let again = line(now(), &wants(g, "Older").replace(if g == Game::Poe2 { "60 exalted" } else { "300 chaos" }, "7 divine"));
        r.all.log_lines(["two", "one"][two(g)], &[again], written, 20);
        r.until("back", |s| s.lines.len() == 2);
        let up = see(&mut dock);
        assert!(up.len() == 2 && up[0].starts_with("Older: ") && up[0].contains('7'), "{up:?}");
        // Their lines over, a skip says who's next, each time, also after you closed that line.
        for l in &r.until("both lines", |s| s.lines.len() == 2).lines { dock.close_line("trade", &l.key) }
        see(&mut dock);
        r.until("over", |s| s.lines.is_empty());
        let mut next = vec![];
        for _ in 0..3 {
            assert!(r.all.key("woke-trade:3:skip"));
            r.until("who's next", |s| s.lines.len() == 1);
            next.push(see(&mut dock).join(" and "));
            for l in &r.h.state().unwrap().lines { dock.close_line("trade", &l.key) }
            see(&mut dock);
            r.until("closed", |s| s.lines.is_empty());
        }
        assert!(next[0].starts_with("Next: ") && next[1].starts_with("Next: ") && next[0] != next[1] && next[2] == next[0], "{next:?}");
        r.stop();
    }
}

/// Closed and asked again, over and over, in the shelf itself; and the time of lines you gave more just as it ran out.
#[test]
fn the_shelf_follows_the_price_and_your_reply() {
    use woke_dock::play::Core;
    for g in [Game::Poe1, Game::Poe2] {
        let mut r = run(g, Arc::default());
        let mut dock = Core::new(std::rc::Rc::new(std::cell::RefCell::new(settings(g, true))), now() as f64, 0.);
        let h = r.h.clone();
        let icon = dock.add(Box::new(move |_| Some(Box::new(woke_trades::ui::TradesIcon::new(h.clone())))));
        dock.state(true, false, false);
        let texts = |dock: &Core| dock.lines().0.into_iter().map(|(_, m)| m.text).collect::<Vec<_>>();
        let paid = if g == Game::Poe2 { "60 exalted" } else { "300 chaos" };
        for (n, price) in [paid, "7 divine", paid, "7 divine"].into_iter().enumerate() {
            r.write(&wants(g, "One").replace(paid, price));
            let s = r.until("its line", |s| s.lines.len() == 1);
            assert_eq!(r.app.sounds.load(SeqCst), n as u32 + 1);
            dock.tick(now() as f64); dock.changed(icon); dock.see();
            assert_eq!(texts(&dock), [s.lines[0].text.clone()]);
            assert_eq!(s.lines[0].text.contains('7'), price != paid, "{:?}", s.lines);
            if n == 3 { break }
            dock.close_line("trade", &s.lines[0].key);
            dock.see();
            r.until("closed", |s| s.lines.is_empty());
            dock.changed(icon); dock.see();
            assert!(texts(&dock).is_empty());
        }
        // The dock's time for it is over; the desk, which hears your reply first, gives it more.
        let s = r.h.state().unwrap();
        let woke_trades::desk::Stays::Until(end) = s.lines[0].stays else { panic!("{:?}", s.lines) };
        dock.tick(end as f64 + 0.5); dock.see();
        assert!(texts(&dock).is_empty());
        std::thread::sleep(Duration::from_millis(5));
        r.h.act(Do::Reply(s.offers[0].offer.id.clone(), Reply::Step(Step::Invite)));
        r.until("more time", |s| s.lines.first().is_some_and(|l| !matches!(l.stays, woke_trades::desk::Stays::Until(t) if t <= end)));
        std::thread::sleep(Duration::from_millis(50));
        assert_eq!(r.h.state().unwrap().lines.len(), 1, "the dock didn't close it");
        dock.changed(icon); dock.see();
        assert_eq!(texts(&dock).len(), 1);
        r.stop();
    }
}

#[test]
fn a_line_you_never_saw_isnt_closed_and_a_new_price_brings_the_icon_back() {
    use woke_dock::play::{Core, row};
    for g in [Game::Poe1, Game::Poe2] {
        let mut r = run(g, Arc::default());
        let set = std::rc::Rc::new(std::cell::RefCell::new(settings(g, true)));
        // Up for a minute: it wakes from the first.
        let mut dock = Core::new(set.clone(), now() as f64 - 60_000., 0.);
        let h = r.h.clone();
        let icon = dock.add(Box::new(move |_| Some(Box::new(woke_trades::ui::TradesIcon::new(h.clone())))));
        dock.state(true, false, false);
        let see = |dock: &mut Core| { dock.tick(now() as f64); dock.changed(icon); dock.see(); dock.lines().0.into_iter().filter(|(id, _)| *id == "trade").map(|(_, m)| m.text).collect::<Vec<_>>() };
        r.write(&wants(g, "One"));
        let one = r.until("one", |s| s.lines.len() == 1).lines[0].key.clone();
        assert_eq!(see(&mut dock).len(), 1);
        // No pop-ups: the second's line never comes up, and the first ends meanwhile.
        row::set_peeks(&mut set.borrow_mut(), "trade", false);
        r.write(&wants(g, "Two"));
        r.until("two", |s| s.lines.len() == 2);
        assert_eq!(see(&mut dock).len(), 1);
        r.h.act(Do::Dismiss(one));
        r.until("one is done", |s| s.count == 1);
        see(&mut dock);
        std::thread::sleep(Duration::from_millis(50));
        assert_eq!(r.h.state().unwrap().lines.len(), 1, "nobody closed it");
        row::set_peeks(&mut set.borrow_mut(), "trade", true);
        r.write(&wants(g, "Three"));
        r.until("three", |s| s.lines.len() == 2);
        assert_eq!(see(&mut dock).len(), 2);
        // Their lines closed and the icon put away: another price wakes it, the same one doesn't.
        for l in &r.h.state().unwrap().lines { dock.close_line("trade", &l.key) }
        see(&mut dock);
        r.until("closed", |s| s.lines.is_empty());
        see(&mut dock);
        dock.dismiss("trade", row::For::HalfHour);
        assert!(see(&mut dock).is_empty() && dock.look("trade").is_none());
        std::thread::sleep(Duration::from_millis(5));
        r.write(&wants(g, "Two"));
        r.until("again", |s| s.offers.iter().any(|o| o.offer.repeats == 1));
        assert!(see(&mut dock).is_empty() && dock.look("trade").is_none());
        r.write(&wants(g, "Two").replace(if g == Game::Poe2 { "60 exalted" } else { "300 chaos" }, "7 divine"));
        r.until("another price", |s| s.lines.len() == 1);
        let up = see(&mut dock);
        assert!(up.len() == 1 && up[0].starts_with("Two: ") && up[0].contains('7') && dock.look("trade").is_some(), "{up:?}");
        // Put away with that line still up: a new price brings the icon back, and the line says it.
        dock.dismiss("trade", row::For::HalfHour);
        assert!(see(&mut dock).is_empty());
        r.write(&wants(g, "Two").replace(if g == Game::Poe2 { "60 exalted" } else { "300 chaos" }, "9 divine"));
        r.until("a third price", |s| s.lines.iter().any(|l| l.text.contains('9')));
        let up = see(&mut dock);
        assert!(up.len() == 1 && up[0].contains('9'), "{up:?}");
        r.stop();
    }
}
