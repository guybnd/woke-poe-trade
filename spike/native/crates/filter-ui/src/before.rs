//! What lay in the game's folder before we wrote over it. The first time a filter
//! of ours takes a file's place, and each time someone else wrote the file since,
//! what it held is kept in the app's own folder first, and can be put back.
//!
//! In `filters-before/` of the app's folder, a folder for each game, which taking over today's
//! settings again leaves alone (it moves `loot/` aside): the copies, by a name you can
//! read, and `index.json` with what they are. The copy and the index are on the disk before
//! the file changes: without them nothing is written.
use crate::store::{self, Disk, now};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard};
use woke_loot::files;

const INDEX: &str = "index.json";
/// The first is never dropped; of what came after, the newest ones stay.
const NEWEST: usize = 5;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Copy { /** Its name in our folder. */ file: String, mark: String, /** When it was kept, in ms since 1970. */ pub at: f64 }
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Kept {
    path: PathBuf,
    /// What we wrote last, and what we wrote before that: a swap that failed or a crash leaves either.
    ours: Vec<String>,
    copies: Vec<Copy>,
    /// You put one back: the file is yours until you save again.
    back: bool,
    /// Your first save there failed: what is in the file was never ours.
    never: bool,
}
type Index = BTreeMap<String, Kept>;
/// One of them, to show and to put back.
#[derive(Debug, Clone, PartialEq)]
pub struct Before { pub path: PathBuf, pub at: f64, file: String }
impl Before { pub fn name(&self) -> String { self.path.file_name().unwrap_or_default().to_string_lossy().into_owned() } }

/// All writes into the game's folder, one at a time, with the last place in line that
/// landed in each file: an older one never lands on a newer.
static LINE: Mutex<Option<HashMap<String, u64>>> = Mutex::new(None);
fn line() -> MutexGuard<'static, Option<HashMap<String, u64>>> { LINE.lock().unwrap_or_else(|e| e.into_inner()) }
/// A place in line, taken on the thread that knows the order, and whether you asked for the
/// write: one that comes by itself stays off a file you put back.
#[derive(Debug, Clone, Copy)]
pub struct Place { at: u64, yours: bool }
pub fn place(yours: bool) -> Place { static GIVEN: AtomicU64 = AtomicU64::new(1); Place { at: GIVEN.fetch_add(1, Ordering::Relaxed), yours } }

/// A file by its path, in one spelling.
pub(crate) fn key(path: &Path) -> String { let s = path.to_string_lossy(); if cfg!(windows) { s.replace('/', "\\").to_lowercase() } else { s.into_owned() } }
/// FNV-1a and the length: told apart, not proven.
fn mark(bytes: &[u8]) -> String {
    let h = bytes.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ *b as u64).wrapping_mul(0x100_0000_01b3));
    format!("{h:016x}-{}", bytes.len())
}
pub fn dir(disk: &Disk) -> PathBuf { disk.kept().join("filters-before").join(disk.dir.file_name().unwrap_or_default()) }
/// Looked at without a place in line: nothing waits and nothing changes.
fn read(disk: &Disk) -> io::Result<Index> { index_in(std::fs::read(dir(disk).join(INDEX))) }
fn index_in(text: io::Result<Vec<u8>>) -> io::Result<Index> {
    match text { Ok(t) => Ok(serde_json::from_slice(&t)?), Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Index::new()), Err(e) => Err(e) }
}
/// The same with the line held, to write it next.
fn read_to_write(disk: &Disk) -> io::Result<Index> {
    let at = dir(disk).join(INDEX);
    match index_in(files::bytes(&at)) {
        // Set aside, never written over. The copies stay where they are.
        Err(e) if e.get_ref().is_some_and(|e| e.is::<serde_json::Error>()) || e.kind() == io::ErrorKind::InvalidData => std::fs::rename(&at, dir(disk).join(format!("index-broken-{}.json", now()))).map(|()| Index::new()),
        done => done,
    }
}
/// On the disk before anything after it: the game's folder may lie on another one.
fn put_through(path: &Path, bytes: &[u8]) -> io::Result<()> {
    files::put(path, bytes)?;
    std::fs::OpenOptions::new().write(true).open(path)?.sync_all()
}
fn write(disk: &Disk, index: &Index) -> io::Result<()> { put_through(&dir(disk).join(INDEX), serde_json::to_string(index)?.as_bytes()) }

