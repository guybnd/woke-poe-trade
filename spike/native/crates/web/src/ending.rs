//! The app's end takes its browsers with it. A browser ends by itself once its
//! last page closed or its app is gone, but one that was only just starting can
//! miss both and stay: `end_all` waits for ours and ends the rest, and
//! `end_left` does it for one an earlier run left. Neither touches a browser of
//! another program: ours are told by who started them and by our own folder.
use super::empty::{ENGINE, holders};
use super::{Cmd, FREED, folders, send};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{CloseHandle, FILETIME};
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::Win32::System::Threading::{GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE, TerminateProcess, WaitForSingleObject};

/// Number, the one that started it, and whether it is Edge's engine.
fn processes() -> Vec<(u32, u32, bool)> {
    let mut out = vec![];
    unsafe {
        let Ok(shot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return out };
        let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut more = Process32FirstW(shot, &mut e).is_ok();
        while more {
            let name = String::from_utf16_lossy(&e.szExeFile);
            out.push((e.th32ProcessID, e.th32ParentProcessID, name.split('\0').next().unwrap_or_default().eq_ignore_ascii_case(ENGINE)));
            more = Process32NextW(shot, &mut e).is_ok();
        }
        let _ = CloseHandle(shot);
    }
    out
}
/// When it started; none when Windows doesn't say.
fn born(pid: u32) -> Option<u64> {
    let mut t = [FILETIME::default(); 4];
    let [start, end, kernel, user] = &mut t;
    unsafe {
        let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let said = GetProcessTimes(p, start, end, kernel, user);
        let _ = CloseHandle(p);
        said.ok()?;
    }
    Some((t[0].dwHighDateTime as u64) << 32 | t[0].dwLowDateTime as u64)
}
/// Whether the process that has the number of its starter is that one. Windows
/// uses numbers again: one younger than its child never started it. None: not known.
fn is_starter(child: Option<u64>, other: Option<u64>) -> Option<bool> { Some(other? <= child?) }

fn end(pid: u32) -> bool {
    unsafe {
        let Ok(p) = OpenProcess(PROCESS_TERMINATE | PROCESS_SYNCHRONIZE, false, pid) else { return false };
        let done = TerminateProcess(p, 1).is_ok();
        // It lets go of its files a moment later.
        if done { WaitForSingleObject(p, 1000); }
        let _ = CloseHandle(p);
        done
    }
}

/// Ends the browsers this process started that are still there. How many.
fn end_ours() -> usize {
    let me = std::process::id();
    processes().into_iter().filter(|p| p.2 && p.1 == me && is_starter(born(p.0), born(me)) == Some(true)).filter(|p| end(p.0)).count()
}

/// The app is about to end: closes every window and waits this long for their
/// browsers, then ends those that are still there. None opens after it. It
/// waits, so not on a window's thread. How many had to be ended.
pub fn end_all(patience: Duration) -> usize {
    let lines: Vec<_> = {
        let mut all = folders();
        all.ending = true;
        all.open.iter().map(|(_, l)| l.clone()).collect()
    };
    lines.iter().for_each(|l| send(l, Cmd::Close));
    drop(FREED.wait_timeout_while(folders(), patience, |f| !f.open.is_empty()));
    end_ours()
}

