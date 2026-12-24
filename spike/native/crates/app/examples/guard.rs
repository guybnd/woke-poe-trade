//! Runs one program of a test and leaves the PC as it was, however it ends.
//!
//! `guard <program> [arguments]`
//!
//! Every program that one starts belongs to it too, and ends with this one, also
//! when this one is killed: Windows sees to that. At the end no key or button is
//! left down that wasn't before, and the clipboard holds what it did.
//! It ends when the program does, when its input ends, and on Ctrl+C.
//!
//! Its input goes to the program, but for lines that begin with `guard `:
//! `guard picture <file.png>` takes one of the whole screen, `guard screen` prints
//! `## screen <width> <height> <dots an inch>`. Its last line is `## left ...`: what it
//! had to put right.
//! With nothing to run it only prints the screen line.
use std::io::Write;
use std::os::windows::io::AsRawHandle;
use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Console::*;
use windows::Win32::System::DataExchange::*;
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::Win32::System::JobObjects::*;
use windows::Win32::System::Memory::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::BOOL;

#[link(name = "kernel32")]
unsafe extern "system" { fn SetThreadExecutionState(flags: u32) -> u32; }

/// What the clipboard held, each format as bytes. Pictures come as plain bytes
/// too (CF_DIB); what only lives as a drawing handle Windows makes again from those.
type Held = Vec<(u32, Vec<u8>)>;
struct Before { clip: Option<Held>, seq: u32, down: Vec<u16>, job: isize }
static BEFORE: OnceLock<Before> = OnceLock::new();
static OVER: Mutex<bool> = Mutex::new(false);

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

/// Ends all that was started and puts the PC right. Once, whoever comes first; the others wait for it.
fn finish() {
    let mut over = OVER.lock().unwrap_or_else(|e| e.into_inner());
    if std::mem::replace(&mut *over, true) { return }
    let Some(b) = BEFORE.get() else { return };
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
    println!("## left keys={stuck:?} clipboard={clip}");
    let _ = std::io::stdout().flush();
}
unsafe extern "system" fn stopped(_: u32) -> BOOL { finish(); std::process::exit(130) }

fn screen() -> (i32, i32, u32) { unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN), GetDpiForSystem()) } }
fn say_screen() { let (w, h, dpi) = screen(); println!("## screen {w} {h} {dpi}") }
fn picture(file: &str) -> Result<(), String> {
    let (w, h, _) = screen();
    let mut p = vec![0u8; (w * h * 4) as usize];
    unsafe {
        let s = GetDC(None);
        let dc = CreateCompatibleDC(Some(s));
        let bmp = CreateCompatibleBitmap(s, w, h);
        let old = SelectObject(dc, bmp.into());
        let ok = BitBlt(dc, 0, 0, w, h, Some(s), 0, 0, SRCCOPY | CAPTUREBLT);
        let mut info = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        let rows = GetDIBits(dc, bmp, 0, h as u32, Some(p.as_mut_ptr() as *mut _), &mut info, DIB_RGB_COLORS);
        SelectObject(dc, old);
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(dc);
        ReleaseDC(None, s);
        if ok.is_err() || rows != h { return Err("the screen couldn't be read".into()) }
    }
    for c in p.chunks_mut(4) { c.swap(0, 2); c[3] = 255 }
    image::save_buffer(file, &p, w as u32, h as u32, image::ColorType::Rgba8).map_err(|e| e.to_string())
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
    let job = unsafe {
        let job = CreateJobObjectW(None, None).expect("a job");
        let mut l = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        l.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        SetInformationJobObject(job, JobObjectExtendedLimitInformation, &l as *const _ as *const _, size_of_val(&l) as u32).expect("the job's limits");
        job
    };
    let _ = BEFORE.set(Before { clip: clipboard(), seq: unsafe { GetClipboardSequenceNumber() }, down: down(), job: job.0 as isize });
    unsafe {
        let _ = SetConsoleCtrlHandler(Some(stopped), true);
        // Neither the PC nor its screen goes to sleep meanwhile.
        SetThreadExecutionState(0x8000_0003);
    }
    let mut child = match Command::new(program).args(&a[1..]).stdin(Stdio::piped()).creation_flags(CREATE_SUSPENDED.0).spawn() { Ok(c) => c, Err(e) => { println!("## failed {program}: {e}"); std::process::exit(3) } };
    if unsafe { AssignProcessToJobObject(job, HANDLE(child.as_raw_handle())) }.is_err() || !go(child.id()) { let _ = child.kill(); println!("## failed {program}: it couldn't be held on to"); std::process::exit(3) }
    let mut into = child.stdin.take();
    std::thread::spawn(move || {
        for line in std::io::stdin().lines().map_while(Result::ok) {
            match line.strip_prefix("guard ").map(|l| l.split_once(' ').unwrap_or((l, ""))) {
                Some(("picture", file)) => println!("## picture {}", picture(file).err().unwrap_or("taken".into())),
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
