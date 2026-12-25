//! Shortcuts, the entry in Windows' list of apps, and starting with Windows.
//! All for this Windows user only, so nothing asks for an administrator.
use super::{known, wide};
use crate::Version;
use crate::before::Over;
use crate::identity::Identity;
use std::path::{Path, PathBuf};
use windows::Win32::Foundation::{ERROR_SUCCESS, PROPERTYKEY};
use windows::Win32::Storage::EnhancedStorage::PKEY_AppUserModel_ID;
use windows::Win32::System::Com::StructuredStorage::PROPVARIANT;
use windows::Win32::System::Com::*;
use windows::Win32::System::Registry::*;
use windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore;
use windows::Win32::UI::Shell::*;
use windows::core::{HSTRING, Interface, PCWSTR, Result};

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";

pub fn text(key: HKEY, sub: &str, name: &str) -> Option<String> {
    let (sub, name) = (HSTRING::from(sub), HSTRING::from(name));
    let mut n = 0u32;
    unsafe {
        // Only a 64-bit view: the same with or without it in a user's own part.
        if RegGetValueW(key, &sub, &name, RRF_RT_REG_SZ, None, None, Some(&mut n)) != ERROR_SUCCESS { return None }
        let mut buf = vec![0u16; n as usize / 2 + 1];
        n = (buf.len() * 2) as u32;
        if RegGetValueW(key, &sub, &name, RRF_RT_REG_SZ, None, Some(buf.as_mut_ptr().cast()), Some(&mut n)) != ERROR_SUCCESS { return None }
        Some(String::from_utf16_lossy(&buf[..buf.iter().position(|c| *c == 0).unwrap_or(buf.len())]))
    }
}
fn set(sub: &str, name: &str, value: &str) -> Result<()> {
    let sub = &woke_home::key(sub);
    let v: Vec<u16> = wide(value);
    unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(sub), &HSTRING::from(name), REG_SZ.0, Some(v.as_ptr().cast()), (v.len() * 2) as u32).ok() }
}
fn set_number(sub: &str, name: &str, value: u32) -> Result<()> { let sub = &woke_home::key(sub); unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(sub), &HSTRING::from(name), REG_DWORD.0, Some((&raw const value).cast()), 4).ok() } }
fn unset(sub: &str, name: &str) { let sub = &woke_home::key(sub); let _ = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(sub), &HSTRING::from(name)) }; }

fn entry(who: &Identity) -> String { format!(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{}", who.entry()) }
/// What this app wrote there itself.
fn own(sub: &str, name: &str) -> Option<String> { text(HKEY_CURRENT_USER, &woke_home::key(sub), name) }
pub fn entry_text(who: &Identity, name: &str) -> Option<String> { own(&entry(who), name) }
pub fn listed_at(who: &Identity) -> Option<String> { entry_text(who, "UninstallString") }
/// Today's own entry, kept under its other key to be put back as it was.
fn saved(over: &Over) -> (String, String) { (woke_home::key(&format!(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{}", over.entry)), woke_home::key(&format!(r"Software\{}\WokeBefore", over.entry))) }
fn copy_key(from: &str, to: &str) -> std::result::Result<(), String> {
    unsafe {
        let _ = RegDeleteTreeW(HKEY_CURRENT_USER, &HSTRING::from(to));
        let mut key = HKEY::default();
        let done = RegCreateKeyW(HKEY_CURRENT_USER, &HSTRING::from(to), &mut key).ok().and_then(|_| { let r = RegCopyTreeW(HKEY_CURRENT_USER, &HSTRING::from(from), key).ok(); let _ = RegCloseKey(key); r });
        done.map_err(|e| format!("Couldn't change Windows' list of apps: {}", e.message()))
    }
}
fn has_key(sub: &str) -> bool { text(HKEY_CURRENT_USER, sub, "UninstallString").is_some() }
pub fn has_saved(over: &Over) -> bool { has_key(&saved(over).1) }
pub fn save(over: &Over) -> std::result::Result<(), String> { let (now, kept) = saved(over); if has_key(&now) { copy_key(&now, &kept) } else { Ok(()) } }
pub fn restore(over: &Over) -> std::result::Result<(), String> {
    let (now, kept) = saved(over);
    if !has_key(&kept) { return Ok(()) }
    copy_key(&kept, &now)?;
    forget_saved(over);
    Ok(())
}
pub fn forget_saved(over: &Over) { let _ = unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, &HSTRING::from(saved(over).1)) }; }
/// Where today's app wrote down its folder.
pub fn folder_of(over: &Over) -> Option<String> { own(&format!(r"Software\{}", over.entry), "InstallLocation") }
pub fn forget_folder(over: &Over) { let _ = unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, &HSTRING::from(woke_home::key(&format!(r"Software\{}", over.entry)))) }; }
pub fn unlist(who: &Identity) { let _ = unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, &HSTRING::from(woke_home::key(&entry(who)))) }; }
/// Windows runs it once at the next sign-in, should this PC go off in the middle. None: not any more.
pub fn next_sign_in(who: &Identity, exe: Option<&Path>) -> std::result::Result<(), String> {
    let sub = r"Software\Microsoft\Windows\CurrentVersion\RunOnce";
    match exe { Some(e) => set(sub, &who.id, &format!("\"{}\" --woke-mend", e.display())).map_err(|e| format!("Couldn't note it for the next sign-in: {}", e.message())), None => { unset(sub, &who.id); Ok(()) } }
}
/// In Settings › Apps, with its way out.
pub fn list(who: &Identity, root: &Path, v: Version, bytes: u64) -> std::result::Result<(), String> {
    let (key, starter, out) = (entry(who), root.join(who.starter()), root.join("Uninstall.exe"));
    // Another program's values don't stay among these.
    unlist(who);
    let all = || -> Result<()> {
        for (n, t) in [
            ("DisplayName", who.name.clone()), ("DisplayVersion", v.to_string()), ("Publisher", who.publisher.clone()), ("DisplayIcon", format!("{},0", starter.display())), ("InstallLocation", root.display().to_string()),
            ("UninstallString", format!("\"{}\"", out.display())), ("QuietUninstallString", format!("\"{}\" /S", out.display())),
        ] { set(&key, n, &t)? }
        for (n, x) in [("NoModify", 1), ("NoRepair", 1), ("EstimatedSize", (bytes / 1024) as u32)] { set_number(&key, n, x)? }
        Ok(())
    };
    all().map_err(|e| format!("Couldn't add it to Windows' list of apps: {}", e.message()))
}
/// After an update.
pub fn set_version(who: &Identity, v: Version) {
    if own(&entry(who), "DisplayVersion").is_some_and(|old| old != v.to_string()) { let _ = set(&entry(who), "DisplayVersion", &v.to_string()); }
}

