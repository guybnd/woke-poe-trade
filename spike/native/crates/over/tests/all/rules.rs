//! Against what today's rules make of the same readings (goldens/over): some of each kind of the thousands there.
use serde_json::{Value, json};
use std::io::Read;
use std::path::Path;
use woke_net::prices::units::{PriceUnit, Rates};
use woke_over::rules::essence::{Monolith, match_line, parse, rate};

fn golden() -> Value {
    let mut text = vec![];
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../goldens/over/rules.json.br");
    brotli_decompressor::Decompressor::new(std::fs::File::open(file).unwrap(), 1 << 16).read_to_end(&mut text).unwrap();
    serde_json::from_slice(&text).unwrap()
}
/// The same JSON, whole numbers written either way.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(a), Value::Number(b)) => a.as_f64() == b.as_f64(),
        (Value::Array(a), Value::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same(a, b)),
        (Value::Object(a), Value::Object(b)) => a.len() == b.len() && a.iter().all(|(k, v)| b.get(k).is_some_and(|w| same(v, w))),
        _ => a == b,
    }
}

#[test]
fn essences_as_today() {
    let g = &golden()["essence"];
    // Each name is there as it is and with one to six letters misread: every fifth line has all of these.
    let lines: Vec<_> = g["lines"].as_array().unwrap().iter().step_by(5).collect();
    let named = lines.iter().filter(|l| !l[1].is_null()).count();
    for l in &lines { assert_eq!(match_line(l[0].as_str().unwrap()).map(|e| e.name.as_str()), l[1].as_str(), "{l}") }
    for s in g["short"].as_array().unwrap() { assert_eq!(match_line(s[0].as_str().unwrap()).unwrap().short(), s[1]) }
    let rated: Vec<_> = g["rated"].as_array().unwrap().iter().step_by(7).collect();
    for r in &rated {
        let label: Vec<&str> = r["label"].as_array().unwrap().iter().map(|l| l.as_str().unwrap()).collect();
        let flags: Vec<String> = serde_json::from_value(r["flags"].clone()).unwrap();
        let got = parse(&label).map(|m: Monolith| rate(&m, &flags, &|n| r["prices"][n].as_f64(), 1.3));
        assert!(same(&json!(got), &r["rated"]), "{label:?}\nours  {}\ntoday {}", json!(got), r["rated"]);
        let rates = Rates { divine: r["divine"].as_f64(), exalt: None, pick: PriceUnit::Exalt };
        let gain = got.and_then(|g| g.estimate).map(|e| woke_net::prices::gems::signed(e.best_gain, |c| rates.price(c)));
        assert_eq!(gain.as_deref(), r["gain"].as_str());
    }
    assert!(named > 100 && named < lines.len() && rated.len() > 50, "{} lines, {named} of them essences; {} labels", lines.len(), rated.len());
}

