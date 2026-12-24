//! Files and paths, with the errors today's page knows them by.
use std::io::{ErrorKind, Write};
use std::path::{Component, Path, PathBuf};
use std::time::SystemTime;
use woke_base::file::{How, LONG, beside, held, whole};
pub use woke_base::text::lossy;

/// As Node words it: the page looks for its code.
pub fn said(e: &std::io::Error, doing: &str, path: &Path) -> String {
    let what = match e.kind() {
        ErrorKind::NotFound => "ENOENT: no such file or directory",
        ErrorKind::AlreadyExists => "EEXIST: file already exists",
        _ if e.raw_os_error() == Some(32) => "EBUSY: resource busy or locked",
        ErrorKind::PermissionDenied => "EPERM: operation not permitted",
        _ => return format!("{e}, {doing} '{}'", path.display()),
    };
    format!("{what}, {doing} '{}'", path.display())
}

pub fn said_to(e: &std::io::Error, doing: &str, from: &Path, to: &Path) -> String { format!("{} -> '{}'", said(e, doing, from), to.display()) }

/// A path without its "." and "..", as written: links aren't followed.
pub fn resolve(base: &Path, more: &str) -> PathBuf {
    let whole = base.join(more);
    let whole = std::path::absolute(&whole).unwrap_or(whole);
    let mut out = PathBuf::new();
    for part in whole.components() {
        match part {
            Component::ParentDir => { out.pop(); }
            Component::CurDir => {}
            p => out.push(p),
        }
    }
    out
}

pub fn text(file: &Path) -> std::io::Result<String> { std::fs::read(file).map(lossy) }

pub fn millis(t: SystemTime) -> f64 {
    let d = t.duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default();
    d.as_secs() as f64 * 1e3 + d.subsec_nanos() as f64 / 1e6
}

/// Beside it, flushed, then swapped in, so PoB never reads half a file.
/// `in_place`: written over when a program holds it open for good.
pub fn write(file: &Path, data: &str, in_place: bool) -> Result<(), String> {
    let next = beside(file, &format!(".{}.tmp", std::process::id()));
    let swap = || -> std::io::Result<()> {
        if let Some(dir) = file.parent() { std::fs::create_dir_all(dir)? }
        whole(file, &How { beside: &next, waits: LONG, flush: true }, |f| f.write_all(data.as_bytes())).map_err(|e| e.1)
    };
    swap().or_else(|e| {
        if in_place && held(&e) { std::fs::write(file, data) } else { Err(e) }
    }).map_err(|e| said(&e, "open", file))
}
