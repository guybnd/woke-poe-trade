//! Emptying a browser's folder: all that can go does, what can't is named, with
//! the programs that hold it, and is put aside so that a new login starts clean.
use std::io::{Error, Result};
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use windows::Win32::Foundation::{CloseHandle, ERROR_MORE_DATA, FILETIME, HANDLE};
use windows::Win32::System::RestartManager::*;
use windows::Win32::System::Threading::{GetProcessTimes, OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE, QueryFullProcessImageNameW, TerminateProcess};
use windows::core::{PCWSTR, PWSTR};

pub const ENGINE: &str = "msedgewebview2.exe";
/// Its last processes let go of their files a moment after they end.
const EDGE: Duration = Duration::from_secs(2);
pub const PATIENCE: Duration = Duration::from_secs(6);

/// Deletes all it can below, and says of the rest why not. One that stays keeps none of the others.
fn sweep(path: &Path, left: &mut Vec<(PathBuf, Error)>) {
    let Ok(what) = std::fs::symlink_metadata(path) else { return };
    let done = if what.is_dir() {
        let before = left.len();
        match std::fs::read_dir(path) {
            Ok(all) => all.flatten().for_each(|e| sweep(&e.path(), left)),
            Err(e) => return left.push((path.into(), e)),
        }
        // Not empty, and why is said already.
        if left.len() > before { return }
        std::fs::remove_dir(path)
    } else if what.is_symlink() {
        // What it points at isn't ours to look into.
        std::fs::remove_file(path).or_else(|_| std::fs::remove_dir(path))
    } else {
        std::fs::remove_file(path).or_else(|e| {
            let mut may = what.permissions();
            if !may.readonly() { return Err(e) }
            #[allow(clippy::permissions_set_readonly_false)]
            may.set_readonly(false);
            std::fs::set_permissions(path, may)?;
            std::fs::remove_file(path)
        })
    };
    if let Err(e) = done && std::fs::symlink_metadata(path).is_ok() { left.push((path.into(), e)) }
}

/// A process that holds one of these files, by Windows' own account.
pub struct Holder { pub pid: u32, pub name: String, process: Option<HANDLE> }
impl Drop for Holder { fn drop(&mut self) { if let Some(p) = self.process { unsafe { let _ = CloseHandle(p); } } } }
pub fn holders(files: &[&Path]) -> Vec<Holder> {
    let names: Vec<Vec<u16>> = files.iter().filter(|f| !f.is_dir()).map(|f| f.as_os_str().encode_wide().chain([0]).collect()).collect();
    let all: Vec<PCWSTR> = names.iter().map(|n| PCWSTR(n.as_ptr())).collect();
    if all.is_empty() { return vec![] }
    let mut found = vec![];
    unsafe {
        let (mut session, mut key) = (0, [0u16; CCH_RM_SESSION_KEY as usize + 1]);
        if RmStartSession(&mut session, None, PWSTR(key.as_mut_ptr())).is_err() { return vec![] }
        if RmRegisterResources(session, Some(&all), None, None).is_ok() {
            let (mut need, mut count, mut why) = (0, 32, 0);
            loop {
                found = vec![RM_PROCESS_INFO::default(); count as usize];
                let said = RmGetList(session, &mut need, &mut count, Some(found.as_mut_ptr()), &mut why);
                if said == ERROR_MORE_DATA && need as usize > found.len() { count = need; continue }
                found.truncate(if said.is_ok() { count as usize } else { 0 });
                break
            }
        }
        let _ = RmEndSession(session);
    }
    found.iter().map(|f| {
        let mut h = Holder { pid: f.Process.dwProcessId, name: String::from_utf16_lossy(&f.strAppName).split('\0').next().unwrap_or_default().into(), process: None };
        unsafe {
            let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_TERMINATE, false, h.pid) else { return h };
            h.process = Some(p);
            let (mut name, mut len) = ([0u16; 1024], 1024);
            let mut t = [FILETIME::default(); 4];
            let [start, end, kernel, user] = &mut t;
            // Its number may be another's by now: then it holds nothing of ours.
            let same = GetProcessTimes(p, start, end, kernel, user).is_ok() && t[0] == f.Process.ProcessStartTime;
            if same && QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(name.as_mut_ptr()), &mut len).is_ok() {
                h.name = String::from_utf16_lossy(&name[..len as usize]).rsplit('\\').next().unwrap_or_default().into();
            }
        }
        h
    }).collect()
}

