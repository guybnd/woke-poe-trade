//! Runs one program of a test and leaves the PC as it was, however it ends.
//!
//! `guard <program> [arguments]`
//!
//! Every program that one starts belongs to it too, and ends with this one, also
//! when this one is killed: Windows sees to that. At the end no key or button is
//! left down that wasn't before, the clipboard holds what it did, and the lights of Caps Lock, Num Lock
//! and Scroll Lock are as they were.
//! It ends when the program does, when its input ends, and on Ctrl+C.
//!
//! Each process of the app gets a line, whoever started it: `## app <number> <its command line>`.
//! It ends everything at once, with a line `## stopped: <why>` and code 4, when the real game
//! is started; and when it was given `--test` for the app, also when a process of the app has no
//! `--test` or isn't held here.
//!
//! Its input goes to the program, but for lines that begin with `guard `:
//! `guard picture <file.png>` takes one of the stand-in game's window
//! and nothing beside it, and answers `## picture taken` or `## no picture <file>: <why>`. `guard screen` prints
//! `## screen <width> <height> <dots an inch>`. Its last line is `## left ...`: what it
//! had to put right.
//! With nothing to run it only prints the screen line.
//!
//! `guard lights` prints `## lights CapsLock=off NumLock=on ScrollLock=off`; with such words behind it,
//! it first puts them so.
#[allow(dead_code)]
mod shot;
use std::io::Write;
use std::os::windows::io::AsRawHandle;
use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;
use windows::Win32::Foundation::*;
use windows::Win32::System::Console::*;
use windows::Win32::System::DataExchange::*;
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::Win32::System::IO::*;
use windows::Win32::System::JobObjects::*;
use windows::Win32::System::Memory::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, w};

#[link(name = "kernel32")]
unsafe extern "system" { fn SetThreadExecutionState(flags: u32) -> u32; }
#[link(name = "ntdll")]
unsafe extern "system" { fn NtQueryInformationProcess(process: HANDLE, what: u32, into: *mut u8, size: u32, needed: *mut u32) -> i32; }

/// What the clipboard held, each format as bytes. Pictures come as plain bytes
/// too (CF_DIB); what only lives as a drawing handle Windows makes again from those.
type Held = Vec<(u32, Vec<u8>)>;
struct Before { clip: Option<Held>, seq: u32, down: Vec<u16>, lit: Lit, job: isize }
static BEFORE: OnceLock<Before> = OnceLock::new();
static OVER: Mutex<bool> = Mutex::new(false);
/// The number of the program this one started.
static OWN: OnceLock<u32> = OnceLock::new();

fn open() -> bool { (0..200).any(|_| { let ok = unsafe { OpenClipboard(None) }.is_ok(); if !ok { std::thread::sleep(Duration::from_millis(5)) } ok }) }
fn clipboard() -> Option<Held> {
    if !open() { return None }
    let mut out = vec![];
    unsafe {
        let mut f = EnumClipboardFormats(0);
        while f != 0 {
            // Handles to drawings, and formats a program keeps to itself.
            let bytes = !matches!(f, 2 | 3 | 9 | 14) && !(0x80..0x400).contains(&f);
            if bytes && let Ok(d) = GetClipboardData(f) {
                let g = HGLOBAL(d.0);
                let p = GlobalLock(g) as *const u8;
                if !p.is_null() { out.push((f, std::slice::from_raw_parts(p, GlobalSize(g)).to_vec())); let _ = GlobalUnlock(g); }
            }
            f = EnumClipboardFormats(f);
        }
        let _ = CloseClipboard();
    }
    Some(out)
}
fn put_back(held: &Held) -> bool {
    if !open() { return false }
    unsafe {
        let mut ok = EmptyClipboard().is_ok();
        for (f, bytes) in held {
            let Ok(g) = GlobalAlloc(GMEM_MOVEABLE, bytes.len().max(1)) else { ok = false; continue };
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), GlobalLock(g) as *mut u8, bytes.len());
            let _ = GlobalUnlock(g);
            ok &= SetClipboardData(*f, Some(HANDLE(g.0))).is_ok();
        }
        let _ = CloseClipboard();
        ok
    }
}
/// Keys and mouse buttons. Not Shift, Ctrl and Alt without a side: letting go of a side's does those.
fn down() -> Vec<u16> { (1u16..0xFF).filter(|k| !matches!(k, 3 | 0x10..=0x12) && unsafe { GetAsyncKeyState(*k as i32) } < 0).collect() }
fn let_go(keys: &[u16]) {
    let list: Vec<INPUT> = keys.iter().map(|k| {
        let button = match k { 1 => Some((MOUSEEVENTF_LEFTUP, 0)), 2 => Some((MOUSEEVENTF_RIGHTUP, 0)), 4 => Some((MOUSEEVENTF_MIDDLEUP, 0)), 5 | 6 => Some((MOUSEEVENTF_XUP, *k as u32 - 4)), _ => None };
        match button {
            Some((flags, data)) => INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: MOUSEINPUT { dwFlags: flags, mouseData: data, ..Default::default() } } },
            None => INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VIRTUAL_KEY(*k), wScan: unsafe { MapVirtualKeyW(*k as u32, MAPVK_VK_TO_VSC) } as u16, dwFlags: KEYEVENTF_KEYUP, ..Default::default() } } },
        }
    }).collect();
    if !list.is_empty() { unsafe { SendInput(&list, size_of::<INPUT>() as i32) }; }
}

