//! Filter files in the game's folder (main/src/woke/loot-filter.ts). The
//! folder is always the caller's to name; it's never made or guessed here.

use crate::js;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use woke_base::file::{Call, How, beside, held, patient, whole};

const ONLINE: &str = "OnlineFilters";
const MAX_ONLINE: u64 = 8 * 1024 * 1024;
/// A test build reads and writes only in its own, whoever named the folder.
const OUTSIDE: &str = "Outside the test build's made-up folders";
const SOUNDS: [&str; 3] = [".mp3", ".wav", ".ogg"];

#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub name: String,
    pub size: u64,
    pub modified: SystemTime,
    /// A filter you follow on the website: its title.
    pub title: Option<String>,
}

fn refuse<T>(why: &str) -> io::Result<T> {
    Err(io::Error::new(io::ErrorKind::InvalidInput, why))
}
/// One name, with no way out of the folder.
fn plain(name: &str) -> bool {
    !name.is_empty() && !name.contains(['/', '\\', ':', '\0']) && name != "." && name != ".."
}
pub fn filter_path(dir: &Path, name: &str) -> io::Result<PathBuf> {
    // Before anything asks whether it is there.
    if !woke_made_up::may(dir) {
        return refuse(OUTSIDE);
    }
    if name.is_empty() {
        return refuse("Missing filter name");
    }
    let lower = name.to_lowercase();
    if !plain(name) || !(lower.ends_with(".filter") || lower.ends_with(".filter.bak")) {
        return refuse("Not a filter file name");
    }
    Ok(dir.join(name))
}
fn entry(f: &fs::DirEntry) -> Option<Entry> {
    let m = f.metadata().ok().filter(|m| m.is_file())?;
    Some(Entry { name: f.file_name().into_string().ok()?, size: m.len(), modified: m.modified().ok()?, title: None })
}

/// Your filters, newest first, then the ones you follow.
pub fn list(dir: &Path) -> io::Result<Vec<Entry>> {
    if !woke_made_up::may(dir) {
        return refuse(OUTSIDE);
    }
    let mut out: Vec<Entry> = fs::read_dir(dir)?.flatten().filter_map(|f| entry(&f)).filter(|e| e.name.to_lowercase().ends_with(".filter")).collect();
    out.sort_by_key(|e| std::cmp::Reverse(e.modified));
    let mut online: Vec<Entry> = match fs::read_dir(dir.join(ONLINE)) {
        Ok(files) => files.flatten().filter_map(|f| entry(&f)).filter(|e| !e.name.starts_with('.') && e.size <= MAX_ONLINE).collect(),
        Err(_) => vec![],
    };
    for e in &mut online {
        let mut head = vec![];
        if let Ok(f) = File::open(dir.join(ONLINE).join(&e.name)) {
            let _ = f.take(2048).read_to_end(&mut head);
        }
        e.title = Some(String::from_utf8_lossy(&head).lines().find_map(title_in).unwrap_or_else(|| e.name.clone()));
    }
    online.sort_by_key(|e| std::cmp::Reverse(e.modified));
    out.extend(online);
    Ok(out)
}
/// `#name: ...`
fn title_in(line: &str) -> Option<String> {
    let rest = line.strip_prefix('#')?.trim_start();
    if !rest.get(..5)?.eq_ignore_ascii_case("name:") {
        return None;
    }
    Some(rest[5..].trim().to_string()).filter(|t| !t.is_empty())
}

pub fn read(dir: &Path, name: &str, online: bool) -> io::Result<String> {
    let path = if !online {
        filter_path(dir, name)?
    } else if !plain(name) || name.starts_with('.') {
        return refuse("Not an online filter name");
    } else {
        dir.join(ONLINE).join(name)
    };
    if !woke_made_up::may(&path) {
        return refuse(OUTSIDE);
    }
    Ok(String::from_utf8_lossy(&fs::read(path)?).into_owned())
}

