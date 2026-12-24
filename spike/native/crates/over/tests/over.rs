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
struct Desk { cx: HeadlessAppContext, over: Entity<Over>, said: Rc<RefCell<Vec<OverEvent>>>, drawn: Rc<Cell<usize>>, asked: Arc<Mutex<Vec<String>>>, prices: Arc<AtomicUsize>, settings: Rc<RefCell<Settings>> }
impl Desk {
    fn new(once: Result<Value, String>) -> Desk { Desk::of(Game::Poe1, once) }
    fn of(game: Game, once: Result<Value, String>) -> Desk {
        let mut cx = HeadlessAppContext::new(Arc::new(NoopTextSystem::new()));
        let (asked, prices) = (Arc::new(Mutex::new(vec![])), Arc::new(AtomicUsize::new(0)));
        let (a, p) = (asked.clone(), prices.clone());
        let mut value = Book::of(game).default.clone();
        value["widgets"].as_array_mut().unwrap().push(json!({ "wmId": 9, "wmType": "woke-runeshape-scan", "weights": {}, "carried": [], "glyphs": [], "showPrices": true, "showRumours": true }));
        let settings = Rc::new(RefCell::new(Settings::new(game, value)));
        let from = Sources {
            ask: Arc::new(move |op, _| {
                if op == "market-latest" {
                    let n = p.fetch_add(1, Ordering::Relaxed);
                    return Some(Ok(json!([{ "ts": 5, "divine": 200, "items": [{ "type": "Essence", "name": "Screaming Essence of Misery", "chaos": 3 + n }] }]).to_string()));
                }
                a.lock().unwrap().push(op.into());
                if op.starts_with("runeshape") { return Some(Ok(answers(op).to_string())) }
                Some(once.clone().map(|v| v.to_string()))
            }),
            settings: settings.clone(),
            book: Rc::new(|| None), unit: Rc::new(Default::default), icon: Rc::new(|_| None), marks: Arc::default(), file: Arc::new(|_| None),
        };
        let over = cx.new(|cx| Over::new(from, cx));
        let (said, drawn) = (Rc::new(RefCell::new(vec![])), Rc::new(Cell::new(0)));
        cx.update(|cx| {
            let said = said.clone();
            cx.subscribe(&over, move |_, e: &OverEvent, _| said.borrow_mut().push(e.clone())).detach();
            let drawn = drawn.clone();
            cx.observe(&over, move |_, _| drawn.set(drawn.get() + 1)).detach();
        });
        Desk { cx, over, said, drawn, asked, prices, settings }
    }
    fn hear(&mut self, data: Value) { let o = self.over.clone(); self.cx.update_entity(&o, |o, cx| o.heard(&json!({ "topic": "essence-scan", "data": data }), cx)); self.cx.run_until_parked() }
    fn expedition(&mut self, data: Value) -> bool { let o = self.over.clone(); let pass = self.cx.update_entity(&o, |o, cx| o.heard(&json!({ "topic": "runeshape-scan", "data": data }), cx)); self.cx.run_until_parked(); pass }
    fn carried(&mut self) -> Value { self.settings.borrow().widget("woke-runeshape-scan")["carried"].clone() }
    fn key(&mut self, target: &str) -> bool { let o = self.over.clone(); let ours = self.cx.update_entity(&o, |o, cx| o.key(target, cx)); self.cx.run_until_parked(); ours }
    fn front(&mut self, front: bool) { let o = self.over.clone(); self.cx.update_entity(&o, |o, cx| o.front(front, cx)); self.cx.run_until_parked() }
    fn later(&mut self, secs: u64) { self.cx.advance_clock(Duration::from_secs(secs)); self.cx.run_until_parked() }
    fn said(&self) -> Vec<OverEvent> { self.said.take() }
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

#[test]
fn the_scan_key_stays_the_pages() {
    let mut d = Desk::new(Err("Game window not found.".into()));
    assert!(!d.key("woke-essence-scan:7"));
    assert!(d.asked.lock().unwrap().is_empty());
    assert!(d.key("woke-essence-once:7"));
    assert_eq!(d.said(), [OverEvent::Failed("Game window not found.".into())]);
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
