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

/// How far a line goes, the farthest first. Said where the line is made, and kept with it.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Goes {
    Anywhere,
    /// The file, a report, the app's windows and tabs on this PC: no tab on another device.
    ThisPc,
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
    /// Those that go as far as this.
    fn text(&self, to: Goes) -> String { self.lines.iter().filter(|l| l.0 <= to).map(|l| l.1.as_str()).collect() }
}
/// Prints one line for whoever started the app.
type Prints = Box<dyn Fn(&str) + Send + Sync>;
/// What the console gets of a line: the app's own, without the part that only the file needs.
fn printed(words: &str, goes: Goes) -> Option<&str> {
    if goes != Goes::Anywhere { return None }
    words.strip_prefix("info [app] ").or_else(|| ["warn [app] ", "error [app] "].iter().any(|t| words.starts_with(t)).then_some(words))
}
pub struct Log { history: Mutex<History>, say: Hears, file: Mutex<Option<Sender<String>>>, console: Mutex<Option<Prints>> }
impl Log {
    pub fn new(say: Hears) -> Log { Log { history: Mutex::default(), say, file: Mutex::default(), console: Mutex::default() } }
    /// From here on the app's own lines are printed too, each once, with those said so far first.
    /// Never a key, nor what is typed outside the game. `out` may not write to this log.
    pub fn print(&self, out: impl Fn(&str) + Send + Sync + 'static) {
        // Held through both, so no line is missed or printed twice.
        let history = self.history.lock().unwrap_or_else(|e| e.into_inner());
        for (goes, line) in &history.lines {
            if let Some(words) = line.split_once("] ").and_then(|l| printed(l.1.trim_end_matches('\n'), *goes)) { out(words) }
        }
        *self.console.lock().unwrap_or_else(|e| e.into_inner()) = Some(Box::new(out));
    }
    /// From here on it's in a file too, with what was said so far. The last
    /// one is kept beside it as `<name>-before.txt`. Nothing waits for the disk.
    pub fn keep(&self, folder: PathBuf, name: &str, first: String) {
        let (now, before) = (folder.join(format!("{name}.txt")), folder.join(format!("{name}-before.txt")));
        let (tx, lines) = channel::<String>();
        // Held through both, so no line is missed or in it twice.
        let history = self.history.lock().unwrap_or_else(|e| e.into_inner());
        let _ = tx.send(format!("{first}\n{}", history.text(Goes::ThisPc)));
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
    /// A key pressed in the game or the overlay, with "Log keys" on.
    pub fn key(&self, words: &str) { self.add(words, Goes::ThisPc) }
    pub fn write(&self, words: &str) { self.add(words, Goes::Anywhere) }
    fn add(&self, words: &str, goes: Goes) {
        let line = format!("[{}] {words}\n", time::clock());
        {
            let mut all = self.history.lock().unwrap_or_else(|e| e.into_inner());
            all.size += line.len();
            all.lines.push_back((goes, line.clone()));
            if all.size > MOST { while all.size > MOST / 2 && all.lines.len() > 1 { all.size -= all.lines.pop_front().map_or(0, |l| l.1.len()) } }
            if goes <= Goes::ThisPc && let Some(f) = &*self.file.lock().unwrap_or_else(|e| e.into_inner()) { let _ = f.send(line.clone()); }
            if let Some(words) = printed(words, goes) && let Some(out) = &*self.console.lock().unwrap_or_else(|e| e.into_inner()) { out(words) }
        }
        (self.say)(&line, goes);
    }
    /// For a page that has just connected. `to`: ScreenOnly for the app's own window, ThisPc for a browser tab here, Anywhere for one on another device.
    pub fn so_far(&self, to: Goes) -> String { entry(&self.history.lock().unwrap_or_else(|e| e.into_inner()).text(to)) }
    /// The newest lines, for the screen.
    pub fn last(&self, lines: usize) -> String { self.newest(lines, Goes::ScreenOnly) }
    /// The same for a report.
    pub fn to_send(&self, lines: usize) -> String { self.newest(lines, Goes::ThisPc) }
    fn newest(&self, lines: usize, to: Goes) -> String {
        let all = self.history.lock().unwrap_or_else(|e| e.into_inner()).text(to);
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
        let all = log.history.lock().unwrap().text(Goes::ScreenOnly);
        assert!(all.len() <= MOST && all.len() > MOST / 3 && all.starts_with('[') && all.ends_with('\n'));
        drop(all);
        assert!(log.last(2).split('\n').count() == 2 && log.last(1).contains("line 5999 "));
    }
    #[test]
    fn the_console_gets_the_apps_own_lines_once() {
        let printed = Arc::new(Mutex::new(vec![]));
        let log = Log::new(Arc::new(|_, _| {}));
        log.write("info [app] ready");
        log.key("info [app] key F5 down");
        let out = printed.clone();
        log.print(move |l| out.lock().unwrap().push(l.to_string()));
        log.write("info [app] not opened, this start calls no real site: https://a.example/[x] y");
        log.write("error [app] Start with Windows: no");
        // Keys, what is typed elsewhere, and what the pages and other parts write: not there.
        log.key("info [app] key F6 down");
        log.show("info [app] key A down");
        log.write("warn [copy] busy");
        assert_eq!(*printed.lock().unwrap(), ["ready", "not opened, this start calls no real site: https://a.example/[x] y", "error [app] Start with Windows: no"]);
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
    fn keys_in_the_game_stay_on_this_pc() {
        let folder = std::env::temp_dir().join(format!("woke-log-pc-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        let told = Arc::new(Mutex::new(vec![]));
        let hears = told.clone();
        let log = Log::new(Arc::new(move |_, goes| hears.lock().unwrap().push(goes)));
        log.key("info [app] key F5 down");
        log.keep(folder.clone(), "app", "run".into());
        log.key("info [app] key F6 down");
        log.write("info [app] a price");
        let read = || std::fs::read_to_string(folder.join("app.txt")).unwrap_or_default();
        for _ in 0..200 { if read().contains("a price") { break } std::thread::sleep(std::time::Duration::from_millis(5)) }
        for all in [read(), log.to_send(60), log.last(60), log.so_far(Goes::ThisPc), log.so_far(Goes::ScreenOnly)] { assert!(["F5", "F6", "a price"].iter().all(|w| all.contains(w)), "{all}") }
        let afar = log.so_far(Goes::Anywhere);
        assert!(afar.contains("a price") && !afar.contains("key"), "{afar}");
        assert_eq!(*told.lock().unwrap(), [Goes::ThisPc, Goes::ThisPc, Goes::Anywhere]);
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
