//! Against today's run-as-admin.ts (goldens/desktop/admin.golden.ts).
use serde_json::{Value, json};
use std::cell::{Cell, RefCell};
use std::io::Read;
use woke_desktop::admin::*;

struct Player { rights: Rights, can: bool, always: Cell<bool>, step: RefCell<Value>, did: RefCell<Vec<Value>> }
impl Player { fn note(&self, v: Value) { self.did.borrow_mut().push(v) } }
impl Desk for &Player {
    fn rights(&self) -> Rights { self.rights }
    fn can_restart(&self) -> bool { self.can }
    fn always(&self) -> bool { self.always.get() }
    fn set_always(&self, on: bool) { self.always.set(on); self.note(json!(["always", on])) }
    fn ask(&self, always: bool) -> Answer {
        self.note(json!(["ask", TITLE, ASKS, WHY, RESTART, NOT_NOW, ALWAYS, always]));
        let a = &self.step.borrow()["answer"];
        Answer { restart: a["restart"] == true, always: a["always"] == true }
    }
    fn tell(&self, words: &str) { self.note(json!(["tell", TITLE, words])) }
    fn start(&self) -> Started {
        self.note(json!(["start"]));
        match self.step.borrow()["exit"].as_i64() { Some(0) => Started::Yes, Some(2) => Started::Declined, _ => Started::Failed }
    }
    fn quit(&self) { self.note(json!(["quit"])) }
}

#[test]
fn as_today() {
    let mut text = String::new();
    let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../goldens/desktop/admin.ndjson.gz");
    flate2::read::GzDecoder::new(std::fs::File::open(file).unwrap()).read_to_string(&mut text).unwrap();
    let (mut runs, mut asked, mut quit) = (0, 0, 0);
    for line in text.lines() {
        let run: Value = serde_json::from_str(line).unwrap();
        let ids: Vec<&str> = run["ids"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
        let rights = read(ids);
        assert_eq!(json!({ "elevated": rights.elevated, "admin": rights.admin }), run["rights"], "{}", run["ids"]);
        let player = Player { rights, can: run["can"] == true, always: Cell::new(run["always"] == true), step: Default::default(), did: Default::default() };
        let admin = Admin::new(&player);
        for s in run["steps"].as_array().unwrap() {
            player.step.replace(s.clone());
            match s["what"].as_str().unwrap() {
                "start" => assert_eq!(Some(admin.at_start(run["again"] == true)), s["ends"].as_bool(), "{run}"),
                "picked" => { assert!(admin.offered()); admin.picked() }
                _ => admin.no_access(),
            }
            let did = player.did.take();
            asked += did.iter().filter(|d| d[0] == "ask").count();
            quit += did.iter().filter(|d| d[0] == "quit").count();
            assert_eq!(json!(did), s["did"], "{s} of {run}");
        }
        runs += 1;
    }
    let different = text.lines().collect::<std::collections::HashSet<_>>().len();
    println!("admin: {runs} players, {different} distinct");
    assert!(different > 1450);
    assert!(runs == 1500 && asked > 500 && quit > 200, "{runs} {asked} {quit}");
}
