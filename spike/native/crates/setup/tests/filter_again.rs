//! A filter used in this app before today's came over, or set up by a build with the wrong line, on made-up folders.
//! `tests/filter/*.json` is what those builds wrote, made with their own code (the commit before 034349a3d, and the last
//! one with version 12 of the weights): `fresh` a new player's, `hand` two other settings changed, `chosen` the line moved
//! and moved back, `two` a second filter that was never opened.
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use woke_loot::{GameTables, compose::Config, tuning::Game};
use woke_setup::{catch_up, filter_again};

const BUILDS: [&str; 2] = [include_str!("filter/before-034349a3d.json"), include_str!("filter/weights-12.json")];
const GAMES: [(Game, &str, f64); 2] = [(Game::Poe1, "poe1", 55.72), (Game::Poe2, "poe2", 194.)];

struct Pc(PathBuf, &'static str);
impl Pc {
    fn new(name: &str, id: &'static str) -> Pc {
        let d = std::env::temp_dir().join(format!("woke-filter-again-{name}-{id}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("kept")).unwrap();
        let pc = Pc(d, id);
        // Somebody whose take-over was done long ago.
        pc.put("kept/caught-up.json", &json!({ "at": 1, "done": true, "settings": true }));
        pc
    }
    fn put(&self, at: &str, v: &Value) {
        let p = self.0.join(at);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, v.to_string()).unwrap();
    }
    fn get(&self, at: &str) -> Value {
        std::fs::read_to_string(self.0.join(at)).map_or(Value::Null, |t| serde_json::from_str(&t).unwrap())
    }
    fn mine(&self, name: &str) -> String { format!("kept/loot/{}/{name}", self.1) }
    /// Settings as today's app writes them, with this filter for this game.
    fn config(&self, filter: &Value) -> Value {
        let mut w = json!({ "wmId": 9, "wmType": "woke-loot-filter", "fieldsGame": "poe1", "byGame": {} });
        if self.1 == "poe1" { w.as_object_mut().unwrap().extend(filter.as_object().unwrap().clone()) } else { w["byGame"][self.1] = filter.clone() }
        json!({ "configVersion": 18, "widgets": [w] })
    }
    fn todays(&self, filter: &Value) {
        self.put("today/apt-data/config.json", &self.config(filter));
        self.put(if self.1 == "poe1" { "today/woke-docs/loot-filter/history.json" } else { "today/woke-docs/loot-filter-poe2/history.json" }, &json!({ "steps": [], "at": 0, "saves": [], "from": "today" }));
    }
    fn came_over(&self, filter: &Value) { self.put("kept/apt-data/config.json", &self.config(filter)) }
    fn start(&self) -> Vec<String> {
        let before = all(&self.0.join("today"));
        let from = self.0.join("today");
        let out = filter_again::once(&self.0.join("kept"), || from.is_dir().then_some(from.clone()), |g| tables(g).into());
        assert_eq!(all(&self.0.join("today")), before, "today's folder is only read");
        assert_eq!(self.get("kept/caught-up.json")["filter"], true);
        // Once: the next start changes nothing.
        let now = all(&self.0.join("kept"));
        assert!(filter_again::once(&self.0.join("kept"), || Some(from.clone()), |g| tables(g).into()).is_empty());
        assert_eq!(all(&self.0.join("kept")), now);
        out
    }
    /// What was here before, to the letter.
    fn aside(&self, name: &str) -> Value {
        let dirs: Vec<_> = std::fs::read_dir(self.0.join("kept")).unwrap().flatten().filter(|e| e.file_name().to_string_lossy().starts_with("before-import-")).collect();
        assert_eq!(dirs.len(), 1);
        self.get(&format!("kept/{}/loot/{}/{name}", dirs[0].file_name().to_string_lossy(), self.1))
    }
}
impl Drop for Pc { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }
fn tables(g: Game) -> GameTables { GameTables::load(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer"), g).unwrap() }
fn all(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut out = vec![];
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        if e.path().is_dir() { out.extend(all(&e.path())) } else { out.push((e.path(), std::fs::read(e.path()).unwrap())) }
    }
    out.sort();
    out
}
fn need(v: &Value) -> f64 { v["presets"]["weights"]["need"].as_f64().unwrap() }
/// Each game, with what each of the builds wrote in it.
fn each(name: &str, f: impl Fn(&Pc, Game, f64, &Value)) {
    for (i, b) in BUILDS.iter().enumerate() {
        let all: Value = serde_json::from_str(b).unwrap();
        for (g, id, bad) in GAMES {
            assert_eq!(need(&all[id]["fresh"]), bad, "the fault is in what is tested");
            f(&Pc::new(&format!("{name}-{i}"), id), g, bad, &all[id]);
        }
    }
}
/// Another player's filter from today's app: a line and a level of its own, saved there.
fn another(g: Game) -> Value {
    let mut c = Config::fresh(g);
    c.settle(&tables(g));
    (c.level, c.presets.currency.line, c.presets.weights.need) = (3, 2., 20.);
    let mut v = c.save();
    (v["savedSettings"], v["savedPricesAt"], v["savedLevel"]) = (json!({ "presets": v["presets"], "edits": [], "rules": [] }), 5.into(), 3.into());
    v
}

#[test]
fn todays_filter_takes_the_place_of_an_untouched_one() {
    each("taken", |pc, g, _, wrote| {
        let theirs = another(g);
        pc.todays(&theirs);
        pc.came_over(&json!({ "ownBase": true, "buildRules": { "gems": true } }));
        pc.put(&pc.mine("settings.json"), &wrote["fresh"]);
        pc.put(&pc.mine("settings.backup.json"), &wrote["fresh"]);
        pc.put(&pc.mine("history.json"), &json!({ "steps": [], "at": 0, "saves": [], "from": "native" }));
        pc.put("kept/filters-before/index.json", &json!({ "ours": 1 }));
        let said = pc.start();
        assert!(said.len() == 1 && said[0].contains("now the one from the app you had"), "{said:?}");
        let now = pc.get(&pc.mine("settings.json"));
        assert_eq!((need(&now), &now["presets"], &now["neversink"]["level"]), (20., &theirs["presets"], &json!(3)));
        // Never written before your Save.
        assert!(now.as_object().unwrap().keys().all(|k| !k.starts_with("saved")));
        assert_eq!(pc.get(&pc.mine("history.json"))["from"], "today");
        assert!(pc.get(&pc.mine("settings.backup.json")).is_null());
        assert_eq!((pc.aside("settings.json"), pc.aside("history.json")["from"].clone()), (wrote["fresh"].clone(), json!("native")));
        assert_eq!(pc.get("kept/filters-before/index.json")["ours"], 1);
        // The pages' switches would go over it when the window opens.
        let c = pc.get("kept/apt-data/config.json");
        let w = &c["widgets"][0];
        assert_eq!((if pc.1 == "poe1" { w } else { &w["byGame"]["poe2"] })["buildRules"], theirs["buildRules"]);
        assert!(catch_up::note(&pc.0.join("kept")).unwrap().short.contains("now the one from the app you had"));
    });
}

#[test]
fn what_came_over_and_stayed_as_it_was_follows_todays() {
    each("came", |pc, g, _, _| {
        let first = another(g);
        let mut newer = first.clone();
        newer["presets"]["currency"]["line"] = json!(4);
        pc.todays(&newer);
        pc.came_over(&first);
        // As this app keeps it, with a price save of its own since.
        let mut mine = first.clone();
        mine["savedPricesAt"] = 99.into();
        pc.put(&pc.mine("settings.json"), &mine);
        assert!(pc.start()[0].contains("now the one from the app you had"));
        assert_eq!(pc.get(&pc.mine("settings.json"))["presets"]["currency"]["line"], 4);
        // One thing changed here: it stays.
        let pc = Pc::new("came-changed", pc.1);
        pc.todays(&newer);
        pc.came_over(&first);
        for (at, to) in [("/neversink/level", json!(2)), ("/presets/currency/line", json!(9))] {
            let mut mine = first.clone();
            *mine.pointer_mut(at).unwrap() = to;
            pc.put(&pc.mine("settings.json"), &mine);
            pc.put("kept/caught-up.json", &json!({ "done": true, "settings": true }));
            assert!(pc.start()[0].contains("stayed as you have it here"));
            assert_eq!(pc.get(&pc.mine("settings.json")), mine);
        }
    });
}

#[test]
fn the_same_in_both_is_left_alone() {
    each("same", |pc, g, _, _| {
        let mine = another(g);
        pc.todays(&mine);
        pc.put(&pc.mine("settings.json"), &mine);
        assert!(pc.start().is_empty());
        assert_eq!(pc.get(&pc.mine("settings.json")), mine);
        assert!(catch_up::note(&pc.0.join("kept")).is_none());
    });
}

#[test]
fn an_untouched_one_with_the_wrong_line_starts_afresh() {
    each("fresh", |pc, g, _, wrote| {
        pc.put("today/apt-data/config.json", &json!({ "configVersion": 18, "widgets": [] }));
        pc.put(&pc.mine("settings.json"), &wrote["fresh"]);
        pc.put(&pc.mine("settings.backup.json"), &wrote["fresh"]);
        assert!(pc.start()[0].contains("starts afresh"));
        assert!(pc.get(&pc.mine("settings.json")).is_null() && pc.get(&pc.mine("settings.backup.json")).is_null());
        assert_eq!(pc.aside("settings.json"), wrote["fresh"]);
        // With no app from before at all, and a new player's right ones.
        let pc = Pc::new("right", pc.1);
        let right = Config::fresh(g).save();
        pc.put(&pc.mine("settings.json"), &right);
        assert!(pc.start().is_empty());
        assert_eq!(pc.get(&pc.mine("settings.json")), right);
    });
}

#[test]
fn your_changes_stay_and_the_line_is_put_right() {
    each("hand", |pc, g, bad, wrote| {
        for with_todays in [false, true] {
            let pc = Pc::new(&format!("hand-{with_todays}"), pc.1);
            if with_todays { pc.todays(&another(g)) }
            pc.put(&pc.mine("settings.json"), &wrote["hand"]);
            pc.put(&pc.mine("history.json"), &wrote["handHistory"]);
            let said = pc.start();
            assert!(said.len() == 1 && said[0].contains("put right"), "{said:?}");
            let now = pc.get(&pc.mine("settings.json"));
            let right = woke_loot::json::of(&Config::fresh(g).presets.weights);
            assert_eq!((&now["presets"]["weights"]["need"], &now["presets"]["weights"]["flasks"]), (&right["need"], &right["flasks"]));
            // All else is as it was.
            let mut back = now.clone();
            back["presets"]["weights"]["need"] = wrote["hand"]["presets"]["weights"]["need"].clone();
            back["presets"]["weights"]["flasks"] = wrote["hand"]["presets"]["weights"]["flasks"].clone();
            assert_eq!(back, wrote["hand"]);
            // An undo doesn't bring it back.
            let h = pc.get(&pc.mine("history.json"));
            assert_eq!(h["steps"].as_array().unwrap().len(), 2);
            for s in h["steps"].as_array().unwrap() { for side in ["before", "after"] { assert!(need(&s[side]) != bad) } }
            assert_eq!((pc.aside("settings.json"), pc.aside("history.json")), (wrote["hand"].clone(), wrote["handHistory"].clone()));
        }
    });
}

#[test]
fn a_line_you_chose_stays_and_one_nobody_can_tell_is_said() {
    each("chosen", |pc, _, bad, wrote| {
        pc.put(&pc.mine("settings.json"), &wrote["chosen"]);
        pc.put(&pc.mine("history.json"), &wrote["chosenHistory"]);
        assert!(pc.start().is_empty());
        assert_eq!((need(&pc.get(&pc.mine("settings.json"))), pc.get(&pc.mine("settings.json"))), (bad, wrote["chosen"].clone()));
        // The oldest changes are gone from the history, or all of it.
        let mut short = wrote["handHistory"].clone();
        short["steps"].as_array_mut().unwrap().remove(0);
        for h in [short, Value::Null] {
            let pc = Pc::new("unsure", pc.1);
            pc.put(&pc.mine("settings.json"), &wrote["hand"]);
            if !h.is_null() { pc.put(&pc.mine("history.json"), &h) }
            assert!(pc.start()[0].contains("may hide too much gear"));
            assert_eq!(pc.get(&pc.mine("settings.json")), wrote["hand"]);
        }
    });
}

#[test]
fn a_filter_that_was_never_opened_keeps_the_right_line() {
    each("two", |pc, g, _, wrote| {
        pc.put(&pc.mine("settings.json"), &wrote["two"]);
        assert!(pc.start()[0].contains("put right"));
        let now = pc.get(&pc.mine("settings.json"));
        let t = tables(g);
        for v in [&now, &now["profiles"][1]["data"]] {
            let mut c = Config::read(v, g).own(g);
            c.settle(&t);
            assert_eq!(c.presets.weights, Config::fresh(g).presets.weights);
        }
    });
}

/// Each game on its own, and what can't be read yet is looked at again.
#[test]
fn one_game_doesnt_hold_up_the_other() {
    let all: Value = serde_json::from_str(BUILDS[0]).unwrap();
    let pc = Pc::new("both", "poe1");
    pc.todays(&another(Game::Poe1));
    for id in ["poe1", "poe2"] { pc.put(&format!("kept/loot/{id}/settings.json"), &all[id]["fresh"]) }
    let said = pc.start();
    assert!(said.len() == 2 && said[0].contains("PoE 1 loot filter is now") && said[1].contains("PoE 2 loot filter starts afresh"), "{said:?}");
    let pc = Pc::new("later", "poe2");
    pc.put(&pc.mine("settings.json"), &all["poe2"]["fresh"]);
    std::fs::create_dir_all(pc.0.join("today/apt-data")).unwrap();
    std::fs::write(pc.0.join("today/apt-data/config.json"), "{ half").unwrap();
    let go = || filter_again::once(&pc.0.join("kept"), || Some(pc.0.join("today")), |g| tables(g).into());
    assert!(go()[0].contains("wasn't compared") && !pc.get(&pc.mine("settings.json")).is_null());
    pc.todays(&another(Game::Poe2));
    assert!(go()[0].contains("now the one from the app you had"));
}
