//! A made-up app for the examples, and an evening of the comparison with today's app.
use serde_json::{Value, json};
use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::sync::{Arc, Mutex};
use woke_base::time::now_ms;
use woke_feature::*;
use woke_settings::Game;

pub type Lines = Vec<(String, i64)>;
pub struct Fake { pub settings: Mutex<Value>, pub docs: Mutex<HashMap<String, Value>>, pub lines: Lines, pub links: Mutex<Vec<String>>, pub layout: Mutex<Result<String, String>>, /** The build in use, as PoB saved it. */ pub build: String }
impl App for Fake {
    fn settings(&self) -> Arc<Value> { Arc::new(self.settings.lock().unwrap().clone()) }
    fn change(&self, f: &mut dyn FnMut(&mut Value)) { f(&mut self.settings.lock().unwrap()) }
    fn ask(&self, _: Option<Game>, op: &str, args: &Value) -> Asked {
        let key = args["key"].as_str().unwrap_or("").to_string();
        let mut docs = self.docs.lock().unwrap();
        Ok(match op {
            "doc-get-strict" => docs.get(&key).unwrap_or(&Value::Null).to_string(),
            "doc-put" => { docs.insert(key, args["value"].clone()); "true".into() }
            "doc-delete" => { docs.remove(&key); "true".into() }
            "lab-layout-image" => return self.layout.lock().unwrap().clone().map(|u| json!(u).to_string()),
            "game-log-range" => {
                let (from, to) = (args["from"].as_i64().unwrap(), args["to"].as_i64().unwrap());
                json!({ "path": "log", "lines": self.lines.iter().filter(|l| (from..=to).contains(&l.1)).map(|l| &l.0).collect::<Vec<_>>() }).to_string()
            }
            "character-sync" => "{}".into(),
            "pob-xml" => json!(self.build).to_string(),
            other => panic!("{other}"),
        })
    }
    fn read_back(&self, _: &str, since: Option<i64>, from: u64, to: u64) -> Vec<(String, Option<i64>)> {
        self.lines[from as usize..to as usize].iter().filter(|l| since.is_none_or(|s| l.1 >= s.div_euclid(1000) * 1000)).map(|l| (l.0.clone(), Some(l.1))).collect()
    }
    fn chat(&self, _: &str) -> u32 { 0 }
    fn search_stash(&self, _: &str) {}
    fn sound(&self, _: Sound) {}
    fn open(&self, _: &str, _: Value) {}
    fn link(&self, url: &str) { self.links.lock().unwrap().push(url.into()) }
    fn alert(&self, _: &str, _: &str) {}
    fn tell_page(&self, _: &str, _: Value) {}
    fn log(&self, line: &str) { println!("log: {line}") }
}
/// An evening's lines up to `part` of it, the last of them 20 s ago.
pub fn evening(game: &str, scene: i64, part: f64) -> Lines {
    let file = format!("{}/../../goldens/campaign/{game}.ndjson.gz", env!("CARGO_MANIFEST_DIR"));
    let play = BufReader::new(flate2::read::GzDecoder::new(std::fs::File::open(file).unwrap())).lines().map(|l| serde_json::from_str::<Value>(&l.unwrap()).unwrap()).find(|l| l["kind"] == "play" && l["scene"] == scene).unwrap();
    let mut out: Lines = vec![];
    for s in play["steps"].as_array().unwrap() { for k in ["back", "live"] { for l in s[k].as_array().into_iter().flatten() {
        let text = l[0].as_str().unwrap();
        out.push((text.into(), woke_background::line_time(text.as_bytes()).unwrap()));
    } } }
    out.truncate((out.len() as f64 * part) as usize);
    let by = (now_ms() - 20_000) / 1000 * 1000 - out.last().unwrap().1;
    out.iter_mut().for_each(|l| l.1 += by);
    out
}
