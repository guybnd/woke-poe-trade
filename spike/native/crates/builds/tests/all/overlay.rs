//! A build on the game's own passive tree against today's page (goldens/builds/overlay.golden.ts).
use serde_json::{Value, json};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use woke_builds::drawn::{source, stage, whole};
use woke_builds::passives::Passives;
use woke_on_tree::feature::{Do, Else, No, OnTree, Outside, Sources, Which};
use woke_on_tree::plan::{Course, Plan};
use woke_pob::in_use::{Progress, Reader, real};
use woke_pob::parse::details;
use woke_settings::Game;

use crate::made;
#[path = "../../../on-tree/tests/like/mod.rs"]
mod like;
use like::*;
use made::{Still, shot};

fn golden(name: &str) -> Value { serde_json::from_reader(flate2::read::GzDecoder::new(std::fs::File::open(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../goldens").join(name)).unwrap())).unwrap() }

#[derive(Default)]
struct Drawn { marks: Mutex<Vec<Value>>, said: Mutex<Vec<String>> }
impl Outside for Drawn {
    fn draw(&self, what: Value) { self.marks.lock().unwrap().push(what) }
    fn say(&self, text: &str, _: Duration) { self.said.lock().unwrap().push(text.into()) }
}
#[track_caller]
fn until(what: &str, f: impl Fn() -> bool) { let end = Instant::now() + Duration::from_secs(20); while !f() { assert!(Instant::now() < end, "{what}"); std::thread::sleep(Duration::from_millis(3)) } }

/// The whole way: the key, the game's screen as it was once played, the marks.
#[test]
fn the_key_draws_it_on_the_games_tree() {
    let r = made::run("ontree", Game::Poe1, &[("a.xml", 1)], json!({ "activeBuild": "a.xml" }), json!({ "charName": "Sela", "level": 40, "act": 5, "className": "", "gemsGot": [] }));
    let still = Arc::new(Still(Mutex::new(shot("area-mods-real-1.png"))));
    let to = Arc::new(Mutex::new(vec![]));
    let heard = to.clone();
    let ocr = woke_screen::Ocr::with(std::path::PathBuf::from("none"), 1);
    let screen = Arc::new(woke_screen::Screen::new(still.clone(), Arc::new(move |_: &str, v: Value| heard.lock().unwrap().push(v)), ocr, None));
    *r.app.screen.lock().unwrap() = Some(screen.clone());
    let out = Arc::new(Drawn::default());
    let (o, from) = (out.clone(), Sources { build: source(r.h.clone()), atlas: Arc::new(|| Err(No::Picked("Pick a strategy first.".into()))) });
    let h = r.all.add(move || OnTree::new(o.clone(), from.clone()));
    r.set(|_| {});
    r.until("read", |s| s.in_use.is_some() && s.passives.is_some());
    let on = || h.state().map(|s| s.on);
    until("it runs", || on().is_some());

    // The tree isn't open: that's said, by the key and by the icon. Nothing is drawn.
    let closed = "Open the passive tree first (no tree found on screen).";
    h.act(Do::Press);
    until("said by the key", || !out.said.lock().unwrap().is_empty());
    assert_eq!((out.said.lock().unwrap().remove(0).as_str(), on(), out.marks.lock().unwrap().len()), (closed, Some(None), 0));
    h.act(Do::Toggle(Which::Build, Else::Say));
    until("said", || !out.said.lock().unwrap().is_empty());
    assert_eq!(out.said.lock().unwrap().remove(0), closed);
    // From the icon the window opens then.
    h.act(Do::Toggle(Which::Build, Else::Open));
    until("opened", || r.app.opened.lock().unwrap().iter().any(|o| o.0 == "woke-pob-builds"));

    let truth: Value = serde_json::from_reader(std::fs::File::open(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../testing/fixtures/screens/passive-tree-real-zoomed-out.json")).unwrap()).unwrap();
    *still.0.lock().unwrap() = shot("passive-tree-real-zoomed-out.png");
    let from = Instant::now();
    h.act(Do::Press);
    until("drawn", || on() == Some(Some(Which::Build)));
    until("marks", || !out.marks.lock().unwrap().is_empty());
    println!("from the key to the marks: {:?}", from.elapsed());
    let m = out.marks.lock().unwrap().remove(0);
    assert_eq!((&m["kind"], &m["of"]), (&json!("tree-marks"), &json!("build")));
    let (zoom, asked) = (m["marks"]["view"]["zoom"].as_f64().unwrap(), truth["zoom"].as_f64().unwrap());
    assert!((zoom / asked - 1.).abs() < 0.01, "{zoom} {asked}");
    // The build's first tree has three points, none beside another.
    assert_eq!((&m["marks"]["note"]["line"][0]["text"], m["marks"]["strokes"][1]["rings"].as_array().unwrap().len()), (&json!("3 to take"), 3));

    // Dragged and let go: it's looked at again. The key puts it away.
    screen.input(woke_screen::Input::Down { button: 1, x: 900, y: 900 });
    screen.input(woke_screen::Input::Move { x: 940, y: 930 });
    screen.input(woke_screen::Input::Up { button: 1, x: 940, y: 930 });
    until("settled", || to.lock().unwrap().iter().any(|v| v["data"]["kind"] == "settle"));
    r.all.told("tree-overlay", &json!({ "kind": "settle" }));
    until("again", || out.marks.lock().unwrap().iter().any(|m| m["marks"].is_object()));
    h.act(Do::Press);
    until("away", || on() == Some(None));
    assert!(out.marks.lock().unwrap().last().unwrap()["marks"].is_null());
    until("the reader rests", || !screen.listening());

    // It goes too when the overlay opens over it.
    h.act(Do::Toggle(Which::Build, Else::Say));
    until("drawn again", || on() == Some(Some(Which::Build)));
    r.all.told(woke_feature::topics::OVERLAY, &json!(true));
    until("gone", || on() == Some(None));
    // Without refunds nothing off the build is looked at.
    r.set(|s| s["widgets"][0]["treeRefunds"] = json!(false));
    r.until("off", |s| s.tool["treeRefunds"] == false);
    out.marks.lock().unwrap().clear();
    h.act(Do::Press);
    until("drawn without", || !out.marks.lock().unwrap().is_empty());
    assert!(!out.marks.lock().unwrap()[0]["marks"]["note"]["line"].to_string().contains("to refund"));
    assert_eq!(*r.app.faults.lock().unwrap(), Vec::<String>::new());
}
