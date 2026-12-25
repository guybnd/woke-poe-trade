//! The builds folder: listing it, and every change to its files. Ported from
//! main/src/woke/pob-builds.ts. Nothing outside it is touched.
use crate::disk::{self, millis, resolve, said, said_to};
use crate::parse::{self, Summary};
use crate::text::json_num;
use serde::Serialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use woke_base::sync::Anyway;

const MAX_BUILDS: usize = 1000;
const MAX_DEPTH: usize = 4;
type Res<T> = Result<T, String>;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    /// With forward slashes.
    pub rel_path: String,
    pub name: String,
    pub folder: String,
    #[serde(serialize_with = "json_num")]
    pub mtime: f64,
    #[serde(flatten)]
    pub summary: Summary,
}
impl Entry {
    /// Of the answer to "pob-list".
    pub fn of(v: &serde_json::Value) -> Option<Entry> {
        let text = |k: &str| v[k].as_str().unwrap_or("").to_string();
        Some(Entry { rel_path: v["relPath"].as_str()?.into(), name: text("name"), folder: text("folder"), mtime: v["mtime"].as_f64().unwrap_or(0.), summary: Summary::of(v) })
    }
}

/// What was read of each file, good while its time stays the same.
pub type Seen = Mutex<HashMap<PathBuf, (f64, Summary)>>;

struct Found { full: PathBuf, rel: String, name: String, folder: String, mtime: f64 }

fn walk(dir: &Path, rel: &str, depth: usize, out: &mut Vec<Found>) -> std::io::Result<()> {
    if depth > MAX_DEPTH || out.len() >= MAX_BUILDS { return Ok(()) }
    let mut entries: Vec<_> = std::fs::read_dir(dir)?.flatten().collect();
    // Windows hands them over in order.
    if !cfg!(windows) { entries.sort_by_key(|e| e.file_name()) }
    for e in entries {
        if out.len() >= MAX_BUILDS { break }
        let Ok(kind) = e.file_type() else { continue };
        let name = e.file_name().to_string_lossy().into_owned();
        let below = if rel.is_empty() { name.clone() } else { format!("{rel}/{name}") };
        if kind.is_dir() {
            // An unreadable folder doesn't hide the other builds.
            let _ = walk(&e.path(), &below, depth + 1, out);
        } else if kind.is_file() && let Some(stem) = xml_stem(&name) && let Ok(t) = e.metadata().and_then(|m| m.modified()) {
            out.push(Found { full: e.path(), rel: below, name: stem.into(), folder: rel.into(), mtime: millis(t) });
        }
    }
    Ok(())
}
fn xml_stem(name: &str) -> Option<&str> {
    let at = name.len().checked_sub(4)?;
    name.get(at..).filter(|e| e.eq_ignore_ascii_case(".xml")).map(|_| &name[..at])
}

/// Every build under `root`. Only files that changed are read, several at once.
pub fn list(root: &Path, seen: &Seen) -> Res<Vec<Entry>> {
    let mut found = vec![];
    walk(root, "", 0, &mut found).map_err(|e| said(&e, "scandir", root))?;
    let known: Vec<Option<Summary>> = {
        let seen = seen.lock().anyway();
        found.iter().map(|f| seen.get(&f.full).filter(|(t, _)| *t == f.mtime).map(|(_, s)| s.clone())).collect()
    };
    let new: Vec<usize> = (0..found.len()).filter(|i| known[*i].is_none()).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let work = || {
        let mut out = vec![];
        while let Some(&i) = new.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
            if let Ok(xml) = disk::text(&found[i].full) { out.push((i, parse::summary(&xml))) }
        }
        out
    };
    let hands = std::thread::available_parallelism().map_or(1, |n| n.get()).min(8).min(new.len() / 4 + 1);
    let mut read: HashMap<usize, Summary> = std::thread::scope(|s| {
        let others: Vec<_> = (1..hands).map(|_| s.spawn(&work)).collect();
        let mut all = work();
        for o in others { all.extend(o.join().unwrap_or_default()) }
        all.into_iter().collect()
    });
    let mut seen = seen.lock().anyway();
    for (i, s) in &read { seen.insert(found[*i].full.clone(), (found[*i].mtime, s.clone())); }
    Ok(found.into_iter().zip(known).enumerate().filter_map(|(i, (f, known))| {
        Some(Entry { summary: known.or_else(|| read.remove(&i))?, rel_path: f.rel, name: f.name, folder: f.folder, mtime: f.mtime })
    }).collect())
}

