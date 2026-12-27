//! Against today's saved lists, set up as each of the four tools does (goldens/tree).
use serde_json::{Value, json};
use std::io::Read;
use woke_tree::{*, paths::Arrow};

/// Every `nth` of a kind; only those are read.
fn answers(kind: &str, nth: usize) -> Vec<Value> {
    let mut text = String::new();
    let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../goldens/tree/tree.ndjson.gz");
    flate2::read::GzDecoder::new(std::fs::File::open(file).unwrap()).read_to_string(&mut text).unwrap();
    let start = format!("{{\"kind\":\"{kind}\",");
    text.lines().filter(|l| l.starts_with(&start)).step_by(nth).map(|l| serde_json::from_str(l).unwrap()).collect()
}
fn s(v: &Value) -> String { v.as_str().unwrap_or_else(|| panic!("no text: {v}")).into() }
fn texts(v: &Value) -> Vec<String> { v.as_array().unwrap().iter().map(s).collect() }
fn ids(v: &Value) -> Vec<i64> { v.as_array().unwrap().iter().map(|i| i.as_i64().unwrap()).collect() }
fn at(key: &str) -> Option<At> {
    match key.split_at_checked(2) { Some(("s:", id)) => Some(At::Item(id.parse().unwrap())), Some(("f:", p)) => Some(At::Folder(p.into())), _ => None }
}
fn key(at: &At) -> String { match at { At::Item(id) => format!("s:{id}"), At::Folder(p) => format!("f:{p}"), At::New(p) => format!("n:{p}") } }
fn lock(p: &str) -> Option<String> { (p == "Atlas" || p.starts_with("Atlas/")).then(|| "locked".into()) }

