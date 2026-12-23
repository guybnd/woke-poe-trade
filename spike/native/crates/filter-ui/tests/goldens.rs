//! Against today's own functions (goldens/loot/screens.mjs).
use serde_json::Value;
use woke_filter_ui::{facts, pile, scale};

fn golden() -> Value { serde_json::from_str(include_str!("../../../goldens/loot/screens.json")).unwrap() }
fn all(v: &Value) -> &Vec<Value> { v.as_array().unwrap() }
fn n(v: &Value) -> f64 { v.as_f64().unwrap() }
fn five<T>(v: &Value, f: impl Fn(&Value) -> T) -> [T; 5] { std::array::from_fn(|i| f(&v[i])) }
fn near(a: f64, b: f64) -> bool { (a - b).abs() <= 1e-9 * b.abs().max(1.) }

#[test]
fn ruler_stretches() {
    for g in all(&golden()["tiles"]) {
        let least = |s: u8, ghost: bool| if ghost || !(1..=4).contains(&s) { 0.8 } else { 5. + f64::from(s) };
        let t = scale::tiles(&five(&g["starts"], n), &five(&g["own"], n), n(&g["lo"]), n(&g["hi"]), least);
        assert_eq!(t.tiles.len(), all(&g["tiles"]).len(), "{g}");
        for (a, b) in t.tiles.iter().zip(all(&g["tiles"])) { assert!(f64::from(a.step) == n(&b[0]) && a.ghost == b[1] && near(a.a, n(&b[2])) && near(a.b, n(&b[3])), "{a:?} {b}") }
        assert_eq!(t.joins.len(), all(&g["joins"]).len());
        for (a, b) in t.joins.iter().zip(all(&g["joins"])) { assert!(f64::from(a.step) == n(&b[0]) && a.handle as f64 == n(&b[1]) && a.value == n(&b[2]) && near(a.x, n(&b[3])), "{a:?} {b}") }
        for p in all(&g["x"]) { assert!(near(t.x(n(&p[0])), n(&p[1])), "x {p} {}", t.x(n(&p[0]))) }
        for p in all(&g["v"]) { assert!(near(t.v(n(&p[0])), n(&p[1])), "v {p} {}", t.v(n(&p[0]))) }
    }
}
#[test]
fn stack_bars() {
    for g in all(&golden()["segs"]) {
        let off: Vec<u8> = all(&g["off"]).iter().map(|x| n(x) as u8).collect();
        let s = facts::segs(&five(&g["stacks"], Value::as_f64), &off, n(&g["full"]));
        assert_eq!(s.len(), all(&g["segs"]).len(), "{g}");
        for (a, b) in s.iter().zip(all(&g["segs"])) { assert!(f64::from(a.step) == n(&b["step"]) && a.from == n(&b["from"]) && a.to == n(&b["to"]) && a.off == b["off"], "{a:?} {b}") }
        for (a, b) in facts::widths(&s).iter().zip(all(&g["widths"])) { assert!(near(*a, n(b)), "{a} {b}") }
        for (a, b) in s.iter().zip(all(&g["texts"])) { assert_eq!(facts::seg_text(a, "hidden", ""), b.as_str().unwrap()) }
    }
}
#[test]
fn labels_fall_where_they_did() {
    for g in all(&golden()["falls"]) {
        let sizes: Vec<(f32, f32)> = all(&g["sizes"]).iter().map(|s| (n(&s[0]) as f32, n(&s[1]) as f32)).collect();
        let (rects, height) = pile::lay(&sizes, n(&g["width"]) as f32, 200., n(&g["seed"]) as u32, 36.);
        assert_eq!(f64::from(height), n(&g["height"]), "{} labels, seed {}", sizes.len(), g["seed"]);
        // Half a pixel: today's sums are twice as fine.
        for (i, (a, b)) in rects.iter().zip(all(&g["rects"])).enumerate() { assert!((f64::from(a.x) - n(&b["x"])).abs() <= 1. && (f64::from(a.y) - n(&b["y"])).abs() <= 1., "label {i} of {}, seed {}: {a:?} {b}", sizes.len(), g["seed"]) }
    }
}
