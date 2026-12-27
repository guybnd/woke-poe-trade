//! Against what today's Config.ts makes of the same files (goldens/upgrade): the settings of every
//! release, used for a while, damaged, and from newer and older versions.
use serde_json::{Value, json};
use std::io::Read;
use woke_settings::upgrade::{Found, read};
use woke_settings::{Book, Game};

/// The lines asked for, each with its number.
fn lines(file: &str, want: impl Fn(usize) -> bool) -> Vec<(usize, Value)> {
    let mut text = String::new();
    let file = format!("{}/../../goldens/upgrade/{file}.ndjson.gz", env!("CARGO_MANIFEST_DIR"));
    flate2::read::GzDecoder::new(std::fs::File::open(file).unwrap()).read_to_string(&mut text).unwrap();
    text.lines().enumerate().filter(|(i, _)| want(*i)).map(|(i, l)| (i, serde_json::from_str(l).unwrap())).collect()
}
fn releases() -> Vec<Value> { lines("releases", |_| true).into_iter().map(|l| l.1).collect() }
/// The file of a case: a release's settings with its changes.
fn file(releases: &[Value], case: &Value) -> Value {
    let mut config = releases[case["seed"].as_u64().unwrap() as usize]["config"].clone();
    for op in case["ops"].as_array().unwrap() {
        let (last, way) = op["at"].as_array().unwrap().split_last().unwrap();
        let mut v = &mut config;
        for k in way { v = match k { Value::String(k) => &mut v[k], k => &mut v[k.as_u64().unwrap() as usize] } }
        match (last, op.get("to")) {
            (Value::String(k), Some(to)) if k == "+" && v.is_array() => v.as_array_mut().unwrap().push(to.clone()),
            (Value::String(k), Some(to)) => v[k] = to.clone(),
            (Value::String(k), None) => { v.as_object_mut().unwrap().shift_remove(k); }
            (k, Some(to)) => v[k.as_u64().unwrap() as usize] = to.clone(),
            (k, None) => { v.as_array_mut().unwrap().remove(k.as_u64().unwrap() as usize); }
        }
    }
    config
}
/// What today's app made of it, from what was written down as different.
fn answer(before: &Value, after: &Value) -> Value {
    let mut out = before.as_object().unwrap().clone();
    for k in after["gone"].as_array().unwrap() { out.shift_remove(k.as_str().unwrap()); }
    for (k, v) in after["top"].as_object().unwrap() { out.insert(k.clone(), v.clone()); }
    out.insert("widgets".into(), after["windows"].as_array().unwrap().iter().map(|w| w.as_u64().map_or_else(|| w.clone(), |i| before["widgets"][i as usize].clone())).collect());
    Value::Object(out)
}
fn differs(at: String, a: &Value, b: &Value, out: &mut Vec<String>) {
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => {
            for k in x.keys().chain(y.keys().filter(|k| !x.contains_key(*k))) { differs(format!("{at}.{k}"), x.get(k).unwrap_or(&json!("(not there)")), y.get(k).unwrap_or(&json!("(not there)")), out) }
        }
        (Value::Array(x), Value::Array(y)) if x.len() == y.len() => x.iter().zip(y).enumerate().for_each(|(i, (a, b))| differs(format!("{at}[{i}]"), a, b, out)),
        (Value::Number(x), Value::Number(y)) if x.as_f64() == y.as_f64() => {}
        _ if a == b => {}
        _ => out.push(format!("{at}: native {a:.120} / today {b:.120}")),
    }
}

