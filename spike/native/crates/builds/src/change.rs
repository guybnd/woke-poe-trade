//! What the builds window saves, on the settings as they are at that moment: only
//! what is meant changes, and what this app doesn't know stays. Each game has its
//! own fields in the tool's entry (game-fields.ts): those of the game that was
//! played last at the top, the other's under `byGame`.
use crate::feature::KIND;
use serde_json::{Map, Value, json};
use woke_tree::{Change, Folders, paths};

fn here(poe2: bool) -> &'static str { if poe2 { "poe2" } else { "poe1" } }
fn at_top(tool: &Value, poe2: bool) -> bool { tool["fieldsGame"].as_str().unwrap_or("poe1") == here(poe2) }
/// A game's own fields; null when it has none yet.
pub fn mine(tool: &Value, poe2: bool) -> &Value { if at_top(tool, poe2) { tool } else { &tool["byGame"][here(poe2)] } }
/// The same to change, made when it has none. A null tool stays null.
pub fn mine_mut(tool: &mut Value, poe2: bool) -> &mut Value {
    if at_top(tool, poe2) { return tool }
    if !tool["byGame"].is_object() { tool["byGame"] = json!({}) }
    let m = &mut tool["byGame"][here(poe2)];
    if !m.is_object() { *m = json!({ "buildsDir": "", "pobExe": "", "pinned": [], "activeBuild": null, "followChars": {}, "followOff": [], "loadouts": {} }) }
    m
}
/// The tool's entry of all the settings.
pub fn tool_mut(settings: &mut Value) -> Option<&mut Value> { settings["widgets"].as_array_mut()?.iter_mut().find(|w| w["wmType"] == KIND) }

pub(crate) fn words(v: &Value) -> Vec<String> { v.as_array().into_iter().flatten().filter_map(|x| x.as_str().map(Into::into)).collect() }
fn put(w: &mut Value, key: &str, to: Option<Value>) {
    match to { Some(to) => w[key] = to, None => if let Some(o) = w.as_object_mut() { o.remove(key); } }
}
fn table<'a>(w: &'a mut Value, key: &str) -> &'a mut Map<String, Value> {
    if !w[key].is_object() { w[key] = json!({}) }
    w[key].as_object_mut().expect("just made")
}
/// Takes `rel` out of a list and puts it, or what it's now called, at that place.
fn place(w: &mut Value, key: &str, out: &str, back: Option<(usize, &str)>) {
    let mut all = words(&w[key]);
    all.retain(|r| r != out);
    if let Some((at, rel)) = back { all.insert(at.min(all.len()), rel.into()) }
    w[key] = json!(all);
}

/// What named a build before its file moved or went. Undo puts back only that: what
/// was changed since stays.
#[derive(Clone, Debug)]
pub struct Named { from: String, at: String, pin: Option<usize>, order: Option<usize>, unlinked: bool, active: bool, chars: Vec<String>, loadout: Option<Value>, trades: Option<Value>, notes: Option<Value> }
/// Every setting that names the build follows its file. `to` None: it's gone.
pub fn follow(w: &mut Value, from: &str, to: Option<&str>) -> Named {
    let (at, mine) = (|w: &Value, key: &str| words(&w[key]).iter().position(|r| r == from), |w: &Value, key: &str| w[key].get(from).filter(|v| !v.is_null()).cloned());
    let was = Named {
        from: from.into(), at: to.unwrap_or(from).into(), pin: at(w, "pinned"), order: at(w, "buildOrder"), unlinked: at(w, "unlinkedSets").is_some(), active: w["activeBuild"] == from,
        chars: w["followChars"].as_object().into_iter().flatten().filter(|c| *c.1 == *from).map(|c| c.0.clone()).collect(),
        loadout: mine(w, "loadouts"), trades: mine(w, "tradeFolders"), notes: mine(w, "myNotes"),
    };
    was.go(w, from, to);
    was
}
impl Named {
    fn go(&self, w: &mut Value, a: &str, b: Option<&str>) {
        for (key, at) in [("pinned", self.pin), ("buildOrder", self.order), ("unlinkedSets", self.unlinked.then_some(usize::MAX))] {
            if let Some(at) = at { place(w, key, a, b.map(|b| (at, b))) }
        }
        // Another build picked since stays the one in use.
        if self.active && (w["activeBuild"] == a || w["activeBuild"].is_null()) { w["activeBuild"] = b.into() }
        for c in &self.chars {
            let t = table(w, "followChars");
            if t.get(c).is_none_or(|r| *r == *a) { match b { Some(b) => { t.insert(c.clone(), b.into()); } None => { t.remove(c); } } }
        }
        for (key, v) in [("loadouts", &self.loadout), ("tradeFolders", &self.trades), ("myNotes", &self.notes)] {
            let Some(v) = v else { continue };
            let t = table(w, key);
            // What was picked or written meanwhile goes along.
            let v = t.remove(a).unwrap_or_else(|| v.clone());
            if let Some(b) = b { t.insert(b.into(), v); }
        }
    }
    pub fn put_back(&self, w: &mut Value) { self.go(w, &self.at, Some(&self.from)) }
}

