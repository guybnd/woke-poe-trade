//! What `Over` tells the app, and that it does nothing while nothing changes.
use gpui::{AppContext as _, Entity, HeadlessAppContext, NoopTextSystem};
use serde_json::{Value, json};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use woke_over::{Over, OverEvent, Sources};
use woke_settings::{Book, Game, Settings};

/// Answers of the reader, by op; what was asked is in `asked`.
fn answers(op: &str) -> Value {
    match op { "runeshape-scan-status" => json!({ "running": false }), "runeshape-scan-cursor" => json!({ "x": 0.11, "y": 0.11 }), "runeshape-scan-tooltip" => json!({ "lines": ["Moon Rune"] }), _ => Value::Null }
}
struct Desk { cx: HeadlessAppContext, over: Entity<Over>, said: Rc<RefCell<Vec<OverEvent>>>, drawn: Rc<Cell<usize>>, asked: Arc<Mutex<Vec<String>>>, prices: Arc<AtomicUsize>, settings: Rc<RefCell<Settings>>, marks: Arc<woke_screen::marks::Marks>, /** Items whose tooltip was opened. */ tips: Rc<RefCell<Vec<String>>> }
impl Desk {
    fn new(once: Result<Value, String>) -> Desk { Desk::of(Game::Poe1, once) }
    fn of(game: Game, once: Result<Value, String>) -> Desk {
        let mut cx = HeadlessAppContext::new(Arc::new(NoopTextSystem::new()));
        let (asked, prices) = (Arc::new(Mutex::new(vec![])), Arc::new(AtomicUsize::new(0)));
        let (a, p) = (asked.clone(), prices.clone());
        let marks: Arc<woke_screen::marks::Marks> = Arc::default();
        let mut value = Book::of(game).default.clone();
        value["widgets"].as_array_mut().unwrap().push(json!({ "wmId": 9, "wmType": "woke-runeshape-scan", "weights": {}, "carried": [], "glyphs": [], "showPrices": true, "showRumours": true }));
        let settings = Rc::new(RefCell::new(Settings::new(game, value)));
        let tips = Rc::new(RefCell::new(vec![]));
        let t = tips.clone();
        let from = Sources {
            ask: Arc::new(move |op, _| {
                if op == "market-latest" {
                    let n = p.fetch_add(1, Ordering::Relaxed);
                    return Some(Ok(json!([{ "ts": 5, "divine": 200, "items": [{ "type": "Essence", "name": "Screaming Essence of Misery", "chaos": 3 + n }] }]).to_string()));
                }
                a.lock().unwrap().push(op.into());
                if op.starts_with("runeshape") { return Some(once.clone().map(|_| answers(op).to_string())) }
                Some(once.clone().map(|v| v.to_string()))
            }),
            settings: settings.clone(),
            book: Rc::new(|| None), unit: Rc::new(Default::default), tip: Rc::new(move |n| { let (t, n) = (t.clone(), n.to_owned()); Some(Rc::new(move |_: &mut gpui::Window, cx: &mut gpui::App| { t.borrow_mut().push(n.clone()); cx.new(|_| gpui::Empty).into() }) as woke_over::ItemTip) }), icon: Rc::new(|_| None), marks: marks.clone(), file: Arc::new(|_| None),
        };
        let over = cx.new(|cx| Over::new(from, cx));
        let (said, drawn) = (Rc::new(RefCell::new(vec![])), Rc::new(Cell::new(0)));
        cx.update(|cx| {
            let said = said.clone();
            cx.subscribe(&over, move |_, e: &OverEvent, _| said.borrow_mut().push(e.clone())).detach();
            let drawn = drawn.clone();
            cx.observe(&over, move |_, _| drawn.set(drawn.get() + 1)).detach();
        });
        Desk { cx, over, said, drawn, asked, prices, settings, marks, tips }
    }
    fn hear(&mut self, data: Value) { let o = self.over.clone(); self.cx.update_entity(&o, |o, cx| o.heard(&json!({ "topic": "essence-scan", "data": data }), cx)); self.cx.run_until_parked() }
    fn expedition(&mut self, data: Value) -> bool { let o = self.over.clone(); let pass = self.cx.update_entity(&o, |o, cx| o.heard(&json!({ "topic": "runeshape-scan", "data": data }), cx)); self.cx.run_until_parked(); pass }
    fn carried(&mut self) -> Value { self.settings.borrow().widget("woke-runeshape-scan")["carried"].clone() }
    fn key(&mut self, target: &str) -> bool { let o = self.over.clone(); let ours = self.cx.update_entity(&o, |o, cx| o.key(target, cx)); self.cx.run_until_parked(); ours }
    fn front(&mut self, front: bool) { let o = self.over.clone(); self.cx.update_entity(&o, |o, cx| o.front(front, cx)); self.cx.run_until_parked() }
    fn later(&mut self, secs: u64) { self.cx.advance_clock(Duration::from_secs(secs)); self.cx.run_until_parked() }
    /// Without what is for a feature: that is `told_on`.
    fn said(&self) -> Vec<OverEvent> { self.said.take().into_iter().filter(|e| !matches!(e, OverEvent::Tell { .. })).collect() }
    fn told_on(&self) -> Vec<Value> { self.said.take().into_iter().filter_map(|e| match e { OverEvent::Tell { topic, data } => Some(json!([topic, data])), _ => None }).collect() }
}
fn reading() -> Value { json!({ "type": "reading", "reading": { "lines": ["Screaming Essence of Misery"], "at": { "x": 0.5, "y": 0.5 } } }) }
fn running(on: bool) -> Value { json!({ "type": "state", "running": on }) }

