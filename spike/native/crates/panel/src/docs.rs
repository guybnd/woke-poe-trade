//! The small files today's tools share, as the app hands them to the panel.
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};

/// Answers "doc-get", "doc-get-strict", "doc-put", "trade-history" and
/// "poe2-stash" as today's page asks them; None when it can't. Called off the
/// drawing thread only: it reads and writes files.
pub type Shelf = Arc<dyn Fn(&str, Value) -> Option<Value> + Send + Sync>;

pub(crate) fn read(shelf: &Shelf, collection: &str, key: &str) -> Value {
    shelf("doc-get", json!({ "collection": collection, "key": key })).unwrap_or_default()
}

/// Reads the file, changes it and writes it back, one change at a time. A file
/// that can't be read now is left alone: None then, and when it isn't written.
pub(crate) fn edit(shelf: &Shelf, collection: &str, key: &str, change: impl FnOnce(Value) -> Value) -> Option<Value> {
    static ONE: Mutex<()> = Mutex::new(());
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let next = change(shelf("doc-get-strict", json!({ "collection": collection, "key": key }))?);
    shelf("doc-put", json!({ "collection": collection, "key": key, "value": next }))?;
    Some(next)
}
