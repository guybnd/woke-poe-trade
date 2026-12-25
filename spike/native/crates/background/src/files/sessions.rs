//! Farming and Stacked Deck sessions: one file each, in league folders.
//! Ported from main/src/woke/session-store.ts.
use super::{Turns, league_name, names, now_ms, remove, safe_name, write};
use crate::json::{Out, fields, string, text};
use serde::Deserialize;
use serde_json::Value;
use serde_json::value::RawValue;
use std::borrow::Cow;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use woke_base::sync::Anyway;

struct Record {
    id: String,
    file: PathBuf,
    text: String,
}

pub struct Records {
    root: PathBuf,
    /// Every session, read once, as its text: a list is then a matter of
    /// putting them side by side.
    known: Mutex<Option<Vec<Record>>>,
    /// Held through a write, so two never cross.
    writing: Turns,
}

#[derive(Deserialize)]
struct Head<'a> {
    #[serde(borrow, default)]
    id: Option<&'a RawValue>,
    #[serde(borrow, default)]
    league: Option<&'a RawValue>,
}

fn put(list: &mut Vec<Record>, r: Record) {
    match list.iter_mut().find(|o| o.id == r.id) {
        Some(o) => *o = r,
        None => list.push(r),
    }
}

impl Records {
    pub fn new(root: PathBuf) -> Self {
        Records { root, known: Mutex::default(), writing: Turns::default() }
    }

    fn file(&self, id: &str, league: &Value) -> PathBuf {
        self.root.join(league_name(league)).join(format!("{}.json", safe_name(id)))
    }

    /// The sessions, and whether every file could be read.
    fn load(&self) -> (Vec<Record>, bool) {
        let mut out: Vec<Record> = vec![];
        let mut at = std::collections::HashMap::new();
        let mut all_read = true;
        for league in names(&self.root) {
            let dir = self.root.join(league);
            for name in names(&dir).into_iter().filter(|n| n.ends_with(".json")) {
                let bytes = match std::fs::read(dir.join(name)) {
                    Ok(b) => b,
                    Err(e) => {
                        all_read &= e.kind() == std::io::ErrorKind::NotFound;
                        continue;
                    }
                };
                let Some(text) = crate::json::checked(bytes) else { continue };
                let raw: &RawValue = serde_json::from_str(&text).expect("checked");
                let Some(Head { id, league }) = fields(raw) else { continue };
                let Some(id) = string(id).map(Cow::into_owned) else { continue };
                let league = string(league).map_or(Value::Null, |l| l.into());
                let one = Record { file: self.file(&id, &league), id, text: raw.get().to_string() };
                // Two files of one session: the later one counts, in the first one's place.
                match at.get(&one.id) {
                    Some(&i) => out[i] = one,
                    None => {
                        at.insert(one.id.clone(), out.len());
                        out.push(one);
                    }
                }
            }
        }
        (out, all_read)
    }

    fn with<T>(&self, use_it: impl FnOnce(&mut Vec<Record>) -> T) -> T {
        let mut known = self.known.lock().anyway();
        if let Some(list) = &mut *known {
            return use_it(list);
        }
        let (mut list, all_read) = self.load();
        let out = use_it(&mut list);
        // A file held by another program for a moment mustn't stay missing for
        // the whole run: the next list reads everything again.
        if all_read {
            *known = Some(list);
        }
        out
    }

    pub fn list(&self) -> Out {
        self.with(|list| {
            let mut out = String::with_capacity(list.iter().map(|r| r.text.len() + 1).sum::<usize>() + 2);
            out.push('[');
            for (i, r) in list.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str(&r.text);
            }
            out.push(']');
            Out::Text(out)
        })
    }

    fn record(&self, s: &Value) -> Result<Record, String> {
        let id = s["id"].as_str().filter(|id| !id.is_empty()).ok_or("Session has no id.")?;
        Ok(Record { id: id.to_string(), file: self.file(id, &s["league"]), text: text(s) })
    }

    pub fn save(&self, s: &Value) -> Result<(), String> {
        let _one = self.writing.wait();
        let r = self.record(s)?;
        let old = self.with(|l| l.iter().find(|o| o.id == r.id).map(|o| o.file.clone()));
        write(&r.file, &r.text)?;
        // The league can change when a session is edited: the old file goes once
        // the new one is there.
        if let Some(old) = old.filter(|o| *o != r.file) {
            remove(&old)?;
        }
        self.with(|l| put(l, r));
        Ok(())
    }

    /// Only those not saved yet.
    pub fn save_many(&self, list: &[Value]) -> Result<(), String> {
        let _one = self.writing.wait();
        for s in list {
            if self.with(|l| l.iter().any(|o| Some(o.id.as_str()) == s["id"].as_str())) {
                continue;
            }
            let r = self.record(s)?;
            write(&r.file, &r.text)?;
            self.with(|l| put(l, r));
        }
        Ok(())
    }

    pub fn remove(&self, id: &Value) -> Result<(), String> {
        let _one = self.writing.wait();
        let Some(id) = id.as_str() else { return Ok(()) };
        if let Some(file) = self.with(|l| l.iter().find(|o| o.id == id).map(|o| o.file.clone())) {
            remove(&file)?;
            self.with(|l| l.retain(|o| o.id != id));
        }
        Ok(())
    }

    /// A row per map, beside the session files.
    pub fn export(&self, rows: &[Value]) -> Result<PathBuf, String> {
        let cols: Vec<&String> = rows.first().and_then(Value::as_object).map(|r| r.keys().collect()).unwrap_or_default();
        let mut lines = vec![cols.iter().map(|c| c.as_str()).collect::<Vec<_>>().join(",")];
        for r in rows {
            lines.push(cols.iter().map(|c| cell(&r[c.as_str()])).collect::<Vec<_>>().join(","));
        }
        // Excel reads a CSV without the mark as the PC's old code page.
        let (y, m, d) = woke_clock::local_date(now_ms());
        let file = self.root.join(format!("maps-{y}-{m:02}-{d:02}.csv"));
        write(&file, &format!("\u{feff}{}", lines.join("\r\n")))?;
        Ok(file)
    }
}

fn cell(v: &Value) -> String {
    let s = if v.is_null() { String::new() } else { woke_net::js::text(v) };
    if s.contains(['"', ',', '\r', '\n']) { format!("\"{}\"", s.replace('"', "\"\"")) } else { s }
}

/// Opens the folder with the file picked out.
#[cfg(windows)]
pub fn show_in_folder(file: &Path) {
    use std::os::windows::process::CommandExt;
    let _ = std::process::Command::new("explorer.exe").raw_arg(format!("/select,\"{}\"", file.display())).spawn();
}
#[cfg(not(windows))]
pub fn show_in_folder(_: &Path) {}