#[test]
fn a_card_shows_while_it_is_read() {
    let mut d = Desk::new(Ok(json!({ "labels": [] })));
    d.hear(running(true));
    assert_eq!(d.said(), []);
    d.hear(reading());
    assert_eq!(d.said(), [OverEvent::Shows(true)]);
    // Behind another window, and back.
    d.front(false);
    assert_eq!(d.said(), [OverEvent::Shows(false)]);
    d.front(true);
    assert_eq!(d.said(), [OverEvent::Shows(true)]);
    // Up for five minutes with nothing new: not one repaint, no look at the prices.
    let (drawn, prices) = (d.drawn.get(), d.prices.load(Ordering::Relaxed));
    d.later(300);
    assert_eq!((d.drawn.get(), d.prices.load(Ordering::Relaxed)), (drawn, prices));
    d.hear(json!({ "type": "clear" }));
    assert_eq!(d.said(), [OverEvent::Shows(false)]);
    d.hear(reading());
    d.hear(running(false));
    assert_eq!(d.said(), [OverEvent::Shows(true), OverEvent::Shows(false)]);
    // One that was being read at the stop isn't drawn.
    d.hear(reading());
    assert_eq!(d.said(), []);
}

#[test]
fn read_once_pins_for_ten_seconds() {
    let mut d = Desk::new(Ok(json!({ "labels": [{ "lines": ["Screaming Essence of Misery"], "at": { "x": 0.5, "y": 0.5 } }, { "lines": ["tak"], "at": { "x": 0.1, "y": 0.1 } }] })));
    assert!(d.key("woke-essence-once:7"));
    assert_eq!(d.said(), [OverEvent::Shows(true)]);
    d.later(6);
    // Again: ten seconds from now.
    d.key("woke-essence-once:7");
    d.later(9);
    assert_eq!(d.said(), []);
    d.later(2);
    assert_eq!(d.said(), [OverEvent::Shows(false)]);
    assert_eq!(*d.asked.lock().unwrap(), ["essence-scan-once", "essence-scan-once"]);
}

