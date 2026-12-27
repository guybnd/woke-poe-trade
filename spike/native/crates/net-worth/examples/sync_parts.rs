//! What reading PoE 2's saved sync takes, part by part: `sync_parts <sync-items.json>`.
use std::time::Instant;
use woke_net_worth::poe2;
fn main() {
    let items: serde_json::Value = serde_json::from_slice(&std::fs::read(std::env::args().nth(1).unwrap()).unwrap()).unwrap();
    let all = serde_json::json!({ "league": "L", "readAt": 1, "items": items });
    let ms = |t: Instant| t.elapsed().as_secs_f64() * 1000.;
    let mut rounds: Vec<[f64; 5]> = (0..15).map(|_| {
        let t = Instant::now(); let text = all.to_string(); let a = ms(t);
        let t = Instant::now(); let v = serde_json::from_str(&text).unwrap(); let b = ms(t);
        let t = Instant::now(); let sync = poe2::Sync::read(v).unwrap(); let c = ms(t);
        let t = Instant::now(); let rows = poe2::value(&sync.items, |_| None, &Default::default(), &Default::default()); let d = ms(t);
        assert_eq!(rows.lines.len(), 7851);
        let t = Instant::now(); drop(sync); [a, b, c, d, ms(t)]
    }).collect();
    for (i, name) in ["stand-in writes the text", "text read", "made into items", "summed, without prices", "freed, nothing else running"].iter().enumerate() {
        rounds.sort_by(|x, y| x[i].total_cmp(&y[i]));
        println!("{name}: middle {:.0} ms, slowest {:.0}", rounds[7][i], rounds[14][i]);
    }
}
