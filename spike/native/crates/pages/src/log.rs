//! The app's log, as Settings › Debug and Report an issue show it. It lasts as
//! long as the app does. Ported from main/src/RemoteLogger.ts.
use crate::{Say, event, time};
use serde_json::json;
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::mpsc::{Sender, channel};

const MOST: usize = 256 * 1024;
/// A log file past this starts anew.
const FILE_MOST: usize = 8 << 20;

pub struct Log { history: Mutex<String>, say: Say, file: Mutex<Option<Sender<String>>> }
impl Log {
    pub fn new(say: Say) -> Log { Log { history: Mutex::default(), say, file: Mutex::default() } }
    /// From here on it's in a file too, with what was said so far. The last
    /// one is kept beside it as `<name>-before.txt`. Nothing waits for the disk.
    pub fn keep(&self, folder: PathBuf, name: &str, first: String) {
        let (now, before) = (folder.join(format!("{name}.txt")), folder.join(format!("{name}-before.txt")));
        let (tx, lines) = channel::<String>();
        // Held through both, so no line is missed or in it twice.
        let history = self.history.lock().unwrap_or_else(|e| e.into_inner());
        let _ = tx.send(format!("{first}\n{history}"));
        *self.file.lock().unwrap_or_else(|e| e.into_inner()) = Some(tx);
        drop(history);
        let write = move || {
            let _ = std::fs::create_dir_all(&folder);
            let open = || { let _ = std::fs::rename(&now, &before); std::fs::File::create(&now).ok() };
            let (mut file, mut size) = (open(), 0);
            for line in lines {
                if size > FILE_MOST { (file, size) = (open(), 0) }
                size += line.len();
                if let Some(f) = &mut file { let _ = f.write_all(line.as_bytes()); }
            }
        };
        let _ = std::thread::Builder::new().name("log file".into()).stack_size(128 << 10).spawn(write);
    }
    pub fn write(&self, words: &str) {
        let line = format!("[{}] {words}\n", time::clock());
        {
            let mut all = self.history.lock().unwrap_or_else(|e| e.into_inner());
            all.push_str(&line);
            if all.len() > MOST {
                let from = all.len() - MOST / 2;
                let cut = all.as_bytes()[from..].iter().position(|b| *b == b'\n').map_or(0, |i| from + i + 1);
                all.drain(..cut);
            }
            if let Some(f) = &*self.file.lock().unwrap_or_else(|e| e.into_inner()) { let _ = f.send(line.clone()); }
        }
        (self.say)(event("MAIN->CLIENT::log-entry", json!({ "message": line })));
    }
    /// For a page that has just connected.
    pub fn so_far(&self) -> String { event("MAIN->CLIENT::log-entry", json!({ "message": *self.history.lock().unwrap_or_else(|e| e.into_inner()) })) }
    pub fn last(&self, lines: usize) -> String {
        let all = self.history.lock().unwrap_or_else(|e| e.into_inner());
        let list: Vec<&str> = all.trim_end().split('\n').collect();
        list[list.len().saturating_sub(lines)..].join("\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    #[test]
    fn the_older_half_goes_from_a_line_start() {
        let log = Log::new(Arc::new(|_| {}));
        for i in 0..6000 { log.write(&format!("line {i} {}", "é".repeat(20))) }
        let all = log.history.lock().unwrap().clone();
        assert!(all.len() <= MOST && all.len() > MOST / 3 && all.starts_with('[') && all.ends_with('\n'));
        drop(all);
        assert!(log.last(2).split('\n').count() == 2 && log.last(1).contains("line 5999 "));
    }
    #[test]
    fn the_file_has_it_all_once_and_the_last_one_stays() {
        let folder = std::env::temp_dir().join(format!("woke-log-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        for run in ["one", "two"] {
            let log = Log::new(Arc::new(|_| {}));
            log.write(&format!("{run} early"));
            log.keep(folder.clone(), "app", format!("run {run}"));
            log.write(&format!("{run} late"));
            drop(log);
            let read = || std::fs::read_to_string(folder.join("app.txt")).unwrap_or_default();
            for _ in 0..200 { if read().contains(&format!("{run} late")) { break } std::thread::sleep(std::time::Duration::from_millis(5)) }
            let all = read();
            assert!(all.starts_with(&format!("run {run}\n[")) && all.matches("early").count() == 1 && all.matches("late").count() == 1, "{all}");
        }
        assert!(std::fs::read_to_string(folder.join("app-before.txt")).unwrap().contains("one late"));
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
