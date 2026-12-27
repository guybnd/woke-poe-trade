//! The reader's own switches in the app's woke-app.json. Ported from
//! main/src/woke/app-prefs.ts; the file's other settings are left as they are.
use super::poe2::NON_UNIQUE;
use super::tabs::strings;
use crate::Events;
use crate::files::{Turns, read_strict, write_anyway};
use crate::json::lined;
use serde_json::{Map, Value, json};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, Weak};
use std::time::{Duration, Instant};
use woke_base::sync::Anyway;

#[derive(Clone, Debug)]
pub struct Values {
    pub experimental: bool,
    pub reader: bool,
    /// The player flipped it. Older files saved every key, so an off there is
    /// an old default.
    reader_chosen: bool,
    /// Signed in here, and not out again since.
    pub signed_in: bool,
    pub poe2: bool,
    pub exclude: Vec<Value>,
    exclude_chosen: bool,
}

impl Default for Values {
    fn default() -> Self {
        Values { experimental: false, reader: true, reader_chosen: false, signed_in: false, poe2: false, exclude: vec![NON_UNIQUE.into()], exclude_chosen: false }
    }
}

type Change = Box<dyn Fn(&mut Values) + Send>;

/// Another program has the file for a moment.
const WAITS: [u64; 3] = [20, 60, 120];
/// At the first read: nothing goes on before we know what the player chose.
const FIRST_WAITS: [u64; 8] = [20, 60, 120, 100, 250, 500, 1000, 1000];
/// What isn't saved yet is tried again with a later question, not at every one.
const AGAIN: Duration = Duration::from_secs(1);

#[derive(Default)]
struct State {
    now: Option<Values>,
    /// Changes made while the file couldn't be read: they go on top of it once
    /// it can, and the defaults in use till then never replace what it says.
    held: Option<Vec<Change>>,
    /// `now` isn't in the file yet: it couldn't be read or written.
    unsaved: bool,
    tried: Option<Instant>,
}

pub struct Prefs {
    file: PathBuf,
    state: Mutex<State>,
    /// Changes in the order they were asked for.
    turns: Turns,
    log: Mutex<Option<Weak<dyn Events>>>,
}

impl Prefs {
    pub fn new(kept: &Path) -> Self {
        Prefs { file: kept.join("apt-data/woke-app.json"), state: Mutex::default(), turns: Turns::default(), log: Mutex::default() }
    }

    /// Whose log hears of a file that can't be saved.
    pub fn log_to(&self, events: &Arc<dyn Events>) {
        *self.log.lock().anyway() = Some(Arc::downgrade(events));
    }

    pub fn get(&self) -> Values {
        let mut s = self.state.lock().anyway();
        self.loaded(&mut s);
        if s.tried.is_none_or(|at| at.elapsed() >= AGAIN) {
            self.catch_up(&mut s);
        }
        s.now.clone().expect("loaded")
    }

    /// Before quitting: what couldn't be saved is tried once more.
    pub fn finish(&self) {
        self.catch_up(&mut self.state.lock().anyway());
    }

    /// What was held back or not saved, now that the file may be free.
    fn catch_up(&self, s: &mut State) {
        if let Some(held) = &s.held {
            s.tried = Some(Instant::now());
            let Ok((mut v, old)) = self.read(&[]) else { return };
            held.iter().for_each(|c| c(&mut v));
            s.unsaved = old || !held.is_empty();
            (s.now, s.held) = (Some(v), None);
        }
        if s.unsaved {
            self.save(s);
        }
    }

