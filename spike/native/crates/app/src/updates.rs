//! Updates, going back a version and starting with Windows, for a copy that
//! setup put on the PC (crates/install). A checkout has none of it, and its
//! pages keep the stand-in of crates/pages.
use crate::host::Word;
use futures::channel::mpsc::UnboundedSender;
use serde_json::{Value, json};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, OnceLock};
use std::time::Duration;
use woke_install::guard::{self, Asked, Here};
use woke_install::identity::Identity;
use woke_install::update::{App, Updater};
use woke_install::{fetch, now_ms, runtime, win};

struct Running { updater: Arc<Updater>, who: Identity, here: &'static Here }
static RUNNING: OnceLock<Running> = OnceLock::new();
/// When the player last used it; 0: not in this run.
static USED: AtomicU64 = AtomicU64::new(0);

pub fn version() -> String { guard::join().map_or(env!("CARGO_PKG_VERSION").into(), |h| h.version.to_string()) }
pub fn used() { USED.store(now_ms(), Relaxed) }
/// For a crash report. The game is there: nothing restarts over it.
pub fn playing(poe2: bool) {
    guard::game(poe2);
    if let Some(r) = RUNNING.get() { r.updater.game_seen() }
}

struct Ours { say: Box<dyn Fn(&str, Value) + Send + Sync>, tell: UnboundedSender<Word> }
impl App for Ours {
    fn tell(&self, what: &'static str, state: Value) {
        if what == "updater-state" { let _ = self.tell.unbounded_send(Word::Update(state.clone())); }
        if what == "updater-state" { (self.say)("MAIN->CLIENT::updater-state", state) } else { (self.say)("MAIN->CLIENT::woke-event", json!({ "topic": what, "data": state })) }
    }
    fn notify(&self, title: &str, words: &str) { crate::tray::say(title, words) }
    fn log(&self, line: &str) { crate::faults::log().write(line) }
    fn app_data(&self) -> Option<std::path::PathBuf> { win::before::app_data() }
    fn game_runs(&self) -> Option<bool> { win::game_runs() }
    fn in_use(&self) -> bool {
        use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
        let mut id = 0;
        // SAFETY: only looks.
        unsafe { GetWindowThreadProcessId(GetForegroundWindow(), Some(&mut id)) };
        id == std::process::id()
    }
    fn unused_for(&self) -> Option<Duration> { match USED.load(Relaxed) { 0 => None, at => Some(Duration::from_millis(now_ms().saturating_sub(at))) } }
    fn restart(&self) { let _ = self.tell.unbounded_send(Word::Restart); }
}

/// `auto`, `while_playing`: the player's two switches, as far as they are read. `switches`
/// has them for certain, and may take seconds: nothing is fetched before.
pub fn start((auto, while_playing): (bool, bool), switches: impl FnOnce() -> (bool, bool) + Send + 'static, say: impl Fn(&str, Value) + Send + Sync + 'static, tell: UnboundedSender<Word>) {
    let Some(here) = guard::join().filter(|h| h.main) else { return };
    let to = tell.clone();
    guard::on_ask(move |asked| match asked {
        Asked::Show => crate::tray::first_again(),
        Asked::Quit => { let _ = to.unbounded_send(Word::Quit); }
    });
    // A start on saved answers asks nobody, for a new version neither.
    if woke_base::links::is_saved_start() { return }
    let (who, web) = match (Identity::at(&here.root.0), fetch::web()) {
        (Ok(who), Ok(web)) => (who, web),
        (Err(e), _) | (_, Err(e)) => return crate::faults::log().write(&format!("error [Updater] {e}")),
    };
    let updater = Updater::new(here.root.clone(), who.clone(), here.version, web.clone(), Arc::new(Ours { say: Box::new(say), tell }), auto, while_playing);
    if RUNNING.set(Running { updater: updater.clone(), who, here }).is_err() { return }
    let begin = move || {
        let (auto, while_playing) = switches();
        updater.set_auto(auto);
        updater.set_while_playing(while_playing);
        updater.begin();
    };
    if let Err(e) = std::thread::Builder::new().name("updates begin".into()).spawn(begin) { crate::faults::log().write(&format!("error [Updater] {e}")) }
    // Setup sees to it too: this waits for that, and only a PC where it didn't work hears of it.
    let _ = std::thread::Builder::new().name("web view".into()).spawn(move || if runtime::installed().is_none() {
        match runtime::ensure(&*web) {
            Ok(v) => crate::faults::log().write(&format!("info [app] Microsoft's web view {v} was missing and is there now")),
            Err(e) => {
                crate::faults::log().write(&format!("error [app] Microsoft's web view is missing: {e}"));
                crate::tray::say("Some windows can't open", "Microsoft's web view (WebView2) is missing and couldn't be added. The price check and the loot filter work without it.");
            }
        }
    });
}
/// "Restart now". The app closes as it always does, everything saved first, and
/// the starter opens it on the new version. False: nothing waits.
pub fn install_now() -> bool { RUNNING.get().is_some_and(|r| waits(&r.updater.state()) && r.updater.action("update-and-restart")) }
fn waits(state: &Value) -> bool { woke_install::update::waiting(state).is_some() }
/// The app is closing.
pub fn end() {
    guard::quitting();
    if let Some(r) = RUNNING.get() { r.updater.end() }
}

/// The pages' calls. In a checkout nothing here answers, and their stand-in does.
pub struct Updates;
impl woke_pages::Part for Updates {
    fn answer(&self, op: &str, args: &Value) -> Option<Result<Value, String>> { RUNNING.get()?.updater.answer(op, args) }
    fn event(&self, name: &str, p: &Value) -> bool {
        if name != "CLIENT->MAIN::user-action" { return false }
        used();
        RUNNING.get().is_some_and(|r| r.updater.action(p["action"].as_str().unwrap_or("")))
    }
}
/// The updater's part of `/config`.
pub fn state() -> Value { RUNNING.get().map_or_else(woke_pages::updater, |r| r.updater.state()) }

pub fn can() -> bool { RUNNING.get().is_some() }
pub fn set_auto(on: bool) { if let Some(r) = RUNNING.get() { r.updater.set_auto(on) } }
pub fn set_while_playing(on: bool) { if let Some(r) = RUNNING.get() { r.updater.set_while_playing(on) } }
pub fn opens_at_login() -> Option<bool> { RUNNING.get().map(|r| win::place::starts_with_windows(&r.who, &r.here.root.0)) }
pub fn set_opens_at_login(on: bool) {
    let Some(r) = RUNNING.get() else { return };
    if let Err(e) = win::place::start_with_windows(&r.who, &r.here.root.0, on) { crate::faults::log().write(&format!("error [app] Start with Windows: {e}")) }
}

/// The lines in the menu by the clock, and the call each makes.
pub fn menu() -> Vec<(String, &'static str)> { RUNNING.get().map_or(vec![], |r| r.updater.tray()) }
pub fn picked(op: &'static str) { woke_base::spawn("updates menu", move || if let Some(r) = RUNNING.get() { let _ = r.updater.answer(op, &Value::Null); }); }
