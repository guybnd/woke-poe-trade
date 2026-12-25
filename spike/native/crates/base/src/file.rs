//! Files written whole or not at all: beside, then swapped in. A crash leaves
//! the old one, or the new.
use std::fs::File;
use std::io::{self, BufWriter, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

/// Where somebody waits for the answer, and where nobody does. In ms.
pub const SHORT: &[u64] = &[20, 60, 120];
pub const LONG: &[u64] = &[50, 150, 400, 1000];

/// Another program (antivirus, a sync tool, the game) has the file for a moment.
pub fn held(e: &io::Error) -> bool { e.kind() == ErrorKind::PermissionDenied || cfg!(windows) && matches!(e.raw_os_error(), Some(32 | 33)) }

/// Tried again after each wait while the file is held.
pub fn patient<T>(waits: &[u64], mut f: impl FnMut() -> io::Result<T>) -> io::Result<T> {
    for wait in waits {
        match f() { Err(e) if held(&e) => std::thread::sleep(Duration::from_millis(*wait)), done => return done }
    }
    f()
}

/// "a.json" and ".tmp" make "a.json.tmp".
pub fn beside(file: &Path, ending: &str) -> PathBuf {
    let mut name = file.as_os_str().to_owned();
    name.push(ending);
    name.into()
}
/// Where a damaged file goes, kept for the player: "a.json.broken-1798095966123".
pub fn broken(file: &Path) -> PathBuf { beside(file, &format!(".broken-{}", crate::time::now_ms())) }

/// The call that failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Call { Open, Write, Sync, Rename }

pub struct How<'a> {
    /// The file beside it, gone again when this fails.
    pub beside: &'a Path,
    pub waits: &'a [u64],
    /// On the disk before it is swapped in: a power cut leaves no empty file.
    pub flush: bool,
}
/// `each` writes the text: megabytes needn't be put together in memory first.
/// The folder must be there.
pub fn whole(file: &Path, how: &How, each: impl FnOnce(&mut BufWriter<File>) -> io::Result<()>) -> Result<(), (Call, io::Error)> {
    let at = |c: Call| move |e: io::Error| (c, e);
    let put = || {
        let mut f = BufWriter::with_capacity(1 << 16, File::create(how.beside).map_err(at(Call::Open))?);
        each(&mut f).and_then(|_| f.flush()).map_err(at(Call::Write))?;
        if how.flush { f.get_ref().sync_all().map_err(at(Call::Sync))? }
        // Windows moves no open file.
        drop(f);
        patient(how.waits, || std::fs::rename(how.beside, file)).map_err(at(Call::Rename))
    };
    put().inspect_err(|_| { let _ = std::fs::remove_file(how.beside); })
}

/// Files that were there and couldn't be read: `keep` and `cache` leave them alone until `read` works again.
static UNREAD: Mutex<Vec<PathBuf>> = Mutex::new(vec![]);

fn put(file: &Path, bytes: &[u8], flush: bool) -> io::Result<()> {
    if crate::lock(&UNREAD).iter().any(|f| f == file) { return Err(io::Error::other("not written over: what is in it couldn't be read")) }
    if let Some(dir) = file.parent() { std::fs::create_dir_all(dir)? }
    whole(file, &How { beside: &beside(file, ".tmp"), waits: SHORT, flush }, |f| f.write_all(bytes)).map_err(|e| e.1)
}
/// What the player would miss: on the disk when this returns. Makes the folder.
pub fn keep(file: &Path, bytes: &[u8]) -> io::Result<()> { put(file, bytes, true) }
/// What can be had again or hardly matters: not flushed, which costs a disk's turn each time.
pub fn cache(file: &Path, bytes: &[u8]) -> io::Result<()> { put(file, bytes, false) }

