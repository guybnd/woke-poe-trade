//! Once, for each game: a loot filter that was used here before today's app's
//! came over, or that an earlier build set up with a wrong line for gear.
//!
//! Until 034349a3d a new player's settings were read as an old save's: the gear
//! line went from 38 to 58 (PoE 1) or 76 points (PoE 2), and PoE 2's flasks and
//! tinctures took the ranks of gear. So:
//! - Today's app has a filter: it comes over, unless ours was changed by hand.
//! - It has none: an untouched one with the wrong line goes, and the filter's
//!   window makes new settings.
//! - Ours was changed by hand: it stays, with only the wrong line put right,
//!   and only when its history shows that nobody chose it.
//!
//! What tells that ours was changed by hand: it isn't what that build makes for
//! a new player, nor what came over. That last is still in the settings of the
//! pages, which nothing here writes but the switches of a build's rules.
//!
//! What was here goes to `before-import-<time>` first. The game's own filter
//! file isn't touched, and what comes over counts as never saved: no price
//! writes it before your Save.
use crate::catch_up::{TRIES, change, state};
use crate::files::{Fail, make_dir, now_ms, parse, read_text, rename, write_synced};
use crate::game::{self, Game};
use crate::import::{self, CONFIG, filter_of};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use woke_loot::compose::Config;
use woke_loot::profiles::Profiles;
use woke_loot::{GameTables, history, json as js, tuning, weight_settings};

const SETTINGS: &str = "settings.json";
const COPY: &str = "filter-copy";

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Did {
    /// Today's app's is in its place.
    Taken,
    /// It was untouched, with the wrong line: gone, to be made new.
    Fresh,
    /// Yours stays, and its line is right.
    Righted,
    /// Yours stays, with a line nobody can say was chosen.
    Unsure,
    /// Yours stays, and today's app has another.
    Stays,
}
impl Did {
    fn says(self, game: &str) -> String {
        match self {
            Did::Taken => format!("Your {game} loot filter is now the one from the app you had. Save it once to use it."),
            Did::Fresh => format!("Your {game} loot filter starts afresh: an earlier version hid too much gear. Save it once to use it."),
            Did::Righted => format!("Your {game} loot filter hid too much gear. That is put right, your own changes stayed. Save it once to use it."),
            Did::Unsure => format!("Your {game} loot filter may hide too much gear: look at the line on its Gear page. It stayed, as you may have chosen it."),
            Did::Stays => format!("Your {game} loot filter stayed as you have it here."),
        }
    }
}

