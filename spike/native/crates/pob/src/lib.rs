//! Path of Building's builds, for both games: what today's main process does
//! for the Builds tool, the passive tree and the character pages.
//!
//! `Pob::answer` takes the same ops with the same arguments and gives the same
//! data. It may block (files, a download), and may be called from any thread.
//! It sends no events. Nothing runs between calls: no thread, watch or timer.
//! See README.md for the ops by window.
mod disk;
mod folder;
pub mod gems;
pub mod in_use;
pub mod item;
pub mod launch;
pub mod model;
pub mod parse;
pub mod pasted;
mod share;
mod text;
mod timeless;
pub use folder::Entry;

use launch::{Desk, Flavour};
use woke_base::sync::Anyway;
use serde_json::{Value, json};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use woke_net::http::Transport;

pub use share::HOSTS;

pub struct Pob {
    poe2: bool,
    desk: Arc<dyn Desk>,
    http: Option<Arc<dyn Transport>>,
    /// PoB's own builds folder and when it was looked up.
    own: Mutex<Option<(Instant, PathBuf)>>,
    seen: folder::Seen,
    /// Folders already looked over for a move that was cut off.
    recovered: Mutex<HashSet<PathBuf>>,
    /// One change to the files at a time: a free name stays free.
    changing: Mutex<()>,
    timeless: timeless::Timeless,
}

const LIVE_MARK: &str = "Woke PoE Trade writes this file again on each read";

impl Pob {
    /// `http`: what downloads a link's build; it must take `HOSTS`.
    pub fn new(poe2: bool, desk: Arc<dyn Desk>, http: Option<Arc<dyn Transport>>) -> Pob {
        Pob { poe2, desk, http, own: Mutex::default(), seen: Mutex::default(), recovered: Mutex::default(), changing: Mutex::default(), timeless: Default::default() }
    }
    fn flavour(&self) -> &'static Flavour { if self.poe2 { &launch::POE2 } else { &launch::POE1 } }

    /// Where PoB keeps its builds. Finding PoB asks the registry, so it's
    /// looked up at most once a minute, or on each list.
    fn own_dir(&self, again: bool) -> PathBuf {
        let mut own = self.own.lock().anyway();
        if !again && let Some((at, dir)) = &*own && at.elapsed() < Duration::from_secs(60) { return dir.clone() }
        let dir = match launch::find(&*self.desk, self.flavour(), None) {
            Some(exe) => {
                let file = launch::settings(&*self.desk, self.flavour(), &exe);
                let beside = file.parent().unwrap_or(Path::new(""));
                // One that isn't whole counts from PoB's folder.
                match disk::text(&file).ok().and_then(|s| launch::save_path(&s)) { Some(set) if woke_made_up::may(&disk::resolve(beside, &set)) => disk::resolve(beside, &set), _ => beside.join("Builds") }
            }
            None => self.desk.documents().join(self.flavour().docs).join("Builds"),
        };
        *own = Some((Instant::now(), dir.clone()));
        dir
    }

    /// A build's file as it is, for who reads it here. `dir`: the player's own folder, "" for PoB's.
    pub fn xml(&self, dir: &str, rel: &str) -> Result<String, String> {
        let root = disk::resolve(&Some(text::trim(dir)).filter(|d| !d.is_empty() && woke_made_up::may(Path::new(d))).map_or_else(|| self.own_dir(false), PathBuf::from), "");
        let full = folder::build(&root, Some(rel))?;
        disk::text(&full).map_err(|e| disk::said(&e, "open", &full))
    }

    /// None: not one of these.
    pub fn answer(&self, op: &str, args: &Value) -> Option<Result<Value, String>> {
        op.starts_with("pob-").then(|| self.run(op, args)).and_then(Result::transpose)
    }

