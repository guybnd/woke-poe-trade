//! A file read with Node's words for what goes wrong: some reach the page and
//! the app's log.
use std::io;
use std::path::Path;
pub use woke_base::node::said;

/// A whole file, None when there is none.
pub fn read(file: &Path) -> Result<Option<Vec<u8>>, String> {
    let mut f = match std::fs::File::open(file) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        r => r.map_err(|e| said(&e, "open", Some(file), None))?,
    };
    let mut out = Vec::with_capacity(f.metadata().map_or(0, |m| m.len() as usize + 1));
    io::Read::read_to_end(&mut f, &mut out).map_err(|e| said(&e, "read", None, None))?;
    Ok(Some(out))
}