/// What is there now, unless it's ours, goes into a copy. Tells the copies let go for it, never `needed`, and whether one was made.
fn keep(disk: &Disk, k: &mut Kept, held: Option<&[u8]>, needed: Option<&str>) -> io::Result<(Vec<Copy>, bool)> {
    let Some(held) = held.filter(|h| !h.is_empty()) else { return Ok((vec![], false)) };
    let m = mark(held);
    if k.ours.contains(&m) || k.copies.iter().any(|c| c.mark == m && files::bytes(&dir(disk).join(&c.file)).is_ok_and(|b| b == held)) { return Ok((vec![], false)) }
    let dir = dir(disk);
    std::fs::create_dir_all(&dir)?;
    let at = now();
    let stem = k.path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    // Two folders may hold files of one name.
    let file = (0..).map(|n| format!("{stem} {}{}.filter", at as u64, if n == 0 { String::new() } else { format!("-{n}") })).find(|f| !dir.join(f).exists()).unwrap();
    put_through(&dir.join(&file), held)?;
    k.copies.push(Copy { file, mark: m, at });
    let old = 1..k.copies.len().saturating_sub(NEWEST).max(1);
    let gone: Vec<Copy> = k.copies[old].iter().filter(|c| Some(c.file.as_str()) != needed).cloned().collect();
    k.copies.retain(|c| !gone.contains(c));
    Ok((gone, true))
}
fn there(e: io::Error) -> io::Error { io::Error::new(e.kind(), format!("what is in the file now couldn't be kept first: {e}")) }
/// Swaps `bytes` in at `path`, with what is there kept first. `back`: the copy they are from; else we made them.
/// `last` runs once the copy is safe, right before the file changes.
fn swap(disk: &Disk, path: &Path, bytes: &[u8], mut index: Index, back: Option<&str>, last: impl FnOnce()) -> io::Result<(bool, bool)> {
    woke_home::allow("a filter to write", path);
    let held = match files::bytes(path) { Ok(b) => Some(b), Err(e) if e.kind() == io::ErrorKind::NotFound => None, Err(e) => return Err(there(e)) };
    let ours = back.is_none();
    let (never, waited) = index.get(&key(path)).map_or((true, false), |k| (k.never, k.back));
    let k = index.entry(key(path)).or_default();
    k.path = path.into();
    let (gone, kept) = keep(disk, k, held.as_deref(), back).map_err(there)?;
    let was = held.as_deref().map(mark).filter(|m| k.ours.contains(m));
    k.ours = was.into_iter().chain(ours.then(|| mark(bytes))).collect();
    (k.back, k.never) = (!ours, false);
    std::fs::create_dir_all(dir(disk))?;
    write(disk, &index).map_err(there)?;
    last();
    if let Err(e) = files::put(path, bytes) {
        // The file is what it was, and so is whose it is.
        if let Some(k) = index.get_mut(&key(path)) { (k.back, k.never) = (waited, never) }
        let _ = write(disk, &index);
        return Err(e);
    }
    // Last: nothing names them, and the file has what it should.
    for c in gone { let _ = std::fs::remove_file(dir(disk).join(c.file)); }
    Ok((held.is_none(), kept))
}

