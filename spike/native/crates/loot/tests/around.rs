//! What sits beside the generator: history, profiles, share codes, files,
//! names, checks and prices. Expected values are today's app's own tests'.
use serde_json::{Value, json};
use std::path::PathBuf;
use woke_loot::compose::Config;
use woke_loot::doc::{Action, Block, Visibility};
use woke_loot::history::{self, SIZE, Timeline};
use woke_loot::names::{group_label, rule_label, tag_words, tier_label};
use woke_loot::presets::Presets;
use woke_loot::profiles::Profiles;
use woke_loot::share::{self, Page, Shared};
use woke_loot::step_hold::PriceReview;
use woke_loot::style::Patch;
use woke_loot::tuning::Game::{self, Poe1, Poe2};
use woke_loot::tuning::TuningId;
use woke_loot::{GameTables, Str, cats::Cat, files, ninja, price_review as review, validate};
use woke_net::prices::book::PriceBook;
use woke_net::prices::trust::{CardChances, Doubt};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../..")
}
fn near(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-9 * b.abs().max(1.0), "{a} isn't {b}");
}

// ---- names ----

#[test]
fn names() {
    for (tag, name) in [
        ("t1exalted", "Tier 1"),
        ("t2", "Tier 2"),
        ("t1top", "Tier 1 top"),
        ("t3stackedex", "Tier 3, stacks of 3+"),
        ("t1_86", "Tier 1, item level 86"),
        ("n12_i84_t1", "12 nodes, item level 84, tier 1"),
        ("any86", "Any, item level 86"),
        ("t5r1", "Item tier 5, rank 1"),
        ("any5", "Any base, item tier 4+"),
        ("stack3", "Stack tier 3"),
        ("restex", "The rest"),
        ("any", "Any"),
        ("hideable", "Can be hidden"),
        ("#abc12", "Rule"),
        ("weapon_phys", "Weapons physical"),
        ("maps_a_t16", "Map tier 16+, red"),
        ("maps_c_t7", "Map tier 7, yellow"),
        ("maps_d_t1", "Map tier 1, white"),
        ("r01", "Drop level 5+, item level up to 9"),
        ("idaj_caster", "Abyss jewel caster"),
        ("2123any", "Level 21+, quality 23+, any gem"),
    ] {
        assert_eq!(tier_label(tag), name, "{tag}");
    }
    for (tag, words) in [
        ("exjewelscorrupted", Some("Special jewels corrupted")),
        ("topilvl84", Some("Top item level 84")),
        ("rgbsmall1", Some("RGB small 1")),
        ("anynonbelt", Some("Any non-belts")),
        ("2xabyss", Some("2× abyss")),
        ("2023", None),
        ("qt1", None),
    ] {
        assert_eq!(tag_words(tag).as_deref(), words, "{tag}");
    }
    assert_eq!(group_label("currency->deadmansulphur"), "Currency › Dead man's sulphur");
    assert_eq!(group_label("leveling->normalmagic->3l"), "Levelling › Normal and magic › 3l");
    assert_eq!(rule_label(Poe1, "rareid", "weapon_phys"), "Identified rares › Weapons physical");
    assert_eq!(rule_label(Poe1, "currency", "t1exalted"), "General currency › Tier 1");
}

// ---- history ----

fn hide(id: u32, tier: &str) -> Value {
    json!({ "id": id, "kind": "visibility", "type": "currency", "tier": tier, "visibility": "Hide" })
}
fn with_edits(edits: Vec<Value>) -> history::Part {
    history::settings(&json!({ "edits": edits, "presets": { "currency": { "line": 0.2 } } }))
}
fn with_line(line: f64) -> history::Part {
    history::settings(&json!({ "presets": { "currency": { "line": line } } }))
}

