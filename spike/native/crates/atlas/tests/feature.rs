//! Atlas strategies inside a made-up app, with no window open.
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use woke_atlas::feature::{Atlas, Do, How, Shown};
use woke_atlas::strategies::Edit;
use woke_atlas::{KIND, drawn, tree};
use woke_feature::*;
use woke_on_tree::feature::No;
use woke_settings::Game;

type Answers = Box<dyn Fn(&str, &Value) -> Asked + Send + Sync>;
struct Fake { settings: Mutex<Arc<Value>>, asked: Mutex<Vec<String>>, answers: Answers, faults: Mutex<Vec<String>> }
impl App for Fake {
    fn settings(&self) -> Arc<Value> { self.settings.lock().unwrap().clone() }
    fn change(&self, f: &mut dyn FnMut(&mut Value)) {
        let mut s = self.settings.lock().unwrap();
        let mut v = (**s).clone();
        f(&mut v);
        *s = Arc::new(v)
    }
    fn ask(&self, _: Option<Game>, op: &str, args: &Value) -> Asked { self.asked.lock().unwrap().push(op.into()); (self.answers)(op, args) }
    fn read_back(&self, _: &str, _: Option<i64>, _: u64, _: u64) -> Vec<(String, Option<i64>)> { vec![] }
    fn chat(&self, _: &str) -> u32 { panic!("chat") }
    fn search_stash(&self, _: &str) {}
    fn sound(&self, _: Sound) {}
    fn open(&self, _: &str, _: Value) {}
    fn link(&self, _: &str) {}
    fn alert(&self, _: &str, _: &str) {}
    fn tell_page(&self, _: &str, _: Value) {}
    fn log(&self, line: &str) { self.faults.lock().unwrap().push(line.into()) }
}
fn shipped() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public") }
fn data() -> String { std::fs::read_to_string(shipped().join("spare-tree/data.json")).unwrap() }
fn link(n: usize) -> String {
    let v: Value = serde_json::from_str(&data()).unwrap();
    let m = woke_atlas::model::Model::read(&v, "", &shipped()).unwrap();
    // The way to something far.
    let far = m.p.nodes.keys().copied().filter(|id| m.takes(*id)).max_by_key(|id| m.path_to(&[], *id).len()).unwrap();
    let mut way = m.path_to(&[], far);
    way.reverse();
    way.truncate(n);
    tree::encode(&way, &[])
}
fn settings(tree: &str) -> Value {
    json!({ "widgets": [{ "wmId": 7, "wmType": KIND, "strategies": [{ "id": 1, "name": "Breach", "treeUrl": tree }], "selectedId": 1 }, { "wmId": 8, "wmType": "woke-regex-library", "entries": [] }] })
}
struct Run { app: Arc<Fake>, all: Features, h: Handle<Atlas> }
fn run(game: Game, settings: Value, answers: impl Fn(&str, &Value) -> Asked + Send + Sync + 'static) -> Run {
    let app = Arc::new(Fake { settings: Mutex::new(Arc::new(settings)), asked: Mutex::default(), answers: Box::new(answers), faults: Mutex::default() });
    let all = Features::new(app.clone(), Played::new(game, "Mirage"));
    let h = all.add(|| Atlas::new(shipped));
    all.settings(&|k| k == KIND);
    let r = Run { app, all, h };
    r.until("started", |_| true);
    r
}
impl Run {
    fn until(&self, what: &str, f: impl Fn(&Shown) -> bool) -> Arc<Shown> {
        let end = Instant::now() + Duration::from_secs(20);
        loop {
            if let Some(s) = self.h.state() && f(&s) { return s }
            assert!(Instant::now() < end, "{what}");
            std::thread::sleep(Duration::from_millis(1));
        }
    }
    fn asked(&self, op: &str) -> usize { self.app.asked.lock().unwrap().iter().filter(|o| *o == op).count() }
    fn stop(self) { assert!(self.all.stop(Duration::from_secs(5))); assert_eq!(*self.app.faults.lock().unwrap(), Vec::<String>::new()) }
}
fn none(op: &str) -> Asked { match op { "doc-get" | "atlas-data-kept" | "atlas-data-keep" => Ok("null".into()), "atlas-data-download" => Err("no internet".into()), o => panic!("asked for {o}") } }

