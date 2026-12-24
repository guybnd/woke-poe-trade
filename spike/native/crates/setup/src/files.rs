//! Files as today's app reads and writes them, with Node's words for what goes
//! wrong: some of them reach the page and the app's log.
//! Ported from main/src/woke/data-files.ts.
use serde::de::IgnoredAny;
use serde_json::Value;
use std::io::{self, ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

fn code(e: &io::Error) -> (&'static str, &'static str) {
    use ErrorKind::*;
    // As libuv names Windows' errors, which Rust sorts otherwise.
    #[cfg(windows)]
    match e.raw_os_error() {
        Some(1) => return ("EISDIR", "illegal operation on a directory"),
        Some(5) => return ("EPERM", "operation not permitted"),
        Some(32 | 33) => return ("EBUSY", "resource busy or locked"),
        _ => {}
    }
    #[cfg(unix)]
    if e.raw_os_error() == Some(libc::EPERM) {
        return ("EPERM", "operation not permitted");
    }
    match e.kind() {
        NotFound => ("ENOENT", "no such file or directory"),
        PermissionDenied => ("EACCES", "permission denied"),
        AlreadyExists => ("EEXIST", "file already exists"),
        IsADirectory => ("EISDIR", "illegal operation on a directory"),
        NotADirectory => ("ENOTDIR", "not a directory"),
        DirectoryNotEmpty => ("ENOTEMPTY", "directory not empty"),
        StorageFull => ("ENOSPC", "no space left on device"),
        ReadOnlyFilesystem => ("EROFS", "read-only file system"),
        ResourceBusy => ("EBUSY", "resource busy or locked"),
        InvalidFilename => ("ENAMETOOLONG", "name too long"),
        _ => ("", ""),
    }
}

/// "EACCES: permission denied, open '/a/b.json'".
pub fn said(e: &io::Error, call: &str, path: Option<&Path>, to: Option<&Path>) -> String {
    let (code, text) = code(e);
    let mut out = if code.is_empty() { format!("{e}, {call}") } else { format!("{code}: {text}, {call}") };
    if let Some(p) = path {
        out.push_str(&format!(" '{}'", p.display()));
    }
    if let Some(p) = to {
        out.push_str(&format!(" -> '{}'", p.display()));
    }
    out
}

/// A failed file operation: the error, and Node's words for it.
#[derive(Debug)]
pub struct Fail {
    pub error: io::Error,
    pub said: String,
}

impl Fail {
    pub fn new(error: io::Error, call: &str, path: Option<&Path>, to: Option<&Path>) -> Self {
        Fail { said: said(&error, call, path, to), error }
    }
    pub fn missing(&self) -> bool {
        self.error.kind() == ErrorKind::NotFound
    }
    /// Another program (antivirus, a sync tool) has the file.
    pub fn held(&self) -> bool {
        matches!(code(&self.error).0, "EPERM" | "EBUSY" | "EACCES")
    }
}

/// `fs.readFile(file, 'utf8')`: what isn't UTF-8 becomes the replacement character.
pub fn read_text(file: &Path) -> Result<String, Fail> {
    let mut f = std::fs::File::open(file).map_err(|e| Fail::new(e, "open", Some(file), None))?;
    let mut out = Vec::with_capacity(f.metadata().map_or(0, |m| m.len() as usize + 1));
    f.read_to_end(&mut out).map_err(|e| Fail::new(e, "read", None, None))?;
    Ok(String::from_utf8(out).unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned()))
}

/// `fs.writeFile`, not flushed.
pub fn write_plain(file: &Path, text: &str) -> Result<(), Fail> {
    let mut f = std::fs::File::create(file).map_err(|e| Fail::new(e, "open", Some(file), None))?;
    f.write_all(text.as_bytes()).map_err(|e| Fail::new(e, "write", None, None))
}

/// Written and on the disk.
pub fn write_synced(file: &Path, bytes: &[u8]) -> Result<(), Fail> {
    let mut f = std::fs::File::create(file).map_err(|e| Fail::new(e, "open", Some(file), None))?;
    f.write_all(bytes).map_err(|e| Fail::new(e, "write", None, None))?;
    f.sync_all().map_err(|e| Fail::new(e, "fsync", None, None))
}

pub fn make_dir(dir: &Path) -> Result<(), Fail> {
    std::fs::create_dir_all(dir).map_err(|e| Fail::new(e, "mkdir", Some(dir), None))
}

