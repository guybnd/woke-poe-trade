//! The calls this crate answers by itself, one after another on made-up
//! answers from the internet: calls.mjs asks today's code the same.
use serde_json::{Value, json};
use std::collections::HashMap;
use std::io::BufRead;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use woke_net::client::{Client, ClientOptions, SystemClock};
use woke_net::http::{Headers, Request, Response, Transport};
use woke_pages::desk::{Desk, Process};
use woke_pages::issue::{self, Draft, Names};
use woke_pages::{Options, Pages};

#[derive(Default)]
struct World { web: HashMap<String, Value>, asked: Vec<String>, shell: Vec<Value> }
#[derive(Clone, Default)]
struct Made(Arc<Mutex<World>>);
impl Transport for Made {
    fn send(&self, r: &Request) -> Result<Response, String> {
        let url = format!("https://{}{}", r.host, r.path);
        let mut w = self.0.lock().unwrap();
        w.asked.push(url.clone());
        let a = w.web.get(&url).ok_or("no network")?;
        Ok(Response { status: a["status"].as_u64().unwrap() as u16, headers: Headers::default(), body: a["body"].as_str().unwrap().into() })
    }
}
impl Made { fn call(&self, what: &str, of: &str) { self.0.lock().unwrap().shell.push(json!([what, of])) } }
impl Desk for Made {
    fn open_link(&self, url: &str) -> Result<(), String> { self.call("openExternal", url); Ok(()) }
    fn open_folder(&self, f: &Path) -> Result<(), String> { self.call("openPath", &f.file_name().unwrap().to_string_lossy()); Ok(()) }
    fn copy(&self, text: &str) -> Result<(), String> { self.call("copy", text); Ok(()) }
    fn system(&self) -> String { "Windows 10.0.26100 x64".into() }
    fn player(&self) -> (Option<String>, Option<String>) { (Some(r"C:\Users\Some One".into()), Some("Some One".into())) }
    fn processes(&self) -> Vec<Process> { vec![] }
}

fn main() {
    let words = |v: &Value| v.as_str().unwrap_or("").to_string();
    let list = |v: &Value| v.as_array().into_iter().flatten().map(words).collect::<Vec<_>>();
    let mut now: Option<(PathBuf, Made, Arc<Pages>)> = None;
    for line in std::io::stdin().lock().lines() {
        let m: Value = woke_background::parse(line.unwrap().as_bytes()).unwrap();
        if let Some(d) = m.get("issue") {
            let some = |v: &Value| v.as_str().map(|s| &*Box::leak(s.to_string().into_boxed_str()));
            let draft = Draft {
                kind: some(&d["kind"]).unwrap(), title: words(&d["title"]), text: words(&d["text"]), prompt: some(&d["prompt"]), hint: some(&d["hint"]),
                info: list(&d["info"]), error: words(&d["error"]), overlay_errors: words(&d["overlayErrors"]), log: words(&d["log"]),
            };
            let n = &m["names"];
            let names = Names { home: n["home"].as_str().map(Into::into), user: n["user"].as_str().map(Into::into), names: list(&n["names"]) };
            println!("{}", issue::build(&draft, &names, m["limit"].as_u64().unwrap() as usize).json());
            continue;
        }
        if let Some(kept) = m["start"].as_str() {
            let made = Made::default();
            let http = Client::with(ClientOptions::default(), Box::new(made.clone()), Box::new(SystemClock::default()));
            let pages = Pages::new(Options {
                page: kept.into(), kept: kept.into(), poe2: m["poe2"] == true, version: "1.330.47".into(), http: Some(http), desk: Arc::new(made.clone()),
                config: Arc::new(|| Value::Null), ask_about_crashes: Box::new(|| true), log: None, perf: None, heard: Default::default(),
            }, Arc::new(|_| {}));
            now = Some((kept.into(), made, pages));
            println!("{{}}");
            continue;
        }
        let (_, made, pages) = now.as_ref().unwrap();
        *made.0.lock().unwrap() = World { web: m["web"].as_object().into_iter().flatten().map(|(k, v)| (k.clone(), v.clone())).collect(), ..World::default() };
        let got = match pages.answer(m["op"].as_str().unwrap(), &m["args"]) { Ok(a) => json!({ "data": serde_json::from_str::<Value>(&a).unwrap() }), Err(e) => json!({ "error": e }) };
        let mut w = made.0.lock().unwrap();
        w.asked.sort();
        println!("{}", json!({ "got": got, "asked": w.asked, "shell": w.shell }));
    }
}
