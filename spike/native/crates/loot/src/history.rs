//! Undo, redo and the History of your changes (timeline.ts, history-file.ts).
//! Settings are kept as saved JSON, so a step restores exactly what was there.

use crate::edits::{Edit, What};
use crate::js;
use crate::json::{keys, of, same, same_or_none, tidy};
use crate::names::{describe_edit, rule_label};
use crate::presets::{Presets, migrated};
use crate::style::{Patch, num};
use crate::tuning::Game;
use serde::Serialize;
use serde_json::{Map, Value, json};

pub const SIZE: usize = 50;
pub const MAX_CHARS: usize = 500_000;
pub const MERGE_MS: f64 = 5000.0;
/// How many saves are kept, at most.
pub const SAVES: usize = 20;
/// What a step can hold.
pub const PARTS: [&str; 3] = ["edits", "rules", "presets"];
/// Some of the parts, by name.
pub type Part = Map<String, Value>;

/// All the parts of a saved config, for `observe`.
pub fn settings(config: &Value) -> Part {
    let part = |k: &str| match &config[k] {
        Value::Null if k == "presets" => json!({}),
        Value::Null => json!([]),
        v => v.clone(),
    };
    PARTS.iter().map(|k| (k.to_string(), part(k))).collect()
}
/// Puts a step's parts back on a saved config.
pub fn put(config: &mut Value, part: &Part) {
    let now = settings(config);
    for (k, v) in part.iter().filter(|x| PARTS.contains(&x.0.as_str())) {
        config[k.as_str()] = in_order_of(now.get(k).unwrap_or(&Value::Null), v.clone());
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
        // The unit goes with its price.
        (Some(Value::Object(a)), Some(Value::Object(b))) => keys(a, b).filter(|k| *k != "startsIn").all(|k| number_paths(a.get(k), b.get(k), &format!("{path}.{k}"), out)),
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
        // Older versions kept steps that only set the app's own mark, or that only moved items by price.
        let mine = |s: &Step| !only_mark(&s.before, &s.after) && PARTS.iter().any(|k| s.before.contains_key(*k));
        let at = steps[..at].iter().filter(|s| mine(s)).count();
        steps.retain(mine);
        Timeline { steps, at }
    }
    pub fn can_undo(&self) -> bool {
        self.at > 0
    }
    pub fn can_redo(&self) -> bool {
        self.at < self.steps.len()
    }
    /// More of what the last step did, made at `ts`: it grows, and no older one is lost for it.
    /// False when there's no such step, or it would end where it began.
    pub fn grow(&mut self, ts: f64, before: &Part, after: &Part, label: &str) -> bool {
        if self.at != self.steps.len() { return false }
        let Some(s) = self.steps.last_mut().filter(|s| s.ts == ts) else { return false };
        let parts = changed_parts(before, after);
        if !parts.iter().all(|k| s.before.contains_key(*k)) || fits(after, &s.before) || !fits(before, &s.after) { return false }
        let keys: Vec<&str> = PARTS.into_iter().filter(|k| s.before.contains_key(*k)).collect();
        (s.after, s.label) = (pick(after, &keys), label.into());
        true
    }
    /// Takes in a change: a new step, an undo or redo seen as one, or a quick
    /// burst on the same number, which grows the last step.
    pub fn observe(&mut self, before: &Part, after: &Part, label: &str, now: f64) {
        let parts = changed_parts(before, after);
        if parts.is_empty() || only_mark(before, after) {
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
        && p.get("presets").is_none_or(|v| v.is_object() || v.is_array())
}

fn without(v: &Value, k: &str) -> Value {
    let mut v = v.clone();
    if let Some(m) = v.as_object_mut() {
        m.shift_remove(k);
    }
    v
}
/// Presets without how prices update (the Prices tab's choice, which saves by itself).
pub fn modeless(p: &Value) -> Value {
    let mut p = p.clone();
    if let Some(c) = p.get_mut("currency") {
        *c = without(c, "review");
    }
    p
}
/// Presets without the app's own mark that the old presets carried over to the Loot tab.
fn markless(p: &Value) -> Value {
    let mut p = p.clone();
    if let Some(m) = p.get_mut("currency").and_then(|c| c.get_mut("catMode")) {
        *m = without(m, "rcmig");
    }
    p
}
fn only_mark(b: &Part, a: &Part) -> bool {
    match (b.get("presets"), a.get("presets")) {
        (Some(x), Some(y)) => changed_parts(b, a) == ["presets"] && same(&markless(x), &markless(y)),
        _ => false,
    }
}
/// Whether you changed something since `saved`: not how prices update, the
/// app's own mark, or what an app update alone moved in the saved settings.
pub fn changed_since(saved: &Part, now: &Part, game: Game) -> bool {
    let parts = changed_parts(saved, now);
    let (Some(was), Some(is), true) = (saved.get("presets"), now.get("presets"), parts == ["presets"]) else { return !parts.is_empty() };
    let mark = |p: &Value| p["currency"]["catMode"]["rcmig"].as_f64() == Some(2.0);
    let (bare, is_bare) = (modeless(was), modeless(is));
    let (was, is) = if mark(was) != mark(is) {
        // Marking counts when the carry-over moves something.
        let p = Presets::read(if mark(was) { is } else { was }, game, false);
        let same_mark = same(&markless(&json!({ "currency": of(&migrated(&p)) })), &markless(&json!({ "currency": of(&p.currency) })));
        if same_mark { (markless(&bare), markless(&is_bare)) } else { (bare, is_bare) }
    } else {
        (bare, is_bare)
    };
    let like = |a: &Value, b: &Value| same(a, &in_order_of(a, b.clone()));
    if like(&was, &is) {
        return false;
    }
    let moved = |restored: bool| markless(&modeless(&of(&Presets::read(&was, game, restored).own(game))));
    let is = markless(&is);
    ![false, true].into_iter().map(moved).any(|moved| {
        was.as_object().into_iter().flatten().filter(|(k, _)| is.get(k.as_str()).is_some()).all(|(k, _)| like(&moved[k.as_str()], &is[k.as_str()]))
    })
}
/// A step that only changed how price moves are handled.
pub fn only_price_mode(s: &Step) -> bool {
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
    let ok = |s: &Value| s["ts"].is_number() && s["label"].is_string() && s["edits"].as_array().is_some_and(|l| l.iter().all(|e| Edit::read(e).is_some()));
    // Damaged rules or settings: it still has its changes, as an older point.
    let read = |s: &Value| if is_whole(s) && s.as_object().is_some_and(good) { s.clone() } else { json!({ "ts": s["ts"], "label": s["label"], "edits": s["edits"] }) };
    v.as_array().into_iter().flatten().filter(|s| ok(s)).map(read).collect()
}
/// Holds everything you set; older ones hold only your changes to rules.
pub fn is_whole(s: &Value) -> bool {
    !s["rules"].is_null() && !s["presets"].is_null()
}
/// Puts this save in front of the others. False when it changed nothing of yours.
pub fn put_save(saves: &mut Vec<Value>, now: &Part, game: Game, ts: f64) -> bool {
    // What of the settings is yours, as this version reads them.
    let yours = |s: &Part| {
        let mut s: Part = PARTS.iter().filter_map(|k| Some((k.to_string(), s.get(*k)?.clone()))).collect();
        if let Some(p) = s.get_mut("presets") {
            *p = markless(&modeless(&of(&Presets::read(p, game, true))));
        }
        s
    };
    let mine = yours(now);
    let last = saves.first().filter(|s| is_whole(s)).and_then(Value::as_object).map(yours);
    if last.as_ref().is_some_and(|l| changed_parts(l, &mine).is_empty()) {
        return false;
    }
    let label = last.map_or("Your Whole Filter".to_string(), |l| describe(&l, &mine, game, &|_, _| Patch::default()));
    let mut save = json!({ "ts": ts, "label": label });
    for k in PARTS {
        save[k] = now.get(k).cloned().unwrap_or_default();
    }
    saves.insert(0, tidy(save));
    saves.truncate(SAVES);
    let mut size = 0;
    let over = saves.iter().enumerate().position(|(i, s)| {
        size += js::len(&s.to_string()) + 1;
        size > MAX_CHARS && i > 0
    });
    saves.truncate(over.unwrap_or(SAVES));
    true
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
fn edit_words(game: Game, prev: Option<&Value>, next: &Value, look_of: LookOf) -> String {
    let Some(e) = Edit::read(next) else { return "Changed Settings".to_string() };
    if let What::Style { tier, .. } = &e.what {
        let mut was = json!({ "fontSize": 32, "text": [200, 200, 200, 255], "background": [0, 0, 0, 240] });
        let base = of(&look_of(&e.rule, tier));
        let mine = prev.filter(|p| p["kind"] == "style").map(|p| &p["patch"]);
        for (k, x) in [Some(&base), mine].into_iter().flatten().filter_map(Value::as_object).flatten() {
            was[k.as_str()] = x.clone();
        }
        let what = describe_patch(&next["patch"], &was);
        if !what.is_empty() {
            return format!("{}: {what}", rule_label(game, &e.rule, tier));
        }
    }
    describe_edit(game, &e)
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
        let changed: Vec<String> = a.iter().filter(|e| !same_or_none(twin(b, e), Some(*e))).map(|e| edit_words(game, twin(b, e), e, look_of)).collect();
        let gone: Vec<String> = b.iter().filter(|e| twin(a, e).is_none()).filter_map(Edit::read).map(|e| describe_edit(game, &e)).collect();
        parts.push(match (changed.len(), gone.len()) {
            (0, 1) => format!("Took back: {}", gone[0]),
            (0, _) => format!("Took back {}", list_of(&gone)),
            (_, 0) => list_of(&changed),
            _ => format!("{}; took back {}", list_of(&changed), list_of(&gone)),
        });
    }
    if differ("rules") {
        let (b, a) = (list(before, "rules"), list(after, "rules"));
        let added: Vec<&Value> = a.iter().filter(|r| twin(b, r).is_none()).collect();
        let gone: Vec<&Value> = b.iter().filter(|r| twin(a, r).is_none()).collect();
        parts.push(match (&added[..], &gone[..]) {
            ([one], []) => format!("New Rule: {}", text(&one["name"])),
            ([], [one]) => format!("Deleted Rule: {}", text(&one["name"])),
            _ => match a.iter().find(|r| twin(b, r).is_some_and(|x| !same(x, r))) {
                Some(r) => format!("Changed Rule: {}", text(&r["name"])),
                None => "Changed Your Rules".to_string(),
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
            None => "Changed Presets".to_string(),
            Some(k) => {
                let old = was(k);
                let say = |on: &str, changed: &str, off: &str| if a[k]["on"] != true { off.to_string() } else if old["on"] == true { changed.to_string() } else { on.to_string() };
                match k {
                    "gear" => "Changed Base Ranks".to_string(),
                    // Ranks set on Base ranks or an Alt + F card, and nothing else of the score.
                    "weights" if same(&unranked(&old), &unranked(&a[k])) => "Changed Base Ranks".to_string(),
                    "weights" => say("Rare Weights On", "Changed Rare Weights", "Rare Weights Off"),
                    "currency" => say("Currency Weights On", item_step(&old, &a[k]).as_deref().unwrap_or("Changed Currency Weights"), "Currency Weights Off"),
                    _ => format!("Preset: {} {}", preset_name(k), say("on", "changed", "off")),
                }
            }
        });
    }
    if parts.is_empty() { "Changed Settings".to_string() } else { parts.join("; ") }
}

fn unranked(w: &Value) -> Value {
    without(&without(w, "ranks"), "bases")
}
fn item_step(before: &Value, after: &Value) -> Option<String> {
    if !same_or_none(before.get("review"), after.get("review")) && same(&without(before, "review"), &without(after, "review")) {
        let mode = match &after["review"] {
            Value::String(s) if s == "drops" => "Ask About Drops",
            Value::Null | Value::Bool(false) => "Automatic",
            _ => "Ask About Every Move",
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
            Some("Always Hide")
        } else if step.is_some_and(|s| s > 0.0) || (step.is_none() && e["supply"].as_f64() == Some(1.0)) {
            Some("Always Show")
        } else {
            (e["priced"] == true).then_some("By Price")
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
        "bigger" => "minimum label size",
        "colourBlind" => "colour-blind mode",
        "sixSockets" => "6-socket Items",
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
        "volume" => "drop volume",
        "beams" => "fewer beams",
        "weapons" => "weapons for your build",
        "look" => "label look",
        "lowTiers" => "hide low item tiers",
        "gear" => "base ranks",
        "weights" => "rare weights",
        "currency" => "currency weights",
        k => k,
    }
}
