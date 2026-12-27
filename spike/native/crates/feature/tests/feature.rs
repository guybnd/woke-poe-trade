//! A made-up feature in a made-up app: what a feature can count on (src/lib.rs).
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::SeqCst};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use woke_feature::log::Opened;
use woke_feature::*;
use woke_net::prices::book::PriceBook;
use woke_settings::{Game, Settings};

#[derive(Default)]
struct Fake { settings: Mutex<Arc<Value>>, docs: Mutex<HashMap<String, Value>>, locked: AtomicBool, slow: AtomicBool, log: Mutex<Vec<String>>, file: Mutex<Vec<(String, Option<i64>)>>, chats: AtomicU32, up: AtomicBool, opened: Mutex<Vec<Option<i64>>> }
impl App for Fake {
    fn settings(&self) -> Arc<Value> { self.settings.lock().unwrap().clone() }
    fn change(&self, f: &mut dyn FnMut(&mut Value)) { let mut s = self.settings.lock().unwrap(); let mut v = (**s).clone(); f(&mut v); *s = Arc::new(v) }
    fn ask(&self, game: Option<Game>, op: &str, args: &Value) -> Asked {
        if self.locked.load(SeqCst) { return Err("held by another program".into()) }
        if self.slow.load(SeqCst) { std::thread::sleep(Duration::from_millis(80)) }
        let at = format!("{}/{}", args["collection"].as_str().unwrap_or(""), args["key"].as_str().unwrap_or(""));
        let mut docs = self.docs.lock().unwrap();
        Ok(match op {
            "doc-get-strict" => docs.get(&at).unwrap_or(&Value::Null).to_string(),
            "doc-put" => { docs.insert(at, args["value"].clone()); "true".into() }
            "whose" => format!("{:?}", game.unwrap()),
            _ => op.to_string(),
        })
    }
    /// Each line is ten long.
    fn read_back(&self, _: &str, since: Option<i64>, from: u64, to: u64) -> Vec<(String, Option<i64>)> {
        self.file.lock().unwrap()[from as usize / 10..to as usize / 10].iter().filter(|l| since.is_none_or(|s| l.1.is_some_and(|t| t >= s))).cloned().collect()
    }
    fn chat(&self, _: &str) -> u32 { self.chats.fetch_add(1, SeqCst) + 1 }
    fn search_stash(&self, _: &str) {}
    fn sound(&self, _: Sound) {}
    fn open(&self, _: &str, _: Value) { self.opened.lock().unwrap().push(None) }
    fn open_copy(&self, _: &str, id: i64, _: Value) { self.opened.lock().unwrap().push(Some(id)) }
    fn link(&self, _: &str) {}
    fn alert(&self, _: &str, _: &str) {}
    fn tell_page(&self, _: &str, _: Value) {}
    fn overlay_up(&self) -> bool { self.up.load(SeqCst) }
    fn log(&self, line: &str) { self.log.lock().unwrap().push(line.into()) }
}