fn check(name: &str, game: Game) {
    let releases = releases();
    // Somebody with every tool in each release of this game, and a few of all the others.
    let all = lines(&format!("upgrade-{name}"), |i| i == 0 || releases.get(i - 1).map_or(i % 34 == 0, |r| r["kind"] == "every tool" && r["game"] == name));
    let first = &all[0].1;
    let now = first["now"].as_i64().unwrap();
    // A new player's.
    let mut fresh = Book::of(game).default.clone();
    fresh.as_object_mut().unwrap().shift_remove("woke");
    let mut out = vec![];
    differs("new".into(), &fresh, &first["new"], &mut out);
    out.retain(|d| !d.contains("seenUntil"));
    assert!(out.is_empty(), "{out:?}");

    let (mut wrong, mut kinds) = (vec![], std::collections::BTreeMap::<String, usize>::new());
    // Where native is meant to do better, by why.
    let mut better = std::collections::BTreeMap::<&str, usize>::new();
    for (i, case) in all.iter().skip(1) {
        *kinds.entry(case["kind"].as_str().unwrap().into()).or_default() += 1;
        let before = file(&releases, case);
        let missing = |kind: &str| before["widgets"].as_array().is_some_and(|l| !l.iter().any(|w| w["wmType"] == kind));
        let mine = read(game, before.clone(), now);
        // Once more changes nothing, on what a page then holds.
        if let Found::Now { value, .. } | Found::Newer(value) = &mine {
            let again = read(game, value.clone(), now + 5);
            let same = match &again { Found::Now { value: v, moved } => !moved && v == value, Found::Newer(v) => v == value, Found::Unusable(_) => false };
            if !same { wrong.push(format!("{i}: twice isn't once: {}", case["ops"])) }
        }
        // Two windows with one number, one of them of a tool that's gone; or a number that is none.
        let id = |w: &Value| w["wmId"].to_string();
        let gone = |w: &Value| ["timer", "image-strip", "delve-grid"].iter().any(|t| w["wmType"] == *t);
        let list = before["widgets"].as_array().map_or(&[][..], |l| l);
        let shared = list.iter().any(|w| !gone(w) && list.iter().any(|g| gone(g) && id(g) == id(w)));
        let odd = list.iter().any(|w| w["wmId"].as_f64().is_none_or(|n| n > 9e15));
        let keeps_all = |value: &Value| list.iter().filter(|w| !gone(w) && !["stash-search", "woke-session-story", "woke-death-recap"].iter().any(|t| w["wmType"] == *t))
            .all(|w| value["widgets"].as_array().unwrap().iter().any(|m| m["wmType"] == w["wmType"] && id(m) == id(w)));
        // A Regex library whose list is text stops today's page as it moves the old Stash searches there ("".map,
        // apt-import.ts), and every setting is lost. Here that list counts as empty and all the rest stays.
        let mut listed = before.clone();
        for w in listed["widgets"].as_array_mut().into_iter().flatten().filter(|w| w["wmType"] == "woke-regex-library" && w["entries"].is_string()) { w["entries"] = json!([]) }
        let as_if_empty = |value: &Value| listed != before && list.iter().any(|w| w["wmType"] == "stash-search") && keeps_all(value) && matches!(read(game, listed.clone(), now), Found::Now { value: v, .. } if v == *value);
        // A new window of the same tool, with the same impossible number, isn't the player's own.
        let kinds_of = |v: &Value| v["widgets"].as_array().unwrap().iter().map(|w| w["wmType"].clone()).collect::<Vec<_>>();
        let new = case["after"] == "new" && case["notice"] == "upgrade-failed";
        let value = match (mine, case["notice"].as_str()) {
            (Found::Unusable(_), Some("upgrade-failed")) if new => continue,
            (Found::Unusable(_), None) if !case["stopped"].is_null() => { *better.entry("today's page doesn't start at all").or_default() += 1; continue }
            (Found::Now { .. } | Found::Newer(_), Some("upgrade-failed")) if missing("price-check") || missing("item-check") => { *better.entry("the price check or item info put back, everything else kept").or_default() += 1; continue }
            (Found::Now { value, .. }, None) if case["stopped"].is_null() => value,
            (Found::Newer(value), Some("newer")) => value,
            (Found::Now { value, .. }, Some("upgrade-failed")) if (shared || odd) && keeps_all(&value) => { *better.entry("a tool with a removed one's number stays").or_default() += 1; continue }
            (Found::Now { value, .. }, Some("upgrade-failed")) if as_if_empty(&value) => { *better.entry("old searches go into a library whose list was damaged").or_default() += 1; continue }
            (mine, notice) => { wrong.push(format!("{i} {}: native {:.150} / today {notice:?} {}; {}", case["kind"], format!("{mine:?}"), case["stopped"], case["ops"])); continue }
        };
        let mut today = answer(&before, &case["after"]);
        if case["timing"] == true {
            // Off only because the page heard of the game before it had the settings.
            let off = today["woke"]["off"].as_array_mut().unwrap();
            off.remove(off.iter().rposition(|o| o == "stacked-decks").unwrap());
            *better.entry("Stacked decks isn't switched off by chance").or_default() += 1;
        }
        let mut out = vec![];
        differs(String::new(), &value, &today, &mut out);
        // Expedition Solver's own keys here: Watch has one, and carrying another.
        let had = out.len();
        out.retain(|d| ![".keysJX: native true / today \"(not there)\"", ".hotkey: native \"Alt + J\" / today null", ".carryHotkey: native \"Alt + X\" / today \"Alt + U\"", ".carryHotkey: native \"Alt + X\" / today null"].iter().any(|k| d.ends_with(k)));
        if out.len() < had { *better.entry("the Expedition Solver's easier keys").or_default() += 1 }
        // A damaged number makes today's count of windows and steps "not a number" from then on.
        let had = out.len();
        out.retain(|d| !(d.contains(".wmId: native ") || d.contains(".woke.version: native 5 ")) || !(d.ends_with(" / today null") || d.ends_with(" / today 1e+300")) || d.contains("native null"));
        out.retain(|d| !(d.contains(".pinned[") && (d.ends_with(" / today null") || d.ends_with(" / today 1e+300"))));
        if out.is_empty() && had > 0 { *better.entry("new windows and steps get their number").or_default() += 1 }
        if !out.is_empty() && (shared || odd) && keeps_all(&value) && (!keeps_all(&today) || kinds_of(&value) != kinds_of(&today)) {
            *better.entry("a tool with a removed one's number stays").or_default() += 1;
            continue
        }
        if !out.is_empty() { wrong.push(format!("{i} {}: {}\n      {:.900}", case["kind"], out.iter().take(6).cloned().collect::<Vec<_>>().join("\n      "), case["ops"].to_string())) }
    }
    println!("{name}: {} files {kinds:?}; {} the same as today's but for {better:?}", all.len() - 1, all.len() - 1 - wrong.len());
    for w in wrong.iter().take(if std::env::var_os("ALL").is_some() { 999 } else { 20 }) { println!("  {w}") }
    assert!(wrong.is_empty(), "{name}: {} of {} differ", wrong.len(), all.len() - 1);
    // Of a release, used, damaged, newer, older and without a version.
    assert_eq!(kinds.len(), 6, "{kinds:?}");
}

