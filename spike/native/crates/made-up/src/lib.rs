//! The test build's own PC. An app built to be tried out on a player's PC
//! (packaging/test.json) must not see their real settings, sign-in, game or
//! filters, however it is started: by setup, the Start menu, with Windows, or
//! by itself after an update. So it isn't told where its folders are. They are
//! built in, no variable or argument moves them, and it stops when they can't
//! be had.
//!
//! In every other build `pc()` is None and the compiler drops what asks for it.
//!
//! Whoever asks Windows where something of the player's is, asks here first.
//! `tests/no_way_around.rs` fails when a new place doesn't.
use std::path::{Component, Path, PathBuf};

pub const TEST: bool = cfg!(feature = "on");
/// In every program of a test build, and in no other: packaging/build.sh looks for it.
pub const MARK: &str = if TEST { "Woke test build: made-up folders only" } else { "" };

/// How a test build ends that would have left its own folders.
pub const STOPPED: i32 = 78;

/// The one identity a test build works under.
pub const ID: &str = "io.github.guybnd.woke-poe-trade.native-test";
/// Its program's folder and its own files' (packaging/test.json).
pub const NAME: &str = "woke-native-test";
/// The made-up PC, beside those: what "Documents", "AppData" and the game's folder are to it.
#[cfg_attr(not(feature = "on"), allow(dead_code))]
const PC: &str = "woke-native-test-pc";

pub struct Pc {
    /// The app's own files.
    pub data: PathBuf,
    /// The program.
    pub program: PathBuf,
    /// Everything below is in here.
    pub root: PathBuf,
    /// `%APPDATA%`, with the settings of a made-up "app you had" in it.
    pub roaming: PathBuf,
    pub documents: PathBuf,
    /// The player's own folder.
    pub home: PathBuf,
    /// Where games and programs are installed.
    pub programs: PathBuf,
}
impl Pc {
    #[cfg_attr(not(feature = "on"), allow(dead_code))]
    fn below(local: &Path) -> Pc {
        let root = local.join(PC);
        Pc {
            data: local.join(NAME), program: local.join("Programs").join(NAME),
            roaming: root.join("AppData").join("Roaming"), documents: root.join("Documents"), home: root.clone(), programs: root.join("Programs"), root,
        }
    }
    /// Below one of its folders, by name: nothing is asked of the disk, so
    /// asking about a real folder doesn't touch it either.
    pub fn has(&self, p: &Path) -> bool {
        if p.components().any(|c| c == Component::ParentDir) { return false }
        let low = |p: &Path| p.to_string_lossy().replace('/', "\\").to_lowercase();
        let p = low(p);
        [&self.data, &self.program, &self.root].into_iter().map(|d| low(d)).any(|d| p.strip_prefix(&d).is_some_and(|rest| rest.is_empty() || rest.starts_with('\\')))
    }
}

/// None: a usual build, on the real PC. A test build that doesn't know its own
/// folders ends here, before it has touched anything.
#[cfg(not(feature = "on"))]
#[inline(always)]
pub fn pc() -> Option<&'static Pc> { None }
#[cfg(feature = "on")]
pub fn pc() -> Option<&'static Pc> {
    static PC: std::sync::OnceLock<Pc> = std::sync::OnceLock::new();
    Some(PC.get_or_init(|| Pc::below(&local().unwrap_or_else(|| stop("Windows didn't say where its folder is")))))
}

/// A path the player, a page or a settings file names. Always, but in a test
/// build only one of its own.
#[inline]
pub fn may(p: &Path) -> bool { pc().is_none_or(|pc| pc.has(p)) }

#[cfg(all(feature = "on", windows))]
fn local() -> Option<PathBuf> {
    use std::os::windows::ffi::OsStringExt;
    use windows_sys::Win32::{System::Com::CoTaskMemFree, UI::Shell::*};
    // SAFETY: the text is Windows' until it's freed here.
    unsafe {
        let mut p = std::ptr::null_mut();
        let ok = SHGetKnownFolderPath(&FOLDERID_LocalAppData, 0, std::ptr::null_mut(), &mut p) == 0 && !p.is_null();
        let text = ok.then(|| std::ffi::OsString::from_wide(std::slice::from_raw_parts(p, (0..).take_while(|i| *p.add(*i) != 0).count())));
        CoTaskMemFree(p.cast());
        text.map(PathBuf::from).filter(|p| p.is_absolute())
    }
}
/// Only for tests: there is no setup but on Windows.
#[cfg(all(feature = "on", not(windows)))]
fn local() -> Option<PathBuf> { Some(std::env::temp_dir().join(format!("woke-made-up-{}", std::process::id()))) }