#[test]
fn undo_and_redo() {
    let (a, b, c) = (with_edits(vec![]), with_edits(vec![hide(1, "t1")]), with_edits(vec![hide(1, "t1"), hide(2, "t2")]));
    let mut t = Timeline::default();
    t.observe(&a, &a, "nothing", 1.0);
    assert!(!t.can_undo());
    t.observe(&a, &b, "step 1", 1.0);
    t.observe(&b, &c, "step 2", 2.0);
    assert_eq!((t.steps.len(), t.at), (2, 2));
    assert_eq!(t.steps[0].before.keys().collect::<Vec<_>>(), ["edits"]);
    assert_eq!(Value::Object(t.settings_at(1)), json!({ "edits": [hide(1, "t1")] }));
    // Taking a change back is an undo, making it again a redo.
    t.observe(&c, &b, "undo", 3.0);
    assert_eq!((t.steps.len(), t.at, t.can_redo()), (2, 1, true));
    t.observe(&b, &c, "again", 4.0);
    assert_eq!((t.steps.len(), t.at), (2, 2));
    t.observe(&c, &b, "undo", 5.0);
    t.observe(&b, &with_edits(vec![hide(1, "t1"), hide(3, "t3")]), "new", 6.0);
    assert_eq!(t.steps.iter().map(|s| s.label.as_str()).collect::<Vec<_>>(), ["step 1", "new"]);
    // Saved and read back.
    assert_eq!(Timeline::read(&serde_json::to_value(&t).unwrap()), t);

    let mut t = Timeline::default();
    let mut before = a;
    for i in 1..=SIZE as u32 + 5 {
        let after = with_edits(vec![hide(i, "t1")]);
        t.observe(&before, &after, &format!("s{i}"), i as f64);
        before = after;
    }
    assert_eq!((t.steps.len(), t.at), (SIZE, SIZE));
    assert_eq!(t.steps[SIZE - 1].label, format!("s{}", SIZE + 5));
}

#[test]
fn a_quick_burst_is_one_step() {
    let mut t = Timeline::default();
    t.observe(&with_line(0.2), &with_line(0.3), "a", 1000.0);
    t.observe(&with_line(0.3), &with_line(0.4), "b", 2000.0);
    assert_eq!(t.steps.len(), 1);
    assert_eq!(t.steps[0].after["presets"]["currency"]["line"], 0.4);
    t.observe(&with_line(0.4), &with_line(0.5), "c", 60_000.0);
    assert_eq!(t.steps.len(), 2);
}

#[test]
fn steps_in_words() {
    let look = |_: &str, _: &str| Patch::default();
    let say = |a: &Value, b: &Value| history::describe(&history::settings(a), &history::settings(b), Poe1, &look);
    assert_eq!(history::describe_patch(&json!({ "fontSize": 45 }), &json!({ "fontSize": 40 })), "font size 40 → 45");
    assert_eq!(
        history::describe_patch(&json!({ "text": [1, 2, 3, 255], "border": null }), &json!({ "text": [4, 5, 6, 255], "border": [1, 1, 1, 255] })),
        "text colour 4 5 6 → 1 2 3, border 1 1 1 → none"
    );
    assert_eq!(say(&json!({}), &json!({ "edits": [hide(1, "t1")] })), "Hide General currency › Tier 1");
    assert_eq!(say(&json!({ "edits": [hide(1, "t1")] }), &json!({})), "Took back: Hide General currency › Tier 1");
    let ask = json!({ "presets": { "currency": { "on": true, "review": true } } });
    assert_eq!(say(&json!({ "presets": { "currency": { "on": true } } }), &ask), "Price moves: Ask about every move");
    let ranked = json!({ "presets": { "weights": { "on": true, "ranks": { "Astral Plate": 1 } } } });
    assert_eq!(say(&json!({ "presets": { "weights": { "on": true } } }), &ranked), "Changed base ranks");
    assert_eq!(history::doc_key(1), "history");
    assert_eq!(history::doc_key(4), "history-4");
}

