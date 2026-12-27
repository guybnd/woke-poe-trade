//! Every item text today's TypeScript parser answered for (goldens/README.md)
//! has to read the same here.

use flate2::read::GzDecoder;
use serde_json::Value;
use std::collections::{BTreeMap, HashSet};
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

/// What an item has: its kind, its fields, and the kinds of its mods.
fn kinds(golden: &Value) -> Vec<String> {
    let item = &golden["item"];
    let mut all = vec![format!("{} {}", item["rarity"], item["category"])];
    all.extend(item.as_object().into_iter().flatten().filter(|(_, v)| **v != Value::Bool(false)).map(|(k, _)| k.clone()));
    for line in golden["text"].as_str().expect("text").lines() {
        // "{ Master Crafted Modifier }", and "(crafted)" behind a mod.
        all.extend(line.split_once(" Modifier").filter(|(kind, _)| kind.starts_with("{ ")).map(|(kind, _)| kind.to_string()));
        all.extend(line.rsplit_once(" (").filter(|(_, mark)| mark.ends_with(')') && !mark.contains(|c: char| c.is_ascii_digit())).map(|(_, mark)| mark.to_string()));
    }
    all
}

fn compare(game: Game, file: &Path) {
    let data = GameData::load(&native().join("../../renderer/public"), game).expect("game data");
    let file = File::open(file).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
    let mut lines = BufReader::new(GzDecoder::new(file)).lines().map(|l| l.expect("golden file"));
    let records: Vec<Value> = serde_json::from_str(&lines.next().expect("records")).expect("records");
    let (mut count, mut errors, mut wrong) = (0, 0, Vec::new());
    // How many items part at each kind of place, to see one cause as one.
    let mut places: BTreeMap<String, usize> = BTreeMap::new();
    let mut seen = HashSet::new();
    for (i, line) in lines.enumerate() {
        let golden: Value = serde_json::from_str(&line).expect("golden");
        // The saved items. Of the thousands out of today's tests, one in fifty and each with something none before it had.
        let new = kinds(&golden).into_iter().fold(false, |new, k| seen.insert(k) || new);
        if !new && i % 50 != 0 && golden["id"].as_str().is_some_and(|id| id.starts_with("embedded/")) {
            continue;
        }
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
