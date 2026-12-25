//! Data files read where they lie on the disk: what isn't being looked at costs
//! no memory of the app's own. The app never changes these files while it runs:
//! an update ends it first, and newer data goes into a folder of its own.
use memmap2::Mmap;
use serde::de::DeserializeOwned;
use serde_json::value::RawValue;
use std::collections::HashMap;
use std::fs::File;
use std::ops::{Deref, Range};
use std::path::Path;
use std::io;

/// A file's text.
pub struct FileText(Held);
enum Held {
    /// Its bytes were found to be text when it was opened.
    File(Mmap),
    Own(Box<str>),
}
impl FileText {
    pub fn open(path: &Path) -> io::Result<FileText> {
        let file = File::open(path)?;
        // Nothing writes to it while it's open here (see above). An empty one can't be mapped.
        let Ok(bytes) = (unsafe { Mmap::map(&file) }) else {
            return Ok(std::fs::read_to_string(path)?.into());
        };
        std::str::from_utf8(&bytes).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        Ok(FileText(Held::File(bytes)))
    }
}
impl From<String> for FileText {
    fn from(text: String) -> FileText {
        FileText(Held::Own(text.into()))
    }
}
impl Deref for FileText {
    type Target = str;
    fn deref(&self) -> &str {
        match &self.0 {
            // Checked in `open`, and the bytes stay.
            Held::File(bytes) => unsafe { std::str::from_utf8_unchecked(bytes) },
            Held::Own(text) => text,
        }
    }
}

/// A JSON file of things by name. Each is read when it's asked for.
pub struct Records {
    text: FileText,
    at: HashMap<Box<str>, Range<usize>>,
}
impl Records {
    /// `inside`: the key they are under, or none when the file is them.
    pub fn open(path: &Path, inside: Option<&str>) -> io::Result<Records> {
        let text = FileText::open(path)?;
        let at = {
            let start = text.as_ptr() as usize;
            let whole = match inside {
                Some(key) => serde_json::from_str::<HashMap<String, &RawValue>>(&text)?.get(key).map_or("{}", |v| v.get()),
                None => &*text,
            };
            let place = |v: &str| { let from = v.as_ptr() as usize - start; from..from + v.len() };
            serde_json::from_str::<HashMap<String, &RawValue>>(whole)?.into_iter().map(|(k, v)| (k.into(), place(v.get()))).collect()
        };
        Ok(Records { text, at })
    }
    pub fn has(&self, name: &str) -> bool {
        self.at.contains_key(name)
    }
    pub fn get<T: DeserializeOwned>(&self, name: &str) -> Option<T> {
        serde_json::from_str(&self.text[self.at.get(name)?.clone()]).ok()
    }
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.at.keys().map(|k| &**k)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    /// Each of them as the whole file read at once has it.
    #[test]
    fn records_are_what_the_file_has() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public/data");
        for (file, inside) in [("tips/gems.json", None), ("poe2/item-text.json", Some("gems")), ("poe2/gem-levels.json", Some("gems"))] {
            let path = data.join(file);
            let all: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
            let want = inside.map_or(&all, |k| &all[k]).as_object().unwrap();
            let read = Records::open(&path, inside).unwrap();
            assert!(want.len() > 300 && read.names().count() == want.len(), "{file}");
            for (name, v) in want { assert_eq!(read.get::<Value>(name).as_ref(), Some(v), "{file} {name}") }
            assert!(!read.has("Nothing") && read.get::<Value>("Nothing").is_none());
        }
        assert!(Records::open(&data.join("nothing.json"), None).is_err());
    }
    #[test]
    fn a_file_that_is_no_text() {
        let dir = std::env::temp_dir().join(format!("woke-file-text-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let of = |bytes: &[u8]| { let p = dir.join("a"); std::fs::write(&p, bytes).unwrap(); FileText::open(&p).map(|t| t.to_string()) };
        assert_eq!(of(b"").unwrap(), "");
        assert_eq!(of("Mjölner".as_bytes()).unwrap(), "Mjölner");
        assert!(of(&[0xff, 0xfe]).is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