#[test]
fn saves_hold_the_whole_filter() {
    let whole = |c: Value| history::settings(&Config::read(&c, Poe1).save());
    let on = whole(json!({ "presets": { "currency": { "on": true } } }));
    let mut saves = history::read_saves(&json!([{ "ts": 1, "label": "2 changes", "edits": [hide(1, "t1")], "moves": [] }, { "ts": 2 }]));
    assert_eq!((saves.len(), history::is_whole(&saves[0])), (1, false));
    assert!(history::put_save(&mut saves, &on, Poe1, 5.0));
    assert!(!history::put_save(&mut saves, &on, Poe1, 6.0));
    // How prices update is saved by itself.
    let ask = whole(json!({ "presets": { "currency": { "on": true, "review": true } } }));
    assert!(!history::put_save(&mut saves, &ask, Poe1, 6.0) && !history::changed_since(&on, &ask, Poe1));
    let edited = whole(json!({ "edits": [hide(1, "t1")], "presets": { "currency": { "on": true } } }));
    assert!(history::put_save(&mut saves, &edited, Poe1, 7.0) && history::changed_since(&on, &edited, Poe1));
    assert_eq!(saves.iter().map(|s| s["label"].as_str().unwrap()).collect::<Vec<_>>(), ["Hide General currency › Tier 1", "Your whole filter", "2 changes"]);
    assert_eq!(history::read_saves(&Value::Array(saves.clone())), saves);
}
#[test]
fn an_update_alone_is_no_change_of_yours() {
    let part = |c: Value| history::settings(&c);
    // A switch with no control: the last save had it on, this version drops it.
    let mut c = Config::read(&json!({ "presets": { "quiet": { "on": true }, "currency": { "on": true } } }), Poe1);
    let saved = part(c.save());
    c = c.own(Poe1);
    assert!(!c.presets.quiet.on && !history::changed_since(&saved, &part(c.save()), Poe1));
    c.presets.bigger.on = true;
    assert!(history::changed_since(&saved, &part(c.save()), Poe1));
    // The app's own mark, when it carries nothing over.
    let mark = |m: Value| part(json!({ "presets": { "currency": { "on": true, "catMode": m } } }));
    assert!(!history::changed_since(&mark(json!({})), &mark(json!({ "rcmig": 2 })), Poe1));
    let mut t = Timeline::default();
    t.observe(&mark(json!({})), &mark(json!({ "rcmig": 2 })), "mark", 1.0);
    assert!(t.steps.is_empty());
}

// ---- profiles ----

#[test]
fn profiles_keep_their_own_settings_and_file() {
    let old = json!({ "neversink": { "on": true, "level": 3 }, "edits": [hide(1, "t1")] });
    let mut p = Profiles::read(old, Poe1);
    assert_eq!(p.list(), [json!({ "id": 1, "name": "NeverSink", "legacyFile": true })]);
    assert_eq!(p.file(1), "NeverSink (woke).filter");
    let copy = p.add("Bossing", true);
    let blank = p.add("Leveling", false);
    assert_eq!(p.file(copy), "Bossing (woke).filter");
    assert_eq!(p.file(blank), "Leveling (woke).filter");

    assert!(p.switch(copy));
    let mut c = p.settings();
    assert_eq!((c.level, c.edits.len()), (3, 1));
    c.level = 5;
    c.edits.clear();
    p.keep(&c);
    assert!(p.switch(1));
    assert_eq!((p.settings().level, p.settings().edits.len()), (3, 1));
    // Through a save and a load.
    let mut p = Profiles::read(serde_json::from_str(&p.config.to_string()).unwrap(), Poe1);
    assert!(p.switch(copy));
    assert_eq!((p.settings().level, p.settings().edits.len()), (5, 0));
    assert!(p.list().iter().all(|x| x.get("data").is_some() == (x["id"] != copy)));
}

#[test]
fn profile_names() {
    let mut p = Profiles::read(json!({ "sourceName": "NeverSink Strict.filter" }), Poe1);
    assert_eq!(p.list()[0]["name"], "NeverSink Strict");
    assert_eq!(p.file(1), "NeverSink Strict (woke).filter");
    let a = p.add("Bossing", false);
    assert!(p.name_problem("bossing", None).unwrap().contains("already"));
    assert_eq!(p.name_problem("  ", None).as_deref(), Some("Give it a name"));
    assert_eq!(p.name_problem("Mapping", None), None);
    assert_eq!(p.copy_name("Bossing"), "Bossing copy");
    assert!(p.rename(1, "Mapping"));
    assert_eq!(p.file(1), "Mapping (woke).filter");
    assert!(!p.delete(1));
    assert!(p.delete(a));
    // Its id is never given out again.
    assert!(p.add("New", false) > a);

    let mut p = Profiles::read(json!({ "sourceName": "Old.filter" }), Poe1);
    p.add("Mapping", false);
    p.config["sourceName"] = json!("Mapping (woke).filter");
    assert_eq!(p.file(1), "Old (woke).filter");

    let p = Profiles::read(json!({ "profiles": [null, { "id": "x" }, { "id": 2, "name": "Two", "data": { "edits": [] } }, { "id": 2, "name": "Dup" }], "activeProfile": 9 }), Poe1);
    assert_eq!(p.list(), [json!({ "id": 2, "name": "Two" })]);
    assert_eq!(p.active(), 2);
}

