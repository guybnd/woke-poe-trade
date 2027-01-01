//! Everything Map mods works out, against today's app in both games
//! (goldens/map-mods writes what it gives).
use flate2::read::GzDecoder;
use serde_json::{Value, json};
use std::collections::HashSet;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use woke_core::{Game, GameData};
use woke_map_mods::bonus::{self, Bonus, Bonuses, RowBonus};
use woke_map_mods::entry::{self, Entry, Old};
use woke_map_mods::lists::Lists;
use woke_map_mods::plan::{self, Plan, Texts};
use woke_map_mods::poe2::{self, juice, plan as plan2, trials::{self, Trials}};
use woke_map_mods::search::{self, Ground, Number};
use woke_map_mods::token::{Around, Builder, Input, OR, Search};
use woke_map_mods::card;
use woke_price::maps::check::{Verdict, heist_rows};
use woke_price::maps::poe2::{Tab, WaystoneMods};
use woke_price::maps::settings::{Goal, HIGH_VALUE, Mode, Ratings};

fn native() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().find(|p| p.join("goldens").is_dir()).expect("spike folder").to_path_buf() }
fn public() -> PathBuf { native().join("../../renderer/public") }
fn file(name: &str) -> Vec<u8> { std::fs::read(public().join("data").join(name)).unwrap() }
fn lines(game: &str) -> Vec<Value> {
    let f = std::fs::File::open(native().join(format!("goldens/map-mods/map-mods-{game}.ndjson.gz"))).expect("goldens");
    BufReader::new(GzDecoder::new(f)).lines().map(|l| serde_json::from_str(&l.unwrap()).unwrap()).collect()
}
/// 9 and 9.0 are one number.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(a), Value::Number(b)) => a.as_f64() == b.as_f64(),
        (Value::Array(a), Value::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same(a, b)),
        (Value::Object(a), Value::Object(b)) => a.len() == b.len() && a.iter().all(|(k, v)| b.get(k).is_some_and(|w| same(v, w))),
        // Names have the game's capitals now, also inside a list of them.
        (Value::String(a), Value::String(b)) => a.to_lowercase() == b.to_lowercase(),
        _ => a == b,
    }
}
#[derive(Default)]
struct Told { wrong: usize, seen: usize }
impl Told {
    fn hold(&mut self, what: impl std::fmt::Display, mine: Value, today: &Value) {
        self.seen += 1;
        if same(&mine, today) { return }
        self.wrong += 1;
        if self.wrong <= 8 { println!("{what}\n  mine  {mine}\n  today {today}") }
    }
    fn end(self, least: usize) { println!("{} compared, {} wrong", self.seen, self.wrong); assert!(self.seen >= least); assert_eq!(self.wrong, 0) }
}
fn all_of(s: &Search) -> Value {
    json!({ "text": s.text, "length": s.len(), "tooLong": s.too_long, "missing": s.missing, "tokens": s.tokens.iter().cloned().map(|(m, t)| (m, json!(t))).collect::<serde_json::Map<_, _>>(), "dropped": s.dropped })
}
fn ratings(v: &Value) -> Ratings { serde_json::from_value(v.clone()).unwrap() }
fn mode(v: &Value) -> Mode { match v.as_str() { Some("heist") => Mode::Heist, Some("charts") => Mode::Charts, _ => Mode::Maps } }
fn verdict(v: Verdict) -> &'static str { match v { Verdict::Skip => "skip", Verdict::Careful => "careful", Verdict::Run => "run" } }
fn window(profile: &Value) -> Value { json!({ "wmType": "woke-map-mods", "wmFlags": [], "activeProfile": profile["id"], "profiles": [profile] }) }
fn entry_line(told: &mut Told, g: &Value, heist: &std::collections::HashMap<String, String>) {
    let mut w = g["entry"].clone();
    entry::fill(&mut w, Some(&Old { check: &g["check"], heist }));
    told.hold("entry", w.clone(), &g["now"]);
    entry::fill_poe2(&mut w);
    // The old app rated two waystone mods Care for everybody. Here nothing is rated until the player does it.
    let mut today = g["poe2"].clone();
    if g["entry"]["poe2"]["waystone"].is_null() {
        let r = today["waystone"]["ratings"].as_object_mut().unwrap();
        for two in ["#% maximum Player Resistances", "Players have #% less Recovery Rate of Life and Energy Shield"] { assert_eq!(r.remove(two), Some(json!("warn"))) }
    }
    told.hold("its PoE 2 part", w["poe2"].clone(), &today);
    let once = w.clone();
    entry::fill(&mut w, Some(&Old { check: &g["check"], heist }));
    entry::fill_poe2(&mut w);
    assert_eq!(w, once, "filled in twice it's the same");
}

