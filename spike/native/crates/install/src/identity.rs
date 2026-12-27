//! Which app this is. A test build has a name, id and folders of its own, so
//! it never meets the real one.
use crate::before::Over;
use serde::{Deserialize, Serialize};
use std::path::{Component, Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Identity {
    /// Windows' app id: taskbar pins, the uninstall entry and the start-with-Windows entry go by it.
    pub id: String,
    /// On the shortcuts and in Windows' list of apps; the starter is `<name>.exe`.
    pub name: String,
    pub publisher: String,
    /// The program's folder, below `%LOCALAPPDATA%\Programs`.
    pub folder: String,
    /// The player's own files, below `%LOCALAPPDATA%`. Never below the program's.
    pub data: String,
    /// Where they were under earlier names, newest first. They move as one folder.
    #[serde(default)]
    pub was: Vec<String>,
    /// The address of the newest release's `native.json`.
    pub latest: String,
    /// The folder of one release, with `{version}` in it.
    pub releases: String,
    /// The app it takes the place of, by that app's own updater (before.rs).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub over: Option<Over>,
}

/// One plain folder or file name.
fn plain(s: &str) -> bool {
    !s.is_empty() && s.len() < 80 && s.trim() == s && !s.ends_with('.') && !s.contains(['\\', '/', ':', '*', '?', '"', '<', '>', '|', '%']) && !s.chars().any(char::is_control)
        && matches!(Path::new(s).components().collect::<Vec<_>>()[..], [Component::Normal(_)])
}

impl Identity {
    pub fn read(text: &[u8]) -> Result<Identity, String> {
        let i: Identity = serde_json::from_slice(text).map_err(|e| format!("The app's description can't be read: {e}"))?;
        for (what, v) in [("id", &i.id), ("name", &i.name), ("folder", &i.folder), ("data", &i.data)].into_iter().chain(i.was.iter().map(|w| ("was", w))) {
            if !plain(v) { return Err(format!("The app's description has a bad {what}: {v}")) }
        }
        // `%LOCALAPPDATA%\Programs` holds every per-user program.
        if i.data.eq_ignore_ascii_case("Programs") || i.was.iter().any(|w| w.eq_ignore_ascii_case("Programs")) { return Err("The app's description has a bad data folder".into()) }
        if !i.releases.contains("{version}") { return Err("The app's description has no place for a release".into()) }
        if let Some(o) = &i.over {
            for (what, v) in [("entry", &o.entry), ("data folder", &o.data), ("updater's folder", &o.cache), ("setup", &o.setup.replace("{version}", "1"))] {
                if !plain(v) { return Err(format!("The description of the app before has a bad {what}: {v}")) }
            }
            if !o.all_there() { return Err("The description of the app before isn't whole".into()) }
        }
        // A test build takes the test app only: never the folders, updates or shortcuts of another.
        let here = |u: &str| u.starts_with("http://127.0.0.1:");
        // The app before it is a made-up one too: its data is on the made-up PC (win/before.rs, `app_data`).
        let made_up = |o: &Over| o.entry == woke_made_up::TODAY && o.cache == woke_made_up::UPDATER && o.data == "woke-poe-trade" && o.setup.starts_with("Woke-Native-Test-") && here(&o.feed) && here(&o.releases);
        if woke_made_up::TEST && !(i.id == woke_made_up::ID && i.folder == woke_made_up::NAME && i.data == woke_made_up::NAME && i.was.is_empty() && i.over.as_ref().is_none_or(made_up) && here(&i.latest) && here(&i.releases)) {
            return Err(format!("{}: it doesn't take another app", woke_made_up::MARK));
        }
        // One for Wine has the real names, and nothing of the internet's.
        if woke_made_up::WINE && ![Some(&i.latest), Some(&i.releases), i.over.as_ref().map(|o| &o.feed), i.over.as_ref().map(|o| &o.releases)].into_iter().flatten().all(|u| here(u)) {
            return Err(format!("{}: only a server on this PC", woke_made_up::WINE_MARK));
        }
        Ok(i)
    }
    /// Its key in Windows' list of apps.
    pub fn entry(&self) -> &str { self.over.as_ref().map_or(&self.id, |o| &o.entry) }
    pub fn at(root: &Path) -> Result<Identity, String> {
        let file = root.join("install.json");
        Identity::read(&std::fs::read(&file).map_err(|e| crate::said("Couldn't read", &file, e))?)
    }
    pub fn starter(&self) -> String { format!("{}.exe", self.name) }
    pub fn root(&self, local: &Path) -> PathBuf { local.join("Programs").join(&self.folder) }

    /// The player's folder for this run, moved from an earlier name if it is
    /// still there. Moving is one rename, so sign-in, settings and the
    /// browser's files go together or stay together. When Windows refuses
    /// (something has a file open), this run uses the old place.
    pub fn settle_data(&self, local: &Path) -> (PathBuf, Option<String>) {
        let new = local.join(&self.data);
        // An empty one holds nothing to lose; `remove_dir` leaves any other.
        if self.was.iter().any(|w| local.join(w).is_dir()) { let _ = std::fs::remove_dir(&new); }
        if new.exists() { return (new, None) }
        for old in self.was.iter().map(|w| local.join(w)).filter(|o| o.is_dir()) {
            let mut last = None;
            for ms in [0, 100, 400] {
                std::thread::sleep(std::time::Duration::from_millis(ms));
                match std::fs::rename(&old, &new) {
                    Ok(()) => return (new, Some(format!("moved your files from {}", old.display()))),
                    Err(e) => last = Some(e),
                }
            }
            let why = last.map(|e| e.to_string()).unwrap_or_default();
            return (old.clone(), Some(format!("couldn't move your files from {}, using them there: {why}", old.display())));
        }
        (new, None)
    }
}

#[cfg(all(test, not(feature = "test-build")))]
pub(crate) fn sample() -> Identity {
    Identity {
        id: "test.woke".into(), name: "Woke Test".into(), publisher: "x".into(), folder: "woke-test".into(), data: "woke-test-data".into(), was: vec!["woke-older".into(), "woke-oldest".into()],
        latest: "http://127.0.0.1:1/latest/native.json".into(), releases: "http://127.0.0.1:1/{version}/".into(), over: None,
    }
}

// A test build takes its own names only: tests/lock.rs.
#[cfg(all(test, not(feature = "test-build")))]
mod tests {
    use super::*;
    #[test]
    fn names_stay_names() {
        let ok = |f: &dyn Fn(&mut Identity)| { let mut i = sample(); f(&mut i); Identity::read(&serde_json::to_vec(&i).unwrap()).is_ok() };
        assert!(ok(&|_| {}));
        for bad in ["..", ".", "", "a\\b", "a/b", "C:", "Programs", "a ", "%TEMP%"] { assert!(!ok(&|i| i.data = bad.into()), "{bad}") }
        assert!(!ok(&|i| i.folder = "..\\x".into()) && !ok(&|i| i.was = vec!["..".into()]) && !ok(&|i| i.releases = "http://x/".into()));
    }
}