/// What is left, why, and who holds it: names of files, never what is in them.
fn said(data: &Path, left: &[(PathBuf, Error)]) -> String {
    let some: Vec<String> = left.iter().take(6).map(|(p, e)| format!("{}: {e}", p.strip_prefix(data.parent().unwrap_or(data)).unwrap_or(p).display())).collect();
    let more = if left.len() > 6 { format!(" and {} more", left.len() - 6) } else { String::new() };
    let paths: Vec<&Path> = left.iter().map(|(p, _)| p.as_path()).collect();
    let mut who: Vec<String> = holders(&paths).iter().map(|h| if h.pid == std::process::id() { "this app".into() } else { format!("{} ({})", h.name, h.pid) }).collect();
    who.dedup();
    format!("{}{more}; held by {}", some.join(", "), if who.is_empty() { "nobody Windows knows of".into() } else { who.join(", ") })
}

fn aside(data: &Path) -> String { format!("{}-old-", data.file_name().unwrap_or_default().to_string_lossy()) }
/// Those an earlier sign-out put aside.
pub fn asides(data: &Path) -> Vec<PathBuf> {
    let start = aside(data);
    let all = data.parent().and_then(|d| std::fs::read_dir(d).ok());
    all.into_iter().flatten().flatten().filter(|e| e.file_name().to_string_lossy().starts_with(&start)).map(|e| e.path()).collect()
}
/// Deletes those. An error names what is still there.
pub fn clear_asides(data: &Path) -> Result<()> {
    let mut left = vec![];
    asides(data).iter().for_each(|p| sweep(p, &mut left));
    if left.is_empty() { Ok(()) } else { Err(Error::other(said(data, &left))) }
}

/// Its windows are closed. Ok with words: the folder is gone from its place, and these files of it are left beside it.
/// `patience`: `PATIENCE`, or less in a test.
pub fn empty(data: &Path, gone: &dyn Fn(&Path) -> Result<()>, patience: Duration) -> Result<Option<String>> {
    let start = Instant::now();
    let _ = clear_asides(data);
    let mut ended = vec![];
    loop {
        let mut left = vec![];
        sweep(data, &mut left);
        let Err(why) = gone(data) else { return Ok(None) };
        if start.elapsed() > EDGE {
            // Nobody else's Edge has files in here: a helper that hangs, or one an earlier run left.
            let paths: Vec<&Path> = left.iter().map(|(p, _)| p.as_path()).collect();
            for h in holders(&paths).iter().filter(|h| h.name.eq_ignore_ascii_case(ENGINE)) {
                if let Some(p) = h.process && unsafe { TerminateProcess(p, 1) }.is_ok() && !ended.contains(&h.pid) { ended.push(h.pid) }
            }
        }
        if start.elapsed() > patience {
            let mut words = if left.is_empty() { format!("{}: {why}", data.file_name().unwrap_or_default().to_string_lossy()) } else { said(data, &left) };
            if !ended.is_empty() { words += &format!("; browser processes ended: {ended:?}") }
            let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis();
            let moved = std::fs::rename(data, data.with_file_name(format!("{}{now}", aside(data))));
            return match moved { Ok(()) if gone(data).is_ok() => Ok(Some(words)), Ok(()) => Err(Error::other(words)), Err(e) => Err(Error::other(format!("{words}; and it can't be put aside: {e}"))) }
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}