/// The feature that lists what was found hears how it goes.
#[test]
fn read_once_is_told_on() {
    let labels = json!([{ "lines": ["Screaming Essence of Misery"], "at": { "x": 0.5, "y": 0.5 } }]);
    let mut d = Desk::new(Ok(json!({ "labels": labels })));
    d.key("woke-essence-once:7");
    assert_eq!(d.told_on(), [json!(["essence-scan", { "type": "once", "reading": true }]), json!(["essence-scan", { "type": "once", "labels": labels }])]);
    let mut d = Desk::new(Err("Game window not found.".into()));
    d.key("woke-essence-once:7");
    assert_eq!(d.told_on()[1], json!(["essence-scan", { "type": "once", "failed": "Game window not found." }]));
}
/// A look for the rune under the mouse is no read of the panel: its window isn't told.
#[test]
fn a_rune_not_found_is_only_a_note() {
    let mut d = Desk::of(Game::Poe2, Err("Game window not found.".into()));
    assert!(d.key("woke-runeshape-carry:9"));
    let said = d.said.borrow().clone();
    assert_eq!(said, [OverEvent::Failed("Game window not found.".into())]);
    d.said.take();
    d.key("woke-runeshape-read:9");
    assert_eq!(d.told_on(), [json!(["runeshape-scan", { "type": "once", "failed": "Game window not found." }])]);
}
#[test]
fn the_scan_area_box_goes_with_the_overlay() {
    let mut d = Desk::of(Game::Poe2, Ok(Value::Null));
    assert!(d.key("woke-runeshape-area:9"));
    let up = |d: &mut Desk| { let o = d.over.clone(); d.cx.update_entity(&o, |o, _| o.area().is_some()) };
    assert_eq!((d.said(), up(&mut d)), (vec![OverEvent::Area], true));
    let open = |d: &mut Desk, on: bool| { let o = d.over.clone(); d.cx.update_entity(&o, |o, cx| o.open(on, cx)); d.cx.run_until_parked() };
    // It came with the overlay shut: that opens now.
    open(&mut d, false);
    assert!(up(&mut d));
    open(&mut d, true);
    open(&mut d, false);
    assert_eq!((d.said(), up(&mut d)), (vec![OverEvent::Area], false));
}

#[test]
fn the_scan_key_stays_the_pages() {
    let mut d = Desk::new(Err("Game window not found.".into()));
    assert!(!d.key("woke-essence-scan:7"));
    assert!(d.asked.lock().unwrap().is_empty());
    assert!(d.key("woke-essence-once:7"));
    assert_eq!(d.said(), [OverEvent::Failed("Game window not found.".into())]);
}

fn told(d: &mut Desk, what: Value) { let o = d.over.clone(); d.cx.update_entity(&o, |o, cx| o.told(&what, cx)); d.cx.run_until_parked() }
fn hit(sample: bool) -> Value { json!({ "kind": "deck-hit", "hit": { "name": "The Doctor", "art": null, "chaos": 900, "deck": 2, "result": 894.5, "chaosText": "5 div", "resultText": "+5 div", "sample": sample } }) }

