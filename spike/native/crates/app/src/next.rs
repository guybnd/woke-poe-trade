//! The dev copy: the whole app from unreleased code, for Guy to play with while it's made
//! (tools/dev.mjs). Each version is a folder of its own, so a new one arrives while this one
//! runs. The dock shows it as an update, and the restart opens it. Never in an installed copy.
use crate::host::Word;
use futures::channel::mpsc::UnboundedSender;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::Duration;

/// The folder of all its versions, and which one this is.
const FOLDER: &str = "WOKE_DEV";
const OWN: &str = "WOKE_DEV_ID";
static BACK: AtomicBool = AtomicBool::new(false);

fn folder() -> Option<PathBuf> {
    if woke_install::guard::join().is_some() { return None }
    std::env::var_os(FOLDER).map(PathBuf::from).filter(|d| d.is_absolute())
}
fn own() -> String { std::env::var(OWN).unwrap_or_default() }

/// One of `queued`, `current` and `before`, when it's another than this one and all there.
fn other(folder: &Path, which: &str, own: &str) -> Option<Value> {
    let v: Value = serde_json::from_slice(&std::fs::read(folder.join(which).with_extension("json")).ok()?).ok()?;
    let id = v["id"].as_str().filter(|id| *id != own)?;
    folder.join(id).join("woke-app.exe").is_file().then_some(v)
}
fn title(v: &Value) -> String { v["title"].as_str().unwrap_or("The new version").into() }
/// The name of the version before, while there is one: for the icon's menu.
pub fn before() -> Option<String> { other(&folder()?, "before", &own()).map(|v| title(&v)) }
/// The restart that comes goes to the version before, not to the newest.
pub fn go_back() { BACK.store(true, Relaxed) }
pub fn waits() -> bool { folder().is_some_and(|f| other(&f, "queued", &own()).is_some()) }

/// Tells the overlay as an update that was downloaded, each time another one waits.
pub fn watch(tell: UnboundedSender<Word>) {
    let Some(folder) = folder() else { return };
    let own = own();
    crate::faults::note(&format!("dev copy {own}"));
    woke_base::spawn("dev copy", move || {
        let mut told = None;
        while !tell.is_closed() {
            let now = other(&folder, "queued", &own);
            if now != told {
                if let Some(v) = &now { crate::faults::note(&format!("dev copy {} waits: {}", v["id"], title(v))) }
                let _ = tell.unbounded_send(Word::Update(now.as_ref().map_or(Value::Null, |v| json!({ "state": "update-downloaded", "version": title(v) }))));
                told = now;
            }
            std::thread::sleep(Duration::from_secs(2));
        }
    });
}

/// Which version comes now, written down so that the next start by hand opens it too.
fn turn(folder: &Path, own: &str, back: bool) -> Option<Value> {
    let next = other(folder, if back { "before" } else { "queued" }, own)?;
    let at = |which: &str| folder.join(which).with_extension("json");
    let _ = std::fs::copy(at("current"), at("before"));
    std::fs::write(at("current"), next.to_string()).ok()?;
    Some(next)
}
/// In place of the plain start after the app's end. False: no other version waits.
pub fn start() -> bool {
    let Some(folder) = folder() else { return false };
    let Some(v) = turn(&folder, &own(), BACK.load(Relaxed)) else { return false };
    let (id, files) = (v["id"].as_str().unwrap_or_default(), folder.join(v["files"].as_str().unwrap_or_default()));
    let mut c = Command::new(folder.join(id).join("woke-app.exe"));
    c.args(crate::faults::plain(std::env::args().skip(1))).args(["--after".into(), std::process::id().to_string()]);
    c.env(OWN, id).env("WOKE_NATIVE_DATA", files.join("public")).env("WOKE_NATIVE_PAGE", files.join("page")).env("WOKE_NATIVE_ASSETS", files.join("assets"));
    // Not a version's own folder: one that is somebody's current folder can't be removed.
    c.current_dir(&folder).spawn().is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_queued_version_comes_next_and_the_one_before_is_a_step_back() {
        let f = std::env::temp_dir().join(format!("woke-dev-{}", std::process::id()));
        let put = |which: &str, id: &str| std::fs::write(f.join(which).with_extension("json"), json!({ "id": id, "title": id }).to_string()).unwrap();
        for id in ["one", "two"] { std::fs::create_dir_all(f.join(id)).unwrap() }
        std::fs::write(f.join("one/woke-app.exe"), "").unwrap();
        put("current", "one");
        assert!(turn(&f, "one", false).is_none(), "nothing is queued");
        put("queued", "two");
        assert!(turn(&f, "one", false).is_none(), "its program isn't there");
        std::fs::write(f.join("two/woke-app.exe"), "").unwrap();
        assert_eq!(turn(&f, "one", false).unwrap()["id"], "two");
        assert!(other(&f, "queued", "two").is_none(), "the one that runs doesn't wait");
        assert_eq!(turn(&f, "two", true).unwrap()["id"], "one");
        assert_eq!(other(&f, "queued", "one").unwrap()["id"], "two", "gone back, the newer one is offered again");
        std::fs::remove_dir_all(&f).unwrap();
    }
}
