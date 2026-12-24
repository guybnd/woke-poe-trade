//! Crash reports kept in <data>/crash-reports and offered at the next start,
//! and "Report an issue". Nothing leaves the PC by itself. Ported from
//! main/src/woke/crash-reports.ts.
use crate::desk::Desk;
use crate::issue::{Draft, Issue, LIMIT, Names, build};
use crate::log::Log;
use crate::time::{iso, now_ms};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

const KEEP: usize = 20;
const KEEP_FIRST: usize = 5;
const TEN_MINUTES: i64 = 600_000;

#[derive(Default)]
struct Noted { errors: Vec<(i64, String)>, logged: usize, traced: Vec<i64> }

pub struct Reports {
    folder: PathBuf,
    poe2: Box<dyn Fn() -> bool + Send + Sync>,
    version: String,
    session: i64,
    desk: Arc<dyn Desk>,
    log: Arc<Log>,
    /// The player wants to be asked about crashes.
    prompt: Box<dyn Fn() -> bool + Send + Sync>,
    noted: Mutex<Noted>,
}

fn cut(s: &str, n: usize) -> &str { s.char_indices().nth(n).map_or(s, |(i, _)| &s[..i]) }
fn words(v: &Value) -> Vec<String> { v.as_array().into_iter().flatten().filter_map(|l| l.as_str().map(Into::into)).collect() }

impl Reports {
    /// The game of each report, asked when it is written: for one that starts before any game does.
    pub fn with_game(mut self, poe2: impl Fn() -> bool + Send + Sync + 'static) -> Reports { self.poe2 = Box::new(poe2); self }
    pub fn new(kept: &std::path::Path, poe2: bool, version: String, desk: Arc<dyn Desk>, log: Arc<Log>, prompt: Box<dyn Fn() -> bool + Send + Sync>) -> Reports {
        Reports { folder: kept.join("crash-reports"), poe2: Box::new(move || poe2), version, session: now_ms(), desk, log, prompt, noted: Mutex::default() }
    }

    fn app(&self) -> String { format!("Version: {} (native, {})", self.version, self.desk.system()) }
    /// Newest first.
    fn files(&self) -> Vec<String> {
        let mut all: Vec<String> = std::fs::read_dir(&self.folder).into_iter().flatten().flatten()
            .filter_map(|e| e.file_name().into_string().ok()).filter(|f| f.ends_with(".json") && f != "session.json").collect();
        all.sort_by(|a, b| b.cmp(a));
        all
    }
    fn read(&self, id: &str) -> Option<Value> {
        if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') { return None }
        serde_json::from_slice::<Value>(&std::fs::read(self.folder.join(format!("{id}.json"))).ok()?).ok().filter(Value::is_object)
    }
    fn write(&self, report: &Value) {
        let Some(id) = report["id"].as_str() else { return };
        let _ = std::fs::create_dir_all(&self.folder);
        let _ = std::fs::write(self.folder.join(format!("{id}.json")), serde_json::to_vec_pretty(report).unwrap_or_default());
        for old in self.files().into_iter().skip(KEEP) { let _ = std::fs::remove_file(self.folder.join(old)); }
    }

    /// Something broke. `kind`: "main-error" (this app), "overlay-gone" (a page
    /// stopped), "process-gone" (another part of the browser).
    pub fn broke(&self, kind: &str, title: &str, detail: &str) {
        self.write(&self.report(kind, title, detail));
        self.log.write(&format!("error [crash] {title}"));
    }
    fn report(&self, kind: &str, title: &str, detail: &str) -> Value {
        let at = now_ms();
        let errors: Vec<String> = self.noted.lock().unwrap_or_else(|e| e.into_inner()).errors.iter().filter(|e| at - e.0 < TEN_MINUTES).map(|e| e.1.clone()).collect();
        json!({
            "id": format!("{}-{kind}", iso(at).replace([':', '.'], "-")), "at": at, "kind": kind, "title": title, "detail": detail, "version": self.version,
            "electron": "native", "os": self.desk.system(), "log": self.log.to_send(60), "rendererErrors": errors, "session": self.session, "seen": kind == "manual",
            "game": if (self.poe2)() { "poe2" } else { "poe1" }
        })
    }
    /// From here on a panic anywhere in the app leaves a report.
    pub fn catch_panics(self: &Arc<Self>) {
        let (this, usual) = (Arc::downgrade(self), std::panic::take_hook());
        std::panic::set_hook(Box::new(move |info| {
            if let Some(this) = this.upgrade() {
                let said = info.payload().downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| info.payload().downcast_ref::<String>().cloned()).unwrap_or_default();
                this.broke("main-error", &format!("Error in the app: {said}"), &format!("{info}\n{}", std::backtrace::Backtrace::force_capture()));
            }
            usual(info);
        }));
    }