#[derive(Default, Serialize, Deserialize, Clone, PartialEq, Debug)]
struct Kept1 { all: Vec<String> }
struct Trades { heard: Vec<String>, doc: Doc<Kept1> }
enum Do { Worth,  Add(&'static str), Fault, Later(&'static str), Chat, Tick, Turn(&'static str) }
impl Trades { fn new() -> Trades { Trades { heard: vec![], doc: Doc::new("trades", "a") } } }
impl Feature for Trades {
    const KINDS: &'static [&'static str] = &["woke-trade"];
    type State = (Vec<String>, Kept1);
    type Do = Do;
    fn state(&self) -> Self::State { (self.heard.clone(), self.doc.get().clone()) }
    fn start(&mut self, cx: &mut Cx<Self>) { self.heard.push(format!("start {}", self.doc.load(cx))) }
    fn act(&mut self, what: Do, cx: &mut Cx<Self>) {
        match what {
            Do::Add(t) => { self.doc.update(cx, move |d| d.all.push(t.into())); }
            Do::Fault => panic!("made up"),
            Do::Later(op) => cx.ask_later(Lane::Files, op, json!({}), |said, f, cx| { f.heard.push(said.unwrap_or_else(|e| e)); cx.changed() }),
            Do::Worth => self.heard.push(format!("{:?}", ["Chaos Orb", "Divine Orb"].map(|c| cx.prices().worth(c)))),
            Do::Chat => { let id = cx.chat("hi"); self.heard.push(format!("chat {id}")) }
            Do::Tick => cx.tick_in(Duration::from_millis(5)),
            Do::Turn(key) => { self.doc.turn_to("trades", key); self.doc.load(cx); }
        }
        cx.changed();
    }
    fn back_to(&self, _: &Cx<Self>) -> Option<i64> { Some(100) }
    fn log(&mut self, log: Log<'_>, cx: &mut Cx<Self>) {
        let words: Vec<&str> = log.lines().iter().map(|l| &*l.text).collect();
        self.heard.push(match log { Log::Back { anew, .. } => format!("back {anew} {}", words.join(",")), Log::Live(_) => format!("live {}", words.join(",")) });
        cx.changed();
        assert!(!words.contains(&"poison"));
    }
    fn played(&mut self, was: &Played, cx: &mut Cx<Self>) { self.heard.push(format!("{:?} to {:?} {}", was.game, cx.played().game, cx.played().league)); cx.changed() }
    fn prices(&mut self, cx: &mut Cx<Self>) { self.heard.push(format!("prices {}", cx.prices().league)); cx.changed() }
    fn key(&mut self, kind: &str, id: i64, what: &str, cx: &mut Cx<Self>) { self.heard.push(format!("{kind} {id} {what}{}", if cx.overlay_up() { " over the game" } else { "" })); cx.changed() }
    fn sent(&mut self, id: u32, how: Result<(), Unsent>, cx: &mut Cx<Self>) { self.heard.push(format!("sent {id} {how:?}")); cx.changed() }
    fn tick(&mut self, cx: &mut Cx<Self>) { self.heard.push("tick".into()); cx.changed() }
    fn docs(&mut self) -> Vec<&mut dyn Kept> { vec![&mut self.doc] }
}

/// Beside Trades, and never in the way of its keys, whichever was added first.
struct Listener(usize);
impl Feature for Listener {
    const KINDS: &'static [&'static str] = &["woke-trade"];
    const ONLY_LISTENS: bool = true;
    type State = usize;
    type Do = ();
    fn state(&self) -> usize { self.0 }
    fn act(&mut self, (): (), _: &mut Cx<Self>) {}
    fn key(&mut self, _: &str, _: i64, _: &str, _: &mut Cx<Self>) { panic!("a key for one that only listens") }
    fn told(&mut self, _: &str, _: &Value, cx: &mut Cx<Self>) { self.0 += 1; cx.changed() }
}
/// Whether the overlay was open is as it was at the press, however late the feature hears of it.
#[test]
fn a_key_and_one_that_only_listens() {
    let app = Arc::new(Fake::default());
    let all = Features::new(app.clone(), Played::new(Game::Poe1, "Mirage"));
    let l = all.add(|| Listener(0));
    let h = all.add(Trades::new);
    all.settings(&settings(true));
    h.act(Do::Later("x"));
    app.up.store(true, SeqCst);
    assert!(all.key("woke-trade:3:a"));
    app.up.store(false, SeqCst);
    assert!(all.key("woke-trade:3:b"));
    all.told("item-copied", &json!({}));
    until("both keys", || h.state().is_some_and(|s| ["woke-trade 3 a over the game", "woke-trade 3 b"].iter().all(|k| s.0.iter().any(|h| h == k))));
    until("the listener", || l.state().is_some_and(|s| *s == 1));
}

fn settings(on: bool) -> impl Fn(&str) -> bool { let mut s = Settings::new(Game::Poe1, json!({ "widgets": [{ "wmId": 3, "wmType": "woke-trade" }] })); let id = s.book().modules.iter().find(|m| m.widgets.iter().any(|w| w == "woke-trade")).unwrap().id.clone(); s.set_module(&id, on); move |k| s.widget_on(k) }
fn until(what: &str, mut f: impl FnMut() -> bool) { let end = Instant::now() + Duration::from_secs(60); while !f() { assert!(Instant::now() < end, "{what}"); std::thread::sleep(Duration::from_millis(1)) } }
fn app() -> (Arc<Fake>, Features, Handle<Trades>) {
    let app = Arc::new(Fake::default());
    let all = Features::new(app.clone(), Played::new(Game::Poe1, "Mirage"));
    let h = all.add(Trades::new);
    (app, all, h)
}
fn heard(h: &Handle<Trades>, want: &[&str]) {
    let end = Instant::now() + Duration::from_secs(60);
    loop {
        let now = h.state().map(|s| s.0.clone()).unwrap_or_default();
        if now == want { return }
        assert!(Instant::now() < end, "{now:?} is not {want:?}");
        std::thread::sleep(Duration::from_millis(1));
    }
}
fn log(path: &str, id: u64, at: u64) -> Opened { Opened { path: path.into(), poe2: false, id, at } }
fn lines(l: &[&str]) -> Vec<String> { l.iter().map(|l| l.to_string()).collect() }