/// Before anything has read the files. `tables`: slow to load, asked for only
/// when there is a filter here. Gives lines for the log.
pub fn once(kept: &Path, source: impl FnOnce() -> Option<PathBuf>, tables: impl Fn(tuning::Game) -> Option<GameTables>) -> Vec<String> {
    let before = state(kept);
    // A take-over that failed is offered again: today's filter may still come.
    if before["filter"] == true || crate::takeover::problem(kept).is_some_and(|p| !p.partly) {
        return vec![];
    }
    let games = [(Game::Poe1, tuning::Game::Poe1, "PoE 1"), (Game::Poe2, tuning::Game::Poe2, "PoE 2")];
    let here = |g: Game| kept.join("loot").join(game::id(g));
    if games.iter().all(|g| !here(g.0).join(SETTINGS).is_file()) {
        let _ = change(kept, |v| v["filter"] = true.into());
        return vec![];
    }
    let last = before["filterTries"].as_i64().unwrap_or(0) + 1 >= TRIES;
    let mut out = vec![];
    let mut left = false;
    let from = source().filter(|f| import::apart(f, kept).is_ok());
    let theirs = match from.as_deref().map(import::settings_of) {
        None => None,
        Some(Ok(s)) => Some(s.config),
        // It may be readable at the next start: until then nothing says it has no filter.
        Some(Err(why)) if !last => {
            let _ = change(kept, |v| v["filterTries"] = (before["filterTries"].as_i64().unwrap_or(0) + 1).into());
            return vec![format!("Your loot filter wasn't compared with the app you had: {why}")];
        }
        Some(Err(_)) => None,
    };
    let ours = import::patient(|| read_text(&kept.join(CONFIG))).ok().and_then(|t| parse(&t)).unwrap_or_default();
    let aside = kept.join(format!("before-import-{}", now_ms()));
    let mut said = vec![];
    for (g, of, name) in games {
        if !here(g).join(SETTINGS).is_file() {
            continue;
        }
        let done = (|| {
            let t = tables(of).ok_or("the filter's tables didn't load")?;
            let work = One { kept, dir: here(g), aside: aside.join("loot").join(game::id(g)), game: g, look: Look { t: &t } };
            work.go(from.as_deref(), theirs.as_ref().and_then(|c| filter_of(c, g)), filter_of(&ours, g), &aside)
        })();
        match done {
            Ok(Some(did)) => {
                out.push(did.says(name));
                said.push(did.says(name));
            }
            Ok(None) => {}
            Err(why) => {
                left = true;
                out.push(format!("Your {name} loot filter wasn't looked at: {why}"));
            }
        }
    }
    let _ = std::fs::remove_dir_all(kept.join(COPY));
    let _ = change(kept, |v| {
        (v["filter"], v["filterTries"]) = ((!left || last).into(), (before["filterTries"].as_i64().unwrap_or(0) + 1).into());
        if !said.is_empty() {
            // The other note was read and closed: only this is news.
            if v["closed"] == true {
                (v["said"], v["filterSaid"], v["closed"]) = (Value::Null, Value::Null, false.into());
            }
            let mut all = v["filterSaid"].as_array().cloned().unwrap_or_default();
            all.extend(said.into_iter().map(Value::from));
            v["filterSaid"] = all.into();
            if aside.is_dir() {
                v["filterFolder"] = json!(aside.file_name().and_then(|n| n.to_str()));
            }
        }
    });
    out
}

struct Look<'a> {
    t: &'a GameTables,
}
impl Look<'_> {
    /// Settings as the filter's window has them once they are open (its store.rs, `read`).
    fn open(&self, v: &Value) -> Config {
        let mut c = Config::read(v, self.t.game).own(self.t.game);
        c.settle(self.t);
        c
    }
    fn presets(&self, p: &Value) -> Value {
        js::of(&self.open(&json!({ "presets": p, "neversink": { "level": 1 } })).presets)
    }
    /// A new player's, as they are now, and as the builds before made them.
    fn fresh(&self) -> Value {
        let mut c = Config::fresh(self.t.game);
        c.settle(self.t);
        c.save()
    }
    fn faulty(&self) -> Value {
        let mut c = Config::read(&json!({ "ownBase": true, "neversink": { "level": 1 }, "presets": { "currency": { "on": true }, "weights": { "on": true } } }), self.t.game);
        c.settle(self.t);
        c.save()
    }
    /// What of one profile is yours to change, however it was written.
    fn yours(&self, v: &Value) -> Value {
        // One that was made and never opened: its line isn't moved yet, but will be.
        let mut v = v.clone();
        if unopened(&v) {
            v = self.faulty_of(&v);
        }
        let mut c = js::of(&self.open(&v).save());
        if let Some(m) = c["presets"]["currency"]["catMode"].as_object_mut() {
            // The app's own mark.
            m.shift_remove("rcmig");
        }
        // Auto strictness moves the level by itself.
        let auto = v["strictAuto"].clone();
        let level = if auto["on"] == true || auto == true { Value::Null } else { c["neversink"]["level"].clone() };
        json!({ "presets": c["presets"], "edits": c["edits"], "rules": c["rules"], "netDismissed": c["netDismissed"], "level": level, "auto": auto })
    }
    fn faulty_of(&self, v: &Value) -> Value {
        let mut v = v.clone();
        v["presets"]["weights"]["need"] = self.faulty()["presets"]["weights"]["need"].clone();
        v["presets"]["weights"]["lineV"] = 1.into();
        v
    }
    /// All of a game's filters.
    fn all(&self, v: &Value) -> Value {
        let p = Profiles::read(v.clone(), self.t.game);
        let one = |x: &Value| json!([x["name"], self.yours(x.get("data").unwrap_or(&p.config))]);
        json!({ "in use": p.list().iter().position(|x| x.get("data").is_none()), "all": p.list().iter().map(one).collect::<Vec<_>>() })
    }
    fn rules(&self, v: &Value) -> Value {
        js::of(&self.open(v).build_rules)
    }
}
/// Only the builds with the fault kept a line of this version that wasn't marked as moved, and never where it was set.
fn unopened(v: &Value) -> bool {
    let w = &v["presets"]["weights"];
    w["lineV"].as_f64() == Some(0.0) && w["v"].as_f64().is_some_and(|n| n >= 12.0) && w["need"].as_f64() == Some(weight_settings::need_default())
}

