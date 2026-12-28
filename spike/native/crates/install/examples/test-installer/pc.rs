//! The PC under the test: what may run beside it, what it takes away again, the
//! stand-in for the game, pictures, and talking to the app.
use crate::report;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Storage::FileSystem::{BY_HANDLE_FILE_INFORMATION, GetFileInformationByHandle};
use windows::Win32::Storage::Xps::{PRINT_WINDOW_FLAGS, PrintWindow};
use windows::Win32::System::JobObjects::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, HSTRING, w};
use woke_install::identity::Identity;
use woke_install::win;

const STAND_IN: &str = "PathOfExile_StandIn.exe";
/// Held by the copy that waits.
const WAITS: &str = "Local\\woke-test-installer-cleaner";

/// Waits for it; false after that many seconds.
pub fn until(secs: u64, mut f: impl FnMut() -> bool) -> bool {
    let t = Instant::now();
    loop {
        wait_if_over();
        if f() { return true }
        if t.elapsed() > Duration::from_secs(secs) { return false }
        std::thread::sleep(Duration::from_millis(200));
    }
}

// ---------- Programs ----------

fn path_of(id: u32) -> Option<PathBuf> {
    // SAFETY: a handle of our own, closed again.
    unsafe {
        let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id).ok()?;
        let (mut buf, mut n) = ([0u16; 1024], 1024);
        let got = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, windows::core::PWSTR(buf.as_mut_ptr()), &mut n);
        let _ = CloseHandle(p);
        got.ok().map(|_| PathBuf::from(String::from_utf16_lossy(&buf[..n as usize])))
    }
}
fn low(p: &Path) -> String { p.to_string_lossy().trim_start_matches(r"\\?\").to_lowercase() }
fn below(p: &Path, dir: &Path) -> bool { low(p).starts_with(&format!("{}\\", low(dir).trim_end_matches('\\'))) }
fn here() -> PathBuf { std::env::current_exe().unwrap().parent().unwrap().to_path_buf() }
/// This run's own programs, all of them in one of Windows' "jobs" (`keep_together`).
static JOB: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
fn in_job(id: u32) -> bool {
    let Some(job) = JOB.get() else { return false };
    let mut is = BOOL(0);
    // SAFETY: a handle of our own, closed again; the job's stays open.
    unsafe { if let Ok(p) = OpenProcess(PROCESS_QUERY_INFORMATION, false, id) { let _ = IsProcessInJob(p, Some(HANDLE(*job as _)), &mut is); let _ = CloseHandle(p); } }
    is.as_bool()
}
/// Started by this test, or below the test app's folder, which wasn't there before, or beside this program.
fn ours(id: u32) -> bool {
    in_job(id) || path_of(id).is_some_and(|p| {
        let here = here();
        // Not all that lies beside it: the folder may be one with other programs in it.
        let pc = woke_made_up::pc().unwrap();
        [&pc.program, &pc.updater].into_iter().chain(&pc.beside).any(|d| below(&p, d)) || low(&p) == low(&pc.moving[1]) || ["small", "real", "move", r"out\test"].iter().any(|d| below(&p, &here.join(d))) || low(&p) == low(&here.join(STAND_IN))
    })
}
fn end(id: u32) {
    // SAFETY: a handle of our own, closed again.
    unsafe { if let Ok(p) = OpenProcess(PROCESS_TERMINATE, false, id) { let _ = TerminateProcess(p, 1); let _ = CloseHandle(p); } }
}
/// Runs a program to its end, or to that many seconds: then everything this test started is ended.
/// None: it had to be, or it didn't start.
pub fn run(mut c: Command, secs: u64, mut line: impl FnMut(&str)) -> Option<i32> {
    use std::io::BufRead;
    let t = Instant::now();
    let mut child = c.stdin(Stdio::null()).stdout(Stdio::piped()).spawn().map_err(|e| report::say(&format!("{:?} didn't start: {e}", c.get_program()))).ok()?;
    let out = child.stdout.take()?;
    let (tell, lines) = std::sync::mpsc::channel();
    // What it opened may hold its output long after it is gone, so its end isn't waited for there.
    std::thread::spawn(move || for l in std::io::BufReader::new(out).split(b'\n').map_while(Result::ok) { if tell.send(String::from_utf8_lossy(&l).trim_end().to_string()).is_err() { return } });
    let mut ended = None;
    loop {
        wait_if_over();
        match lines.recv_timeout(Duration::from_millis(300)) {
            Ok(l) => { line(&l); continue }
            Err(_) if ended.is_some() => return ended,
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => std::thread::sleep(Duration::from_millis(100)),
            Err(_) => {}
        }
        if let Ok(Some(s)) = child.try_wait() { ended = Some(s.code().unwrap_or(-1)) }
        if ended.is_none() && t.elapsed() > Duration::from_secs(secs) {
            report::say(&format!("It took longer than {} minutes, so it was ended.", secs / 60));
            for (id, _) in win::running().unwrap_or_default() { if id != std::process::id() && ours(id) { end(id) } }
            let _ = child.wait();
            return None
        }
    }
}
/// The PC and its screen stay on for as long as this program runs.
pub fn stay_awake() {
    use windows::Win32::System::Power::*;
    // SAFETY: for this thread, which is there to the end.
    unsafe { SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED); }
}
pub fn runs(id: u32) -> bool { win::running().is_none_or(|all| all.iter().any(|p| p.0 == id)) }

pub const LOCKED: &str = "--locked-screen";
/// The app from Windows' store whose private copy of AppData and the registry this runs in.
pub fn inside() -> Option<String> {
    #[link(name = "kernel32")]
    unsafe extern "system" { fn GetCurrentPackageFullName(length: *mut u32, name: *mut u16) -> i32; }
    const NONE: i32 = 15700;
    let (mut long, mut name) = (512u32, [0u16; 512]);
    let r = unsafe { GetCurrentPackageFullName(&mut long, name.as_mut_ptr()) };
    (r != NONE).then(|| if r == 0 { String::from_utf16_lossy(&name).trim_end_matches('\0').to_string() } else { format!("(no name, {r})") })
}
/// Behind the lock screen programs start, close and get messages as ever. But no window is in front, no key
/// arrives, and a picture may be an old one: whoever needs one of those asks here first, each time.
/// Windows keeps this program at the lock screen only.
pub fn locked() -> bool { win::running().is_none_or(|all| all.iter().any(|p| p.1.eq_ignore_ascii_case("logonui.exe"))) }
pub const BEHIND: &str = "the screen is locked, and this needs it";

/// Why the test mustn't run now: the rules of tools/test/safe.mjs.
pub fn busy(first: bool) -> Option<String> {
    let Some(all) = win::running() else { return Some("Windows didn't say what is running.".into()) };
    for (id, name) in &all {
        let n = name.to_lowercase();
        if *id == std::process::id() || ours(*id) { continue }
        if n.starts_with("pathofexile") { return Some(format!("Path of Exile is running ({name}). Close it first.")) }
        if n.starts_with("woke poe trade") || n.starts_with("woke native") || n == "woke-app.exe" || n == "woke-start.exe" { return Some(format!("a Woke app is running ({}). Quit it first: right-click its icon by the clock.", path_of(*id).map_or(name.clone(), |p| p.display().to_string()))) }
        // Today's app from a checkout. One that doesn't say where it is may be it.
        if n == "electron.exe" && path_of(*id).is_none_or(|p| low(&p).contains("woke")) { return Some("today's app may be running from a checkout (electron.exe). Quit it first.".into()) }
    }
    if first && locked() && !std::env::args().any(|a| a == LOCKED) { return Some(format!("the screen is locked. Unlock it and leave it on, or add {LOCKED}: what needs a screen is \"not run\" then.")) }
    if first && win::is_open(woke_made_up::ID) { return Some("the test app is running. Quit it first.".into()) }
    // SAFETY: only looks.
    if first && unsafe { OpenEventW(SYNCHRONIZATION_SYNCHRONIZE, false, &HSTRING::from(WAITS)) }.map(|h| unsafe { CloseHandle(h) }).is_ok() { return Some("the last run is still being taken away. Try again in a minute.".into()) }
    None
}

static OVER: AtomicBool = AtomicBool::new(false);
thread_local! { static ENDS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) } }
/// Once a run is being ended, nothing else goes on.
pub fn wait_if_over() { while OVER.load(Relaxed) && !ENDS.get() { std::thread::sleep(Duration::from_secs(1)) } }
/// Ends the test the moment the player opens the game, or a Woke app of their own.
pub fn watch() {
    std::thread::spawn(|| loop {
        std::thread::sleep(Duration::from_secs(1));
        // One that is just ending can't be asked whose it is: only one that is there twice counts.
        if busy(false).is_none() { continue }
        std::thread::sleep(Duration::from_secs(2));
        if let Some(why) = busy(false) { over(Some(&why)) }
    });
}
/// The end of the run. `stopped`: before it was done.
pub fn over(stopped: Option<&str>) -> ! {
    // One end only.
    if OVER.swap(true, Relaxed) { loop { std::thread::sleep(Duration::from_secs(1)) } }
    ENDS.set(true);
    let mut left = left();
    if let Some(why) = stopped {
        println!("\nSTOPPING: {why}\nTaking everything away again.");
        keep_logs();
        left = clean();
    }
    let words = stopped.map(|s| if left.is_empty() { format!("{s} Everything the test added was removed") } else { format!("{s} STILL THERE: {}", left.join(", ")) });
    let code = report::end(words.as_deref());
    if left.is_empty() { let _ = std::fs::write(report::dir().join("logs/clean.txt"), "Everything the test added was removed.\n"); }
    std::process::exit(code)
}