/// The tool: what's saved, and the changes written into it.
struct Tool { name: String, names: Vec<(i64, String)>, list: List<'static>, sort: String }
impl Tool {
    fn read(&mut self, v: &Value) {
        let items = v["items"].as_array().unwrap();
        self.names = items.iter().map(|i| (i["id"].as_i64().unwrap(), s(&i["name"]))).collect();
        let shown = |i: &Value| if s(&i["name"]).is_empty() { format!("#{}", i["id"]) } else { s(&i["name"]) };
        let kept = texts(&v["kept"]);
        let order = if self.name == "searches" { Some(kept.clone()) } else { v["order"].as_array().map(|_| texts(&v["order"])) };
        self.sort = s(&v["sort"]);
        self.list = List {
            sorted: v["sorted"].as_array().map(|_| ids(&v["sorted"])),
            only: v["only"].as_array().map(|_| ids(&v["only"])),
            folders_by_name: self.sort == "name" && self.name != "builds",
            selected: v["selected"].as_i64(),
            locked: (self.name == "regex").then_some(&lock as _),
            kept_is_order: self.name == "searches",
            moves_folders: self.name == "builds",
            ..List::new(items.iter().map(|i| Item { id: i["id"].as_i64().unwrap(), folder: s(&i["folder"]), name: shown(i) }).collect(), Folders { kept, order, closed: texts(&v["closed"]) })
        };
    }
    fn apply(&mut self, changes: Vec<Change>) -> (Vec<Value>, Vec<String>) {
        let (mut log, mut focus) = (vec![], vec![]);
        for c in changes {
            match c {
                Change::Moved { from, to } => log.push(json!(["moved", from, to])),
                Change::Order(ids) => { assert_eq!(ids.len(), self.list.items.len()); self.list.items.sort_by_key(|i| ids.iter().position(|x| *x == i.id)) }
                Change::Refile(id, f) => { self.list.items.iter_mut().find(|i| i.id == id).unwrap().folder = f.clone(); log.push(json!(["refile", id, f])) }
                Change::Rename(id, n) => { self.names.iter_mut().find(|i| i.0 == id).unwrap().1 = n.clone(); log.push(json!(["rename", id, n])) }
                Change::Folders(f) => self.list.folders = f,
                Change::OwnOrder => { self.sort = "manual".into(); log.push(json!(["own-order"])) }
                Change::Select(id) => { self.list.selected = id; log.push(json!(["select", id])) }
                Change::Open(id) => log.push(json!(["open", id])),
                Change::Remove(ids) => log.push(json!(["remove", ids])),
                Change::Copy(_) => {}
                Change::Note(t) => log.push(json!(["note", t])),
                Change::Focus(a) => focus.push(key(&a)),
            }
        }
        (log, focus)
    }
    fn saved(&self) -> Value {
        let items: Vec<Value> = self.list.items.iter().map(|i| json!({ "id": i.id, "folder": i.folder, "name": self.names.iter().find(|n| n.0 == i.id).unwrap().1 })).collect();
        let f = &self.list.folders;
        json!({ "items": items, "kept": f.kept, "order": if self.name == "searches" { None } else { f.order.clone() }, "closed": f.closed, "sort": self.sort, "selected": self.list.selected })
    }
}

#[test]
fn does_as_todays_lists() {
    let mut done = std::collections::BTreeMap::<String, usize>::new();
    // Of 1040 made-up lists, each through 24 steps by chance, some of each tool: all kinds of steps are in these.
    for (nth, v) in answers("session", 9).iter().enumerate() {
        let mut tool = Tool { name: s(&v["tool"]), names: vec![], list: List::new(vec![], Folders::default()), sort: String::new() };
        tool.read(&v["start"]);
        let mut tree = Tree::default();
        for (k, st) in v["steps"].as_array().unwrap().iter().enumerate() {
            let op = s(&st["op"]);
            let here = || { let mut o = st.clone(); o.as_object_mut().unwrap().remove("after"); format!("{} {nth}, step {k}: {o}\nbefore: {:?}", v["tool"], v["steps"][k.wrapping_sub(1)]["after"]) };
            let list = tool.list.clone();
            let mut out = match op.as_str() {
                "click" => tree.click(&list, st["id"].as_i64().unwrap(), Click { ctrl: st["ctrl"] == true, shift: st["shift"] == true, again: st["again"] == true }),
                "drop" => {
                    let rows: Vec<At> = tree.rows(&list).into_iter().map(|r| r.at).collect();
                    assert!(tree.drag(&list, &at(&s(&st["from"])).unwrap()));
                    let on = at(&s(&st["on"]));
                    tree.over(on.as_ref().map(|o| (o, st["y"].as_f64().unwrap() as f32)));
                    let marks: Vec<_> = rows.iter().map(|r| tree.mark(r).map(|m| match m { Mark::Before => "before", Mark::After => "after", Mark::Into => "into" })).collect();
                    assert_eq!(json!(marks), st["marks"], "{}", here());
                    assert_eq!(json!(tree.to_top()), st["top"], "{}", here());
                    let mut list = list;
                    let waits = tree.waits_on(&list).map(str::to_string).filter(|_| st["held"] == true);
                    assert_eq!(json!(waits.is_some()), st["opened"], "{}", here());
                    if let Some(p) = waits { tool.apply(tree.open(&tool.list.clone(), &p)); list = tool.list.clone(); }
                    tree.drop(&list)
                }
                "alt" => {
                    let arrow = match s(&st["key"]).as_str() { "ArrowUp" => Arrow::Up, "ArrowDown" => Arrow::Down, _ => Arrow::Left };
                    tree.key(&list, &at(&s(&st["on"])).unwrap(), Key::Arrow(arrow)).unwrap_or_default()
                }
                "edit" => {
                    let (on, kind) = (at(&s(&st["on"])).unwrap(), if st["kind"] == "move" { Kind::Move } else { Kind::Rename });
                    let mut out = match on { At::Item(id) if st["group"] == true => tree.edit_group(&list, id), on => tree.edit(&list, on, kind) };
                    assert_eq!(json!(tree.editing.as_ref().map(|e| e.start.clone())), st["start"], "{}", here());
                    out.extend(tree.finish_edit(&list, &s(&st["said"])));
                    out
                }
                "new" => {
                    let out = tree.new_folder(&list, &s(&st["parent"]));
                    tool.apply(out);
                    let list = tool.list.clone();
                    assert_eq!(json!(tree.rows(&list).iter().map(|r| key(&r.at)).collect::<Vec<_>>()), st["drawn"], "{}", here());
                    match st["said"].as_str() { Some(t) => tree.finish_edit(&list, t), None => { tree.cancel_edit(); vec![] } }
                }
                "toggle" => tree.toggle(&list, &s(&st["path"])),
                "sort" => tree.sort(&list, &s(&st["path"])),
                "all" => if st["open"] == true { tree.open_all(&list) } else { tree.close_all(&list) },
                "remove" => tree.key(&list, &At::Item(st["id"].as_i64().unwrap()), Key::Delete).unwrap(),
                "inside" => { assert_eq!(json!(list.inside(&s(&st["path"]))), st["ids"], "{}", here()); vec![] }
                _ => vec![],
            };
            // Today's tells these to each other: the icons of a list with records go first.
            out.retain(|c| !matches!(c, Change::Copy(_)));
            *done.entry(op.clone()).or_default() += !out.is_empty() as usize;
            let (log, focus) = tool.apply(out);
            assert_eq!(json!(log), st["log"], "{}", here());
            assert_eq!(json!(focus), st["focus"], "{}", here());
            let after = &st["after"];
            if op == "filter" { if v["steps"][k.wrapping_sub(1)]["after"]["picked"] != after["picked"] { tree.filtered() } }
            if op == "resort" { tool.sort = s(&after["sort"]) }
            let mut today = after.clone();
            for k in ["sorted", "only", "picked", "folders", "rows"] { today.as_object_mut().unwrap().remove(k); }
            assert_eq!(tool.saved(), today, "{}", here());
            tool.read(after);
            assert_eq!(json!(tree.picked), after["picked"], "{}", here());
            assert_eq!(json!(tool.list.all_folders()), after["folders"], "{}", here());
            let rows: Vec<Value> = tree.rows(&tool.list).iter().map(|r| if matches!(r.at, At::Folder(_)) { json!([key(&r.at), r.depth, r.total, r.open]) } else { json!([key(&r.at), r.depth]) }).collect();
            assert_eq!(json!(rows), after["rows"], "{}", here());
        }
    }
    println!("{done:?}");
    assert!(["click", "drop", "alt", "edit", "new", "sort", "remove"].iter().all(|o| done[*o] > 15), "{done:?}");
}

#[test]
fn undo_puts_back_as_today() {
    let read = |v: &Value| v.as_array().unwrap().iter().map(|i| (i["id"].as_i64().unwrap(), s(&i["n"]))).collect::<Vec<_>>();
    for v in answers("undo", 1) {
        let mut list = read(&v["list"]);
        let gone = take_out(&mut list, |i| i.0, &ids(&v["ids"]));
        assert_eq!(list, read(&v["left"]));
        let mut now = read(&v["now"]);
        put_back(&mut now, |i| i.0, gone, |i, id| i.0 = id);
        assert_eq!(now, read(&v["back"]), "{v}");
    }
}

#[test]
fn sorts_names_as_today() {
    let sign = |o: std::cmp::Ordering| o as i64;
    let wrong: Vec<String> = answers("names", 1).iter().filter_map(|v| {
        let (a, b) = (s(&v["a"]), s(&v["b"]));
        let ours = (sign(woke_base::names::by_name(&a, &b)), sign(woke_base::names::by_name_and_number(&a, &b)));
        (json!([ours.0, ours.1]) != json!([v["plain"], v["numbers"]])).then(|| format!("{a:?} {b:?} ours {ours:?} today {} {}", v["plain"], v["numbers"]))
    }).collect();
    assert!(wrong.is_empty(), "{} wrong\n{}", wrong.len(), wrong[..wrong.len().min(40)].join("\n"));
}