#[test]
fn expedition_as_today() {
    use woke_over::rules::{rumour, rune};
    let g = &golden()["rune"];
    let some = |k: &str, keep: fn(usize) -> bool| g[k].as_array().unwrap().iter().enumerate().filter(|(i, _)| keep(*i)).map(|(_, v)| v).collect::<Vec<_>>();
    let table = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public/data/runeshape-combinations.json")).unwrap();
    let table = rune::Table::parse(&table).unwrap();
    // Those written by hand, as badly read as can be, and some of the rest.
    for r in some("rewards", |i| (1396..1410).contains(&i) || i % 137 == 0) {
        let text = r[0].as_str().unwrap();
        assert!(same(&json!(rune::read(text)), &r[1]), "{text:?}\nours  {}\ntoday {}", json!(rune::read(text)), r[1]);
        assert!(same(&json!(table.reward(text)), &r[2]), "{text:?}\nours  {}\ntoday {}", json!(table.reward(text)), r[2]);
    }
    // Native names more of them: a glyph whose colour was misread.
    let mut more = 0;
    let named = |v: &Value| v.as_array().unwrap().iter().flat_map(|r| r["keys"].as_array().unwrap()).map(|k| k["runeId"].as_str().map(str::to_owned)).collect::<Vec<_>>();
    // Every screenshot's panel as it was read, and some with letters and glyphs misread, by all the settings.
    for s in some("scored", |i| i % 72 == 0 || i % 37 == 0) {
        let rows: Vec<rune::FoundRow> = serde_json::from_value(s["rows"].clone()).unwrap();
        let set = rune::Rules { weights: serde_json::from_value(s["set"]["weights"].clone()).unwrap(), carried: serde_json::from_value(s["set"]["carried"].clone()).unwrap(), glyphs: serde_json::from_value(s["set"]["glyphs"].clone()).unwrap() };
        let got = json!(rune::score(&rows, &table, &set));
        let (mine, today) = (named(&got), named(&s["is"]));
        if mine != today && mine.len() == today.len() && mine.iter().zip(&today).all(|(m, t)| m == t || t.is_none()) { more += 1; continue }
        assert!(same(&got, &s["is"]), "{}\nours  {got}\ntoday {}", s["rows"], s["is"]);
    }
    assert!(more > 0, "no panel with more runes named");
    // Off the screenshots: Rage in black ink read without a colour, Power in purple too; and what is no rune.
    for (hash, hue, want) in [("dfb5c98988beac8d", -1, Some("rage")), ("53d4b2c8b2ccd432", -1, Some("power")), ("ebcbd3d244c6d077", 1, Some("prismatic")), ("55968eb2aed47457", -1, None), ("ab339b9bd5535353", 1, None)] {
        assert_eq!(rune::glyph(hash, hue, &[]).as_deref(), want, "{hash}");
        let on_list = want.map_or(format!("glyph:{hash}"), str::to_owned);
        assert_eq!(rune::carried(&json!({ "carried": [format!("glyph:{hash}"), on_list] })), [on_list.clone()]);
    }
    let of = |c| rune::all().iter().filter(|r| r.colour() == c).map(|r| r.id.as_str()).collect::<Vec<_>>();
    assert_eq!((of(rune::Colour::Gold), of(rune::Colour::Silver), of(rune::Colour::Purple)), (vec!["opulent"], vec!["wisdom"], vec!["bond", "death", "life", "oath", "power", "soul", "time"]));
    for t in some("tips", |i| i % 5 == 0) {
        let lines: Vec<String> = serde_json::from_value(t[0].clone()).unwrap();
        assert_eq!(rune::of_tooltip(&lines).map(|r| r.id.as_str()), t[1].as_str(), "{t}");
    }
    // Every rumour and its map, then some misread.
    for t in some("talk", |i| i < 46 || i % 37 == 0) {
        let line = t[0].as_str().unwrap();
        assert_eq!((rumour::of_line(line).map(|r| r.id.as_str()), rumour::of_map(line).map(|r| r.id.as_str())), (t[1].as_str(), t[2].as_str()), "{t}");
    }
    for l in some("lists", |i| i % 4 == 0) { assert_eq!(rumour::rate(l[0].as_array().unwrap().iter().map(|t| t.as_str().unwrap())).1.map_or(-1, |i| i as i64), l[1].as_i64().unwrap(), "{l}") }
    for p in some("prices", |_| true) { assert_eq!(rune::best_price(p[0].as_array().unwrap().iter().map(|p| p.as_f64())), p[1].as_f64(), "{p}") }
}

/// Prices of 30 December 2026: a Vaal Orb 3.89 ex, the four corruption-only ones 180 on average.
#[test]
fn poe2_essences() {
    use woke_over::rules::essence2::{Tier, Traded, Verdict, match_line, rate, says_corrupted};
    let name = |l: &str| match_line(l).map(|e| e.name);
    for (line, is) in [
        ("Greater Essence of Ice", Some("Greater Essence of Ice")), ("Essence of Ice", Some("Essence of Ice")), ("Greatcr Essence of the lnfinite", Some("Greater Essence of the Infinite")),
        ("x Lesser Essence of Opulenoe .", Some("Lesser Essence of Opulence")), ("Perfect Essence of Haste", Some("Perfect Essence of Haste")), ("Essence of Hysteria", Some("Essence of Hysteria")),
        ("Essence of the Breach", Some("Essence of the Breach")), ("Imprisoned Monster", None), ("Extra Fire Damage", None), ("Hinders Nearby Enemies", None),
    ] { assert_eq!(name(line).as_deref(), is, "{line}") }
    assert!(says_corrupted("Corruptcd") && !says_corrupted("Corrupted Blood on Hit"));

    let greater = [("Opulence", 29.19), ("Haste", 9.79), ("Ruin", 5.59), ("Command", 4.19), ("the Infinite", 3.12), ("Abrasion", 1.81), ("Insulation", 1.49), ("Seeking", 1.48), ("Grounding", 1.25), ("Thawing", 1.09), ("Electricity", 0.82), ("Sorcery", 0.55), ("the Body", 0.48), ("Enhancement", 0.46), ("Alacrity", 0.41), ("Ice", 0.33), ("Flames", 0.28), ("Battle", 0.15), ("the Mind", 0.1)];
    let price = |n: &str| {
        if let Some((_, p)) = greater.iter().find(|(k, _)| n == format!("Greater Essence of {k}")) { return Some(Traded { chaos: *p, vol: Some(5.) }) }
        let (chaos, vol) = match n { "Vaal Orb" => (3.89, 9.), "Essence of Horror" => (444.7, 769.), "Essence of Hysteria" => (224., 321.), "Essence of Insanity" => (35.6, 14.), "Essence of Delirium" => (15.7, 5.), "Lesser Essence of Alacrity" => (73.8, 0.43), _ => return None };
        Some(Traded { chaos, vol: Some(vol) })
    };
    let of = |names: &[&str], corrupted| rate(&names.iter().map(|n| match_line(n).unwrap()).collect::<Vec<_>>(), corrupted, &price, 1.);
    let cheap = of(&["Greater Essence of the Mind", "Greater Essence of Battle", "Greater Essence of Ice"], false);
    assert_eq!(cheap.verdict, Some(Verdict::Vaal));
    assert!((cheap.total.unwrap() - 0.58).abs() < 1e-9 && (cheap.gain.unwrap() - 1.99).abs() < 0.05, "{cheap:?}");
    let dear = of(&["Greater Essence of Opulence", "Greater Essence of Haste"], false);
    assert!(dear.verdict == Some(Verdict::Open) && (dear.gain.unwrap() + 12.6).abs() < 0.2, "{dear:?}");
    assert_eq!(of(&["Greater Essence of Ice", "Greater Essence of Battle"], false).verdict, Some(Verdict::Even));
    // Corrupted already, by the word or by what it holds.
    assert_eq!(of(&["Greater Essence of Ice"], true).verdict, Some(Verdict::Done));
    assert_eq!(of(&["Greater Essence of Ice", "Essence of Horror"], false).verdict, Some(Verdict::Done));
    // A few odd trades of a Lesser one: it counts as its Greater. One with no price: no word.
    let few = of(&["Lesser Essence of Alacrity"], false);
    assert_eq!(few.rows[0].map(|c| (c.chaos, c.said)), Some((0.41, Some(73.8))));
    let unknown = of(&["Greater Essence of Ice", "Perfect Essence of Ice"], false);
    assert_eq!((unknown.total, unknown.verdict), (Some(0.33), None));
    assert_eq!(match_line("Essence of the Abyss").unwrap().tier, Tier::None);
}

