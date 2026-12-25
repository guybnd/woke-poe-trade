//! Everything around the windows, made up and in memory.
use flate2::read::GzDecoder;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::sync::{Arc, Mutex};
use woke_feature::*;
use woke_settings::Game;

/// The app, with everything in memory.
pub struct Fake { pub settings: Mutex<Arc<Value>>, pub app: Mutex<Value>, pub looks: Mutex<Value>, pub asked: Mutex<Vec<(String, Value)>>, pub opened: Mutex<Vec<String>>, pub unknown: Mutex<Vec<String>>, /** What some of it answers in this test. */ pub answers: Mutex<HashMap<String, Value>> }
impl App for Fake {
    fn data_root(&self, _: Game) -> std::path::PathBuf { concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../renderer/public").into() }
    fn settings(&self) -> Arc<Value> { self.settings.lock().unwrap().clone() }
    fn change(&self, f: &mut dyn FnMut(&mut Value)) { let mut s = self.settings.lock().unwrap(); let mut v = (**s).clone(); f(&mut v); *s = Arc::new(v) }
    fn ask(&self, _: Option<Game>, op: &str, args: &Value) -> Asked {
        self.asked.lock().unwrap().push((op.into(), args.clone()));
        // By game first: "setup-game-logs poe2".
        let of = self.answers.lock().unwrap().get(&format!("{op} {}", args["game"].as_str().unwrap_or(""))).cloned();
        if let Some(v) = of { return if v == "fails" { Err("no answer".into()) } else { Ok(v.to_string()) } }
        Ok(match op {
            "setup-prefs" => self.app.lock().unwrap().to_string(),
            "setup-prefs-set" => { let mut a = self.app.lock().unwrap(); for (k, v) in args.as_object().unwrap() { a[k] = v.clone() } a.to_string() }
            "looks" => self.looks.lock().unwrap().to_string(),
            "looks-set" => { let mut a = self.looks.lock().unwrap(); for (k, v) in args.as_object().unwrap() { a[k] = v.clone() } a.to_string() }
            "path-stat" => json!({ "exists": args["path"] == "C:\\Games\\Client.txt", "isDir": false }).to_string(),
            "browse-path" | "setup-browse-log" => json!("C:\\Games\\Client.txt").to_string(),
            "hotkey-failures" => json!({ "failed": [] }).to_string(),
            "app-log" => json!("12:00 started\n12:01 all is well").to_string(),
            "licences" => json!("MIT").to_string(),
            "setup-game-logs" => "[]".into(),
            "issue-report" => json!({ "title": args["title"], "body": args["text"], "labels": args["kind"], "clipboard": null }).to_string(),
            "updater" => json!({ "state": "initial" }).to_string(),
            _ => { self.unknown.lock().unwrap().push(op.into()); return Err("not in this test".into()) }
        })
    }
    fn read_back(&self, _: &str, _: Option<i64>, _: u64, _: u64) -> Vec<(String, Option<i64>)> { vec![] }
    fn chat(&self, _: &str) -> u32 { 0 }
    fn search_stash(&self, _: &str) {}
    fn sound(&self, _: Sound) {}
    fn open(&self, kind: &str, _: Value) { self.opened.lock().unwrap().push(kind.into()) }
    fn link(&self, url: &str) { self.opened.lock().unwrap().push(url.into()) }
    fn alert(&self, _: &str, _: &str) {}
    fn tell_page(&self, _: &str, _: Value) {}
    fn log(&self, line: &str) { println!("log: {line}") }
}
impl Fake {
    /// The settings of a new player, as today's app writes them.
    pub fn new(poe2: bool) -> Arc<Fake> {
        let file = format!("{}/../../goldens/options/controls-{}.ndjson.gz", env!("CARGO_MANIFEST_DIR"), if poe2 { "poe2" } else { "poe1" });
        let first: Value = serde_json::from_str(&BufReader::new(GzDecoder::new(std::fs::File::open(file).unwrap())).lines().next().unwrap().unwrap()).unwrap();
        Arc::new(Fake { settings: Mutex::new(Arc::new(first["base"].clone())), app: Mutex::new(json!({ "stashReader": true, "poe2StashSync": true })), looks: Mutex::new(json!({})), asked: Mutex::default(), opened: Mutex::default(), unknown: Mutex::default(), answers: Mutex::default() })
    }
}