/// A build's file: under the folder, and a .xml.
pub fn build(root: &Path, rel: Option<&str>) -> Res<PathBuf> {
    let rel = rel.filter(|r| !r.is_empty()).ok_or("Missing build path")?;
    let full = resolve(root, rel);
    if full == root || !full.starts_with(root) || !full.extension().is_some_and(|e| e.eq_ignore_ascii_case("xml")) { return Err("Build path is outside the builds folder".into()) }
    Ok(full)
}
pub fn rel(root: &Path, full: &Path) -> String {
    full.strip_prefix(root).unwrap_or(full).components().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/")
}

/// A name Windows takes: no trailing dots or spaces, none of its devices.
pub fn clean(name: &str) -> String {
    let spaced: String = name.chars().map(|c| if matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' | '\0'..='\x1f' | '\u{feff}') { ' ' } else { c }).collect();
    // Cut to 80 UTF-16 units; half a letter at the cut turns into U+FFFD, as today.
    let s = String::from_utf16_lossy(&spaced.split_whitespace().collect::<Vec<_>>().join(" ").encode_utf16().take(80).collect::<Vec<_>>());
    let s = s.trim_end_matches(['.', ' ']);
    let word = s.split('.').next().unwrap_or("").to_ascii_lowercase();
    let device = matches!(word.as_str(), "con" | "prn" | "aux" | "nul") || word.len() == 4 && (word.starts_with("com") || word.starts_with("lpt")) && word.as_bytes()[3].is_ascii_digit();
    if device { format!("{s}_") } else { s.into() }
}
fn same(a: &Path, b: &Path) -> bool { a == b || cfg!(windows) && a.to_string_lossy().to_lowercase() == b.to_string_lossy().to_lowercase() }

/// "Name.xml", else "Name (2).xml" and on.
fn free(folder: &Path, base: &str) -> PathBuf {
    let first = folder.join(format!("{base}.xml"));
    if !taken(&first) { return first }
    (2..).map(|i| folder.join(format!("{base} ({i}).xml"))).find(|p| !taken(p)).unwrap()
}
fn taken(p: &Path) -> bool { p.symlink_metadata().is_ok() }
fn stem(p: &Path) -> String { p.file_stem().unwrap_or_default().to_string_lossy().into_owned() }
fn rename(from: &Path, to: &Path) -> Res<()> { std::fs::rename(from, to).map_err(|e| said_to(&e, "rename", from, to)) }
fn make(dir: &Path) -> Res<()> { std::fs::create_dir_all(dir).map_err(|e| said(&e, "mkdir", dir)) }

/// A folder as typed ("3.30/Leveling"), and how deep it is.
fn folder(root: &Path, typed: Option<&str>) -> Res<(PathBuf, usize)> {
    let parts: Vec<String> = typed.unwrap_or("").split(['/', '\\']).map(clean).filter(|p| !p.is_empty()).collect();
    if parts.len() > MAX_DEPTH { return Err("That folder is too deep for the build list".into()) }
    let full = parts.iter().fold(root.to_path_buf(), |p, part| p.join(part));
    Ok((full, parts.len()))
}

pub fn renamed(root: &Path, from: &Path, name: Option<&str>) -> Res<String> {
    let base = name.map(|n| clean(xml_stem(n).unwrap_or(n))).filter(|n| !n.is_empty()).ok_or("Type a name")?;
    let (dir, file) = (from.parent().unwrap_or(root), format!("{base}.xml"));
    let was = from.file_name().unwrap_or_default().to_string_lossy();
    if was == file { return Ok(rel(root, from)) }
    // Only its case: Windows sees the same file, so it's renamed in place.
    let to = if was.to_lowercase() == file.to_lowercase() { dir.join(file) } else { free(dir, &base) };
    rename(from, &to)?;
    Ok(rel(root, &to))
}
pub fn moved(root: &Path, from: &Path, to: Option<&str>) -> Res<String> {
    let (dir, _) = folder(root, to)?;
    if same(&dir, from.parent().unwrap_or(root)) { return Ok(rel(root, from)) }
    make(&dir)?;
    let to = free(&dir, &stem(from));
    rename(from, &to)?;
    Ok(rel(root, &to))
}
pub fn copied(root: &Path, from: &Path) -> Res<String> {
    let to = free(from.parent().unwrap_or(root), &format!("{} (copy)", stem(from)));
    std::fs::copy(from, &to).map_err(|e| said_to(&e, "copyfile", from, &to))?;
    Ok(rel(root, &to))
}
pub fn imported(root: &Path, xml: &str, name: Option<&str>) -> Res<String> {
    let s = parse::summary(xml);
    let who = if s.ascend_class_name.is_empty() { &s.class_name } else { &s.ascend_class_name };
    let own = [s.main_skill.as_str(), who].into_iter().filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" ");
    let base = Some(clean(name.filter(|n| !n.is_empty()).unwrap_or(&own))).filter(|b| !b.is_empty()).unwrap_or("Imported build".into());
    let dir = root.join("Imported");
    make(&dir)?;
    let to = free(&dir, &base);
    new_file(&to, xml)?;
    Ok(rel(root, &to))
}
/// Never over a file that's there.
pub fn new_file(to: &Path, xml: &str) -> Res<()> {
    use std::io::Write;
    if let Some(dir) = to.parent() { make(dir)? }
    std::fs::File::create_new(to).and_then(|mut f| f.write_all(xml.as_bytes())).map_err(|e| said(&e, "open", to))
}