#[test]
fn the_tree_is_there_at_once_and_a_broken_one_never_is() {
    // Nothing kept, no internet: the app's own.
    let r = run(Game::Poe1, settings(&link(12)), |op, _| none(op));
    let s = r.until("the app's own", |s| s.tree.is_some());
    assert_eq!((s.tree.as_ref().unwrap().points > 100, r.asked("atlas-data-download")), (true, 0), "nobody looks at it yet");
    let source = drawn::source(r.h.clone());
    let p = source().unwrap();
    assert_eq!((p.stages[0].title.as_str(), p.stages[0].ids.len(), p.start.is_some(), p.inks.is_some()), ("Breach", 12, true, true));
    let end = Instant::now() + Duration::from_secs(5);
    while r.asked("atlas-data-download") == 0 { assert!(Instant::now() < end); std::thread::sleep(Duration::from_millis(1)) }
    r.h.act(Do::Need { again: false });
    let s = r.until("still there", |s| s.tree.is_some());
    assert_eq!((s.no_tree.clone(), r.asked("atlas-data-download")), (None, 1), "not asked for again so soon");
    r.h.act(Do::Edit(Edit::Select(None)));
    r.until("none picked", |s| s.library.selected.is_none());
    assert!(matches!(source(), Err(No::Picked(_))));
    r.stop();

    // One that can't be drawn isn't kept, one that can is.
    for (new, kept) in [("{\"nodes\":{}}".to_string(), 0), (data(), 1)] {
        let r = run(Game::Poe1, settings(&link(3)), move |op, _| if op == "atlas-data-download" { Ok(new.clone()) } else { none(op) });
        let was = r.until("the app's own", |s| s.tree.is_some()).tree.clone().unwrap();
        r.h.act(Do::Need { again: false });
        if kept == 1 { r.until("the new one", |s| s.tree.as_ref().is_some_and(|t| !Arc::ptr_eq(t, &was))); }
        r.h.act(Do::Say("now".into()));
        let end = Instant::now() + Duration::from_secs(5);
        while r.asked("atlas-data-download") == 0 || r.asked("atlas-data-keep") < kept { assert!(Instant::now() < end); std::thread::sleep(Duration::from_millis(1)) }
        std::thread::sleep(Duration::from_millis(50));
        assert_eq!((r.asked("atlas-data-keep"), r.h.state().unwrap().no_tree.clone()), (kept, None));
        r.stop();
    }

    // An address of the player's own that fails says so, and Try again asks once more.
    let mut own = settings(&link(3));
    own["widgets"][0]["dataUrl"] = "https://raw.githubusercontent.com/x/data.json".into();
    let r = run(Game::Poe1, own, |op, _| none(op));
    assert!(r.until("said", |s| s.no_tree.is_some()).tree.is_none());
    assert!(matches!(drawn::source(r.h.clone())(), Err(No::Broken(e)) if e == "no internet"));
    r.h.act(Do::Need { again: true });
    let end = Instant::now() + Duration::from_secs(5);
    while r.asked("atlas-data-download") < 2 { assert!(Instant::now() < end); std::thread::sleep(Duration::from_millis(1)) }
    r.stop();
}
#[test]
fn an_old_one_is_renewed_on_the_first_look() {
    let r = run(Game::Poe1, settings(&link(3)), |op, _| none(op));
    r.h.act(Do::Need { again: false });
    let end = Instant::now() + Duration::from_secs(5);
    while r.asked("atlas-data-download") == 0 { assert!(Instant::now() < end); std::thread::sleep(Duration::from_millis(1)) }
    r.stop();
}
#[test]
fn nothing_happens_in_poe2() {
    let r = run(Game::Poe2, settings(&link(3)), |op, _| panic!("asked for {op}"));
    r.h.act(Do::Need { again: false });
    r.h.act(Do::Say("now".into()));
    let s = r.until("said", |s| s.note.is_some());
    assert!(s.poe2 && s.library.all.is_empty());
    assert!(matches!(drawn::source(r.h.clone())(), Err(No::Picked(_))));
    r.stop();
}
#[test]
fn a_text_and_a_short_link_come_in() {
    let own = link(5);
    let code = own.rsplit('/').next().unwrap().to_string();
    let r = run(Game::Poe1, settings(""), move |op, a| match op { "atlas-short-link" => if a["id"] == "6ROH" { Ok(json!(code).to_string()) } else { Err("404".into()) }, op => none(op) });
    let import = |t: &str, name: &str, into: &str| r.h.act(Do::Import { text: t.into(), name: name.into(), into: into.into() });
    import(&own, "", "Mine / x");
    let s = r.until("a link", |s| s.import.done == 1);
    let one = s.library.picked().unwrap();
    assert_eq!((one.name.as_str(), one.folder.as_str(), &one.tree, s.import.busy), ("Imported tree", "Mine/x", &own, false));
    import("Breach rush\nhttps://poeplanner.com/a/6ROH\n8x Breach Thread\n\"!ref\"", "", "");
    let s = r.until("a guide", |s| s.import.done == 2);
    let one = s.library.picked().unwrap();
    assert_eq!((one.name.as_str(), one.threads.len(), s.regexes_of(one.id).len(), one.tree.contains("poeplanner.com/atlas-tree/")), ("Breach rush", 1, 1, true));
    let shared = s.code(&s.library.all.iter().collect::<Vec<_>>(), "");
    import("https://poeplanner.com/a/NOPE", "", "");
    let s = r.until("no such", |s| s.import.error.is_some());
    assert_eq!((s.import.error.as_deref(), s.import.busy, s.library.all.len()), (Some("Couldn't open the poeplanner link …/a/NOPE"), false, 3));
    import("https://www.pathofexile.com/fullscreen-atlas-skill-tree/AAAA", "", "");
    let s = r.until("no tree in it", |s| s.import.error.as_deref() == Some("Tree link is too short"));
    assert_eq!((s.import.busy, s.library.all.len()), (false, 3));
    import(&shared, "", "Shared");
    let s = r.until("a code", |s| s.import.done == 3);
    assert_eq!((s.library.all.len(), s.note.as_ref().unwrap().text.as_str(), s.library.selected), (6, "Imported 3 strategies", Some(s.library.all[3].id)));
    r.stop();
}
#[test]
fn undo_puts_back() {
    let r = run(Game::Poe1, settings(""), |op, _| none(op));
    r.h.act(Do::New("A".into()));
    let id = r.until("new", |s| s.new.is_some()).new.unwrap().1;
    let undo = |what: Do, text: &str| {
        let was = r.app.settings();
        r.h.act(what);
        let n = r.until(text, |s| s.note.as_ref().is_some_and(|n| n.text == text)).note.clone().unwrap();
        assert!(n.undo && r.app.settings() != was);
        r.h.act(Do::Undo(n.n));
        r.until("back", |s| s.note.is_none());
        (was, r.app.settings())
    };
    let (was, now) = undo(Do::Tree(vec![woke_tree::Change::Remove(vec![id])]), "Removed \"New strategy\"");
    assert_eq!(was, now);
    let (was, now) = undo(Do::RemoveFolder("A".into()), "Removed \"A\" and 1 strategy");
    assert_eq!(was["widgets"][0]["strategies"], now["widgets"][0]["strategies"]);
    r.h.act(Do::AddRegex(id, " ".into(), " \"x\" ".into()));
    let e = r.until("a regex", |s| s.regexes_of(id).len() == 1).regexes_of(id)[0].clone();
    assert_eq!((e.name.as_str(), e.text.as_str()), ("Regex", "\"x\""));
    let (was, now) = undo(Do::RemoveRegex(e), "Removed \"Regex\" from the Regex library");
    assert_eq!(was["widgets"][1]["entries"], now["widgets"][1]["entries"]);
    r.stop();
}
#[test]
fn pictures_add_up() {
    let r = run(Game::Poe1, settings(""), |op, a| match op {
        "atlas-shot-points" => Ok("null".into()),
        // Each shows one lit line: the first, or the second.
        "atlas-shot-read" => {
            let (lines, first) = (a["extra"].as_array().unwrap().len(), a["image"].as_str().unwrap().starts_with("data:image/png"));
            Ok(json!({ "ok": true, "lit": vec![false; a["probes"].as_array().unwrap().len()], "extraLit": (0..lines).map(|i| i == if first { 40 } else { 41 }).collect::<Vec<_>>() }).to_string())
        }
        op => none(op),
    });
    r.h.act(Do::Shot(1, Arc::new(b"\x89PNG..".to_vec())));
    r.h.act(Do::Shot(2, Arc::new(b"\xff\xd8..".to_vec())));
    r.h.act(Do::Shot(3, Arc::new(b"GIF89a".to_vec())));
    let s = r.until("read", |s| s.import.shots.len() == 3 && s.import.shots.iter().all(|x| x.how != How::Reading));
    assert_eq!(s.import.shots.iter().map(|x| x.how).collect::<Vec<_>>(), [How::Read, How::Read, How::Format]);
    assert!(s.import.passives > 0 && s.import.shots[0].own > 0 && s.import.passives >= s.import.shots[0].own.max(s.import.shots[1].own));
    r.h.act(Do::DropShot(2));
    let s = r.until("one less", |s| s.import.shots.len() == 2);
    assert_eq!((s.import.passives, s.import.shots[0].new), (s.import.shots[0].own, s.import.shots[0].own));
    r.h.act(Do::Import { text: "not used".into(), name: String::new(), into: String::new() });
    let s = r.until("in", |s| s.import.done == 1);
    assert_eq!((s.library.picked().unwrap().name.as_str(), s.import.shots.len(), s.import.passives), ("From screenshot", 0, 0));
    r.stop();
}
