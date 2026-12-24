//! How the native app reaches a player's PC and stays there: setup, updates,
//! going back a version, Microsoft's web view, and crash reports. One app for
//! PoE 1 and PoE 2. README.md has the folders, the rules and the wiring.
//!
//! Everything but `win` runs in tests on any PC.
pub mod fetch;
pub mod guard;
pub mod identity;
pub mod layout;
pub mod pack;
pub mod report;
pub mod rules;
pub mod runtime;
pub mod update;
#[cfg(windows)]
pub mod win;

use std::path::Path;

/// "1.330.47": three numbers, as every release has.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Version(pub [u32; 3]);
impl Version {
    pub fn read(s: &str) -> Option<Version> {
        let mut parts = s.split('.').map(|p| p.parse::<u32>().ok().filter(|n| n.to_string() == p));
        let v = Version([parts.next()??, parts.next()??, parts.next()??]);
        parts.next().is_none().then_some(v)
    }
}
impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "{}.{}.{}", self.0[0], self.0[1], self.0[2]) }
}
impl serde::Serialize for Version {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> { s.collect_str(self) }
}
impl<'de> serde::Deserialize<'de> for Version {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = <std::borrow::Cow<'de, str>>::deserialize(d)?;
        Version::read(&s).ok_or_else(|| serde::de::Error::custom("not a version"))
    }
}

pub(crate) fn said(what: &str, at: &Path, e: std::io::Error) -> String { format!("{what} {}: {e}", at.display()) }

/// Again for a moment: antivirus or an indexer often has a new file open.
pub(crate) fn patient<T>(mut f: impl FnMut() -> std::io::Result<T>) -> std::io::Result<T> {
    for ms in [50, 100, 200, 400, 800, 1500] {
        match f() {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => std::thread::sleep(std::time::Duration::from_millis(ms)),
            r => return r,
        }
    }
    f()
}

/// Whole or not at all, also through a power cut.
pub(crate) fn write_whole(file: &Path, bytes: &[u8]) -> Result<(), String> {
    use std::io::Write;
    let half = file.with_extension("half");
    let put = || { let mut f = std::fs::File::create(&half)?; f.write_all(bytes)?; f.sync_all() };
    patient(put).map_err(|e| said("Couldn't write", &half, e))?;
    patient(|| std::fs::rename(&half, file)).map_err(|e| said("Couldn't save", file, e))
}

pub fn now_ms() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn versions() {
        let v = |s| Version::read(s);
        assert!(v("1.330.9") < v("1.330.10") && v("1.330.10") < v("1.400.0"));
        for bad in ["", "1.2", "1.2.3.4", "v1.2.3", "1.2.x", "01.2.3", "1.2.+3", "1..3", "../1.2.3", "1.2.99999999999"] { assert_eq!(v(bad), None, "{bad}") }
        assert_eq!(v("1.330.47").unwrap().to_string(), "1.330.47");
    }
}
