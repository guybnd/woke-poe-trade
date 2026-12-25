//! First setup off screen with a made-up PC, in both games: `setup_window <out folder> [poe1|poe2]`.
//! On Linux. Every step is worked as a player does, and one that does nothing fails it.
#[cfg(not(target_os = "linux"))]
fn main() {}
#[cfg(target_os = "linux")]
#[path = "../../window/examples/stage/mod.rs"]
mod stage;
#[cfg(target_os = "linux")]
mod fake;
#[cfg(target_os = "linux")]
fn main() { linux::main() }
#[cfg(target_os = "linux")]
mod linux {
use super::fake::Fake;
use super::stage::Run;
use gpui::AppContext as _;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};
use woke_feature::{App as _, Features, Played};
use woke_settings::Game;
use woke_settings_window::feature::Options;
use woke_settings_window::ui::setup::{SIZE, SetupWindow};

struct Play { r: Run, app: Arc<Fake>, _all: Features }
impl Play {
    /// `logs`: how many of each game are on this PC. The app runs for `poe2`.
    fn new(out: &Path, tag: &str, poe2: bool, logs: [usize; 2], prefs: Value, settings: Option<Value>) -> Play {
        let app = Fake::new(poe2);
        if let Some(s) = settings { *app.settings.lock().unwrap() = Arc::new(s) }
        let mut has = json!({ "game": "auto", "stashReader": false, "canAutoUpdate": true, "canOpenAtLogin": true, "canRestart": true, "autoUpdate": true, "crashPrompt": true, "openAtLogin": false, "version": "1.331.0", "migration": "none" });
        for (k, v) in prefs.as_object().unwrap() { has[k] = v.clone() }
        *app.app.lock().unwrap() = has;
        for (i, game) in ["poe1", "poe2"].into_iter().enumerate() {
            let found: Vec<Value> = (0..logs[i]).map(|n| json!({ "path": format!("C:\\{game}\\{n}\\logs\\Client.txt"), "source": if n == 0 { "standalone" } else { "steam" }, "modified": woke_base::time::now_ms() - 3_600_000 * (n as i64 + 1), "size": 1 })).collect();
            let mut answers = app.answers.lock().unwrap();
            answers.insert(format!("setup-game-logs {game}"), found.into());
            let ids: &[&str] = if i == 0 { &["Standard", "Mirage", "Hardcore Mirage", "SSF Mirage"] } else { &["Standard", "Conquerors", "HC Conquerors"] };
            answers.insert(format!("leagues-of {game}"), ids.iter().map(|id| json!({ "id": id })).collect::<Vec<_>>().into());
            answers.insert(format!("setup-finish {game}"), true.into());
        }
        let all = Features::new(app.clone(), Played::new(if poe2 { Game::Poe2 } else { Game::Poe1 }, ""));
        let h = all.add(Options::new);
        all.settings(&|_| true);
        let mut r = Run::new(out.into(), tag, poe2, SIZE, vec![], |_| {});
        r.with(|s, w, cx| s.over = Some(cx.new(|cx| SetupWindow::new(h, w, cx)).into()));
        r.settle();
        Play { r, app, _all: all }
    }
    fn until(&mut self, what: &str, f: impl Fn(&Fake, &Value) -> bool) {
        let end = Instant::now() + Duration::from_secs(5);
        loop { self.r.settle(); if f(&self.app, &self.app.settings()) { return } assert!(Instant::now() < end, "{}: {what} never came", self.r.tag) }
    }
    fn finished(&self) -> Option<Value> { self.app.asked.lock().unwrap().iter().find(|a| a.0 == "setup-finish").map(|a| a.1.clone()) }
}
fn league(v: &Value, poe2: bool) -> Value { if poe2 { &v["woke"]["poe2"]["leagueId"] } else { &v["leagueId"] }.clone() }
fn log(v: &Value, poe2: bool) -> Value { if poe2 { &v["woke"]["poe2"]["clientLog"] } else { &v["clientLog"] }.clone() }

