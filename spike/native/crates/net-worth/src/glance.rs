//! What the dock's icon and card show without the window: the file
//! `<league>-glance`, which the search reads too. Ported from net-worth/glance.ts.
use crate::ledger::{MONTHS, Point, Selling};
use crate::rates::{Rate, Rates, WINDOWS};
use crate::value::Line;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use woke_net::prices::units::format_amount;
use woke_sessions::rates::RateTime;
use woke_sessions::saved::{each, no, num, num_or, soft, whole};

/// Of one of [`WINDOWS`].
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Hour {
    #[serde(deserialize_with = "soft", serialize_with = "num_or")]
    pub per_hour: Option<f64>,
    #[serde(deserialize_with = "soft", serialize_with = "num")]
    pub play_ms: f64,
    #[serde(deserialize_with = "soft", serialize_with = "num")]
    pub hub_ms: f64,
    #[serde(deserialize_with = "soft", serialize_with = "num")]
    pub off_ms: f64,
    #[serde(deserialize_with = "soft", skip_serializing_if = "no")]
    pub hub_only: bool,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Hours {
    #[serde(rename = "1h", deserialize_with = "soft")]
    pub one: Hour,
    #[serde(rename = "2h", deserialize_with = "soft")]
    pub two: Hour,
    #[serde(rename = "3h", deserialize_with = "soft")]
    pub three: Hour,
    #[serde(deserialize_with = "soft")]
    pub today: Hour,
    #[serde(deserialize_with = "soft")]
    pub from_log: bool,
    /// What counted then.
    #[serde(deserialize_with = "soft")]
    pub with_hub: bool,
    #[serde(deserialize_with = "soft")]
    pub with_off: bool,
}
impl Hours {
    pub fn of(r: &Rates) -> Hours {
        let one = |r: &Rate| Hour { per_hour: r.per_hour, play_ms: r.rate_ms, hub_ms: r.times.hub, off_ms: r.times.off, hub_only: r.hub_only };
        let [a, b, c, d] = r.each.each_ref().map(one);
        Hours { one: a, two: b, three: c, today: d, from_log: r.from_log, with_hub: r.time != RateTime::Play, with_off: r.time == RateTime::All }
    }
    /// By its id in [`WINDOWS`].
    pub fn window(&self, id: &str) -> Option<&Hour> { [&self.one, &self.two, &self.three, &self.today].into_iter().zip(WINDOWS).find(|w| w.1 == id).map(|w| w.0) }
}

/// Worth selling, for the search.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Sell {
    #[serde(deserialize_with = "soft")]
    pub name: String,
    #[serde(deserialize_with = "soft", serialize_with = "num")]
    pub count: f64,
    #[serde(deserialize_with = "soft", serialize_with = "num")]
    pub chaos: f64,
    #[serde(deserialize_with = "soft", serialize_with = "num")]
    pub d1: f64,
    #[serde(deserialize_with = "soft", serialize_with = "num")]
    pub d7: f64,
    #[serde(deserialize_with = "soft", serialize_with = "num")]
    pub lost_chaos: f64,
    /// The game's name of it, when the row's is another.
    #[serde(deserialize_with = "soft", skip_serializing_if = "Option::is_none")]
    pub tip: Option<String>,
}
const SELLS: usize = 8;
impl Sell {
    pub fn all(lines: &[Line], sell: &[Selling]) -> Vec<Sell> {
        sell.iter().take(SELLS).map(|s| {
            let l = &lines[s.at];
            Sell { name: l.name.to_string(), count: l.count, chaos: l.chaos, d1: s.d1, d7: s.d7, lost_chaos: s.lost, tip: Some(l.tip.to_string()).filter(|t| !t.is_empty() && **t != *l.name) }
        }).collect()
    }
}

/// The last read.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Glance {
    #[serde(deserialize_with = "soft")]
    pub league: String,
    #[serde(deserialize_with = "whole")]
    pub at: i64,
    #[serde(deserialize_with = "soft", serialize_with = "num")]
    pub chaos: f64,
    /// Since the read before.
    #[serde(deserialize_with = "soft", serialize_with = "num_or")]
    pub net_chaos: Option<f64>,
    #[serde(deserialize_with = "soft", serialize_with = "num_or")]
    pub divine: Option<f64>,
    /// PoE 2: what is under a divine is told in exalts.
    #[serde(deserialize_with = "soft", serialize_with = "num_or", skip_serializing_if = "Option::is_none")]
    pub exalt: Option<f64>,
    /// Both of that day only.
    #[serde(deserialize_with = "soft", serialize_with = "num_or")]
    pub per_hour_chaos: Option<f64>,
    #[serde(deserialize_with = "soft", serialize_with = "num_or")]
    pub today_chaos: Option<f64>,
    /// The day it compares with, when that isn't yesterday.
    #[serde(deserialize_with = "soft", skip_serializing_if = "Option::is_none")]
    pub today_from: Option<String>,
    #[serde(deserialize_with = "soft", skip_serializing_if = "Option::is_none")]
    pub rates: Option<Hours>,
    #[serde(deserialize_with = "some", skip_serializing_if = "Option::is_none")]
    pub selling: Option<Vec<Sell>>,
}
fn some<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Vec<Sell>>, D::Error> { let v = Value::deserialize(d)?; if v.is_array() { each(v).map(Some).map_err(serde::de::Error::custom) } else { Ok(None) } }