type Lit = [bool; 3];
const LOCKS: [(&str, VIRTUAL_KEY); 3] = [("CapsLock", VK_CAPITAL), ("NumLock", VK_NUMLOCK), ("ScrollLock", VK_SCROLL)];
/// Which lights are on. A thread learns of it as it first asks, and again only with input of its own: a new one each time.
fn lit() -> Lit { std::thread::spawn(|| LOCKS.map(|(_, k)| unsafe { GetKeyState(k.0 as i32) } & 1 != 0)).join().unwrap_or_default() }
fn words(l: Lit) -> String { LOCKS.iter().zip(l).map(|((name, _), on)| format!("{name}={}", if on { "on" } else { "off" })).collect::<Vec<_>>().join(" ") }
/// Presses each key whose light is wrong, as long as `ours` says that a window of the test's has the front:
/// a program can't set a light but by its key, and that key must reach nobody else.
fn relight(want: Lit, ours: impl Fn() -> bool, wait: impl Fn(u64)) {
    let tap = |k: VIRTUAL_KEY| {
        if !ours() { return }
        for up in [false, true] {
            let flags = if k == VK_NUMLOCK { KEYEVENTF_EXTENDEDKEY } else { Default::default() } | if up { KEYEVENTF_KEYUP } else { Default::default() };
            let one = INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: k, wScan: unsafe { MapVirtualKeyW(k.0 as u32, MAPVK_VK_TO_VSC) } as u16, dwFlags: flags, ..Default::default() } } };
            unsafe { SendInput(&[one], size_of::<INPUT>() as i32) };
            wait(40);
        }
        wait(80);
    };
    for (i, (_, k)) in LOCKS.iter().enumerate() { if lit()[i] != want[i] { tap(*k) } }
    // Windows can be set to turn Caps Lock off by Shift only.
    if lit()[0] && !want[0] { tap(VK_SHIFT) }
}
/// In a small window of its own, which has the front for a moment. Never beside the real game.
fn relight_here(want: Lit) -> Result<(), String> {
    if lit() == want { return Ok(()) }
    if game_on() { return Err("Path of Exile runs".into()) }
    unsafe extern "system" fn shows(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT { unsafe { DefWindowProcW(h, m, w, l) } }
    let wait = |ms: u64| {
        let until = std::time::Instant::now() + Duration::from_millis(ms);
        while std::time::Instant::now() < until {
            let mut m = MSG::default();
            while unsafe { PeekMessageW(&mut m, None, 0, 0, PM_REMOVE) }.as_bool() { unsafe { DispatchMessageW(&m) }; }
            std::thread::sleep(Duration::from_millis(5));
        }
    };
    unsafe {
        let was = GetForegroundWindow();
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(shows), lpszClassName: w!("WokeLights"), ..Default::default() });
        let (w, h, _) = screen();
        let own = CreateWindowExW(WS_EX_TOPMOST, w!("WokeLights"), w!("Woke test: the keyboard's lights"), WS_POPUP | WS_VISIBLE, w / 2 - 100, h / 2 - 50, 200, 100, None, None, None, None).map_err(|e| e.message())?;
        let front = || GetForegroundWindow() == own;
        let _ = SetForegroundWindow(own);
        wait(200);
        // Windows may refuse that. A real click on it does it, if nothing lies over it and no button is down.
        let (at, mut mouse) = (POINT { x: w / 2, y: h / 2 }, POINT::default());
        if !front() && !down().iter().any(|k| *k < 7) && GetCursorPos(&mut mouse).is_ok() {
            let _ = SetCursorPos(at.x, at.y);
            let mut now = POINT::default();
            if WindowFromPoint(at) == own && GetCursorPos(&mut now).is_ok() && now == at {
                let click = [MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP].map(|flags| INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: MOUSEINPUT { dwFlags: flags, ..Default::default() } } });
                SendInput(&click, size_of::<INPUT>() as i32);
                wait(200);
            }
            let _ = SetCursorPos(mouse.x, mouse.y);
        }
        let had = front();
        relight(want, front, wait);
        if front() && !was.is_invalid() { let _ = SetForegroundWindow(was); }
        let _ = DestroyWindow(own);
        if lit() == want { Ok(()) } else if had { Err("the keys didn't change them".into()) } else { Err("Windows gave its window no front".into()) }
    }
}
/// The real game, not the copy of examples/acts.rs that goes under a name of its own.
fn game_on() -> bool {
    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return true };
        let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let (mut on, mut is) = (Process32FirstW(snap, &mut e).is_ok(), false);
        while on {
            let name = String::from_utf16_lossy(&e.szExeFile[..e.szExeFile.iter().position(|c| *c == 0).unwrap_or(e.szExeFile.len())]).to_lowercase();
            is |= name.starts_with("pathofexile") && name != "pathofexile_woketest.exe";
            on = Process32NextW(snap, &mut e).is_ok();
        }
        let _ = CloseHandle(snap);
        is
    }
}
/// `guard lights [CapsLock=off ...]`
fn lights(want: &[String]) {
    let now = lit();
    let to: Lit = std::array::from_fn(|i| want.iter().find_map(|w| w.strip_prefix(LOCKS[i].0)?.strip_prefix('=')).map_or(now[i], |v| v == "on"));
    if let Err(why) = relight_here(to) { println!("## lights not put back: {why}") }
    println!("## lights {}", words(lit()));
}

