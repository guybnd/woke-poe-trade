//! Finding Path of Building and opening a build in it. Ported from
//! main/src/woke/pob-launch.ts and pob-game.ts.
//!
//! PoB has no "open this file": on start it opens the build its Settings.xml
//! names in <Mode>, so that is pointed at the file first.
use crate::disk;
use crate::text::{Attrs, tags, trim};
use regex::Regex;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

/// Each game has its own PoB.
pub struct Flavour {
    /// Under Documents: Settings.xml and Builds.
    pub docs: &'static str,
    /// Where its installer puts it.
    pub app: &'static str,
    pub exe: &'static str,
    pub scheme: &'static str,
    /// Its files' root element.
    pub root: &'static str,
    /// A live build's tree with no PoB found.
    pub tree: &'static str,
}
pub static POE1: Flavour = Flavour { docs: "Path of Building", app: "Path of Building Community", exe: "Path of Building.exe", scheme: "pob", root: "PathOfBuilding", tree: "3_29" };
pub static POE2: Flavour = Flavour { docs: "Path of Building (PoE2)", app: "Path of Building Community (PoE2)", exe: "Path of Building-PoE2.exe", scheme: "pob2", root: "PathOfBuilding2", tree: "1_0" };

/// Whether `<root` is there as a whole name: PoE 1's also starts PoE 2's.
pub fn has_root(xml: &str, root: &str) -> bool {
    xml.match_indices(root).any(|(at, _)| xml[..at].ends_with('<') && xml[at + root.len()..].starts_with(|c: char| c.is_whitespace() || c == '>' || c == '/'))
}

/// What the builds need of Windows. Tests put their own in place.
pub trait Desk: Send + Sync {
    fn documents(&self) -> PathBuf;
    /// %APPDATA%, then the Program Files folders.
    fn programs(&self) -> Vec<PathBuf>;
    /// The command a link scheme is registered with.
    fn command(&self, scheme: &str) -> Option<String>;
    /// Its folder, opened with it selected.
    fn show(&self, file: &Path);
    /// To the Recycle Bin.
    fn trash(&self, file: &Path) -> Result<(), String>;
    fn start(&self, exe: &Path) -> Result<(), String>;
}

/// The program a command names, quoted or not.
pub fn exe_of(command: &str) -> Option<&str> {
    let c = command.trim();
    if let Some(q) = c.strip_prefix('"') && let Some(end) = q.find('"').filter(|n| *n > 0) { return Some(&q[..end]) }
    c.to_ascii_lowercase().find(".exe").map(|at| &c[..at + 4])
}

/// The path set in the window wins, then what PoB registered, then its usual folders.
pub fn find(desk: &dyn Desk, f: &Flavour, set: Option<&str>) -> Option<PathBuf> {
    if let Some(set) = set {
        let exe = PathBuf::from(unquoted(set));
        return (woke_made_up::may(&exe) && exe.is_file()).then_some(exe);
    }
    let known = desk.command(f.scheme).and_then(|c| exe_of(&c).map(PathBuf::from)).filter(|e| e.is_file());
    known.or_else(|| desk.programs().into_iter().map(|p| p.join(f.app).join(f.exe)).find(|e| e.is_file()))
}
/// Explorer's "Copy as path" puts quotes around it.
pub fn unquoted(s: &str) -> &str { s.strip_prefix('"').and_then(|s| s.strip_suffix('"')).unwrap_or(s) }

/// An installed PoB keeps it in Documents, a portable one beside its exe.
pub fn settings(desk: &dyn Desk, f: &Flavour, exe: &Path) -> PathBuf {
    let dir = exe.parent().unwrap_or(Path::new(""));
    if dir.join("installed.cfg").is_file() { desk.documents().join(f.docs).join("Settings.xml") } else { dir.join("Settings.xml") }
}

/// PoB's "Build save path", when set.
pub fn save_path(settings: &str) -> Option<String> {
    let misc = Attrs::of(tags(settings, "<Misc").next()?);
    misc.get("buildPath").map(|p| trim(p).to_string()).filter(|p| !p.is_empty())
}

static MODE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<Mode(?-u:\b)[^>]*/>|<Mode(?-u:\b)[^>]*>.*?</Mode>").unwrap());

/// Settings.xml with its <Mode> at the build and all else kept.
pub fn with_mode(settings: Option<&str>, file: &str, name: &str, root: &str) -> String {
    let safe = |s: &str| s.replace('&', "&amp;").replace('"', "&quot;").replace('<', "&lt;").replace('>', "&gt;");
    let mode = format!("<Mode mode=\"BUILD\">\n\t\t<Arg string=\"{}\"/>\n\t\t<Arg string=\"{}\"/>\n\t</Mode>", safe(&file.replace('\\', "/")), safe(name));
    let open = settings.and_then(|s| Some((s, Regex::new(&format!(r"<{root}(?-u:\b)[^>]*>")).unwrap().find(s)?.end())));
    match open {
        Some((s, _)) if MODE.is_match(s) => MODE.replace(s, regex::NoExpand(&mode)).into_owned(),
        Some((s, end)) => format!("{}\n\t{mode}{}", &s[..end], &s[end..]),
        None => format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<{root}>\n\t{mode}\n</{root}>\n"),
    }
}

pub fn point_at(settings: &Path, f: &Flavour, build: &Path) -> Result<(), String> {
    let was = match disk::text(settings) {
        Ok(s) => Some(s),
        // Only a missing file starts fresh: a locked one would lose PoB's settings.
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return Err(format!("Couldn't read PoB's Settings.xml: {}", disk::said(&e, "open", settings))),
    };
    if was.as_ref().is_some_and(|s| !trim(s).is_empty() && !has_root(s, f.root)) {
        return Err(format!("PoB's Settings.xml at {} doesn't look like PoB's; left as it is.", settings.display()));
    }
    let name = build.file_stem().unwrap_or_default().to_string_lossy();
    disk::write(settings, &with_mode(was.as_deref(), &build.to_string_lossy(), &name, f.root), true)
}