#[test]
fn poe1() {
    let data = GameData::load(&public(), Game::Poe1).unwrap();
    let lists = Lists::new(&data);
    let ground = Ground::new(&lists);
    let bonuses = Bonuses::read(&file("map-bonuses.json")).unwrap();
    let universe = plan::universe(&bonuses, &lists);
    let texts = Texts::default();
    let mut told = Told::default();
    for g in lines("poe1") {
        if g["lists"].is_object() {
            let mut t17: Vec<&String> = lists.t17.iter().collect();
            t17.sort_by_key(|t| t.encode_utf16().collect::<Vec<_>>());
            told.hold("lists", json!({ "maps": lists.maps, "heist": lists.heist, "charts": lists.charts, "t17": t17, "names": lists.names.len() }), &g["lists"]);
        } else if g["profile"].is_object() {
            let own = Entry::new(window(&g["profile"])).unwrap();
            let mode = mode(&g["mode"]);
            let s = search::of_profile(&data, &lists, &ground, mode, own.set.profile().ratings(mode), &own.options(mode));
            told.hold(format!("search {}", g["profile"]), all_of(&s), &g["search"]);
        } else if g["line"].is_string() {
            let mods = bonuses.of_line(&lists, g["line"].as_str().unwrap(), g["t17"] == true);
            let row = RowBonus::new(&mods).map(|r| json!({ "d": r.drops, "r": r.rarity, "p": r.pack, "more": r.more.iter().map(|m| json!({ "kind": m.what.key(), "pct": m.pct, "t17": m.t17 })).collect::<Vec<_>>() }));
            told.hold(&g["line"], json!(row), &g["bonus"]);
            told.hold("sorted", g["sort"].as_array().unwrap().iter().map(|s| { let b = Bonus::of(s[0].as_str().unwrap()).unwrap(); json!([b.key(), bonus::sort_value(&mods, b), bonus::wants(&mods, b)]) }).collect(), &g["sort"]);
            told.hold("tip", json!(bonus::tip(&mods, &bonuses.built)), &g["tip"]);
        } else if g["plan"].is_object() {
            let farming: Goal = serde_json::from_value(g["farming"].clone()).unwrap();
            let p = Plan::read(&g["plan"], farming);
            let ratings = ratings(&g["ratings"]);
            let rows = plan::rows(&bonuses, &lists, p.goal);
            let ticked = rows.iter().filter(|r| plan::is_ticked(r, &p.counts, &ratings)).map(|r| r.key.clone()).collect();
            let avoid = plan::rated_avoid(&bonuses, &lists, &rows, &ratings);
            let s = plan::stash_t17(&rows, &ticked, &p, &avoid, &universe, &lists.names, &texts);
            told.hold("plan", json!({
                "goal": p.goal.key(), "rows": rows.iter().map(|r| json!([r.key, r.value, r.prefix, r.lines])).collect::<Vec<_>>(), "ticked": rows.iter().filter(|r| ticked.contains(&r.key)).map(|r| &r.key).collect::<Vec<_>>(),
                "problem": plan::problem(&rows, &ticked, &p.counts), "search": [json!(s.text), json!(s.too_long), json!(s.problem), json!(s.least)], "trade": plan::trade_t17(&rows, &ticked, &p, &avoid),
            }), &json!({ "goal": g["goal"], "rows": g["rows"], "ticked": g["ticked"], "problem": g["problem"], "search": g["search"], "trade": g["trade"] }));
        } else if g["card"].is_string() {
            let item = woke_core::parse(&data, g["text"].as_str().unwrap()).unwrap();
            let own = Entry::new(window(&json!({ "id": 1, "name": "D", "ratings": {}, "mins": { "quantity": 90, "rarity": 40, "quality": 10, "maps": 5, "packSize": 20 }, "minsAny": g["any"] }))).unwrap();
            let c = card::map(&data, &item, &own);
            // The goldens' profile is a fresh one: its rating of two bosses counts.
            let fresh = Entry { set: Default::default(), ..own.clone() };
            let juice = card::map(&data, &item, &fresh).check.juice.map(card::juice_word);
            told.hold(&g["card"], json!([c.name, c.sub, juice, c.goals.map(|all| all.iter().map(|x| json!([x.label, x.need, x.value, x.met()])).collect::<Vec<_>>())]), &json!([g["name"], g["sub"], g["juice"], g["goals"]]));
        } else { entry_line(&mut told, &g, heist_rows(&data)) }
    }
    told.end(600);
}

