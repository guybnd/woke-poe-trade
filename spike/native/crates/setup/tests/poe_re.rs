//! poe.re's and poe2.re's own storage out of today's app, among that of other sites.
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use woke_setup::poe_re::{once, script};

const LOG: &str = "Local Storage/leveldb/000003.log";

struct Folder(PathBuf);
impl Folder {
    /// Today's folder (`today`) with these things of each site, and ours (`kept`) beside it.
    fn new(name: &str, all: &[(&str, &str, &str)]) -> Folder {
        let f = Folder(std::env::temp_dir().join(format!("woke-poe-re-{name}-{}", std::process::id())));
        let _ = std::fs::remove_dir_all(&f.0);
        std::fs::create_dir_all(f.today().join("Local Storage/leveldb")).unwrap();
        std::fs::create_dir_all(f.kept()).unwrap();
        let real = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/storage/poe1");
        // Chromium's own files, its log with ours after what it wrote.
        for n in ["CURRENT", "MANIFEST-000001"] { std::fs::copy(real.join(n), f.today().join("Local Storage/leveldb").join(n)).unwrap(); }
        let mut log = std::fs::read(real.join("000003.log")).unwrap();
        for (i, (site, key, value)) in all.iter().enumerate() { log.extend(record(1_000_000 + i as u64, site, key, value)) }
        assert!(log.len() < 32768, "one block");
        std::fs::write(f.today().join(LOG), log).unwrap();
        f
    }
    fn today(&self) -> PathBuf { self.0.join("today") }
    fn kept(&self) -> PathBuf { self.0.join("kept") }
    fn once(&self) -> String {
        let before = std::fs::read(self.today().join(LOG)).ok();
        let said = once(&self.kept(), || Some(self.today()));
        assert_eq!(std::fs::read(self.today().join(LOG)).ok(), before, "it is only read");
        assert!(!self.kept().join("poe-re-copy").exists(), "the copy is gone again");
        said.join("\n")
    }
    fn file(&self) -> Value { self.of("poe-re.json") }
    fn of(&self, file: &str) -> Value { serde_json::from_slice(&std::fs::read(self.kept().join(file)).unwrap()).unwrap() }
}
impl Drop for Folder { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }

/// One thing as LevelDB logs it: a batch of one, in a record of its own.
fn record(n: u64, site: &str, key: &str, value: &str) -> Vec<u8> {
    let long = |v: &mut Vec<u8>, b: &[u8]| {
        let mut n = b.len();
        while n > 127 { v.push(n as u8 | 128); n >>= 7 }
        v.push(n as u8);
        v.extend(b);
    };
    let latin = |t: &str| [&[1u8], t.as_bytes()].concat();
    let mut data = [&n.to_le_bytes()[..], &1u32.to_le_bytes(), &[1]].concat();
    long(&mut data, &[format!("_{site}\0").as_bytes(), &latin(key)].concat());
    long(&mut data, &latin(value));
    let mut crc = !0u32;
    for b in [&[1u8][..], &data].concat() {
        crc ^= u32::from(b);
        for _ in 0..8 { crc = if crc & 1 == 1 { crc >> 1 ^ 0x82f6_3b78 } else { crc >> 1 } }
    }
    [&(!crc).rotate_right(15).wrapping_add(0xa282_ead8).to_le_bytes()[..], &(data.len() as u16).to_le_bytes(), &[1], &data].concat()
}
const SAVED: &str = r#"[{"name":"8 mod </script>","regex":"\"pack size\" !\"refl\""}]"#;
const ALL: &[(&str, &str, &str)] = &[
    ("https://poe.re", "savedFilters", "an older one"),
    ("https://poe.re", "savedFilters", SAVED),
    ("https://poe.re", "mapSettings", "{}"),
    ("https://poe.re", "access_token", "MADE-UP-SECRET"),
    ("https://poe.re.evil.example", "savedFilters", "MADE-UP-SECRET"),
    ("http://poe.re", "savedFilters", "MADE-UP-SECRET"),
    ("https://poe2.re.evil.example", "savedFilters", "MADE-UP-SECRET"),
    ("https://poe2.re", "session_token", "MADE-UP-SECRET"),
    ("https://www.pathofexile.com", "savedFilters", "MADE-UP-SECRET"),
    ("https://poe2.re", "waystone", "of two"),
    ("https://craniumviolence.github.io", "done", "[1,4]"),
    ("https://violence.github.io", "done", "MADE-UP-SECRET"),
];