/// All programs of this run end with it, and a second copy, which isn't one of them,
/// waits for that and then takes away what is left.
pub fn keep_together(results: &Path) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    let me = std::env::current_exe().map_err(|e| e.to_string())?;
    // Started by one that is gone at once, and outside of any job this one is in where that may be:
    // ending this program with all it started doesn't end that copy.
    let go = |flags: u32| Command::new(&me).args(["--cleaner-first", &std::process::id().to_string()]).arg(results).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).creation_flags(ALONE | flags).status();
    go(CREATE_BREAKAWAY_FROM_JOB.0).or_else(|_| go(0)).map_err(|e| format!("the copy that cleans up didn't start: {e}"))?;
    let there = (0..100).any(|_| {
        std::thread::sleep(Duration::from_millis(100));
        // SAFETY: only looks.
        unsafe { OpenEventW(SYNCHRONIZATION_SYNCHRONIZE, false, &HSTRING::from(WAITS)) }.map(|h| unsafe { CloseHandle(h) }).is_ok()
    });
    if !there { return Err("the copy that cleans up didn't start".into()) }
    // SAFETY: the handle stays open until this program ends, which ends the others.
    unsafe {
        let job = CreateJobObjectW(None, None).map_err(|e| e.message())?;
        let mut rules = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        rules.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        SetInformationJobObject(job, JobObjectExtendedLimitInformation, (&raw const rules).cast(), size_of_val(&rules) as u32).map_err(|e| e.message())?;
        AssignProcessToJobObject(job, GetCurrentProcess()).map_err(|e| e.message())?;
        let _ = JOB.set(job.0 as usize);
        Ok(())
    }
}
/// Closing the window it was started from doesn't end it.
const ALONE: u32 = DETACHED_PROCESS.0 | CREATE_NEW_PROCESS_GROUP.0;
pub fn cleaner_first(of: &str, results: &str) {
    use std::os::windows::process::CommandExt;
    let Ok(me) = std::env::current_exe() else { return };
    let _ = Command::new(me).args(["--cleaner", of, results]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).creation_flags(ALONE).spawn();
}
/// The second copy.
pub fn cleaner(of: u32, results: &Path) {
    // SAFETY: handles of our own, held until this program ends.
    unsafe {
        let first = OpenProcess(PROCESS_SYNCHRONIZE, false, of);
        let _ready = CreateEventW(None, true, true, &HSTRING::from(WAITS));
        if let Ok(p) = first { WaitForSingleObject(p, INFINITE); }
    }
    let mark = results.join("logs/clean.txt");
    if mark.exists() { return }
    std::thread::sleep(Duration::from_secs(1));
    keep(&results.join("logs"));
    let left = clean();
    let words = if left.is_empty() { "The test was stopped halfway. Everything it had added was removed.\n".into() } else { format!("The test was stopped halfway. STILL THERE:\n{}\n`test-installer.exe --clean` tries again.\n", left.join("\n")) };
    let _ = std::fs::write(mark, &words);
    let sum = results.join("summary.md");
    let had = std::fs::read_to_string(&sum).unwrap_or_default();
    let _ = std::fs::write(sum, had + "\n" + &words);
}

