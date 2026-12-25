//! Against what today's app makes of the same strings and lists (goldens/regex-library).
use serde_json::{Value, json};
use std::io::Read;
use woke_regex_library::list::{Library, Sort};
use woke_regex_library::text::{self, Marks};
use woke_regex_library::{KIND, poe2, save, site, starters};

fn answers(kind: &str) -> Vec<Value> {
    let mut text = String::new();
    let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../goldens/regex-library/regex-library.ndjson.gz");
    flate2::read::GzDecoder::new(std::fs::File::open(file).unwrap()).read_to_string(&mut text).unwrap();
    let all: Vec<Value> = text.lines().map(|l| serde_json::from_str::<Value>(l).unwrap()).filter(|v| v["kind"] == kind).collect();
    assert!(!all.is_empty());
    all
}
fn s(v: &Value) -> &str { v.as_str().unwrap_or_else(|| panic!("no text: {v}")) }
fn same(m: &Marks, v: &Value) -> bool {
    let meter = match (m.meter, v["meter"].as_f64()) { (None, None) => true, (Some(a), Some(b)) => (f64::from(a) - b).abs() < 1e-6, _ => false };
    meter && json!(m.old) == v["oldPatch"] && v["length"] == m.length && v["tooLong"] == m.too_long
}

#[test]
fn a_string_and_what_is_said_of_it() {
    for v in answers("text") {
        let t = s(&v["text"]);
        assert_eq!((json!(text::can_negate(t)), json!(text::in_game(t, true)), json!(text::slips(t)), t), (v["can"].clone(), v["without"].clone(), v["lint"].clone(), t));
        assert!(same(&text::marks(&text::in_game(t, true), Some("3.29")), &v["marks"]), "{t:?}");
        assert_eq!(site::on_clipboard(t).unwrap_or(""), s(&v["clip"]), "{t:?}");
    }
    for v in answers("tags") { assert_eq!(json!(text::tags(s(&v["typed"]))), v["tags"]) }
}

#[test]
fn sorts_filter_and_marks() {
    for v in answers("list") {
        for poe2 in [false, true] {
            let tool = if poe2 { json!({ "poe2": v["list"] }) } else { v["list"].clone() };
            let l = Library::read(&tool, poe2);
            assert_eq!((json!(l.sorted(Sort::Name)), json!(l.sorted(Sort::Hotkey))), (v["name"].clone(), v["hotkey"].clone()), "{tool}");
            assert_eq!(json!(l.all.iter().map(|r| r.shown()).collect::<Vec<_>>()), v["shown"]);
            for f in v["found"].as_array().unwrap() { assert_eq!(json!(l.found(s(&f[0]))), f[1], "{f} {tool}") }
            for (r, m) in l.all.iter().zip(v["marks"].as_array().unwrap()) { assert!(same(&r.marks(), m), "{r:?}") }
        }
    }
}

#[test]
fn poe2_has_its_own_list() {
    for v in answers("poe2") {
        // Only made, as a tool that saves something does.
        let mut now = json!({ "widgets": v["was"] });
        save::save(&mut now, true, "Mine", "a search nobody has", "x");
        let list = now["widgets"][0]["poe2"]["entries"].as_array_mut().unwrap();
        assert_eq!(list.pop().unwrap()["text"], "a search nobody has");
        assert_eq!(now["widgets"], v["made"], "{}", v["was"]);
        // And as the library itself comes up.
        let mut now = json!({ "widgets": v["was"] });
        let needs = poe2::needs(&now);
        poe2::set_up(&mut now);
        assert_eq!(now["widgets"], v["now"], "{}", v["was"]);
        assert!(needs || now["widgets"] == v["was"]);
        assert!(!poe2::needs(&now), "{now}");
        let left = now.clone();
        poe2::set_up(&mut now);
        assert_eq!(now, left);
    }
}

#[test]
fn what_a_site_built() {
    for v in answers("site") {
        let (two, path) = (v["poe2"] == true, s(&v["path"]));
        assert_eq!((site::folder(path, two), site::suggested(s(&v["page"]), path, two).as_str()), (s(&v["category"]), s(&v["name"])), "{v}");
    }
    for v in answers("script") {
        let two = v["poe2"] == true;
        assert_eq!((site::url(two), site::script(two)), (s(&v["url"]), s(&v["read"])));
    }
    for v in answers("result") {
        let b = site::Built::read(&v["v"]);
        assert_eq!(json!({ "found": b.found, "text": b.text, "page": b.page, "path": b.path }), v["now"]);
    }
}
#[test]
fn a_new_list() {
    let mut s = json!({});
    assert_eq!(save::save(&mut s, false, "Mine", "x", "Maps"), save::Kept::Saved);
    assert_eq!((&s["widgets"][0]["wmType"], s["widgets"][0]["entries"].as_array().unwrap().len()), (&json!(KIND), starters::poe1().as_array().unwrap().len() + 1));
}