const STEP: &str = ".woke-move-";

/// A whole folder to another place: never into itself, over one that's there,
/// or deeper than the list reads. Says where it went, as the disk names it.
pub fn moved_folder(root: &Path, from: Option<&str>, to: Option<&str>) -> Res<String> {
    let ((from, _), (to, depth)) = (folder(root, from)?, folder(root, to)?);
    if from == root || to == root { return Err("Not a folder name".into()) }
    let done = Ok(rel(root, &to));
    if from == to { return done }
    if to.starts_with(&from) || cfg!(windows) && !same(&from, &to) && to.ancestors().any(|a| same(a, &from)) { return Err("A folder can't go inside itself".into()) }
    // One that's only in the list has no files yet.
    if !from.is_dir() { return done }
    if depth + deepest(&from) > MAX_DEPTH { return Err("That folder would be too deep for the build list".into()) }
    if same(&from, &to) {
        // The disk sees both names as one: through a free name.
        let mut step = from.clone().into_os_string();
        step.push(format!("{STEP}{}", woke_base::time::now_ms()));
        let step = PathBuf::from(step);
        rename(&from, &step)?;
        if let Err(e) = rename(&step, &to) {
            let _ = std::fs::rename(&step, &from);
            return Err(e);
        }
    } else {
        if to.exists() { return Err(format!("There's already a folder \"{}\" there", to.file_name().unwrap_or_default().to_string_lossy())) }
        make(to.parent().unwrap_or(root))?;
        rename(&from, &to)?;
    }
    done
}
fn folders(dir: &Path) -> impl Iterator<Item = PathBuf> { std::fs::read_dir(dir).into_iter().flatten().flatten().filter(|e| e.file_type().is_ok_and(|t| t.is_dir())).map(|e| e.path()) }
fn deepest(dir: &Path) -> usize { folders(dir).map(|d| 1 + deepest(&d)).max().unwrap_or(0) }

/// A folder the app stopped in the middle of renaming gets its name back, when
/// that is free.
pub fn recover(dir: &Path, depth: usize) {
    for full in folders(dir) {
        let name = full.file_name().unwrap_or_default().to_string_lossy().into_owned();
        match name.rsplit_once(STEP).filter(|(was, at)| !was.is_empty() && !at.is_empty() && at.bytes().all(|b| b.is_ascii_digit())) {
            Some((was, _)) if !dir.join(was).exists() => { let _ = std::fs::rename(&full, dir.join(was)); }
            Some(_) => eprintln!("left \"{}\" as it is: its name is taken", full.display()),
            None if depth < MAX_DEPTH => recover(&full, depth + 1),
            None => {}
        }
    }
}