    fn unseen(&self) -> Vec<Value> {
        self.files().iter().filter_map(|f| self.read(f.strip_suffix(".json")?)).filter(|r| r["seen"] != true && r["session"] != json!(self.session)).collect()
    }
    fn hide(&self, names: Vec<String>) -> Names {
        let (home, user) = self.desk.player();
        Names { home, user, names }
    }
    fn show(&self, issue: &Issue) -> Result<(), String> {
        if let Some(log) = &issue.clipboard { self.desk.copy(log)? }
        self.desk.open_link(&issue.url)
    }
    fn crash_issue(&self, r: &Value, context: Option<&str>, names: &Names) -> Issue {
        let text = |k: &str| r[k].as_str().unwrap_or("").to_string();
        let manual = r["kind"] == "manual";
        let when = iso(r["at"].as_i64().unwrap_or(0)).replace('T', " ")[..16].to_string() + " UTC";
        // One of today's app, in a folder both share, names its Electron.
        let mut info = vec![if text("electron") == "native" { format!("Version: {} (native, {})", text("version"), text("os")) } else { format!("Version: {} (Electron {}, {})", text("version"), text("electron"), text("os")) }];
        if r["game"] == "poe2" { info.push("Game: Path of Exile 2".into()) }
        info.push(format!("When: {when}"));
        if !manual { info.push(format!("What happened: {}", text("title"))) }
        info.extend(context.map(Into::into));
        build(&Draft {
            kind: if manual { "bug" } else { "crash" },
            title: if manual { "Problem report".into() } else { format!("Crash: {}", text("title")) },
            prompt: Some(if manual { "What went wrong?" } else { "What were you doing when it happened?" }),
            hint: Some("e.g. price checking a map, alt-tabbing, starting a map"),
            info, error: if manual { String::new() } else { text("detail") }, overlay_errors: words(&r["rendererErrors"]).join("\n\n"), log: text("log"), ..Default::default()
        }, names, LIMIT)
    }

    fn page_error(&self, text: &str) {
        let (now, text) = (now_ms(), cut(text, 2000));
        let mut n = self.noted.lock().unwrap_or_else(|e| e.into_inner());
        if n.errors.last().is_some_and(|e| now - e.0 > TEN_MINUTES) { n.errors.clear(); n.logged = 0 }
        n.errors.push((now, text.into()));
        // The first one is usually the cause: the first few stay, later ones roll.
        if n.errors.len() > 15 { n.errors.remove(KEEP_FIRST); }
        n.logged += 1;
        let log = n.logged <= KEEP_FIRST;
        drop(n);
        if log { self.log.write(&format!("error [overlay] {text}")) }
    }
    fn step(&self, text: &str) {
        let now = now_ms();
        let mut n = self.noted.lock().unwrap_or_else(|e| e.into_inner());
        n.traced.retain(|t| now - t < 60_000);
        if n.traced.len() >= 30 { return }
        n.traced.push(now);
        drop(n);
        self.log.write(&format!("[ui] {}", cut(text, 300)));
    }

    pub fn answer(&self, op: &str, args: &Value) -> Option<Result<Value, String>> {
        let ok = json!(true);
        Some(match op {
            "crash-pending" => Ok(if (self.prompt)() { self.unseen() } else { vec![] }.split_first().map_or(Value::Null, |(r, rest)| json!({ "id": r["id"], "at": r["at"], "title": r["title"], "count": rest.len() + 1 }))),
            "crash-dismiss" => {
                for mut r in self.unseen() { r["seen"] = json!(true); self.write(&r) }
                Ok(ok)
            }
            "crash-report" => (|| {
                let report = match args["id"].as_str().filter(|i| !i.is_empty()) {
                    Some(id) => {
                        let mut r = self.read(id).ok_or("That report is gone")?;
                        r["seen"] = json!(true);
                        self.write(&r);
                        r
                    }
                    None => self.report("manual", "Problem report", ""),
                };
                self.show(&self.crash_issue(&report, args["context"].as_str(), &self.hide(words(&args["names"]))))?;
                Ok(ok)
            })(),
            "crash-folder" => std::fs::create_dir_all(&self.folder).map_err(|e| e.to_string()).and_then(|_| self.desk.open_folder(&self.folder)).map(|_| ok),
            "issue-report" => {
                let mut info = vec![];
                if args["includeInfo"] == true { info.push(self.app()); info.extend(words(&args["info"])) }
                let text = |k: &str| args[k].as_str().unwrap_or("").to_string();
                let issue = build(&Draft {
                    kind: if args["kind"] == "idea" { "idea" } else { "bug" }, title: text("title"), text: text("text"), info,
                    log: if args["includeLog"] == true { self.log.to_send(200) } else { String::new() }, ..Default::default()
                }, &self.hide(words(&args["names"])), LIMIT);
                if args["open"] == true { self.show(&issue).map(|_| issue.json()) } else { Ok(issue.json()) }
            }
            "renderer-error" => { self.page_error(args["text"].as_str().unwrap_or("")); Ok(ok) }
            "ui-trace" => { self.step(args["text"].as_str().unwrap_or("")); Ok(ok) }
            _ => return None,
        })
    }
}