/// None only when there is no such file: whoever writes over one that couldn't
/// be read loses what is in it.
pub fn read(file: &Path) -> io::Result<Option<Vec<u8>>> {
    let read = match patient(SHORT, || std::fs::read(file)) { Err(e) if e.kind() == ErrorKind::NotFound => Ok(None), r => r.map(Some) };
    let mut unread = crate::lock(&UNREAD);
    unread.retain(|f| f != file);
    if read.is_err() { unread.push(file.into()) }
    read
}
/// The same, and what is in it. A damaged one, of which `parse` makes nothing, is put aside for the player: None.
pub fn strict<T>(file: &Path, parse: impl FnOnce(&[u8]) -> Option<T>) -> io::Result<Option<T>> {
    let Some(bytes) = read(file)? else { return Ok(None) };
    let what = parse(&bytes);
    if what.is_none() { std::fs::rename(file, broken(file)).inspect_err(|_| crate::lock(&UNREAD).push(file.into()))? }
    Ok(what)
}
/// What a store starts with: `file::load(&file, |b| serde_json::from_slice(b).ok())`. None: nothing kept
/// yet, or not to be read now. Then `keep` and `cache` don't write over it, so a store needs no care of its own.
pub fn load<T>(file: &Path, parse: impl FnOnce(&[u8]) -> Option<T>) -> Option<T> { strict(file, parse).ok().flatten() }

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("woke-base-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }
    fn names(d: &Path) -> Vec<String> {
        let mut all: Vec<String> = std::fs::read_dir(d).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
        all.sort();
        all
    }
    #[test]
    fn whole_and_nothing_left_beside() {
        let d = dir("whole");
        let f = d.join("sub/a.json");
        assert_eq!(read(&f).unwrap(), None);
        for (put, text) in [(keep as fn(&Path, &[u8]) -> io::Result<()>, "one"), (cache, "two")] {
            put(&f, text.as_bytes()).unwrap();
            assert_eq!(read(&f).unwrap().as_deref(), Some(text.as_bytes()));
        }
        assert_eq!(names(&d.join("sub")), ["a.json"]);
        std::fs::remove_dir_all(d).unwrap();
    }
    #[test]
    fn a_failed_write_leaves_the_old_one() {
        let d = dir("failed");
        let f = d.join("a.json");
        keep(&f, b"old").unwrap();
        let tmp = d.join("half");
        let how = How { beside: &tmp, waits: &[], flush: true };
        let (call, _) = whole(&f, &how, |w| { w.write_all(b"ne")?; Err(io::Error::other("cut")) }).unwrap_err();
        assert_eq!((call, read(&f).unwrap().unwrap()), (Call::Write, b"old".to_vec()));
        // A folder can't be written over, and isn't one that is missing.
        std::fs::create_dir(d.join("folder")).unwrap();
        assert_eq!(whole(&d.join("folder"), &how, |w| w.write_all(b"x")).unwrap_err().0, Call::Rename);
        assert_eq!(whole(&f, &How { beside: &d.join("none/half"), ..how }, |w| w.write_all(b"x")).unwrap_err().0, Call::Open);
        assert!(read(&d.join("folder")).is_err());
        assert_eq!(names(&d), ["a.json", "folder"]);
        std::fs::remove_dir_all(d).unwrap();
    }
    #[test]
    fn one_that_cannot_be_read_is_left_alone() {
        let d = dir("unread");
        let f = d.join("a.json");
        let text = |b: &[u8]| std::str::from_utf8(b).ok().filter(|t| t.starts_with('{')).map(String::from);
        assert_eq!(load(&f, text), None);
        keep(&f, b"{1}").unwrap();
        // A folder there can't be read, as a file that another program holds.
        let away = d.join("away");
        std::fs::rename(&f, &away).unwrap();
        std::fs::create_dir(&f).unwrap();
        assert_eq!(load(&f, text), None);
        std::fs::remove_dir(&f).unwrap();
        std::fs::rename(&away, &f).unwrap();
        assert!(keep(&f, b"{}").is_err() && cache(&f, b"{}").is_err());
        assert_eq!(load(&f, text).as_deref(), Some("{1}"));
        keep(&f, b"half").unwrap();
        assert_eq!((load(&f, text), f.exists()), (None, false));
        keep(&f, b"{2}").unwrap();
        let all = names(&d);
        assert!(all.len() == 2 && all[1].starts_with("a.json.broken-") && std::fs::read(d.join(&all[1])).unwrap() == b"half", "{all:?}");
        std::fs::remove_dir_all(d).unwrap();
    }
    #[test]
    fn waits_only_for_a_held_file() {
        let mut tries = 0;
        let held = || io::Error::from(ErrorKind::PermissionDenied);
        assert!(patient(&[0, 0], || { tries += 1; if tries < 3 { Err(held()) } else { Ok(()) } }).is_ok());
        assert!(patient(&[0, 0], || { tries += 1; Err::<(), _>(io::Error::from(ErrorKind::NotFound)) }).is_err());
        assert_eq!(tries, 4);
    }
}
