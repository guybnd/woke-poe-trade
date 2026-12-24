//! Two holders of one settings file: this app, and a page of today's app shown
//! in a browser window. Each works on its own copy and saves it whole.
use serde_json::{Map, Value};

/// What `ours` and `theirs` each changed since `base`, together; ours wins
/// where both changed the same thing. Windows go by their id, so a save from
/// the page doesn't undo a pin made in the dock meanwhile.
pub fn merge(base: &Value, ours: &Value, theirs: &Value) -> Value {
    if ours == base || ours == theirs { return theirs.clone() }
    if theirs == base { return ours.clone() }
    match (base, ours, theirs) {
        (Value::Object(b), Value::Object(o), Value::Object(t)) => Value::Object(objects(b, o, t)),
        (Value::Array(b), Value::Array(o), Value::Array(t)) => windows(b, o, t).unwrap_or_else(|| ours.clone()),
        _ => ours.clone(),
    }
}

fn objects(b: &Map<String, Value>, o: &Map<String, Value>, t: &Map<String, Value>) -> Map<String, Value> {
    let mut out = Map::new();
    for key in t.keys().chain(o.keys().filter(|k| !t.contains_key(*k))) {
        if let Some(v) = one(b.get(key), o.get(key), t.get(key)) { out.insert(key.clone(), v); }
    }
    out
}

/// None: gone, as one side took it out and the other left it alone.
fn one(b: Option<&Value>, o: Option<&Value>, t: Option<&Value>) -> Option<Value> {
    match (b, o, t) {
        (Some(b), Some(o), Some(t)) => Some(merge(b, o, t)),
        (None, Some(o), Some(_)) => Some(o.clone()),
        (Some(b), Some(kept), None) | (Some(b), None, Some(kept)) => (kept != b).then(|| kept.clone()),
        (None, o, t) => o.or(t).cloned(),
        (Some(_), None, None) => None,
    }
}

/// None unless every entry of all three is a window with an id.
fn windows(b: &[Value], o: &[Value], t: &[Value]) -> Option<Value> {
    let id = |v: &Value| v["wmId"].as_i64();
    if [b, o, t].iter().any(|l| l.iter().any(|v| id(v).is_none())) { return None }
    let find = |l: &[Value], at: i64| l.iter().position(|v| id(v) == Some(at));
    let mut out = vec![];
    for v in t.iter().chain(o.iter().filter(|v| id(v).is_some_and(|i| find(t, i).is_none()))) {
        let at = id(v)?;
        let get = |l: &[Value]| find(l, at).map(|i| l[i].clone());
        out.extend(one(get(b).as_ref(), get(o).as_ref(), get(t).as_ref()));
    }
    Some(Value::Array(out))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn both_sides_keep_their_changes() {
        let base = json!({ "size": 16, "widgets": [{ "wmId": 1, "pinned": [1], "x": 0 }, { "wmId": 2, "wmWants": "hide" }, { "wmId": 3 }] });
        let ours = json!({ "size": 16, "widgets": [{ "wmId": 1, "pinned": [1, 2], "x": 0 }, { "wmId": 2, "wmWants": "show" }, { "wmId": 3 }, { "wmId": 4 }] });
        let theirs = json!({ "size": 18, "note": 1, "widgets": [{ "wmId": 1, "pinned": [1], "x": 5 }, { "wmId": 2, "wmWants": "hide", "list": ["a"] }] });
        assert_eq!(merge(&base, &ours, &theirs), json!({ "size": 18, "note": 1, "widgets": [
            { "wmId": 1, "pinned": [1, 2], "x": 5 }, { "wmId": 2, "wmWants": "show", "list": ["a"] }, { "wmId": 4 }] }));
    }
    #[test]
    fn one_side_alone_is_taken_whole() {
        let (a, b) = (json!({ "x": [1, 2] }), json!({ "x": [3] }));
        assert_eq!(merge(&a, &a, &b), b);
        assert_eq!(merge(&a, &b, &a), b);
        assert_eq!(merge(&a, &b, &json!({ "x": [9] })), b);
    }
}
