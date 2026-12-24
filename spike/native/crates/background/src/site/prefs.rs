//! The reader's own switches in the app's woke-app.json. Ported from
//! main/src/woke/app-prefs.ts; the file's other settings are left as they are.
use super::poe2::NON_UNIQUE;
use super::tabs::strings;
use crate::files::{read_strict, write};
use crate::json::lined;
use serde_json::{Map, Value, json};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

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

#[derive(Default)]
struct State {
    now: Option<Values>,
    /// Changes made while the file couldn't be read: they go on top of it once
    /// it can, and the defaults in use till then never replace what it says.
    held: Option<Vec<Change>>,
}

pub struct Prefs {
    file: PathBuf,
    state: Mutex<State>,
}

impl Prefs {
    pub fn new(kept: &Path) -> Self {
        Prefs { file: kept.join("apt-data/woke-app.json"), state: Mutex::default() }
    }

    pub fn get(&self) -> Values {
        self.loaded(&mut self.state.lock().unwrap()).clone()
    }

    fn loaded<'a>(&self, s: &'a mut State) -> &'a mut Values {
        if s.now.is_none() {
            s.now = Some(match self.read(&[20, 60, 120]) {
                Ok((v, old)) => {
                    // Decided once: Net worth's window can join config.json from here on.
                    if old {
                        self.save(&v);
                    }
                    v
                }
                Err(_) => {
                    s.held = Some(vec![]);
                    Values::default()
                }
            });
        }
        s.now.as_mut().expect("just read")
    }

    pub fn set(&self, change: impl Fn(&mut Values) + Send + 'static) {
        let mut s = self.state.lock().unwrap();
        change(self.loaded(&mut s));
        if let Some(held) = &mut s.held {
            held.push(Box::new(change));
            let Ok((mut v, _)) = self.read(&[]) else { return };
            held.iter().for_each(|c| c(&mut v));
            (s.now, s.held) = (Some(v), None);
        }
        self.save(s.now.as_ref().expect("loaded"));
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

    /// Whether it is a file from before `reader_chosen`, too.
    fn read(&self, waits: &[u64]) -> Result<(Values, bool), String> {
        let mut saved = read_strict(&self.file);
        for wait in waits {
            if saved.is_ok() {
                break;
            }
            std::thread::sleep(Duration::from_millis(*wait));
            saved = read_strict(&self.file);
        }
        let mut v = Values::default();
        let Some(saved) = saved?.filter(|s| !s.is_null()) else { return Ok((v, false)) };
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

    fn save(&self, v: &Values) {
        let _file = woke_prefs_lock::hold();
        let mut all = match read_strict(&self.file) {
            Ok(Some(Value::Object(m))) => m,
            Ok(_) => Map::new(),
            Err(_) => return,
        };
        let mut put = |k: &str, v: Value| all.insert(k.to_string(), v);
        put("experimental", v.experimental.into());
        put("stashReader", v.reader.into());
        put("stashReaderChosen", v.reader_chosen.into());
        put("stashSignedIn", v.signed_in.into());
        put("poe2StashSync", v.poe2.into());
        put("poe2StashExclude", v.exclude.clone().into());
        put("poe2StashExcludeChosen", v.exclude_chosen.into());
        let _ = write(&self.file, &lined(&Value::Object(all), "  "));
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
}
