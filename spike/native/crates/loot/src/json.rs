//! Saved settings as JSON, compared and written the way JavaScript does.

use serde_json::{Map, Number, Value};

/// `JSON.stringify(a) === JSON.stringify(b)`: fields in the same order too.
pub fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(a), Value::Number(b)) => a.as_f64() == b.as_f64(),
        (Value::Array(a), Value::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same(a, b)),
        (Value::Object(a), Value::Object(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| a.0 == b.0 && same(a.1, b.1)),
        _ => a == b,
    }
}
pub fn same_or_none(a: Option<&Value>, b: Option<&Value>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => same(a, b),
        (a, b) => a.is_none() && b.is_none(),
    }
}
/// Whole numbers without a dot, as JavaScript writes them.
pub fn tidy(v: Value) -> Value {
    match v {
        Value::Number(n) => match n.as_f64() {
            Some(f) if n.is_f64() && f.fract() == 0.0 && f.abs() < 1e15 => Value::Number(Number::from(f as i64)),
            _ => Value::Number(n),
        },
        Value::Array(l) => Value::Array(l.into_iter().map(tidy).collect()),
        Value::Object(m) => Value::Object(m.into_iter().map(|(k, v)| (k, tidy(v))).collect()),
        v => v,
    }
}
pub fn of<T: serde::Serialize>(v: &T) -> Value {
    tidy(serde_json::to_value(v).unwrap_or_default())
}
/// Every key of either, `a`'s first.
pub fn keys<'a>(a: &'a Map<String, Value>, b: &'a Map<String, Value>) -> impl Iterator<Item = &'a String> {
    a.keys().chain(b.keys().filter(move |k| !a.contains_key(*k)))
}