fn com<T>(f: impl FnOnce() -> Result<T>) -> Result<T> {
    unsafe {
        let ours = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        let out = f();
        if ours { CoUninitialize() }
        out
    }
}
pub fn links(who: &Identity) -> Vec<PathBuf> { [&FOLDERID_Programs, &FOLDERID_Desktop].into_iter().filter_map(known).map(|d| d.join(format!("{}.lnk", who.name))).collect() }
fn link(who: &Identity, starter: &Path, at: &Path) -> Result<()> {
    com(|| unsafe {
        let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        let exe = HSTRING::from(starter.as_os_str());
        l.SetPath(&exe)?;
        l.SetIconLocation(&exe, 0)?;
        l.SetWorkingDirectory(&HSTRING::from(starter.parent().unwrap_or(starter).as_os_str()))?;
        // The same id as the app's windows, so a pin made from one leads here and stays through updates.
        let props: IPropertyStore = l.cast()?;
        let key: PROPERTYKEY = PKEY_AppUserModel_ID;
        props.SetValue(&key, &PROPVARIANT::from(who.id.as_str()))?;
        props.Commit()?;
        l.cast::<IPersistFile>()?.Save(PCWSTR(wide(at).as_ptr()), true)
    })
}
/// Start menu and desktop. One the player removed isn't made again: `first` only.
pub fn shortcuts(who: &Identity, root: &Path, first: bool) -> std::result::Result<(), String> {
    for at in links(who) {
        if !first && (!at.exists() || leads_to(&at).is_some_and(|to| same(&to, &root.join(who.starter())))) { continue }
        if let Some(d) = at.parent() { let _ = std::fs::create_dir_all(d); }
        link(who, &root.join(who.starter()), &at).map_err(|e| format!("Couldn't make the shortcut {}: {}", at.display(), e.message()))?;
    }
    Ok(())
}
/// Where a shortcut goes.
pub fn leads_to(at: &Path) -> Option<PathBuf> {
    com(|| unsafe {
        let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        l.cast::<IPersistFile>()?.Load(PCWSTR(wide(at).as_ptr()), STGM_READ)?;
        let mut buf = [0u16; 1024];
        l.GetPath(&mut buf, std::ptr::null_mut(), SLGP_RAWPATH.0 as u32)?;
        Ok(PathBuf::from(String::from_utf16_lossy(&buf[..buf.iter().position(|c| *c == 0).unwrap_or(0)])))
    }).ok()
}
fn same(a: &Path, b: &Path) -> bool { a.as_os_str().to_string_lossy().eq_ignore_ascii_case(&b.as_os_str().to_string_lossy()) }

/// The player's "Start with Windows". Off too when they turned it off in Task Manager.
pub fn starts_with_windows(who: &Identity, root: &Path) -> bool {
    if own(RUN, &who.id).is_none_or(|t| !same(Path::new(t.trim_matches('"')), &root.join(who.starter()))) { return false }
    let (mut mark, mut n) = ([0u8; 12], 12u32);
    let r = unsafe { RegGetValueW(HKEY_CURRENT_USER, &HSTRING::from(woke_home::key(APPROVED)), &HSTRING::from(&who.id), RRF_RT_REG_BINARY, None, Some(mark.as_mut_ptr().cast()), Some(&mut n)) };
    r != ERROR_SUCCESS || mark[0] & 1 == 0
}
pub fn start_with_windows(who: &Identity, root: &Path, on: bool) -> std::result::Result<(), String> {
    if !on { unset(RUN, &who.id); return Ok(()) }
    unset(APPROVED, &who.id);
    set(RUN, &who.id, &format!("\"{}\"", root.join(who.starter()).display())).map_err(|e| e.message())
}

/// Takes all of it away. A shortcut of the same name that leads elsewhere stays.
pub fn leave(who: &Identity, root: &Path) {
    for at in links(who) { if leads_to(&at).is_some_and(|to| same(&to, &root.join(who.starter()))) { let _ = std::fs::remove_file(at); } }
    unset(RUN, &who.id);
    unset(APPROVED, &who.id);
    unlist(who);
    unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None) };
}