/// The newest tree the installed PoB knows, read each time: PoB updates itself.
pub fn latest_tree(desk: &dyn Desk, f: &Flavour) -> String {
    let beside = find(desk, f, None).and_then(|e| e.parent().map(Path::to_path_buf));
    beside.into_iter().chain(desk.programs().first().map(|p| p.join(f.app))).find_map(|dir| {
        let lua = disk::text(&dir.join("GameVersions.lua")).ok()?;
        let list = Regex::new(r"treeVersionList\s*=\s*\{([^}]*)\}").unwrap().captures(&lua)?.get(1)?.as_str();
        Regex::new(r#""([0-9]+_[0-9]+)""#).unwrap().captures_iter(list).last().map(|c| c[1].to_string())
    }).unwrap_or_else(|| f.tree.into())
}

#[cfg(windows)]
pub use win::Windows;
#[cfg(windows)]
mod win {
    use super::*;
    use std::os::windows::{ffi::{OsStrExt, OsStringExt}, process::CommandExt};
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoTaskMemFree, CoUninitialize};
    use windows_sys::Win32::System::Registry::*;
    use windows_sys::Win32::UI::Shell::*;

    pub struct Windows;
    fn wide(s: impl AsRef<std::ffi::OsStr>) -> Vec<u16> { s.as_ref().encode_wide().chain([0]).collect() }

    impl Desk for Windows {
        fn documents(&self) -> PathBuf {
            if let Some(pc) = woke_made_up::pc() { return pc.documents.clone() }
            if let Some(at) = woke_home::at(woke_home::DOCUMENTS) { return at }
            unsafe {
                let mut p = null_mut();
                let ok = SHGetKnownFolderPath(&FOLDERID_Documents, 0, null_mut(), &mut p) == 0 && !p.is_null();
                let out = ok.then(|| { let n = (0..).take_while(|i| *p.add(*i) != 0).count(); std::ffi::OsString::from_wide(std::slice::from_raw_parts(p, n)) });
                CoTaskMemFree(p.cast());
                out.map(PathBuf::from).unwrap_or_else(|| PathBuf::from(std::env::var_os("USERPROFILE").unwrap_or_default()).join("Documents"))
            }
        }
        fn programs(&self) -> Vec<PathBuf> {
            if let Some(pc) = woke_made_up::pc() { return vec![pc.roaming.clone(), pc.programs.clone()] }
            if let Some(home) = woke_home::at("") { return vec![home.join(woke_home::ROAMING), home.join("Program Files")] }
            ["APPDATA", "ProgramFiles(x86)", "ProgramFiles"].iter().filter_map(std::env::var_os).map(PathBuf::from).collect()
        }
        fn command(&self, scheme: &str) -> Option<String> {
            if woke_made_up::TEST { return None }
            // A test never finds the real Path of Building.
            if woke_home::is_test() { return None }
            [(HKEY_CURRENT_USER, format!("Software\\Classes\\{scheme}\\shell\\Open\\command")), (HKEY_CLASSES_ROOT, format!("{scheme}\\shell\\Open\\command"))].into_iter().find_map(|(root, key)| {
                let key = wide(key);
                let mut buf = vec![0u16; 2048];
                let mut size = buf.len() as u32 * 2;
                let e = unsafe { RegGetValueW(root, key.as_ptr(), null(), RRF_RT_REG_SZ, null_mut(), buf.as_mut_ptr().cast(), &mut size) };
                let text = String::from_utf16_lossy(&buf[..(size as usize / 2).min(buf.len())]);
                (e == 0).then(|| text.trim_end_matches('\0').to_string()).filter(|c| exe_of(c).is_some())
            })
        }
        fn show(&self, file: &Path) {
            let file = file.to_path_buf();
            // The shell wants a thread of its own kind; the caller's may be any.
            let _ = std::thread::spawn(move || unsafe {
                let com = CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32) >= 0;
                let id = ILCreateFromPathW(wide(&file).as_ptr());
                if !id.is_null() {
                    SHOpenFolderAndSelectItems(id, 0, null(), 0);
                    ILFree(id);
                }
                if com { CoUninitialize() }
            }).join();
        }
        fn trash(&self, file: &Path) -> Result<(), String> {
            let mut from = wide(file);
            from.push(0);
            let mut op: SHFILEOPSTRUCTW = unsafe { std::mem::zeroed() };
            op.wFunc = FO_DELETE;
            op.pFrom = from.as_ptr();
            // Asks before it deletes for good, where a drive has no bin.
            op.fFlags = (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_SILENT | FOF_NOERRORUI | FOF_WANTNUKEWARNING) as u16;
            let e = unsafe { SHFileOperationW(&mut op) };
            if e == 0 && op.fAnyOperationsAborted == 0 { Ok(()) } else { Err("Couldn't move the build to the Recycle Bin".into()) }
        }
        fn start(&self, exe: &Path) -> Result<(), String> {
            use std::process::{Command, Stdio};
            const ON_ITS_OWN: u32 = 0x8 | 0x200;
            Command::new(exe).current_dir(exe.parent().unwrap_or(Path::new("."))).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null())
                .creation_flags(ON_ITS_OWN).spawn().map(|_| ()).map_err(|e| format!("Couldn't start Path of Building: {e}"))
        }
    }
}
