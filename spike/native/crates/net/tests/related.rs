//! The side list of every item text of the parser goldens has to hold what
//! today's RelatedItems.vue holds. goldens/net/run.sh related-poe1 | related-poe2
//! writes the files; without them there is nothing to compare.

use flate2::read::GzDecoder;
use serde_json::{Value, json};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;
use woke_core::{Game, GameData, parse};
use woke_net::prices::book::PriceBook;
use woke_net::prices::units::{CurrencyValue, PriceUnit, Rates};
use woke_net::related::{Ask, List, Tips};

fn price(p: &Option<CurrencyValue>) -> Value {
    p.map_or(Value::Null, |p| json!({ "min": p.min, "max": p.max, "currency": p.currency }))
}
/// In the golden's shape.
fn shown(l: &List, rates: &Rates) -> Value {
    json!({
        "error": l.error,
        "keystones": l.keystones.iter().map(|k| json!({ "id": k.id, "name": k.name, "by": k.by, "own": k.own })).collect::<Vec<_>>(),
        "sections": l.sections.iter().map(|s| json!({
            "key": s.key, "title": s.title, "family": s.family,
            "rows": s.rows.iter().map(|r| json!({
                "name": r.info.name, "price": price(&r.price), "own": r.own, "qty": r.qty, "lead": r.lead, "gives": r.gives, "tag": r.tag,
                "plainTag": r.plain_tag, "tagTip": r.tag_tip, "sub": r.sub.as_ref().map(|s| s.text), "clickable": r.clickable,
            })).collect::<Vec<_>>(),
            "shown": if !s.foul.is_empty() { json!(s.shown_foul(false).len()) } else if !s.versions.is_empty() || !s.vest.is_empty() { Value::Null }
                else { json!(s.shown_rows(false).iter().map(|r| &r.info.name).collect::<Vec<_>>()) },
            "sum": s.sum.as_ref().map(|s| json!({ "label": s.label, "value": s.value, "missing": s.missing, "makes": s.makes, "gain": s.gain })),
            "note": s.note,
            "foul": s.foul.iter().map(|k| json!({ "name": k.name, "adds": k.adds, "replaces": k.replaces, "chaos": k.chaos, "own": k.own })).collect::<Vec<_>>(),
            "versions": s.versions.iter().map(|v| json!({ "variant": v.variant, "label": v.label, "lines": v.lines, "chaos": v.chaos, "own": v.own })).collect::<Vec<_>>(),
            "vest": s.vest,
            "summary": s.summary(rates).map(|s| s.0),
        })).collect::<Vec<_>>(),
    })
}

/// Null, false and missing are one.
fn diff(path: &str, want: &Value, got: &Value, out: &mut Vec<String>) {
    match (want, got) {
        (Value::Object(w), Value::Object(g)) => g.keys().for_each(|k| diff(&format!("{path}.{k}"), w.get(k).unwrap_or(&Value::Null), &g[k], out)),
        (Value::Array(w), Value::Array(g)) if w.len() == g.len() => w.iter().zip(g).enumerate().for_each(|(i, (w, g))| diff(&format!("{path}[{i}]"), w, g, out)),
        (Value::Number(w), Value::Number(g)) if w.as_f64().zip(g.as_f64()).is_some_and(|(w, g)| (w - g).abs() <= w.abs() * 1e-9) => {}
        (Value::Null, Value::Bool(false)) | (Value::Bool(false), Value::Null) => {}
        _ if want == got => {}
        _ => out.push(format!("{path}: {got}, want {want}")),
    }
}

fn compare(game: Game, name: &str) {
    let native = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let Ok(file) = File::open(native.join(format!("goldens/net/net-related-{name}.ndjson.gz"))) else {
        return println!("no net-related-{name}.ndjson.gz yet");
    };
    let public = native.join("../../renderer/public");
    let data = GameData::load(&public, game).unwrap();
    let tips = Tips::load(&public, &data);
    let mut lines = BufReader::new(GzDecoder::new(file)).lines().map(|l| serde_json::from_str::<Value>(&l.unwrap()).unwrap());
    let head = lines.next().unwrap();
    let book = PriceBook::read(head["blob"].as_str().unwrap().into(), head["league"].as_str().unwrap(), data.is_poe2(), head["now"].as_f64().unwrap()).unwrap();
    let rates = book.rates(PriceUnit::default());
    let (mut n, mut wrong) = (0, vec![]);
    for case in lines {
        let item = parse(&data, case["text"].as_str().unwrap()).unwrap();
        let list = Ask { data: &data, item: &item, book: &book, rates, tips: &tips, no_full_stack: false, bases: &[], has_vaults: true }.list();
        let mut want = case["list"].clone();
        // A plain Map opens the map search box, which the app these lists come from didn't have.
        for row in want["sections"].as_array_mut().into_iter().flatten().filter_map(|s| s["rows"].as_array_mut()).flatten() {
            if row["name"] == "Map" { row["clickable"] = true.into() }
        }
        diff(case["id"].as_str().unwrap(), &want, &shown(&list, &rates), &mut wrong);
        n += 1;
    }
    assert!(n > 0);
    // A few of each kind of difference, so one common kind doesn't hide the rest.
    let mut kinds = std::collections::BTreeMap::<String, Vec<&String>>::new();
    for w in &wrong {
        let field = w.split(": ").next().unwrap().rsplit('.').next().unwrap();
        kinds.entry(field.chars().filter(|c| !c.is_ascii_digit()).collect()).or_default().push(w);
    }
    let shown: Vec<String> = kinds.iter().map(|(k, all)| format!("{k}: {}\n{}", all.len(), all.iter().take(8).map(|w| w.chars().take(700).collect::<String>()).collect::<Vec<_>>().join("\n"))).collect();
    assert!(wrong.is_empty(), "{} differences in {n} items:\n{}", wrong.len(), shown.join("\n"));
}

#[test]
fn poe1_side_lists_match_todays() {
    compare(Game::Poe1, "poe1");
}
#[test]
fn poe2_side_lists_match_todays() {
    compare(Game::Poe2, "poe2");
}


/// A tablet's list follows the type searched, and each unique says what it does.
#[test]
fn a_tablets_uniques_follow_the_type() {
    let public = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public");
    let data = GameData::load(&public, Game::Poe2).unwrap();
    let tips = Tips::load(&public, &data);
    let text = std::fs::read_to_string(public.join("../../testing/fixtures/poe2/TabletRareRemnant.txt")).unwrap();
    let (item, mut book) = (parse(&data, &text).unwrap(), PriceBook::default());
    book.updated_at = Some(1.);
    let list = |bases: &[&'static str]| {
        let l = Ask { data: &data, item: &item, book: &book, rates: book.rates(PriceUnit::default()), tips: &tips, no_full_stack: false, bases, has_vaults: true }.list();
        l.sections.into_iter().find(|s| s.key == "chance").expect("its uniques")
    };
    let names = |bases: &[&'static str]| { let mut n: Vec<String> = list(bases).rows.iter().map(|r| r.info.name.clone()).collect(); n.sort(); n };
    let own = list(&[]);
    assert_eq!(own.title, "Uniques on Expedition Tablet");
    assert!(own.rows.iter().all(|r| !r.lines.is_empty() && r.clickable));
    assert_ne!(names(&["Breach Tablet"]), names(&[]));
    assert!(names(&["Breach Tablet", "Expedition Tablet"]).len() > own.rows.len());
}
