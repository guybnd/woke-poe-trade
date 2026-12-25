//! The first start takes over what today's app saved (`import`). When that
//! fails, or a part stays behind, it is written down: the app offers to try
//! again, and tries only when asked. The ask is used up before the try, so a
//! try that breaks the app can't come again by itself.
use crate::files::{make_dir, parse, read_text, write_synced};
use crate::{Setup, import};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

const FILE: &str = "takeover.json";

/// What stands in the way of the settings you had.
#[derive(Clone, Debug, PartialEq)]
pub struct Problem {
    pub why: String,
    /// The settings are here; some files or looks aren't.
    pub partly: bool,
    /// Its notice was closed. The tray still offers it.
    pub closed: bool,
}

fn write(kept: &Path, v: &Value) {
    let _ = make_dir(kept).and_then(|_| write_synced(&kept.join(FILE), v.to_string().as_bytes()));
}
fn read(kept: &Path) -> Value {
    read_text(&kept.join(FILE)).ok().and_then(|t| parse(&t)).unwrap_or_default()
}

pub fn problem(kept: &Path) -> Option<Problem> {
    let v = read(kept);
    Some(Problem { why: v["why"].as_str()?.into(), partly: v["partly"] == true, closed: v["closed"] == true })
}
fn mark(kept: &Path, key: &str) {
    let mut v = read(kept);
    if v["why"].is_string() {
        v[key] = true.into();
        write(kept, &v);
    }
}
/// The next start tries once more.
pub fn ask(kept: &Path) {
    mark(kept, "again");
}
pub fn close(kept: &Path) {
    mark(kept, "closed");
}

/// The folder to take over, as today's app looks for its own older ones
/// (user-data.ts): its own, else Awakened PoE Trade's, when its settings can be read.
pub fn source(app_data: &Path) -> Option<PathBuf> {
    let own = crate::desk::todays_folder(app_data);
    let saved = own.join("apt-data");
    if saved.join("config.json").is_file() {
        return Some(own);
    }
    // Settings of its own that are damaged: never older ones instead, and the
    // player hears why nothing came over.
    let damaged = |n: &str| n == "config.backup.json" || n.starts_with("config.broken-");
    if std::fs::read_dir(&saved).into_iter().flatten().flatten().any(|e| e.file_name().to_str().is_some_and(damaged)) {
        return Some(own);
    }
    let old = app_data.join("awakened-poe-trade");
    (old.join("apt-data/config.json").is_file() && import::look(&old).is_ok()).then_some(old)
}

/// Settings were saved here. Other files may be there without them: older
/// builds kept them elsewhere (catch_up.rs, `older`).
fn was_used(kept: &Path) -> bool {
    std::fs::read_dir(kept.join("apt-data")).into_iter().flatten().flatten().any(|e| {
        e.file_name().to_str().is_some_and(|n| n == "config.json" || n == "config.backup.json" || n.starts_with("config.broken-"))
    })
}

/// Before anything has read the settings. What there is to say of it, and
/// whether something came over.
pub fn at_start(setup: &Setup, kept: &Path, source: impl FnOnce() -> Option<PathBuf>) -> Option<(String, bool)> {
    let before = read(kept);
    let again = before["again"] == true;
    // The player went back to today's app, and is here once more (crates/install, before.rs).
    let back = again && before["back"] == true;
    if again {
        write(kept, &json!({ "why": before["why"], "partly": before["partly"] }));
    // One that failed is offered (`problem`), never repeated by itself.
    } else if before["why"].is_string() || was_used(kept) {
        return None;
    }
    let failed = |why: &str, partly: bool| write(kept, &json!({ "why": why, "partly": partly }));
    let Some(from) = source() else {
        if !again { return None }
        failed("Its folder isn't there any more.", false);
        return Some(("Couldn't take over the settings of the app you had: its folder isn't there any more".into(), false));
    };
    crate::catch_up::older_waits(kept);
    match setup.bring_over(&from) {
        Err(e) => {
            failed(&e, false);
            Some((format!("Couldn't take over the settings of the app you had: {e}"), false))
        }
        Ok(b) if back && b.kept_aside.is_some() => {
            // Today's is the newer of the two. What only this app has seen joins it again.
            let n = crate::catch_up::lists_of(b.kept_aside.as_deref().expect("just looked"), kept);
            let _ = std::fs::remove_file(kept.join(FILE));
            if !b.left.is_empty() { failed(&format!("{} files couldn't be read, {} among them", b.left.len(), b.left[0]), true) }
            Some((format!("Took over the settings of the app you went back to, as they are now. {} files and {} entries from this one were added again.", n.files, n.entries), true))
        }
        Ok(b) if b.left.is_empty() && b.looks_problem.is_none() => {
            let _ = std::fs::remove_file(kept.join(FILE));
            Some(("Took over the settings of the app you had.".into(), true))
        }
        Ok(b) => {
            let why = match (b.left.len(), b.looks_problem) {
                (0, Some(p)) => format!("Its looks couldn't be read. {p}"),
                (1, _) => format!("One file couldn't be read: {}", b.left[0]),
                (n, _) => format!("{n} files couldn't be read, {} among them", b.left[0]),
            };
            failed(&why, true);
            Some((format!("Took over the settings of the app you had, not all of it. {why}"), true))
        }
    }
}