/// Ends all that was started and puts the PC right. Once, whoever comes first; the others wait for it.
fn finish() {
    let mut over = OVER.lock().unwrap_or_else(|e| e.into_inner());
    if std::mem::replace(&mut *over, true) { return }
    let Some(b) = BEFORE.get() else { return };
    // While the test's own window still has the front: afterwards one has to be opened for it.
    if lit() != b.lit { relight(b.lit, || held(b.job, shot::process(unsafe { GetForegroundWindow() })), |ms| std::thread::sleep(Duration::from_millis(ms))) }
    unsafe { let _ = TerminateJobObject(HANDLE(b.job as *mut _), 1); }
    std::thread::sleep(Duration::from_millis(300));
    let stuck: Vec<u16> = down().into_iter().filter(|k| !b.down.contains(k)).collect();
    let_go(&stuck);
    let clip = match &b.clip {
        _ if unsafe { GetClipboardSequenceNumber() } == b.seq => "untouched",
        Some(held) if put_back(held) => "put back",
        Some(_) => "LOST: another program holds it",
        None => "LOST: it couldn't be read at the start",
    };
    if let Err(why) = relight_here(b.lit) { println!("## lights not put back: {why}. They were {}, and are {}", words(b.lit), words(lit())) }
    println!("## left keys={stuck:?} clipboard={clip}");
    let _ = std::io::stdout().flush();
}
unsafe extern "system" fn stopped(_: u32) -> BOOL { finish(); std::process::exit(130) }

fn screen() -> (i32, i32, u32) { unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN), GetDpiForSystem()) } }
fn say_screen() { let (w, h, dpi) = screen(); println!("## screen {w} {h} {dpi}") }
fn held(job: isize, pid: u32) -> bool {
    unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).is_ok_and(|p| { let mut is = BOOL(0); let ok = IsProcessInJob(p, Some(HANDLE(job as *mut _)), &mut is).is_ok(); let _ = CloseHandle(p); ok && is.as_bool() }) }
}
/// Of the stand-in game's window, whichever test opened it, and only that: see shot/mod.rs.
fn picture(file: &str) -> Result<(), String> {
    let job = BEFORE.get().ok_or("nothing runs")?.job;
    let ours = |pid: u32| pid == std::process::id() || held(job, pid);
    let game = shot::windows().into_iter().find(|h| {
        let mut class = [0u16; 40];
        let n = unsafe { GetClassNameW(*h, &mut class) }.max(0) as usize;
        ["WokeGame", "WokeActsGame"].contains(&&*String::from_utf16_lossy(&class[..n])) && ours(shot::process(*h))
    }).ok_or("no stand-in game is open")?;
    shot::save(file, game, ours)
}