/// Says why and ends the program.
#[cfg(feature = "on")]
pub fn stop(why: &str) -> ! {
    let words = format!("{MARK}.\n\nIt doesn't start, so that nothing of yours is read or changed: {why}.");
    eprintln!("{words}");
    #[cfg(windows)]
    if std::env::var_os("WOKE_NO_BOX").is_none() {
        let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
        use windows_sys::Win32::UI::WindowsAndMessaging::*;
        // SAFETY: both texts outlive the call.
        unsafe { MessageBoxW(std::ptr::null_mut(), wide(&words).as_ptr(), wide("Woke Native Test").as_ptr(), MB_OK | MB_ICONSTOP | MB_SETFOREGROUND); }
    }
    std::process::exit(STOPPED)
}

/// What is on the made-up PC: settings of both games as today's app saves
/// them, the games' own settings files with a filter beside each, and their logs.
#[cfg(feature = "on")]
pub static FILES: &[(&str, &[u8])] = &[
    ("AppData/Roaming/woke-poe-trade/apt-data/config.json", include_bytes!("../pc/config.json")),
    ("AppData/Roaming/woke-poe-trade/apt-data/woke-app.json", include_bytes!("../pc/woke-app.json")),
    ("AppData/Roaming/woke-poe-trade/woke-docs/loot-filter/history.json", include_bytes!("../pc/history.json")),
    ("AppData/Roaming/woke-poe-trade/woke-docs/loot-filter-poe2/history.json", include_bytes!("../pc/history.json")),
    ("AppData/Roaming/woke-poe-trade/Local Storage/leveldb/000003.log", include_bytes!("../../setup/tests/storage/poe1/000003.log")),
    ("AppData/Roaming/woke-poe-trade/Local Storage/leveldb/CURRENT", include_bytes!("../../setup/tests/storage/poe1/CURRENT")),
    ("AppData/Roaming/woke-poe-trade/Local Storage/leveldb/MANIFEST-000001", include_bytes!("../../setup/tests/storage/poe1/MANIFEST-000001")),
    ("Documents/My Games/Path of Exile/production_Config.ini", include_bytes!("../pc/poe1.ini")),
    ("Documents/My Games/Path of Exile/made-up.filter", include_bytes!("../pc/made-up.filter")),
    ("Documents/My Games/Path of Exile 2/poe2_production_Config.ini", include_bytes!("../pc/poe2.ini")),
    ("Documents/My Games/Path of Exile 2/made-up.filter", include_bytes!("../pc/made-up.filter")),
    ("Programs/Path of Exile/logs/Client.txt", include_bytes!("../pc/client-1.txt")),
    ("Programs/Path of Exile 2/logs/Client.txt", include_bytes!("../pc/client-2.txt")),
];