pub fn main() {
    let out = PathBuf::from(std::env::args().nth(1).expect("setup_window <out folder>"));
    let only = std::env::args().nth(2).unwrap_or_default();
    for poe2 in [false, true] {
        let tag = if poe2 { "poe2" } else { "poe1" };
        if !only.is_empty() && only != tag { continue }
        let name = if poe2 { "Path of Exile 2" } else { "Path of Exile" };
        let start = if poe2 { "Conquerors" } else { "Mirage" };
        // Only this game on the PC, a first run: every step.
        let mut p = Play::new(&out, tag, poe2, if poe2 { [0, 2] } else { [2, 0] }, json!({}), None);
        p.until("the league to start in", |_, v| league(v, poe2) == start);
        p.r.wait(&format!("Where is {name}?"));
        p.r.wait("log-2");
        p.r.shot("setup-game");
        p.r.click("log-1");
        p.until("the log picked", |_, v| log(v, poe2).as_str().is_some_and(|l| l.ends_with("0\\logs\\Client.txt")));
        p.r.click("log-0");
        p.until("automatic again", |_, v| log(v, poe2).as_str().unwrap_or("").is_empty());
        p.r.click("browse");
        p.until("one of their own", |_, v| log(v, poe2) == "C:\\Games\\Client.txt");
        p.r.wait("log-3");
        p.r.click("next");
        p.r.wait("Which league do you play?");
        p.r.shot("setup-league");
        p.r.click("Standard");
        p.until("another league", |_, v| league(v, poe2) == "Standard");
        p.r.click("next");
        p.r.wait("Which tools do you want?");
        p.r.shot("setup-tools");
        p.r.click("Trader");
        p.until("a set of tools", |_, v| !v["woke"]["off"].as_array().unwrap().is_empty());
        p.r.click("Everything");
        p.until("all of them", |_, v| v["woke"]["off"].as_array().unwrap().is_empty());
        p.r.click("tools.on-market");
        p.until("one off", |_, v| v["woke"]["off"].as_array().unwrap().len() == 1);
        p.r.click("next");
        p.r.wait("Updates and problems");
        p.r.shot("setup-updates");
        p.r.click("updates.login");
        p.until("with Windows", |a, _| a.app.lock().unwrap()["openAtLogin"] == true);
        p.r.click("next");
        p.r.wait("You're set");
        p.r.shot("setup-ready");
        assert!(p.r.find(&format!("The app restarts for {name} when you press Finish.")).is_none(), "it runs for that game already");
        p.r.click("back");
        p.r.wait("Updates and problems");
        p.r.click("step-4");
        p.r.wait("You're set");
        assert!(p.finished().is_none());
        p.r.click("next");
        p.until("finished", |a, _| a.asked.lock().unwrap().iter().any(|x| x.0 == "setup-finish"));
        assert_eq!(p.finished().unwrap()["game"], tag);
        let v = p.app.settings();
        assert!(v["woke"]["setupDone"] == true, "{}", v["woke"]);

        // The app runs for the other game, and only this one is here: setup goes over to it.
        let mut fresh = (*Fake::new(!poe2).settings()).clone();
        fresh["woke"]["setupDone"] = false.into();
        let mut p = Play::new(&out, &format!("{tag}-other"), !poe2, if poe2 { [0, 1] } else { [1, 0] }, json!({}), Some(fresh));
        p.r.wait(&format!("Where is {name}?"));
        p.r.click("step-4");
        p.r.wait(&format!("The app restarts for {name} when you press Finish."));
        p.r.shot("setup-ready");
        p.r.click("next");
        p.until("finished", |a, _| a.asked.lock().unwrap().iter().any(|x| x.0 == "setup-finish"));
        assert_eq!(p.finished().unwrap()["game"], tag);

        // Both are here: the league of each. Then the other game picked.
        let mut p = Play::new(&out, &format!("{tag}-both"), poe2, [1, 1], json!({}), None);
        p.r.wait("game-poe1");
        p.until("both leagues", |_, v| league(v, false) == "Mirage" && league(v, true) == "Conquerors");
        p.r.click("step-1");
        p.r.settle();
        p.r.shot("setup-league");
        p.r.click("step-0");
        p.r.click(if poe2 { "game-poe1" } else { "game-poe2" });
        p.r.wait(&format!("Where is {}?", if poe2 { "Path of Exile" } else { "Path of Exile 2" }));
        p.until("the game picked", |a, _| a.app.lock().unwrap()["game"] == if poe2 { "poe1" } else { "poe2" });
        p.r.shot("setup-game");

        // Nothing here, and no answer for the leagues.
        let mut p = Play::new(&out, &format!("{tag}-none"), poe2, [0, 0], json!({ "canAutoUpdate": false, "canOpenAtLogin": false }), None);
        p.r.shot("setup-game");
        p.app.answers.lock().unwrap().insert(format!("leagues-of {tag}"), "fails".into());
        p.r.click("step-1");
        p.r.settle();
        p.r.click("step-3");
        p.r.shot("setup-updates");
        println!("{tag}: setup done");
    }
}
}