#[test]
fn every_line_comes_once_and_the_old_ones_first() {
    let (app, all, h) = app();
    *app.file.lock().unwrap() = [("old", 50), ("a", 100), ("b", 200), ("c", 300), ("d", 400)].map(|(t, at)| (t.to_string(), Some(at))).to_vec();
    // The log was open before the tool was switched on.
    all.log_opened(log("one", 1, 30));
    all.settings(&settings(true));
    all.log_lines("one", &lines(&["c"]), |_| None, 40);
    heard(&h, &["start true", "back true a,b", "live c"]);
    // It wasn't followed for a while, and is again: only what is new, however old.
    all.log_opened(log("one", 1, 50));
    // Another log, then back at the first.
    all.log_opened(log("two", 2, 20));
    all.log_opened(log("one", 1, 50));
    // The game made a new one of the same name.
    all.log_opened(log("one", 9, 10));
    heard(&h, &["start true", "back true a,b", "live c", "back false d", "back true a", "back true ", "back true "]);
    assert!(all.stop(Duration::from_secs(60)));
}

#[test]
fn a_fault_costs_what_it_was_hearing() {
    let (app, all, h) = app();
    *app.file.lock().unwrap() = [("a", 100), ("b", 200), ("poison", 300), ("d", 400)].map(|(t, at)| (t.to_string(), Some(at))).to_vec();
    all.settings(&settings(true));
    all.log_opened(log("one", 1, 10));
    all.log_lines("one", &lines(&["b"]), |_| None, 20);
    h.act(Do::Add("kept"));
    all.log_lines("one", &lines(&["poison"]), |_| None, 30);
    all.log_lines("one", &lines(&["d"]), |_| None, 40);
    heard(&h, &["start true", "back true a,b", "live d"]);
    assert_eq!(h.state().unwrap().1.all, ["kept"]);
    // One in what is read back isn't read back again, and the feature lives.
    all.log_opened(log("two", 2, 40));
    heard(&h, &["start true", "back true "]);
    // The third in a minute: it stays off, and the app goes on.
    h.act(Do::Fault);
    until("off", || h.state().is_none());
    h.act(Do::Add("nobody hears it"));
    all.settings(&settings(true));
    all.settings(&settings(false));
    all.settings(&settings(true));
    heard(&h, &["start true", "back true "]);
    assert_eq!(app.log.lock().unwrap().iter().filter(|l| l.contains("a fault")).count(), 4);
}

#[test]
fn a_file_that_cant_be_read_is_never_written_over() {
    let (app, all, h) = app();
    app.docs.lock().unwrap().insert("trades/a".into(), json!({ "all": ["yesterday"] }));
    app.locked.store(true, SeqCst);
    all.settings(&settings(true));
    h.act(Do::Add("today"));
    until("shown at once", || h.state().is_some_and(|s| s.1.all == ["today"]));
    // The other league's meanwhile: the change stays with the file it was made for.
    h.act(Do::Turn("b"));
    app.locked.store(false, SeqCst);
    h.act(Do::Turn("a"));
    until("on top of the file's", || h.state().is_some_and(|s| s.1.all == ["yesterday", "today"]));
    assert!(all.stop(Duration::from_secs(60)));
    assert_eq!(*app.docs.lock().unwrap(), HashMap::from([("trades/a".to_string(), json!({ "all": ["yesterday", "today"] }))]));
}

#[test]
fn the_end_writes_what_couldnt_be_written() {
    let (app, all, h) = app();
    app.docs.lock().unwrap().insert("trades/a".into(), json!({ "all": ["yesterday"] }));
    all.settings(&settings(true));
    heard(&h, &["start true"]);
    app.locked.store(true, SeqCst);
    h.act(Do::Add("today"));
    until("tried", || h.state().is_some_and(|s| s.1.all.len() == 2));
    app.locked.store(false, SeqCst);
    assert!(all.stop(Duration::from_secs(60)));
    assert_eq!(app.docs.lock().unwrap()["trades/a"], json!({ "all": ["yesterday", "today"] }));
}