/// The first line of the app's `main`. A test build makes its PC, those files
/// that aren't there yet, and ends when a folder of its own leads elsewhere.
#[inline]
pub fn begin() {
    #[cfg(feature = "on")]
    if let Some(pc) = pc() {
        // Microsoft's web view, and the files the app came with, go by these when they are set.
        // SAFETY: the first line of `main`: there is no other thread yet.
        for (name, _) in std::env::vars_os() {
            let n = name.to_string_lossy().to_uppercase();
            if n.starts_with("WEBVIEW2_") || ["WOKE_NATIVE_DATA", "WOKE_NATIVE_PAGE", "WOKE_NATIVE_ASSETS", "WOKE_SAVED_WEB", "WOKE_WEB_FLAGS"].contains(&&*n) { unsafe { std::env::remove_var(&name) } }
        }
        #[cfg(windows)]
        if web_view_is_led() { stop("a policy of this PC says where Microsoft's web view keeps its files") }
        if let Err(e) = make(pc) { stop(&e) }
    }
}
#[cfg(all(feature = "on", windows))]
fn web_view_is_led() -> bool {
    use windows_sys::Win32::System::Registry::*;
    let key: Vec<u16> = r"Software\Policies\Microsoft\Edge\WebView2\UserDataFolder".encode_utf16().chain([0]).collect();
    [HKEY_LOCAL_MACHINE, HKEY_CURRENT_USER].into_iter().any(|root| {
        let mut h = std::ptr::null_mut();
        // SAFETY: only looks; closed again.
        unsafe { RegOpenKeyExW(root, key.as_ptr(), 0, KEY_READ, &mut h) == 0 && { RegCloseKey(h); true } }
    })
}
#[cfg(feature = "on")]
fn make(pc: &Pc) -> Result<(), String> {
    let said = |p: &Path, e: std::io::Error| format!("{}: {e}", p.display());
    std::fs::create_dir_all(&pc.root).map_err(|e| said(&pc.root, e))?;
    // A link in the place of one of these would lead to files of the player's.
    let real = |p: &Path| std::fs::canonicalize(p).map_err(|e| said(p, e));
    let local = pc.root.parent().ok_or("it has no folder")?;
    let top = real(local)?;
    for own in [&pc.data, &pc.program, &pc.root] {
        if std::fs::symlink_metadata(own).is_err() { continue }
        if real(own)? != top.join(own.strip_prefix(local).map_err(|e| e.to_string())?) { return Err(format!("{} leads to another folder", own.display())) }
    }
    for (name, bytes) in FILES {
        let to = name.split('/').fold(pc.root.clone(), |d, n| d.join(n));
        let dir = to.parent().unwrap();
        std::fs::create_dir_all(dir).map_err(|e| said(dir, e))?;
        if !real(dir)?.starts_with(top.join(PC)) { return Err(format!("{} leads to another folder", dir.display())) }
        if to.exists() { continue }
        // Whole or not at all, also with two of us starting.
        let half = to.with_extension(format!("{}.half", std::process::id()));
        std::fs::write(&half, bytes).and_then(|_| std::fs::rename(&half, &to)).map_err(|e| said(&to, e))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_its_own_folders() {
        let pc = Pc::below(Path::new(r"C:\Users\me\AppData\Local"));
        let has = |p: &str| pc.has(Path::new(p));
        #[cfg(windows)]
        assert!(has(r"C:\Users\me\AppData\Local\woke-native-test\apt-data\config.json") && has(r"c:\users\ME\AppData\Local\woke-native-test-pc\Documents"));
        for real in [
            r"C:\Users\me\AppData\Local\woke-native-spike\login.bin", r"C:\Users\me\AppData\Local\woke-native-tests", r"C:\Users\me\AppData\Roaming\woke-poe-trade", r"C:\GitHub\woke\native-data",
            r"C:\Users\me\Documents\My Games\Path of Exile\x.filter", r"C:\Users\me\AppData\Local", "x", "",
        ] { assert!(!has(real), "{real}") }
        assert!(!pc.has(&pc.data.join("..").join("woke-native-spike")));
    }
    #[cfg(feature = "on")]
    #[test]
    fn it_makes_its_pc_and_leaves_what_is_there() {
        begin();
        let pc = pc().unwrap();
        for (name, bytes) in FILES { assert_eq!(std::fs::read(pc.root.join(name)).unwrap(), *bytes) }
        let ini = pc.documents.join("My Games/Path of Exile/production_Config.ini");
        std::fs::write(&ini, "changed").unwrap();
        begin();
        assert_eq!(std::fs::read_to_string(ini).unwrap(), "changed");
        #[cfg(unix)]
        {
            std::fs::create_dir_all(pc.root.parent().unwrap().join("real")).unwrap();
            std::os::unix::fs::symlink(pc.root.parent().unwrap().join("real"), &pc.data).unwrap();
            assert!(make(pc).unwrap_err().contains("leads to another folder"));
        }
        std::fs::remove_dir_all(pc.root.parent().unwrap()).unwrap();
    }
}
