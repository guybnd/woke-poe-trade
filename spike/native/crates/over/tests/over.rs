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

struct Desk { cx: HeadlessAppContext, over: Entity<Over>, said: Rc<RefCell<Vec<OverEvent>>>, drawn: Rc<Cell<usize>>, asked: Arc<Mutex<Vec<String>>>, prices: Arc<AtomicUsize> }
impl Desk {
    fn new(once: Result<Value, String>) -> Desk {
        let mut cx = HeadlessAppContext::new(Arc::new(NoopTextSystem::new()));
        let (asked, prices) = (Arc::new(Mutex::new(vec![])), Arc::new(AtomicUsize::new(0)));
        let (a, p) = (asked.clone(), prices.clone());
        let from = Sources {
            ask: Arc::new(move |op, _| {
                if op == "market-latest" {
                    let n = p.fetch_add(1, Ordering::Relaxed);
                    return Some(Ok(json!([{ "ts": 5, "divine": 200, "items": [{ "type": "Essence", "name": "Screaming Essence of Misery", "chaos": 3 + n }] }]).to_string()));
                }
                a.lock().unwrap().push(op.into());
                Some(once.clone().map(|v| v.to_string()))
            }),
            settings: Rc::new(RefCell::new(Settings::new(Game::Poe1, Book::of(Game::Poe1).default.clone()))),
            book: Rc::new(|| None), unit: Rc::new(Default::default), icon: Rc::new(|_| None), marks: Arc::default(),
        };
        let over = cx.new(|cx| Over::new(from, cx));
        let (said, drawn) = (Rc::new(RefCell::new(vec![])), Rc::new(Cell::new(0)));
        cx.update(|cx| {
            let said = said.clone();
            cx.subscribe(&over, move |_, e: &OverEvent, _| said.borrow_mut().push(e.clone())).detach();
            let drawn = drawn.clone();
            cx.observe(&over, move |_, _| drawn.set(drawn.get() + 1)).detach();
        });
        Desk { cx, over, said, drawn, asked, prices }
    }
    fn hear(&mut self, data: Value) { let o = self.over.clone(); self.cx.update_entity(&o, |o, cx| o.heard(&json!({ "topic": "essence-scan", "data": data }), cx)); self.cx.run_until_parked() }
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
