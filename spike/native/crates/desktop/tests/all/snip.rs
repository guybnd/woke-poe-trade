//! Against today's snip-hold.ts (goldens/desktop/snip.golden.ts).
use serde_json::Value;
use std::io::Read;
use woke_desktop::snip::{Held, Hold, Keys, is_key, is_shell, is_tool};

/// Win + Shift + S, all of it told, or without the press of S, which Windows may keep to itself.
#[test]
fn a_snip_whose_press_nobody_told() {
    const WIN: u16 = 0x5B;
    const SHIFT: u16 = 0x10;
    const S: u16 = 0x53;
    const D: u16 = 0x44;
    const PRINT: u16 = 0x2C;
    let (none, win, both) = (Held::default(), Held { win: true, ..Held::default() }, Held { win: true, shift: true, ..Held::default() });
    let asks = |steps: &[(u16, bool, Held, u64)]| { let mut k = Keys::default(); steps.iter().filter(|(key, down, held, at)| k.told(*key, *down, *held, *at)).count() };
    let start = [(WIN, true, win, 0), (SHIFT, true, both, 30)];
    let with = |more: &[(u16, bool, Held, u64)]| asks(&[&start[..], more].concat());
    // Told, held down for long, and let go: once.
    assert_eq!(with(&[(S, true, both, 60), (S, true, both, 500), (S, false, both, 530)]), 1);
    // Only its release, with the others still held or let go first.
    assert_eq!(with(&[(S, false, both, 90)]), 1);
    assert_eq!(with(&[(SHIFT, false, win, 80), (WIN, false, none, 90), (S, false, none, 100)]), 1);
    // Another key, or an S typed long after.
    assert_eq!(with(&[(D, false, both, 90)]), 0);
    assert_eq!(with(&[(SHIFT, false, win, 80), (WIN, false, none, 90), (S, false, none, 5000)]), 0);
    assert_eq!(asks(&[(S, true, none, 0), (S, false, none, 50), (S, false, none, 90)]), 0);
    assert_eq!(asks(&[(PRINT, true, none, 0), (PRINT, false, none, 50)]), 1);
    assert_eq!(asks(&[(PRINT, false, none, 50)]), 1);
    // Another key goes down while it's held: still once, and the next press counts again.
    let over = [(PRINT, true, none, 0), (D, true, none, 20), (PRINT, false, none, 50)];
    assert_eq!(asks(&over), 1);
    assert_eq!(asks(&[&over[..], &[(D, false, none, 60), (PRINT, true, none, 90), (PRINT, false, none, 99)]].concat()), 2);
    assert_eq!(with(&[(S, true, both, 60), (D, true, both, 80), (S, false, both, 90)]), 1);
    // The release was never told, and of the next snip only the release is.
    assert_eq!(with(&[&[(S, true, both, 60)], &start.map(|(k, d, h, at)| (k, d, h, at + 5000))[..], &[(S, false, both, 5060)]].concat()), 2);
}

#[test]
fn as_today() {
    let mut text = String::new();
    let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../goldens/desktop/snip.ndjson.gz");
    flate2::read::GzDecoder::new(std::fs::File::open(file).unwrap()).read_to_string(&mut text).unwrap();
    // The names and the keys, and of 1500 made-up runs these, with every name in them.
    let all: Vec<Value> = text.lines().enumerate().filter(|(i, _)| *i < 2 || i % 15 == 2).map(|(_, l)| serde_json::from_str(l).unwrap()).collect();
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
    assert!(all.len() == 102 && hid > 30 && stayed > 60, "{} {hid} {stayed}", all.len());
}