/// The options of Essence Dowsing and Crystalline Patterns, as read at 1440p and off a blurred 1080p.
#[test]
fn poe2_essence_options() {
    let of = |l: &str| woke_over::rules::essence2::match_option(l).into_iter().map(|e| e.name).collect::<Vec<_>>().join(", ");
    for (line, is) in [
        ("Greater Essence of the Body and: Perfect Essence of the Body", "Greater Essence of the Body, Perfect Essence of the Body"),
        ("Greaterf Perfect Essence of Flames and: Greaterf Perfect Essence of Insulation", "Greater Essence of Flames, Perfect Essence of Flames, Greater Essence of Insulation, Perfect Essence of Insulation"),
        ("Gieater: + Dertoce Essence of Flames and Greater: Perfect Lssence of Insulation", "Greater Essence of Flames, Perfect Essence of Flames, Greater Essence of Insulation, Perfect Essence of Insulation"),
        ("Gicaterf Pertect Fasence of Ice and: Grealey: + Peifect Fssence of Thawing", "Greater Essence of Ice, Perfect Essence of Ice, Greater Essence of Thawing, Perfect Essence of Thawing"),
        ("Grealer' FPertect Essence of Plectricity: and Greatler' Perfect Fssence of Grounding", "Greater Essence of Electricity, Perfect Essence of Electricity, Greater Essence of Grounding, Perfect Essence of Grounding"),
        ("Greater Essence of Enhancement and Motfect Essence of Enhancement", "Greater Essence of Enhancement, Perfect Essence of Enhancement"),
        ("Greater/Perfect Essence of Haste and Greater/Perfect Essence of Alacrity", "Greater Essence of Haste, Perfect Essence of Haste, Greater Essence of Alacrity, Perfect Essence of Alacrity"),
        ("Greater Essence of the Infinite and Perfect Essence of the Infinite", "Greater Essence of the Infinite, Perfect Essence of the Infinite"),
        ("100% increased chance of Essences", ""), ("Lavish Wombgifts", ""),
    ] { assert_eq!(of(line), is, "{line}") }
}

/// A boss is named by its arena, a letter or two misread too, and never by the name of another map.
#[test]
fn bosses_by_their_map() {
    use woke_over::rules::rumour::boss_of;
    let who = |map: &str| boss_of(map).map(|f| &*f.name);
    assert_eq!((who("SPRAWLING lIUNGLE"), who("Obscure lsland")), (Some("Medved, the Fallen Seer"), Some("Olroth, Origin of the Fall")));
    for (map, f) in woke_net::boss2::arenas() { assert_eq!(who(map), Some(&*f.name), "{map}") }
    let file = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../renderer/public/data/poe2/areas.json")).unwrap();
    let areas: serde_json::Value = serde_json::from_slice(&file).unwrap();
    let odd: Vec<&str> = areas["areas"].as_object().unwrap().values().filter_map(|a| a["name"].as_str()).filter(|n| who(n).is_some() && woke_net::boss2::arenas().all(|a| a.0 != *n)).collect();
    assert!(odd.is_empty(), "{odd:?}");
}
