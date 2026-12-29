//! Named filters, each saved to its own file (profiles.ts, widget.ts). They
//! live in the saved config: the one in use at its top, the others in `data`.

use crate::compose::Config;
use crate::own_rules::cut;
use crate::presets::Presets;
use crate::tuning::Game;
use serde_json::{Map, Value, json};

/// What the first filter saves to when no filter file was ever picked.
pub const FIRST_FILE: &str = "Loot filter (woke).filter";
const NEVERSINK_FILE: &str = "NeverSink (woke).filter";
const NAME_MAX: usize = 40;

/// What a profile keeps for itself.
#[rustfmt::skip]
const KEYS: [&str; 29] = [
    "sourceName", "sourceOnline", "sourceTitle", "saveMode", "edits", "lastVersion", "buildRules",
    "savedBuildSig", "savedExtraSig", "savedClusterSig", "savedLootSig", "savedDefaultsSig", "savedUserSig", "savedSourceHash", "savedSettings",
    "savedStepTs", "savedLevel", "savedPricesAt", "savedPricesLeague", "noApp",
    "priceTiers", "safetyNet", "neversink", "ownBase", "strictAuto", "rules", "presets", "healthDismissed", "netDismissed",
];
/// What was in the file last written: a new profile has written none.
fn of_last_save(k: &str) -> bool {
    k.starts_with("saved") || k == "noApp"
}

const LINE_MENDED: &str = "lineMended";
/// What the line came to, by the Strictness at the time.
fn too_high(need: f64, game: Game) -> bool {
    let all: &[f64] = if game == Game::Poe2 { &[388.1, 194.0, 97.01, 68.6, 34.3, 18.38] } else { &[55.72, 22.63, 9.19] };
    all.contains(&need)
}
fn mend_presets(presets: Option<&mut Value>, game: Game) {
    let Some(w) = presets.and_then(|p| p.get_mut("weights")).filter(|w| w.is_object()) else { return };
    let ours = crate::weight_settings::Weights::defaults(game);
    // A profile that was added and never opened has yet to be moved, as an old save.
    if w["lineV"].as_f64() != Some(1.0) || w["need"].as_f64().is_some_and(|n| too_high(n, game)) {
        w["need"] = json!(ours.need);
        w["lineV"] = json!(1);
    }
    if game == Game::Poe2 {
        let good = serde_json::to_value(&ours.flasks).unwrap_or_default();
        for k in ["flasks", "tinctures"] {
            let rank = &w["flasks"][k]["rank"];
            if [("r1", 5.278), ("r2", 2.828), ("r3", 1.2)].iter().all(|(r, n)| rank[*r].as_f64() == Some(*n)) {
                w["flasks"][k]["rank"] = good[k]["rank"].clone();
            }
        }
    }
}

/// The same in a filter's history: an undo or an older save must not bring that line back. True: something was.
pub fn mend_history(history: &mut Value, game: Game) -> bool {
    let was = history.clone();
    for s in history.get_mut("steps").and_then(Value::as_array_mut).into_iter().flatten() {
        for side in ["before", "after"] {
            mend_presets(s.get_mut(side).and_then(|s| s.get_mut("presets")), game);
        }
    }
    for s in history.get_mut("saves").and_then(Value::as_array_mut).into_iter().flatten() {
        mend_presets(s.get_mut("presets"), game);
    }
    *history != was
}
/// Puts back what an older version of the app dropped: it writes only the presets it knows, but leaves
/// `savedSettings` alone, which still has the rest as of the last save. Every version writes all of its
/// own sections, so one that isn't there was dropped, never turned off.
pub fn undrop(config: &mut Value, game: Game) {
    each(config, &mut |block| undrop_one(block, game));
}
/// The filter in use, and those stored beside it.
fn each(config: &mut Value, f: &mut dyn FnMut(&mut Value)) {
    f(config);
    for p in config.get_mut("profiles").and_then(Value::as_array_mut).into_iter().flatten() {
        if let Some(d) = p.get_mut("data").filter(|d| d.is_object()) {
            f(d);
        }
    }
}
fn undrop_one(block: &mut Value, game: Game) {
    let Some(saved) = block["savedSettings"]["presets"].as_object() else { return };
    let Some(now) = block["presets"].as_object() else { return };
    if saved.keys().all(|k| now.contains_key(k)) {
        return;
    }
    // A section this version doesn't have either says nothing of who wrote these.
    let ours = serde_json::to_value(Presets::read(&Value::Null, game, false)).unwrap_or_default();
    let saved: Map<String, Value> = saved.iter().filter(|(k, _)| ours.get(*k).is_some()).map(|(k, v)| (k.clone(), v.clone())).collect();
    if saved.keys().all(|k| now.contains_key(k)) {
        return;
    }
    let Some(now) = block["presets"].as_object_mut() else { return };
    for (k, was) in saved {
        match now.get_mut(&k) {
            None => {
                now.insert(k, was);
            }
            // The same version drops newer settings inside a section it does know.
            Some(Value::Object(section)) => {
                for (k, v) in was.as_object().cloned().unwrap_or_default() {
                    section.entry(k).or_insert(v);
                }
            }
            Some(_) => {}
        }
    }
}
/// The Loot sections and the rare weights are on unless you turn them off. Settings of another app
/// without them, and without a save that has them, dropped them too.
pub fn on_unless_off(config: &mut Value) {
    each(config, &mut |block| {
        let Some(p) = block.get_mut("presets").and_then(Value::as_object_mut) else { return };
        for k in ["currency", "weights"] {
            p.entry(k).or_insert_with(|| json!({ "on": true }));
        }
    });
}
/// Settings that didn't start here: their line is their own.
pub fn never_mend(config: &mut Value) {
    if let Some(c) = config.as_object_mut() {
        c.insert(LINE_MENDED.to_string(), true.into());
    }
}

