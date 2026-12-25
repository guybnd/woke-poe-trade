//! Today's page over the real port, without the app: `page <built page> <poe1|poe2> [--listen=…]`.
//! Prints the links. A line on stdin is an item the game had under the mouse;
//! `tell <json>` changes a setting in the app; `renew` is a change of games.
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use woke_pages::desk::{Desk, Process};
use woke_pages::{Pages, Said};
use woke_settings::merge::merge;
use woke_tab::settings::{Saved, Theirs};
use woke_tab::{Answer, App, Ask, Line, Listen, Options, Say, Server};

struct NoDesk;
impl Desk for NoDesk {
    fn open_link(&self, url: &str) -> Result<(), String> { println!("link {url}"); Ok(()) }
    fn open_folder(&self, _: &Path) -> Result<(), String> { Ok(()) }
    fn copy(&self, _: &str) -> Result<(), String> { Ok(()) }
    fn system(&self) -> String { "Test".into() }
    fn player(&self) -> (Option<String>, Option<String>) { (None, None) }
    fn processes(&self) -> Vec<Process> { vec![] }
}
#[derive(Default)]
struct Now { settings: Mutex<Option<String>>, theirs: Mutex<Theirs>, tabs: Mutex<Vec<(u64, Say)>> }
struct Page { page: PathBuf, kept: PathBuf, poe2: bool, now: Arc<Now>, files: Arc<Pages> }
fn pages(page: &Path, kept: &Path, poe2: bool, now: &Arc<Now>, say: impl Fn(String) + Send + Sync + 'static) -> Arc<Pages> {
    let now = now.clone();
    let config = move || {
        let s = now.settings.lock().unwrap().clone();
        if let Some(v) = s.as_ref().and_then(|s| serde_json::from_str(s).ok()) { now.theirs.lock().unwrap().load(Arc::new(v)) }
        woke_pages::config("0.0.1", s.as_deref())
    };
    Pages::new(woke_pages::Options { page: page.into(), kept: kept.into(), poe2, version: "0.0.1".into(), http: None, desk: Arc::new(NoDesk), config: Arc::new(config), ask_about_crashes: Box::new(|| false), log: None, perf: None, heard: Default::default() }, Arc::new(say))
}
impl App for Page {
    fn ask(&self, a: Ask) -> Answer {
        let got = self.files.ask(&woke_pages::Ask { method: a.method, path: a.path, headers: a.headers, body: a.body });
        Answer { status: got.status, headers: got.headers, body: got.body }
    }
    fn line(&self, say: Say, _: bool) -> Box<dyn Line> {
        let to = say.clone();
        let pages = pages(&self.page, &self.kept, self.poe2, &self.now, move |w| to(w));
        let mut tabs = self.now.tabs.lock().unwrap();
        let id = tabs.last().map_or(0, |t| t.0 + 1);
        tabs.push((id, say));
        self.now.theirs.lock().unwrap().came(id);
        println!("tab {id} came");
        Box::new(Tab(id, self.now.clone(), pages))
    }
}
impl Drop for Page { fn drop(&mut self) { println!("nothing left") } }
struct Tab(u64, Arc<Now>, Arc<Pages>);
impl Line for Tab {
    fn hear(&mut self, words: &str) {
        match self.2.hear(words) {
            Said::Save { value, text, quiet, had, .. } => {
                println!("tab {} saves, quiet {quiet}, says what from: {}", self.0, had.is_some());
                let mut theirs = self.1.theirs.lock().unwrap();
                let now: serde_json::Value = self.1.settings.lock().unwrap().as_deref().and_then(|s| serde_json::from_str(s).ok()).unwrap_or_default();
                let had = had.or_else(|| theirs.last(self.0).map(|l| (*l).clone())).unwrap_or_else(|| now.clone());
                let all = merge(&had, &value, &now);
                *self.1.settings.lock().unwrap() = Some(all.to_string());
                let back = theirs.saved(self.0, Saved { value, text: &text, had: &had, quiet, altered: false }, &all);
                for t in &*self.1.tabs.lock().unwrap() {
                    if let Some(w) = if t.0 == self.0 { back.clone() } else { theirs.news(t.0, &all) } { t.1(woke_pages::tell::changed(&w)) }
                }
            }
            Said::Nothing => {}
            said => println!("tab {} said {said:?}", self.0),
        }
    }
}
impl Drop for Tab { fn drop(&mut self) { println!("tab {} went", self.0); self.1.tabs.lock().unwrap().retain(|t| t.0 != self.0); self.1.theirs.lock().unwrap().went(self.0) } }

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (page, poe2) = (PathBuf::from(&args[0]), args[1] == "poe2");
    let kept = std::env::temp_dir().join(format!("woke-tab-page-{}", std::process::id()));
    let now: Arc<Now> = Arc::default();
    let (n, k) = (now.clone(), kept.clone());
    let make = move || Arc::new(Page { page: page.clone(), kept: k.clone(), poe2, now: n.clone(), files: pages(&page, &k, poe2, &n, |_| {}) }) as Arc<dyn App>;
    let s = Server::start(Options { listen: Listen::of(&args).map(|l| l.expect("an address")), key_file: kept.join("key"), make: Arc::new(make), idle: Duration::from_secs(5) }).expect("a port");
    println!("open {}", s.link().unwrap());
    if let Some(l) = s.link_from_afar() { println!("afar {l}") }
    for line in std::io::stdin().lines().map_while(Result::ok) {
        if line == "renew" { s.renew(); continue }
        if let Some(change) = line.strip_prefix("tell ") {
            let mut all: serde_json::Value = serde_json::from_str(now.settings.lock().unwrap().as_deref().unwrap_or("{}")).unwrap();
            let change: serde_json::Value = serde_json::from_str(change).unwrap();
            for (k, v) in change.as_object().unwrap() { all[k] = v.clone() }
            *now.settings.lock().unwrap() = Some(all.to_string());
            let mut theirs = now.theirs.lock().unwrap();
            for x in &*now.tabs.lock().unwrap() { if let Some(t) = theirs.news(x.0, &all) { println!("told {}", x.0); x.1(woke_pages::tell::changed(&t)) } }
            continue
        }
        let item = serde_json::json!({ "target": "price-check", "clipboard": line.replace("\\n", "\n"), "position": { "x": 900, "y": 400 }, "focusOverlay": true, "pressedMs": 1 });
        if let Some(t) = now.tabs.lock().unwrap().last() { t.1(woke_pages::event("MAIN->CLIENT::item-text", item)) }
    }
    let _ = std::fs::remove_dir_all(kept);
}