#[test]
fn a_file_of_another_shape_is_put_aside() {
    let (app, all, h) = app();
    app.docs.lock().unwrap().insert("trades/a".into(), json!([1, 2]));
    all.settings(&settings(true));
    heard(&h, &["start true"]);
    let docs = app.docs.lock().unwrap();
    assert!(docs.iter().any(|(k, v)| k.starts_with("trades/a.unread-") && *v == json!([1, 2])));
}

#[test]
fn off_and_on_again_reads_what_the_last_one_wrote() {
    let (app, all, h) = app();
    all.settings(&settings(true));
    heard(&h, &["start true"]);
    app.slow.store(true, SeqCst);
    h.act(Do::Add("last"));
    all.settings(&settings(false));
    all.settings(&settings(true));
    h.act(Do::Later("after"));
    heard(&h, &["start true", "after"]);
    assert_eq!(h.state().unwrap().1.all, ["last"]);
}

#[test]
fn it_hears_the_rest() {
    let (app, all, h) = app();
    all.settings(&settings(true));
    let mut watch = h.watch();
    h.act(Do::Later("files"));
    heard(&h, &["start true", "files"]);
    assert!(watch.try_recv().is_ok());
    all.played(Played::new(Game::Poe2, "Dawn"));
    assert!(all.key("woke-trade:3:step:1") && !all.key("woke-market:3:x") && !all.key("hide-all"));
    // The number says whose key it is, also when the name says otherwise.
    app.change(&mut |v| *v = json!({ "widgets": [{ "wmId": 9, "wmType": "woke-trade-searches" }] }));
    assert!(!all.key("woke-trade:9:abc:overlay"));
    h.act(Do::Chat);
    h.act(Do::Tick);
    heard(&h, &["start true", "files", "Poe1 to Poe2 Dawn", "woke-trade 3 step:1", "chat 1", "tick"]);
    all.sent(1, Err(Unsent::Away));
    heard(&h, &["start true", "files", "Poe1 to Poe2 Dawn", "woke-trade 3 step:1", "chat 1", "tick", "sent 1 Err(Away)"]);
    // Saves asked for before the end are done at the end.
    app.slow.store(true, SeqCst);
    for _ in 0..3 { h.act(Do::Later("x")) }
    assert!(all.stop(Duration::from_secs(60)));
    assert!(all.get::<Trades>().unwrap().state().is_none());
}

/// A save asked for in one game never lands in the other's files, however long it waited.
#[test]
fn a_file_is_the_game_s_it_was_asked_in() {
    let (app, all, h) = app();
    all.settings(&settings(true));
    app.slow.store(true, SeqCst);
    for _ in 0..3 { h.act(Do::Later("whose")) }
    until("asked", || h.state().is_some());
    all.played(Played::new(Game::Poe2, "Dawn"));
    h.act(Do::Later("whose"));
    until("all are saved", || h.state().is_some_and(|s| s.0.len() == 6));
    let mut said = h.state().unwrap().0.clone();
    said.retain(|s| s.len() == 4);
    assert_eq!(said, ["Poe1", "Poe1", "Poe1", "Poe2"]);
}

#[test]
fn the_other_games_log_waits_until_that_game_is_played() {
    let (app, all, h) = app();
    *app.file.lock().unwrap() = [("a", 100), ("b", 200)].map(|(t, at)| (t.to_string(), Some(at))).to_vec();
    all.settings(&settings(true));
    // Its reader is quicker than the word that the game changed, and a line comes too.
    all.log_opened(Opened { poe2: true, ..log("other", 1, 10) });
    all.log_lines("other", &lines(&["b"]), |_| None, 20);
    all.played(Played::new(Game::Poe2, "Dawn"));
    heard(&h, &["start true", "Poe1 to Poe2 Dawn", "back true a,b"]);
}