/// A build's regexes are in a folder of its name in the Regex library: they follow the file too.
pub fn move_regexes(settings: &mut Value, poe2: bool, from: &str, to: &str) {
    let (a, b) = (regex_folder(from), regex_folder(to));
    if a == b { return }
    for w in settings["widgets"].as_array_mut().into_iter().flatten().filter(|w| w["wmType"] == "woke-regex-library") {
        let Some(list) = (if poe2 { w.get_mut("poe2") } else { Some(w) }) else { continue };
        for e in list.get_mut("entries").and_then(Value::as_array_mut).into_iter().flatten() {
            let c = paths::clean(e["category"].as_str().unwrap_or(""));
            if paths::is_under(&c, &a) { e["category"] = paths::moved(&c, &a, &b).into() }
        }
    }
}
/// "PoB builds/3.30/RF Jugg".
pub fn regex_folder(rel: &str) -> String { paths::clean(&format!("PoB builds/{}", without_xml(rel))) }
pub fn without_xml(rel: &str) -> &str { match rel.len().checked_sub(4) { Some(n) if rel.is_char_boundary(n) && rel[n..].eq_ignore_ascii_case(".xml") => &rel[..n], _ => rel } }

/// What the folder tree says was done, as far as it's only in the settings: the files are the feature's.
/// `rel`: the build a row stands for.
pub fn apply(w: &mut Value, change: &Change, rel: impl Fn(i64) -> Option<String>) {
    match change {
        Change::Order(ids) => w["buildOrder"] = json!(ids.iter().filter_map(|i| rel(*i)).collect::<Vec<_>>()),
        Change::Folders(f) => set_folders(w, f),
        Change::OwnOrder => w["sortBy"] = "manual".into(),
        _ => {}
    }
}
pub fn folders(w: &Value) -> Folders { Folders { kept: words(&w["folders"]), order: w["folderOrder"].is_array().then(|| words(&w["folderOrder"])), closed: words(&w["closedFolders"]) } }
fn set_folders(w: &mut Value, f: &Folders) {
    w["folders"] = json!(f.kept);
    w["closedFolders"] = json!(f.closed);
    put(w, "folderOrder", f.order.as_ref().map(|o| json!(o)));
}
/// A folder has another path on the disk than the list was told.
pub fn relist(w: &mut Value, from: &str, to: &str) {
    let there = |l: Vec<String>| paths::unique(l.iter().map(|p| paths::moved(p, from, to)));
    let f = folders(w);
    set_folders(w, &Folders { kept: there(f.kept), order: f.order.map(there), closed: there(f.closed) });
}

pub fn pin(w: &mut Value, rel: &str) {
    let on = words(&w["pinned"]).iter().any(|r| r == rel);
    place(w, "pinned", rel, (!on).then_some((usize::MAX, rel)));
}