// ---------- Taking it away ----------

fn who() -> Identity {
    Identity {
        id: woke_made_up::ID.into(), name: "Woke Native Test".into(), publisher: String::new(), folder: woke_made_up::NAME.into(), data: woke_made_up::NAME.into(), was: vec![],
        latest: String::new(), releases: String::new(), over: None,
    }
}
const UNINSTALL: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall";
/// What of the test app is on this PC: its folders, shortcuts and entries, and those of its made-up "today's app".
pub fn left() -> Vec<String> {
    use windows::Win32::System::Registry::*;
    let (pc, who) = (woke_made_up::pc().unwrap(), who());
    let mut all: Vec<String> = pc.folders().into_iter().chain(pc.moving.iter().map(PathBuf::as_path)).filter(|d| std::fs::symlink_metadata(d).is_ok()).map(|d| d.display().to_string()).collect();
    all.extend(temps().iter().map(|t| t.display().to_string()));
    all.extend(win::place::links(&who).into_iter().filter(|l| l.exists()).map(|l| l.display().to_string()));
    // Of any kind, and also a key that is empty.
    for key in [r"Run", r"RunOnce", r"Explorer\StartupApproved\Run"] {
        let key = format!(r"Software\Microsoft\Windows\CurrentVersion\{key}");
        // SAFETY: only asks whether it is there.
        if unsafe { RegGetValueW(HKEY_CURRENT_USER, &HSTRING::from(&key), &HSTRING::from(&who.id), RRF_RT_ANY, None, None, None) }.is_ok() { all.push(format!(r"HKEY_CURRENT_USER\{key}, {}", who.id)) }
    }
    for key in [format!(r"{UNINSTALL}\{}", who.id), format!(r"{UNINSTALL}\{}", woke_made_up::TODAY), format!(r"Software\{}", woke_made_up::TODAY)] {
        let mut h = HKEY::default();
        // SAFETY: closed again at once.
        if unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, &HSTRING::from(&key), None, KEY_READ, &mut h).is_ok() && { let _ = RegCloseKey(h); true } } { all.push(format!(r"HKEY_CURRENT_USER\{key}")) }
    }
    all
}
/// Ends the programs of this test and removes everything the test app has here.
/// What is still there after that, by name.
pub fn clean() -> Vec<String> {
    let pc = woke_made_up::pc().unwrap();
    let who = who();
    for _ in 0..20 {
        for (id, name) in win::running().unwrap_or_default() {
            if id == std::process::id() || name.eq_ignore_ascii_case("test-installer.exe") || !ours(id) { continue }
            end(id);
        }
        win::place::leave(&who, &pc.program);
        let _ = win::place::next_sign_in(&who, None);
        for key in [format!(r"{UNINSTALL}\{}", woke_made_up::TODAY), format!(r"Software\{}", woke_made_up::TODAY)] {
            // SAFETY: only these two keys, which are the test's own by name.
            let _ = unsafe { windows::Win32::System::Registry::RegDeleteTreeW(windows::Win32::System::Registry::HKEY_CURRENT_USER, &HSTRING::from(key)) };
        }
        for f in &pc.moving { let _ = std::fs::remove_file(f); }
        // A link in there is removed itself, and never what it leads to.
        for d in pc.folders() { if std::fs::symlink_metadata(d).is_ok() && std::fs::remove_dir_all(d).is_err() { let _ = std::fs::remove_dir(d); } }
        let _ = std::fs::remove_file(here().join(STAND_IN));
        for t in temps() { let _ = std::fs::remove_dir_all(t); }
        // Twice: a program that was just ending may have written once more.
        if left().is_empty() { std::thread::sleep(Duration::from_secs(1)); if left().is_empty() { break } }
        // Microsoft's web view lets go of its files a moment after the app.
        std::thread::sleep(Duration::from_millis(700));
    }
    left()
}
/// Each run's own folder for passing files: setup unpacks there.
fn temps() -> Vec<PathBuf> { std::fs::read_dir(here().join("out").join("test")).into_iter().flatten().flatten().map(|e| e.path().join("temp")).filter(|t| t.exists()).collect() }
/// What the app wrote down, before its folder goes.
fn keep(logs: &Path) {
    let pc = woke_made_up::pc().unwrap();
    fn copy(from: &Path, to: &Path, deep: bool) {
        for e in std::fs::read_dir(from).into_iter().flatten().flatten() {
            let (p, name) = (e.path(), e.file_name());
            let plain = p.extension().is_some_and(|x| ["txt", "log", "jsonl", "json", "dmp"].iter().any(|y| x.eq_ignore_ascii_case(y)));
            if p.is_file() && plain && e.metadata().is_ok_and(|m| m.len() < 64 << 20) { let _ = std::fs::create_dir_all(to); let _ = std::fs::copy(&p, to.join(&name)); }
            if deep && p.is_dir() && ["logs", "crash-reports"].iter().any(|d| name.eq_ignore_ascii_case(d)) { copy(&p, &to.join(&name), false) }
        }
    }
    copy(&pc.data, &logs.join("app"), true);
    copy(&pc.program, &logs.join("program"), false);
    copy(&pc.root, &logs.join("made-up"), false);
    let _ = std::fs::copy(pc.data.join("test-build.txt"), logs.join("test-build.txt"));
}
pub fn keep_logs() { keep(&report::dir().join("logs")) }

