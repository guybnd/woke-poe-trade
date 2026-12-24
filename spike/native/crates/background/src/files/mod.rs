//! What the windows save: one folder per kind under the app's own, in the same
//! files as today's app. Ported from main/src/woke/data-files.ts and the stores
//! beside it.
mod lists;
mod market;
mod node;
mod sessions;

pub use node::read as read_file;
use node::said;
pub use sessions::show_in_folder;

use crate::game::Game;
use crate::json::{Out, checked, parse};
use serde_json::Value;
use std::fs::File;
use std::io::{BufWriter, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// Every store of one game.
pub struct Files {
    sessions: sessions::Records,
    decks: sessions::Records,
    lists: lists::Lists,
    market: market::Market,
}

impl Files {
    pub fn new(kept: &Path, game: Game) -> Self {
        // PoE 1 keeps the folders it always had; PoE 2 has its own beside them.
        let dir = |name: &str| kept.join(if game == Game::Poe2 { format!("{name}-poe2") } else { name.to_string() });
        Files {
            sessions: sessions::Records::new(dir("woke-sessions")),
            decks: sessions::Records::new(dir("woke-deck-sessions")),
            lists: lists::Lists::new(&dir),
            market: market::Market::new(dir("woke-market"), game),
        }
    }

    pub fn answer(&self, op: &str, args: &Value, show: &dyn Fn(&Path)) -> Option<Result<Out, String>> {
        let yes = |r: Result<(), String>| r.map(|_| Value::Bool(true).into());
        Some(match op {
            "sessions-list" => Ok(self.sessions.list()),
            "sessions-save" => yes(self.sessions.save(&args["session"])),
            "sessions-save-many" => yes(self.sessions.save_many(args["sessions"].as_array().map_or(&[], |l| l))),
            "sessions-delete" => yes(self.sessions.remove(&args["id"])),
            "sessions-export" => self.sessions.export(args["rows"].as_array().map_or(&[], |l| l)).map(|file| {
                show(&file);
                Value::from(file.to_string_lossy()).into()
            }),
            "deck-sessions-list" => Ok(self.decks.list()),
            "deck-sessions-save" => yes(self.decks.save(&args["session"])),
            "deck-sessions-delete" => yes(self.decks.remove(&args["id"])),
            _ => return self.lists.answer(op, args).or_else(|| self.market.answer(op, args)),
        })
    }

    /// Price snapshots past three days go, down to a point a day.
    pub fn trim_prices(&self, now: i64) -> usize {
        self.market.trim(now)
    }
}

/// A league or an id as a file name: short words with spaces.
pub fn safe_name(s: &str) -> String {
    let mut name = String::new();
    'all: for c in s.chars() {
        let ok = c.is_ascii_alphanumeric() || matches!(c, '_' | ' ' | '.' | '-');
        for _ in 0..if ok { 1 } else { c.len_utf16() } {
            if name.len() == 80 {
                break 'all;
            }
            name.push(if ok { c } else { '_' });
        }
    }
    // "." and ".." would point at the folder itself or the one above it.
    if name.chars().all(|c| c == '.') { "_".into() } else { name }
}

pub fn league_name(league: &Value) -> String {
    safe_name(league.as_str().filter(|l| !l.is_empty()).unwrap_or("Unknown league"))
}

pub fn now_ms() -> i64 {
    SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)
}

/// Another program (antivirus, a sync tool) has the file for a moment.
fn held(e: &std::io::Error) -> bool {
    e.kind() == ErrorKind::PermissionDenied || (cfg!(windows) && matches!(e.raw_os_error(), Some(5 | 32 | 33)))
}

/// Written beside, flushed to disk and swapped in, so neither a crash nor a
/// power cut leaves half a file behind.
pub fn write(file: &Path, text: &str) -> Result<(), String> {
    write_by(file, |f| f.write_all(text.as_bytes()))
}

/// The same for a text that is made as it is written: megabytes needn't be put
/// together in memory first, where every new page costs more than its bytes.
pub fn write_by(file: &Path, mut each: impl FnMut(&mut BufWriter<File>) -> std::io::Result<()>) -> Result<(), String> {
    let tmp = PathBuf::from(format!("{}.tmp", file.display()));
    let mut put = || -> Result<(), String> {
        if let Some(dir) = file.parent() {
            std::fs::create_dir_all(dir).map_err(|e| said(&e, "mkdir", Some(dir), None))?;
        }
        let mut f = BufWriter::with_capacity(1 << 16, File::create(&tmp).map_err(|e| said(&e, "open", Some(&tmp), None))?);
        each(&mut f).and_then(|_| f.flush()).map_err(|e| said(&e, "write", None, None))?;
        f.get_ref().sync_all().map_err(|e| said(&e, "fsync", None, None))?;
        drop(f);
        for wait in [50, 150, 400, 1000] {
            match std::fs::rename(&tmp, file) {
                Err(e) if held(&e) => std::thread::sleep(Duration::from_millis(wait)),
                Err(_) => break,
                Ok(()) => return Ok(()),
            }
        }
        std::fs::rename(&tmp, file).map_err(|e| said(&e, "rename", Some(&tmp), Some(file)))
    };
    put().inspect_err(|_| {
        let _ = std::fs::remove_file(&tmp);
    })
}

pub fn remove(file: &Path) -> Result<(), String> {
    match std::fs::remove_file(file) {
        Err(e) if e.kind() != ErrorKind::NotFound => Err(said(&e, "unlink", Some(file), None)),
        _ => Ok(()),
    }
}

/// Only a missing file is nothing yet (None). One that can't be read right now
/// is an error, so that nothing is ever saved over it; one that isn't JSON is
/// set aside, kept for the player.
pub fn read_strict(file: &Path) -> Result<Option<Value>, String> {
    strict(file, |b| parse(&b).ok())
}

/// The same, as the text it is.
pub fn read_strict_text(file: &Path) -> Result<Option<String>, String> {
    strict(file, checked)
}

fn strict<T>(file: &Path, read: impl Fn(Vec<u8>) -> Option<T>) -> Result<Option<T>, String> {
    let Some(bytes) = node::read(file)? else { return Ok(None) };
    if let Some(v) = read(bytes) {
        return Ok(Some(v));
    }
    let aside = PathBuf::from(format!("{}.broken-{}", file.display(), now_ms()));
    std::fs::rename(file, &aside).map_err(|e| said(&e, "rename", Some(file), Some(&aside)))?;
    Ok(None)
}

/// Names in a folder, in the order Node gives them. No folder is no names.
pub fn names(dir: &Path) -> Vec<String> {
    let mut out: Vec<String> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    if cfg!(unix) {
        out.sort();
    }
    out
}

/// Files of one kind, without the ending.
pub fn stems(dir: &Path, ext: &str) -> Vec<String> {
    names(dir).into_iter().filter_map(|n| n.strip_suffix(ext).map(str::to_string)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_safe() {
        assert_eq!(safe_name("Mirage HC (PL1)/x"), "Mirage HC _PL1__x");
        assert_eq!((safe_name(".."), safe_name("")), ("_".into(), "_".into()));
        assert_eq!(safe_name(&"é".repeat(90)).len(), 80);
        assert_eq!(league_name(&Value::Null), "Unknown league");
    }
}
