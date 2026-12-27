//! "Restart as admin", for a game that runs as administrator: the rules and
//! the calls to Windows are crates/desktop, today's run-as-admin.ts.
use crate::host::Word;
use crate::paths;
use futures::channel::mpsc::UnboundedSender;
use serde_json::json;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, OnceLock};
use woke_desktop::admin::{self, Admin, Answer, Desk, Rights, Started};
use woke_install::guard;
use woke_install::identity::Identity;
use woke_install::win::watch::AFTER;
use woke_setup::Setup;
use woke_setup::prefs::Prefs;

/// `running`: none before the app itself is up.
struct Player { args: Vec<String>, running: Option<(Arc<Setup>, UnboundedSender<Word>)> }
impl Desk for Player {
    fn rights(&self) -> Rights { admin::rights() }
    fn can_restart(&self) -> bool { true }
    fn always(&self) -> bool { match &self.running { Some((s, _)) => s.prefs(), None => Prefs::new(&paths::kept()).get() }.always_admin }
    fn set_always(&self, on: bool) { if let Some((s, _)) = &self.running { let _ = s.change_prefs(&json!({ "alwaysAdmin": on })); } }
    fn ask(&self, always: bool) -> Answer { admin::ask(always) }
    fn tell(&self, words: &str) { admin::tell(words) }
    fn start(&self) -> Started {
        // Windows gives the copy none of this one's variables: it would start as a player's.
        if woke_home::is_test() { return Started::Failed }
        // A copy setup put here goes through its starter, for updates and crash
        // reports: that waits for this one and its own starter to go.
        if let Some(h) = guard::join() {
            let Ok(who) = Identity::at(&h.root.0) else { return Started::Failed };
            return admin::start(&h.root.0.join(who.starter()), &[&[AFTER.to_string()], &self.args[..]].concat());
        }
        let Ok(exe) = std::env::current_exe() else { return Started::Failed };
        let after = ["--after".into(), std::process::id().to_string()];
        admin::start(&exe, &[&self.args[..], &after[..]].concat())
    }
    fn quit(&self) { if let Some((_, tell)) = &self.running { let _ = tell.unbounded_send(Word::Quit); } }
}

static ADMIN: OnceLock<Admin<Player>> = OnceLock::new();
/// The game that runs keeps this app out.
static OUT: AtomicBool = AtomicBool::new(false);

/// Before anything else of the app. True: an elevated copy starts instead of
/// this one. Only for a start by the player: not a copy started by this app, a
/// test, or a second start, which only says that the app runs.
pub fn at_start(args: &[String]) -> bool {
    let own = |a: &String| matches!(a.as_str(), "--after" | "--log" | "--quits" | "--watched") || a.starts_with("--listen");
    !crate::faults::is_try(args) && !args.iter().any(own) && !crate::tray::is_there() && Admin::new(Player { args: args.to_vec(), running: None }).at_start(false)
}
pub fn start(setup: Arc<Setup>, tell: UnboundedSender<Word>) {
    let args = crate::faults::plain(std::env::args().skip(1));
    let _ = ADMIN.set(Admin::new(Player { args, running: Some((setup, tell)) }));
}
/// A game's window was found, or it's gone (0).
pub fn game(window: isize) {
    if ADMIN.get().is_none() { return }
    let out = window != 0 && !admin::can_reach(window);
    if OUT.swap(out, Relaxed) != out { crate::tray::again() }
    if out {
        crate::faults::note("the game runs as admin: Windows keeps this app out");
        aside(|a| a.no_access());
    }
}
pub fn is_out() -> bool { OUT.load(Relaxed) }
/// It waits for the player, or writes a file.
fn aside(f: impl FnOnce(&Admin<Player>) + Send + 'static) { woke_base::spawn("administrator", move || if let Some(a) = ADMIN.get() { f(a) }); }

fn always() -> bool { ADMIN.get().is_some_and(|a| a.desk().always()) }
/// The lines in the menu by the clock: whether it offers a restart, and the
/// switch as it is. None for a player whose game doesn't run as admin.
pub fn menu() -> Option<(bool, bool)> {
    let a = ADMIN.get()?;
    let (out, always) = (is_out(), always());
    let offered = out && a.offered();
    (offered || always).then_some((offered, always))
}
pub fn restart() { aside(|a| a.picked()) }
pub fn turn_always() { aside(|a| a.desk().set_always(!a.desk().always())) }
