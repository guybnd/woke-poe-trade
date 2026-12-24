//! Travel to an instant buyout seller's hideout, the trade site's own button
//! (today's hideout-travel/travel.ts).
//!
//! Signed in, each such listing comes with a pass: a JWT that runs out about 5
//! minutes after the fetch. Sending it back makes the game travel. The site
//! says `success: false` for an item in demand; the next click adds
//! `continue: true`, which travels anyway.
use crate::client::{Client, Inner};
use crate::http::Request;
use crate::job::{Job, lock};
use crate::js;
use crate::trade::listing::Listing;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::Mutex;

#[derive(Clone, Debug, PartialEq)]
pub enum Trip {
    Sending,
    /// When the site said yes: the door shows a tick for `TICK_MS` after it.
    Travelling(f64),
    InDemand,
    Expired,
    /// 429, and when the site's Retry-After runs out, if it gave one.
    Limited(Option<f64>),
    Failed(String),
}

pub const TICK_MS: f64 = 5000.0;
/// The click, the request, and a clock a little off from the site's.
const EXP_MARGIN_MS: f64 = 10_000.0;

/// Every trip asked for, by pass. A new search brings new passes, so it starts clean.
#[derive(Default)]
pub struct Trips(Mutex<HashMap<String, Trip>>);
impl Trips {
    pub fn get(&self, token: &str) -> Option<Trip> {
        lock(&self.0).get(token).cloned()
    }
    pub fn set(&self, token: &str, trip: Trip) {
        lock(&self.0).insert(token.into(), trip);
    }
    /// What a click sends; None when it sends nothing.
    fn begin(&self, token: &str, now: f64) -> Option<Value> {
        let mut all = lock(&self.0);
        let prev = all.get(token);
        match prev {
            Some(Trip::Sending) => return None,
            Some(Trip::Travelling(at)) if now < at + TICK_MS => return None,
            // Another request now would only make the wait longer.
            Some(Trip::Limited(Some(until))) if now < *until => return None,
            _ => {}
        }
        let again = prev == Some(&Trip::InDemand);
        let expired = is_expired(expiry(token), now);
        all.insert(token.into(), if expired { Trip::Expired } else { Trip::Sending });
        if expired { return None }
        Some(if again { json!({ "token": token, "continue": true }) } else { json!({ "token": token }) })
    }
}

fn from_base64(s: &str) -> Option<Vec<u8>> {
    let s = s.trim_end_matches('=');
    if s.len() % 4 == 1 { return None }
    let (mut out, mut bits, mut n) = (vec![], 0u32, 0);
    for b in s.bytes() {
        let v = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            _ => return None,
        };
        (bits, n) = (bits << 6 | u32::from(v), n + 6);
        if n >= 8 {
            n -= 8;
            out.push((bits >> n) as u8);
            bits &= (1 << n) - 1;
        }
    }
    Some(out)
}

/// When a pass runs out, in ms since 1970; None when it can't be read.
pub fn expiry(token: &str) -> Option<f64> {
    let body: Value = serde_json::from_slice(&from_base64(token.split('.').nth(1)?)?).ok()?;
    Some(body.get("exp")?.as_f64()? * 1000.0)
}
/// A pass that can't be read is for the site to decide.
pub fn is_expired(expiry: Option<f64>, now: f64) -> bool {
    expiry.is_some_and(|e| now > e - EXP_MARGIN_MS)
}

/// `body`: the answer's JSON, if it was any.
pub fn read_reply(status: u16, body: Option<&Value>, retry_after: Option<f64>, now: f64) -> Trip {
    let truthy = |v: &&Value| !matches!(v, Value::Null | Value::Bool(false)) && **v != json!(0) && **v != json!("");
    if let Some(e) = body.and_then(|b| b.get("error")).filter(truthy) {
        let said = e.get("message").and_then(Value::as_str).map(js::trim).filter(|m| !m.is_empty());
        let code = e.get("code").filter(|c| !c.is_null()).map_or_else(|| status.to_string(), js::text);
        return Trip::Failed(said.map_or_else(|| format!("Trade site error {code}"), String::from));
    }
    if status == 429 { return Trip::Limited(retry_after.map(|s| now + s * 1000.0)) }
    if !(200..300).contains(&status) { return Trip::Failed(format!("Trade site answered {status}")) }
    match body.and_then(|b| b.get("success")) {
        Some(Value::Bool(true)) => Trip::Travelling(now),
        Some(Value::Bool(false)) => Trip::InDemand,
        _ => Trip::Failed("Unexpected answer from the trade site".into()),
    }
}

