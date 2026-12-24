//! The app's log, as Settings › Debug and Report an issue show it. It lasts as
//! long as the app does. Ported from main/src/RemoteLogger.ts.
use crate::{Say, event, time};
use serde_json::json;
use std::sync::Mutex;

const MOST: usize = 256 * 1024;

pub struct Log { history: Mutex<String>, say: Say }
impl Log {
    pub fn new(say: Say) -> Log { Log { history: Mutex::default(), say } }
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
}