const APP: &str = "woke-app.exe";
/// A process: the name of its program, and its command line, empty if Windows doesn't say. None: it's gone already.
fn about(pid: u32) -> Option<(String, String)> {
    unsafe {
        let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let (mut path, mut n) = ([0u16; 1024], 1024);
        let named = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, windows::core::PWSTR(path.as_mut_ptr()), &mut n).is_ok();
        // A UNICODE_STRING, its text behind it (crates/app/src/memory.rs).
        let (mut buf, mut needed) = (vec![0u64; 8192], 0);
        let ok = NtQueryInformationProcess(p, 60, buf.as_mut_ptr().cast(), (buf.len() * 8) as u32, &mut needed) >= 0;
        let bytes = *buf.as_ptr().cast::<u16>() as usize;
        let line = if ok && 16 + bytes <= buf.len() * 8 { String::from_utf16_lossy(std::slice::from_raw_parts(buf.as_ptr().cast::<u8>().add(16).cast::<u16>(), bytes / 2)) } else { String::new() };
        let _ = CloseHandle(p);
        named.then(|| (String::from_utf16_lossy(&path[..n as usize]).rsplit('\\').next().unwrap_or_default().to_lowercase(), line))
    }
}
/// Ends all of it now: something runs that no test may be beside, or that is no test.
fn stop(why: &str) -> ! {
    println!("## stopped: {why}");
    finish();
    std::process::exit(4)
}
/// `test`: each process of the app has to say `--test`. Its text reader is the same program and
/// opens nothing but its model.
fn seen(pid: u32, test: bool) {
    let Some((name, mut line)) = about(pid) else { return println!("## came and went {pid}") };
    if name != APP { return }
    // Windows has no line yet, or none any more, for one that is just starting or ending.
    for _ in 0..20 {
        if !line.trim().is_empty() { break }
        std::thread::sleep(Duration::from_millis(5));
        match about(pid) { Some((_, l)) => line = l, None => break }
    }
    let has = |w: &str| line.split_whitespace().any(|x| x.trim_matches('"') == w);
    if has("--woke-reader") { return }
    println!("## app {pid} {}", line.replace(['\r', '\n'], " "));
    // The one started here got its `--test` from here, and keeps its number while this holds on to it.
    if test && line.trim().is_empty() && OWN.get() == Some(&pid) { return println!("## {pid} was started here with --test; its start line couldn't be read") }
    if test && line.trim().is_empty() { stop(&format!("the start line of a process of the app ({pid}) couldn't be read, so nobody knows whether it has --test")) }
    if test && !has("--test") { stop(&format!("a process of the app was started without --test: {line}")) }
}
/// Windows says of each process that comes into the job, also of one a process of ours starts.
fn follow(port: isize, test: bool) {
    const NEW_PROCESS: u32 = 6;
    loop {
        let (mut what, mut key, mut pid) = (0, 0, std::ptr::null_mut());
        if unsafe { GetQueuedCompletionStatus(HANDLE(port as *mut _), &mut what, &mut key, &mut pid, u32::MAX) }.is_err() { return }
        if what == NEW_PROCESS { seen(pid as usize as u32, test) }
    }
}
/// The real game, or, in a run with `--test`, a process of the app that got away from this one.
fn beside(job: isize, test: bool) {
    loop {
        unsafe {
            if let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) {
                let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
                let mut on = Process32FirstW(snap, &mut e).is_ok();
                while on {
                    let name = String::from_utf16_lossy(&e.szExeFile[..e.szExeFile.iter().position(|c| *c == 0).unwrap_or(e.szExeFile.len())]).to_lowercase();
                    let ours = || OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, e.th32ProcessID).is_ok_and(|p| { let mut is = BOOL(0); let ok = IsProcessInJob(p, Some(HANDLE(job as *mut _)), &mut is).is_ok(); let _ = CloseHandle(p); ok && is.as_bool() });
                    // examples/acts.rs copies itself under this name, for the game's own window beside another of its title.
                    let twin = name == "pathofexile_woketest.exe" && (ours() || about(e.th32ProcessID).is_none());
                    if name.starts_with("pathofexile") && !twin { stop(&format!("Path of Exile was started ({name})")) }
                    // One that just ended can't be asked any more.
                    if test && name == APP && !ours() && about(e.th32ProcessID).is_some() { stop("a process of the app runs that this one doesn't hold") }
                    on = Process32NextW(snap, &mut e).is_ok();
                }
                let _ = CloseHandle(snap);
            }
        }
        std::thread::sleep(Duration::from_millis(300));
    }
}

