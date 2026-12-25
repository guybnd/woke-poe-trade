//! What Sessions counts of your sales, against today's app: goldens/net-worth/sales.golden.ts.
use serde_json::{Value, json};
use std::cell::RefCell;
use std::io::{BufRead, BufReader};
use woke_net::prices::book::PriceBook;
use woke_net_worth::sale::{Price, Rates, sold};
use woke_sessions::sales::{Sold, profit};

fn lines() -> Vec<Value> {
    let file = std::fs::File::open(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../goldens/net-worth/sales.ndjson.gz")).expect("goldens");
    BufReader::new(flate2::read::GzDecoder::new(file)).lines().map(|l| serde_json::from_str(&l.unwrap()).unwrap()).collect()
}
fn book(v: &Value) -> PriceBook {
    let (league, poe2) = (v["league"].as_str().unwrap(), v["poe2"] == true);
    v["text"].as_str().map_or_else(|| PriceBook::empty(league, poe2), |t| PriceBook::read(t.into(), league, poe2, v["now"].as_f64().unwrap()).unwrap())
}
fn near(got: Option<f64>, want: &Value, what: &str) { assert_eq!(got, want.as_f64(), "{what}") }

#[test]
fn sales_count_as_today() {
    let (mut priced, mut without, mut left, mut odd) = ([0; 2], [0; 2], [0; 2], [0; 2]);
    for v in lines() {
        let (league, book, game) = (v["league"].as_str().unwrap(), book(&v), usize::from(v["poe2"] == true));
        let got = sold(league, &book, |op, a| Ok(match op {
            "trade-history" => { assert_eq!(*a, json!({ "league": league, "read": "none" })); json!({ "league": league, "readAt": 1, "sales": v["sales"], "error": null }) }
            "doc-get-strict" | "doc-get" => v["docs"][format!("{}/{}", a["collection"].as_str().unwrap(), a["key"].as_str().unwrap())].clone(),
            op => panic!("{op}"),
        }.to_string())).unwrap();
        let want = v["list"].as_array().unwrap();
        // With no price for a divine no orb has one (`Worth`), where today's app still has.
        let whole = book.divine.is_some() || v["text"].is_null();
        if !whole { odd[game] += 1 }
        assert_eq!(got.len(), want.len(), "{league}");
        for (g, w) in got.iter().zip(want) {
            assert_eq!(g.at, w[0].as_i64().unwrap(), "{league}");
            if !whole && w[2] != "chaos" { assert_eq!(g.chaos, None, "{league}"); continue }
            near(g.chaos, &w[1], league);
            if g.chaos.is_some() { priced[game] += 1 } else { without[game] += 1 }
        }
        left[game] += v["sales"].as_array().unwrap().len() - got.len();
        if !whole { continue }
        let p = profit(&got, (v["from"].as_i64().unwrap(), v["now"].as_i64().unwrap()));
        assert_eq!(p.map_or(Value::Null, |p| json!([p.chaos, p.sales, p.unpriced, p.words()])).to_string().replace(".0,", ","), v["profit"].to_string().replace(".0,", ","), "{league}");
        // With the days a divine was saved, as Net worth's own tab counts in PoE 1.
        let days = v["days"].as_array().unwrap().iter().map(|d| (d["at"].as_i64().unwrap(), d["divine"].as_f64()));
        let rates = Rates::new(v["text"].is_string().then_some(&book), days.clone());
        for (s, w) in v["sales"].as_array().unwrap().iter().zip(v["own"].as_array().unwrap()) {
            let p: Price = serde_json::from_value(s["price"].clone()).unwrap();
            // Nothing read from poe.ninja: nor are the days.
            if v["text"].is_string() { near(rates.at(&p, s["at"].as_i64().unwrap()), w, league) }
        }
    }
    for n in [priced, without, left].concat() { assert!(n > 50, "{priced:?} {without:?} {left:?}") }
    assert!(odd[0] > 2 && odd[1] > 2, "{odd:?}");
}

const TEXT: &str = r#"{"live":true,"overviews":[{"type":"Currency","lines":[{"name":"Divine Orb","chaos":150},{"name":"Exalted Orb","chaos":2}]}]}"#;
/// What is asked for, and what comes back: `None` is an answer that failed.
fn with(answers: &[(&str, Option<Value>)], of: &str) -> (Option<Vec<Sold>>, Vec<String>) {
    let asked = RefCell::new(vec![]);
    let got = sold("L", &PriceBook::read(TEXT.into(), of, true, 1e12).unwrap(), |op, a| {
        let name = if op.starts_with("doc-get") { a["collection"].as_str().unwrap().to_string() } else { op.into() };
        asked.borrow_mut().push(name.clone());
        answers.iter().find(|x| x.0 == name).map_or(Ok("null".into()), |x| x.1.as_ref().map(Value::to_string).ok_or("busy".into()))
    });
    (got, asked.into_inner())
}

#[test]
fn what_cannot_be_read_leaves_what_was_there() {
    let sale = |id: &str, amount: f64, currency: &str| json!({ "id": id, "at": 5, "price": { "amount": amount, "currency": currency } });
    let reply = json!({ "league": "L", "sales": [sale("a", 2., "divine"), sale("b", 3., "exalted"), sale("c", 4., "chaos"), sale("d", 1., "zzz")] });
    let of = |c: &[Option<f64>]| Some(c.iter().map(|c| Sold { at: 5, chaos: *c }).collect::<Vec<_>>());
    let all = of(&[Some(300.), Some(6.), Some(4.), None]);
    let said = ("trade-history", Some(reply.clone()));
    assert_eq!(with(&[said.clone()], "L").0, all);
    // The prices are still another league's: only chaos counts.
    assert_eq!(with(&[said.clone()], "Other").0, of(&[None, None, Some(4.), None]));
    for bad in [None, Some(Value::Null), Some(json!({ "league": "Other", "sales": [] })), Some(json!({ "league": "L" }))] { assert_eq!(with(&[("trade-history", bad)], "L").0, None) }
    assert_eq!(with(&[("trade-history", Some(json!({ "league": "L", "sales": [] })))], "L"), (Some(vec![]), vec!["trade-history".to_string()]));
    // What was left out can't be read: they aren't all counted meanwhile.
    assert_eq!(with(&[said.clone(), ("net-worth-poe2", None)], "L").0, None);
    // PoE 1's folder only when PoE 2 has no file of its own.
    let out = |ids: Value| Some(json!({ "league": "L", "sale": ids, "listed": [] }));
    assert_eq!(with(&[said.clone(), ("net-worth", out(json!(["a", "d"])))], "L").0, of(&[Some(6.), Some(4.)]));
    // A damaged file leaves nothing out.
    for bad in [json!(5), json!([1]), json!({ "league": "L", "sale": ["a"] }), json!({ "league": "Other", "sale": ["a"], "listed": [] })] { assert_eq!(with(&[said.clone(), ("net-worth-poe2", Some(bad))], "L").0, all) }
    let (got, asked) = with(&[said, ("net-worth-poe2", out(json!([]))), ("net-worth", out(json!(["a"])))], "L");
    assert_eq!((got, asked), (all, vec!["trade-history".into(), "net-worth-poe2".into()]));
}
