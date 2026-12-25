//! The sums of the reads' tools against what today's code makes of the same (goldens/reads).
use serde_json::{Value, json};
use std::io::Read;
use std::path::Path;
use woke_net::prices::book::PriceBook;
use woke_net::prices::imbue::{CORES, clean_prices, costs, rank, read_lines, result};
use woke_net::prices::special::{VisceraTable, level_label};
use woke_reads::solver::Slot;

fn at(file: &str) -> std::path::PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(file) }
fn golden() -> Value {
    let mut text = vec![];
    brotli_decompressor::Decompressor::new(std::fs::File::open(at("goldens/reads/reads.json.br")).unwrap(), 1 << 16).read_to_end(&mut text).unwrap();
    serde_json::from_slice(&text).unwrap()
}
fn public() -> std::path::PathBuf { at("../../renderer/public") }
/// 1 and 1.0 are the same to today's app; so are sums made in another order.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(a), Value::Number(b)) => { let (a, b) = (a.as_f64().unwrap(), b.as_f64().unwrap()); (a - b).abs() <= 1e-9 * a.abs().max(1.) }
        (Value::Array(a), Value::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same(a, b)),
        _ => a == b,
    }
}
fn each(what: &str, want: &Value, got: impl Fn(&Value) -> Value) {
    let all = want.as_array().unwrap();
    assert!(!all.is_empty(), "{what}");
    for w in all { let g = got(w); assert!(same(&g, w), "{what}\nours  {g}\ntoday {w}") }
    println!("{what}: {} the same", all.len());
}
fn level(v: &Value) -> Option<u32> { v.as_u64().map(|l| l as u32) }

#[test]
fn as_today() {
    let g = golden();
    let book = PriceBook::read(g["feed"].to_string(), "Mirage", false, 1.).unwrap();

    let t = VisceraTable::read(&public()).unwrap();
    let w = &g["wick"];
    each("searches", &w["search"], |s| json!([s[0], t.search(s[0].as_str().unwrap()).iter().map(|h| json!([h.v.name, h.rank, h.why])).collect::<Vec<_>>()]));
    each("zones", &w["here"], |z| json!([z[0], z[1], t.here(z[0].as_str().unwrap(), level(&z[1])).iter().map(|h| json!([h.v.name, h.boss, h.unsure])).collect::<Vec<_>>()]));
    each("versions and prices", &w["tiers"], |v| {
        let of = t.get(v[0].as_str().unwrap()).unwrap();
        let by_level: Vec<usize> = [None, Some(1), Some(67), Some(68), Some(77), Some(78), Some(86)].map(|l| of.tier_at(l)).to_vec();
        json!([v[0], by_level, (0..of.tiers.len()).map(|i| json!([of.tier_name(i), of.price(i, &book)])).collect::<Vec<_>>()])
    });
    each("levels", &w["labels"], |l| json!([l[0], level_label(level(&l[0]))]));

    let s = &g["soul"];
    let data = serde_json::from_slice(&std::fs::read(public().join("data/soul-cores.json")).unwrap()).unwrap();
    let (prices, costs, clean) = (read_lines(&json!({ "lines": s["lines"] })), costs(&book), clean_prices(&data, &book));
    for (core, want) in s["ranked"].as_array().unwrap().iter().enumerate() {
        let got = rank(&data, &prices, core, costs[core], &clean);
        assert_eq!(got.len(), want.as_array().unwrap().len(), "{}", CORES[core].0);
        for (g, w) in got.iter().zip(want.as_array().unwrap()) {
            let r = &g.result;
            let g = json!([g.skill, g.colour, g.clean, r.cost, r.good, r.bad, r.bad_chance(), r.average, r.profit, r.profit_chance]);
            assert!(same(&g, w), "{}\nours  {g}\ntoday {w}", CORES[core].0);
        }
        println!("{}: {} skills the same", CORES[core].0, got.len());
    }
    each("rolls", &s["rolls"], |r| {
        let skill = r[0].as_str().unwrap();
        json!([skill, (0..CORES.len()).map(|c| result(&data, &prices, c, costs[c], skill, Some(0.)).map(|r| r.rolls.iter().map(|o| json!([o.support, o.colour, o.bad, r.chance(), o.chaos])).collect::<Vec<_>>())).collect::<Vec<_>>()])
    });
    each("carried runes", &g["runes"].as_array().unwrap().iter().map(|r| json!([r["id"], r["name"], r["title"], r["icon"], r["glyph"]])).collect(), |r| {
        let s = Slot::of(r[0].as_str().unwrap());
        json!([s.id, s.name, s.title, s.icon, s.letter])
    });
}