#[test]
fn read_once_in_the_pages_window_pins_too() {
    let mut d = Desk::new(Ok(Value::Null));
    told(&mut d, json!({ "kind": "essence-labels", "labels": [{ "lines": ["Screaming Essence of Misery"], "at": { "x": 0.5, "y": 0.5 } }] }));
    assert_eq!(d.said(), [OverEvent::Shows(true)]);
    d.later(11);
    assert_eq!(d.said(), [OverEvent::Shows(false)]);
}
#[test]
fn a_big_hit_shows_for_six_seconds() {
    let mut d = Desk::new(Ok(Value::Null));
    told(&mut d, hit(false));
    assert_eq!(d.said(), [OverEvent::Shows(true)]);
    d.later(4);
    // The next one starts its own six.
    told(&mut d, hit(false));
    d.later(5);
    assert_eq!(d.said(), []);
    d.later(2);
    assert_eq!(d.said(), [OverEvent::Shows(false)]);
}
/// A popup never dragged has no place saved: it goes to its own.
#[test]
fn a_big_hit_is_drawn_where_none_was_dragged() {
    let mut d = Desk::new(Ok(Value::Null));
    let over = d.over.clone();
    let win = d.cx.open_window(gpui::size(gpui::px(1000.), gpui::px(500.)), |_, _| over).unwrap();
    told(&mut d, hit(true));
    for _ in 0..4 {
        d.cx.update_window(win.into(), |_, w, cx| { w.refresh(); w.draw(cx).clear(cx) }).unwrap();
        d.cx.run_until_parked();
    }
    // In the middle of a window twice as fine, about a quarter down (its glow included).
    let places = d.marks.places();
    assert_eq!((places.len(), places[0].x + places[0].w / 2), (1, 1000));
    assert!((places[0].y..places[0].y + places[0].h).contains(&240), "{places:?}");
}
/// What is drawn beside the marks (the carried runes) is told to the reader too, and goes with them for a grab.
#[test]
fn what_stands_beside_the_marks_goes_with_them() {
    let mut d = Desk::new(Ok(Value::Null));
    let over = d.over.clone();
    let win = d.cx.open_window(gpui::size(gpui::px(1000.), gpui::px(500.)), |_, _| over).unwrap();
    let draw = |d: &mut Desk| for _ in 0..4 { d.cx.update_window(win.into(), |_, w, cx| { w.refresh(); w.draw(cx).clear(cx); w.simulate_next_frame(cx) }).unwrap(); d.cx.run_until_parked(); };
    let bar = woke_screen::Rect { x: 900, y: 800, w: 200, h: 60 };
    let beside = |d: &mut Desk, all: Vec<woke_screen::Rect>| { let o = d.over.clone(); d.cx.update_entity(&o, |o, cx| o.beside(all, cx)); d.cx.run_until_parked() };
    beside(&mut d, vec![bar]);
    draw(&mut d);
    assert_eq!((d.marks.places(), d.said()), (vec![bar], vec![]));
    // The reader has them off the screen, and lets them back.
    let marks = d.marks.clone();
    let (gone, done) = (std::sync::mpsc::channel(), std::sync::mpsc::channel());
    // It waits only a moment for them: on a busy machine, again.
    let reader = std::thread::spawn(move || { let h = (0..20).find_map(|_| marks.hide()); gone.0.send(h.is_some()).unwrap(); done.1.recv().unwrap(); });
    let end = std::time::Instant::now();
    let left = loop { draw(&mut d); if let Ok(g) = gone.1.try_recv() { break g } assert!(std::time::Instant::now() < end + Duration::from_secs(10)) };
    let o = d.over.clone();
    assert!(left && d.cx.read_entity(&o, |o, _| o.away()));
    done.0.send(()).unwrap();
    reader.join().unwrap();
    d.later(1);
    draw(&mut d);
    assert!(!d.cx.read_entity(&o, |o, _| o.away()));
    assert_eq!(d.marks.places(), [bar]);
    // Put away with the window, which isn't drawn once more.
    beside(&mut d, vec![]);
    d.later(1);
    assert_eq!(d.marks.places(), []);
}
#[test]
fn a_sample_stays_until_the_page_takes_it_away() {
    let mut d = Desk::new(Ok(Value::Null));
    told(&mut d, hit(true));
    let drawn = d.drawn.get();
    d.later(300);
    assert_eq!((d.said(), d.drawn.get()), (vec![OverEvent::Shows(true)], drawn));
    told(&mut d, json!({ "kind": "deck-hit", "hit": null }));
    assert_eq!(d.said(), [OverEvent::Shows(false)]);
}

fn tree(of: &str) -> Value {
    json!({ "kind": "tree-marks", "of": of, "marks": {
        "view": { "zoom": 0.3, "ox": 900, "oy": 500, "width": 1920, "height": 1080 },
        "strokes": [{ "colour": "rgba(70, 215, 255, 0.9)", "lines": [[0, 0, 100, 100], [0, 0, 50, 0, 1.5]] }, { "colour": "#f0a040", "rings": [[0, 0, 40]], "bold": true }],
        "note": { "top": 0.2, "line": [{ "text": "2 to take" }], "under": [], "underBold": false } } })
}
fn scan(d: &mut Desk, topic: &str, data: Value) { let o = d.over.clone(); d.cx.update_entity(&o, |o, cx| o.heard(&json!({ "topic": topic, "data": data }), cx)); d.cx.run_until_parked() }

#[test]
fn a_tree_follows_the_drag_and_goes_before_the_game_redraws() {
    let mut d = Desk::new(Ok(Value::Null));
    told(&mut d, tree("build"));
    assert_eq!(d.said(), [OverEvent::Shows(true)]);
    let drawn = d.drawn.get();
    scan(&mut d, "tree-overlay", json!({ "kind": "move", "dx": 5, "dy": -3 }));
    assert_eq!(d.drawn.get(), drawn + 1);
    // The other tree's drag isn't this one's.
    scan(&mut d, "atlas-overlay", json!({ "kind": "move", "dx": 5, "dy": -3 }));
    d.later(300);
    assert_eq!((d.said(), d.drawn.get()), (vec![], drawn + 1));
    scan(&mut d, "tree-overlay", json!({ "kind": "hide" }));
    assert_eq!(d.said(), [OverEvent::Shows(false)]);
    // Read again, it's back; then the page is done with it.
    told(&mut d, tree("build"));
    told(&mut d, json!({ "kind": "tree-marks", "of": "build", "marks": null }));
    assert_eq!(d.said(), [OverEvent::Shows(true), OverEvent::Shows(false)]);
}