struct One<'a> {
    kept: &'a Path,
    dir: PathBuf,
    aside: PathBuf,
    game: Game,
    look: Look<'a>,
}
impl One<'_> {
    fn go(&self, from: Option<&Path>, theirs: Option<Value>, came: Option<Value>, aside: &Path) -> Result<Option<Did>, String> {
        let l = &self.look;
        let text = import::patient(|| read_text(&self.dir.join(SETTINGS))).map_err(|e| e.said)?;
        // A damaged one is the window's to put aside.
        let Some(ours) = parse(&text).filter(Value::is_object) else { return Ok(None) };
        let (now, none) = (l.all(&ours), l.rules(&json!({})));
        let faulty = now == l.all(&l.faulty()) && l.rules(&ours) == none;
        let new = faulty || now == l.all(&l.fresh()) && l.rules(&ours) == none;
        if let (Some(theirs), Some(from)) = (&theirs, from) {
            let rules = l.rules(&ours);
            if now == l.all(theirs) && rules == l.rules(theirs) {
                return Ok(None);
            }
            // The switches are told to the pages' settings as well, so those can't say who set them.
            let same = came.as_ref().is_some_and(|c| now == l.all(c)) && (rules == none || rules == l.rules(theirs));
            if new || same {
                self.take(from, &ours, aside)?;
                return Ok(Some(Did::Taken));
            }
        } else if faulty {
            self.keep_old()?;
            // The settings last: until they are gone the next start does all of it again.
            self.clear(&[])?;
            self.remove(SETTINGS)?;
            return Ok(Some(Did::Fresh));
        }
        Ok(self.right(ours, came.as_ref())?.or_else(|| theirs.is_some().then_some(Did::Stays)))
    }

    fn names(&self, dir: &Path) -> Result<Vec<String>, String> {
        let list = std::fs::read_dir(dir).map_err(|e| Fail::new(e, "scandir", Some(dir), None).said)?;
        let ours = |n: &String| n == SETTINGS || n == "settings.backup.json" || n == "hold.json" || n == "history.json" || (n.ends_with(".json") && (n.starts_with("history-") || n.starts_with("move-log")));
        Ok(list.flatten().filter_map(|e| e.file_name().into_string().ok()).filter(ours).collect())
    }
    /// Copies of all of it, before the first change.
    fn keep_old(&self) -> Result<(), String> {
        make_dir(&self.aside).map_err(|e| e.said)?;
        for n in self.names(&self.dir)? {
            let bytes = import::patient(|| std::fs::read(self.dir.join(&n)).map_err(|e| Fail::new(e, "open", Some(&self.dir.join(&n)), None))).map_err(|e| e.said)?;
            write_synced(&self.aside.join(&n), &bytes).map_err(|e| e.said)?;
        }
        Ok(())
    }
    fn remove(&self, name: &str) -> Result<(), String> {
        let at = self.dir.join(name);
        import::patient(|| match std::fs::remove_file(&at) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(Fail::new(e, "unlink", Some(&at), None)),
            _ => Ok(()),
        })
        .map_err(|e| e.said)
    }
    fn clear(&self, but: &[String]) -> Result<(), String> {
        self.names(&self.dir)?.iter().filter(|n| *n != SETTINGS && !but.contains(n)).try_for_each(|n| self.remove(n))
    }
    fn write(&self, name: &str, v: &Value) -> Result<(), String> {
        let new = self.dir.join(format!("{name}.new"));
        write_synced(&new, v.to_string().as_bytes()).and_then(|_| import::patient(|| rename(&new, &self.dir.join(name)))).map_err(|e| e.said)
    }

    fn take(&self, from: &Path, ours: &Value, aside: &Path) -> Result<(), String> {
        let copy = self.kept.join(COPY);
        let _ = std::fs::remove_dir_all(&copy);
        import::filters_of(from, &copy)?;
        let new = copy.join("loot").join(game::id(self.game));
        let mut v = read_text(&new.join(SETTINGS)).ok().and_then(|t| parse(&t)).filter(Value::is_object).ok_or("its copy can't be read")?;
        unsaved(&mut v);
        if let Some(f) = ours["folder"].as_str().filter(|f| !f.is_empty()) {
            v["folder"] = f.into();
        }
        self.keep_old()?;
        self.tell_pages(&v["buildRules"], aside)?;
        let names = self.names(&new)?;
        self.clear(&[])?;
        for n in names.iter().filter(|n| *n != SETTINGS) {
            import::patient(|| rename(&new.join(n), &self.dir.join(n))).map_err(|e| e.said)?;
        }
        self.write(SETTINGS, &v)
    }
    /// The filter's window takes a build's switches from the pages' settings when it opens.
    fn tell_pages(&self, rules: &Value, aside: &Path) -> Result<(), String> {
        let file = self.kept.join(CONFIG);
        let text = match import::patient(|| read_text(&file)) {
            Err(e) if e.missing() => return Ok(()),
            r => r.map_err(|e| e.said)?,
        };
        let Some(mut v) = parse(&text) else { return Ok(()) };
        let Some(w) = v["widgets"].as_array_mut().and_then(|l| l.iter_mut().find(|w| w["wmType"] == "woke-loot-filter")) else { return Ok(()) };
        let top = w["fieldsGame"].as_str().and_then(game::of_id).unwrap_or(Game::Poe1);
        let own = if top == self.game { w } else { &mut w["byGame"][game::id(self.game)] };
        if !own.is_object() || own["buildRules"] == *rules || (own["buildRules"].is_null() && rules.is_null()) {
            return Ok(());
        }
        own["buildRules"] = rules.clone();
        let old = aside.join(CONFIG);
        make_dir(old.parent().expect("inside the folder")).and_then(|_| write_synced(&old, text.as_bytes())).map_err(|e| e.said)?;
        let new = self.kept.join(format!("{CONFIG}.filter"));
        write_synced(&new, v.to_string().as_bytes()).and_then(|_| import::patient(|| rename(&new, &file))).map_err(|e| e.said)
    }

    /// Yours, with what only the fault set put right.
    fn right(&self, mut ours: Value, came: Option<&Value>) -> Result<Option<Did>, String> {
        let l = &self.look;
        let game = l.t.game;
        let theirs = came.map(|c| Profiles::read(c.clone(), game));
        let p = Profiles::read(ours.clone(), game);
        let mut histories = vec![];
        let mut out = None;
        for x in p.list() {
            let id = x["id"].as_u64().unwrap_or(1);
            let v = x.get("data").unwrap_or(&p.config);
            let was = theirs.as_ref().and_then(|t| t.list().iter().find(|y| y["name"] == x["name"]).map(|y| y.get("data").unwrap_or(&t.config).clone()));
            let file = format!("{}.json", history::doc_key(id));
            let now = if unopened(v) {
                let mut now = v["presets"].clone();
                l.put_right(&mut now, &json!({}));
                now
            } else {
                let bad = l.faulty()["presets"]["weights"]["need"].clone();
                if v["presets"]["weights"]["need"].as_f64() != bad.as_f64() || was.is_some_and(|w| l.open(&w).presets.weights.need == bad.as_f64().unwrap_or(0.)) {
                    continue;
                }
                let kept = match import::patient(|| read_text(&self.dir.join(&file))) {
                    Err(e) if e.missing() => Value::Null,
                    r => parse(&r.map_err(|e| e.said)?).unwrap_or_default(),
                };
                match l.chosen(v, &kept) {
                    Some(true) => continue,
                    None => {
                        out = out.or(Some(Did::Unsure));
                        continue;
                    }
                    Some(false) => {}
                }
                // An undo or an old save must not bring it back.
                let mut then = kept.clone();
                for s in then["steps"].as_array_mut().into_iter().flatten() {
                    for side in ["before", "after"] {
                        if s[side]["presets"].is_object() {
                            l.put_right(&mut s[side]["presets"], &kept);
                        }
                    }
                }
                for s in then["saves"].as_array_mut().into_iter().flatten().filter(|s| s["presets"].is_object()) {
                    l.put_right(&mut s["presets"], &kept);
                }
                if then != kept {
                    histories.push((file, then));
                }
                let mut now = v["presets"].clone();
                l.put_right(&mut now, &kept);
                now
            };
            out = Some(Did::Righted);
            let at = ours["profiles"].as_array().and_then(|l| l.iter().position(|y| y["id"].as_u64() == Some(id) && y["data"].is_object()));
            match at {
                Some(i) => ours["profiles"][i]["data"]["presets"] = now,
                None => ours["presets"] = now,
            }
        }
        if out == Some(Did::Righted) {
            self.keep_old()?;
            self.remove("settings.backup.json")?;
            for (file, v) in histories {
                self.write(&file, &v)?;
            }
            self.write(SETTINGS, &ours)?;
        }
        Ok(out)
    }
}