/// Signed out, the site leaves the pass off every listing. One pass on any row
/// means signed in, and a row without one is just the site's choice.
pub fn needs_sign_in<'a>(rows: impl IntoIterator<Item = &'a Listing>) -> bool {
    let mut merchant = false;
    for r in rows.into_iter().filter(|r| r.has_fee && !r.is_mine) {
        if r.hideout_token.as_ref().is_some_and(|t| !t.is_empty()) { return false }
        merchant = true;
    }
    merchant
}

// ---- the door: the trip's state shows on the door itself ----

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look { Idle, Dim, Busy, Ok, Warn, Wait, Bad }

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Face {
    Door,
    Spinner,
    Tick,
    Hourglass,
    /// Seconds left of a rate limit.
    Count(u32),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Door {
    pub look: Look,
    pub face: Face,
    /// "!" in the door's corner.
    pub mark: bool,
    /// The word it slides out while the row is hovered.
    pub label: &'static str,
    pub title: String,
}
impl Door {
    pub fn is_disabled(&self) -> bool {
        self.look == Look::Busy || matches!(self.face, Face::Count(_))
    }
}

/// The door for a pass that runs out at `expiry`, and its trip, at `now`.
pub fn door(trip: Option<&Trip>, expiry: Option<f64>, now: f64) -> Door {
    let make = |look, face, label, title: &str| Door { look, face, mark: false, label, title: title.into() };
    match trip {
        Some(Trip::Sending) => return make(Look::Busy, Face::Spinner, "Sending", "Asking the trade site"),
        Some(Trip::Travelling(at)) if now < at + TICK_MS => {
            return make(Look::Ok, Face::Tick, "Sent", "The trade site accepted it: the game loads the hideout");
        }
        Some(Trip::Limited(Some(until))) if now < *until => {
            let left = ((until - now) / 1000.0).ceil() as u32;
            return make(Look::Wait, Face::Count(left), "Wait", &format!("Rate limited: too many requests to the trade site. Wait {left}s."));
        }
        _ => {}
    }
    if trip == Some(&Trip::Expired) || is_expired(expiry, now) {
        return make(Look::Dim, Face::Door, "Travel", "Search again to travel: the travel pass lasts about 5 minutes after the search");
    }
    match trip {
        Some(Trip::InDemand) => {
            Door { mark: true, ..make(Look::Warn, Face::Door, "Again", "In demand: others are buying this item too. Click again to go anyway.") }
        }
        Some(Trip::Limited(None)) => make(Look::Wait, Face::Hourglass, "Wait", "Rate limited: too many requests to the trade site. Wait a moment."),
        Some(Trip::Failed(why)) => Door { mark: true, ..make(Look::Bad, Face::Door, "Travel", &format!("Couldn't travel: {why}. Click to try again.")) },
        Some(Trip::Travelling(_)) => make(Look::Idle, Face::Door, "Travel", "Sent: the trade site accepted it. Click to travel there again."),
        _ => make(Look::Idle, Face::Door, "Travel", "Travel to the seller's hideout"),
    }
}

/// The next moment a door changes after `now`: a tick ending, a countdown's
/// next second, a pass running out. `doors`: each one's trip and its pass's end.
pub fn next_change<'a>(doors: impl IntoIterator<Item = (Option<&'a Trip>, Option<f64>)>, now: f64) -> Option<f64> {
    let mut at = f64::INFINITY;
    for (trip, expiry) in doors {
        match trip {
            Some(Trip::Travelling(from)) if from + TICK_MS > now => at = at.min(from + TICK_MS),
            Some(Trip::Limited(Some(until))) if *until > now => {
                let part = (until - now) % 1000.0;
                at = at.min(now + if part > 0.0 { part } else { 1000.0 });
            }
            _ => {}
        }
        if let Some(end) = expiry.map(|e| e - EXP_MARGIN_MS).filter(|e| *e > now) { at = at.min(end + 1.0) }
    }
    at.is_finite().then_some(at)
}

