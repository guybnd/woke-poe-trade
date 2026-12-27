//! What Node says when a file can't be read or written. Some of it reaches the
//! page and the app's log, so the words stay the same.
use std::io;
use std::path::Path;

/// Its code and its words; both empty for an error that has none here.
pub fn code(e: &io::Error) -> (&'static str, &'static str) {
    use io::ErrorKind::*;
    // As libuv names Windows' errors, which Rust sorts otherwise.
    #[cfg(windows)]
    match e.raw_os_error() {
        Some(1) => return ("EISDIR", "illegal operation on a directory"),
        Some(5) => return ("EPERM", "operation not permitted"),
        Some(32 | 33) => return ("EBUSY", "resource busy or locked"),
        _ => {}
    }
    // EPERM is 1 on every Unix; Rust gives it the kind of EACCES.
    #[cfg(unix)]
    if e.raw_os_error() == Some(1) {
        return ("EPERM", "operation not permitted");
    }
    match e.kind() {
        NotFound => ("ENOENT", "no such file or directory"),
        PermissionDenied => ("EACCES", "permission denied"),
        AlreadyExists => ("EEXIST", "file already exists"),
        IsADirectory => ("EISDIR", "illegal operation on a directory"),
        NotADirectory => ("ENOTDIR", "not a directory"),
        DirectoryNotEmpty => ("ENOTEMPTY", "directory not empty"),
        StorageFull => ("ENOSPC", "no space left on device"),
        ReadOnlyFilesystem => ("EROFS", "read-only file system"),
        ResourceBusy => ("EBUSY", "resource busy or locked"),
        InvalidFilename => ("ENAMETOOLONG", "name too long"),
        _ => ("", ""),
    }
}

/// "EACCES: permission denied, open '/a/b.json'". `path` as Node names it: not
/// at all once the file is open.
pub fn said(e: &io::Error, call: &str, path: Option<&Path>, to: Option<&Path>) -> String {
    let (code, text) = code(e);
    let mut out = if code.is_empty() { format!("{e}, {call}") } else { format!("{code}: {text}, {call}") };
    if let Some(p) = path {
        out.push_str(&format!(" '{}'", p.display()));
    }
    if let Some(p) = to {
        out.push_str(&format!(" -> '{}'", p.display()));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn words() {
        let no = io::Error::from(io::ErrorKind::NotFound);
        assert_eq!(said(&no, "open", Some(Path::new("/a/b.json")), None), "ENOENT: no such file or directory, open '/a/b.json'");
        assert_eq!(said(&no, "rename", Some(Path::new("/a")), Some(Path::new("/b"))), "ENOENT: no such file or directory, rename '/a' -> '/b'");
        assert_eq!(said(&io::Error::other("odd"), "read", None, None), "odd, read");
    }
}