#[test]
fn only_what_each_site_kept() {
    let f = Folder::new("only", ALL);
    assert!(f.once().contains("2 of its settings"));
    assert_eq!(f.file()["values"], json!({ "savedFilters": SAVED, "mapSettings": "{}" }));
    assert_eq!(f.of("poe2-re.json")["values"], json!({ "waystone": "of two" }));
    let js = script(&f.kept()).unwrap();
    assert!(!js.contains("MADE-UP-SECRET"));
    // A line for each, and neither has the other's.
    let [one, two, guide] = js.lines().collect::<Vec<_>>()[..] else { panic!("{js}") };
    assert_eq!(f.of("challenge-guide.json")["values"], json!({ "done": "[1,4]" }));
    assert!(guide.contains("'https://craniumviolence.github.io'") && guide.contains("[1,4]") && !guide.contains("mapSettings"));
    assert!(one.contains("'https://poe.re'") && one.contains("mapSettings") && !one.contains("of two"));
    assert!(two.contains("'https://poe2.re'") && two.contains("of two") && !two.contains("mapSettings"));
    assert!(js.contains("location.origin==='https://poe.re'") && js.contains("top===self") && js.contains("getItem(k)===null"));
    // Once: what is saved there later stays there.
    std::fs::write(f.today().join(LOG), "").unwrap();
    assert_eq!(f.once(), "");
    assert_eq!(script(&f.kept()).unwrap(), js);
}
/// Someone who had poe.re's before poe2.re came along too.
#[test]
fn the_second_site_comes_later() {
    let f = Folder::new("second", ALL);
    let had = r#"{"done":true,"tries":1,"at":5,"values":{"mapSettings":"mine"}}"#;
    std::fs::write(f.kept().join("poe-re.json"), had).unwrap();
    let said = f.once();
    assert!(said.contains("poe2.re: 1 of its settings") && !said.contains("poe.re:"), "{said}");
    assert_eq!(f.file(), serde_json::from_str::<Value>(had).unwrap());
    assert_eq!(f.of("poe2-re.json")["values"], json!({ "waystone": "of two" }));
}
#[test]
fn nothing_saved_there() {
    let f = Folder::new("nothing", &ALL[4..8]);
    assert_eq!((f.once(), script(&f.kept())), (String::new(), None));
    assert_eq!(f.file()["done"], true);
    // No app before this one: asked again when there is one.
    let g = Folder::new("nobody", &[]);
    assert!(once(&g.kept(), || None).is_empty());
    assert!(!g.kept().join("poe-re.json").exists());
}
/// Not half a save: a later start has it. Here a folder can't be opened as a file on Windows; elsewhere, nobody may read it.
#[cfg(unix)]
#[test]
fn not_while_the_app_is_open() {
    use std::os::unix::fs::PermissionsExt;
    let f = Folder::new("open", ALL);
    let lock = f.today().join("lockfile");
    std::fs::write(&lock, "").unwrap();
    std::fs::set_permissions(&lock, std::fs::Permissions::from_mode(0)).unwrap();
    assert!(f.once().contains("is open"));
    assert!(!f.kept().join("poe-re.json").exists());
    // Left by a power cut: nobody has it open.
    std::fs::set_permissions(&lock, std::fs::Permissions::from_mode(0o644)).unwrap();
    assert!(f.once().contains("2 of its settings"));
}
/// Damaged: tried at three starts, then what can be read.
#[test]
fn damaged_is_tried_again() {
    let f = Folder::new("damaged", ALL);
    std::fs::write(f.today().join("Local Storage/leveldb/CURRENT"), "x").unwrap();
    for _ in 0..2 {
        assert!(f.once().contains("tries again"));
        assert_eq!(script(&f.kept()), None);
    }
    assert!(f.once().contains("not all could be read"));
    assert_eq!(f.file()["values"]["savedFilters"], SAVED);
    assert_eq!(f.once(), "");
}