impl Inner {
    fn whisper(&self, body: &Value) -> Trip {
        let opts = self.options();
        let site = format!("https://{}", opts.host());
        // Refused without the site's own Origin, as its page sends it.
        let req = Request::post(opts.host(), if opts.poe2 { "/api/trade2/whisper" } else { "/api/trade/whisper" }, body.to_string())
            .with("X-Requested-With", "XMLHttpRequest")
            .with("Origin", site.clone())
            .with("Referer", format!("{site}/trade"));
        match self.transport.send(&req) {
            Ok(a) => {
                let wait = a.headers.get("retry-after").and_then(|s| s.trim().parse::<f64>().ok()).filter(|s| s.is_finite() && *s > 0.0);
                read_reply(a.status, serde_json::from_slice(&a.body).ok().as_ref(), wait, self.clock.wall())
            }
            Err(e) if e.is_empty() || e == crate::http::no_answer(opts.host()) => Trip::Failed("No answer from the trade site".into()),
            Err(e) => Trip::Failed(e),
        }
    }
}

impl Client {
    pub fn trips(&self) -> &Trips {
        &self.0.trips
    }
    /// A click on the door: one request at most. Done when the trip has its answer; None sent nothing.
    pub fn travel(&self, token: &str) -> Option<Job<()>> {
        let body = self.0.trips.begin(token, self.0.clock.wall())?;
        let token = token.to_string();
        Some(self.job(move |c, _| {
            let trip = c.whisper(&body);
            c.trips.set(&token, trip);
            Ok(())
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: f64 = 1_700_000_000_000.0;

    fn to_base64(s: &str) -> String {
        const ABC: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
        s.as_bytes().chunks(3).flat_map(|c| {
            let v = c.iter().fold(0u32, |v, b| v << 8 | u32::from(*b)) << (8 * (3 - c.len()));
            (0..=c.len()).map(move |i| ABC[(v >> (18 - 6 * i) & 63) as usize] as char)
        }).collect()
    }
    /// The shape of the site's pass: only the middle is read.
    fn pass(body: Value) -> String {
        format!("{}.{}.sig", to_base64(r#"{"alg":"HS256"}"#), to_base64(&body.to_string()))
    }
    fn ends(seconds: f64) -> String {
        pass(json!({ "exp": NOW / 1000.0 + seconds }))
    }
    fn at(trip: Option<Trip>, token: &str, now: f64) -> Door {
        door(trip.as_ref(), expiry(token), now)
    }

    #[test]
    fn reads_when_a_pass_ends() {
        assert_eq!(expiry(&pass(json!({ "exp": 1700000000 }))), Some(1_700_000_000_000.0));
        assert_eq!(expiry(&pass(json!({ "exp": 1700000000, "n": "??>>~~é" }))), Some(1_700_000_000_000.0));
        for bad in ["nope".to_string(), "a.%%%.c".into(), pass(json!({ "iat": 1 })), pass(json!({ "exp": "1" }))] {
            assert_eq!(expiry(&bad), None);
        }
    }
    #[test]
    fn ten_seconds_early() {
        let exp = Some(NOW);
        assert!(!is_expired(exp, NOW - 20_000.0));
        assert!(is_expired(exp, NOW - 5_000.0));
        assert!(!is_expired(None, NOW));
    }

    #[test]
    fn replies() {
        let read = |status, body: Option<Value>, retry| read_reply(status, body.as_ref(), retry, 1000.0);
        assert_eq!(read(200, Some(json!({ "success": true })), None), Trip::Travelling(1000.0));
        assert_eq!(read(200, Some(json!({ "success": false })), None), Trip::InDemand);
        assert_eq!(read(200, Some(json!({ "error": { "code": 2, "message": "Resource not found" } })), None), Trip::Failed("Resource not found".into()));
        assert_eq!(read(400, Some(json!({ "error": { "code": 2 } })), None), Trip::Failed("Trade site error 2".into()));
        assert_eq!(read(400, Some(json!({ "error": {} })), None), Trip::Failed("Trade site error 400".into()));
        assert_eq!(read(429, None, Some(30.0)), Trip::Limited(Some(31_000.0)));
        assert_eq!(read(429, None, None), Trip::Limited(None));
        assert_eq!(read(503, None, None), Trip::Failed("Trade site answered 503".into()));
        assert_eq!(read(200, Some(json!({ "error": null })), None), Trip::Failed("Unexpected answer from the trade site".into()));
    }

    #[test]
    fn what_a_click_sends() {
        let (trips, token) = (Trips::default(), ends(240.0));
        assert_eq!(trips.begin(&token, NOW), Some(json!({ "token": token })));
        // The first is still on its way.
        assert_eq!(trips.begin(&token, NOW), None);
        trips.set(&token, Trip::InDemand);
        assert_eq!(trips.begin(&token, NOW), Some(json!({ "token": token, "continue": true })));
        // Nothing more while the tick shows; after it a click goes again.
        trips.set(&token, Trip::Travelling(NOW));
        assert_eq!(trips.begin(&token, NOW + 4999.0), None);
        assert_eq!(trips.begin(&token, NOW + 5000.0), Some(json!({ "token": token })));
        trips.set(&token, Trip::Limited(Some(NOW + 60_000.0)));
        assert_eq!(trips.begin(&token, NOW + 59_000.0), None);
        assert_eq!(trips.get(&token), Some(Trip::Limited(Some(NOW + 60_000.0))));
        trips.set(&token, Trip::Limited(None));
        assert!(trips.begin(&token, NOW).is_some());
        let old = ends(-1.0);
        assert_eq!(trips.begin(&old, NOW), None);
        assert_eq!(trips.get(&old), Some(Trip::Expired));
    }

    #[test]
    fn plain_and_dim_doors() {
        let d = at(None, &ends(240.0), NOW);
        assert_eq!((d.look, d.face, d.label, d.title.as_str()), (Look::Idle, Face::Door, "Travel", "Travel to the seller's hideout"));
        let d = at(None, &ends(-1.0), NOW);
        assert_eq!(d.look, Look::Dim);
        assert!(d.title.starts_with("Search again to travel"));
        assert_eq!(at(None, &ends(5.0), NOW).look, Look::Dim);
        assert_eq!(at(Some(Trip::Expired), &ends(240.0), NOW).look, Look::Dim);
        assert_eq!(at(None, "nope", NOW).look, Look::Idle);
    }
    #[test]
    fn a_trip_on_the_door() {
        let good = ends(240.0);
        assert_eq!((at(Some(Trip::Sending), &good, NOW).look, at(Some(Trip::Sending), &good, NOW).face), (Look::Busy, Face::Spinner));
        // The spinner shows even if the pass ran out meanwhile.
        assert_eq!(at(Some(Trip::Sending), &ends(-1.0), NOW).look, Look::Busy);
        let yes = || Some(Trip::Travelling(NOW));
        assert_eq!((at(yes(), &good, NOW + 1000.0).look, at(yes(), &good, NOW + 1000.0).face), (Look::Ok, Face::Tick));
        let after = at(yes(), &good, NOW + TICK_MS);
        assert_eq!((after.look, after.title.as_str()), (Look::Idle, "Sent: the trade site accepted it. Click to travel there again."));
        let d = at(Some(Trip::InDemand), &good, NOW);
        assert_eq!((d.look, d.mark, d.label), (Look::Warn, true, "Again"));
        assert_eq!(d.title, "In demand: others are buying this item too. Click again to go anyway.");
        let d = at(Some(Trip::Failed("Resource not found".into())), &good, NOW);
        assert_eq!((d.look, d.mark, d.title.as_str()), (Look::Bad, true, "Couldn't travel: Resource not found. Click to try again."));
    }
    #[test]
    fn counts_a_rate_limit_down() {
        let (good, s) = (ends(240.0), || Some(Trip::Limited(Some(NOW + 60_000.0))));
        let d = at(s(), &good, NOW);
        assert_eq!((d.look, d.face), (Look::Wait, Face::Count(60)));
        assert_eq!(d.title, "Rate limited: too many requests to the trade site. Wait 60s.");
        assert!(d.is_disabled());
        assert_eq!(at(s(), &good, NOW + 1500.0).face, Face::Count(59));
        assert_eq!(at(s(), &good, NOW + 59_999.0).face, Face::Count(1));
        assert_eq!(at(s(), &good, NOW + 60_000.0).look, Look::Idle);
        let d = at(Some(Trip::Limited(None)), &good, NOW);
        assert_eq!((d.look, d.face, d.is_disabled()), (Look::Wait, Face::Hourglass, false));
    }
    #[test]
    fn the_clock_wakes_only_for_a_change() {
        let next = |trip: Option<Trip>, end: Option<f64>| next_change([(trip.as_ref(), end)], NOW);
        assert_eq!(next_change([], NOW), None);
        assert_eq!(next(Some(Trip::InDemand), None), None);
        assert_eq!(next(Some(Trip::Limited(Some(NOW + 2500.0))), None), Some(NOW + 500.0));
        assert_eq!(next(Some(Trip::Limited(Some(NOW + 3000.0))), None), Some(NOW + 1000.0));
        assert_eq!(next(Some(Trip::Travelling(NOW - 1000.0)), None), Some(NOW + 4000.0));
        assert_eq!(next(None, Some(NOW + 240_000.0)), Some(NOW + 230_001.0));
        assert_eq!(next(None, Some(NOW - 1000.0)), None);
    }
}