    fn loaded<'a>(&self, s: &'a mut State) -> &'a mut Values {
        if s.now.is_none() {
            s.now = Some(match self.read(&FIRST_WAITS) {
                Ok((v, old)) => {
                    // Decided once: Net worth's window can join config.json from here on.
                    s.unsaved = old;
                    v
                }
                Err(e) => {
                    self.say(&format!("couldn't read woke-app.json: {e}"));
                    s.held = Some(vec![]);
                    s.tried = Some(Instant::now());
                    Values::default()
                }
            });
        }
        s.now.as_mut().expect("just read")
    }

    pub fn set(&self, change: impl Fn(&mut Values) + Send + 'static) {
        let _turn = self.turns.wait();
        let mut s = self.state.lock().anyway();
        change(self.loaded(&mut s));
        match &mut s.held {
            Some(held) => held.push(Box::new(change)),
            None => s.unsaved = true,
        }
        self.catch_up(&mut s);
    }

    fn say(&self, line: &str) {
        if let Some(e) = self.log.lock().anyway().as_ref().and_then(Weak::upgrade) {
            e.log(&format!("warn [app-prefs] {line}"));
        }
    }

    /// An off next to Net worth's window in config.json was a choice. None: it
    /// can't be told right now.
    fn off_on_purpose(&self) -> Option<bool> {
        match std::fs::read(self.file.with_file_name("config.json")) {
            Ok(b) => Some(super::WINDOW.is_match(&String::from_utf8_lossy(&b))),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Some(false),
            Err(_) => None,
        }
    }

    /// The file, tried again after each of these waits.
    fn patient(&self, waits: &[u64]) -> Result<Option<Value>, String> {
        let mut saved = read_strict(&self.file);
        for wait in waits {
            if saved.is_ok() {
                break;
            }
            std::thread::sleep(Duration::from_millis(*wait));
            saved = read_strict(&self.file);
        }
        saved
    }

    /// Whether it is a file from before `reader_chosen`, too.
    fn read(&self, waits: &[u64]) -> Result<(Values, bool), String> {
        let mut v = Values::default();
        let Some(saved) = self.patient(waits)?.filter(|s| !s.is_null()) else { return Ok((v, false)) };
        let on = |key: &str, or: bool| saved[key].as_bool().unwrap_or(or);
        v.experimental = on("experimental", false);
        v.poe2 = on("poe2StashSync", false);
        v.signed_in = on("stashSignedIn", false);
        v.reader = on("stashReader", true);
        v.reader_chosen = on("stashReaderChosen", false);
        v.exclude_chosen = on("poe2StashExcludeChosen", false);
        if saved["poe2StashExclude"].is_array() {
            v.exclude = strings(&saved["poe2StashExclude"]);
        }
        if !v.exclude_chosen {
            if !saved["poe2StashExcludeChosen"].is_boolean() && !v.exclude.is_empty() {
                v.exclude_chosen = true;
            } else {
                v.exclude = Values::default().exclude;
            }
        }
        let mut old = !saved["stashReaderChosen"].is_boolean();
        if old {
            // On was never the default before, and those players could be read already.
            v.signed_in = saved["stashReader"] == json!(true);
            let off = if saved["stashReader"] == json!(false) { self.off_on_purpose() } else { Some(false) };
            v.reader_chosen = v.signed_in || off != Some(false);
            // Off for this run, and asked again at the next start.
            old = off.is_some();
        }
        if !v.reader_chosen {
            v.reader = true;
        }
        Ok((v, old))
    }

    fn save(&self, s: &mut State) {
        let first = s.tried.is_none();
        match self.put(s.now.as_ref().expect("loaded")) {
            Ok(()) => (s.unsaved, s.tried) = (false, None),
            Err(e) => {
                s.tried = Some(Instant::now());
                if first {
                    self.say(&format!("couldn't save woke-app.json, trying again: {e}"));
                }
            }
        }
    }

    fn put(&self, v: &Values) -> Result<(), String> {
        let _file = woke_prefs_lock::hold();
        // The other settings in it are only known from the file.
        let mut all = match self.patient(&WAITS)? {
            Some(Value::Object(m)) => m,
            _ => Map::new(),
        };
        let mut put = |k: &str, v: Value| all.insert(k.to_string(), v);
        put("experimental", v.experimental.into());
        put("stashReader", v.reader.into());
        put("stashReaderChosen", v.reader_chosen.into());
        put("stashSignedIn", v.signed_in.into());
        put("poe2StashSync", v.poe2.into());
        put("poe2StashExclude", v.exclude.clone().into());
        put("poe2StashExcludeChosen", v.exclude_chosen.into());
        write_anyway(&self.file, &lined(&Value::Object(all), "  "))
    }
}