/// A character's build is in use from now on, and from now on it's theirs.
#[derive(Clone, Debug)]
pub struct Followed { name: String, before: Value, new_link: bool }
/// None: it was in use already.
pub fn use_for(w: &mut Value, name: &str, rel: &str) -> Option<Followed> {
    let new_link = table(w, "followChars").get(name).and_then(Value::as_str).is_none_or(str::is_empty);
    if new_link { table(w, "followChars").insert(name.into(), rel.into()); }
    if w["activeBuild"] == rel { return None }
    Some(Followed { name: name.into(), before: std::mem::replace(&mut w["activeBuild"], rel.into()), new_link })
}
pub fn unuse(w: &mut Value, f: Followed) {
    w["activeBuild"] = f.before;
    if !f.new_link { return }
    table(w, "followChars").remove(&f.name);
    // Not found by its name again.
    place(w, "followOff", &f.name, Some((usize::MAX, &f.name)));
}
/// By hand, in the build's menu.
pub fn set_follow(w: &mut Value, name: &str, rel: Option<&str>) {
    match rel { Some(rel) => { table(w, "followChars").insert(name.into(), rel.into()); } None => { table(w, "followChars").remove(name); } }
    place(w, "followOff", name, rel.is_none().then_some((usize::MAX, name)));
}

