//! What Boss runs answers in the Ctrl + Space search, against today's (goldens/search).
#[path = "../../../search/tests/common/mod.rs"]
mod common;
use common::App;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use woke_boss_runs::feature::KIND;
use woke_boss_runs::offers;
use woke_search_rows::{Card, Cx};

/// `tool`: its settings; none while it's off.
fn ask(app: &App, typed: &str, tool: Option<Value>) -> Vec<Card> {
    let settings = |k: &str| (k == KIND).then(|| tool.clone()).flatten();
    app.ask(|a| {
        let cx = Cx { on: &|k| k == KIND && tool.is_some(), tool: &settings, rates: a.cx.rates.clone(), ..a.cx };
        offers::all().iter().flat_map(|o| o.look_up(typed, &cx)).collect()
    })
}
/// What says nothing goes, and 1 and 1.0 are the same.
fn even(v: &Value) -> Value {
    match v {
        Value::Number(n) => json!((n.as_f64().unwrap() * 1e9).round() / 1e9),
        Value::Object(o) => o.iter().filter(|(_, v)| !v.is_null() && **v != false).map(|(k, v)| (k.clone(), even(v))).collect(),
        Value::Array(l) => l.iter().map(even).collect(),
        v => v.clone(),
    }
}
/// Those that find a boss, and some that don't.
const ONE: &[&str] = &[
    "awakened enlighten", "maven", "shaper", "nightmare", "uber elder", "forbidden", "watcher", "betrayal", "viscera", "thread", "orb of", "watcher's eye", "witch", "forbidden flame", "syndicate",
    "timeless", "awakener", "orb of dominance", "the d", "vaal", "vaal ", "watc", "mark", "", "leather belt", "tower", "breach farmer", "unique boots", "discord", "orb", "incubator", "kaom",
    "vaal orb", "brother", "valdo mageblood", "impale meaning", "book of skill", "simulacrum", "the doc", "vaal r", "mag",
];
const TWO: &[&str] = &[
    "morior", "breach", "expedition", "pale sovereign", "arbiter", "zarokh", "trialmaster", "breachstone", "ancient crisis fragment", "arbiter of ash", "xesht", "olroth", "divi", "divin", "ligh",
    "light", "brea", "", "heavy belt", "tablet", "breach farmer", "sekhema", "unique boots", "charm", "sacrificial heart", "orb", "logbook mods", "juice advisor", "vaal mace", "blood mist", "orb of",
    "vaal orb", "trial of chaos", "tribulation", "last death", "breach tablet 10 us",
];
#[test]
fn as_today() {
    for (game, words) in [("poe1", ONE), ("poe2", TWO)] {
        let app = App::new(game);
        let searches = app.searches.of(words);
        let (mut wrong, mut kinds) = (vec![], BTreeMap::<&str, usize>::new());
        for l in &searches {
            let q = l["q"].as_str().unwrap();
            // Found with the tool's own entry in the settings, as it was placed.
            let ours: Vec<Value> = ask(&app, q, Some(json!({}))).iter().map(|c| even(&serde_json::to_value(c).unwrap())).collect();
            let mine = ["boss:", "drop:", "nightmare:", "poe2-boss:", "poe2-drop:"];
            let of = |c: &Value| mine.iter().find(|m| c["id"].as_str().is_some_and(|id| id.starts_with(**m))).copied();
            let today: Vec<Value> = l["found"].as_array().unwrap().iter().flat_map(|s| s["entries"].as_array().unwrap()).map(|e| &e["card"]).filter(|c| of(c).is_some()).map(even).collect();
            for c in &today { *kinds.entry(of(c).unwrap()).or_default() += 1 }
            // The groups stand elsewhere in the list, each in its own order.
            let sorted = |l: &[Value]| { let mut l = l.to_vec(); l.sort_by_key(|c| c["group"].as_str().map(String::from)); l };
            if sorted(&ours) != sorted(&today) { wrong.push(format!("{q:?}\n  ours  {}\n  today {}", json!(sorted(&ours)), json!(sorted(&today)))) }
        }
        println!("{kinds:?}");
        assert!(kinds.values().sum::<usize>() >= 17);
        assert!(wrong.is_empty(), "{} of {} differ\n{}", wrong.len(), searches.len(), wrong.iter().take(4).map(|w| w.chars().take(6000).collect::<String>()).collect::<Vec<_>>().join("\n"));
    }
}
#[test]
fn off_and_own_numbers() {
    let app = App::new("poe1");
    let ids = |q: &str, tool: Option<Value>| ask(&app, q, tool).into_iter().map(|c| c.id).collect::<Vec<_>>();
    // Off: bosses are still known, the Nightmare maps and the button aren't there.
    assert!(ids("nightmare", None).is_empty());
    assert_eq!(ids("t17 maps", Some(json!({}))), ["nightmare:all"]);
    assert_eq!(ids("Nightmare of", Some(json!({}))), ["nightmare:all"]);
    assert_eq!(ids("catarina", Some(json!({}))).iter().filter(|i| i.starts_with("nightmare")).collect::<Vec<_>>(), ["nightmare:nightmare-ziggurat"]);
    let maven = &ask(&app, "uber maven", None)[0];
    assert_eq!((&*maven.id, maven.actions.iter().map(|a| &*a.label).collect::<Vec<_>>()), ("boss:uber-maven", vec!["Drop rate source", "poedb"]));
    let malachai = |tool| ask(&app, "malachai's mark", tool).into_iter().find(|c| c.id == "drop:Malachai's Mark");
    assert!(malachai(None).is_none());
    // The player's own rate, and no word of an estimate.
    let own = malachai(Some(json!({ "rates": { "nightmare-abomination": { "Malachai's Mark": 0.25 } }, "ownEntry": true, "plannedRuns": 1 }))).unwrap();
    assert_eq!(own.sections[1].rows[0].label, "Abomination Map · 25% a kill");
    let map = &ask(&app, "abomination", Some(json!({ "nightmareFrags": 4 })))[0];
    assert!(map.sections.last().unwrap().text[0].contains("4 fragments a kill"));
    // It counts as the entry, whatever the tool leaves out.
    assert_eq!(map.sections[0].rows[0].label, "Entry: Nightmare Map");
    assert!(ask(&app, "the", Some(json!({}))).is_empty());
}
