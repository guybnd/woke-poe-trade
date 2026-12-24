//! The app's log, as Settings › Debug and Report an issue show it. It lasts as
//! long as the app does. Ported from main/src/RemoteLogger.ts.
use crate::{event, time};
use std::collections::VecDeque;
use serde_json::json;
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::sync::mpsc::{Sender, channel};

const MOST: usize = 256 * 1024;
/// A log file past this starts anew.
const FILE_MOST: usize = 8 << 20;

/// How far a line goes. Said where the line is made, and kept with it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Goes {
    Anywhere,
    /// Only to the app's own windows on this PC: no file, no report, no browser tab.
    ScreenOnly,
}
/// Hears each new line, with its time and line end.
pub type Hears = Arc<dyn Fn(&str, Goes) + Send + Sync>;
/// Lines as a page's message.
pub fn entry(lines: &str) -> String { event("MAIN->CLIENT::log-entry", json!({ "message": lines })) }

#[derive(Default)]
struct History { lines: VecDeque<(Goes, String)>, size: usize }
impl History {
    fn text(&self, all: bool) -> String { self.lines.iter().filter(|l| all || l.0 == Goes::Anywhere).map(|l| l.1.as_str()).collect() }
}
pub struct Log { history: Mutex<History>, say: Hears, file: Mutex<Option<Sender<String>>> }
impl Log {
    pub fn new(say: Hears) -> Log { Log { history: Mutex::default(), say, file: Mutex::default() } }
    /// From here on it's in a file too, with what was said so far. The last
    /// one is kept beside it as `<name>-before.txt`. Nothing waits for the disk.
    pub fn keep(&self, folder: PathBuf, name: &str, first: String) {
        let (now, before) = (folder.join(format!("{name}.txt")), folder.join(format!("{name}-before.txt")));
        let (tx, lines) = channel::<String>();
        // Held through both, so no line is missed or in it twice.
        let history = self.history.lock().unwrap_or_else(|e| e.into_inner());
        let _ = tx.send(format!("{first}\n{}", history.text(false)));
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
    /// For Settings › Debug and the lines over the game, nowhere else: what the player
    /// types outside the game, while they have "Log keys" on.
    pub fn show(&self, words: &str) { self.add(&format!("outside the game: {words}"), Goes::ScreenOnly) }
    pub fn write(&self, words: &str) { self.add(words, Goes::Anywhere) }
    fn add(&self, words: &str, goes: Goes) {
        let line = format!("[{}] {words}\n", time::clock());
        {
            let mut all = self.history.lock().unwrap_or_else(|e| e.into_inner());
            all.size += line.len();
            all.lines.push_back((goes, line.clone()));
            if all.size > MOST { while all.size > MOST / 2 && all.lines.len() > 1 { all.size -= all.lines.pop_front().map_or(0, |l| l.1.len()) } }
            if goes == Goes::Anywhere && let Some(f) = &*self.file.lock().unwrap_or_else(|e| e.into_inner()) { let _ = f.send(line.clone()); }
        }
        (self.say)(&line, goes);
    }
    /// For a page that has just connected. `to`: Anywhere for a browser tab, ScreenOnly for the app's own window.
    pub fn so_far(&self, to: Goes) -> String { entry(&self.history.lock().unwrap_or_else(|e| e.into_inner()).text(to == Goes::ScreenOnly)) }
    /// The newest lines, for the screen.
    pub fn last(&self, lines: usize) -> String { self.newest(lines, true) }
    /// The same for a report.
    pub fn to_send(&self, lines: usize) -> String { self.newest(lines, false) }
    fn newest(&self, lines: usize, all: bool) -> String {
        let all = self.history.lock().unwrap_or_else(|e| e.into_inner()).text(all);
        let list: Vec<&str> = all.trim_end().split('\n').collect();
        list[list.len().saturating_sub(lines)..].join("\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_older_half_goes_from_a_line_start() {
        let log = Log::new(Arc::new(|_, _| {}));
        for i in 0..6000 { log.write(&format!("line {i} {}", "é".repeat(20))) }
        let all = log.history.lock().unwrap().text(true);
        assert!(all.len() <= MOST && all.len() > MOST / 3 && all.starts_with('[') && all.ends_with('\n'));
        drop(all);
        assert!(log.last(2).split('\n').count() == 2 && log.last(1).contains("line 5999 "));
    }
    #[test]
    fn keys_of_other_programs_stay_on_the_screen() {
        let folder = std::env::temp_dir().join(format!("woke-log-keys-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        let told = Arc::new(Mutex::new(vec![]));
        let hears = told.clone();
        let log = Log::new(Arc::new(move |l, goes| hears.lock().unwrap().push((l.contains("key C"), goes))));
        log.show("key A down");
        log.keep(folder.clone(), "app", "run".into());
        log.show("key B down");
        log.write("info [app] key C down");
        let read = || std::fs::read_to_string(folder.join("app.txt")).unwrap_or_default();
        for _ in 0..200 { if read().contains("key C") { break } std::thread::sleep(std::time::Duration::from_millis(5)) }
        for all in [read(), log.to_send(60)] { assert!(all.contains("key C") && !all.contains("key A") && !all.contains("key B"), "{all}") }
        assert!(log.last(60).contains("key A") && log.last(60).contains("key B") && log.so_far(Goes::ScreenOnly).contains("key B"));
        // A browser tab that connects.
        let tab = log.so_far(Goes::Anywhere);
        assert!(tab.contains("key C") && !tab.contains("key A") && !tab.contains("key B") && !tab.contains("outside"), "{tab}");
        // What the starter and the tabs go by, line by line.
        assert_eq!(*told.lock().unwrap(), [(false, Goes::ScreenOnly), (false, Goes::ScreenOnly), (true, Goes::Anywhere)]);
        // Words that only look like one go everywhere, and a line can't pass for another.
        log.write("outside the game: a player's own words");
        assert!(log.to_send(1).contains("own words"));
        std::fs::remove_dir_all(&folder).unwrap();
    }
    #[test]
    fn the_file_has_it_all_once_and_the_last_one_stays() {
        let folder = std::env::temp_dir().join(format!("woke-log-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        for run in ["one", "two"] {
            let log = Log::new(Arc::new(|_, _| {}));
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
