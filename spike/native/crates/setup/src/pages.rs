//! Checking and picking files for the settings pages.
//! Ported from main/src/woke/settings-files.ts and setup.ts.
use crate::desk::{Ask, Desk, What};
use crate::files::{Fail, read_text, trim, write_plain};
use serde_json::{Value, json};
use std::path::Path;
use std::time::SystemTime;

const TEXT_FILE_MAX: usize = 2_000_000;

fn shown(p: &Path) -> Value {
    p.to_string_lossy().into()
}
fn text(v: &Value) -> Option<String> {
    v.as_str().map(str::to_string)
}
fn endings(v: &Value) -> Option<Vec<String>> {
    let list: Vec<String> = v.as_array()?.iter().filter_map(text).collect();
    (!list.is_empty()).then_some(list)
}

pub fn path_stat(args: &Value) -> Value {
    let p = trim(args["path"].as_str().unwrap_or(""));
    let p = if woke_made_up::may(Path::new(p)) { p } else { "" };
    match std::fs::metadata(p) {
        Ok(m) if !p.is_empty() => {
            // Node's mtimeMs: whole milliseconds and a fraction, before 1970 too.
            let ms = |d: std::time::Duration| d.as_secs() as f64 * 1000. + d.subsec_nanos() as f64 / 1e6;
            let at = m.modified().ok().map(|t| t.duration_since(SystemTime::UNIX_EPOCH).map_or_else(|e| -ms(e.duration()), ms));
            json!({ "exists": true, "isDir": m.is_dir(), "modified": at })
        }
        _ => json!({ "exists": false, "isDir": false, "modified": null }),
    }
}

pub fn browse(desk: &dyn Desk, args: &Value) -> Value {
    let folder = args["kind"] == "dir";
    let kinds = endings(&args["extensions"]).filter(|_| !folder).map(|e| (e.join(", "), e));
    let start = text(&args["defaultPath"]).filter(|p| !p.is_empty());
    desk.pick(&Ask { what: if folder { What::Folder } else { What::File }, title: text(&args["title"]), start, kinds, from_setup: false }).map_or(Value::Null, |p| shown(&p))
}

pub fn browse_log(desk: &dyn Desk) -> Value {
    let ask = Ask {
        what: What::File,
        title: Some("Find Client.txt (in the game folder, under logs)".into()),
        start: None,
        kinds: Some(("Client.txt".into(), vec!["txt".into()])),
        from_setup: true,
    };
    desk.pick(&ask).map_or(Value::Null, |p| shown(&p))
}

/// Characters Windows takes in no file name, each run of them as one space.
fn file_name(name: &str) -> String {
    let mut out = String::new();
    let mut bad = false;
    for c in name.chars() {
        let is_bad = matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' | '\0'..='\x1f');
        if !is_bad {
            out.push(c);
        } else if !bad {
            out.push(' ');
        }
        bad = is_bad;
    }
    trim(&out).into()
}

pub fn save_text(desk: &dyn Desk, args: &Value) -> Result<Value, String> {
    let body = args["text"].as_str().unwrap_or("");
    if body.is_empty() || (body.len() > TEXT_FILE_MAX && body.encode_utf16().count() > TEXT_FILE_MAX) {
        return Ok(Value::Null);
    }
    let kinds = endings(&args["extensions"]).unwrap_or_else(|| vec!["txt".into()]);
    let ask = Ask { what: What::Save, title: text(&args["title"]), start: args["name"].as_str().map(file_name), kinds: Some((kinds.join(", "), kinds)), from_setup: false };
    let Some(file) = desk.pick(&ask).filter(|p| !p.as_os_str().is_empty()) else { return Ok(Value::Null) };
    write_plain(&file, body).map_err(|e| e.said)?;
    Ok(shown(&file))
}

pub fn open_text(desk: &dyn Desk, args: &Value) -> Result<Value, String> {
    let ask = json!({ "kind": "file", "title": args["title"], "extensions": args["extensions"] });
    let Value::String(path) = browse(desk, &ask) else { return Ok(Value::Null) };
    let file = Path::new(&path);
    let size = std::fs::metadata(file).map_err(|e| Fail::new(e, "stat", Some(file), None).said)?.len();
    if size > TEXT_FILE_MAX as u64 {
        return Err("That file is too big".into());
    }
    let text = read_text(file).map_err(|e| e.said)?;
    Ok(json!({ "path": path, "text": text }))
}