/// Without what a file name can't have.
fn file_words(name: &str) -> String {
    name.replace(['<', '>', ':', '"', '/', '\\', '|', '?', '*'], " ").split_whitespace().collect::<Vec<_>>().join(" ")
}
pub fn clean_name(name: &str) -> String {
    cut(&file_words(name), NAME_MAX).to_string()
}
fn text<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or("")
}
fn strip_end<'a>(s: &'a str, end: &str) -> Option<&'a str> {
    let at = s.len().checked_sub(end.len())?;
    s.get(at..)?.eq_ignore_ascii_case(end).then(|| &s[..at])
}
fn named(name: &str) -> String {
    format!("{} (woke).filter", clean_name(name))
}
fn remove(v: &mut Value, k: &str) -> Value {
    v.as_object_mut().and_then(|m| m.shift_remove(k)).unwrap_or_default()
}

/// The file the first profile had before profiles came.
fn first_file(w: &Value) -> String {
    let source = text(w, "sourceName");
    if w["neversink"]["on"] == true {
        NEVERSINK_FILE.to_string()
    } else if source.is_empty() {
        FIRST_FILE.to_string()
    } else if w["sourceOnline"] == true {
        let title = text(w, "sourceTitle");
        let title = file_words(if title.is_empty() { source } else { title });
        format!("{} (woke).filter", if title.is_empty() { "Online filter" } else { cut(&title, 80) })
    } else if strip_end(source, "(woke).filter").is_some() || w["saveMode"] == "overwrite" {
        source.to_string()
    } else {
        format!("{} (woke).filter", strip_end(source, ".filter").unwrap_or(source))
    }
}
/// The first profile is named after the file it already saves to.
fn first_name(w: &Value) -> String {
    if text(w, "sourceName").is_empty() && w["neversink"]["on"] != true {
        return "My filter".to_string();
    }
    let file = first_file(w);
    let stem = strip_end(&file, ".filter").unwrap_or(&file).trim_end();
    let stem = clean_name(strip_end(stem, "(woke)").unwrap_or(stem));
    if stem.is_empty() { "My filter".to_string() } else { stem }
}

