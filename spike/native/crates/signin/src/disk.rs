//! Where the login is kept over a restart: `login.bin`, encrypted for this
//! Windows user, and the browser's own folder. Both are where the app has
//! always had them, so a login made before this crate is this one's too.
use std::io::{ErrorKind, Result};
use std::path::{Path, PathBuf};

/// How the file is encrypted: Windows' own way, or a test's stand-in.
#[derive(Clone, Copy)]
pub struct Cipher {
    pub save: fn(&Path, &str) -> Result<()>,
    pub load: fn(&Path) -> Option<String>,
    pub forget: fn(&Path) -> Result<()>,
    /// Empties the browser's folder, its windows closed first.
    pub wipe: fn(&Path) -> Result<()>,
}

pub struct Disk { kept: PathBuf, cipher: Cipher }

impl Disk {
    /// `kept`: the app's own folder, as the app resolved it.
    pub fn new(kept: PathBuf, cipher: Cipher) -> Disk { Disk { kept, cipher } }
    pub fn login(&self) -> PathBuf { self.kept.join("login.bin") }
    /// The sign-in window's and the trade window's: one login in both.
    pub fn browser(&self) -> PathBuf { self.kept.join("web") }
    /// There only while a sign-out isn't finished: one cut short is finished at the next start.
    fn note(&self) -> PathBuf { self.kept.join("sign-out-unfinished") }

    pub fn load(&self) -> Option<String> { (self.cipher.load)(&self.login()) }
    pub fn has_file(&self) -> bool { self.login().is_file() }
    pub fn save(&self, secret: &str) -> Result<()> { (self.cipher.save)(&self.login(), secret) }

    pub fn is_unfinished(&self) -> bool { self.note().exists() }
    pub fn begin_forgetting(&self) -> Result<()> {
        // Nothing kept, nothing to finish later.
        if self.kept.is_dir() { std::fs::write(self.note(), "") } else { Ok(()) }
    }
    pub fn end_forgetting(&self) -> Result<()> {
        match std::fs::remove_file(self.note()) { Err(e) if e.kind() != ErrorKind::NotFound => Err(e), _ => Ok(()) }
    }
    pub fn forget(&self) -> Result<()> { (self.cipher.forget)(&self.login()) }
    pub fn wipe(&self) -> Result<()> { (self.cipher.wipe)(&self.browser()) }
}
