//! What typing in All tools' find box lists, against today's answers
//! (goldens/net/find-golden.ts).
use flate2::read::GzDecoder;
use serde_json::{Value, json};
use std::fs::File;
use std::io::{BufRead, BufReader, Read};
use woke_net::prices::{book::PriceBook, search::Names};

fn golden(name: &str) -> GzDecoder<File> {
    GzDecoder::new(File::open(format!("{}/../../goldens/net/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap())
}

fn lists_the_same(game: &str) {
    let book = BufReader::new(golden(&format!("net-{game}.ndjson.gz"))).lines()
        .map(|l| serde_json::from_str::<Value>(&l.unwrap()).unwrap()).find(|l| l["f"] == "book").unwrap();
    let names = Names::of(&PriceBook::read(book["i"]["text"].as_str().unwrap().into(), "Test", game == "poe2", 0.).unwrap());
    let mut text = String::new();
    golden(&format!("net-find-{game}.json.gz")).read_to_string(&mut text).unwrap();
    let cases: Vec<Value> = serde_json::from_str(&text).unwrap();
    let mut wrong = vec![];
    for c in &cases {
        let got: Value = names.find(c["q"].as_str().unwrap(), 5).iter()
            .map(|g| json!({ "type": g.kind, "name": g.name, "prices": g.prices.iter().map(|(v, p)| json!([v.as_deref().unwrap_or(""), p])).collect::<Vec<_>>() })).collect();
        // Whole numbers come from JavaScript without their ".0".
        if format!("{got}").replace(".0]", "]") != format!("{}", c["found"]).replace(".0]", "]") { wrong.push(format!("{}\n  today {}\n  here  {got}", c["q"], c["found"])) }
    }
    assert!(cases.len() > 100);
    assert!(wrong.is_empty(), "{} of {} differ:\n{}", wrong.len(), cases.len(), wrong.iter().take(5).cloned().collect::<Vec<_>>().join("\n"));
}
#[test]
fn poe1_lists_the_same() { lists_the_same("poe1") }
#[test]
fn poe2_lists_the_same() { lists_the_same("poe2") }
