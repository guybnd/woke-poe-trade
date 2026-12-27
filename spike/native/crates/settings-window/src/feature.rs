//! What Settings knows and does: it works with no window open, and holds no copy
//! of the settings that it would ever save. A change goes in as what it was before
//! and after, and only the difference is made in the settings as they are by then.
use serde_json::{Value, json};
use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;
use woke_core::GameData;
use woke_feature::facts::Facts;
use woke_feature::{Cx, Feature, Lane, Played, topics};
use woke_net::prices::units::PriceUnit;
use woke_net::trade::leagues::{League, Leagues};
use woke_options::Docs;
use woke_settings::Game;
use woke_settings::merge::merge;

pub const KIND: &str = "settings";
/// Asked here, not of the app: the mods rated in Map mods that aren't in the game's lists any more.
pub const MAP_MODS_GONE: &str = "map-mods-gone";
/// How often what is measured is asked again, while its page is open.
const AGAIN: Duration = Duration::from_secs(3);
const LIVE: [&str; 2] = ["perf-stats", "app-log"];
/// What a page can ask that changes the app's own switches.
const SWITCHES: [&str; 6] = ["setup-prefs-set", "personal-set", "experimental-set", "poe2-stash-sync-set", "poe2-sync-exclusions", "stash-sign-out"];

