//! What is done to the saved strategies (atlas-strategies.test.ts, and what AtlasWindow.vue does).
use serde_json::{Value, json};
use woke_atlas::loadout::Thread;
use woke_atlas::strategies::{self as ops, Edit, Library, Set, Strategy};
use woke_atlas::tree;
use woke_regex_library::save;
use woke_tree::Change;

const AT: i64 = 7;
fn strategy(id: i64, name: &str, folder: &str) -> Value { json!({ "id": id, "name": name, "folder": folder, "treeUrl": "", "threads": [], "tags": [], "scarabs": "", "device": "", "regex": "", "notes": "", "league": "", "ours": 1 }) }
fn settings(all: Vec<Value>) -> Value {
    json!({ "widgets": [
        { "wmId": 3, "wmType": "woke-atlas-strategies", "strategies": [strategy(1, "Another list's", "")], "selectedId": 1 },
        { "wmId": AT, "wmType": "woke-atlas-strategies", "strategies": all, "selectedId": 1 },
        { "wmId": 8, "wmType": "woke-regex-library", "entries": [] }
    ] })
}
fn lib(s: &Value) -> Library { Library::read(&s["widgets"][1]) }
fn link(ids: &[u64]) -> String { tree::encode(ids, &[]) }
fn names(s: &Value) -> Vec<(i64, String)> { lib(s).all.iter().map(|s| (s.id, s.name.clone())).collect() }
fn filed(s: &Value, folder: &str) -> Vec<(String, String)> { save::within(s, false, folder).into_iter().map(|e| (e.name, e.text)).collect() }

#[test]
fn drafts() {
    let mut s = settings(vec![strategy(1, "Breach", ""), strategy(2, "Ritual", "")]);
    let other = s["widgets"][0].clone();
    ops::edit(&mut s, AT, &Edit::Of(1, Set::Tree(link(&[1, 2]))), 10.);
    ops::edit(&mut s, AT, &Edit::Draft(1, link(&[1, 2, 3])), 11.);
    let l = lib(&s);
    let one = l.get(1).unwrap();
    assert!(l.is_dirty(one) && one.tree == link(&[1, 2]) && l.tree_of(one) == link(&[1, 2, 3]));
    // Back at the saved one, however it's written.
    ops::edit(&mut s, AT, &Edit::Draft(1, format!("{}#x", link(&[1, 2]))), 12.);
    assert!(lib(&s).dirty().next().is_none());
    // Another order is another plan.
    ops::edit(&mut s, AT, &Edit::Draft(1, link(&[2, 1])), 13.);
    assert_eq!(lib(&s).dirty().count(), 1);
    ops::edit(&mut s, AT, &Edit::Save(1), 14.);
    let l = lib(&s);
    assert!(l.dirty().next().is_none() && l.get(1).unwrap().tree == link(&[2, 1]) && l.get(1).unwrap().changed == 14.);
    ops::edit(&mut s, AT, &Edit::Draft(1, link(&[5])), 15.);
    ops::edit(&mut s, AT, &Edit::Discard(1), 16.);
    assert_eq!(lib(&s).tree_of(lib(&s).get(1).unwrap()), link(&[2, 1]));
    assert_eq!(s["widgets"][1]["strategies"][0]["ours"], 1, "what isn't known stays");
    assert_eq!(s["widgets"][0], other, "nor is another list touched");
}

#[test]
fn removed_and_back() {
    let mut s = settings(vec![strategy(1, "Breach", ""), strategy(2, "Ritual", "A"), strategy(3, "Alch", "A/B")]);
    ops::edit(&mut s, AT, &Edit::Draft(2, link(&[9])), 1.);
    ops::edit(&mut s, AT, &Edit::Points(2, Some(4)), 1.);
    ops::edit(&mut s, AT, &Edit::Select(Some(2)), 1.);
    let before = s.clone();
    let undo = ops::remove(&mut s, AT, &[2]).unwrap();
    assert_eq!((undo.count(), lib(&s).selected, s["widgets"][1]["drafts"].clone()), (1, None, json!({})));
    let mut free = s.clone();
    ops::undo(&mut free, AT, undo.clone());
    assert_eq!(free, before);
    // Its number went to one made since: it comes back under another, with what is its own.
    ops::remove(&mut s, AT, &[3]);
    let new = ops::add(&mut s, AT, &Strategy { name: "New".into(), ..Strategy::default() }, &[], 5.);
    assert_eq!(new, 2);
    ops::undo(&mut s, AT, undo);
    let l = lib(&s);
    assert_eq!(names(&s), [(1, "Breach".into()), (3, "Ritual".into()), (2, "New".into())]);
    assert_eq!((l.selected, l.points_of(3), l.points_of(2)), (Some(3), Some(4), None));
    assert!(l.is_dirty(l.get(3).unwrap()) && !l.is_dirty(l.get(2).unwrap()));
    assert!(ops::remove(&mut s, AT, &[77]).is_none());

    let mut s = before;
    ops::apply(&mut s, AT, &[Change::Folders(woke_tree::Folders { kept: vec!["A".into(), "A/Empty".into(), "C".into()], order: Some(vec!["C".into(), "A".into()]), closed: vec![] })]);
    let before = s.clone();
    let undo = ops::remove_folder(&mut s, AT, "A");
    assert_eq!((undo.count(), lib(&s).folders.kept, lib(&s).folders.order), (2, vec!["C".to_string()], Some(vec!["C".to_string()])));
    ops::undo(&mut s, AT, undo);
    assert_eq!((names(&s), lib(&s).folders.order, lib(&s).selected), (names(&before), Some(vec!["C".into(), "A".into()]), Some(2)));
    assert_eq!(lib(&s).all_folders(), ["A", "A/B", "A/Empty", "C"]);
}