// ---- share codes ----

fn presets(game: Game, currency: Value) -> Presets {
    Presets::read(&json!({ "currency": currency }), game, true)
}
fn shared(presets: Presets) -> Shared {
    Shared { edits: vec![], rules: vec![], presets, parts: None, name: None, item_cats: None }
}

#[test]
fn a_code_keeps_what_was_shared() {
    let c = Config::read(&json!({ "edits": [hide(1, "t1")], "rules": [{ "id": 1, "name": "Mine", "on": true, "conditions": [{ "key": "Class", "op": "==", "count": null, "values": ["Maps"] }], "visibility": "Show", "patch": { "fontSize": 45 } }] }), Poe1);
    let mut s = shared(presets(Poe1, json!({ "on": true, "items": { "The Doctor": { "min": 2 } } })));
    (s.edits, s.rules) = (c.edits, c.rules);
    s.parts = Some(vec![Page::Cards]);
    s.name = Some("Juicer\n\"x".to_string());
    s.item_cats = Some(vec![("The Doctor".into(), "carduniq".into()), ("Not There".into(), "orbs".into())]);
    let code = share::encode(&s, Poe1);
    assert!(code.starts_with("WOKEF1."));
    let back = share::decode(&format!(" {code}\n"), Poe1).unwrap();
    assert_eq!((&back.edits, &back.rules, &back.presets, &back.parts), (&s.edits, &s.rules, &s.presets, &s.parts));
    assert_eq!(back.name.as_deref(), Some("Juicer x"));
    assert_eq!(back.item_cats, Some(vec![("The Doctor".to_string(), "carduniq".to_string())]));
    // {"v":1}: an old code means all of it.
    assert_eq!(share::decode("WOKEF0.eyJ2IjoxfQ==", Poe1).unwrap().parts, None);
}

#[test]
fn a_code_of_the_other_game_is_refused() {
    let one = share::encode(&shared(presets(Poe1, json!({ "on": true }))), Poe1);
    let two = share::encode(&shared(presets(Poe2, json!({ "on": true, "divV": 2 }))), Poe2);
    assert_eq!(share::decode(&two, Poe1).unwrap_err(), "That is a PoE 2 loot filter code: import it in PoE 2");
    assert_eq!(share::decode(&one, Poe2).unwrap_err(), "That is a PoE 1 loot filter code: import it in PoE 1");
    assert!(share::decode(&two, Poe2).is_ok());
    assert!(share::decode("hello", Poe1).is_err());
    assert!(share::decode("WOKEF1.AAAA", Poe1).is_err());
}

#[test]
fn a_page_of_a_code() {
    for (key, page) in [
        ("orbs", Page::Currency),
        ("carduniq", Page::Cards),
        ("cards", Page::Cards),
        ("gold", Page::Currency),
        ("all", Page::Loot),
        ("rclink6", Page::Gear),
        ("rcmig", Page::Gear),
        ("somethingnew", Page::Loot),
    ] {
        assert_eq!(share::page_of_key(key), page, "{key}");
    }
    let t = GameTables::load(&root().join("renderer"), Poe1).unwrap();
    let cx = t.ctx(TuningId::default());
    let cat_of = |n: &str| match n {
        "Divine Orb" => Some("orbs".to_string()),
        "The Doctor" => Some("carduniq".to_string()),
        _ => None,
    };
    let mine = presets(
        Poe1,
        json!({
            "on": true, "line": 0.5, "slotV": 1, "bias": { "orbs": 120, "carduniq": 80 }, "rulers": { "orbs": [1, 2, 3, 4, 5] },
            "offBy": { "all": [1], "cards": [2] }, "items": { "Divine Orb": { "step": 4 }, "The Doctor": { "min": 2 }, "Odd Thing": { "price": 3 } },
            "mapFrom": 11, "catMode": { "rclink6": "off" }, "sizeCut": "on"
        }),
    );
    let none = Presets::read(&Value::Null, Poe1, true);
    let cards = share::merge(&cx, &none, &mine, &[Page::Cards], &cat_of, 1).currency;
    assert_eq!(cards.bias.keys().map(|k| k.as_str()).collect::<Vec<_>>(), ["carduniq"]);
    assert_eq!(cards.items.keys().map(|k| k.as_str()).collect::<Vec<_>>(), ["The Doctor"]);
    assert_eq!((cards.on, cards.line, cards.rulers.len(), cards.cat_mode.len()), (false, 0.2, 0, 0));
    let loot = share::merge(&cx, &none, &mine, &[Page::Loot], &cat_of, 1).currency;
    assert_eq!(loot.items.keys().map(|k| k.as_str()).collect::<Vec<_>>(), ["Odd Thing"]);
    assert_eq!((loot.on, loot.line, loot.map_from, loot.size_cut), (true, 0.5, 1, None));
    assert_eq!(share::merge(&cx, &none, &mine, Page::ALL, &cat_of, 1), share::merge(&cx, &mine, &mine, &[], &cat_of, 1));
}

