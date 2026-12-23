//! Undo, redo and the History of your changes (timeline.ts, history-file.ts).
//! Settings are kept as saved JSON, so a step restores exactly what was there.

use crate::edits::{Edit, What};
use crate::js;
use crate::json::{keys, of, same, same_or_none, tidy};
use crate::names::{describe_edit, rule_label, tier_label};
use crate::presets::Presets;
use crate::style::{Patch, num};
use crate::tuning::Game;
use serde::Serialize;
use serde_json::{Map, Value, json};
use std::collections::{HashMap, HashSet};

pub const SIZE: usize = 50;
pub const MAX_CHARS: usize = 500_000;
pub const MERGE_MS: f64 = 5000.0;
/// What a step can hold.
pub const PARTS: [&str; 5] = ["edits", "rules", "presets", "moves", "locks"];
/// Some of the parts, by name.
pub type Part = Map<String, Value>;

/// All five parts of a saved config, for `observe`.
pub fn settings(config: &Value) -> Part {
    let part = |k: &str| {
        let v = if matches!(k, "moves" | "locks") { &config["priceTiers"][k] } else { &config[k] };
        match v {
            Value::Null if k == "presets" => json!({}),
            Value::Null => json!([]),
            v => v.clone(),
        }
    };
    PARTS.iter().map(|k| (k.to_string(), part(k))).collect()
}
/// Puts a step's parts back on a saved config.
pub fn put(config: &mut Value, part: &Part) {
    let now = settings(config);
    for (k, v) in part {
        let v = in_order_of(now.get(k).unwrap_or(&Value::Null), v.clone());
        if matches!(k.as_str(), "moves" | "locks") {
            if !config["priceTiers"].is_object() {
                config["priceTiers"] = json!({});
            }
            config["priceTiers"][k.as_str()] = v;
        } else {
            config[k.as_str()] = v;
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Step {
    /// Milliseconds since 1970.
    #[serde(serialize_with = "num")]
    pub ts: f64,
    pub label: String,
    pub before: Part,
    pub after: Part,
}
/// The steps, and how many of them are in effect.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub struct Timeline {
    pub steps: Vec<Step>,
    pub at: usize,
}

pub fn changed_parts(before: &Part, after: &Part) -> Vec<&'static str> {
    PARTS.into_iter().filter(|k| !same_or_none(before.get(*k), after.get(*k))).collect()
}
fn pick(s: &Part, parts: &[&str]) -> Part {
    parts.iter().filter_map(|k| Some((k.to_string(), tidy(s.get(*k)?.clone())))).collect()
}
fn fits(s: &Part, part: &Part) -> bool {
    part.iter().all(|(k, v)| s.get(k).is_some_and(|x| same(x, v)))
}
/// `v` with its fields in `order`'s order.
pub fn in_order_of(order: &Value, v: Value) -> Value {
    let Some(order) = order.as_object() else { return v };
    match v {
        Value::Object(mut v) => {
            let names: Vec<String> = order.keys().filter(|k| v.contains_key(*k)).chain(v.keys().filter(|k| !order.contains_key(*k))).cloned().collect();
            let mut out = Map::new();
            for k in names {
                let x = v.get_mut(&k).map(Value::take).unwrap_or_default();
                let x = in_order_of(order.get(&k).unwrap_or(&Value::Null), x);
                out.insert(k, x);
            }
            Value::Object(out)
        }
        v => v,
    }
}
/// Where two settings differ, when they differ in numbers only.
fn number_paths(a: Option<&Value>, b: Option<&Value>, path: &str, out: &mut Vec<String>) -> bool {
    if same_or_none(a, b) {
        return true;
    }
    match (a, b) {
        (Some(Value::Number(_)), Some(Value::Number(_))) => {
            out.push(path.to_string());
            true
        }
        (Some(Value::Object(a)), Some(Value::Object(b))) => keys(a, b).all(|k| number_paths(a.get(k), b.get(k), &format!("{path}.{k}"), out)),
        (Some(Value::Array(a)), Some(Value::Array(b))) if a.len() == b.len() => a.iter().zip(b).enumerate().all(|(i, (a, b))| number_paths(Some(a), Some(b), &format!("{path}.{i}"), out)),
        _ => false,
    }
}
fn numbers_changed(a: &Part, b: &Part) -> Option<Vec<String>> {
    let mut out = vec![];
    if !number_paths(a.get("presets"), b.get("presets"), "", &mut out) || out.is_empty() {
        return None;
    }
    out.sort();
    Some(out)
}

impl Timeline {
    /// A saved timeline; a damaged one starts over.
    pub fn read(v: &Value) -> Timeline {
        let Some(list) = v["steps"].as_array() else { return Timeline::default() };
        let mut steps = vec![];
        for s in list {
            let (Some(ts), Some(label), Some(before), Some(after)) = (s["ts"].as_f64(), s["label"].as_str(), s["before"].as_object(), s["after"].as_object()) else { continue };
            if !good(before) || !good(after) {
                return Timeline::default();
            }
            steps.push(Step { ts, label: label.to_string(), before: before.clone(), after: after.clone() });
        }
        let at = v["at"].as_f64().map_or(steps.len(), |n| js::round(n).clamp(0.0, steps.len() as f64) as usize);
        Timeline { steps, at }
    }
    pub fn can_undo(&self) -> bool {
        self.at > 0
    }
    pub fn can_redo(&self) -> bool {
        self.at < self.steps.len()
    }
    /// Takes in a change: a new step, an undo or redo seen as one, or a quick
    /// burst on the same number, which grows the last step.
    pub fn observe(&mut self, before: &Part, after: &Part, label: &str, now: f64) {
        let parts = changed_parts(before, after);
        if parts.is_empty() {
            return;
        }
        let covers = |s: &Step| parts.iter().all(|k| s.before.contains_key(*k));
        if self.at > 0 {
            let s = &self.steps[self.at - 1];
            if covers(s) && fits(after, &s.before) && fits(before, &s.after) {
                self.at -= 1;
                return;
            }
        }
        if let Some(s) = self.steps.get(self.at)
            && covers(s)
            && fits(after, &s.after)
            && fits(before, &s.before)
        {
            self.at += 1;
            return;
        }
        if self.at > 0 && self.at == self.steps.len() && parts == ["presets"] {
            let s = &mut self.steps[self.at - 1];
            let burst = (0.0..MERGE_MS).contains(&(now - s.ts)) && s.before.len() == 1 && s.before.contains_key("presets") && fits(before, &s.after);
            if burst && numbers_changed(&s.before, &s.after).is_some_and(|was| numbers_changed(before, after) == Some(was)) {
                s.ts = now;
                s.label = label.to_string();
                s.after = pick(after, &parts);
                return;
            }
        }
        self.steps.truncate(self.at);
        self.steps.push(Step { ts: now, label: label.to_string(), before: pick(before, &parts), after: pick(after, &parts) });
        let sizes: Vec<usize> = self.steps.iter().map(|s| serde_json::to_string(s).map_or(0, |t| js::len(&t)) + 1).collect();
        let mut first = sizes.len().saturating_sub(SIZE);
        let mut total = 1 + sizes[first..].iter().sum::<usize>();
        while sizes.len() - first > 1 && total > MAX_CHARS {
            total -= sizes[first];
            first += 1;
        }
        self.steps.drain(..first);
        self.at = self.steps.len();
    }
    /// The parts to put back to stand at step `at`.
    pub fn settings_at(&self, at: usize) -> Part {
        let mut out = Part::new();
        for i in (at..self.at).rev() {
            out.extend(self.steps[i].before.clone());
        }
        for s in self.steps.iter().take(at).skip(self.at) {
            out.extend(s.after.clone());
        }
        out
    }
}
fn good(p: &Part) -> bool {
    let all = |k: &str, ok: &dyn Fn(&Value) -> bool| p.get(k).is_none_or(|v| v.as_array().is_some_and(|l| l.iter().all(ok)));
    all("edits", &|e| Edit::read(e).is_some())
        && all("rules", &|r| r["id"].is_number() && r["conditions"].is_array() && Patch::read(&r["patch"]).is_some())
        && all("moves", &|m| m["type"].is_string() && m["base"].is_string())
        && all("locks", &|k| k.is_string())
        && p.get("presets").is_none_or(|v| v.is_object() || v.is_array())
}

fn without(v: &Value, k: &str) -> Value {
    let mut v = v.clone();
    if let Some(m) = v.as_object_mut() {
        m.shift_remove(k);
    }
    v
}
/// A step that only changed how price moves are handled.
pub fn only_price_mode(s: &Step) -> bool {
    let modeless = |p: &Value| {
        let mut p = p.clone();
        if let Some(c) = p.get_mut("currency") {
            *c = without(c, "review");
        }
        p
    };
    match (s.before.get("presets"), s.after.get("presets")) {
        (Some(b), Some(a)) if s.before.len() == 1 => !same(b, a) && same(&modeless(b), &modeless(a)),
        _ => false,
    }
}

// ---- the file it's kept in ----

/// The saved document's name for a profile (in "loot-filter").
pub fn doc_key(profile: u64) -> String {
    if profile <= 1 { "history".to_string() } else { format!("history-{profile}") }
}
/// Save points, the odd ones dropped.
pub fn read_saves(v: &Value) -> Vec<Value> {
    let every = |v: &Value, ok: &dyn Fn(&Value) -> bool| v.as_array().is_some_and(|l| l.iter().all(ok));
    let ok = |s: &Value| {
        s["ts"].is_number() && s["label"].is_string() && every(&s["edits"], &|e| Edit::read(e).is_some()) && every(&s["moves"], &|m| m["type"].is_string() && m["base"].is_string())
    };
    v.as_array().into_iter().flatten().filter(|s| ok(s)).cloned().collect()
}

// ---- a step in words ----

/// How a rule looks before your changes, by its group and tier.
pub type LookOf<'a> = &'a dyn Fn(&str, &str) -> Patch;

fn look_value(key: &str, v: Option<&Value>) -> String {
    let word = |v: &Value| match (v.as_str(), v.as_f64()) {
        (Some(s), _) => s.to_string(),
        (None, Some(n)) => js::num(n).to_string(),
        _ => "undefined".to_string(),
    };
    let Some(v) = v.filter(|v| !v.is_null()) else { return "none".to_string() };
    match key {
        "fontSize" => word(v),
        "sound" => format!("sound {}", word(&v["id"])),
        "effect" => word(&v["color"]),
        "icon" => format!("{} {}", word(&v["color"]), word(&v["shape"])),
        _ => v.as_array().into_iter().flatten().take(3).map(word).collect::<Vec<_>>().join(" "),
    }
}
/// What a look changes: "font size 32 → 40, beam none → Red".
pub fn describe_patch(patch: &Value, was: &Value) -> String {
    let name = |k: &str| match k {
        "fontSize" => "font size",
        "effect" => "beam",
        "icon" => "map icon",
        "text" => "text colour",
        "border" => "border",
        "background" => "background",
        _ => "sound",
    };
    let mut out = vec![];
    for (k, v) in patch.as_object().into_iter().flatten() {
        let old = was.get(k.as_str());
        if !same_or_none(Some(v), old) {
            out.push(format!("{} {} → {}", name(k), look_value(k, old), look_value(k, Some(v))));
        }
    }
    out.join(", ")
}
fn edit_words(prev: Option<&Value>, next: &Value, look_of: LookOf) -> String {
    let Some(e) = Edit::read(next) else { return "Changed settings".to_string() };
    if let What::Style { tier, .. } = &e.what {
        let mut was = json!({ "fontSize": 32, "text": [200, 200, 200, 255], "background": [0, 0, 0, 240] });
        let base = of(&look_of(&e.rule, tier));
        let mine = prev.filter(|p| p["kind"] == "style").map(|p| &p["patch"]);
        for (k, x) in [Some(&base), mine].into_iter().flatten().filter_map(Value::as_object).flatten() {
            was[k.as_str()] = x.clone();
        }
        let what = describe_patch(&next["patch"], &was);
        if !what.is_empty() {
            return format!("{}: {what}", rule_label(&e.rule, tier));
        }
    }
    describe_edit(&e)
}
fn list_of(items: &[String]) -> String {
    match items.len() {
        0..=2 => items.join(" and "),
        n => format!("{} and {} more", items[..2].join(", "), n - 2),
    }
}
fn list<'a>(p: &'a Part, k: &str) -> &'a [Value] {
    p.get(k).and_then(Value::as_array).map_or(&[], |l| l)
}
fn text(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}
/// The entry with the same id.
fn twin<'a>(l: &'a [Value], x: &Value) -> Option<&'a Value> {
    l.iter().rev().find(|y| same(&y["id"], &x["id"]))
}