/// What the wheel over the icon steps through.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Shows { #[default] Change, Total, PerHour, Today }
impl Shows {
    pub const ALL: [Shows; 4] = [Shows::Change, Shows::Total, Shows::PerHour, Shows::Today];
    pub fn id(self) -> &'static str { ["change", "total", "perHour", "today"][self as usize] }
    pub fn label(self) -> &'static str { ["Since last refresh", "Net worth", "Per hour today", "Today"][self as usize] }
    pub fn read(id: &str) -> Shows { Shows::ALL.into_iter().find(|s| s.id() == id).unwrap_or_default() }
    pub fn next(self, on: bool) -> Shows { Shows::ALL[(self as usize + if on { 1 } else { 3 }) % 4] }
}

/// "today", or after a break "since Tue", "since 3 Nov"; and which read that was.
pub fn since(from: Option<&str>, at: i64) -> (String, String) {
    let today = || ("today".to_string(), "Since yesterday's last read".to_string());
    let part = |s: &str, n: usize| if s.len() == n { s.parse::<i64>().ok() } else { None };
    let mut p = from.unwrap_or_default().split('-');
    let (Some(y), Some(m), Some(d), None) = (p.next().and_then(|s| part(s, 4)), p.next().and_then(|s| part(s, 2)), p.next().and_then(|s| part(s, 2)), p.next()) else { return today() };
    use woke_base::time::days_from_civil;
    let day = days_from_civil(y, m, d);
    let (ny, nm, nd) = woke_clock::local_date(at);
    let days = days_from_civil(ny, nm, nd) - day;
    if days <= 1 { return today() }
    let (_, m, d) = woke_base::time::civil_from_days(day);
    // 1 January 1970 was a Thursday.
    let name = if days <= 6 { ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"][(day + 4).rem_euclid(7) as usize].to_string() } else { format!("{d} {}", MONTHS[m as usize - 1]) };
    (format!("since {name}"), format!("Since the last read, on {name} ({days} days of price moves)"))
}

impl Glance {
    /// A league whose reads are older than this file.
    pub fn of_points(league: &str, points: &[Point]) -> Option<Glance> { points.last().map(|p| Glance { league: league.into(), at: p.at, chaos: p.chaos, net_chaos: p.net_chaos, divine: p.divine, ..Glance::default() }) }
    pub fn known(&self) -> bool { !self.league.is_empty() }
    fn of_day(&self, now: i64) -> bool { woke_clock::local_date(self.at) == woke_clock::local_date(now) }
    fn chaos_of(&self, s: Shows, now: i64) -> Option<f64> {
        match s { Shows::Total => Some(self.chaos), Shows::Change => self.net_chaos, Shows::PerHour => self.per_hour_chaos.filter(|_| self.of_day(now)), Shows::Today => self.today_chaos.filter(|_| self.of_day(now)) }
    }
    /// "+1.4d", "−35c", "312d", "+0.5d/h", and which way it went. None: nothing to show.
    pub fn words(&self, s: Shows, now: i64) -> Option<(String, Option<bool>)> {
        let chaos = self.chaos_of(s, now)?;
        let div = self.divine.filter(|d| *d > 0. && chaos.abs() >= *d);
        let small = self.exalt.filter(|e| *e > 0.);
        let amount = format_amount(div.or(small).map_or(chaos, |d| chaos / d).abs());
        let total = s == Shows::Total;
        if amount == "0" { return total.then(|| (if small.is_some() { "0ex" } else { "0c" }.into(), None)) }
        let unit = format!("{}{}", if div.is_some() { "d" } else if small.is_some() { "ex" } else { "c" }, if s == Shows::PerHour { "/h" } else { "" });
        let sign = if chaos < 0. { "−" } else if total { "" } else { "+" };
        Some((format!("{sign}{amount}{unit}"), (!total).then_some(chaos > 0.)))
    }
    pub fn label(&self, s: Shows, now: i64) -> String {
        match &self.today_from { Some(f) if s == Shows::Today && !f.is_empty() && self.of_day(now) => woke_base::text::capital(&since(Some(f), self.at).0), _ if s == Shows::Change && self.exalt.is_some() => "Since last sync".into(), _ => s.label().into() }
    }
}