/// On how many names a file is.
pub fn names_of(p: &Path) -> Result<u32, String> {
    use std::os::windows::io::AsRawHandle;
    let f = std::fs::File::open(p).map_err(|e| format!("{}: {e}", p.display()))?;
    let mut i = BY_HANDLE_FILE_INFORMATION::default();
    // SAFETY: the file is open until after the call.
    unsafe { GetFileInformationByHandle(HANDLE(f.as_raw_handle()), &mut i) }.map_err(|e| format!("{}: {}", p.display(), e.message()))?;
    Ok(i.nNumberOfLinks)
}

// ---------- The app ----------

/// Asks the running app through crates/app/src/made_up.rs (`listen`).
pub struct App { ask: PathBuf, said: PathBuf, n: AtomicU32 }
impl App {
    pub fn new(data: &Path) -> App { App { ask: data.join("test-ask.jsonl"), said: data.join("test-said.jsonl"), n: AtomicU32::new(0) } }
    fn lines(&self) -> Vec<Value> {
        let text = std::fs::read_to_string(&self.said).unwrap_or_default();
        text[..text.rfind('\n').unwrap_or(0)].lines().filter_map(|l| serde_json::from_str(l).ok()).collect()
    }
    /// Every start: its version and its process.
    pub fn up(&self) -> Vec<(String, u32)> { self.lines().iter().filter_map(|l| Some((l["up"].as_str()?.to_string(), l["pid"].as_u64()? as u32))).collect() }
    pub fn ask(&self, mut q: Value, secs: u64) -> Option<Value> {
        use std::io::Write;
        let n = self.n.fetch_add(1, Relaxed);
        q["n"] = json!(n);
        std::fs::File::options().create(true).append(true).open(&self.ask).ok()?.write_all(format!("{q}\n").as_bytes()).ok()?;
        let mut got = None;
        until(secs, || { got = self.lines().into_iter().find(|l| l["n"] == n && l.get("up").is_none()).map(|l| l["answer"].clone()); got.is_some() });
        got
    }
}

