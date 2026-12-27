//! Answers kept for five minutes, so the same search costs one request.

use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;

pub const TTL_MS: f64 = 300_000.0;

/// The same query gives the same key whatever order its fields were set in.
pub fn key_of(value: &Value) -> String {
    fn write(v: &Value, out: &mut String) {
        match v {
            Value::Object(map) => {
                let mut entries: Vec<_> = map.iter().collect();
                entries.sort_by_key(|(k, _)| *k);
                out.push('{');
                for (k, v) in entries {
                    out.push_str(&Value::from(k.as_str()).to_string());
                    out.push(':');
                    write(v, out);
                    out.push(',');
                }
                out.push('}');
            }
            Value::Array(list) => {
                out.push('[');
                for v in list {
                    write(v, out);
                    out.push(',');
                }
                out.push(']');
            }
            other => out.push_str(&other.to_string()),
        }
    }
    let mut out = String::new();
    write(value, &mut out);
    out
}

pub struct Cache<T> {
    kept: HashMap<String, (Arc<T>, f64)>,
}

impl<T> Default for Cache<T> {
    fn default() -> Self {
        Cache { kept: HashMap::new() }
    }
}

impl<T> Cache<T> {
    pub fn get(&self, key: &str, now: f64) -> Option<Arc<T>> {
        self.kept.get(key).filter(|(_, until)| now < *until).map(|(v, _)| v.clone())
    }
    pub fn set(&mut self, key: String, value: Arc<T>, now: f64) {
        self.kept.retain(|_, (_, until)| now < *until);
        self.kept.insert(key, (value, now + TTL_MS));
    }
    pub fn clear(&mut self) {
        self.kept.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn field_order_does_not_matter() {
        assert_eq!(key_of(&json!([{"a": 1, "b": {"c": 2, "d": 3}}, "L"])), key_of(&json!([{"b": {"d": 3, "c": 2}, "a": 1}, "L"])));
        assert_ne!(key_of(&json!([1, 2])), key_of(&json!([2, 1])));
    }

    #[test]
    fn an_answer_is_kept_five_minutes() {
        let mut c = Cache::default();
        c.set("k".into(), Arc::new(1), 0.0);
        assert_eq!(c.get("k", 299_999.0).as_deref(), Some(&1));
        assert!(c.get("k", 300_000.0).is_none());
        c.set("k".into(), Arc::new(2), 100.0);
        c.clear();
        assert!(c.get("k", 101.0).is_none());
    }
}