#[test]
fn the_expedition_solver_gets_its_easier_keys_once() {
    for game in [Game::Poe1, Game::Poe2] {
        // Its Watch, carry and read key, and what else has a key: what they are then.
        let after = |watch: Value, carry: Value, read_key: &str, other: Value| {
            let mut v = Book::of(game).default.clone();
            v["widgets"].as_array_mut().unwrap().extend([
                json!({ "wmId": 90, "wmType": "woke-runeshape-scan", "wmFlags": [], "hotkey": watch, "scanHotkey": read_key, "carryHotkey": carry }),
                json!({ "wmId": 91, "wmType": "woke-trade", "wmFlags": [], "keys": [{ "key": other }] }),
            ]);
            let Found::Now { value, moved: true } = read(game, v, 0) else { panic!("not read") };
            value
        };
        let solver = |v: &Value| v["widgets"].as_array().unwrap().iter().find(|w| w["wmId"] == 90).unwrap().clone();
        let keys = |v: &Value| { let w = solver(v); (w["hotkey"].clone(), w["carryHotkey"].clone()) };
        let (none, j, x, u) = (Value::Null, json!("Alt + J"), json!("Alt + X"), json!("Alt + U"));
        for (watch, carry, read_key, other, want) in [
            (&none, &u, "Alt + Q", &none, (&j, &x)),
            // Watch on Alt + J by hand.
            (&j, &u, "Alt + Q", &none, (&j, &x)),
            // Changed or cleared.
            (&json!("F7"), &json!("Alt + G"), "Alt + Q", &none, (&json!("F7"), &json!("Alt + G"))),
            (&none, &none, "Alt + Q", &none, (&j, &none)),
            // In use, by another tool or by the Solver itself.
            (&none, &u, "Alt + Q", &json!("J + Alt"), (&j, &x)),
            (&none, &u, "Alt + Q", &j, (&none, &x)),
            (&none, &u, "Alt + Q", &x, (&j, &u)),
            (&none, &u, "Alt + J", &none, (&none, &x)),
            (&x, &u, "Alt + Q", &none, (&x, &u)),
        ] {
            let got = keys(&after(watch.clone(), carry.clone(), read_key, other.clone()));
            assert_eq!((&got.0, &got.1), want, "{game:?}: {watch} {carry} {read_key} {other}");
        }
        // Cleared or put back to the old one after that, they stay.
        let mut v = after(none.clone(), u.clone(), "Alt + Q", none.clone());
        let w = v["widgets"].as_array_mut().unwrap().iter_mut().find(|w| w["wmId"] == 90).unwrap();
        (w["hotkey"], w["carryHotkey"]) = (none.clone(), u.clone());
        assert_eq!(read(game, v.clone(), 0), Found::Now { value: v, moved: false });
    }
}
/// Session story had the summary after a map and the bar during one. Sessions has them now, as big and where they were.
#[test]
fn the_old_summary_and_bar_stay_as_they_were_set() {
    let set = json!({ "glance": false, "glanceShow": "run", "glancePos": { "x": 0.2, "y": 0.9 }, "chipSeconds": 15, "chipPos": { "x": 0.7, "y": 0.4 }, "chipSize": { "w": 520, "h": 210 }, "chipPlace": "off" });
    let releases = releases();
    for game in [Game::Poe1, Game::Poe2] {
        let release = releases.iter().rev().find(|r| r["config"]["widgets"].as_array().is_some_and(|l| l.iter().any(|w| w["wmType"] == "woke-session-story"))).expect("a release with Session story");
        let mut old = release["config"].clone();
        let story = old["widgets"].as_array_mut().unwrap().iter_mut().find(|w| w["wmType"] == "woke-session-story").unwrap();
        for (k, v) in set.as_object().unwrap() { story[k] = v.clone() }
        let Found::Now { value, .. } = read(game, old, 0) else { panic!("not read") };
        let list = value["widgets"].as_array().unwrap();
        assert!(!list.iter().any(|w| w["wmType"] == "woke-session-story"));
        let sessions = list.iter().find(|w| w["wmType"] == "woke-session-analytics").unwrap();
        for k in ["glance", "glanceShow", "glancePos", "chipSeconds", "chipPos", "chipSize"] { assert_eq!(sessions[k], set[k], "{k}") }
        assert_eq!(sessions["afterMap"], false);
    }
}

#[test] fn poe1() { check("poe1", Game::Poe1) }
#[test] fn poe2() { check("poe2", Game::Poe2) }