/// What the fault set, and nothing else can have: the line, and the ranks of flasks and tinctures.
const RANKS: [&str; 2] = ["flasks", "tinctures"];
impl Look<'_> {
    /// Whether the line was picked by you. None: the history doesn't go back far enough, or isn't there.
    fn chosen(&self, v: &Value, kept: &Value) -> Option<bool> {
        let steps: Vec<&Value> = kept["steps"].as_array().into_iter().flatten().filter(|s| s["before"]["presets"].is_object() && s["after"]["presets"].is_object()).collect();
        let need = |p: &Value| p["weights"]["need"].as_f64();
        if steps.iter().any(|s| need(&s["before"]["presets"]) != need(&s["after"]["presets"])) {
            return Some(true);
        }
        // From the first change on, back to a new player's as that build made them.
        let first = steps.first().map_or(&v["presets"], |s| &s["before"]["presets"]);
        let mut first = self.presets(first);
        let mut new = self.presets(&self.fresh()["presets"]);
        self.put_right(&mut first, &Value::Null);
        for p in [&mut first, &mut new] {
            if let Some(m) = p["currency"]["catMode"].as_object_mut() {
                m.shift_remove("rcmig");
            }
        }
        (first == new).then_some(false)
    }
    /// `kept`: its history, for ranks you set back to these yourself.
    fn put_right(&self, p: &mut Value, kept: &Value) {
        let (bad, good) = (self.faulty()["presets"]["weights"].clone(), self.fresh()["presets"]["weights"].clone());
        let w = &mut p["weights"];
        if w["lineV"].as_f64() != Some(1.0) || w["need"].as_f64() == bad["need"].as_f64() {
            (w["need"], w["lineV"]) = (good["need"].clone(), good["lineV"].clone());
        }
        for f in RANKS {
            let of = |v: &Value| js::tidy(v["flasks"][f]["rank"].clone());
            let moved = kept["steps"].as_array().into_iter().flatten().any(|s| of(&s["before"]["presets"]["weights"]) != of(&s["after"]["presets"]["weights"]));
            if !moved && of(w) == of(&bad) && of(&bad) != of(&good) {
                w["flasks"][f]["rank"] = good["flasks"][f]["rank"].clone();
            }
        }
    }
}

/// As if it was never written: nothing goes into the game's folder before your Save.
fn unsaved(v: &mut Value) {
    if let Some(m) = v.as_object_mut() {
        m.retain(|k, _| !k.starts_with("saved") && k != "noApp");
    }
    for p in v["profiles"].as_array_mut().into_iter().flatten() {
        if let Some(m) = p["data"].as_object_mut() {
            m.retain(|k, _| !k.starts_with("saved") && k != "noApp");
        }
    }
}
