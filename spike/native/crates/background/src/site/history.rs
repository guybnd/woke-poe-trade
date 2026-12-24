//! Net worth's PoE 2 history: a point per sync, priced by the window. Ported
//! from main/src/woke/personal/poe2-stash-history.ts.
use serde_json::{Map, Value, json};

/// About two months of hourly syncs.
const MAX_POINTS: usize = 1500;
/// Item counts stay on this many of the newest.
const COUNTS_KEPT: usize = 2;
const MAX_LINES: usize = 20_000;

fn short(s: &str) -> bool {
    s.len() <= 300 || s.encode_utf16().count() <= 300
}

fn record(v: &Value, max: usize) -> Option<Value> {
    let kept = v.as_object()?.iter().filter(|(k, x)| x.is_number() && short(k)).take(max);
    Some(kept.map(|(k, x)| (k.clone(), x.clone())).collect::<Map<_, _>>().into())
}

fn keys(v: &Value) -> Option<Value> {
    Some(v.as_array()?.iter().filter(|k| k.as_str().is_some_and(short)).take(MAX_LINES).cloned().collect())
}

/// None when it isn't one.
pub fn clean_point(p: &Value) -> Option<Value> {
    let above = |k: &str, least: bool| Some(&p[k]).filter(|n| n.as_f64().is_some_and(|n| n > 0. || least && n == 0.)).cloned();
    let mut out = Map::new();
    let mut put = |k: &str, v: Option<Value>| {
        if let Some(v) = v {
            out.insert(k.into(), v);
        }
    };
    put("at", Some(above("at", false)?));
    put("chaos", Some(above("chaos", true)?));
    put("divine", above("divine", false));
    put("exalt", above("exalt", false));
    put("byKind", record(&p["byKind"], 64).or(Some(json!({}))));
    put("counts", record(&p["counts"], MAX_LINES));
    put("units", record(&p["units"], MAX_LINES));
    put("own", keys(&p["own"]));
    put("out", keys(&p["out"]));
    put("scope", p.get("scope").filter(|s| s.is_null() || s.as_str().is_some_and(short)).cloned());
    put("gain", p.get("gain").filter(|g| g.is_null() || g.is_number()).cloned());
    let held = p.get("held").and_then(|h| match h {
        Value::Null => Some(Value::Null),
        h => (h["was"].is_number() && h["now"].is_number()).then(|| json!({ "was": h["was"], "now": h["now"] })),
    });
    put("held", held);
    Some(out.into())
}

fn at(p: &Value) -> f64 {
    p["at"].as_f64().unwrap_or(0.)
}

fn whole(league: &str, points: Vec<Value>) -> Value {
    json!({ "version": 1, "league": league, "points": points })
}

pub fn read(raw: Option<Value>, league: &str) -> Value {
    let raw = raw.filter(|h| h["version"].as_f64() == Some(1.)).unwrap_or_default();
    let mut points: Vec<Value> = raw["points"].as_array().into_iter().flatten().filter_map(clean_point).collect();
    points.sort_by(|a, b| at(a).total_cmp(&at(b)));
    whole(league, points)
}

/// Adds a point, or puts it in place of the same sync's.
pub fn add(mut h: Value, league: &str, p: Value) -> Value {
    let mut points = h["points"].as_array_mut().map(std::mem::take).unwrap_or_default();
    points.retain(|x| at(x) != at(&p));
    points.push(p);
    points.sort_by(|a, b| at(a).total_cmp(&at(b)));
    points.drain(..points.len().saturating_sub(MAX_POINTS));
    let cut = points.len().saturating_sub(COUNTS_KEPT);
    for x in points[..cut].iter_mut().filter_map(Value::as_object_mut).filter(|x| x.contains_key("counts")) {
        for k in ["counts", "units", "own", "out"] {
            x.shift_remove(k);
        }
    }
    whole(league, points)
}