#[test]
fn poe2() {
    let data = GameData::load(&public(), Game::Poe2).unwrap();
    let mods = WaystoneMods::read(&file("poe2/waystone-mods.json")).unwrap();
    let trials = Trials::read(&file("poe2/trials.json")).unwrap();
    let texts = Texts::default();
    let mut told = Told::default();
    let tip = |t: poe2::Tip| json!([t.head, t.text, t.notes]);
    // PoE 2's search box finds nothing by a line's start or end, which the old app's searches had: those differ.
    let ends = |t: &str| t.contains(['^', '$']);
    for g in lines("poe2") {
        if g["tab"].is_string() {
            let tablets = g["tab"] == "tablet";
            let list = if tablets { &mods.tablet.mods } else { &mods.waystone.mods };
            let mins: Vec<(Number, f64)> = Number::ALL.into_iter().filter_map(|n| Some((n, g["mins"][n.key()].as_f64().filter(|_| !tablets)?))).collect();
            let s = search::of_waystones(list, tablets, &ratings(&g["ratings"]), g["highlight"] == "bad", g["autoTrim"] == true, &mins);
            assert!(!ends(&s.text), "{}", s.text);
            if !ends(g["search"]["text"].as_str().unwrap()) { told.hold(format!("search {}", g["ratings"]), all_of(&s), &g["search"]) }
        } else if g["tips"].is_object() {
            told.hold("tips", json!({ "waystone": mods.waystone.mods.iter().map(|m| tip(poe2::waystone_tip(m))).collect::<Vec<_>>(), "tablet": mods.tablet.mods.iter().map(|m| tip(poe2::tablet_tip(m))).collect::<Vec<_>>() }), &g["tips"]);
        } else if g["trade"].is_array() {
            told.hold("trade ids", mods.waystone.mods.iter().map(|m| json!(plan2::trade_id(&data, m))).collect(), &g["trade"]);
        } else if g["plan"].is_object() {
            let p = plan2::Plan::read(&g["plan"]);
            let ratings = ratings(&g["ratings"]);
            let all = &mods.waystone.mods;
            let rows = plan2::rows(all, p.goal);
            let avoid = plan2::rated_avoid(all, &rows, &ratings);
            let mut t = plan2::ticks(&rows, &p, &ratings, all, &avoid, &texts);
            let s = plan2::stash_waystones(&t.seen, &t.ticked, &p, all, &avoid, &texts);
            let keys = |of: &HashSet<String>| rows.iter().filter(|r| of.contains(&r.key)).map(|r| r.key.clone()).collect::<Vec<_>>();
            let traded = |rows: &[plan::Row]| rows.iter().map(|r| plan::Row { trade: plan2::trade_id(&data, &all[r.at]), ..r.clone() }).collect::<Vec<_>>();
            t.seen = traded(&t.seen);
            assert!(!ends(&s.text), "{}", s.text);
            let found = if g["search"][0].as_str().is_some_and(ends) { g["search"].clone() } else { json!([s.text, s.too_long, s.problem, s.least]) };
            told.hold("plan", json!({
                "goal": p.goal.key(), "rows": rows.iter().map(|r| json!([r.key, r.value, r.prefix, r.desecrated])).collect::<Vec<_>>(), "ticked": keys(&t.ticked), "left": keys(&t.left),
                "problem": plan::problem(&t.seen, &t.ticked, &p.counts), "search": found, "query": plan2::trade_waystones(&t.seen, &t.ticked, &p, &traded(&avoid)),
            }), &json!({ "goal": g["goal"], "rows": g["rows"], "ticked": g["ticked"], "left": g["left"], "problem": g["problem"], "search": g["search"], "query": g["query"] }));
        } else if g["juice"].is_string() {
            let goal = juice::goal(g["juice"].as_str().unwrap());
            let (tablet, waystone) = juice::mods(goal, &mods);
            told.hold(&g["juice"], json!({ "juice": goal.id, "label": goal.label, "words": goal.words, "tablet": tablet.iter().map(|m| [juice::name(m), juice::tablet_line(m)]).collect::<Vec<_>>(), "waystone": waystone.iter().map(|m| juice::waystone_line(m)).collect::<Vec<_>>() }), &g);
        } else if g["chaos"].is_array() {
            told.hold("trials", json!({ "chaos": trials.chaos.iter().map(|f| json!([f.name, f.tiers.iter().map(|t| json!([t.tier, f.danger(t.tier).word()])).collect::<Vec<_>>()])).collect::<Vec<_>>(), "afflictions": trials.afflictions.iter().map(|a| [a.name.as_str(), trials::danger_of(&a.name).word()]).collect::<Vec<_>>() }), &g);
        } else if g["card"].is_string() {
            let mut w = window(&json!({ "id": 1, "name": "D" }));
            w["poe2"] = g["set"].clone();
            let c = card::waystone(g["text"].as_str().unwrap(), &mods, &Entry::new(w).unwrap()).unwrap();
            // The old app rated no tablet mod by itself. Here the High value ones are Good until the player says otherwise.
            let mut today = g["mods"].clone();
            if c.tab == Tab::Tablet {
                for m in today.as_array_mut().unwrap() {
                    let high = m[1].as_str().is_some_and(|k| HIGH_VALUE.contains(&k) && g["set"]["tablet"]["ratings"][k].is_null());
                    if high { assert_eq!(m[2], "ok"); m[2] = json!("good") }
                }
            }
            let facts = [g["base"].as_str().filter(|b| g["name"] != **b).unwrap_or("").to_owned(), g["uses"].as_f64().map_or(String::new(), |n| format!("{n} {} left", if n == 1. { "use" } else { "uses" }))];
            told.hold(&g["card"], json!([c.tab == Tab::Tablet, c.name, c.facts, verdict(c.verdict), c.headline, c.lines.iter().map(|l| json!([l.text, l.family.as_ref().map(|f| f.key()), l.rating])).collect::<Vec<_>>(), c.mins.iter().map(|m| json!([m.0.key(), m.1, c.value(m.0), c.meets(m.0)])).collect::<Vec<_>>()]),
                &json!([g["text"].as_str().unwrap().contains("Tablet"), g["name"], facts.iter().filter(|f| !f.is_empty()).cloned().collect::<Vec<_>>().join(" · "), g["verdict"], g["headline"], today, g["mins"]]));
        } else { entry_line(&mut told, &g, &Default::default()) }
    }
    told.end(120);
}