#[test]
fn prices_are_the_played_league_s() {
    let (_app, all, h) = app();
    let book = |poe2| Arc::new(PriceBook::read(r#"[{"type":"Currency","lines":[{"name":"Divine Orb","chaos":150}]}]"#.into(), "Mirage", poe2, 0.).unwrap());
    all.prices(book(false));
    all.prices(book(true));
    all.settings(&settings(true));
    h.act(Do::Worth);
    all.played(Played::new(Game::Poe1, "Standard"));
    h.act(Do::Worth);
    heard(&h, &["start true", "prices Mirage", "[Some(1.0), Some(150.0)]", "Poe1 to Poe1 Standard", "[Some(1.0), None]"]);
}

#[test]
fn a_fault_costs_no_unsaved_change() {
    let (app, all, h) = app();
    all.settings(&settings(true));
    heard(&h, &["start true"]);
    app.locked.store(true, SeqCst);
    h.act(Do::Add("today"));
    until("tried", || h.state().is_some_and(|s| s.1.all.len() == 1));
    app.locked.store(false, SeqCst);
    h.act(Do::Fault);
    until("anew", || app.log.lock().unwrap().iter().any(|l| l.contains("started again")));
    assert_eq!(app.docs.lock().unwrap()["trades/a"], json!({ "all": ["today"] }));
}

/// A list kept in the tool's entry.
#[derive(Default)]
struct List { shown: Vec<String>, keys: usize }
impl List { fn read(&mut self, cx: &mut Cx<Self>) { self.shown = serde_json::from_value(cx.tool("woke-trade")["list"].clone()).unwrap_or_default(); cx.changed() } }
impl Feature for List {
    const KINDS: &'static [&'static str] = &["woke-trade"];
    const OWN_COPY: bool = true;
    type State = (Vec<String>, usize);
    type Do = &'static str;
    fn state(&self) -> Self::State { (self.shown.clone(), self.keys) }
    fn start(&mut self, cx: &mut Cx<Self>) { self.read(cx) }
    fn settings(&mut self, cx: &mut Cx<Self>) { self.read(cx) }
    fn key(&mut self, _: &str, _: i64, _: &str, cx: &mut Cx<Self>) { self.keys += 1; cx.changed() }
    fn act(&mut self, what: &'static str, cx: &mut Cx<Self>) { cx.change_tool("woke-trade", |w| w["list"].as_array_mut().unwrap().push(what.into())); cx.open("woke-trade", Value::Null); self.read(cx) }
}
/// Settings from when a tool could be added twice: each window has its own list.
#[test]
fn a_tool_that_is_there_twice() {
    let app = Arc::new(Fake::default());
    let all = Features::new(app.clone(), Played::new(Game::Poe2, "Standard"));
    let (h, once) = (all.add(List::default), all.add(Trades::new));
    let put = |w: Value| { *app.settings.lock().unwrap() = Arc::new(json!({ "widgets": w })); all.settings(&settings(true)) };
    let entry = |id: i64, l: &[&str]| json!({ "wmId": id, "wmType": "woke-trade", "list": l });
    let shows = |of: &Handle<List>, want: &[&str]| until(&format!("{want:?}"), || of.state().is_some_and(|s| s.0 == want));
    put(json!([entry(3, &["a"]), { "wmId": 4, "wmType": "menu" }, entry(9, &["b"])]));
    let (one, two) = (h.of(3), h.of(9));
    shows(&one, &["a"]);
    shows(&two, &["b"]);
    let mut rings = two.watch();
    while rings.try_recv().is_ok() {}
    two.act("new");
    shows(&two, &["b", "new"]);
    until("its window is drawn anew", || rings.try_recv().is_ok());
    assert_eq!((app.settings()["widgets"][0]["list"].clone(), app.settings()["widgets"][2]["list"].clone()), (json!(["a"]), json!(["b", "new"])));
    assert_eq!(*app.opened.lock().unwrap(), [Some(9)]);
    // Its own key, by its number.
    assert!(all.key("woke-trade:9:x") && all.key("woke-trade:3:x") && all.key("woke-trade:9:x"));
    until("the keys", || (one.state().unwrap().1, two.state().unwrap().1) == (1, 2));
    // One that wants none has none.
    until("Trades", || once.state().is_some());
    assert!(once.of(9).state().is_some_and(|s| Arc::ptr_eq(&s, &once.state().unwrap())));

    // The first is removed: the other goes on in the same window, and what it's asked for reaches its list.
    put(json!([entry(9, &["b"])]));
    shows(&two, &["b"]);
    two.act("c");
    shows(&two, &["b", "c"]);
    shows(&h, &["b", "c"]);
    // Undo puts it back.
    put(json!([entry(3, &["a"]), entry(9, &["b"])]));
    shows(&one, &["a"]);
    shows(&two, &["b"]);
    assert!(all.stop(Duration::from_secs(60)));
}
