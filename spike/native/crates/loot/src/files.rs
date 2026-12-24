//! Filter files in the game's folder (main/src/woke/loot-filter.ts). The
//! folder is always the caller's to name; it's never made or guessed here.

use crate::js;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::{Duration, SystemTime};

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

/// Held open for a moment by the game or a virus scanner.
fn held(e: &io::Error) -> bool {
    e.kind() == io::ErrorKind::PermissionDenied || (cfg!(windows) && matches!(e.raw_os_error(), Some(5 | 32 | 33)))
}
/// A file's bytes, waiting out a moment in which another program holds it.
pub fn bytes(path: &Path) -> io::Result<Vec<u8>> {
    for wait in [50, 150, 400] {
        match fs::read(path) {
            Err(e) if held(&e) => sleep(Duration::from_millis(wait)),
            done => return done,
        }
    }
    fs::read(path)
}
fn save(tmp: &Path, path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut f = File::create(tmp)?;
    f.write_all(bytes)?;
    f.sync_all()?;
    drop(f);
    for wait in [50, 150, 400, 1000] {
        match fs::rename(tmp, path) {
            Err(e) if held(&e) => sleep(Duration::from_millis(wait)),
            done => return done,
        }
    }
    fs::rename(tmp, path)
}
/// Writes beside the file, then swaps it in: whoever reads it, and a crash at
/// any moment, finds the old file or the new one, never half of one.
pub fn put(path: &Path, bytes: &[u8]) -> io::Result<()> {
    // Whoever named the folder: a test build only writes in its own.
    if !woke_made_up::may(path) {
        return refuse(OUTSIDE);
    }
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let done = save(Path::new(&tmp), path, bytes);
    if done.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    done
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