// ---------- Boxes ----------

/// A box with a button that one of this run's programs shows: its window and its words.
pub fn box_with(words: &str) -> Option<(isize, String)> {
    struct Look<'a> { words: &'a str, own: u32, got: Option<(isize, String)> }
    unsafe extern "system" fn each(h: HWND, to: LPARAM) -> BOOL {
        // SAFETY: `to` is the Look below, for as long as EnumWindows runs.
        unsafe {
            let look = &mut *(to.0 as *mut Look);
            let (mut id, mut c) = (0, [0u16; 16]);
            GetWindowThreadProcessId(h, Some(&mut id));
            let n = GetClassNameW(h, &mut c) as usize;
            if id == look.own || String::from_utf16_lossy(&c[..n]) != "#32770" || !IsWindowVisible(h).as_bool() || !ours(id) { return true.into() }
            let text = parts(h).into_iter().filter(|p| p.1 == "Static").map(|p| p.2).collect::<Vec<_>>().join(" ");
            if text.contains(look.words) { look.got = Some((h.0 as isize, text)); return false.into() }
            true.into()
        }
    }
    let mut look = Look { words, own: std::process::id(), got: None };
    // SAFETY: see above.
    let _ = unsafe { EnumWindows(Some(each), LPARAM(&raw mut look as isize)) };
    look.got
}
/// Everything in a box: its window, kind and text.
fn parts(h: HWND) -> Vec<(HWND, String, String)> {
    unsafe extern "system" fn each(h: HWND, to: LPARAM) -> BOOL {
        // SAFETY: `to` is the list below, for as long as EnumChildWindows runs.
        unsafe {
            let (mut c, mut t) = ([0u16; 32], [0u16; 1500]);
            let (a, b) = (GetClassNameW(h, &mut c) as usize, GetWindowTextW(h, &mut t) as usize);
            (*(to.0 as *mut Vec<(HWND, String, String)>)).push((h, String::from_utf16_lossy(&c[..a]), String::from_utf16_lossy(&t[..b])));
        }
        true.into()
    }
    let mut all: Vec<(HWND, String, String)> = vec![];
    // SAFETY: see above.
    let _ = unsafe { EnumChildWindows(Some(h), Some(each), LPARAM(&raw mut all as isize)) };
    all
}
/// Presses the button of that name in a box of this run's.
pub fn press(window: isize, button: &str) -> bool {
    let h = HWND(window as _);
    let Some((b, ..)) = parts(h).into_iter().find(|p| p.1 == "Button" && p.2.replace('&', "") == button) else { return false };
    // SAFETY: what a click on it sends. A box that is gone takes nothing.
    unsafe { PostMessageW(Some(h), WM_COMMAND, WPARAM(GetDlgCtrlID(b) as usize), LPARAM(b.0 as isize)).is_ok() }
}
/// Ends every program this run has started, as a PC that goes off does.
pub fn end_started() -> usize {
    let mut n = 0;
    for (id, name) in win::running().unwrap_or_default() { if id != std::process::id() && !name.eq_ignore_ascii_case("test-installer.exe") && ours(id) { end(id); n += 1 } }
    n
}

