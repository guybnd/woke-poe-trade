//! The setup window's copy of the settings, beside the native windows' own saves.
use serde_json::{Value, json};
use std::sync::Arc;
use woke_setup::held::Held;

#[test]
fn nothing_is_told_in_the_middle_of_a_save() {
    let (a, b) = (Arc::new(json!({ "n": 1 })), Arc::new(json!({ "n": 2 })));
    let mut h = Held::new(a.clone());
    assert_eq!(h.news(&a), None);
    h.begins(None);
    assert_eq!(h.news(&b), None);
    h.begins(Some(&Value::from(b.to_string())));
    assert_eq!(h.news(&b), None);
    // The save never came: the page gave it up.
    assert_eq!(h.news_at(&b, std::time::Instant::now() + std::time::Duration::from_secs(21)), Some(b.to_string()));
    let mut h = Held::new(a);
    assert_eq!(h.news(&b), Some(b.to_string()));
    assert_eq!(h.news(&b), None, "once");
}