fn combos() -> Value {
    let key = |cell: usize, x: f64| json!({ "cellIndex": cell, "cellCount": 3, "rect": { "x": x, "y": 0.1, "width": 0.02, "height": 0.02 }, "hash": format!("{cell:016x}"), "hue": 1 });
    json!({ "type": "reading", "reading": { "data": { "kind": "combos", "rows": [{ "text": "10x Chaos Orb", "textRect": { "x": 0.2, "y": 0.1, "width": 0.1, "height": 0.02 }, "cellCount": 3, "keys": [key(0, 0.1), key(1, 0.13)] }] } } })
}

#[test]
fn expeditions_keys_and_clicks() {
    let mut d = Desk::of(Game::Poe2, Ok(Value::Null));
    assert!(!d.key("woke-runeshape-scan:9"), "watching stays the page's");
    assert!(d.key("woke-runeshape-read:9"));
    assert_eq!(*d.asked.lock().unwrap(), ["runeshape-scan-status", "runeshape-scan-start"]);
    assert!(d.expedition(json!({ "type": "state", "running": true, "once": true })));
    assert!(d.expedition(combos()));
    assert_eq!(d.said(), [OverEvent::Shows(true)]);
    // On the first rune's cell: on the list, and off it by a right-click there.
    assert!(d.key("woke-runeshape-carry:9"));
    assert_eq!((d.carried(), d.said()), (json!(["glyph:0000000000000000"]), vec![OverEvent::Settings]));
    assert!(!d.expedition(json!({ "type": "right-click", "at": { "x": 0.11, "y": 0.11 } })), "the page isn't to do it too");
    assert!(!d.expedition(json!({ "type": "right-click", "at": { "x": 0.5, "y": 0.5 } })));
    assert_eq!((d.carried(), d.said()), (json!([]), vec![OverEvent::Settings]));
    // Without the panel, the tooltip under the mouse names it.
    d.expedition(json!({ "type": "clear" }));
    d.key("woke-runeshape-carry:9");
    let say = |text: &str, undo| OverEvent::Say { text: text.into(), undo };
    assert_eq!((d.carried(), d.said()), (json!(["moon"]), vec![OverEvent::Shows(false), OverEvent::Settings, say("Moon Rune: taking to the next Remnant", false)]));
    // Cleared, and back.
    d.key("woke-runeshape-reset:9");
    assert_eq!((d.carried(), d.said()), (json!([]), vec![OverEvent::Settings, say("Taking to the next Remnant: list cleared", true)]));
    d.key("woke-runeshape-reset:9");
    assert_eq!(d.said(), []);
    let o = d.over.clone();
    d.cx.update_entity(&o, |o, cx| o.undo(cx));
    assert_eq!(d.carried(), json!(["moon"]));
}

/// Each mark's own tooltip with the overlay open; while you play the game has the mouse.
#[test]
fn a_mark_has_its_tooltip_over_the_open_overlay() {
    for open in [true, false] {
        let mut d = Desk::of(Game::Poe2, Ok(Value::Null));
        let over = d.over.clone();
        let win = d.cx.open_window(gpui::size(gpui::px(1000.), gpui::px(500.)), |_, _| over.clone()).unwrap();
        d.cx.update_entity(&over, |o, cx| o.open(open, cx));
        d.expedition(json!({ "type": "state", "running": true }));
        d.expedition(combos());
        let mut at = |x: f32, y: f32| {
            for step in 0..3 {
                let e = gpui::MouseMoveEvent { position: gpui::point(gpui::px(x + step as f32), gpui::px(y)), ..Default::default() };
                d.cx.update_window(win.into(), |_, w, cx| { w.refresh(); w.draw(cx).clear(cx); w.dispatch_event(gpui::PlatformInput::MouseMove(e), cx) }).unwrap();
                d.cx.run_until_parked();
                d.cx.advance_clock(Duration::from_secs(1));
                d.cx.run_until_parked();
            }
        };
        at(600., 400.);
        // The price, right of its row.
        at(318., 55.);
        // The stand-in is no item's card but words, which are asked for again each time they're drawn.
        let mut tips = d.tips.borrow().clone();
        tips.dedup();
        assert_eq!(tips, if open { vec!["Chaos Orb"] } else { vec![] });
    }
}
