//! Against today's snip-hold.ts (goldens/desktop/snip.golden.ts).
use serde_json::Value;
use std::io::Read;
use woke_desktop::snip::{Held, Hold, is_key, is_shell, is_tool};

#[test]
fn as_today() {
    let mut text = String::new();
    let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../goldens/desktop/snip.ndjson.gz");
    flate2::read::GzDecoder::new(std::fs::File::open(file).unwrap()).read_to_string(&mut text).unwrap();
    let all: Vec<Value> = text.lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    for n in all[0]["names"].as_array().unwrap() {
        let name = n[0].as_str().unwrap();
        assert_eq!((is_tool(name), is_shell(name)), (n[1] == true, n[2] == true), "{name:?}");
    }
    for k in all[1]["keys"].as_array().unwrap() {
        let m = k[1].as_u64().unwrap();
        let held = Held { win: m & 1 > 0, shift: m & 2 > 0, ctrl: m & 4 > 0, alt: m & 8 > 0 };
        assert_eq!(is_key(k[0].as_u64().unwrap() as u16, held), k[2] == true, "{k}");
    }
    let (mut hid, mut stayed) = (0, 0);
    for run in &all[2..] {
        let (mut hold, mut hides, mut back) = (Hold::default(), vec![], false);
        let mut until = |hold: &mut Hold, at: u64, back: bool| while let Some(next) = hold.next().filter(|n| *n <= at) {
            if hold.tick(next) && !back { hides.push(next) }
        };
        for s in run["steps"].as_array().unwrap() {
            let at = s["at"].as_u64().unwrap();
            until(&mut hold, at, back);
            match s["what"].as_str().unwrap() {
                "press" => hold.arm(at),
                "hide" => { let stays = hold.stays(at); stayed += usize::from(stays); assert_eq!(Some(stays), s["stays"].as_bool(), "{run}") }
                "front" => hold.front(at, s["name"].as_str().unwrap()),
                "back" => { back = true; hold.back() }
                _ => back = false,
            }
            assert_eq!(hold.watches(), s["watches"] == true, "at {at} of {run}");
        }
        until(&mut hold, u64::MAX, back);
        assert_eq!(serde_json::json!(hides), run["hides"], "{run}");
        hid += hides.len();
    }
    let distinct = text.lines().skip(2).collect::<std::collections::HashSet<_>>().len();
    println!("snip: {} runs, {distinct} distinct", all.len() - 2);
    assert!(distinct > 1450);
    assert!(all.len() == 1502 && hid > 300 && stayed > 1000, "{hid} {stayed}");
}