/// How long a file in use is waited for, in ms: the game holds its filter while it reloads.
const WAITS: [u64; 6] = [50, 100, 200, 400, 700, 1000];
/// The same for one that is only read.
pub const TO_READ: &[u64] = &[50, 100, 200, 400];
/// A file's bytes, waiting out a moment in which another program holds it.
pub fn bytes(path: &Path, waits: &[u64]) -> io::Result<Vec<u8>> {
    if !woke_made_up::may(path) { return refuse(OUTSIDE) }
    patient(waits, || fs::read(path)).map_err(|e| if matches!(e.raw_os_error(), Some(32 | 33)) { in_use(e) } else { e })
}
/// Still held after all that waiting. Its kind is `ResourceBusy`.
fn in_use(e: io::Error) -> io::Error {
    if cfg!(windows) { io::Error::new(io::ErrorKind::ResourceBusy, "another program is using the file") } else { e }
}
/// Writes beside the file, then swaps it in: whoever reads it, and a crash at
/// any moment, finds the old file or the new one, never half of one.
pub fn put(path: &Path, bytes: &[u8]) -> io::Result<()> { put_in(path, bytes, &WAITS) }
fn put_in(path: &Path, bytes: &[u8], waits: &[u64]) -> io::Result<()> {
    // Whoever named the folder: a test build only writes in its own.
    if !woke_made_up::may(path) { return refuse(OUTSIDE) }
    whole(path, &How { beside: &beside(path, ".tmp"), waits, flush: true }, |f| f.write_all(bytes)).map_err(|(call, e)| {
        let shut = fs::metadata(path).is_ok_and(|m| m.permissions().readonly());
        if call == Call::Rename && held(&e) && !shut { in_use(e) } else { e }
    })
}
/// Writes a filter as `put` does. True when the file is new.
pub fn write(dir: &Path, name: &str, text: &str) -> io::Result<bool> {
    let path = filter_path(dir, name)?;
    if text.is_empty() {
        return refuse("Nothing to write");
    }
    let new = !path.exists();
    put(&path, text.as_bytes()).map(|()| new)
}

fn sounds_in(dir: &Path, under: &str, out: &mut Vec<(String, u64)>) {
    let Ok(files) = fs::read_dir(dir.join(under)) else { return };
    for f in files.flatten() {
        let (Ok(file), Ok(m)) = (f.file_name().into_string(), f.metadata()) else { continue };
        if file.starts_with('.') {
            continue;
        }
        if m.is_dir() && under.is_empty() && file != ONLINE {
            sounds_in(dir, &file, out);
        } else if m.is_file() && SOUNDS.iter().any(|x| file.to_lowercase().ends_with(x)) {
            out.push((if under.is_empty() { file } else { format!("{under}/{file}") }, m.len()));
        }
        if out.len() >= 200 {
            return;
        }
    }
}
/// Your own sounds, with their sizes: in the folder and one folder down.
pub fn sounds(dir: &Path) -> Vec<(String, u64)> {
    let mut out = vec![];
    if !woke_made_up::may(dir) {
        return out;
    }
    sounds_in(dir, "", &mut out);
    out.sort_by(|a, b| js::locale_cmp(&a.0, &b.0));
    out
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use std::os::windows::fs::OpenOptionsExt;
    /// As a program that reads the file and lets no one replace it.
    #[test]
    fn a_file_another_program_reads() {
        let dir = std::env::temp_dir().join(format!("woke-held-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("a.filter");
        fs::write(&path, "old").unwrap();
        let open = || fs::OpenOptions::new().read(true).share_mode(1).open(&path).unwrap();
        // For a moment: the write waits it out.
        let reads = open();
        let lets_go = std::thread::spawn(move || { std::thread::sleep(std::time::Duration::from_millis(50)); drop(reads) });
        put_in(&path, b"new", &[20, 40, 1000]).unwrap();
        lets_go.join().unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"new");
        // For good: it says so, and nothing is lost or left behind.
        let reads = open();
        assert_eq!(put_in(&path, b"newer", &[20]).unwrap_err().kind(), io::ErrorKind::ResourceBusy);
        drop(reads);
        assert_eq!(fs::read(&path).unwrap(), b"new");
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
        let _ = fs::remove_dir_all(dir);
    }
}