    fn run(&self, op: &str, args: &Value) -> Result<Option<Value>, String> {
        let word = |k: &str| args[k].as_str();
        let set = word("dir").map(text::trim).filter(|d| !d.is_empty() && woke_made_up::may(Path::new(d)));
        let dir = || set.map(PathBuf::from).unwrap_or_else(|| self.own_dir(op == "pob-list"));
        let root = || disk::resolve(&dir(), "");
        let build = || { let root = root(); folder::build(&root, word("relPath")).map(|full| (root, full)) };
        let went = |rel: String| Ok(Some(json!({ "relPath": rel })));
        let is_build = |xml: Option<&str>| xml.filter(|x| x.contains("<PathOfBuilding")).map(str::to_string).ok_or("That is not a Path of Building build".to_string());
        let changing = || self.changing.lock().anyway();
        match op {
            "pob-list" => {
                let dir = dir();
                let root = disk::resolve(&dir, "");
                if self.recovered.lock().anyway().insert(root.clone()) { let _one = changing(); folder::recover(&root, 0) }
                json(&json!({ "dir": dir.to_string_lossy(), "builds": folder::list(&root, &self.seen)? }))
            }
            "pob-read" => {
                let (_, full) = build()?;
                let xml = disk::text(&full).map_err(|e| disk::said(&e, "open", &full))?;
                json(&parse::details(&xml))
            }
            // As it is, for a feature that reads it itself.
            "pob-xml" => Ok(Some(self.xml(word("dir").unwrap_or(""), word("relPath").unwrap_or(""))?.into())),
            "pob-show" => { self.desk.show(&build()?.1); Ok(Some(Value::Null)) }
            "pob-open" => self.open(&build()?.1, args),
            "pob-import" => {
                let input = word("input").filter(|i| !text::trim(i).is_empty()).ok_or("Paste a build link (pobb.in, poe.ninja, maxroll…) or a PoB code")?;
                let xml = share::decode(&share::code(input, self.poe2, self.http.as_ref())?, self.poe2)?;
                let _one = changing();
                went(folder::imported(&root(), &xml, word("name"))?)
            }
            "pob-rename" => { let (root, from) = build()?; let _one = changing(); went(folder::renamed(&root, &from, word("name"))?) }
            "pob-move" => { let (root, from) = build()?; let _one = changing(); went(folder::moved(&root, &from, word("folder"))?) }
            "pob-duplicate" => { let (root, from) = build()?; let _one = changing(); went(folder::copied(&root, &from)?) }
            "pob-move-folder" => {
                let _one = changing();
                let to = folder::moved_folder(&root(), word("from"), word("to"))?;
                self.seen.lock().anyway().clear();
                Ok(Some(json!({ "to": to })))
            }
            "pob-delete" => {
                let (_, full) = build()?;
                let _one = changing();
                // Undo writes this back.
                let xml = disk::text(&full).map_err(|e| disk::said(&e, "open", &full))?;
                self.desk.trash(&full)?;
                self.seen.lock().anyway().remove(&full);
                Ok(Some(json!({ "xml": xml })))
            }
            "pob-restore" => {
                let (_, full) = build()?;
                let xml = is_build(word("xml"))?;
                let _one = changing();
                folder::new_file(&full, &xml)?;
                Ok(Some(Value::Null))
            }
            "pob-live-save" => self.live(&root(), is_build(word("xml"))?, word("name").unwrap_or("")).and_then(went),
            "pob-timeless" => {
                let exe = word("pobExe").map(|p| launch::unquoted(text::trim(p))).filter(|p| !p.is_empty() && woke_made_up::may(Path::new(p)));
                let beside = exe.and_then(|e| Path::new(e).parent()).map(Path::to_path_buf);
                let dirs: Vec<PathBuf> = beside.into_iter().chain(self.desk.programs().first().map(|p| p.join(launch::POE1.app))).collect();
                Ok(Some(self.timeless.answer(&dirs, args)))
            }
            _ => Ok(None),
        }
    }

    fn open(&self, full: &Path, args: &Value) -> Result<Option<Value>, String> {
        if !full.exists() { return Err(format!("There's no {} in the builds folder yet.", args["relPath"].as_str().unwrap_or(""))) }
        let set = args["pobExe"].as_str().map(text::trim).filter(|p| !p.is_empty());
        let Some(exe) = launch::find(&*self.desk, self.flavour(), set) else {
            self.desk.show(full);
            return Err(match set {
                Some(set) => format!("Path of Building isn't at {set}. Fix the path in this window's settings."),
                None => "Path of Building isn't installed, so the build file is shown in its folder. If PoB is somewhere unusual, set its path in this window's settings.".into(),
            });
        };
        launch::point_at(&launch::settings(&*self.desk, self.flavour(), &exe), self.flavour(), full)?;
        self.desk.start(&exe)?;
        Ok(Some(Value::Null))
    }

    /// Your character as a build, always in "Live": the only file written over,
    /// and only when this app wrote it.
    fn live(&self, root: &Path, xml: String, name: &str) -> Result<String, String> {
        let rel = live_path(name);
        let full = folder::build(root, Some(&rel))?;
        let _one = self.changing.lock().anyway();
        if disk::text(&full).is_ok_and(|was| !was.contains(LIVE_MARK)) { return Err(format!("{rel} isn't a file this app wrote, so it was left as it is.")) }
        let xml = if xml.contains("treeVersion=\"latest\"") { xml.replace("treeVersion=\"latest\"", &format!("treeVersion=\"{}\"", launch::latest_tree(&*self.desk, self.flavour()))) } else { xml };
        disk::write(&full, &xml, false)?;
        self.seen.lock().anyway().remove(&full);
        Ok(rel)
    }
}
/// Where in the builds folder your character of that name is kept.
pub fn live_path(name: &str) -> String {
    let safe: String = name.chars().flat_map(|c| if c.is_ascii_alphanumeric() || matches!(c, '_' | ' ' | '-') { vec![c] } else { vec!['_'; c.len_utf16()] }).collect();
    let safe: String = safe.trim().chars().take(60).collect();
    format!("Live/{}.xml", if safe.is_empty() { "character" } else { &safe })
}
/// PoB's text of one item, for the tests.
#[doc(hidden)]
pub fn item_text(text: &str, ranges: &[(f64, f64)]) -> impl serde::Serialize + use<> { item::read(text, ranges) }

fn json(v: &impl serde::Serialize) -> Result<Option<Value>, String> { serde_json::to_value(v).map(Some).map_err(|e| e.to_string()) }