/// The browsers that have this folder open now, by Windows' own account.
pub fn browsers_on(data: &Path) -> Vec<u32> {
    // Only there while a browser runs on it, and held by that one alone.
    let lock = data.join("EBWebView").join("lockfile");
    if !lock.exists() { return vec![] }
    holders(&[&lock]).iter().filter(|h| h.name.eq_ignore_ascii_case(ENGINE)).map(|h| h.pid).collect()
}
/// One whose app is gone. When Windows doesn't say, it isn't.
fn is_left(pid: u32, all: &[(u32, u32, bool)]) -> bool {
    let Some(p) = all.iter().find(|p| p.0 == pid && p.2) else { return false };
    !all.iter().any(|q| q.0 == p.1) || is_starter(born(pid), born(p.1)) == Some(false)
}
/// Ends a browser that an earlier run left on this folder, once in a run. It
/// gets a moment to end by itself. How many had to be ended.
pub fn end_left(data: &Path) -> usize {
    static LOOKED: Mutex<Vec<PathBuf>> = Mutex::new(vec![]);
    // The second one to ask waits for the first.
    let mut looked = LOOKED.lock().unwrap_or_else(|e| e.into_inner());
    if looked.iter().any(|d| d == data) { return 0 }
    looked.push(data.into());
    end_left_within(data, Duration::from_secs(5))
}
fn end_left_within(data: &Path, patience: Duration) -> usize {
    let until = Instant::now() + patience;
    loop {
        let on = browsers_on(data);
        if on.is_empty() { return 0 }
        let all = processes();
        let left: Vec<u32> = on.into_iter().filter(|p| is_left(*p, &all)).collect();
        if left.is_empty() { return 0 }
        if Instant::now() >= until { return left.into_iter().filter(|p| end(*p)).count() }
        std::thread::sleep(Duration::from_millis(100));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::{Command, Stdio};

    #[test]
    fn a_number_used_again_is_no_starter() {
        assert_eq!(is_starter(Some(5), Some(3)), Some(true));
        assert_eq!(is_starter(Some(5), Some(9)), Some(false));
        for (a, b) in [(None, Some(1)), (Some(1), None), (None, None)] { assert_eq!(is_starter(a, b), None) }
    }
    /// A made-up browser: this program under the engine's name, with the folder's lock open.
    #[test]
    #[ignore = "started by the others"]
    fn an_engine() {
        use std::os::windows::fs::OpenOptionsExt;
        let lock = PathBuf::from(std::env::var_os("LOCK").unwrap());
        let _held = std::fs::OpenOptions::new().create(true).write(true).truncate(true).share_mode(0).open(&lock).unwrap();
        std::fs::write(lock.with_file_name("pid"), std::process::id().to_string()).unwrap();
        std::thread::sleep(Duration::from_secs(60));
    }
    /// An app that is gone while its browser stays.
    #[test]
    #[ignore = "started by the others"]
    fn an_app() { start(&PathBuf::from(std::env::var_os("ENGINE_EXE").unwrap()), "an_engine", &PathBuf::from(std::env::var_os("LOCK").unwrap())); }
    fn start(exe: &Path, test: &str, lock: &Path) -> std::process::Child {
        Command::new(exe).args(["--ignored", "--exact", &format!("ending::tests::{test}")]).env("LOCK", lock).stdout(Stdio::null()).stderr(Stdio::null()).stdin(Stdio::null()).spawn().unwrap()
    }
    fn runs(pid: u32) -> bool { processes().iter().any(|p| p.0 == pid && p.2) }
    /// One test: a browser this process started is ended with all of them.
    #[test]
    fn only_browsers_of_our_own() {
        // One that another test opened may still be ending: it would count as ours.
        let _one = crate::tests::BROWSER.lock().unwrap_or_else(|e| e.into_inner());
        let until = Instant::now() + Duration::from_secs(10);
        while processes().iter().any(|p| p.2 && p.1 == std::process::id()) { assert!(Instant::now() < until, "a browser of another test stays"); std::thread::sleep(Duration::from_millis(20)) }
        let kept = std::env::temp_dir().join(format!("woke-ending-{}", std::process::id()));
        let exe = kept.join(ENGINE);
        let folder = |name: &str| { let d = kept.join(name); std::fs::create_dir_all(d.join("EBWebView")).unwrap(); d };
        let (ours, theirs, left) = (folder("ours"), folder("theirs"), folder("left"));
        std::fs::copy(std::env::current_exe().unwrap(), &exe).unwrap();
        let lock = |d: &Path| d.join("EBWebView/lockfile");
        let pid = |d: &Path| loop {
            if let Some(n) = std::fs::read_to_string(d.join("EBWebView/pid")).ok().and_then(|t| t.parse::<u32>().ok()) { break n }
            std::thread::sleep(Duration::from_millis(20));
        };
        let app = |d: &Path| {
            let mut a = Command::new(std::env::current_exe().unwrap()).args(["--ignored", "--exact", "ending::tests::an_app"]).env("ENGINE_EXE", &exe).env("LOCK", lock(d)).stdout(Stdio::null()).stderr(Stdio::null()).stdin(Stdio::null()).spawn().unwrap();
            a.wait().unwrap();
            pid(d)
        };
        let mut mine = start(&exe, "an_engine", &lock(&ours));
        let (mine_pid, their_pid, left_pid) = (pid(&ours), app(&theirs), app(&left));
        let all = processes();
        assert!(!is_left(mine_pid, &all) && is_left(left_pid, &all) && is_left(their_pid, &all));
        // Wine's account of who holds a file is always empty.
        if browsers_on(&left).is_empty() { println!("Windows doesn't say who holds a file: that part is skipped") } else {
            assert_eq!(browsers_on(&left), [left_pid]);
            assert_eq!(end_left_within(&ours, Duration::ZERO), 0, "its app still runs");
            assert_eq!(end_left_within(&left, Duration::from_millis(300)), 1);
            assert!(!runs(left_pid) && runs(mine_pid) && runs(their_pid));
            assert_eq!(end_left_within(&left, Duration::ZERO), 0);
        }
        assert_eq!(end_ours(), 1);
        mine.wait().unwrap();
        assert!(!runs(mine_pid) && runs(their_pid), "another program's stays");
        for p in [their_pid, left_pid] { if runs(p) { end(p); } }
        let _ = std::fs::remove_dir_all(&kept);
    }
}
