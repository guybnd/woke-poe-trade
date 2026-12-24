//! One kept file (woke-docs/<collection>/<key>.json) that a feature reads,
//! changes and writes back. After shared/doc-store.ts:
//! - One that can't be read now (a virus scanner has it) isn't an empty one.
//!   Nothing is written over it until it was read; what was changed before that
//!   shows at once and goes on top of what the file has.
//! - A read or write that failed is tried again a minute later, at the next
//!   change, and at the end. For that a feature names it in `docs`.
//! - A change lands in the file it was made for, also after `turn_to` another.
use crate::app::App;
use crate::{Cx, Feature};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::time::{Duration, Instant};

const AGAIN: Duration = Duration::from_secs(60);

/// What a feature's thread does with its files by itself.
pub trait Kept: Send {
    /// When it wants to be tried again.
    fn due(&self) -> Option<Instant>;
    /// True: what it holds changed.
    fn again(&mut self, app: &dyn App) -> bool;
}

type Change<T> = Box<dyn Fn(&mut T) + Send>;
struct Slot<T> { collection: String, key: String, now: T, read: bool, /** Made before it was read. */ waiting: Vec<Change<T>>, unsaved: bool, due: Option<Instant>, error: Option<String> }

pub struct Doc<T> { slot: Slot<T>, /** Not written yet, from before the last `turn_to`. */ left: Vec<Slot<T>> }

impl<T: Serialize + DeserializeOwned + Default + Send + 'static> Slot<T> {
    fn new(collection: &str, key: &str) -> Slot<T> { Slot { collection: collection.into(), key: key.into(), now: T::default(), read: false, waiting: vec![], unsaved: false, due: None, error: None } }
    fn failed(&mut self, why: String) { (self.error, self.due) = (Some(why), Some(Instant::now() + AGAIN)) }
    fn read(&mut self, app: &dyn App) -> bool {
        if self.read { return true }
        let text = match app.ask(None, "doc-get-strict", &json!({ "collection": self.collection, "key": self.key })) { Ok(t) => t, Err(e) => { self.failed(e); return false } };
        self.now = match serde_json::from_str::<Option<T>>(&text) {
            Ok(doc) => doc.unwrap_or_default(),
            Err(_) => {
                // Not what this version knows: a copy stays beside it before anything goes over it.
                let kept: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
                let aside = json!({ "collection": self.collection, "key": format!("{}.unread-{}", self.key, woke_base::time::now_ms()), "value": kept });
                if let Err(e) = app.ask(None, "doc-put", &aside) { self.failed(e); return false }
                app.log(&format!("{}/{} couldn't be understood and was put aside", self.collection, self.key));
                T::default()
            }
        };
        (self.read, self.error, self.due) = (true, None, None);
        for f in std::mem::take(&mut self.waiting) { f(&mut self.now); self.unsaved = true }
        self.write(app);
        true
    }
    fn write(&mut self, app: &dyn App) -> bool {
        if !self.read || !self.unsaved { return !self.unsaved }
        let made = serde_json::to_value(&self.now).map_err(|e| e.to_string());
        match made.and_then(|v| app.ask(None, "doc-put", &json!({ "collection": self.collection, "key": self.key, "value": v }))) {
            Ok(_) => { (self.unsaved, self.error, self.due) = (false, None, None); true }
            Err(e) => { self.failed(e); false }
        }
    }
    fn owes(&self) -> bool { self.unsaved || !self.waiting.is_empty() }
}

impl<T: Serialize + DeserializeOwned + Default + Send + 'static> Doc<T> {
    /// Reads nothing yet.
    pub fn new(collection: &str, key: &str) -> Doc<T> { Doc { slot: Slot::new(collection, key), left: vec![] } }
    /// What the file has with your changes; empty until it was read.
    pub fn get(&self) -> &T { &self.slot.now }
    /// It was read, or there is no file yet.
    pub fn ready(&self) -> bool { self.slot.read }
    /// Why it couldn't be read or written the last time.
    pub fn error(&self) -> Option<&str> { self.slot.error.as_deref() }
    /// False: it can't be read now. It's tried again.
    pub fn load<F: Feature>(&mut self, cx: &Cx<F>) -> bool { self.slot.read(&*cx.app) }
    /// Another file, of the other league or game. Reads nothing yet.
    pub fn turn_to(&mut self, collection: &str, key: &str) {
        if (self.slot.collection.as_str(), self.slot.key.as_str()) == (collection, key) { return }
        let next = self.left.iter().position(|s| s.collection == collection && s.key == key).map_or_else(|| Slot::new(collection, key), |i| self.left.swap_remove(i));
        let was = std::mem::replace(&mut self.slot, next);
        if was.owes() { self.left.push(was) }
    }
    /// Changes it and writes it. `f` may run twice when the file couldn't be read
    /// yet: on what shows, and on what the file has. False: it isn't in the file yet.
    pub fn update<F: Feature>(&mut self, cx: &Cx<F>, f: impl Fn(&mut T) + Send + 'static) -> bool {
        if !self.slot.read(&*cx.app) {
            f(&mut self.slot.now);
            self.slot.waiting.push(Box::new(f));
            return false
        }
        f(&mut self.slot.now);
        self.slot.unsaved = true;
        self.slot.write(&*cx.app)
    }
}
impl<T: Serialize + DeserializeOwned + Default + Send + 'static> Kept for Doc<T> {
    fn due(&self) -> Option<Instant> { self.left.iter().chain([&self.slot]).filter_map(|s| s.due).min() }
    fn again(&mut self, app: &dyn App) -> bool {
        self.left.retain_mut(|s| { if s.read(app) { s.write(app); } s.owes() });
        // Never asked for: nothing to try again.
        if self.slot.due.is_none() { return false }
        let was = (self.slot.read, self.slot.error.is_some());
        if self.slot.read(app) { self.slot.write(app); }
        was != (self.slot.read, self.slot.error.is_some())
    }
}