// ---- files ----

/// A folder of its own, gone when the test ends.
struct Temp(PathBuf);
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn files_are_written_whole() {
    let t = Temp(std::env::temp_dir().join(format!("woke-loot-test-{}", std::process::id())));
    let dir = &t.0;
    std::fs::create_dir_all(dir.join("OnlineFilters")).unwrap();
    assert!(files::write(dir, "Mine (woke).filter", "Show\n").unwrap());
    assert!(!files::write(dir, "Mine (woke).filter", "Hide\n").unwrap());
    assert_eq!(files::read(dir, "Mine (woke).filter", false).unwrap(), "Hide\n");
    assert!(!dir.join("Mine (woke).filter.tmp").exists());
    for name in ["../out.filter", "a\\b.filter", "C:x.filter", "notes.txt", ""] {
        assert!(files::write(dir, name, "x").is_err(), "{name}");
    }
    assert!(files::write(dir, "empty.filter", "").is_err());
    std::fs::write(dir.join("OnlineFilters/abc123"), "#Online Item Filter\n#name:Followed\n").unwrap();
    std::fs::write(dir.join("b.mp3"), "x").unwrap();
    std::fs::write(dir.join("a.wav"), "xy").unwrap();
    let list = files::list(dir).unwrap();
    assert_eq!(list.iter().map(|e| (e.name.as_str(), e.title.as_deref())).collect::<Vec<_>>(), [("Mine (woke).filter", None), ("abc123", Some("Followed"))]);
    assert_eq!(files::sounds(dir), [("a.wav".to_string(), 2), ("b.mp3".to_string(), 1)]);
}

// ---- checks ----

#[test]
fn a_bad_line_is_found() {
    let act = |key: &str, args: &[&str]| Action { key: Str::from(key), args: args.iter().map(|a| Str::from(*a)).collect() };
    let mut doc = woke_loot::doc::parse("Show\n\tClass == \"Maps\"\n");
    assert!(validate::problems(Poe1, &doc).is_empty());
    let good = vec![act("SetFontSize", &["45"]), act("PlayEffect", &["Red", "Temp"]), act("MinimapIcon", &["0", "Red", "Star"])];
    let bad = vec![act("SetFontSize", &["46"]), act("SetTextColor", &["1", "2"]), act("MinimapIcon", &["3", "Red", "Star"])];
    let block = |actions| Block::made(Visibility::Show, Str::new(), Str::from("currency"), Str::from("t1"), vec![], actions);
    doc.insert(0, vec![block(good), block(bad)]);
    let said: Vec<String> = validate::problems(Poe1, &doc).iter().map(|p| p.to_string()).collect();
    assert_eq!(
        said,
        [
            "General currency › Tier 1: font size 46 is outside 1-45",
            "General currency › Tier 1: SetTextColor needs 3 or 4 numbers from 0 to 255",
            "General currency › Tier 1: minimap icon size 3 isn't 0, 1 or 2"
        ]
    );
}

// ---- prices ----

