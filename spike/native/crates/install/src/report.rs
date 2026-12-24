//! Crash reports, in the folder and the form today's app has, so the pages'
//! own crash calls (`crates/pages`) offer them at the next start. Nothing is
//! ever sent from here. Beside a report may lie its memory dump, which stays
//! on the PC too: it can hold anything the app had in memory.
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

pub const FOLDER: &str = "crash-reports";
const KEEP: usize = 20;
const KEEP_DUMPS: usize = 5;

/// "2026-12-24T07:06:06.123Z".
pub fn iso(ms: u64) -> String {
    let (days, t) = ((ms / 86_400_000) as i64, ms % 86_400_000);
    // Howard Hinnant's days to a date.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    format!("{:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}.{:03}Z", yoe + era * 400 + i64::from(m <= 2), t / 3_600_000, t / 60_000 % 60, t / 1000 % 60, t % 1000)
}

/// What Windows says a program ended with.
pub fn code_name(code: u32) -> &'static str {
    match code {
        0xC000_0005 => "a memory fault",
        0xC000_00FD => "out of stack",
        0xC000_0374 => "damaged memory",
        0xC000_0409 => "stopped itself at once",
        0xC000_001D => "an instruction this processor doesn't have",
        0xC000_0094 => "a division by zero",
        0xC000_0135 => "a file of the app is missing",
        0xC000_0139 | 0xC000_007B => "a file of the app doesn't fit",
        0x8000_0003 => "a breakpoint",
        101 => "an error in the app",
        3 => "stopped itself",
        _ => "",
    }
}
/// An end that is a crash. Not Task Manager (1), nor Windows shutting down or signing out.
pub fn is_crash(code: u32) -> bool { matches!(code, 3 | 101) || (code >= 0xC000_0000 && !matches!(code, 0xC000_013A | 0xC000_0142 | 0xC000_026B | 0xC000_0244)) || matches!(code, 0x8000_0003 | 0xE06D_7363 | 0x2047_4343) }

#[derive(Clone, Debug, Default)]
pub struct Crash { pub kind: &'static str, pub title: String, pub detail: String, pub version: String, pub os: String, pub log: String, pub session: u64, pub poe2: bool }

fn files(folder: &Path, end: &str) -> Vec<PathBuf> {
    let mut all: Vec<PathBuf> = std::fs::read_dir(folder).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.to_str().is_some_and(|p| p.ends_with(end) && !p.ends_with("session.json"))).collect();
    all.sort();
    all.reverse();
    all
}
/// A name for a report of now, and its dump.
pub fn new_id(at: u64, kind: &str) -> String { format!("{}-{kind}", iso(at).replace([':', '.'], "-")) }

pub fn write(data: &Path, id: &str, at: u64, c: &Crash) -> Result<PathBuf, String> {
    let folder = data.join(FOLDER);
    std::fs::create_dir_all(&folder).map_err(|e| crate::said("Couldn't make", &folder, e))?;
    let report = json!({
        "id": id, "at": at, "kind": c.kind, "title": c.title, "detail": c.detail, "version": c.version, "electron": "native", "os": c.os, "log": c.log, "rendererErrors": [], "session": c.session, "seen": false,
        "game": if c.poe2 { "poe2" } else { "poe1" }
    });
    let file = folder.join(format!("{id}.json"));
    crate::write_whole(&file, &serde_json::to_vec_pretty(&report).unwrap_or_default())?;
    for old in files(&folder, ".json").into_iter().skip(KEEP) { let _ = std::fs::remove_file(old); }
    for old in files(&folder, ".dmp").into_iter().skip(KEEP_DUMPS) { let _ = std::fs::remove_file(old); }
    Ok(file)
}
/// A report made since `at`, by the app itself: the crash is told already.
pub fn since(data: &Path, at: u64) -> bool {
    files(&data.join(FOLDER), ".json").iter().take(5).any(|f| std::fs::read(f).ok().and_then(|t| serde_json::from_slice::<Value>(&t).ok()).is_some_and(|r| r["at"].as_u64().is_some_and(|a| a >= at)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dates() {
        assert_eq!(iso(0), "1970-01-01T00:00:00.000Z");
        assert_eq!(iso(1_798_095_966_123), "2026-12-24T07:06:06.123Z");
        assert_eq!(iso(951_782_400_000), "2000-02-29T00:00:00.000Z");
    }
    #[test]
    fn what_counts() {
        for yes in [0xC000_0005, 0xC000_0409, 0xC000_00FD, 0xC000_0374, 101, 3] { assert!(is_crash(yes), "{yes:x}") }
        for no in [0, 1, 0xC000_013A, 0x4001_0004, 259] { assert!(!is_crash(no), "{no:x}") }
    }
    #[test]
    fn keeps_twenty_and_five_dumps() {
        let d = std::env::temp_dir().join(format!("woke-report-{}", std::process::id()));
        let folder = d.join(FOLDER);
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("session.json"), "{}").unwrap();
        for i in 0..25u64 {
            let id = new_id(i * 1000, "native-crash");
            std::fs::write(folder.join(format!("{id}.dmp")), "x").unwrap();
            write(&d, &id, i * 1000, &Crash { kind: "native-crash", ..Default::default() }).unwrap();
        }
        assert_eq!((files(&folder, ".json").len(), files(&folder, ".dmp").len()), (20, 5));
        assert!(folder.join("session.json").exists() && since(&d, 24_000) && !since(&d, 24_001));
        std::fs::remove_dir_all(d).unwrap();
    }
}
