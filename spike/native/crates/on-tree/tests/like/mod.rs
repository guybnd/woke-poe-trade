//! What both trees' goldens are compared by.
#![allow(dead_code)]
use serde_json::{Value, json};

#[track_caller]
pub fn same(what: &str, ours: &Value, today: &Value) {
    let near = |a: f64, b: f64| (a - b).abs() <= 0.0101;
    fn differ(a: &Value, b: &Value, near: &dyn Fn(f64, f64) -> bool, at: String) -> Option<String> {
        match (a, b) {
            (Value::Number(x), Value::Number(y)) => (!near(x.as_f64()?, y.as_f64()?)).then(|| format!("{at}: {x} {y}")),
            (Value::Array(x), Value::Array(y)) => if x.len() != y.len() { Some(format!("{at}: {} long, {}", x.len(), y.len())) } else { x.iter().zip(y).enumerate().find_map(|(i, (x, y))| differ(x, y, near, format!("{at}.{i}"))) },
            _ => (a != b).then(|| format!("{at}: {a} {b}")),
        }
    }
    if let Some(d) = differ(ours, today, &near, String::new()) { panic!("{what}{d}") }
}
fn round(v: f64) -> f64 { (v * 100. + 0.5).floor() / 100. }
pub fn sorted_points(p: &Value) -> Value {
    let col = |k: &str| p[k].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect::<Vec<_>>();
    let (x, y, r) = (col("x"), col("y"), col("r"));
    let mut all: Vec<[f64; 3]> = (0..x.len()).map(|i| [x[i], y[i], r[i]]).collect();
    all.sort_by(|a, b| a.partial_cmp(b).unwrap());
    json!(all)
}
/// `lines`: by the passives at their ends, the lower number first.
pub fn probes(lines: &[(u64, u64)], all: &[Vec<f64>]) -> Value {
    let mut by: Vec<_> = lines.iter().zip(all).collect();
    by.sort_by_key(|b| *b.0);
    by.into_iter().map(|(l, p)| json!([[l.0, l.1], p.iter().map(|n| round(*n)).collect::<Vec<_>>()])).collect()
}
/// Which lines are lit is made up, the same on both sides.
pub fn lit(lines: &[(u64, u64)], look: &Value, at: usize) -> Vec<bool> {
    let n = |i: usize| look["lit"][i].as_u64().unwrap();
    lines.iter().map(|(a, b)| (a * 7 + b * 13) % n(at + 1) < n(at)).collect()
}
pub fn strokes(marks: &Value) -> Value {
    let mut all: Vec<Value> = marks["strokes"].as_array().unwrap().iter().map(|s| {
        let mut l: Vec<Vec<f64>> = ["lines", "rings"].iter().flat_map(|k| s[k].as_array().into_iter().flatten()).map(|l| l.as_array().unwrap().iter().map(|n| round(n.as_f64().unwrap())).collect()).collect();
        l.sort_by(|a: &Vec<f64>, b| a[..3].partial_cmp(&b[..3]).unwrap());
        json!([s["colour"], s["bold"] == true, s["cross"] == true, l])
    }).filter(|s| !s[3].as_array().unwrap().is_empty()).collect();
    all.sort_by_key(|s| (s[0].to_string(), s[1].to_string(), s[2].to_string(), s[3][0].as_array().unwrap().len()));
    json!(all)
}
