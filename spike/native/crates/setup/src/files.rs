//! Files as today's app reads and writes them, with Node's words for what goes
//! wrong: some of them reach the page and the app's log.
//! Ported from main/src/woke/data-files.ts.
use serde::de::IgnoredAny;
use serde_json::Value;
use std::io::{self, ErrorKind, Read, Write};
use std::path::Path;
use std::time::Duration;
use woke_base::file::broken;
pub use woke_base::file::{SHORT as SHORT_WAITS, beside};
use woke_base::node::{code, said};
use woke_base::text::halves_out;
pub use woke_base::text::{trim, trim_start};
pub use woke_base::time::now_ms;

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
    Ok(woke_base::text::lossy(out))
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
    retrying(waits, || rename(file, &broken(file)))?;
    Ok(None)
}

/// Text that JavaScript's `JSON.parse` takes, whatever is in it.
pub fn is_json(text: &str) -> bool {
    // Checks the shape only: numbers past a double and half an emoji are fine.
    serde_json::from_str::<IgnoredAny>(text).is_ok()
}

/// `JSON.parse`. JavaScript cuts text between the two halves of an emoji and
/// writes the half as "\ud83d", which serde refuses: it reads as "\ufffd" here.
pub fn parse(text: &str) -> Option<Value> {
    serde_json::from_str(text).or_else(|_| serde_json::from_str(&halves_out(text))).or_else(|_| serde_json::from_str(&too_big_out(&halves_out(text)))).ok()
}
/// A number past a double is infinite in JavaScript, which then saves it as null.
fn too_big_out(text: &str) -> String {
    let (mut out, mut rest) = (String::with_capacity(text.len()), text);
    while let Some(at) = rest.find(|c: char| c == '"' || c == '-' || c.is_ascii_digit()) {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let end = if rest.starts_with('"') {
            let mut escaped = false;
            rest.char_indices().skip(1).find(|(_, c)| { let shut = *c == '"' && !escaped; escaped = *c == '\\' && !escaped; shut }).map_or(rest.len(), |(i, _)| i + 1)
        } else {
            rest.find(|c: char| !matches!(c, '0'..='9' | '+' | '-' | '.' | 'e' | 'E')).unwrap_or(rest.len())
        };
        let (word, after) = rest.split_at(end);
        out.push_str(if word.parse::<f64>().is_ok_and(f64::is_infinite) { "null" } else { word });
        rest = after;
    }
    out + rest
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_as_javascript_reads_it() {
        assert_eq!(parse(r#"{"a":"x\ud83d","b":"\ud83d\ude00\\ud83d"}"#).unwrap(), serde_json::json!({ "a": "x\u{fffd}", "b": "\u{1f600}\\ud83d" }));
        assert_eq!(parse(r#"{"a":"1e999 \" 1e999\\","b":[-1e999,1e9,-2.5],"c":1e999,"d":"\ud83d"}"#).unwrap(), serde_json::json!({ "a": "1e999 \" 1e999\\", "b": [null, 1e9, -2.5], "c": null, "d": "\u{fffd}" }));
        assert!(is_json(r#"{"a":"\ud83d","n":1e999}"#) && !is_json("{half") && !is_json("") && !is_json("\u{feff}{}"));
    }
}
