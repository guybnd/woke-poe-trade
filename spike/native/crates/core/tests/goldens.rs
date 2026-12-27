//! Every item text today's TypeScript parser answered for (goldens/README.md)
//! has to read the same here.

use flate2::read::GzDecoder;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use woke_core::{Game, GameData, parse};

fn native() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Where two answers part, as JSON paths. `{"$": n}` in the wanted one is the
/// file's record n.
fn diff(path: &str, want: &Value, got: &Value, records: &[Value], out: &mut Vec<String>) {
    if let Some(at) = want.get("$").and_then(Value::as_u64) {
        return diff(path, &records[at as usize], got, records, out);
    }
    match (want, got) {
        (Value::Object(w), Value::Object(g)) => {
            for (key, want) in w {
                match g.get(key) {
                    Some(got) => diff(&format!("{path}.{key}"), want, got, records, out),
                    None => out.push(format!("{path}.{key}: missing, want {}", short(want))),
                }
            }
            for (key, got) in g.iter().filter(|(k, _)| !w.contains_key(*k)) {
                out.push(format!("{path}.{key}: not wanted, got {}", short(got)));
            }
        }
        (Value::Array(w), Value::Array(g)) => {
            if w.len() != g.len() {
                out.push(format!("{path}: {} entries, want {}", g.len(), w.len()));
            }
            for (i, (want, got)) in w.iter().zip(g).enumerate() {
                diff(&format!("{path}[{i}]"), want, got, records, out);
            }
        }
        // To the last bit; 1 and 1.0 are one number in JavaScript.
        (Value::Number(w), Value::Number(g)) if w.as_f64() == g.as_f64() => {}
        _ if want == got => {}
        _ => out.push(format!("{path}: {}, want {}", short(got), short(want))),
    }
}

fn short(value: &Value) -> String {
    let text = value.to_string();
    if text.chars().count() > 90 { text.chars().take(90).chain("...".chars()).collect() } else { text }
}

fn compare(game: Game, file: &Path) {
    let data = GameData::load(&native().join("../../renderer/public"), game).expect("game data");
    let file = File::open(file).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
    let mut lines = BufReader::new(GzDecoder::new(file)).lines().map(|l| l.expect("golden file"));
    let records: Vec<Value> = serde_json::from_str(&lines.next().expect("records")).expect("records");
    let (mut count, mut errors, mut wrong) = (0, 0, Vec::new());
    // How many items part at each kind of place, to see one cause as one.
    let mut places: BTreeMap<String, usize> = BTreeMap::new();
    for line in lines {
        let golden: Value = serde_json::from_str(&line).expect("golden");
        let got = match parse(&data, golden["text"].as_str().expect("text")) {
            Ok(item) => serde_json::json!({ "item": item }),
            Err(e) => serde_json::json!({ "error": e.as_str() }),
        };
        count += 1;
        errors += usize::from(golden.get("error").is_some());
        let mut parts = Vec::new();
        let mut want = golden.clone();
        let fields = want.as_object_mut().expect("golden");
        let id = fields.shift_remove("id").expect("id");
        fields.shift_remove("text");
        diff("", &want, &got, &records, &mut parts);
        if let Some(first) = parts.first() {
            let place: String = first.split(": ").next().unwrap_or("").chars().filter(|c| !c.is_ascii_digit()).collect();
            *places.entry(place).or_default() += 1;
            wrong.push(format!("{id}\n    {}", parts[..parts.len().min(8)].join("\n    ")));
        }
    }
    println!("{game:?}: {}/{count} items the same ({errors} of them errors in both)", count - wrong.len());
    assert!(count > 0, "no goldens");
    assert!(
        wrong.is_empty(),
        "{game:?}: {} of {count} items differ\n{}\nfirst places: {places:#?}",
        wrong.len(),
        wrong[..wrong.len().min(60)].join("\n")
    );
}

#[test]
fn poe1_items_read_as_today() {
    compare(Game::Poe1, &native().join("goldens/parser-poe1.ndjson.gz"));
}

#[test]
fn poe2_items_read_as_today() {
    compare(Game::Poe2, &native().join("goldens/parser-poe2.ndjson.gz"));
}

/// The larger, uncommitted set (goldens/README.md), when WOKE_EXTRA names it.
#[test]
fn extra_items_read_as_today() {
    let Ok(extra) = std::env::var("WOKE_EXTRA") else { return };
    compare(Game::Poe1, Path::new(&format!("{extra}.poe1.gz")));
    compare(Game::Poe2, Path::new(&format!("{extra}.poe2.gz")));
}

#[test]
fn differences_are_seen() {
    let records = [serde_json::json!({ "ref": "a", "n": 1 })];
    let want = serde_json::json!({ "x": { "$": 0 }, "list": [1, 2], "gone": true });
    let got = serde_json::json!({ "x": { "ref": "a", "n": 1.5 }, "list": [1], "new": null });
    let mut out = Vec::new();
    diff("", &want, &got, &records, &mut out);
    assert_eq!(
        out,
        [
            ".x.n: 1.5, want 1",
            ".list: 1 entries, want 2",
            ".gone: missing, want true",
            ".new: not wanted, got null"
        ]
    );
}