/// A saved loot filter config with its profiles.
#[derive(Debug, Clone)]
pub struct Profiles {
    pub config: Value,
    game: Game,
}
impl Profiles {
    /// Reads a saved config, and gives one from before profiles its first.
    pub fn read(config: Value, game: Game) -> Profiles {
        let mut out = Profiles { config: if config.is_object() { config } else { json!({}) }, game };
        out.settle();
        undrop(&mut out.config, game);
        out.mend_line();
        out
    }
    /// Once for a file: earlier builds of this app gave a new player a gear line far too high, and PoE 2
    /// PoE 1's flask points. Settings of today's app never had that; they have a `sourceName`, ours have none.
    fn mend_line(&mut self) {
        let game = self.game;
        let Some(w) = self.config.as_object_mut() else { return };
        if w.insert(LINE_MENDED.to_string(), true.into()).is_some() {
            return;
        }
        let mend = |block: &mut Map<String, Value>| {
            if block.get("sourceName").is_some_and(Value::is_string) {
                return;
            }
            mend_presets(block.get_mut("presets"), game);
            // What the file in the game was written with: it is written again from this.
            mend_presets(block.get_mut("savedSettings").and_then(|s| s.get_mut("presets")), game);
        };
        mend(w);
        for p in w.get_mut("profiles").and_then(Value::as_array_mut).into_iter().flatten() {
            if let Some(d) = p.get_mut("data").and_then(Value::as_object_mut) {
                mend(d);
            }
        }
    }
    fn settle(&mut self) {
        let w = &mut self.config;
        let mut list: Vec<Value> = vec![];
        for p in w["profiles"].as_array().into_iter().flatten() {
            let Some(id) = p["id"].as_f64().filter(|n| n.fract() == 0.0 && *n >= 1.0).map(|n| n as u64) else { continue };
            if !p["name"].is_string() || list.iter().any(|x| x["id"] == id) {
                continue;
            }
            let mut name = clean_name(text(p, "name"));
            if name.is_empty() {
                name = format!("Profile {id}");
            }
            let mut p = p.clone();
            p["id"] = json!(id);
            p["name"] = json!(name);
            if !p["data"].is_object() {
                remove(&mut p, "data");
            }
            list.push(p);
        }
        let mut active = w["activeProfile"].as_u64();
        if list.is_empty() {
            list.push(json!({ "id": 1, "name": first_name(w), "legacyFile": true }));
            active = Some(1);
        }
        if !list.iter().any(|p| p["id"].as_u64() == active) {
            // The one in use is the one without a stored copy.
            active = list.iter().find(|p| p.get("data").is_none()).unwrap_or(&list[0])["id"].as_u64();
        }
        for p in list.iter_mut().filter(|p| p["id"].as_u64() == active) {
            remove(p, "data");
        }
        let top = list.iter().filter_map(|p| p["id"].as_u64()).max().unwrap_or(1);
        w["lastProfileId"] = json!(w["lastProfileId"].as_u64().unwrap_or(0).max(top));
        w["activeProfile"] = json!(active);
        w["profiles"] = Value::Array(list);
    }

    pub fn list(&self) -> &[Value] {
        self.config["profiles"].as_array().map_or(&[], |l| l)
    }
    pub fn active(&self) -> u64 {
        self.config["activeProfile"].as_u64().unwrap_or(1)
    }
    fn get(&self, id: u64) -> Option<&Value> {
        self.list().iter().find(|p| p["id"].as_u64() == Some(id))
    }
    fn get_mut(&mut self, id: u64) -> Option<&mut Value> {
        self.config["profiles"].as_array_mut()?.iter_mut().find(|p| p["id"].as_u64() == Some(id))
    }
    /// The settings the profile in use builds from.
    pub fn settings(&self) -> Config {
        Config::read(&self.config, self.game)
    }
    /// Keeps the profile in use's settings.
    pub fn keep(&mut self, c: &Config) {
        if let Value::Object(new) = c.save() {
            for (k, v) in new {
                if !matches!(k.as_str(), "profiles" | "activeProfile" | "lastProfileId") {
                    self.config[k.as_str()] = v;
                }
            }
        }
    }

    /// The file a profile saves to.
    pub fn file(&self, id: u64) -> String {
        let Some(p) = self.get(id) else { return FIRST_FILE.to_string() };
        let name = text(p, "name");
        if p["legacyFile"] != true && !clean_name(name).is_empty() {
            return named(name);
        }
        let first = first_file(if id == self.active() { &self.config } else { &p["data"] });
        // Two profiles never write one file.
        let taken = self.list().iter().any(|o| o["name"] != p["name"] && o["legacyFile"] != true && named(text(o, "name")).to_lowercase() == first.to_lowercase());
        if taken { named(name) } else { first }
    }
    /// Why a profile can't have this name. `id`: the one being renamed.
    pub fn name_problem(&self, name: &str, id: Option<u64>) -> Option<String> {
        let clean = clean_name(name);
        if clean.is_empty() {
            return Some("Give it a name".to_string());
        }
        let file = named(&clean);
        for p in self.list().iter().filter(|p| p["id"].as_u64() != id) {
            let theirs = text(p, "name");
            if theirs.to_lowercase() == clean.to_lowercase() {
                return Some(format!("There's already a profile called {theirs}"));
            }
            if self.file(p["id"].as_u64().unwrap_or(0)).to_lowercase() == file.to_lowercase() {
                return Some(format!("{theirs} already saves to {file}"));
            }
        }
        None
    }

