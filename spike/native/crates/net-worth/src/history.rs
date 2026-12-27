//! A day's last read each, today's reads, and what the last one changed: the
//! file `<league>`. Ported from net-worth/valuation.ts.
use crate::baseline::Diff;
use crate::price::Category;
use crate::value::Worth;
use indexmap::IndexMap;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;
use woke_clock::day_key;
use woke_sessions::saved::{More, each, num, num_or, soft, whole, whole_or};

/// What each kind of thing is worth, by `Category`. Saved under their names.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cats(pub [f64; 5]);
impl std::ops::Index<Category> for Cats { type Output = f64; fn index(&self, c: Category) -> &f64 { &self.0[c as usize] } }
impl Serialize for Cats { fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> { s.collect_map(Category::ALL.iter().map(|c| (c.id(), crate::baseline::Num(self[*c])))) } }
impl<'de> Deserialize<'de> for Cats { fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Cats, D::Error> { let v = Value::deserialize(d)?; Ok(Cats(Category::ALL.map(|c| v[c.id()].as_f64().unwrap_or(0.)))) } }

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Day {
    /// Of its last read.
    #[serde(deserialize_with = "whole")]
    pub at: i64,
    #[serde(deserialize_with = "soft", serialize_with = "num")]
    pub chaos: f64,
    #[serde(deserialize_with = "soft", serialize_with = "num_or")]
    pub divine: Option<f64>,
    pub by_category: Cats,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Point { #[serde(deserialize_with = "whole")] pub at: i64, #[serde(deserialize_with = "soft", serialize_with = "num")] pub chaos: f64 }
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Today { #[serde(deserialize_with = "soft")] pub day: String, #[serde(deserialize_with = "each")] pub points: Vec<Point> }
/// Divines that picking other tabs added or took today: no profit nor loss.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Shift { #[serde(deserialize_with = "soft")] pub day: String, #[serde(deserialize_with = "soft", serialize_with = "num")] pub div: f64 }

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct History {
    #[serde(deserialize_with = "days")]
    pub days: IndexMap<String, Day>,
    #[serde(deserialize_with = "soft")]
    pub today: Today,
    /// The read counted last, so that a restart doesn't count it twice.
    #[serde(deserialize_with = "whole_or")]
    pub counted_read_at: Option<i64>,
    #[serde(deserialize_with = "soft")]
    pub last_diff: Option<Diff>,
    #[serde(deserialize_with = "soft", skip_serializing_if = "Option::is_none")]
    pub tab_shift: Option<Shift>,
    #[serde(flatten)]
    pub more: More,
}
fn days<'de, D: Deserializer<'de>>(d: D) -> Result<IndexMap<String, Day>, D::Error> {
    Ok(match Value::deserialize(d)? { Value::Object(o) => o.into_iter().filter_map(|(k, v)| Some((k, serde_json::from_value(v).ok()?))).collect(), _ => IndexMap::new() })
}
const MOST_POINTS: usize = 96;

impl History {
    pub fn record(&mut self, w: &Worth, divine: Option<f64>, at: i64) {
        let day = day_key(at);
        self.days.insert(day.clone(), Day { at, chaos: w.chaos, divine, by_category: Cats(w.by_category) });
        if self.today.day != day { self.today = Today { day, points: vec![] } }
        self.today.points.push(Point { at, chaos: w.chaos });
        self.today.points.drain(..self.today.points.len().saturating_sub(MOST_POINTS));
        self.counted_read_at = Some(at);
    }
    /// The newest rate it saw, for while poe.ninja's isn't there.
    pub fn last_divine(&self) -> Option<f64> {
        let known = self.days.values().filter_map(|d| Some((d.at, d.divine.filter(|r| *r > 0.)?)));
        known.reduce(|m, d| if d.0 > m.0 { d } else { m }).map(|d| d.1)
    }
    /// The day "today" compares with: the last one before with a read. After a
    /// break that isn't yesterday, and the words say so.
    pub fn since_day(&self, at: i64) -> Option<&str> { let today = day_key(at); self.days.keys().filter(|d| **d < today).max().map(String::as_str) }
    /// Divines now against that day's, each at its own rate.
    pub fn since_yesterday(&self, chaos: f64, divine: Option<f64>, at: i64) -> Option<f64> {
        let divine = woke_core::js::truthy(divine)?;
        let was = &self.days[self.since_day(at)?];
        let shift = self.tab_shift.as_ref().filter(|s| s.day == day_key(at)).map_or(0., |s| s.div);
        Some(chaos / divine - was.chaos / was.divine.unwrap_or(divine) - shift)
    }
    /// Other tabs were read: what they add against `before`.
    pub fn shift(&mut self, before: Option<f64>, chaos: f64, divine: Option<f64>, at: i64) {
        let Some((before, divine)) = before.zip(woke_core::js::truthy(divine)) else { return };
        let day = day_key(at);
        let had = self.tab_shift.take().filter(|s| s.day == day).map_or(0., |s| s.div);
        self.tab_shift = Some(Shift { day, div: had + (chaos - before) / divine });
    }
}