// ---------- The stand-in for the game ----------

pub struct StandIn(Child);
impl Drop for StandIn { fn drop(&mut self) { let _ = self.0.kill(); let _ = self.0.wait(); } }
fn title(game: u8) -> &'static str { if game == 2 { "Path of Exile 2" } else { "Path of Exile" } }
impl StandIn {
    pub fn open(here: &Path, game: u8) -> Result<StandIn, String> {
        let exe = here.join(STAND_IN);
        if !exe.exists() { std::fs::copy(std::env::current_exe().map_err(|e| e.to_string())?, &exe).map_err(|e| format!("the stand-in: {e}"))?; }
        let c = Command::new(exe).args(["--stand-in", title(game)]).stdin(Stdio::null()).stdout(Stdio::null()).spawn().map_err(|e| format!("the stand-in: {e}"))?;
        let s = StandIn(c);
        if until(15, || window_of(s.0.id()).is_some()) { Ok(s) } else { Err("the stand-in has no window".into()) }
    }
}
/// `--stand-in <title>`: an empty window over the whole main screen, as the game's in Windowed Fullscreen.
pub fn stand_in(title: &str) {
    unsafe extern "system" fn words(h: HWND, m: u32, a: WPARAM, b: LPARAM) -> LRESULT {
        unsafe {
            match m {
                WM_PAINT => {
                    let mut p = PAINTSTRUCT::default();
                    let dc = BeginPaint(h, &mut p);
                    let mut r = RECT::default();
                    let _ = GetClientRect(h, &mut r);
                    SetBkMode(dc, TRANSPARENT);
                    SetTextColor(dc, COLORREF(0x00c0c0c0));
                    let mut t = [0u16; 64];
                    let n = GetWindowTextW(h, &mut t) as usize;
                    let mut text: Vec<u16> = "A stand-in for ".encode_utf16().chain(t[..n].iter().copied()).chain(": the test closes it".encode_utf16()).collect();
                    DrawTextW(dc, &mut text, &mut r, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
                    let _ = EndPaint(h, &p);
                    LRESULT(0)
                }
                WM_DESTROY => { PostQuitMessage(0); LRESULT(0) }
                _ => DefWindowProcW(h, m, a, b),
            }
        }
    }
    // SAFETY: a plain window of this thread's own.
    unsafe {
        let class = w!("woke-stand-in");
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(words), lpszClassName: class, hbrBackground: CreateSolidBrush(COLORREF(0x00403020)), hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(), ..Default::default() });
        let (x, y) = (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
        let Ok(h) = CreateWindowExW(WINDOW_EX_STYLE(0), class, &HSTRING::from(title), WS_POPUP | WS_VISIBLE, 0, 0, x, y, None, None, None, None) else { return };
        let _ = SetForegroundWindow(h);
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() { let _ = TranslateMessage(&m); DispatchMessageW(&m); }
    }
}
/// Sizes in the screen's own dots, on a display with larger text too.
pub fn real_dots() {
    use windows::Win32::UI::HiDpi::*;
    // SAFETY: for the whole program, before its first window.
    let _ = unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
}

