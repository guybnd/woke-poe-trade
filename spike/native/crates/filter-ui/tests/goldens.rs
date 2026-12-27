//! Against today's own functions (goldens/loot/screens.mjs).
use serde_json::Value;
use woke_filter_ui::{facts, pile, scale};

fn golden() -> Value { serde_json::from_str(include_str!("../../../goldens/loot/screens.json")).unwrap() }
fn all(v: &Value) -> &Vec<Value> { v.as_array().unwrap() }
fn n(v: &Value) -> f64 { v.as_f64().unwrap() }
fn five<T>(v: &Value, f: impl Fn(&Value) -> T) -> [T; 5] { std::array::from_fn(|i| f(&v[i])) }
fn near(a: f64, b: f64) -> bool { (a - b).abs() <= 1e-9 * b.abs().max(1.) }