pub fn rename(from: &Path, to: &Path) -> Result<(), Fail> {
    std::fs::rename(from, to).map_err(|e| Fail::new(e, "rename", Some(from), Some(to)))
}

/// Tried again while another program holds the file.
pub fn retrying<T>(waits: &[u64], mut f: impl FnMut() -> Result<T, Fail>) -> Result<T, Fail> {
    for wait in waits {
        match f() {
            Err(e) if e.held() => std::thread::sleep(Duration::from_millis(*wait)),
            r => return r,
        }
    }
    f()
}

/// Short: the app waits for these.
pub const SHORT_WAITS: &[u64] = &[20, 60, 120];

pub fn beside(file: &Path, ending: &str) -> PathBuf {
    let mut p = file.as_os_str().to_owned();
    p.push(ending);
    p.into()
}

/// `writeAtomicSync`: beside, flushed, swapped in; in place when it can't be replaced.
pub fn write_atomic(file: &Path, text: &str) -> Result<(), Fail> {
    if let Some(dir) = file.parent() {
        make_dir(dir)?;
    }
    let tmp = beside(file, ".tmp");
    match write_synced(&tmp, text.as_bytes()).and_then(|_| retrying(SHORT_WAITS, || rename(&tmp, file))) {
        Ok(()) => Ok(()),
        Err(e) => {
            let _ = std::fs::remove_file(&tmp);
            if e.held() { write_plain(file, text) } else { Err(e) }
        }
    }
}

/// `readJsonStrictSync`: only a missing file is nothing (None). A damaged one is
/// set aside, kept for the player, and is nothing too; one that can't be read is
/// an error, so that nothing is ever saved over it.
pub fn read_strict(file: &Path, waits: &[u64]) -> Result<Option<Value>, Fail> {
    let text = match retrying(waits, || read_text(file)) {
        Err(e) if e.missing() => return Ok(None),
        r => r?,
    };
    if let Some(v) = parse(&text) {
        return Ok(Some(v));
    }
    retrying(waits, || rename(file, &beside(file, &format!(".broken-{}", now_ms()))))?;
    Ok(None)
}

pub fn now_ms() -> i64 {
    SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)
}

/// Text that JavaScript's `JSON.parse` takes, whatever is in it.
pub fn is_json(text: &str) -> bool {
    // Checks the shape only: numbers past a double and half an emoji are fine.
    serde_json::from_str::<IgnoredAny>(text).is_ok()
}

/// `JSON.parse`. JavaScript cuts text between the two halves of an emoji and
/// writes the half as "\ud83d", which serde refuses: it reads as "\ufffd" here.
pub fn parse(text: &str) -> Option<Value> {
    serde_json::from_str(text).or_else(|_| serde_json::from_str(&halves_out(text))).ok()
}

fn halves_out(s: &str) -> String {
    let b = s.as_bytes();
    let code = |at: usize| -> Option<u32> {
        if b.get(at..at + 2)? != b"\\u" {
            return None;
        }
        u32::from_str_radix(s.get(at + 2..at + 6)?, 16).ok()
    };
    let (mut out, mut from, mut i) = (String::with_capacity(s.len()), 0, 0);
    while i < b.len() {
        if b[i] != b'\\' {
            i += 1;
            continue;
        }
        match code(i) {
            Some(0xd800..=0xdbff) if matches!(code(i + 6), Some(0xdc00..=0xdfff)) => i += 12,
            Some(0xd800..=0xdfff) => {
                out.push_str(&s[from..i]);
                out.push_str("\\ufffd");
                i += 6;
                from = i;
            }
            _ => i += 2,
        }
    }
    out.push_str(&s[from..]);
    out
}

fn blank(c: char) -> bool {
    (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}'
}
/// `s.trim()`.
pub fn trim(s: &str) -> &str {
    s.trim_matches(blank)
}
/// `s.trimStart()`.
pub fn trim_start(s: &str) -> &str {
    s.trim_start_matches(blank)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_as_javascript_reads_it() {
        assert_eq!(parse(r#"{"a":"x\ud83d","b":"\ud83d\ude00\\ud83d"}"#).unwrap(), serde_json::json!({ "a": "x\u{fffd}", "b": "\u{1f600}\\ud83d" }));
        assert!(is_json(r#"{"a":"\ud83d","n":1e999}"#) && !is_json("{half") && !is_json("") && !is_json("\u{feff}{}"));
        assert_eq!(trim("\u{feff} a \u{a0}\n"), "a");
        assert_eq!(trim("\u{85}a"), "\u{85}a");
    }
}