/// The sets picked by hand, by title. None: they go by your level.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pick { pub skills: Option<String>, pub gear: Option<String> }
pub fn picked(w: &Value, rel: &str) -> Pick { let of = |k: &str| w["loadouts"][rel][k].as_str().map(Into::into); Pick { skills: of("skillSet"), gear: of("itemSet") } }
pub fn set_pick(w: &mut Value, rel: &str, p: &Pick) {
    let t = table(w, "loadouts");
    if *p == Pick::default() { t.remove(rel); return }
    let mut v = t.get(rel).filter(|v| v.is_object()).cloned().unwrap_or(json!({}));
    put(&mut v, "skillSet", p.skills.clone().map(Into::into));
    put(&mut v, "itemSet", p.gear.clone().map(Into::into));
    t.insert(rel.into(), v);
}
/// Its gems and its gear are picked apart.
pub fn unlinked(w: &Value, rel: &str) -> bool { words(&w["unlinkedSets"]).iter().any(|r| r == rel) }
pub fn set_unlinked(w: &mut Value, rel: &str, on: bool) { place(w, "unlinkedSets", rel, on.then_some((usize::MAX, rel))) }
/// None or "": it has none.
pub fn set_text(w: &mut Value, key: &str, rel: &str, to: Option<&str>) {
    match to.filter(|t| !t.is_empty()) { Some(to) => { table(w, key).insert(rel.into(), to.into()); } None => { table(w, key).remove(rel); } }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn w() -> Value {
        json!({ "wmType": KIND, "fieldsGame": "poe1", "pinned": ["x.xml", "a.xml", "y.xml"], "activeBuild": "a.xml", "followChars": { "Me": "a.xml", "Other": "x.xml" }, "followOff": [], "loadouts": { "a.xml": { "skillSet": "One", "later": 1 }, "x.xml": {} },
            "buildOrder": ["y.xml", "a.xml"], "unlinkedSets": ["a.xml"], "tradeFolders": { "a.xml": "Gear" }, "myNotes": { "a.xml": "mine" }, "mine": "kept", "byGame": { "poe2": { "activeBuild": "a.xml" } } })
    }
    #[test]
    fn a_build_moves_and_comes_back() {
        for to in [Some("New/b.xml"), None] {
            let (mut v, was) = (w(), w());
            let named = follow(&mut v, "a.xml", to);
            assert!(!v.to_string().replace(&v["byGame"].to_string(), "").contains("a.xml"), "{v}");
            assert_eq!(v["activeBuild"], json!(to));
            assert_eq!(v["pinned"], to.map_or(json!(["x.xml", "y.xml"]), |t| json!(["x.xml", t, "y.xml"])));
            assert_eq!(v["loadouts"].get("New/b.xml"), to.map(|_| &was["loadouts"]["a.xml"]));
            assert_eq!((&v["mine"], &v["byGame"]), (&was["mine"], &was["byGame"]));
            named.put_back(&mut v);
            assert_eq!(v, was);
        }
        // Another was picked meanwhile, and Me follows it.
        let mut v = w();
        let named = follow(&mut v, "a.xml", None);
        v["activeBuild"] = "x.xml".into();
        v["followChars"]["Me"] = "y.xml".into();
        named.put_back(&mut v);
        assert_eq!((&v["activeBuild"], &v["followChars"]["Me"], &v["pinned"][1]), (&json!("x.xml"), &json!("y.xml"), &json!("a.xml")));
    }
    #[test]
    fn each_game_has_its_own() {
        let mut v = w();
        assert_eq!(mine(&v, true)["activeBuild"], "a.xml");
        pin(mine_mut(&mut v, true), "z.xml");
        assert_eq!((&v["byGame"]["poe2"]["pinned"], &v["pinned"]), (&json!(["z.xml"]), &w()["pinned"]));
        v["fieldsGame"] = "poe2".into();
        assert!(mine(&v, false).is_null());
        assert_eq!(mine_mut(&mut v, false)["pinned"], json!([]));
    }
    #[test]
    fn a_character_brings_its_build() {
        let mut v = w();
        let f = use_for(&mut v, "New", "y.xml").unwrap();
        assert_eq!((&v["activeBuild"], &v["followChars"]["New"]), (&json!("y.xml"), &json!("y.xml")));
        unuse(&mut v, f);
        assert_eq!((&v["activeBuild"], v["followChars"].get("New"), &v["followOff"]), (&json!("a.xml"), None, &json!(["New"])));
        // One of yours: only what is in use goes back.
        let f = use_for(&mut v, "Other", "x.xml").unwrap();
        unuse(&mut v, f);
        assert_eq!((&v["followChars"]["Other"], &v["followOff"]), (&json!("x.xml"), &json!(["New"])));
        assert!(use_for(&mut v, "Me", "a.xml").is_none());
        set_follow(&mut v, "New", Some("x.xml"));
        assert_eq!((&v["followChars"]["New"], &v["followOff"]), (&json!("x.xml"), &json!([])));
        set_follow(&mut v, "New", None);
        assert_eq!((v["followChars"].get("New"), &v["followOff"]), (None, &json!(["New"])));
    }
    #[test]
    fn folders_and_regexes_follow() {
        let mut v = json!({ "folders": ["A", "A/B"], "closedFolders": ["A/B", "C"] });
        relist(&mut v, "A", "Z");
        assert_eq!(v, json!({ "folders": ["Z", "Z/B"], "closedFolders": ["Z/B", "C"] }));
        let entries = |c: [&str; 3]| json!({ "wmType": "woke-regex-library", "entries": c.map(|c| json!({ "category": c })), "poe2": { "entries": [{ "category": "PoB builds/a" }] } });
        let mut s = json!({ "widgets": [entries(["PoB builds / a", "PoB builds/a/More", "PoB builds/ab"])] });
        move_regexes(&mut s, false, "a.XML", "In/b.xml");
        assert_eq!(s["widgets"][0], entries(["PoB builds/In/b", "PoB builds/In/b/More", "PoB builds/ab"]));
        move_regexes(&mut s, true, "a.xml", "c.xml");
        assert_eq!(s["widgets"][0]["poe2"]["entries"][0]["category"], "PoB builds/c");
    }
    #[test]
    fn sets_by_hand() {
        let mut v = w();
        set_pick(&mut v, "a.xml", &Pick { skills: None, gear: Some("G".into()) });
        assert_eq!(v["loadouts"]["a.xml"], json!({ "later": 1, "itemSet": "G" }));
        assert_eq!(picked(&v, "a.xml"), Pick { skills: None, gear: Some("G".into()) });
        set_pick(&mut v, "a.xml", &Pick::default());
        assert!(v["loadouts"].get("a.xml").is_none());
        set_unlinked(&mut v, "a.xml", false);
        assert!(!unlinked(&v, "a.xml"));
    }
}
