//! Where the login is kept over a restart: `login.bin`, encrypted for this
//! Windows user, and the browser's own folder. Both are where the app has
//! always had them, so a login made before this crate is this one's too.
use std::ffi::OsString;
use std::io::{Error, ErrorKind, Result};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Whether something is gone for sure: `Disk::gone`.
pub type Gone<'a> = &'a dyn Fn(&Path) -> Result<()>;

/// How the file is encrypted: Windows' own way, or a test's stand-in.
#[derive(Clone, Copy)]
pub struct Cipher {
    pub save: fn(&Path, &str) -> Result<()>,
    pub load: fn(&Path) -> Option<String>,
    pub forget: fn(&Path) -> Result<()>,
    /// Empties the browser's folder, its windows closed first, and holds back
    /// new ones until it has asked whether the folder is gone. Ok with words:
    /// it is, and files of it that something holds were put aside.
    pub wipe: fn(&Path, Gone) -> Result<Option<String>>,
    /// Whether an earlier sign-out put any aside.
    pub has_asides: fn(&Path) -> bool,
    pub clear_asides: fn(&Path) -> Result<()>,
}

/// The file system, or a test's that fails as it is told to.
#[derive(Clone, Copy)]
pub struct Files {
    pub write: fn(&Path, &[u8]) -> Result<()>,
    pub remove: fn(&Path) -> Result<()>,
    /// Ok: something is there.
    pub look: fn(&Path) -> Result<()>,
    /// The names in a folder.
    pub list: fn(&Path) -> Result<Vec<OsString>>,
}
pub const FILES: Files = Files {
    write: |p, b| std::fs::write(p, b),
    remove: |p| std::fs::remove_file(p),
    look: |p| std::fs::symlink_metadata(p).map(drop),
    list: |p| std::fs::read_dir(p)?.map(|e| e.map(|e| e.file_name())).collect(),
};

pub struct Disk { kept: PathBuf, cipher: Cipher, files: Files }

impl Disk {
    /// `kept`: the app's own folder, as the app resolved it.
    pub fn new(kept: PathBuf, cipher: Cipher) -> Disk { Disk::on(kept, cipher, FILES) }
    pub fn on(kept: PathBuf, cipher: Cipher, files: Files) -> Disk { Disk { kept, cipher, files } }
    pub fn login(&self) -> PathBuf { self.kept.join("login.bin") }
    /// The sign-in window's and the trade window's: one login in both.
    pub fn browser(&self) -> PathBuf { self.kept.join("web") }
    /// There only while a sign-out isn't finished: one cut short is finished at the next start.
    fn note(&self) -> PathBuf { self.kept.join("sign-out-unfinished") }

    pub fn load(&self) -> Option<String> { (self.cipher.load)(&self.login()) }
    pub fn has_file(&self) -> bool { self.login().is_file() }
    pub fn save(&self, secret: &str) -> Result<()> { (self.cipher.save)(&self.login(), secret) }

    /// Ok only when it is gone for sure. "Not found" alone doesn't say so:
    /// Windows also answers that for a folder on the way that is a file, or a
    /// drive or share that isn't there. So the folder it was in has to be read
    /// and not have it, or be gone itself in the same way.
    pub fn gone(&self, path: &Path) -> Result<()> {
        match (self.files.look)(path) {
            Ok(()) => return Err(Error::other("it is still there")),
            Err(e) if e.kind() != ErrorKind::NotFound => return Err(e),
            Err(_) => {}
        }
        let (Some(dir), Some(name)) = (path.parent(), path.file_name()) else { return Err(Error::other("its drive isn't there")) };
        match (self.files.list)(dir) {
            Ok(names) if names.iter().any(|n| n.eq_ignore_ascii_case(name)) => Err(Error::other("it is still there")),
            Ok(_) => Ok(()),
            Err(e) if e.kind() == ErrorKind::NotFound => self.gone(dir),
            Err(e) => Err(e),
        }
    }
    /// Removes until all of it is gone for sure, whatever the removal itself
    /// answers. Another program that looks at a file (a virus scanner) keeps
    /// it there for a moment: that is waited for, half a second at most.
    fn remove(&self, paths: &[PathBuf], how: impl Fn() -> Result<()>) -> Result<()> {
        for last in [false, false, false, false, false, true] {
            let tried = how();
            match paths.iter().try_for_each(|p| self.gone(p)) {
                Ok(()) => break,
                Err(left) if last => return Err(tried.err().unwrap_or(left)),
                Err(_) => std::thread::sleep(Duration::from_millis(100)),
            }
        }
        Ok(())
    }

    pub fn is_unfinished(&self) -> bool { (self.files.look)(&self.note()).is_ok() }
    pub fn begin_forgetting(&self) -> Result<()> {
        // Nothing kept, nothing to finish later.
        (self.files.write)(&self.note(), b"").or_else(|e| self.gone(&self.kept).map_err(|_| e))
    }
    pub fn end_forgetting(&self) -> Result<()> { self.remove(&[self.note()], || (self.files.remove)(&self.note())) }
    pub fn forget(&self) -> Result<()> {
        let file = self.login();
        // Also what a save cut short left behind.
        self.remove(&[file.clone(), file.with_extension("new")], || (self.cipher.forget)(&file))
    }
    pub fn has_asides(&self) -> bool { (self.cipher.has_asides)(&self.browser()) }
    pub fn clear_asides(&self) -> Result<()> { (self.cipher.clear_asides)(&self.browser()) }
    pub fn wipe(&self) -> Result<Option<String>> { (self.cipher.wipe)(&self.browser(), &|p| self.gone(p)) }
}
