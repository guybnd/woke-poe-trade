//! The small documents today's tools keep, in the same files, under this
//! app's own folder. Ported from main/src/woke/data-files.ts.
use serde_json::{Value, json};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// Names as file names: short words with spaces.
pub fn safe_name(s: &str) -> String {
    let mut name = String::new();
    'all: for c in s.chars() {
        let ok = c.is_ascii_alphanumeric() || matches!(c, '_' | ' ' | '.' | '-');
        for _ in 0..if ok { 1 } else { c.len_utf16() } {
            if name.len() == 80 { break 'all }
            name.push(if ok { c } else { '_' });
        }
    }
    if name.chars().all(|c| c == '.') { "_".into() } else { name }
}

fn read(file: &Path) -> Option<Value> { serde_json::from_slice(&std::fs::read(file).ok()?).ok() }

/// Only a missing file is nothing yet. One that isn't JSON is set aside, kept.
fn read_strict(file: &Path) -> Result<Value, String> {
    let bytes = match std::fs::read(file) {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Value::Null),
        r => r.map_err(|e| e.to_string())?,
    };
    if let Ok(v) = serde_json::from_slice(&bytes) { return Ok(v) }
    let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_millis());
    let aside = PathBuf::from(format!("{}.broken-{now}", file.display()));
    std::fs::rename(file, aside).map_err(|e| e.to_string())?;
    Ok(Value::Null)
}

/// Written beside, flushed and swapped in. Tried again while an antivirus or
/// a sync tool holds the file.
fn write(file: &Path, text: &str) -> std::io::Result<()> {
    if let Some(dir) = file.parent() { std::fs::create_dir_all(dir)? }
    let next = PathBuf::from(format!("{}.tmp", file.display()));
    let mut f = std::fs::File::create(&next)?;
    f.write_all(text.as_bytes())?;
    f.sync_all()?;
    drop(f);
    for wait in [50, 150, 400, 1000] {
        match std::fs::rename(&next, file) {
            Err(e) if e.kind() == ErrorKind::PermissionDenied || e.raw_os_error() == Some(32) => std::thread::sleep(Duration::from_millis(wait)),
            r => return r,
        }
    }
    std::fs::rename(&next, file)
}

/// None: not one of these.
pub fn answer(kept: &Path, op: &str, args: &Value) -> Option<Result<Value, String>> {
    let word = |k: &str| args[k].as_str().filter(|s| !s.is_empty());
    let root = kept.join("woke-docs");
    let file = || match (word("collection"), word("key")) {
        (Some(c), Some(k)) => Ok(root.join(safe_name(c)).join(format!("{}.json", safe_name(k)))),
        _ => Err("No collection or key given.".to_string()),
    };
    Some(match op {
        "doc-get" => file().map(|f| read(&f).unwrap_or_default()),
        "doc-get-strict" => file().and_then(|f| read_strict(&f)),
        "doc-list" => word("collection").ok_or("No collection given.".to_string()).map(|c| {
            let mut files: Vec<PathBuf> = std::fs::read_dir(root.join(safe_name(c))).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "json")).collect();
            files.sort();
            files.iter().filter_map(|f| read(f)).filter(|v| !v.is_null()).collect()
        }),
        "doc-put" => file().and_then(|f| write(&f, &args["value"].to_string()).map(|_| json!(true)).map_err(|e| e.to_string())),
        "doc-exists" => file().and_then(|f| f.try_exists().map(Value::from).map_err(|e| e.to_string())),
        "doc-delete" => file().and_then(|f| match std::fs::remove_file(f) {
            Err(e) if e.kind() != ErrorKind::NotFound => Err(e.to_string()),
            _ => Ok(json!(true)),
        }),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_as_today() {
        assert_eq!(safe_name("Mirage HC (PL1)/x"), "Mirage HC _PL1__x");
        assert_eq!((safe_name(".."), safe_name(""), safe_name("a.b")), ("_".into(), "_".into(), "a.b".into()));
        assert_eq!(safe_name(&"é".repeat(90)).len(), 80);
    }
    #[test]
    fn a_document_there_and_back() {
        let dir = std::env::temp_dir().join(format!("woke-docs-test-{}", std::process::id()));
        let ask = |op: &str, args: Value| answer(&dir, op, &args).unwrap();
        let at = json!({ "collection": "a/b", "key": "k" });
        assert_eq!(ask("doc-get", at.clone()), Ok(Value::Null));
        assert_eq!(ask("doc-exists", at.clone()), Ok(json!(false)));
        assert_eq!(ask("doc-put", json!({ "collection": "a/b", "key": "k", "value": { "n": 1 } })), Ok(json!(true)));
        assert_eq!(ask("doc-get-strict", at.clone()), Ok(json!({ "n": 1 })));
        assert_eq!(ask("doc-list", at.clone()), Ok(json!([{ "n": 1 }])));
        std::fs::write(dir.join("woke-docs/a_b/k.json"), "{half").unwrap();
        assert_eq!(ask("doc-get-strict", at.clone()), Ok(Value::Null));
        assert_eq!(std::fs::read_dir(dir.join("woke-docs/a_b")).unwrap().count(), 1);
        assert_eq!(ask("doc-delete", at), Ok(json!(true)));
        assert!(ask("doc-put", json!({ "key": "k" })).is_err() && answer(&dir, "pob-list", &json!({})).is_none());
        let _ = std::fs::remove_dir_all(dir);
    }
}
