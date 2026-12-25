//! How saved records are read: a field that is missing or odd costs only
//! itself, and one this build doesn't know is kept as it is.
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serializer};
use serde_json::{Map, Value};

pub type More = Map<String, Value>;

/// Whole numbers: times and lengths in ms, counts.
pub fn whole<'de, D: Deserializer<'de>>(d: D) -> Result<i64, D::Error> { Ok(of(&Value::deserialize(d)?).unwrap_or(0)) }
pub fn whole_or<'de, D: Deserializer<'de>>(d: D) -> Result<Option<i64>, D::Error> { Ok(of(&Value::deserialize(d)?)) }
fn of(v: &Value) -> Option<i64> { v.as_i64().or_else(|| v.as_f64().map(|n| n.round() as i64)) }
/// Its own type, else what that starts as.
pub fn soft<'de, D: Deserializer<'de>, T: DeserializeOwned + Default>(d: D) -> Result<T, D::Error> { Ok(serde_json::from_value(Value::deserialize(d)?).unwrap_or_default()) }
/// The entries of a list that can be read.
pub fn each<'de, D: Deserializer<'de>, T: DeserializeOwned>(d: D) -> Result<Vec<T>, D::Error> { Ok(rows(Value::deserialize(d)?)) }
pub fn rows<T: DeserializeOwned>(v: Value) -> Vec<T> {
    match v { Value::Array(l) => l.into_iter().filter_map(|v| serde_json::from_value(v).ok()).collect(), _ => vec![] }
}
pub fn no(b: &bool) -> bool { !b }
/// As JavaScript writes numbers: 5, not 5.0.
pub fn num<S: Serializer>(x: &f64, s: S) -> Result<S::Ok, S::Error> { woke_core::js::ser_num(x, s) }
pub fn num_or<S: Serializer>(x: &Option<f64>, s: S) -> Result<S::Ok, S::Error> { woke_core::js::ser_opt(x, s) }