// ---------- Pictures ----------

/// The window of a program that is on the screen.
pub fn window_of(process: u32) -> Option<isize> {
    struct Look(u32, isize);
    unsafe extern "system" fn each(h: HWND, to: LPARAM) -> BOOL {
        // SAFETY: `to` is the Look below, for as long as EnumWindows runs.
        unsafe {
            let look = &mut *(to.0 as *mut Look);
            let (mut id, mut r) = (0, RECT::default());
            GetWindowThreadProcessId(h, Some(&mut id));
            let _ = GetWindowRect(h, &mut r);
            if id == look.0 && IsWindowVisible(h).as_bool() && r.right - r.left > 100 && r.bottom - r.top > 50 { look.1 = h.0 as isize; return false.into() }
            true.into()
        }
    }
    let mut look = Look(process, 0);
    // SAFETY: see above.
    let _ = unsafe { EnumWindows(Some(each), LPARAM(&raw mut look as isize)) };
    (look.1 != 0).then_some(look.1)
}
/// Presses the button that goes on (Install, Update) in a setup's window.
pub fn press_ok(window: isize) {
    // SAFETY: a window that is gone gives an error.
    unsafe { if let Ok(b) = GetDlgItem(Some(HWND(window as _)), 1) { let _ = PostMessageW(Some(b), BM_CLICK, WPARAM(0), LPARAM(0)); } }
}
/// Draws into a picture and keeps it. Its name in `pictures`.
fn picture(wide: i32, high: i32, name: &str, draw: impl FnOnce(HDC, HDC) -> bool) -> Result<String, String> {
    if wide < 1 || high < 1 { return Err("the window has no size".into()) }
    let mut dots = vec![0u8; (wide * high * 4) as usize];
    // SAFETY: everything made here is let go here.
    let good = unsafe {
        let screen = GetDC(None);
        let dc = CreateCompatibleDC(Some(screen));
        let map = CreateCompatibleBitmap(screen, wide, high);
        let had = SelectObject(dc, map.into());
        let drawn = draw(dc, screen);
        SelectObject(dc, had);
        let mut i = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: wide, biHeight: -high, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        let got = GetDIBits(dc, map, 0, high as u32, Some(dots.as_mut_ptr().cast()), &mut i, DIB_RGB_COLORS);
        let _ = DeleteObject(map.into());
        let _ = DeleteDC(dc);
        ReleaseDC(None, screen);
        drawn && got == high
    };
    if !good { return Err("Windows gave no picture".into()) }
    if dots.chunks_exact(4).all(|d| d[..3] == dots[..3]) { return Err("the picture is of one colour only".into()) }
    let file = format!("{name}.png");
    std::fs::write(report::dir().join("pictures").join(&file), png(wide as u32, high as u32, &dots)).map_err(|e| e.to_string())?;
    Ok(file)
}
fn png(wide: u32, high: u32, bgra: &[u8]) -> Vec<u8> {
    use std::io::Write;
    let mut z = flate2::write::ZlibEncoder::new(vec![], flate2::Compression::fast());
    for row in bgra.chunks_exact(wide as usize * 4) {
        let mut line = vec![0u8];
        for d in row.chunks_exact(4) { line.extend([d[2], d[1], d[0]]) }
        let _ = z.write_all(&line);
    }
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let head: Vec<u8> = [wide.to_be_bytes(), high.to_be_bytes()].concat().into_iter().chain([8, 2, 0, 0, 0]).collect();
    for (kind, body) in [(b"IHDR", head), (b"IDAT", z.finish().unwrap_or_default()), (b"IEND", vec![])] {
        out.extend((body.len() as u32).to_be_bytes());
        let mut sum = flate2::Crc::new();
        sum.update(kind);
        sum.update(&body);
        out.extend(kind);
        out.extend(&body);
        out.extend(sum.sum().to_be_bytes());
    }
    out
}
/// Of one window alone, whatever lies over it.
pub fn picture_of(window: isize, name: &str) -> Result<String, String> {
    if locked() { return Err(BEHIND.into()) }
    let h = HWND(window as _);
    let mut r = RECT::default();
    // SAFETY: a window that is gone gives an error.
    unsafe { GetWindowRect(h, &mut r) }.map_err(|e| e.message())?;
    // 2: also what the graphics card drew.
    picture(r.right - r.left, r.bottom - r.top, name, |dc, _| unsafe { PrintWindow(h, dc, PRINT_WINDOW_FLAGS(2)).as_bool() })
}
/// A window of another program over the stand-in: it would be in the picture. One that lets every
/// click through (a graphics driver's own overlay) is there all the time, and as good as always empty.
fn over_it(h: HWND) -> Option<String> {
    use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
    // SAFETY: only looks; a window that is gone gives nothing.
    unsafe {
        let mut place = RECT::default();
        GetWindowRect(h, &mut place).ok()?;
        let mut at = h;
        while let Ok(w) = GetWindow(at, GW_HWNDPREV) {
            at = w;
            let (mut r, mut both, mut hidden, mut id, mut t) = (RECT::default(), RECT::default(), 0u32, 0, [0u16; 80]);
            let _ = DwmGetWindowAttribute(w, DWMWA_CLOAKED, (&raw mut hidden).cast(), 4);
            let through = GetWindowLongPtrW(w, GWL_EXSTYLE) as u32 & (WS_EX_TRANSPARENT.0 | WS_EX_LAYERED.0) == WS_EX_TRANSPARENT.0 | WS_EX_LAYERED.0;
            GetWindowThreadProcessId(w, Some(&mut id));
            if !IsWindowVisible(w).as_bool() || hidden != 0 || through || GetWindowRect(w, &mut r).is_err() || !IntersectRect(&mut both, &r, &place).as_bool() || ours(id) { continue }
            let n = GetWindowTextW(w, &mut t) as usize;
            return Some(format!("a window of another program lay over it ({})", path_of(id).and_then(|p| Some(p.file_name()?.to_string_lossy().into_owned())).unwrap_or_else(|| String::from_utf16_lossy(&t[..n]))));
        }
        None
    }
}
/// Opens the overlay over the stand-in, takes a picture of the stand-in's place on the screen,
/// and closes it again. Only while the stand-in or the test app is in front: never a key into
/// another program, nor a picture of one.
pub fn over_the_game(game: &StandIn, name: &str) -> Result<String, String> {
    if std::env::var_os("WOKE_NO_WINDOW").is_some() { return Err("the app has no window here".into()) }
    if locked() { return Err(BEHIND.into()) }
    let h = window_of(game.0.id()).ok_or("the stand-in has no window")?;
    let front = || { let mut id = 0; unsafe { GetWindowThreadProcessId(GetForegroundWindow(), Some(&mut id)) }; id };
    let good = || { let id = front(); id == game.0.id() || id != std::process::id() && ours(id) };
    if !until(5, || { if !good() { let _ = unsafe { SetForegroundWindow(HWND(h as _)) }; } front() == game.0.id() }) { return Err("another window stayed in front of the stand-in".into()) }
    let key = |k: VIRTUAL_KEY, up: bool| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: k, wScan: unsafe { MapVirtualKeyW(k.0 as u32, MAPVK_VK_TO_VSC) } as u16, dwFlags: if up { KEYEVENTF_KEYUP } else { KEYBD_EVENT_FLAGS(0) }, ..Default::default() } } };
    // Shift + Space, as in the made-up PC's settings.
    let press = || {
        if !good() { return Err("another window came in front".to_string()) }
        for i in [key(VK_SHIFT, false), key(VK_SPACE, false), key(VK_SPACE, true), key(VK_SHIFT, true)] { unsafe { SendInput(&[i], size_of::<INPUT>() as i32) }; std::thread::sleep(Duration::from_millis(40)); }
        Ok(())
    };
    std::thread::sleep(Duration::from_secs(2));
    press()?;
    std::thread::sleep(Duration::from_secs(4));
    let mut r = RECT::default();
    // SAFETY: as above.
    unsafe { GetWindowRect(HWND(h as _), &mut r) }.map_err(|e| e.message())?;
    let clear = over_it(HWND(h as _));
    let got = if let Some(w) = &clear { Err(w.clone()) } else if good() { picture(r.right - r.left, r.bottom - r.top, name, |dc, screen| unsafe { BitBlt(dc, 0, 0, r.right - r.left, r.bottom - r.top, Some(screen), r.left, r.top, SRCCOPY).is_ok() }) } else { Err("another window came in front".into()) };
    // One that came during it is in it.
    let got = match (over_it(HWND(h as _)), got) { (Some(w), Ok(f)) => { let _ = std::fs::remove_file(report::dir().join("pictures").join(f)); Err(w) } (_, g) => g };
    press()?;
    got
}