/// With mods left out one by one, a search that keeps the texts of the last is the one made from nothing.
#[test]
fn texts_kept_are_the_shortest_still() {
    let maps = Lists::new(&GameData::load(&public(), Game::Poe1).unwrap()).maps;
    let two = WaystoneMods::read(&file("poe2/waystone-mods.json")).unwrap();
    // Every other one as a mod that also reads otherwise, as those that can roll one do.
    let tablets: Vec<String> = two.tablet.mods.iter().enumerate().map(|(i, m)| { let all = m.lines.join("\n"); if i % 2 == 0 { format!("{all}{OR}{}", all.replacen('#', "an", 1).replace("Map", "Maps")) } else { all } }).collect();
    for (universe, step, least, ends) in [(maps, 8, 3, true), (tablets, 2, 6, false)] {
        let on = Around { universe: &universe, extra: &[], least, ends };
        let picked: Vec<String> = universe.iter().step_by(step).cloned().collect();
        let (avoid, want) = picked.split_at(picked.len() / 2);
        let mut input = Input { avoid: avoid.to_vec(), want: want.to_vec(), ..Input::default() };
        let (mut kept, mut changed) = (Builder::new(&on), 0);
        let mut last = kept.build(&input);
        while input.avoid.len() + input.want.len() > 2 {
            let from = if input.want.len() > input.avoid.len() { &mut input.want } else { &mut input.avoid };
            from.remove(from.len() / 3);
            let now = kept.build(&input);
            assert_eq!(now, Builder::new(&on).build(&input), "{input:?}");
            changed += now.tokens.iter().filter(|(m, t)| last.token(m) != Some(t)).count();
            last = now;
        }
        assert!(changed > 0, "no text had to be made anew");
    }
}