/// A step in words. `game`: whose defaults a missing setting has.
pub fn describe(before: &Part, after: &Part, game: Game, look_of: LookOf) -> String {
    let differ = |k: &str| match (before.get(k), after.get(k)) {
        (None, None) => false,
        (Some(a), Some(b)) => !same(a, b),
        // A saved step holds only the parts it changed.
        (a, b) => a.or(b).is_some_and(|v| v.as_array().is_none_or(|l| !l.is_empty())),
    };
    let mut parts: Vec<String> = vec![];
    if differ("edits") {
        let (b, a) = (list(before, "edits"), list(after, "edits"));
        let changed: Vec<String> = a.iter().filter(|e| !same_or_none(twin(b, e), Some(*e))).map(|e| edit_words(twin(b, e), e, look_of)).collect();
        let gone: Vec<String> = b.iter().filter(|e| twin(a, e).is_none()).filter_map(Edit::read).map(|e| describe_edit(&e)).collect();
        parts.push(match (changed.len(), gone.len()) {
            (0, 1) => format!("Took back: {}", gone[0]),
            (0, _) => format!("Took back {}", list_of(&gone)),
            (_, 0) => list_of(&changed),
            _ => format!("{}; took back {}", list_of(&changed), list_of(&gone)),
        });
    }
    if differ("moves") {
        let (b, a) = (list(before, "moves"), list(after, "moves"));
        let key = |m: &Value| (text(&m["type"]).to_string(), text(&m["base"]).to_string());
        let was: HashMap<(String, String), &str> = b.iter().map(|m| (key(m), text(&m["to"]))).collect();
        let has: HashSet<(String, String)> = a.iter().map(key).collect();
        let mut added = vec![];
        for m in a.iter().filter(|m| was.get(&key(m)).copied() != Some(text(&m["to"]))) {
            added.push(format!("{} {} → {}", text(&m["base"]), tier_label(text(&m["from"])), tier_label(text(&m["to"]))));
        }
        let gone: Vec<String> = b.iter().filter(|m| !has.contains(&key(m))).map(|m| text(&m["base"]).to_string()).collect();
        parts.push(if a.is_empty() {
            "Back to NeverSink's tiers".to_string()
        } else if !added.is_empty() {
            format!("Prices moved {}{}", list_of(&added), if gone.is_empty() { String::new() } else { format!("; put back {}", list_of(&gone)) })
        } else if !gone.is_empty() {
            format!("Prices put back {}", list_of(&gone))
        } else {
            "Price moves changed".to_string()
        });
    }
    if differ("rules") {
        let (b, a) = (list(before, "rules"), list(after, "rules"));
        let added: Vec<&Value> = a.iter().filter(|r| twin(b, r).is_none()).collect();
        let gone: Vec<&Value> = b.iter().filter(|r| twin(a, r).is_none()).collect();
        parts.push(match (&added[..], &gone[..]) {
            ([one], []) => format!("New rule: {}", text(&one["name"])),
            ([], [one]) => format!("Deleted rule: {}", text(&one["name"])),
            _ => match a.iter().find(|r| twin(b, r).is_some_and(|x| !same(x, r))) {
                Some(r) => format!("Changed rule: {}", text(&r["name"])),
                None => "Changed your rules".to_string(),
            },
        });
    }
    if differ("presets") {
        let none = json!({});
        let defaults = of(&Presets::read(&Value::Null, game, false));
        let (b, a) = (before.get("presets").unwrap_or(&none), after.get("presets").unwrap_or(&none));
        let was = |k: &str| b.get(k).filter(|v| !v.is_null()).or_else(|| defaults.get(k)).cloned().unwrap_or_default();
        let key = a.as_object().into_iter().flatten().find(|(k, v)| !same(&was(k), v)).map(|(k, _)| k.as_str());
        parts.push(match key {
            None => "Changed presets".to_string(),
            Some(k) => {
                let old = was(k);
                let say = |on: &str, changed: &str, off: &str| if a[k]["on"] != true { off.to_string() } else if old["on"] == true { changed.to_string() } else { on.to_string() };
                match k {
                    "weights" => say("Rare weights on", "Changed rare weights", "Rare weights off"),
                    "currency" => say("Currency weights on", item_step(&old, &a[k]).as_deref().unwrap_or("Changed currency weights"), "Currency weights off"),
                    "gear" => say("Gear table on", "Changed the Gear table", "Gear back to NeverSink"),
                    _ => format!("Preset: {} {}", preset_name(k), say("on", "changed", "off")),
                }
            }
        });
    }
    if differ("locks") && parts.is_empty() {
        let (b, a) = (list(before, "locks"), list(after, "locks"));
        let only = |l: &[Value], not: &[Value]| l.iter().filter(|k| !not.contains(k)).map(|k| text(k).rsplit('|').next().unwrap_or("").to_string()).collect::<Vec<String>>();
        let kept = only(a, b);
        parts.push(match kept.len() {
            0 => format!("Let prices move {} again", list_of(&only(b, a))),
            n => format!("Kept {} where {}", list_of(&kept), if n == 1 { "it is" } else { "they are" }),
        });
    }
    if parts.is_empty() { "Changed settings".to_string() } else { parts.join("; ") }
}

