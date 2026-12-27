//! poe.ninja's pages of a category, for what the price book lacks: how much is
//! traded, how much is listed, imbued gems, cluster jewels. Every reader of them
//! asks here: one request for all, and one pause when poe.ninja says it's too many.
use crate::client::{Client, Inner};
use crate::http::{Request, Response};
use crate::job::lock;
use crate::js::encode_uri_component;
use serde_json::{Value, json};
use std::sync::Mutex;

/// The name of the call a feature makes (`Client::overview_text`).
pub const OP: &str = "ninja-overview";
/// How long poe.ninja isn't asked for, in ms (`Client::pause_text`).
pub const PAUSED: &str = "ninja-paused";
const PAUSE_MS: f64 = 60_000.;
const MOST_MS: f64 = 3_600_000.;

/// "Too many requests": a minute, twice as long each time it's said again, an hour at most.
#[derive(Default)]
pub(crate) struct Pause(Mutex<(i32, f64)>);
impl Pause {
    /// How long until poe.ninja is asked again.
    pub fn left(&self, now: f64) -> f64 { (lock(&self.0).1 - now).max(0.) }
    /// Answers to what was asked before the pause don't make it longer.
    pub fn too_many(&self, now: f64) {
        let mut p = lock(&self.0);
        if now >= p.1 { *p = (p.0 + 1, now + (PAUSE_MS * 2f64.powi(p.0)).min(MOST_MS)) }
    }
    pub fn answered(&self, now: f64) {
        let mut p = lock(&self.0);
        if now >= p.1 { *p = (0, 0.) }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Of { /** The currency exchange: what is traded in a day. */ Exchange, /** Listed items. */ Stash }
/// PoE 1's.
pub fn path(of: Of, league: &str, kind: &str) -> String {
    let at = match of { Of::Exchange => "exchange/current", Of::Stash => "stash/current/item" };
    format!("/poe1/api/economy/{at}/overview?league={}&type={kind}", encode_uri_component(league))
}

impl Inner {
    /// Until poe.ninja is asked again after a 429 (0: it isn't paused).
    pub(crate) fn ninja_left(&self) -> f64 { self.ninja().left(self.clock.now()) }
    /// Asks poe.ninja, unless it's paused. A 429 is an error, and the pause begins.
    pub(crate) fn ask_ninja(&self, req: &Request) -> Result<Response, String> {
        let left = self.ninja_left();
        if left > 0. { return Err(format!("poe.ninja paused for {} s", (left / 1000.).ceil())) }
        let answer = self.transport.send(req)?;
        if answer.status == 429 { self.ninja().too_many(self.clock.now()); return Err("poe.ninja answered 429".into()) }
        self.ninja().answered(self.clock.now());
        Ok(answer)
    }
    /// A category's page, kept a few minutes for whoever asks next.
    pub(crate) fn overview(&self, of: Of, league: &str, kind: &str) -> Result<Response, String> {
        self.lists.get(self, &Request::get("poe.ninja", path(of, league, kind)), false).map(|a| a.1)
    }
}

impl Client {
    /// 0: it may be asked now.
    pub fn pause_text(&self) -> String { (self.0.ninja_left().ceil() as u64).to_string() }
    /// For a feature, by `cx.ask_later(Lane::Aside, "ninja-overview", { "of": "exchange" | "stash", "league", "type" })`:
    /// `{"page":..}`, `{"none":true}` when poe.ninja has no such category, or `{"wait":ms}` in a pause.
    pub fn overview_text(&self, args: &Value) -> Result<String, String> {
        let of = if args["of"] == "exchange" { Of::Exchange } else { Of::Stash };
        let got = self.0.overview(of, args["league"].as_str().unwrap_or(""), args["type"].as_str().unwrap_or(""));
        match got {
            Ok(a) if a.ok() => { let page = String::from_utf8(a.body).map_err(|e| e.to_string())?; Ok(format!("{{\"page\":{page}}}")) }
            Ok(a) if a.status == 404 => Ok(json!({ "none": true }).to_string()),
            Ok(a) => Err(format!("poe.ninja answered {}", a.status)),
            Err(e) => match self.0.ninja_left() { left if left > 0. => Ok(json!({ "wait": left }).to_string()), _ => Err(e) },
        }
    }
}