    fn snapshot(&self) -> Map<String, Value> {
        KEYS.iter().filter_map(|k| Some((k.to_string(), self.config.get(*k)?.clone()))).collect()
    }
    /// Adds a profile with a copy of these settings, or a new player's. Its id.
    pub fn add(&mut self, name: &str, copy: bool) -> u64 {
        let mut data = self.snapshot();
        if !copy {
            // The same filter to start from, and a new player's settings.
            data.retain(|k, _| matches!(k.as_str(), "ownBase" | "sourceName" | "sourceOnline" | "sourceTitle" | "neversink"));
            if let Some(n) = data.get_mut("neversink").and_then(Value::as_object_mut) {
                n.insert("prevVersion".to_string(), Value::Null);
            }
            if let Value::Object(fresh) = Config::fresh(self.game).save() {
                for (k, v) in fresh {
                    data.entry(k).or_insert(v);
                }
            }
        }
        data.insert("saveMode".to_string(), json!("copy"));
        data.retain(|k, _| !of_last_save(k));
        let top = self.list().iter().filter_map(|p| p["id"].as_u64()).max().unwrap_or(0);
        let id = self.config["lastProfileId"].as_u64().unwrap_or(0).max(top) + 1;
        self.config["lastProfileId"] = json!(id);
        if let Some(l) = self.config["profiles"].as_array_mut() {
            l.push(json!({ "id": id, "name": clean_name(name), "data": Value::Object(data) }));
        }
        id
    }
    /// Changes the settings kept for a profile that isn't in use.
    pub fn change(&mut self, id: u64, f: impl FnOnce(&mut Config)) -> bool {
        let game = self.game;
        let Some(data) = self.get_mut(id).and_then(|p| p.get_mut("data")) else { return false };
        let mut c = Config::read_as(data, game, true);
        f(&mut c);
        *data = c.save();
        true
    }
    pub fn rename(&mut self, id: u64, name: &str) -> bool {
        if self.name_problem(name, Some(id)).is_some() {
            return false;
        }
        let Some(p) = self.get_mut(id) else { return false };
        p["name"] = json!(clean_name(name));
        remove(p, "legacyFile");
        true
    }
    /// Puts another profile in use. False when it is already, or isn't there.
    pub fn switch(&mut self, id: u64) -> bool {
        let was = self.active();
        if id == was || self.get(id).is_none() {
            return false;
        }
        let now = Value::Object(self.snapshot());
        if let Some(p) = self.get_mut(was) {
            p["data"] = now;
        }
        let mut data = self.get_mut(id).map(|p| remove(p, "data")).unwrap_or_default();
        for k in KEYS {
            match data.get_mut(k) {
                Some(v) => self.config[k] = v.take(),
                None => {
                    remove(&mut self.config, k);
                }
            }
        }
        self.config["activeProfile"] = json!(id);
        // It may have been stored by an older version.
        let c = Config::read_as(&self.config, self.game, true);
        self.keep(&c);
        self.settle();
        true
    }
    /// Never the one in use.
    pub fn delete(&mut self, id: u64) -> bool {
        if id == self.active() || self.get(id).is_none() {
            return false;
        }
        if let Some(l) = self.config["profiles"].as_array_mut() {
            l.retain(|p| p["id"].as_u64() != Some(id));
        }
        true
    }
    /// A free name for a copy: "Bossing copy", "Bossing copy 2".
    pub fn copy_name(&self, of: &str) -> String {
        let stem = cut(&clean_name(&format!("{of} copy")), NAME_MAX - 3).to_string();
        let mut all = std::iter::once(stem.clone()).chain((2..100).map(|i| format!("{stem} {i}")));
        all.find(|n| self.name_problem(n, None).is_none()).unwrap_or_else(|| stem.clone())
    }
    pub fn new_name(&self) -> String {
        let mut all = (self.list().len() + 1..100).map(|i| format!("Profile {i}"));
        all.find(|n| self.name_problem(n, None).is_none()).unwrap_or_else(|| "New profile".to_string())
    }
}