pub struct Shown {
    pub poe2: bool,
    pub docs: Docs,
    /// What a player picked in a window of Windows, and for which asking. None: nothing.
    pub picked: Option<(u32, Option<String>)>,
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
    /// The same with the answer kept under a name of its own, as setup asks it for both games.
    As(&'static str, &'static str, Value),
    /// Setup: the leagues of one game, and the one to start in picked there.
    Leagues(bool),
    /// "Report an issue" as it's filled in: built, or opened on GitHub too. `facts.report` has the answer.
    Report { nth: u32, form: Value, open: bool },
    /// Setup is through, for that game.
    Finish(bool),
    /// Whether something is at that path.
    Path(String),
    /// A window of Windows for a path, by the name the app has for it.
    Browse(u32, &'static str, Value),
    /// Puts a tool among the settings, switched on and out of sight.
    Add(String),
    Open(String, Value),
    Link(String),
}

#[derive(Default)]
pub struct Options { docs: Docs, facts: Value, page: Vec<(&'static str, Value)>, shown: bool, picked: Option<(u32, Option<String>)>, note: Option<(u32, String)>, notes: u32, poe2: bool }

pub const GAMES: [&str; 2] = ["poe1", "poe2"];
/// Every line of What's new in that game.
fn news(poe2: bool) -> Value { Facts::of(if poe2 { Game::Poe2 } else { Game::Poe1 }).news.iter().map(|n| n.id.as_str()).collect() }
/// Only the first time is a first run: then the welcome is due, and nothing is news.
fn finish(now: &mut Value, news: &Value) {
    if !now["woke"].is_object() { now["woke"] = json!({ "setupDone": false, "version": VERSION, "off": [] }) }
    let woke = &mut now["woke"];
    if woke["setupDone"] != true && woke["welcome"].is_null() {
        woke["welcome"] = json!({ "due": true, "labelOpens": 3 });
        if news.is_array() { woke["seenNews"] = news.clone() }
    }
    woke["setupDone"] = true.into();
    if woke["version"].is_null() { woke["version"] = VERSION.into() }
}
/// The shape of today's settings (modules.ts WOKE_CONFIG_VERSION).
const VERSION: u32 = 5;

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
    json!({ "text": text, "url": t("url"), "install": t("kind") == "downloaded" && r["blocked"] != true, "downloaded": t("kind") == "downloaded", "checking": false })
}

/// The updater's state in one line (update-check.ts, `hostLine`).
fn updater_line(i: &Value, facts: &Value) -> Value {
    let v = i["version"].as_str().unwrap_or("");
    let (text, releases, install) = match i["state"].as_str().unwrap_or("") {
        "checking-for-update" => ("Checking…".into(), false, false),
        "update-not-available" => (format!("Up to date · checked {}", crate::says::ago(&i["checkedAt"], facts)), false, false),
        "error" => ("Couldn't check for updates".into(), true, false),
        "update-available" if i["noDownloadReason"].is_string() => (format!("{v} available"), true, false),
        "update-available" => (i["progress"].as_f64().map_or(format!("Downloading {v}"), |p| format!("Downloading {v} · {:.0}%", p * 100.)), false, false),
        "update-downloaded" if i["blocked"] == true => (format!("{v} waits"), false, false),
        "update-downloaded" => (format!("{v} ready"), false, true),
        _ => return Value::Null,
    };
    json!({ "text": text, "url": if releases { RELEASES } else { "" }, "install": install })
}
/// The updater's own word, until the player asks for a check; an update it found since is newer than that answer,
/// but one the answer already has is said better there.
fn own_word(facts: &Value) -> bool {
    let found = matches!(facts["updater"]["state"].as_str(), Some("update-available" | "update-downloaded"));
    facts["update"]["checking"] != true && (found && facts["update"]["downloaded"] != true || facts["update"]["text"].is_null())
}
const RELEASES: &str = "https://github.com/guybnd/woke-poe-trade/releases/latest";

impl Options {
    pub fn new() -> Options { Options { facts: json!({ "asked": {}, "asking": {} }), ..Options::default() } }
    fn read(&mut self, cx: &mut Cx<Self>) {
        self.docs.settings = cx.settings();
        self.poe2 = cx.played().poe2();
        self.facts["leagues"] = json!(woke_choices::league(&self.docs.settings, self.poe2).list);
        self.facts["news"] = news(self.poe2);
        let r = cx.prices().rates(woke_choices::unit(&self.docs.settings, self.poe2));
        let (unit, per) = match r.pick { PriceUnit::Divine => ("div", Some(1.)), PriceUnit::Exalt => ("ex", r.divine.zip(r.exalt).map(|(d, e)| d / e)), PriceUnit::Chaos => ("c", r.divine) };
        (self.facts["unit"], self.facts["perDiv"]) = (json!(unit), json!(per));
        cx.changed();
    }
    fn say(&mut self, what: String) { self.notes += 1; self.note = Some((self.notes, what)) }
    /// Asks what the app answers by itself. `said`: the player clicked it, and hears when it fails.
    fn ask(&mut self, op: &'static str, args: Value, said: bool, cx: &mut Cx<Self>) {
        // Read as the app starts, and again only when asked to.
        if op == "leagues" { if said || self.facts["leagues"].as_array().is_none_or(Vec::is_empty) { self.leagues(self.poe2, said, cx) } return }
        if op == MAP_MODS_GONE { return self.map_mods_gone(cx) }
        self.facts["asking"][op] = true.into();
        if op == "update-check" { self.facts["update"]["checking"] = true.into() }
        cx.changed();
        let lane = if SWITCHES.contains(&op) { Lane::Files } else { Lane::Aside };
        cx.ask_later(lane, op, args, move |answer, me, cx| me.answered(op, answer, said, cx));
    }
    fn map_mods_gone(&mut self, cx: &mut Cx<Self>) {
        let rated: HashSet<String> = cx.tool("woke-map-mods")["profiles"].as_array().into_iter().flatten().filter_map(|p| p["ratings"].as_object()).flat_map(|r| r.keys().cloned()).collect();
        if rated.is_empty() || self.poe2 { return }
        let root = cx.data_root();
        cx.later(Lane::Aside, move || {
            let game = GameData::load(&root, woke_core::Game::Poe1).map_err(|e| e.to_string())?;
            let mut gone = rated;
            for s in game.stats("", &[]) { for m in &s.matchers { gone.remove(&m.string); } }
            Ok::<_, String>(gone)
        }, |gone, me, cx| {
            match gone { Ok(g) => me.facts["asked"][MAP_MODS_GONE] = json!(g), Err(e) => cx.log(&format!("settings: the game's mods: {e}")) }
            cx.changed();
        });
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
                if SWITCHES.contains(&op) { self.ask("setup-prefs", Value::Null, false, cx) }
                return
            }
        };
        if let Some(e) = failed { cx.log(&format!("settings: {op}: {e}")) }
        match op {
            "setup-prefs" | "setup-prefs-set" => self.docs.app = Arc::new(v),
            "looks" => self.docs.looks = Arc::new(v),
            "updater" => self.facts["updater"] = v,
            "hotkey-failures" => self.facts["failed"] = v["failed"].clone(),
            "game-binds" => self.facts["binds"] = v,
            "personal-flag" => { self.facts["stashForced"] = v["forced"].clone(); self.facts["signedIn"] = v["signedIn"].clone() }
            "update-check" => self.facts["update"] = update_line(&v),
            "rollback-state" | "rollback-start" | "rollback-today" | "rollback-cancel" | "rollback-undo-skip" => if v["phase"].is_string() { self.facts["rollback"] = v } else { self.ask("rollback-state", Value::Null, false, cx) },
            "stash-sign-in" | "stash-sign-out" => self.ask("stash-auth-status", json!({ "verify": true }), false, cx),
            _ => self.facts["asked"][op] = v,
        }
        if SWITCHES.contains(&op) && op != "setup-prefs-set" { self.ask("setup-prefs", Value::Null, false, cx); self.ask("personal-flag", Value::Null, false, cx) }
        if op == "personal-set" { self.ask("stash-auth-status", json!({ "verify": true }), false, cx) }
    }
    /// Reads that game's list, into the settings.
    fn leagues(&mut self, poe2: bool, said: bool, cx: &mut Cx<Self>) {
        let game = GAMES[usize::from(poe2)];
        self.facts["leaguesOf"][game] = json!({ "loading": true });
        if poe2 == self.poe2 { self.facts["leaguesLoading"] = true.into() }
        cx.changed();
        cx.ask_later(Lane::Aside, "leagues-of", json!({ "game": game }), move |a, me, cx| {
            let list = a.and_then(|t| serde_json::from_str::<Vec<League>>(&t).map_err(|e| e.to_string())).and_then(|l| if l.is_empty() { Err("no league in it".into()) } else { Ok(l) });
            if poe2 == me.poe2 { me.facts["leaguesLoading"] = false.into() }
            me.facts["leaguesOf"][game] = match &list { Ok(l) => json!({ "ids": l.iter().map(|l| &l.id).collect::<Vec<_>>() }), Err(e) => { cx.log(&format!("settings: leagues: {e}")); json!({ "failed": true }) } };
            match list {
                Ok(list) => {
                    let at = woke_base::time::now_ms() as f64;
                    cx.change(|now| {
                        let mut l = Leagues::new(poe2, woke_choices::league(now, poe2));
                        l.loaded(Ok(list.clone()), at, 0.);
                        woke_choices::keep_league(now, poe2, &l.saved);
                    });
                }
                Err(_) if said => me.say("The league list couldn't be loaded".into()),
                Err(_) => {}
            }
            me.read(cx);
        });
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
        let own = updater_line(&facts["updater"], &facts);
        if own_word(&facts) { facts["update"] = own }
        docs.facts = Arc::new(facts);
        Shown { poe2: self.poe2, docs, picked: self.picked.clone(), note: self.note.clone() }
    }
    fn start(&mut self, cx: &mut Cx<Self>) { self.read(cx) }
    fn settings(&mut self, cx: &mut Cx<Self>) { self.read(cx) }
    fn prices(&mut self, cx: &mut Cx<Self>) { self.read(cx) }
    fn played(&mut self, was: &Played, cx: &mut Cx<Self>) {
        if was.game != cx.played().game {
            let kept = json!({ "logs-poe1": self.facts["asked"]["logs-poe1"], "logs-poe2": self.facts["asked"]["logs-poe2"] });
            self.page = vec![];
            // Setup's own are for both games.
            self.facts["asked"] = kept;
            if self.shown { self.ask("game-binds", Value::Null, false, cx); self.ask("looks", Value::Null, false, cx) }
        }
        self.read(cx);
    }
    fn told(&mut self, topic: &str, data: &Value, cx: &mut Cx<Self>) {
        match topic {
            "rollback-state" => self.facts["rollback"] = data.clone(),
            "game-binds" => self.facts["binds"] = data.clone(),
            "hotkeys" => self.facts["failed"] = data["failed"].clone(),
            "updater-state" => self.facts["updater"] = data.clone(),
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
                if opened { for op in ["looks", "setup-prefs", "personal-flag", "hotkey-failures", "game-binds", "updater"] { self.ask(op, Value::Null, false, cx) } }
                for (op, args) in asks.into_iter().filter(|a| !a.0.is_empty()) { self.ask(op, args, false, cx) }
                cx.tick_in(AGAIN);
            }
            Do::Ask("update-page", _) => cx.link(self.facts["update"]["url"].as_str().filter(|u| !u.is_empty()).unwrap_or(RELEASES)),
            Do::Ask(op, args) => self.ask(op, args, true, cx),
            Do::As(name, op, args) => {
                self.facts["asking"][name] = true.into();
                cx.changed();
                cx.ask_later(Lane::Aside, op, args, move |a, me, cx| {
                    me.facts["asking"][name] = false.into();
                    me.facts["asked"][name] = a.ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null);
                    cx.changed();
                });
            }
            Do::Leagues(poe2) => self.leagues(poe2, false, cx),
            Do::Report { nth, mut form, open } => {
                let s = woke_settings::Settings::new(cx.played().game, (*self.docs.settings).clone());
                if form["includeInfo"] == true { form["info"] = json!(woke_settings::report::lines(&s)) }
                (form["names"], form["open"]) = (json!(woke_settings::report::names(&s.value)), open.into());
                cx.ask_later(Lane::Aside, "issue-report", form, move |a, me, cx| {
                    let a = a.and_then(|t| serde_json::from_str::<Value>(&t).map_err(|e| e.to_string()));
                    // Each is made on a thread of its own: one asked for before the last answer comes too late.
                    if me.facts["report"]["nth"].as_u64().is_some_and(|n| n > u64::from(nth)) { return }
                    me.facts["report"] = match a { Ok(issue) => json!({ "nth": nth, "issue": issue }), Err(e) => json!({ "nth": nth, "error": e }) };
                    cx.changed();
                });
            }
            Do::Finish(poe2) => {
                let news = news(poe2);
                cx.change(|now| finish(now, &news));
                self.read(cx);
                self.ask("setup-finish", json!({ "game": GAMES[usize::from(poe2)] }), true, cx);
            }
            Do::Path(p) => cx.ask_later(Lane::Aside, "path-stat", json!({ "path": p }), move |a, me, cx| if let Ok(a) = a {
                if !me.facts["paths"].is_object() { me.facts["paths"] = json!({}) }
                me.facts["paths"][&p] = serde_json::from_str(&a).unwrap_or_default();
                cx.changed();
            }),
            Do::Browse(n, op, args) => cx.ask_later(Lane::Aside, op, args, move |a, me, cx| {
                me.picked = Some((n, a.as_ref().ok().and_then(|a| serde_json::from_str(a).ok())));
                if let Err(e) = a { me.say(e) }
                cx.changed()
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
    use super::finish;
    #[test]
    fn only_the_first_finish_is_a_first_run() {
        let mut fresh = serde_json::json!({});
        finish(&mut fresh, &serde_json::json!(["a", "b"]));
        assert_eq!(fresh["woke"], serde_json::json!({ "setupDone": true, "version": 5, "off": [], "welcome": { "due": true, "labelOpens": 3 }, "seenNews": ["a", "b"] }));
        let had = serde_json::json!({ "woke": { "setupDone": true, "version": 5, "off": ["x"] } });
        let mut again = had.clone();
        finish(&mut again, &serde_json::json!(["a"]));
        assert_eq!(again, had);
    }
    use super::*;
    #[test]
    fn an_update_found_later_is_said() {
        let own = |state: &str, checking: bool| own_word(&json!({ "updater": { "state": state }, "update": { "text": "Up to date (2.0.1).", "checking": checking } }));
        assert!(own("update-available", false) && own("update-downloaded", false));
        assert!(!own("update-not-available", false), "the answer to the check stays");
        assert!(!own("update-downloaded", true), "nor while one runs");
        assert!(own_word(&json!({ "updater": {} })), "before any check it's the updater's");
        let line = |progress: Value| updater_line(&json!({ "state": "update-available", "version": "2.0.2", "noDownloadReason": null, "progress": progress }), &Value::Null)["text"].clone();
        assert_eq!((line(Value::Null), line(json!(0.29))), (json!("Downloading 2.0.2"), json!("Downloading 2.0.2 · 29%")));
    }
    #[test]
    fn only_what_changed_goes_out() {
        let (a, b) = (json!({ "x": 1, "y": "2", "z": 3 }), json!({ "x": 1, "y": "3" }));
        assert_eq!(patch(&a, &b), json!({ "y": "3", "z": null }));
        assert_eq!(with(a.clone(), &patch(&a, &b)), b);
    }
}
