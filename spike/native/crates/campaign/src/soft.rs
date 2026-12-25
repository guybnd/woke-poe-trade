//! Saved settings read so that one odd value costs only itself, never the run
//! or the character it's in.
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer};
use serde_json::Value;

/// A whole number: today's page can have saved one with a fraction.
pub fn whole(v: &Value) -> Option<i64> { v.as_i64().or_else(|| v.as_f64().filter(|f| f.is_finite()).map(|f| f.round() as i64)) }

pub fn int<'de, D: Deserializer<'de>>(d: D) -> Result<i64, D::Error> { Ok(whole(&Value::deserialize(d)?).unwrap_or_default()) }
pub fn maybe<'de, D: Deserializer<'de>>(d: D) -> Result<Option<i64>, D::Error> { Ok(whole(&Value::deserialize(d)?)) }
/// Anything else: the usual value where it can't be read.
pub fn any<'de, D: Deserializer<'de>, T: DeserializeOwned + Default>(d: D) -> Result<T, D::Error> { Ok(serde_json::from_value(Value::deserialize(d)?).unwrap_or_default()) }
/// A list without the entries that can't be read.
pub fn list<'de, D: Deserializer<'de>, T: DeserializeOwned>(d: D) -> Result<Vec<T>, D::Error> {
    let Value::Array(all) = Value::deserialize(d)? else { return Ok(vec![]) };
    Ok(all.into_iter().filter_map(|v| serde_json::from_value(v).ok()).collect())
}
