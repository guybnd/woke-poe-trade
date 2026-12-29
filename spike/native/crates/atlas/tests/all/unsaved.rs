//! Closing the Atlas window with a tree that was changed and not saved asks first. PoE 1 only, as the window.
use gpui::{AppContext as _, Context, Entity, IntoElement, Modifiers, Render, TestAppContext, VisualTestContext, Window, div, point, prelude::*, px, size};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use woke_atlas::feature::Atlas;
use woke_atlas::ui::AtlasWindow;
use woke_atlas::{KIND, tree};
use woke_feature::*;
use woke_settings::Game;
use woke_window::Windows;

struct Fake(Mutex<Arc<Value>>);
impl App for Fake {
    fn settings(&self) -> Arc<Value> { self.0.lock().unwrap().clone() }
    fn change(&self, f: &mut dyn FnMut(&mut Value)) { let mut s = self.0.lock().unwrap(); let mut v = (**s).clone(); f(&mut v); *s = Arc::new(v) }
    fn ask(&self, _: Option<Game>, op: &str, _: &Value) -> Asked { if op == "atlas-data-download" { Err("no internet".into()) } else { Ok("null".into()) } }
    fn read_back(&self, _: &str, _: Option<i64>, _: u64, _: u64) -> Vec<(String, Option<i64>)> { vec![] }
    fn chat(&self, _: &str) -> u32 { panic!("chat") }
    fn search_stash(&self, _: &str) {}
    fn sound(&self, _: Sound) {}
    fn open(&self, _: &str, _: Value) {}
    fn link(&self, _: &str) {}
    fn alert(&self, _: &str, _: &str) {}
    fn tell_page(&self, _: &str, _: Value) {}
    fn log(&self, _: &str) {}
}
fn shipped() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public") }
/// A tree of so many points.
fn link(n: usize) -> String {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(shipped().join("spare-tree/data.json")).unwrap()).unwrap();
    let m = woke_atlas::model::Model::read(&v, "", &shipped()).unwrap();
    let far = m.p.nodes.keys().copied().filter(|id| m.takes(*id)).max_by_key(|id| m.path_to(&[], *id).len()).unwrap();
    let mut way = m.path_to(&[], far);
    way.reverse();
    way.truncate(n);
    tree::encode(&way, &[])
}
struct Root(Entity<Windows>);
impl Render for Root { fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement { div().size_full().children(self.0.read(cx).frame(7).cloned()) } }

/// Where that is, as last drawn.
fn at(vx: &mut VisualTestContext, name: &str) -> Option<[i32; 4]> {
    vx.run_until_parked();
    let _ = woke_ui::places::taken();
    vx.update(|w, cx| { w.refresh(); w.draw(cx).clear(cx) });
    woke_ui::places::taken()[0].iter().find(|p| p.0 == name).map(|p| p.1)
}
#[track_caller]
fn until(vx: &mut VisualTestContext, what: &str, f: impl Fn(&mut VisualTestContext) -> bool) {
    for _ in 0..2000 { if f(vx) { return } std::thread::sleep(Duration::from_millis(5)) }
    panic!("{what}")
}
#[track_caller]
fn press(vx: &mut VisualTestContext, name: &str) {
    until(vx, &format!("no {name} on the screen"), |vx| at(vx, name).is_some());
    let (b, z) = (at(vx, name).unwrap(), vx.update(|w, _| w.scale_factor()));
    vx.simulate_click(point(px((b[0] as f32 + b[2] as f32 / 2.) / z), px((b[1] as f32 + b[3] as f32 / 2.) / z)), Modifiers::none());
    vx.run_until_parked();
}

#[gpui::test]
fn closing_with_a_changed_tree_asks_first(cx: &mut TestAppContext) {
    woke_ui::places::on();
    cx.executor().allow_parking();
    cx.update(|cx| woke_ui::init("nowhere".as_ref(), cx));
    let (saved, changed) = (link(3), link(9));
    let entry = json!({ "wmId": 7, "wmType": KIND, "wmWants": "show", "anchor": { "pos": "tl", "x": 10., "y": 10. }, "strategies": [{ "id": 1, "name": "Breach", "treeUrl": saved }], "selectedId": 1, "drafts": { "1": changed } });
    // `save`: the answer in the end. Else "Close without saving".
    for save in [false, true] {
        let app = Arc::new(Fake(Mutex::new(Arc::new(json!({ "widgets": [entry] })))));
        let all = Features::new(app.clone(), Played::new(Game::Poe1, "Mirage"));
        let h = all.add(|| Atlas::new(shipped));
        all.settings(&|k| k == KIND);
        let (mine, first) = (h.clone(), entry.clone());
        let (root, vx) = cx.add_window_view(|w, cx| Root(cx.new(|cx| {
            let mut all = Windows::new(false);
            all.add::<AtlasWindow>(move |at, w, cx| { let h = mine.of(at.id); AtlasWindow::new(at, h, w, cx) });
            all.see(true, cx);
            all.open(&first, None, w, cx);
            all
        })));
        vx.simulate_resize(size(px(1900.), px(1050.)));
        vx.update(|w, _| w.activate_window());
        let open = |vx: &mut VisualTestContext| root.read_with(vx, |r, cx| r.0.read(cx).is_open(7));
        let asked = |vx: &mut VisualTestContext| at(vx, "unsaved-question").is_some();
        until(vx, "the changed tree is known", |vx| { vx.run_until_parked(); h.state().is_some_and(|s| s.library.dirty().count() == 1) });

        press(vx, "close");
        assert!(asked(vx) && open(vx), "it asks, and is still there");
        vx.simulate_keystrokes("escape");
        assert!(!asked(vx) && open(vx), "Escape goes on with the tree");
        press(vx, "close");
        press(vx, "ask-keep");
        assert!(!asked(vx) && open(vx), "so does Keep editing");
        press(vx, "close");
        press(vx, if save { "ask-save" } else { "ask-drop" });
        assert!(!asked(vx) && !open(vx), "answered, it closes");
        let tool = || app.settings()["widgets"][0].clone();
        if save { until(vx, "never saved", |_| tool()["strategies"][0]["treeUrl"] == changed.as_str()) }
        std::thread::sleep(Duration::from_millis(100));
        let (tree, draft) = (tool()["strategies"][0]["treeUrl"].clone(), tool()["drafts"]["1"].clone());
        if save { assert_eq!((tree, draft), (json!(changed), Value::Null)) } else { assert_eq!((tree, draft), (json!(saved), json!(changed)), "what was changed stays for next time") }
        assert!(all.stop(Duration::from_secs(60)));
    }
}