impl Values {
    pub fn set_reader(&mut self, on: bool) {
        (self.reader, self.reader_chosen) = (on, true);
    }
    pub fn set_exclude(&mut self, keys: Vec<Value>) {
        (self.exclude, self.exclude_chosen) = (keys, true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::write;

    /// The settings window writes the same file: neither loses the other's.
    #[test]
    fn two_writers_keep_each_others_settings() {
        let dir = std::env::temp_dir().join(format!("woke-prefs-{}", std::process::id()));
        let file = dir.join("apt-data/woke-app.json");
        write(&file, r#"{"stashReader":true,"stashReaderChosen":true,"theirs":-1}"#).unwrap();
        let ours = Prefs::new(&dir);
        std::thread::scope(|s| {
            s.spawn(|| {
                for i in 0..100 {
                    ours.set(move |v| v.poe2 = i % 2 == 0);
                    assert_eq!(read_strict(&file).unwrap().unwrap()["poe2StashSync"], json!(i % 2 == 0));
                }
            });
            s.spawn(|| {
                for i in 0..100 {
                    let held = woke_prefs_lock::hold();
                    let mut all = read_strict(&file).unwrap().unwrap();
                    all["theirs"] = json!(i);
                    write(&file, &lined(&all, "  ")).unwrap();
                    drop(held);
                    assert_eq!(read_strict(&file).unwrap().unwrap()["theirs"], json!(i));
                }
            });
        });
        let end = read_strict(&file).unwrap().unwrap();
        assert_eq!((&end["theirs"], &end["poe2StashSync"], &end["stashReader"]), (&json!(99), &json!(false), &json!(true)));
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn fresh(name: &str) -> (PathBuf, PathBuf) {
        let dir = std::env::temp_dir().join(format!("woke-prefs-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let file = dir.join("apt-data/woke-app.json");
        write(&file, r#"{"stashReader":true,"stashReaderChosen":true,"theirs":1}"#).unwrap();
        (dir, file)
    }

    /// A folder in the file's place can be neither read nor replaced.
    #[test]
    fn a_change_made_while_the_file_is_held_is_saved_later() {
        let (dir, file) = fresh("held");
        let said = Arc::new(Mutex::new(vec![]));
        struct Log(Arc<Mutex<Vec<String>>>);
        impl Events for Log {
            fn send(&self, _: &str, _: Value) {}
            fn log(&self, line: &str) {
                self.0.lock().unwrap().push(line.to_string());
            }
        }
        let log: Arc<dyn Events> = Arc::new(Log(said.clone()));
        let ours = Prefs::new(&dir);
        ours.log_to(&log);
        assert!(!ours.get().poe2);
        let aside = dir.join("aside");
        std::fs::rename(&file, &aside).unwrap();
        std::fs::create_dir(&file).unwrap();
        ours.set(|v| v.poe2 = true);
        ours.set(|v| v.experimental = true);
        assert!(ours.get().poe2);
        assert_eq!(said.lock().unwrap().len(), 1, "it is said, and once");
        std::fs::remove_dir(&file).unwrap();
        std::fs::rename(&aside, &file).unwrap();
        ours.finish();
        let end = read_strict(&file).unwrap().unwrap();
        assert_eq!((&end["poe2StashSync"], &end["experimental"], &end["theirs"]), (&json!(true), &json!(true), &json!(1)));
        assert_eq!(ours.state.lock().unwrap().tried, None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Another program has it open and lets nobody replace it.
    #[test]
    fn a_file_that_cannot_be_replaced_is_written_in_place() {
        let (dir, file) = fresh("place");
        let ours = Prefs::new(&dir);
        #[cfg(unix)]
        let _may = {
            use std::os::unix::fs::PermissionsExt;
            let folder = file.parent().unwrap().to_path_buf();
            let may = move |mode| std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(mode)).unwrap();
            may(0o555);
            may
        };
        #[cfg(windows)]
        let open = {
            use std::os::windows::fs::OpenOptionsExt;
            // Reading and writing shared, deleting not.
            std::fs::OpenOptions::new().read(true).share_mode(3).open(&file).unwrap()
        };
        ours.set(|v| v.poe2 = true);
        let end = read_strict(&file).unwrap().unwrap();
        #[cfg(unix)]
        _may(0o755);
        #[cfg(windows)]
        drop(open);
        assert_eq!((&end["poe2StashSync"], &end["theirs"]), (&json!(true), &json!(1)));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