/// What a write did: the file is new, and what it took the place of was kept.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Wrote { pub new: bool, pub kept: bool, /** A newer one was there already, and stays. */ pub late: bool, /** Nothing was written: the file waits for a save of yours. */ pub waits: bool }
/// Writes a filter of ours into the game's folder. `first` runs with the copy safe, before the file changes, and not for a write that came too late.
pub(crate) fn put(disk: &Disk, path: &Path, text: &str, place: Place, first: impl FnOnce()) -> io::Result<Wrote> {
    if text.is_empty() { return Err(io::Error::new(io::ErrorKind::InvalidInput, "Nothing to write")) }
    let mut l = line();
    let done = l.get_or_insert_default();
    if done.get(&key(path)).is_some_and(|d| *d > place.at) { return Ok(Wrote { late: true, ..Wrote::default() }) }
    let index = read_to_write(disk).map_err(there)?;
    if !place.yours && waits(&index, path, files::bytes).map_err(there)?.is_some() { return Ok(Wrote { waits: true, ..Wrote::default() }) }
    let (new, kept) = swap(disk, path, text.as_bytes(), index, None, first)?;
    done.insert(key(path), place.at);
    Ok(Wrote { new, kept, ..Wrote::default() })
}
/// Puts a copy back where it was, as it was to the byte. What is there now is kept too, unless it's ours: Save makes that again.
pub fn put_back(disk: &Disk, b: &Before, place: Place) -> io::Result<()> {
    let mut l = line();
    let done = l.get_or_insert_default();
    woke_home::allow("the filter to put back", &b.path);
    if !b.path.parent().is_some_and(Path::is_dir) { return Err(io::Error::new(io::ErrorKind::NotFound, "its folder is gone")) }
    let bytes = files::bytes(&dir(disk).join(&b.file))?;
    let index = read_to_write(disk)?;
    let known = index.get(&key(&b.path)).and_then(|k| Some(k.copies.iter().find(|c| c.file == b.file)?.mark.clone()));
    if known.as_ref() != Some(&mark(&bytes)) { return Err(io::Error::new(io::ErrorKind::InvalidData, "the copy was changed or damaged")) }
    swap(disk, &b.path, &bytes, index, Some(&b.file), || ())?;
    store::unhold_at(&b.path);
    done.insert(key(&b.path), place.at);
    Ok(())
}
/// The copies there are, newest first.
pub fn list(disk: &Disk) -> Vec<Before> {
    let mut out: Vec<Before> = read(disk).unwrap_or_default().into_values().flat_map(|k| {
        let path = k.path;
        k.copies.into_iter().map(move |c| Before { path: path.clone(), at: c.at, file: c.file })
    }).collect();
    out.sort_by(|a, b| b.at.total_cmp(&a.at));
    out
}
/// Why nothing goes into a file by itself until you save.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Waits {
    /// We never wrote it, whatever today's app or a try in the app's own folder saved.
    Never,
    /// You put a copy back.
    PutBack,
    /// Another program wrote it since we did.
    Changed,
}
pub fn waits_for_save(disk: &Disk, name: &str) -> Option<Waits> {
    if !disk.in_game() { return None }
    // What can't be read now is read again before anything is written.
    waits(&read(disk).ok()?, &disk.filters().join(name), |p| std::fs::read(p)).ok()?
}
/// The one rule for it. By what the file holds, never its time; one that is gone has nothing to lose.
fn waits(index: &Index, path: &Path, bytes: impl FnOnce(&Path) -> io::Result<Vec<u8>>) -> io::Result<Option<Waits>> {
    let Some(k) = index.get(&key(path)).filter(|k| !k.never) else { return Ok(Some(Waits::Never)) };
    if k.back { return Ok(Some(Waits::PutBack)) }
    match bytes(path) {
        Ok(b) => Ok((!k.ours.contains(&mark(&b))).then_some(Waits::Changed)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::write_filter;
    use woke_loot::tuning::Game;
    const NAME: &str = "Mine (woke).filter";
    struct Stand { dir: PathBuf, disk: Disk }
    impl Stand {
        /// A stand-in for the game's folder, with this in the file of ours.
        fn new(name: &str, game: Game, held: &[u8]) -> Stand {
            let dir = std::env::temp_dir().join(format!("woke-before-{name}-{game:?}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(dir.join("game")).unwrap();
            if !held.is_empty() { std::fs::write(dir.join("game").join(NAME), held).unwrap() }
            Stand { disk: Disk::for_game(&dir, game, dir.join("game")), dir }
        }
        fn path(&self) -> PathBuf { self.dir.join("game").join(NAME) }
        fn file(&self) -> Vec<u8> { std::fs::read(self.path()).unwrap() }
        fn save(&self, text: &str) -> Wrote { write_filter(&self.disk, NAME, text, None, place(true)).unwrap() }
        fn copies(&self) -> Vec<Vec<u8>> { list(&self.disk).iter().map(|b| std::fs::read(dir(&self.disk).join(&b.file)).unwrap()).collect() }
    }
    impl Drop for Stand { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.dir); } }
    fn both(f: impl Fn(Game)) { for g in [Game::Poe1, Game::Poe2] { f(g) } }

    #[test]
    fn yours_is_kept_once_and_goes_back_to_the_byte() {
        both(|g| {
            // Not even text.
            let yours = b"\xff\xfeShow\r\n\0 my own";
            let s = Stand::new("once", g, yours);
            assert_eq!(s.save("one"), Wrote { new: false, kept: true, ..Wrote::default() });
            assert_eq!(s.save("two"), Wrote::default());
            assert_eq!((s.file(), s.copies()), (b"two".to_vec(), vec![yours.to_vec()]));
            assert_eq!(waits_for_save(&s.disk, NAME), None);
            put_back(&s.disk, &list(&s.disk)[0], place(true)).unwrap();
            assert_eq!(s.file(), yours);
            assert_eq!(waits_for_save(&s.disk, NAME), Some(Waits::PutBack));
            // The next save: it has its copy already.
            assert_eq!(s.save("three"), Wrote::default());
            assert_eq!((s.file(), s.copies()), (b"three".to_vec(), vec![yours.to_vec()]));
            assert_eq!(waits_for_save(&s.disk, NAME), None);
            // Nothing of ours is left in the game's folder but the filter.
            assert_eq!(std::fs::read_dir(s.dir.join("game")).unwrap().count(), 1);
        });
    }
    #[test]
    fn a_new_file_has_nothing_to_keep() {
        both(|g| {
            let s = Stand::new("new", g, b"");
            assert_eq!(s.save("one"), Wrote { new: true, ..Wrote::default() });
            assert_eq!(s.save("two"), Wrote::default());
            assert!(list(&s.disk).is_empty());
        });
    }
    #[test]
    fn what_someone_else_wrote_since_is_kept_too() {
        let s = Stand::new("since", Game::Poe1, b"yours");
        s.save("one");
        for i in 0..9 {
            std::fs::write(s.path(), format!("other {i}")).unwrap();
            assert!(s.save(&format!("ours {i}")).kept);
        }
        let mut c = s.copies();
        c.sort();
        // The first stays whatever comes.
        assert_eq!(c, [&b"other 4"[..], b"other 5", b"other 6", b"other 7", b"other 8", b"yours"]);
        assert_eq!(std::fs::read_dir(dir(&s.disk)).unwrap().count(), 7);
        // One wrote what we would have: still not ours.
        let s = Stand::new("same", Game::Poe1, b"one");
        assert!(s.save("one").kept);
    }
    #[test]
    fn what_another_program_wrote_waits_for_your_save() {
        both(|g| {
            let s = Stand::new("theirs", g, b"yours");
            let prices = |t: &str| write_filter(&s.disk, NAME, t, None, place(false)).unwrap();
            let why = || waits_for_save(&s.disk, NAME);
            assert!(prices("zero").waits && s.file() == b"yours" && why() == Some(Waits::Never));
            s.save("one");
            // Our own writes, the same again, and only a new time on the file.
            for t in ["two", "two"] { assert!(!prices(t).waits && s.file() == b"two" && why().is_none()) }
            std::fs::write(s.path(), "two").unwrap();
            std::fs::File::options().write(true).open(s.path()).unwrap().set_modified(std::time::UNIX_EPOCH).unwrap();
            assert!(why().is_none() && !prices("three").waits);
            // Whole, cut off while it's written, or only just begun.
            for theirs in [&b"\xff\xfeShow\r\n\0 theirs"[..], b"thr", b""] {
                std::fs::write(s.path(), theirs).unwrap();
                for t in ["four", "five"] { assert!(prices(t).waits && s.file() == theirs && why() == Some(Waits::Changed)) }
                // Your own save goes over it, with a copy of what there was.
                assert_eq!(s.save("mine").kept, !theirs.is_empty());
                assert!(theirs.is_empty() || s.copies().contains(&theirs.to_vec()));
                assert!(why().is_none() && !prices("six").waits && s.file() == b"six");
            }
            // A save of yours that fails doesn't make it ours.
            std::fs::write(s.path(), "theirs").unwrap();
            let tmp = s.dir.join("game").join(format!("{NAME}.tmp"));
            std::fs::create_dir(&tmp).unwrap();
            assert!(write_filter(&s.disk, NAME, "mine", None, place(true)).is_err());
            std::fs::remove_dir(&tmp).unwrap();
            assert!(why() == Some(Waits::Changed) && prices("seven").waits && s.file() == b"theirs");
            // Put back by you is that, whoever writes it after.
            put_back(&s.disk, &list(&s.disk)[0], place(true)).unwrap();
            std::fs::write(s.path(), "theirs again").unwrap();
            assert!(why() == Some(Waits::PutBack) && prices("eight").waits);
            // Gone, there is nothing to go over.
            s.save("mine");
            std::fs::remove_file(s.path()).unwrap();
            assert!(why().is_none() && !prices("nine").waits && s.file() == b"nine");
        });
    }
    #[test]
    fn a_file_that_cant_be_read_stays() {
        both(|g| {
            let s = Stand::new("unread", g, b"yours");
            s.save("one");
            std::fs::remove_file(s.path()).unwrap();
            // Stands for any: there, and no bytes to be had.
            std::fs::create_dir(s.path()).unwrap();
            for yours in [false, true] { assert!(write_filter(&s.disk, NAME, "two", None, place(yours)).unwrap_err().to_string().contains("couldn't be kept first")) }
            assert!(s.path().is_dir());
        });
    }
    #[test]
    fn no_copy_no_write() {
        let s = Stand::new("no-copy", Game::Poe2, b"yours");
        std::fs::create_dir_all(dir(&s.disk).parent().unwrap()).unwrap();
        std::fs::write(dir(&s.disk), "in the way").unwrap();
        let e = store::write_with(&s.disk, NAME, "one", None, place(true), || panic!("a sound was written")).unwrap_err();
        assert!(e.to_string().contains("couldn't be kept first"), "{e}");
        assert_eq!(s.file(), b"yours");
    }
    #[test]
    fn a_swap_that_fails_leaves_yours_and_its_copy() {
        let s = Stand::new("swap", Game::Poe1, b"yours");
        // Where the new one is written before it's swapped in.
        let tmp = s.dir.join("game").join(format!("{NAME}.tmp"));
        std::fs::create_dir(&tmp).unwrap();
        assert!(write_filter(&s.disk, NAME, "one", None, place(true)).is_err());
        // Never replaced, so still not ours to keep up.
        assert_eq!(waits_for_save(&s.disk, NAME), Some(Waits::Never));
        assert_eq!((s.file(), s.copies()), (b"yours".to_vec(), vec![b"yours".to_vec()]));
        std::fs::remove_dir(&tmp).unwrap();
        // Cut off while the new one was being written: what is left of it does no harm.
        std::fs::write(&tmp, "on").unwrap();
        assert_eq!(s.save("one"), Wrote::default());
        assert_eq!((s.file(), s.copies().len(), tmp.exists()), (b"one".to_vec(), 1, false));
        // The next one failed after its mark was written: the file is still known as ours.
        std::fs::create_dir(&tmp).unwrap();
        for t in ["two", "three"] { assert!(write_filter(&s.disk, NAME, t, None, place(true)).is_err()) }
        std::fs::remove_dir(&tmp).unwrap();
        assert!(!s.save("four").kept);
    }
    #[test]
    fn the_copy_going_back_is_never_let_go() {
        let s = Stand::new("needed", Game::Poe1, b"yours");
        s.save("one");
        let other = |t: &str| { std::fs::write(s.path(), t).unwrap(); };
        for i in 0..5 { other(&format!("other {i}")); s.save(&format!("ours {i}")); }
        // Six copies, and what is there now would be the seventh.
        other("other 5");
        let all = list(&s.disk);
        let b = all.iter().find(|b| std::fs::read(dir(&s.disk).join(&b.file)).unwrap() == b"other 0").unwrap();
        let tmp = s.dir.join("game").join(format!("{NAME}.tmp"));
        std::fs::create_dir(&tmp).unwrap();
        assert!(put_back(&s.disk, b, place(true)).is_err());
        assert_eq!((waits_for_save(&s.disk, NAME), s.file()), (Some(Waits::Changed), b"other 5".to_vec()));
        assert!(s.copies().contains(&b"other 0".to_vec()) && s.copies().contains(&b"other 5".to_vec()) && s.copies().contains(&b"yours".to_vec()));
        std::fs::remove_dir(&tmp).unwrap();
        put_back(&s.disk, b, place(true)).unwrap();
        assert_eq!(s.file(), b"other 0");
        // By itself nothing goes over it, whoever tries.
        let w = write_filter(&s.disk, NAME, "prices", None, place(false)).unwrap();
        assert!(w.waits && s.file() == b"other 0");
        s.save("mine");
        assert!(!write_filter(&s.disk, NAME, "prices", None, place(false)).unwrap().waits);
        assert_eq!(s.file(), b"prices");
    }
    #[test]
    fn a_broken_index_loses_nothing() {
        let s = Stand::new("broken", Game::Poe1, b"yours");
        s.save("one");
        std::fs::write(dir(&s.disk).join(INDEX), "{\"cut").unwrap();
        // Only looked at, it stays as it is. Unknown again, so what is there is kept.
        assert!(list(&s.disk).is_empty() && dir(&s.disk).join(INDEX).exists());
        assert!(s.save("two").kept);
        let files: Vec<String> = std::fs::read_dir(dir(&s.disk)).unwrap().map(|f| f.unwrap().file_name().into_string().unwrap()).collect();
        assert_eq!((files.len(), files.iter().filter(|f| f.starts_with("index-broken")).count()), (4, 1), "{files:?}");
    }
    #[test]
    fn a_damaged_copy_stays_out() {
        let s = Stand::new("damaged", Game::Poe1, b"yours");
        s.save("one");
        let b = list(&s.disk).remove(0);
        std::fs::write(dir(&s.disk).join(&b.file), "x").unwrap();
        assert!(put_back(&s.disk, &b, place(true)).is_err());
        assert_eq!(s.file(), b"one");
    }
    #[test]
    fn a_late_write_never_lands() {
        let s = Stand::new("late", Game::Poe1, b"yours");
        let (a, b) = (place(true), place(true));
        write_filter(&s.disk, NAME, "new", None, b).unwrap();
        assert!(store::write_with(&s.disk, NAME, "old", None, a, || panic!("a sound was written")).unwrap().late);
        assert_eq!(s.file(), b"new");
    }
    #[test]
    fn saved_in_the_apps_own_folder_is_not_saved_in_the_games() {
        both(|g| {
            let s = Stand::new("own", g, b"yours");
            assert_eq!(waits_for_save(&s.disk, NAME), Some(Waits::Never));
            write_filter(&Disk::new(&s.dir, g), NAME, "a try", None, place(true)).unwrap();
            assert_eq!((waits_for_save(&s.disk, NAME), s.file()), (Some(Waits::Never), b"yours".to_vec()));
            s.save("one");
            assert_eq!(waits_for_save(&s.disk, NAME), None);
        });
    }
}