fn item_step(before: &Value, after: &Value) -> Option<String> {
    if !same_or_none(before.get("review"), after.get("review")) && same(&without(before, "review"), &without(after, "review")) {
        let mode = match &after["review"] {
            Value::String(s) if s == "drops" => "Ask about drops",
            Value::Null | Value::Bool(false) => "Automatic",
            _ => "Ask about every move",
        };
        return Some(format!("Price moves: {mode}"));
    }
    if !same(&without(before, "items"), &without(after, "items")) {
        return None;
    }
    let none = Map::new();
    let (a, b) = (before["items"].as_object().unwrap_or(&none), after["items"].as_object().unwrap_or(&none));
    let names: Vec<&String> = keys(a, b).filter(|n| !same_or_none(a.get(*n), b.get(*n))).collect();
    let [n] = names[..] else { return None };
    let mode = |e: Option<&Value>| {
        let e = e?;
        let step = e["step"].as_f64();
        if step == Some(0.0) {
            Some("Always hide")
        } else if step.is_some_and(|s| s > 0.0) || (step.is_none() && e["supply"].as_f64() == Some(1.0)) {
            Some("Always show")
        } else {
            (e["priced"] == true).then_some("By price")
        }
    };
    let now = mode(b.get(n));
    Some(if now != mode(a.get(n)) { format!("{n}: {}", now.unwrap_or("Show it back to its default")) } else { format!("{n}: changed its own settings") })
}
pub fn preset_name(k: &str) -> &str {
    match k {
        "cheapCurrency" => "hide cheap currency",
        "chaosRecipe" => "chaos recipe",
        "quiet" => "quiet mode",
        "bigger" => "bigger labels",
        "colourBlind" => "colour-blind colours",
        "sixSockets" => "6-socket items",
        "dust" => "dust uniques",
        "hideGear" => "hide white and blue gear",
        "cheapCards" => "hide cheap cards",
        "lowMaps" => "hide low maps",
        "hideFlasks" => "hide flasks",
        "cheapUniques" => "hide cheap uniques",
        "chancing" => "chancing bases",
        "cheapSplinters" => "hide cheap splinters",
        "msBoots" => "movement speed boots",
        "clusterPrices" => "cluster jewel prices",
        "hideRgb" => "hide R-G-B items",
        "vendorQuality" => "quality gems and flasks",
        "volume" => "drop sound volume",
        "beams" => "fewer beams",
        "weapons" => "weapons for your build",
        "look" => "label look",
        "lowTiers" => "hide low item tiers",
        k => k,
    }
}
