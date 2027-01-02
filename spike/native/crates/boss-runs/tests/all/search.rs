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
fn ask(app: &App, typed: &str, tool: Option<Value>) -> Vec<Card> { ask_with(app, typed, tool, false) }
/// `looked_up`: unidentified copies sell for what poe.ninja says, which today's app falls back to.
fn ask_with(app: &App, typed: &str, tool: Option<Value>, looked_up: bool) -> Vec<Card> {
    let settings = |k: &str| (k == KIND).then(|| tool.clone()).flatten();
    app.ask(|a| {
        let book = a.cx.prices;
        let unid = |n: &str| looked_up.then(|| book.of(n)).flatten();
        let cx = Cx { unid: &unid, on: &|k| k == KIND && tool.is_some(), tool: &settings, rates: a.cx.rates.clone(), ..a.cx };
        offers::all().iter().flat_map(|o| o.look_up(typed, &cx)).collect()
    })
}
/// What says nothing goes, and 1 and 1.0 are the same.
fn even(v: &Value) -> Value {
    match v {
        Value::Number(n) => json!((n.as_f64().unwrap() * 1e9).round() / 1e9),
        Value::Object(o) => o.iter().filter(|(_, v)| !v.is_null() && **v != false).map(|(k, v)| (k.clone(), even(v))).collect(),
        Value::Array(l) => l.iter().map(even).collect(),
        // Names have the game's capitals now, also inside a sentence.
        Value::String(s) => s.to_lowercase().into(),
        v => v.clone(),
    }
}
/// Its line on the rates also said how many kills players had counted.
fn without_kills(card: &Value) -> Value {
    let text = card.to_string();
    let mut parts = text.split(" kills. Jewels");
    let mut out = parts.next().unwrap().to_string();
    for p in parts { out.truncate(out.rfind(", ").unwrap()); out.push_str(". Jewels"); out.push_str(p) }
    serde_json::from_str(&out).unwrap()
}
/// Those that find a boss, and some that don't.
const ONE: &[&str] = &[
    "awakened enlighten", "maven", "shaper", "nightmare", "uber elder", "forbidden", "watcher", "betrayal", "viscera", "thread", "orb of", "watcher's eye", "witch", "forbidden flame", "syndicate",
    "timeless", "awakener", "orb of dominance", "the d", "vaal", "vaal ", "watc", "mark", "", "leather belt", "tower", "breach farmer", "unique boots", "discord", "orb", "incubator", "kaom",
    "vaal orb", "brother", "valdo mageblood", "impale meaning", "book of skill", "simulacrum", "the doc", "vaal r", "mag",
];
#[test]
fn as_today() {
    {
        let app = App::new("poe1");
        let searches = app.searches.of(ONE);
        let (mut wrong, mut kinds) = (vec![], BTreeMap::<&str, usize>::new());
        for l in &searches {
            let q = l["q"].as_str().unwrap();
            // Found with the tool's own entry in the settings, as it was placed.
            let ours: Vec<Value> = ask_with(&app, q, Some(json!({})), true).iter().map(|c| even(&serde_json::to_value(c).unwrap())).collect();
            let mine = ["boss:", "drop:", "nightmare:"];
            let of = |c: &Value| mine.iter().find(|m| c["id"].as_str().is_some_and(|id| id.starts_with(**m))).copied();
            let today: Vec<Value> = l["found"].as_array().unwrap().iter().flat_map(|s| s["entries"].as_array().unwrap()).map(|e| &e["card"]).filter(|c| of(c).is_some()).map(|c| even(&without_kills(c))).collect();
            for c in &today { *kinds.entry(of(c).unwrap()).or_default() += 1 }
            // The groups stand elsewhere in the list, each in its own order.
            let sorted = |l: &[Value]| { let mut l = l.to_vec(); l.sort_by_key(|c| c["group"].as_str().map(String::from)); l };
            // Sublime Vision has no price there: no sum now, where today's leaves it out without a word.
            // And today's doesn't know The Dark Seer goes by its roll.
            let summed = |l: Vec<Value>| -> Vec<Value> { l.into_iter().filter(|c| c["id"] != "boss:uber-shaper" && c["id"] != "drop:the dark seer").collect() };
            // One without its unidentified price said "Depends on the roll".
            let today: Vec<Value> = serde_json::from_str(&json!(today).to_string().replace("\",\"value\":\"depends on the roll\"", " · unidentified\",\"value\":\"—\"")
                .replace("jewels count at their unidentified price", "unidentified uniques count at their trade price")).unwrap();
            let (ours, today) = (summed(ours), summed(today));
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
    assert_eq!((&*maven.id, maven.actions.iter().map(|a| &*a.label).collect::<Vec<_>>()), ("boss:uber-maven", vec!["Drop Rate Source", "poedb"]));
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
#[test]
fn lineage_gems_say_where_they_drop() {
    let app = App::new("poe2");
    let on = || Some(json!({}));
    let top = ask(&app, "lineage gems", on());
    assert_eq!((top.len(), &*top[0].group), (5, "Lineage Gems, Top 5 by Price"));
    assert!(top.iter().all(|c| c.sub.contains("drops ")), "{:?}", top.iter().map(|c| &c.sub).collect::<Vec<_>>());
    let c = &ask(&app, "rakiata's flow", on())[0];
    assert_eq!((&*c.name, &*c.actions[0].label), ("Rakiata's Flow drops from Manoki, the Chosen", "All Lineage Gems, in Boss Runs"));
    let said = serde_json::to_string(c).unwrap();
    assert!(said.contains("Relevant Atlas Modifiers") && said.contains("~2%"), "{said}");
    assert!(ask(&App::new("poe1"), "lineage gems", on()).is_empty());
}
#[test]
fn a_boss_is_found_by_its_map() {
    let app = App::new("poe2");
    assert_eq!(ask(&app, "sprawling jungle", Some(json!({})))[0].name, "Medved, the Fallen Seer");
    // What drops all over has no boss as its source.
    assert!(ask(&app, "exceptional verisium", Some(json!({}))).is_empty());
    assert!(ask(&App::new("poe1"), "sprawling jungle", Some(json!({}))).is_empty());
}
#[test]
fn a_kill_has_no_sum_without_its_unidentified_prices() {
    for (game, typed, drop) in [("poe1", "uber maven", "Impossible Escape"), ("poe2", "the arbiter of ash", "Morior Invictus")] {
        let app = App::new(game);
        let card = |looked_up| serde_json::to_string(&ask_with(&app, typed, None, looked_up)[0]).unwrap();
        let (not, yes) = (card(false), card(true));
        assert!(not.contains("No unidentified price: ") && not.contains(drop) && not.contains(" · Unidentified\",\"value\":\"—\"") && !not.contains("Loot per Kill ("), "{not}");
        if game == "poe1" { assert!(yes.contains("Loot per Kill (") && yes.contains(" · Unidentified") && !yes.contains("No unidentified price"), "{yes}") }
    }
}
/// One the player added to a Nightmare map's drops counts at its unidentified price too; at a price of their own it isn't called unidentified.
#[test]
fn an_added_drop_has_its_unidentified_price() {
    let app = App::new("poe1");
    let row = |more: Value| {
        let mut tool = json!({ "extraDrops": { "nightmare-abomination": [{ "name": "Impossible Escape", "qty": 1 }] } });
        tool.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        let card = ask_with(&app, "abomination", Some(tool), true).into_iter().find(|c| c.id == "nightmare:nightmare-abomination").unwrap();
        card.sections.into_iter().flat_map(|s| s.rows).find(|r| r.label.starts_with("Impossible Escape")).unwrap()
    };
    let (found, mine) = (row(json!({})), row(json!({ "priceModes": { "Impossible Escape": "custom" }, "customPrices": { "Impossible Escape": 50 } })));
    assert!(found.label.ends_with("· Unidentified") && found.chaos.is_some(), "{found:?}");
    assert!(!mine.label.contains("Unidentified") && mine.chaos == Some(50.), "{mine:?}");
}