/// The program was started asleep, so nothing it starts is missed: off it goes.
fn go(pid: u32) -> bool {
    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0) else { return false };
        let mut e = THREADENTRY32 { dwSize: size_of::<THREADENTRY32>() as u32, ..Default::default() };
        let (mut on, mut went) = (Thread32First(snap, &mut e).is_ok(), false);
        while on {
            if e.th32OwnerProcessID == pid && let Ok(t) = OpenThread(THREAD_SUSPEND_RESUME, false, e.th32ThreadID) { went |= ResumeThread(t) != u32::MAX; let _ = CloseHandle(t); }
            on = Thread32Next(snap, &mut e).is_ok();
        }
        let _ = CloseHandle(snap);
        went
    }
}

fn main() {
    unsafe { let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2); }
    let a: Vec<String> = std::env::args().skip(1).collect();
    say_screen();
    let Some(program) = a.first() else { return };
    if program == "lights" { return lights(&a[1..]) }
    let job = unsafe {
        let job = CreateJobObjectW(None, None).expect("a job");
        let mut l = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        l.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        SetInformationJobObject(job, JobObjectExtendedLimitInformation, &l as *const _ as *const _, size_of_val(&l) as u32).expect("the job's limits");
        job
    };
    let test = a[1..].iter().any(|w| w == "--test");
    // Before anything is in it, so nothing is missed.
    let port = unsafe {
        let port = CreateIoCompletionPort(INVALID_HANDLE_VALUE, None, 0, 1).expect("a port");
        let to = JOBOBJECT_ASSOCIATE_COMPLETION_PORT { CompletionKey: std::ptr::null_mut(), CompletionPort: port };
        SetInformationJobObject(job, JobObjectAssociateCompletionPortInformation, &to as *const _ as *const _, size_of_val(&to) as u32).expect("the job's news");
        port.0 as isize
    };
    let _ = BEFORE.set(Before { clip: clipboard(), seq: unsafe { GetClipboardSequenceNumber() }, down: down(), lit: lit(), job: job.0 as isize });
    unsafe {
        let _ = SetConsoleCtrlHandler(Some(stopped), true);
        // Neither the PC nor its screen goes to sleep meanwhile.
        SetThreadExecutionState(0x8000_0003);
    }
    let mut child = match Command::new(program).args(&a[1..]).stdin(Stdio::piped()).creation_flags(CREATE_SUSPENDED.0).spawn() { Ok(c) => c, Err(e) => { println!("## failed {program}: {e}"); std::process::exit(3) } };
    let _ = OWN.set(child.id());
    if unsafe { AssignProcessToJobObject(job, HANDLE(child.as_raw_handle())) }.is_err() || !go(child.id()) { let _ = child.kill(); println!("## failed {program}: it couldn't be held on to"); std::process::exit(3) }
    std::thread::spawn(move || follow(port, test));
    let held = job.0 as isize;
    std::thread::spawn(move || beside(held, test));
    let mut into = child.stdin.take();
    std::thread::spawn(move || {
        for line in std::io::stdin().lines().map_while(Result::ok) {
            match line.strip_prefix("guard ").map(|l| l.split_once(' ').unwrap_or((l, ""))) {
                Some(("picture", file)) => match picture(file) { Ok(()) => println!("## picture taken"), Err(why) => println!("## no picture {}: {why}", file.rsplit(['/', '\\']).next().unwrap_or_default()) },
                Some(("screen", _)) => say_screen(),
                Some((what, _)) => println!("## guard doesn't know {what}"),
                None => if let Some(i) = &mut into { let _ = writeln!(i, "{line}"); let _ = i.flush(); },
            }
        }
        // Whoever asked is gone, or done. The program may end by itself on that.
        drop(into.take());
        std::thread::sleep(Duration::from_secs(3));
        finish();
        std::process::exit(0)
    });
    let code = child.wait().ok().and_then(|c| c.code()).unwrap_or(1);
    finish();
    std::process::exit(code)
}
