//! What Settings knows and does: it works with no window open, and holds no copy
//! of the settings that it would ever save. A change goes in as what it was before
//! and after, and only the difference is made in the settings as they are by then.
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::Duration;
use woke_feature::{Cx, Feature, Lane, Played, topics};
use woke_net::prices::units::PriceUnit;
use woke_options::Docs;
use woke_settings::merge::merge;

pub const KIND: &str = "settings";
/// How often what is measured is asked again, while its page is open.
const AGAIN: Duration = Duration::from_secs(3);
const LIVE: [&str; 2] = ["perf-stats", "app-log"];
/// What a page can ask that changes the app's own switches.
const SWITCHES: [&str; 6] = ["setup-prefs-set", "personal-set", "experimental-set", "poe2-stash-sync-set", "poe2-sync-exclusions", "stash-sign-out"];

pub struct Shown {
    pub poe2: bool,
    pub docs: Docs,
    /// What a player picked in a window of Windows, and for which asking.
    pub picked: Option<(u32, String)>,
    /// What couldn't be done, each with a number of its own.
    pub note: Option<(u32, String)>,
}
pub enum Do {
    /// The settings before a change and after it. Undo is the same, the other way round.
    Settings { before: Arc<Value>, after: Arc<Value> },
    App { before: Arc<Value>, after: Arc<Value> },
    Looks { before: Arc<Value>, after: Arc<Value> },
    /// A page opened: what it asks. Empty: the window went.
    Page(Vec<(&'static str, Value)>),
    Ask(&'static str, Value),
    /// Whether something is at that path.
    Path(String),
    Browse(u32, Value),
    /// Puts a tool among the settings, switched on and out of sight.
    Add(String),
    Open(String, Value),
    Link(String),
}

#[derive(Default)]
pub struct Options { docs: Docs, facts: Value, page: Vec<(&'static str, Value)>, shown: bool, picked: Option<(u32, String)>, note: Option<(u32, String)>, notes: u32, poe2: bool }

/// The fields that differ; null for one that is gone.
fn patch(before: &Value, after: &Value) -> Value {
    let (b, a) = (before.as_object().cloned().unwrap_or_default(), after.as_object().cloned().unwrap_or_default());
    a.iter().filter(|(k, v)| b.get(*k) != Some(v)).map(|(k, v)| (k.clone(), v.clone())).chain(b.keys().filter(|k| !a.contains_key(*k)).map(|k| (k.clone(), Value::Null))).collect::<serde_json::Map<_, _>>().into()
}
fn with(mut to: Value, patch: &Value) -> Value {
    if !to.is_object() { to = json!({}) }
    for (k, v) in patch.as_object().into_iter().flatten() { if v.is_null() { to.as_object_mut().unwrap().shift_remove(k); } else { to[k] = v.clone() } }
    to
}
/// A check for updates in one line (update-check.ts).
fn update_line(r: &Value) -> Value {
    let t = |k: &str| r[k].as_str().unwrap_or("");
    let v = t("version");
    let text = match t("kind") {
        "up-to-date" if !t("skipped").is_empty() => format!("Up to date ({}). Skipping {}: you went back from it.", t("current"), t("skipped")),
        "up-to-date" => format!("Up to date ({}).", t("current")),
        "available" => format!("{v} available."),
        "downloading" => format!("Downloading {v}."),
        "downloaded" if r["blocked"] == true => format!("{v} is downloaded and waits while going back to the previous version."),
        "downloaded" if r["whenClosed"] == true => format!("{v} will install when Path of Exile is closed, or when you quit."),
        "downloaded" => format!("{v} will install when you quit."),
        _ => t("message").into(),
    };
    json!({ "text": text, "url": t("url"), "install": t("kind") == "downloaded" && r["blocked"] != true, "checking": false })
}

impl Options {
    pub fn new() -> Options { Options { facts: json!({ "asked": {}, "asking": {} }), ..Options::default() } }
    fn read(&mut self, cx: &mut Cx<Self>) {
        self.docs.settings = cx.settings();
        self.poe2 = cx.played().poe2();
        self.facts["leagues"] = json!(woke_choices::league(&self.docs.settings, self.poe2).list);
        let r = cx.prices().rates(woke_choices::unit(&self.docs.settings, self.poe2));
        let (unit, per) = match r.pick { PriceUnit::Divine => ("div", Some(1.)), PriceUnit::Exalt => ("ex", r.divine.zip(r.exalt).map(|(d, e)| d / e)), PriceUnit::Chaos => ("c", r.divine) };
        (self.facts["unit"], self.facts["perDiv"]) = (json!(unit), json!(per));
        cx.changed();
    }
    fn say(&mut self, what: String) { self.notes += 1; self.note = Some((self.notes, what)) }
    /// Asks what the app answers by itself. `said`: the player clicked it, and hears when it fails.
    fn ask(&mut self, op: &'static str, args: Value, said: bool, cx: &mut Cx<Self>) {
        self.facts["asking"][op] = true.into();
        if op == "leagues" { self.facts["leaguesLoading"] = true.into() }
        if op == "update-check" { self.facts["update"]["checking"] = true.into() }
        cx.changed();
        let lane = if SWITCHES.contains(&op) { Lane::Files } else { Lane::Aside };
        cx.ask_later(lane, op, args, move |answer, me, cx| me.answered(op, answer, said, cx));
    }
    fn answered(&mut self, op: &'static str, answer: Result<String, String>, said: bool, cx: &mut Cx<Self>) {
        self.facts["asking"][op] = false.into();
        cx.changed();
        let answer = answer.map(|t| serde_json::from_str::<Value>(&t).unwrap_or(Value::Null));
        let failed = answer.as_ref().err().cloned();
        let v = match (op, answer) {
            (_, Ok(v)) => v,
            ("ocr-check", Err(e)) => json!({ "ok": false, "message": e }),
            ("update-check", Err(e)) => json!({ "kind": "error", "message": e }),
            ("setup-game-logs", Err(_)) => json!([]),
            ("licences", Err(_)) => false.into(),
            // What was known before stays.
            (_, Err(e)) => {
                if said { self.say(e) }
                if op == "leagues" { self.facts["leaguesLoading"] = false.into() }
                if SWITCHES.contains(&op) { self.ask("setup-prefs", Value::Null, false, cx) }
                return
            }
        };
        if let Some(e) = failed { cx.log(&format!("settings: {op}: {e}")) }
        match op {
            "setup-prefs" | "setup-prefs-set" => self.docs.app = Arc::new(v),
            "looks" => self.docs.looks = Arc::new(v),
            "leagues" => { self.facts["leaguesLoading"] = false.into(); self.read(cx) }
            "news-ids" => self.facts["news"] = v,
            "hotkey-failures" => self.facts["failed"] = v["failed"].clone(),
            "game-binds" => self.facts["binds"] = v,
            "personal-flag" => { self.facts["stashForced"] = v["forced"].clone(); self.facts["signedIn"] = v["signedIn"].clone() }
            "update-check" => self.facts["update"] = update_line(&v),
            "rollback-state" | "rollback-start" | "rollback-cancel" | "rollback-undo-skip" => if v["phase"].is_string() { self.facts["rollback"] = v } else { self.ask("rollback-state", Value::Null, false, cx) },
            "stash-sign-in" | "stash-sign-out" => self.ask("stash-auth-status", json!({ "verify": true }), false, cx),
            _ => self.facts["asked"][op] = v,
        }
        if SWITCHES.contains(&op) && op != "setup-prefs-set" { self.ask("setup-prefs", Value::Null, false, cx); self.ask("personal-flag", Value::Null, false, cx) }
        if op == "personal-set" { self.ask("stash-auth-status", json!({ "verify": true }), false, cx) }
    }
    /// The app's own switches: most in one go, the stash reader's each by its own call, which starts and stops it too.
    fn app(&mut self, change: Value, cx: &mut Cx<Self>) {
        self.docs.app = Arc::new(with((*self.docs.app).clone(), &change));
        cx.changed();
        let mut rest = change;
        let mut take = |k: &str| rest.as_object_mut().and_then(|o| o.shift_remove(k));
        let (reader, sync, out, open) = (take("stashReader"), take("poe2StashSync"), take("poe2StashExclude"), take("experimental"));
        if let Some(v) = reader { self.ask("personal-set", json!({ "on": v == true }), true, cx) }
        if let Some(v) = sync { self.ask("poe2-stash-sync-set", json!({ "on": v == true }), true, cx) }
        if let Some(v) = out { self.ask("poe2-sync-exclusions", json!({ "exclude": if v.is_array() { v } else { json!([]) } }), true, cx) }
        if let Some(v) = open { self.ask("experimental-set", json!({ "unlocked": v == true }), true, cx) }
        if rest.as_object().is_some_and(|o| !o.is_empty()) { self.ask("setup-prefs-set", rest, true, cx) }
    }
}

impl Feature for Options {
    const KINDS: &'static [&'static str] = &[KIND];
    type State = Shown;
    type Do = Do;

    fn state(&self) -> Shown {
        let mut docs = self.docs.clone();
        let mut facts = self.facts.clone();
        facts["now"] = woke_base::time::now_ms().into();
        docs.facts = Arc::new(facts);
        Shown { poe2: self.poe2, docs, picked: self.picked.clone(), note: self.note.clone() }
    }
    fn start(&mut self, cx: &mut Cx<Self>) { self.read(cx) }
    fn settings(&mut self, cx: &mut Cx<Self>) { self.read(cx) }
    fn prices(&mut self, cx: &mut Cx<Self>) { self.read(cx) }
    fn played(&mut self, was: &Played, cx: &mut Cx<Self>) {
        if was.game != cx.played().game {
            (self.facts["asked"], self.page) = (json!({}), vec![]);
            if self.shown { self.ask("game-binds", Value::Null, false, cx); self.ask("looks", Value::Null, false, cx) }
        }
        self.read(cx);
    }
    fn told(&mut self, topic: &str, data: &Value, cx: &mut Cx<Self>) {
        match topic {
            "rollback-state" => self.facts["rollback"] = data.clone(),
            "game-binds" => self.facts["binds"] = data.clone(),
            "hotkeys-failed" => self.facts["failed"] = data.clone(),
            "update" => self.facts["update"] = data.clone(),
            "looks" => self.docs.looks = Arc::new(data.clone()),
            topics::DATA => {}
            _ => return,
        }
        cx.changed();
    }
    fn tick(&mut self, cx: &mut Cx<Self>) {
        let live: Vec<_> = self.page.iter().filter(|a| LIVE.contains(&a.0)).cloned().collect();
        if live.is_empty() { return }
        for (op, args) in live { if self.facts["asking"][op] != true { self.ask(op, args, false, cx) } }
        cx.tick_in(AGAIN);
    }
    fn act(&mut self, what: Do, cx: &mut Cx<Self>) {
        match what {
            Do::Settings { before, after } => { cx.change(|now| *now = merge(&before, &after, now)); self.read(cx) }
            Do::App { before, after } => self.app(patch(&before, &after), cx),
            Do::Looks { before, after } => {
                let change = patch(&before, &after);
                self.docs.looks = Arc::new(with((*self.docs.looks).clone(), &change));
                self.ask("looks-set", change, true, cx);
            }
            Do::Page(asks) => {
                let opened = !self.shown && !asks.is_empty();
                self.shown = opened || self.shown && !asks.is_empty();
                self.page = asks.clone();
                if opened { for op in ["looks", "setup-prefs", "personal-flag", "hotkey-failures", "game-binds", "news-ids"] { self.ask(op, Value::Null, false, cx) } }
                for (op, args) in asks.into_iter().filter(|a| !a.0.is_empty()) { self.ask(op, args, false, cx) }
                cx.tick_in(AGAIN);
            }
            Do::Ask("update-page", _) => if let Some(u) = self.facts["update"]["url"].as_str() { cx.link(u) },
            Do::Ask(op, args) => self.ask(op, args, true, cx),
            Do::Path(p) => cx.ask_later(Lane::Aside, "path-stat", json!({ "path": p }), move |a, me, cx| if let Ok(a) = a {
                if !me.facts["paths"].is_object() { me.facts["paths"] = json!({}) }
                me.facts["paths"][&p] = serde_json::from_str(&a).unwrap_or_default();
                cx.changed();
            }),
            Do::Browse(n, args) => cx.ask_later(Lane::Aside, "browse-path", args, move |a, me, cx| match a {
                Ok(a) => if let Ok(Value::String(p)) = serde_json::from_str(&a) { me.picked = Some((n, p)); cx.changed() },
                Err(e) => { me.say(e); cx.changed() }
            }),
            Do::Add(kind) => {
                let game = cx.played().game;
                cx.change(|now| {
                    let mut s = woke_settings::Settings::new(game, now.take());
                    s.switch_on(&kind);
                    // One placed meanwhile stays as it is.
                    if !s.value["widgets"].as_array().into_iter().flatten().any(|w| w["wmType"] == *kind) {
                        let id = s.place(&kind);
                        if let Some(w) = s.widget_by_id(id) { w["wmWants"] = "hide".into() }
                    }
                    *now = s.value;
                });
                self.read(cx);
            }
            Do::Open(kind, to) => cx.open(&kind, to),
            Do::Link(url) => cx.link(&url),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_what_changed_goes_out() {
        let (a, b) = (json!({ "x": 1, "y": "2", "z": 3 }), json!({ "x": 1, "y": "3" }));
        assert_eq!(patch(&a, &b), json!({ "y": "3", "z": null }));
        assert_eq!(with(a.clone(), &patch(&a, &b)), b);
    }
}