#[test]
fn prices_from_a_poe1_download() {
    let text = std::fs::read_to_string(root().join("testing/fixtures/http/poe.ninja/poe1/api/economy/current/dense/overviews.json")).unwrap();
    let book = PriceBook::read(text, "Mirage", false, 0.0).unwrap();
    let s = ninja::snapshot(&book, &CardChances::default(), vec![], &[]);
    assert_eq!((s.league.as_deref(), s.divine), (Some("Mirage"), Some(180.0)));
    let divine = s.items.iter().find(|p| p.name == "Divine Orb").unwrap();
    assert_eq!((divine.kind.as_str(), divine.gaps, divine.day1), ("Currency", Some(0.0), false));
    near(divine.d7.unwrap(), 180.0 / 1.05);
    near(divine.d1.unwrap(), 180.0 * 1.04 / 1.05);
    let page = r#"{"lines":[{"name":"12% increased Fire Damage","baseType":"Large Cluster Jewel","variant":"8 passives","levelRequired":84,"chaosValue":50,"listingCount":20}]}"#;
    assert_eq!(ninja::cluster_page(page).unwrap().len(), 1);
}

fn poe2_book() -> PriceBook {
    let text = r#"{"currencyOverviews":[{"type":"Currency","lines":[{"name":"Divine Orb","chaos":100,"graph":[]},{"name":"Chaos Orb","chaos":1,"graph":[]},{"name":"Vaal Orb","chaos":7,"graph":[],"est":"tier"}]}],"itemOverviews":[{"type":"UniqueArmour","lines":[{"name":"Shoes","variant":"Hunting Shoes","chaos":900,"graph":[],"list":2},{"name":"Ark","variant":"Relic","chaos":30,"graph":[]}]}]}"#;
    PriceBook::read(text.to_string(), "Test", true, 0.0).unwrap()
}

#[test]
fn prices_from_a_poe2_download() {
    let s = ninja::snapshot2(&poe2_book());
    assert_eq!(s.divine, Some(100.0));
    assert_eq!((s.two.item("Vaal Orb"), s.two.unique("Shoes", "Hunting Shoes"), s.two.unique("Ark", "Vault")), (Some(7.0), Some(900.0), None));
    // The safety net trusts no stand-in, and takes a relic's price.
    let net = s.net2.unwrap();
    assert_eq!((net.item("Vaal Orb"), net.item("Chaos Orb"), net.unique("Ark", "Vault")), (None, Some(1.0), Some(30.0)));
}

#[test]
fn price_moves() {
    for (was, live, text) in [(1.0, 1.4, "+40%"), (10.0, 3.6, "\u{2212}64%"), (1.0, 3.46, "×3.5"), (1.2, 1586.0, "×1,300"), (1.0, 1.0, "0%"), (0.0, 5.0, "")] {
        assert_eq!(review::change_text(was, live), text, "{was} to {live}");
    }
    let day = 86_400_000.0;
    let m = |name: &str, was: f64, live: f64, from: u8, to: u8| PriceReview { key: Str::from(name), name: Str::from(name), cat: Cat::Orbs, was, live, from, to, kept: false, kept_at: Some(0.0), snoozed: None, doubt: false };
    let mut list = [m("b", 1.0, 5.0, 2, 3), m("a", 1.0, 5.0, 2, 3), m("c", 1.0, 2.0, 1, 5)];
    list.sort_by(review::by_jump);
    assert_eq!(list.iter().map(|x| x.name.as_str()).collect::<Vec<_>>(), ["c", "a", "b"]);
    assert_eq!(review::kept_drift(&m("a", 4.0, 2.0, 1, 2), day), Some(2.0));
    assert_eq!(review::kept_drift(&m("a", 4.0, 2.0, 1, 2), day - 1.0), None);
    assert_eq!((review::drift_text(2.04), review::drift_text(0.25)), ("2x the market".to_string(), "25% of the market".to_string()));
    assert_eq!((review::days_ago(0.0, 1.0), review::days_ago(0.0, day), review::days_ago(0.0, 3.0 * day)), ("today".to_string(), "yesterday".to_string(), "3 days ago".to_string()));
    assert!(review::week_against(&[5.0, 4.0], 1.0, 2.0));
    assert!(!review::week_against(&[4.0, 5.0], 1.0, 2.0));
    assert!(!review::starts_ticked(&list[0], true));

    let book = poe2_book();
    let t = review::move_trust(&m("Shoes", 1.2, 900.0, 1, 5), None, &book);
    assert_eq!((t.why.as_deref(), t.week.len()), (Some("2 listings"), 0));
    let t = review::move_trust(&m("Vaal Orb", 1.0, 7.0, 1, 3), None, &book);
    assert_eq!(t.doubt, Some(Doubt::Estimate { from: "tier".to_string() }));
    assert_eq!(t.why.as_deref(), Some("estimate"));
}