#[test]
fn regexes_go_along() {
    let mut old = strategy(1, "Breach", "Juice");
    old["regex"] = "\"!ref\"".into();
    let mut s = settings(vec![old, strategy(2, "Breach", "Juice")]);
    let l = lib(&s);
    assert_eq!((l.all[0].regexes.as_str(), l.all[1].regexes.as_str()), ("Atlas strategies/Juice/Breach", "Atlas strategies/Juice/Breach (2)"));
    assert_eq!(ops::regexes(&s, &l.all[0]).len(), 1);
    // The one from before the library goes there with the first change.
    ops::edit(&mut s, AT, &Edit::Of(1, Set::Notes("x".into())), 1.);
    assert_eq!((filed(&s, "Atlas strategies/Juice/Breach"), lib(&s).all[0].regex.as_str()), (vec![("Map mods".into(), "\"!ref\"".into())], ""));
    let two = ops::duplicate(&mut s, AT, 1, 2.).unwrap();
    let l = lib(&s);
    assert_eq!((l.selected, l.get(two).unwrap().name.as_str(), l.get(two).unwrap().regexes.as_str()), (Some(two), "Breach (copy)", "Atlas strategies/Juice/Breach (copy)"));
    assert_eq!(filed(&s, "Atlas strategies/Juice/Breach (copy)"), filed(&s, "Atlas strategies/Juice/Breach"));
    ops::apply(&mut s, AT, &[Change::Refile(1, "Boss".into()), Change::Rename(1, "A/B".into())]);
    assert_eq!(lib(&s).get(1).unwrap().regexes, "Atlas strategies/Boss/A-B");
    assert_eq!((filed(&s, "Atlas strategies/Boss/A-B").len(), filed(&s, "Atlas strategies/Juice/Breach").len()), (1, 0));
    // A removed one's folder still holds its regexes: a new one of its name doesn't get them.
    ops::remove(&mut s, AT, &[1]);
    let new = ops::add(&mut s, AT, &Strategy { name: "A/B".into(), folder: "Boss".into(), ..Strategy::default() }, &[("Mine".into(), "abc".into())], 3.);
    assert_eq!(lib(&s).get(new).unwrap().regexes, "Atlas strategies/Boss/A-B (2)");
    assert_eq!(filed(&s, "Atlas strategies/Boss/A-B (2)"), [("Mine".to_string(), "abc".to_string())]);
}

#[test]
fn save_as_and_loadout() {
    let mut s = settings(vec![strategy(1, "Breach", "Juice")]);
    ops::edit(&mut s, AT, &Edit::Of(1, Set::Tree(link(&[1]))), 1.);
    ops::edit(&mut s, AT, &Edit::Of(1, Set::Threads(vec![Thread { kind: "Breach".into(), count: 8 }])), 1.);
    ops::edit(&mut s, AT, &Edit::Draft(1, link(&[1, 2])), 2.);
    ops::apply(&mut s, AT, &[Change::Folders(woke_tree::Folders { kept: vec![], order: None, closed: vec!["Juice".into()] })]);
    let new = ops::save_as(&mut s, AT, 1, "Breach (new)", 3.).unwrap();
    let l = lib(&s);
    let (one, two) = (l.get(1).unwrap(), l.get(new).unwrap());
    assert_eq!((one.tree.clone(), two.tree.clone(), l.dirty().count(), l.selected), (link(&[1]), link(&[1, 2]), 0, Some(new)));
    assert_eq!((two.threads.clone(), two.folder.as_str(), l.folders.closed.len()), (one.threads.clone(), "Juice", 0));
    // Nothing really changed: no new time for the sort.
    ops::edit(&mut s, AT, &Edit::Of(1, Set::Notes(String::new())), 9.);
    assert_eq!(lib(&s).get(1).unwrap().changed, 1.);
}

/// A number that's used again brings nothing of who had it.
#[test]
fn a_new_one_has_nothing_of_the_one_before() {
    let mut s = settings(vec![strategy(1, "One", "")]);
    (s["widgets"][1]["drafts"], s["widgets"][1]["pointsAt"]) = (json!({ "2": link(&[1, 2]) }), json!({ "1": 3, "2": 5 }));
    let id = ops::add(&mut s, AT, &Strategy { name: "Two".into(), ..Strategy::default() }, &[], 1.);
    let l = lib(&s);
    assert_eq!((id, l.points_of(1), l.points_of(2), l.is_dirty(l.get(2).unwrap())), (2, Some(3), None, false));
}
