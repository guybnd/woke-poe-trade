//! Plays the game's part and the player's: a window that answers Ctrl+C with an
//! item's text, real key presses, and a clock on the pixels of the screen.
//!
//! `press <title> <items folder> <shots folder> <log word> <ready ms> -- <app> [args]`
//! The app is started with its output read here; it's ready once a line has the
//! log word (or after `ready ms` for one that prints nothing). The log word
//! `launch` measures only the start instead: the check key is pressed every
//! 200 ms until something shows, which asks the same of any app.
//! The log word `measure` waits `ready ms`, checks every item `PRESS_PASSES`
//! times and prints a line of JSON for each: ms from the key press to the first
//! changed pixel, to the contents being readable (the picture is within a tenth
//! of its final one) and to the last changed pixel. `PRESS_BAND=x,width` is the
//! part of the screen it watches, top to bottom; without it, it prints where the
//! window appeared (`band`) and measures nothing.
//! The log word `keys` plays a player's hotkeys instead: the dock, All tools, a chat
//! command, a stash search and the wheel, and says of each whether the game got what
//! it should. It ends with an error when one didn't.
//! The log word `long` plays a long session: `PRESS_CHECKS` price checks, the dock
//! opened and shut, and a browser window opened and shut, with a line that starts
//! `LONG` for what the app holds after each part.
//! The log word `reads` shows saved screenshots as the game and presses the keys of
//! the on-screen reads: see `reads` below and tools/reads/run.mjs.
//! It takes the keyboard and mouse: only for a machine nobody is using.
mod eye;
mod pointer;
use eye::Eye;
#[allow(dead_code)]
mod shot;
use shot::tree;
use woke_desktop::shot::Rect;
use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmFlush, DwmGetWindowAttribute};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::DataExchange::*;
use windows::Win32::System::Memory::*;
use windows::Win32::System::ProcessStatus::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, w};

static ITEM: Mutex<String> = Mutex::new(String::new());
/// How often an app has asked for the item's text: its key works.
static ASKED: AtomicU32 = AtomicU32::new(0);
/// What the game shows: a picture's rows as BGRA, its width and height.
static SCREEN: Mutex<Option<(Vec<u8>, i32, i32)>> = Mutex::new(None);
/// Keys the game was sent, with what a paste put in.
static GOT: Mutex<Vec<String>> = Mutex::new(vec![]);
/// Who has the clipboard open: the program's file name alone, for its folder may hold the player's name.
fn clipboard_holder() -> String {
    unsafe {
        let Ok(h) = GetOpenClipboardWindow() else { return "a program that doesn't say".into() };
        let mut pid = 0;
        GetWindowThreadProcessId(h, Some(&mut pid));
        let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return "a program Windows won't name".into() };
        let (mut path, mut n) = ([0u16; 1024], 1024);
        let got = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, windows::core::PWSTR(path.as_mut_ptr()), &mut n);
        let _ = CloseHandle(p);
        if got.is_err() { return "a program Windows won't name".into() }
        String::from_utf16_lossy(&path[..n as usize]).rsplit(['\\', '/']).next().unwrap_or_default().to_string()
    }
}
fn clipboard() -> String {
    unsafe {
        // A game that tries only once would have pasted nothing: the wait is told, and the runner puts it in the results.
        let (from, mut by) = (Instant::now(), None);
        let mut open = OpenClipboard(None).is_ok();
        while !open && from.elapsed() < Duration::from_millis(100) {
            by.get_or_insert_with(clipboard_holder);
            std::thread::sleep(Duration::from_millis(1));
            open = OpenClipboard(None).is_ok();
        }
        if let Some(by) = by { println!("the clipboard was busy {} ms, held by {by}{}", from.elapsed().as_millis(), if open { "" } else { ", and never came free" }) }
        if !open { return "?".into() }
        let text = GetClipboardData(13).ok().map(|h| { let p = GlobalLock(HGLOBAL(h.0)) as *const u16; let t = PCWSTR(p).to_string().unwrap_or_default(); let _ = GlobalUnlock(HGLOBAL(h.0)); t });
        let _ = CloseClipboard();
        text.unwrap_or_default()
    }
}
/// Puts words on the clipboard, as the stand-in's.
fn copied(words: &str) -> bool {
    let Some(h) = the_game() else { return false };
    let from = Instant::now();
    unsafe {
        while OpenClipboard(Some(h)).is_err() { if from.elapsed() > Duration::from_millis(500) { return false } std::thread::sleep(Duration::from_millis(2)) }
        let text: Vec<u16> = words.encode_utf16().chain([0]).collect();
        let _ = EmptyClipboard();
        let done = GlobalAlloc(GMEM_MOVEABLE, text.len() * 2).is_ok_and(|g| {
            std::ptr::copy_nonoverlapping(text.as_ptr(), GlobalLock(g) as *mut u16, text.len());
            let _ = GlobalUnlock(g);
            SetClipboardData(13, Some(HANDLE(g.0))).is_ok()
        });
        let _ = CloseClipboard();
        done
    }
}
/// The lights that are on, as the window's own thread knows them.
static LIT: Mutex<Vec<u16>> = Mutex::new(vec![]);
/// The game takes about this long to copy.
const COPY_MS: u64 = 8;

unsafe extern "system" fn game(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match m {
            WM_KEYDOWN if wp.0 == 0x43 && GetKeyState(VK_CONTROL.0 as i32) < 0 => {
                ASKED.fetch_add(1, Ordering::Relaxed);
                // Told each time it's asked, in order with its other keys: a copy asked twice is two.
                GOT.lock().unwrap().push("Ctrl+C".into());
                // Not SetTimer: that one only ticks every 16 ms.
                std::thread::sleep(Duration::from_millis(COPY_MS));
                let text: Vec<u16> = ITEM.lock().unwrap().encode_utf16().chain([0]).collect();
                // Another program may hold it for a moment.
                let from = Instant::now();
                let mut open = OpenClipboard(Some(h)).is_ok();
                while !open && from.elapsed() < Duration::from_millis(100) { std::thread::sleep(Duration::from_millis(1)); open = OpenClipboard(Some(h)).is_ok() }
                if from.elapsed() > Duration::from_millis(1) { println!("the clipboard was busy for {} ms, open: {open}", from.elapsed().as_millis()) }
                if open {
                    let _ = EmptyClipboard();
                    let g = GlobalAlloc(GMEM_MOVEABLE, text.len() * 2).unwrap();
                    std::ptr::copy_nonoverlapping(text.as_ptr(), GlobalLock(g) as *mut u16, text.len());
                    let _ = GlobalUnlock(g);
                    let _ = SetClipboardData(13, Some(HANDLE(g.0)));
                    let _ = CloseClipboard();
                }
            }
            WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MOUSEWHEEL if std::env::var_os("WOKE_CLICKS").is_some() => GOT.lock().unwrap().push(match m { WM_LBUTTONDOWN => "click", WM_RBUTTONDOWN => "right", _ => "wheel" }.into()),
            // The mouse's Back button alone.
            WM_XBUTTONDOWN if wp.0 >> 16 & 0xFFFF == 1 => GOT.lock().unwrap().push("back".into()),
            WM_KEYDOWN | WM_SYSKEYDOWN => {
                let vk = VIRTUAL_KEY(wp.0 as u16);
                let held = |k: VIRTUAL_KEY| GetKeyState(k.0 as i32) < 0;
                let name = match vk {
                    VK_CONTROL | VK_MENU | VK_SHIFT => return LRESULT(0),
                    VK_RETURN => "Enter".into(), VK_UP => "Up".into(), VK_ESCAPE => "Esc".into(), VK_LEFT => "Left".into(), VK_RIGHT => "Right".into(), VK_HOME => "Home".into(), VK_END => "End".into(),
                    _ => char::from_u32(vk.0 as u32).map_or("?".into(), |c| c.to_string()),
                };
                let mut line = format!("{}{name}", if held(VK_CONTROL) { "Ctrl+" } else { "" });
                if line == "Ctrl+V" { line = format!("paste[{}]", clipboard()) }
                GOT.lock().unwrap().push(line);
            }
            // Alt alone opens no menu here, as in the game.
            WM_SYSCOMMAND if wp.0 & 0xFFF0 == SC_KEYMENU as usize => {}
            WM_PAINT if SCREEN.lock().unwrap().is_some() => {
                let mut ps = PAINTSTRUCT::default();
                let dc = BeginPaint(h, &mut ps);
                if let Some((p, w, high)) = &*SCREEN.lock().unwrap() {
                    let info = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: *w, biHeight: -high, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
                    SetDIBitsToDevice(dc, 0, 0, *w as u32, *high as u32, 0, 0, 0, *high as u32, p.as_ptr() as *const _, &info, DIB_RGB_COLORS);
                }
                let _ = EndPaint(h, &ps);
            }
            _ => return DefWindowProcW(h, m, wp, lp),
        }
        LRESULT(0)
    }
}

/// The arrows and the block above them, not the number pad's: with Shift held Windows would let go of it for those.
fn side(k: VIRTUAL_KEY) -> KEYBD_EVENT_FLAGS { if matches!(k, VK_LEFT | VK_RIGHT | VK_UP | VK_DOWN | VK_HOME | VK_END | VK_PRIOR | VK_NEXT | VK_INSERT | VK_DELETE | VK_LWIN | VK_SNAPSHOT | VK_NUMLOCK) { KEYEVENTF_EXTENDEDKEY } else { Default::default() } }
/// The number pad's signs go in as the keys of a keyboard, not by what they mean: with Num Lock off Windows makes another key of one.
fn sign(k: VIRTUAL_KEY) -> KEYBD_EVENT_FLAGS { match k { VK_ADD | VK_SUBTRACT | VK_MULTIPLY | VK_DECIMAL => KEYEVENTF_SCANCODE, VK_DIVIDE => KEYEVENTF_SCANCODE | KEYEVENTF_EXTENDEDKEY, _ => Default::default() } }
fn press(keys: &[(VIRTUAL_KEY, bool)]) {
    let list: Vec<INPUT> = keys.iter().map(|(k, down)| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT {
        wVk: *k, wScan: unsafe { MapVirtualKeyW(k.0 as u32, MAPVK_VK_TO_VSC) } as u16, dwFlags: side(*k) | sign(*k) | if *down { Default::default() } else { KEYEVENTF_KEYUP }, time: 0, dwExtraInfo: 0,
    } } }).collect();
    unsafe { SendInput(&list, size_of::<INPUT>() as i32) };
}

/// The program in front if it isn't the test's: a key pressed now would be typed into it. The game minimised
/// gives the front to whatever lies under it.
fn foreign() -> Option<String> {
    static OURS: Mutex<Vec<u32>> = Mutex::new(vec![]);
    let h = unsafe { GetForegroundWindow() };
    if h.is_invalid() || [&GAME, &BESIDE].iter().any(|w| w.load(Ordering::SeqCst) == h.0 as isize) { return None }
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(h, Some(&mut pid)) };
    let mut ours = OURS.lock().unwrap();
    if !ours.contains(&pid) { *ours = of_test() }
    (!ours.contains(&pid)).then(front_name)
}

/// Moves the mouse as a hand would: a jump by SetCursorPos never reaches a mouse hook.
fn nudge(dx: i32, dy: i32) {
    let one = INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: MOUSEINPUT { dx, dy, dwFlags: MOUSEEVENTF_MOVE, ..Default::default() } } };
    unsafe { SendInput(&[one], size_of::<INPUT>() as i32) };
}

/// The screen's pixels, as BGRA rows.
fn grab(x: i32, y: i32, w: i32, h: i32) -> Vec<u8> { grab_as(x, y, w, h, SRCCOPY | CAPTUREBLT) }
fn grab_as(x: i32, y: i32, w: i32, h: i32, op: ROP_CODE) -> Vec<u8> {
    unsafe {
        let screen = GetDC(None);
        let dc = CreateCompatibleDC(Some(screen));
        let bmp = CreateCompatibleBitmap(screen, w, h);
        let old = SelectObject(dc, bmp.into());
        let _ = BitBlt(dc, 0, 0, w, h, Some(screen), x, y, op);
        let mut info = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        let mut out = vec![0u8; (w * h * 4) as usize];
        GetDIBits(dc, bmp, 0, h as u32, Some(out.as_mut_ptr() as *mut _), &mut info, DIB_RGB_COLORS);
        SelectObject(dc, old);
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(dc);
        ReleaseDC(None, screen);
        out
    }
}
/// Only of the stand-in's window. Says why when there's none.
fn save(path: &str) -> Option<Rect> {
    let ours = of_test();
    let done = shot::take(HWND(GAME.load(Ordering::SeqCst) as *mut _), |p| ours.contains(&p)).and_then(|p| shot::write(path, p.at.w, &p.pixels).map(|_| p.at));
    done.map_err(|why| println!("no picture {}: {why}", path.rsplit(['/', '\\']).next().unwrap_or_default())).ok()
}

/// All that runs for this test, also what a process that has ended started: those in one job with
/// this one (guard.exe's), or, without a guard, what came of this process.
fn of_test() -> Vec<u32> {
    use windows::Win32::System::JobObjects::*;
    let mut all = tree(std::process::id());
    #[repr(C)]
    struct List { all: u32, here: u32, ids: [usize; 512] }
    let mut l = List { all: 0, here: 0, ids: [0; 512] };
    if unsafe { QueryInformationJobObject(None, JobObjectBasicProcessIdList, &mut l as *mut _ as *mut _, size_of::<List>() as u32, None) }.is_ok() {
        all.extend(l.ids[..(l.here as usize).min(512)].iter().map(|p| *p as u32));
    }
    all
}
/// Those of them that are the app itself, not its browser.
fn apps() -> Vec<u32> {
    let name = |pid| unsafe {
        // Without the second right the wait below fails for a program that runs, and none is found.
        let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE, false, pid).ok()?;
        let (mut path, mut n) = ([0u16; 1024], 1024);
        let ok = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, windows::core::PWSTR(path.as_mut_ptr()), &mut n).is_ok() && WaitForSingleObject(p, 0) == WAIT_TIMEOUT;
        let _ = CloseHandle(p);
        ok.then(|| String::from_utf16_lossy(&path[..n as usize]).to_lowercase())
    };
    of_test().into_iter().filter(|p| name(*p).is_some_and(|n| n.ends_with("\\woke-app.exe"))).collect()
}

/// The app and every process it started: (working set, private) in MB.
fn memory(root: u32) -> (u64, u64) {
    let tree = tree(root);
    unsafe {
        let mut sum = (0, 0);
        for pid in &tree {
            let Ok(h) = OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_VM_READ, false, *pid) else { continue };
            let mut c = PROCESS_MEMORY_COUNTERS_EX::default();
            if GetProcessMemoryInfo(h, &mut c as *mut _ as *mut _, size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32).is_ok() {
                sum.0 += c.WorkingSetSize as u64 >> 20;
                sum.1 += c.PrivateUsage as u64 >> 20;
            }
            let _ = CloseHandle(h);
        }
        println!("memory: {} processes, working set {} MB, private {} MB", tree.len(), sum.0, sum.1);
        sum
    }
}

#[link(name = "kernel32")]
unsafe extern "system" { fn SetThreadExecutionState(flags: u32) -> u32; }

/// Whether the keys would reach the stand-in. Focus left in the app's own window
/// goes back to it; anything else in front is somebody using the PC.
fn in_front(h: isize, app: u32) -> bool {
    let front = unsafe { GetForegroundWindow() };
    if front.0 as isize == h { return true }
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(front, Some(&mut pid)) };
    if !front.is_invalid() && !tree(app).contains(&pid) {
        let (mut title, mut class) = ([0u16; 80], [0u16; 80]);
        let (t, c) = unsafe { (GetWindowTextW(front, &mut title), GetClassNameW(front, &mut class)) };
        println!("in front: \"{}\" ({}), process {pid}", String::from_utf16_lossy(&title[..t.max(0) as usize]), String::from_utf16_lossy(&class[..c.max(0) as usize]));
        return false
    }
    unsafe { let _ = SetForegroundWindow(HWND(h as *mut _)); }
    std::thread::sleep(Duration::from_millis(200));
    unsafe { GetForegroundWindow() }.0 as isize == h
}
/// The run stops for good when the PC is in use.
const IN_USE: i32 = 5;

/// Somebody touched the PC since the last start's own keys, `PRESS_QUIET` ms ago.
fn touched() -> bool {
    let Some(quiet) = std::env::var("PRESS_QUIET").ok().and_then(|q| q.parse::<u32>().ok()) else { return false };
    let mut l = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
    unsafe { let _ = GetLastInputInfo(&mut l); }
    unsafe { windows::Win32::System::SystemInformation::GetTickCount() }.wrapping_sub(l.dwTime) + 60 < quiet
}

struct Kill(Child);
impl Drop for Kill { fn drop(&mut self) { let _ = self.0.kill(); } }

/// How far two pictures are apart, summed over their pixels.
fn apart(a: &[u8], b: &[u8]) -> u64 { a.iter().zip(b).map(|(a, b)| a.abs_diff(*b) as u64).sum() }

/// How far `one` still is from `end`, and how far the start was: on the window's own
/// pixels alone. The game behind it is also shaded, a little and a little later.
fn left(before: &[u8], one: &[u8], end: &[u8]) -> (u64, u64) {
    let mut sum = (0, 0);
    for ((b, o), e) in before.chunks_exact(4).zip(one.chunks_exact(4)).zip(end.chunks_exact(4)) {
        let whole = apart(&b[..3], &e[..3]);
        if whole > 75 { sum.0 += apart(&o[..3], &e[..3]); sum.1 += whole }
    }
    sum
}
/// The first picture within a tenth of the finished one.
fn readable(before: &[u8], seen: &[(Duration, Vec<u8>)]) -> Option<Duration> {
    let end = &seen.last()?.1;
    seen.iter().find(|s| { let (far, whole) = left(before, &s.1, end); far * 10 <= whole }).map(|s| s.0)
}
fn band() -> Option<(i32, i32)> { std::env::var("PRESS_BAND").ok().and_then(|b| { let (x, w) = b.split_once(',')?; Some((x.parse().ok()?, w.parse().ok()?)) }) }

/// What of the watched column is the stand-in's, if a picture may be taken.
fn of_band() -> Option<(Rect, Rect)> {
    use woke_desktop::shot::thinned;
    let ours = tree(std::process::id());
    let at = shot::place(HWND(GAME.load(Ordering::SeqCst) as *mut _), &|p| ours.contains(&p)).ok()?;
    let (x, w) = band()?;
    let column = Rect { x, y: 0, w, h: unsafe { GetSystemMetrics(SM_CYSCREEN) } };
    Some((thinned(column, eye::ROWS as i32), thinned(column.both(at)?, eye::ROWS as i32)))
}
/// One picture a press, taken `at` ms after it: reading the screen takes 31 ms
/// here and holds up what is drawn meanwhile, so a second one would already
/// measure the first. Earlier after a readable one, later after one that isn't:
/// that settles where half of them are. `go` starts what is timed.
fn settle(name: &str, count: usize, eye: &mut Eye, mut ready: impl FnMut(usize) -> bool, mut go: impl FnMut(), mut end: impl FnMut()) -> bool {
    let tag = std::env::var("PRESS_TAG").unwrap_or_default();
    let (mut at, mut step, mut was, mut empty) = (100f64, 32f64, None, None::<Vec<u8>>);
    for n in 0..count {
        if !ready(n) { return false }
        let place = of_band();
        let before = eye.look();
        let clean = apart(empty.get_or_insert_with(|| before.clone()), &before) < before.len() as u64 / 50;
        std::thread::sleep(Duration::from_millis(150));
        let t = Instant::now();
        go();
        // Sleep is coarse: the last bit is spun.
        while t.elapsed().as_secs_f64() * 1000. < at { if at - t.elapsed().as_secs_f64() * 1000. > 20. { std::thread::sleep(Duration::from_millis(1)) } else { std::hint::spin_loop() } }
        let (from, one, to) = (t.elapsed(), eye.look(), t.elapsed());
        std::thread::sleep(Duration::from_millis(800).saturating_sub(t.elapsed()));
        let whole = eye.look();
        end();
        let all = apart(&before, &whole);
        let shown = all > before.len() as u64 / 2;
        let (far, own) = left(&before, &one, &whole);
        let there = shown && far * 10 <= own;
        // Neither the empty game nor the finished check: something else was seen.
        let odd = shown && !there && far * 50 < own * 49;
        if odd || !clean {
            let name = format!("{}-{n}.png", if odd { "odd" } else { "unclean" });
            // It was taken a moment ago: the stand-in has to have been free before it and still be.
            let saved = place.filter(|_| of_band() == place).and_then(|(all, own)| shot::write(&name, own.w, &woke_desktop::shot::crop(if odd { &one } else { &before }, all, own)?).ok());
            if saved.is_none() { println!("no picture {name}: the stand-in wasn't alone in front") }
        }
        println!("{{{tag}\"odd\":{odd},\"settle\":\"{name}\",\"n\":{},\"at\":{:.1},\"took\":{:.1},\"shown\":{shown},\"clean\":{clean},\"there\":{there},\"step\":{step}}}", n + 1, from.as_secs_f64() * 1000., (to - from).as_secs_f64() * 1000.);
        if !shown || !clean { continue }
        if was.is_some_and(|w| w != there) { step = (step / 2.).max(3.) }
        was = Some(there);
        at = (at + if there { -step } else { step }).clamp(1., 700.);
    }
    true
}
fn sweep(files: &[std::path::PathBuf], count: usize, (sw, sh): (i32, i32), h: isize, app: u32) -> bool {
    let (x, w) = band().unwrap();
    let mut eye = Eye::new(x, w, sh);
    settle("check", count, &mut eye, |n| {
        *ITEM.lock().unwrap() = std::fs::read_to_string(&files[n % files.len()]).unwrap();
        unsafe { let _ = SetCursorPos(sw * 3 / 4 + (n as i32 % 5) * 9, sh / 2); }
        std::thread::sleep(Duration::from_millis(300));
        if !in_front(h, app) { return false }
        press(&[(VK_CONTROL, true)]);
        std::thread::sleep(Duration::from_millis(30));
        true
    }, || press(&[(VIRTUAL_KEY(0x44), true), (VIRTUAL_KEY(0x44), false)]), || {
        press(&[(VK_CONTROL, false)]);
        for _ in 0..10 { nudge(16, 16); std::thread::sleep(Duration::from_millis(8)); }
        std::thread::sleep(Duration::from_millis(250));
    })
}

fn measure(files: &[std::path::PathBuf], shots: &str, (sw, sh): (i32, i32), h: isize, app: u32) -> bool {
    let band = band();
    let passes: usize = std::env::var("PRESS_PASSES").ok().and_then(|p| p.parse().ok()).unwrap_or(1);
    let tag = std::env::var("PRESS_TAG").unwrap_or_default();
    let (mut n, mut empty) = (0, None::<Vec<u8>>);
    let mut eye = band.map(|(x, w)| Eye::new(x, w, sh));
    if let Some(e) = &eye { println!("exact frame times: {}", e.exact()) }
    for pass in 0..passes {
        for f in files {
            *ITEM.lock().unwrap() = std::fs::read_to_string(f).unwrap();
            unsafe { let _ = SetCursorPos(sw * 3 / 4 + (n % 5) * 9, sh / 2); }
            std::thread::sleep(Duration::from_millis(300));
            if !in_front(h, app) { return false }
            // The window stands left of the mouse.
            let look = |eye: &mut Option<Eye>| match eye { Some(e) => e.look(), None => grab(0, 0, sw * 2 / 3, sh) };
            // The last check's window is gone first.
            let mut before = look(&mut eye);
            for _ in 0..40 { if empty.as_ref().is_none_or(|e| *e == before) { break } std::thread::sleep(Duration::from_millis(50)); before = look(&mut eye); }
            let clean = *empty.get_or_insert_with(|| before.clone()) == before;
            press(&[(VK_CONTROL, true)]);
            std::thread::sleep(Duration::from_millis(30));
            let t = Instant::now();
            press(&[(VIRTUAL_KEY(0x44), true), (VIRTUAL_KEY(0x44), false)]);
            let (seen, looks) = match &mut eye { Some(e) => e.watch(t, &before, 400), None => { std::thread::sleep(Duration::from_millis(1500)); let now = look(&mut None); (if now == before { vec![] } else { vec![(t.elapsed(), now)] }, 1) } };
            let name = f.file_stem().unwrap().to_string_lossy().into_owned();
            if pass == 0 { save(&format!("{shots}/{name}.png")); }
            press(&[(VK_CONTROL, false)]);
            for _ in 0..10 { nudge(16, 16); std::thread::sleep(Duration::from_millis(8)); }
            std::thread::sleep(Duration::from_millis(300));
            n += 1;
            let ms = |d: Duration| (d.as_secs_f64() * 10000.).round() / 10.;
            let Some((last, end)) = seen.last() else { println!("{{{tag}\"item\":\"{name}\",\"pass\":{pass},\"n\":{n},\"clean\":{clean},\"shown\":false}}"); continue };
            if band.is_none() {
                let w = sw * 2 / 3;
                // Columns where half the window's height changed: its body, not its shadow.
                let cols: Vec<i32> = (0..w).filter(|x| (0..sh).filter(|y| { let i = ((y * w + x) * 4) as usize; apart(&before[i..i + 3], &end[i..i + 3]) > 24 }).count() as i32 > sh / 5).collect();
                if let (Some(a), Some(b)) = (cols.first(), cols.last()) { println!("band {a} {}", b - a + 1) }
                return true;
            }
            let readable = readable(&before, &seen).unwrap_or(*last);
            println!("{{{tag}\"item\":\"{name}\",\"pass\":{pass},\"n\":{n},\"clean\":{clean},\"shown\":true,\"first\":{},\"readable\":{},\"last\":{},\"steps\":{},\"looks\":{looks}}}", ms(seen[0].0), ms(readable), ms(*last), seen.len());
        }
    }
    true
}

/// The × of the Regex library on a 1024x768 screen, where it opens first.
const CROSS: (i32, i32) = (336, 107);

/// Every hotkey a player has at a first start, and those the test sets.
fn play(shots: &str, item: &str, (sw, sh): (i32, i32), h: isize, app: u32) -> bool {
    let k = |c: u16| VIRTUAL_KEY(c);
    let wait = |ms| std::thread::sleep(Duration::from_millis(ms));
    let combo = |keys: &[VIRTUAL_KEY]| {
        press(&keys.iter().map(|k| (*k, true)).collect::<Vec<_>>());
        wait(40);
        press(&keys.iter().rev().map(|k| (*k, false)).collect::<Vec<_>>());
    };
    let front = || unsafe { GetForegroundWindow() }.0 as isize == h;
    let got = || std::mem::take(&mut *GOT.lock().unwrap()).join(" ");
    let mut fine = true;
    let mut say = |what: &str, ok: bool, saw: String| { fine &= ok; println!("{} {what}{}", if ok { "PASS" } else { "FAIL" }, if saw.is_empty() { saw } else { format!(": {saw}") }) };
    let shot = |name: &str| { save(&format!("{shots}/{name}.png")); };
    let click = |x: i32, y: i32| {
        unsafe { let _ = SetCursorPos(x, y); }
        nudge(1, 0);
        wait(120);
        for flag in [MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP] {
            let one = INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: MOUSEINPUT { dwFlags: flag, ..Default::default() } } };
            unsafe { SendInput(&[one], size_of::<INPUT>() as i32) };
            wait(40);
        }
        wait(500);
    };
    // The dock is on the left, a tenth down; its look at the first start's size.
    let row = || grab(0, sh / 10, 50, sh / 2);
    unsafe { let _ = SetCursorPos(sw / 2, sh / 2); }
    let bare = row();
    got();
    combo(&[VK_SHIFT, VK_SPACE]);
    wait(700);
    shot("dock");
    say("Shift + Space opens the overlay with the dock", !front() && row() != bare, String::new());
    // All tools: the second sign down.
    let tools = (sh as f64 * 0.105) as i32 + 94;
    let before = grab(sw / 2, sh / 10, 200, sh / 2);
    click(27, tools);
    shot("all-tools");
    say("All tools opens on a click", grab(sw / 2, sh / 10, 200, sh / 2) != before, String::new());
    for c in "MAP".bytes() { combo(&[k(c as u16)]); wait(40) }
    wait(300);
    shot("all-tools-map");
    combo(&[VK_ESCAPE]);
    wait(400);
    say("Escape shuts All tools, not the overlay", !front() && grab(sw / 2, sh / 10, 200, sh / 2) == before, String::new());
    combo(&[VK_ESCAPE]);
    wait(600);
    say("Escape again goes back to the game", front() && row() == bare, String::new());
    combo(&[VK_SHIFT, VK_SPACE]);
    wait(600);
    let up = !front();
    combo(&[VK_SHIFT, VK_SPACE]);
    wait(600);
    say("Shift + Space opens it and shuts it", up && front() && row() == bare, String::new());
    combo(&[VK_SHIFT, VK_SPACE]);
    wait(600);
    click(sw / 2, sh * 3 / 4);
    say("A click beside everything goes back to the game", front() && row() == bare, String::new());
    // A tool that isn't native: a browser window, there only while it's open.
    let spot = || grab(150, 200, 200, 300);
    let bare_spot = spot();
    let alone = tree(app).len();
    combo(&[VK_SHIFT, VK_SPACE]);
    wait(600);
    let shaded = spot();
    click(27, tools);
    for c in "REGEX".bytes() { combo(&[k(c as u16)]); wait(40) }
    wait(300);
    click(743, 204);
    let asked = Instant::now();
    let mut shown = None;
    // Its window lies over All tools, or takes its place: the picture settles on something new.
    while asked.elapsed() < Duration::from_secs(15) && shown.is_none() {
        wait(20);
        if tree(app).len() > alone && spot() != shaded { shown = Some(asked.elapsed()) }
    }
    wait(3000);
    shot("tool");
    let tool = spot();
    say("The Regex library opens from All tools", shown.is_some() && tool != shaded && !front(), format!("{} browser processes", tree(app).len() - alone));
    click(sw * 3 / 4, sh * 3 / 4);
    wait(500);
    shot("tool-away");
    say("A click beside it goes back to the game, and it's out of sight", front() && spot() == bare_spot, String::new());
    combo(&[VK_SHIFT, VK_SPACE]);
    wait(900);
    shot("tool-back");
    say("Shift + Space brings it back", !front() && spot() != shaded, String::new());
    click(300, 157);
    for c in "FLEC".bytes() { combo(&[k(c as u16)]); wait(40) }
    wait(500);
    shot("tool-typed");
    say("It takes typing", spot() != tool, String::new());
    combo(&[VK_ESCAPE]);
    wait(700);
    say("Escape in it goes back to the game", front() && spot() == bare_spot, String::new());
    combo(&[VK_SHIFT, VK_SPACE]);
    wait(900);
    click(CROSS.0, CROSS.1);
    let shut = Instant::now();
    while tree(app).len() > alone && shut.elapsed() < Duration::from_secs(15) { wait(100) }
    shot("tool-shut");
    say("Its × closes it, and the browser with it", tree(app).len() == alone && spot() == shaded && !front(), format!("{} processes left over after {} ms", tree(app).len() - alone, shut.elapsed().as_millis()));
    combo(&[VK_SHIFT, VK_SPACE]);
    wait(600);
    let typed = got();
    say("The game got none of those keys", typed.is_empty(), typed);

    combo(&[VK_F5]);
    wait(700);
    let saw = got();
    say("F5 types /hideout in the chat", saw == "Enter paste[/hideout] Enter Enter Up Up Esc", saw);
    wait(300);
    let wheel = |by: i32| {
        press(&[(VK_CONTROL, true)]);
        wait(120);
        let one = INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: MOUSEINPUT { dwFlags: MOUSEEVENTF_WHEEL, mouseData: by as u32, ..Default::default() } } };
        unsafe { SendInput(&[one], size_of::<INPUT>() as i32) };
        wait(200);
        press(&[(VK_CONTROL, false)]);
        wait(150);
    };
    unsafe { let _ = SetCursorPos(sw * 3 / 4, sh / 2); }
    wheel(-120);
    wheel(120);
    let saw = got();
    say("Ctrl + wheel turns the stash's tabs", saw == "Ctrl+Right Ctrl+Left", saw);
    unsafe { let _ = SetCursorPos(sh / 4, sh / 2); }
    wheel(-120);
    let saw = got();
    say("Over the stash the wheel is left to the game", saw.is_empty(), saw);

    // The stay-open check: Ctrl held, a second D must not reach the game as a plain D.
    *ITEM.lock().unwrap() = item.into();
    unsafe { let _ = SetCursorPos(sw * 3 / 4, sh / 2); }
    wait(100);
    let asked = ASKED.load(Ordering::Relaxed);
    press(&[(VK_CONTROL, true)]);
    wait(40);
    // Twice, as an impatient hand does: at most one copy for each.
    for _ in 0..2 { combo(&[k(0x44)]); wait(120) }
    press(&[(VK_CONTROL, false)]);
    wait(1200);
    shot("check");
    say("The stay-open check opens with the keyboard", !front() && ASKED.load(Ordering::Relaxed) > asked, String::new());
    combo(&[VK_ESCAPE]);
    wait(600);
    let saw = got();
    say("Escape shuts it, and the game got no stray key", front() && matches!(saw.as_str(), "Ctrl+C" | "Ctrl+C Ctrl+C"), saw);

    // The loot filter: opened by name, then its stricter and looser keys, which only say a word at the foot of the screen.
    let before = grab(0, 0, sw, sh);
    combo(&[VK_SHIFT, VK_SPACE]);
    wait(500);
    click(27, (sh as f64 * 0.105) as i32 + 94);
    for c in "LOOT FILTER".bytes() { combo(&[k(c as u16)]); wait(20) }
    wait(300);
    combo(&[VK_RETURN]);
    wait(6000);
    shot("filter");
    say("Enter in All tools opens the loot filter", apart(&before, &grab(0, 0, sw, sh)) > before.len() as u64 / 4, String::new());
    combo(&[VK_ESCAPE]);
    wait(800);
    got();
    let foot = || grab(sw / 2 - 100, sh - 130, 200, 40);
    for (what, key) in [("stricter", 0xDD), ("looser", 0xDB)] {
        wait(5000);
        let bare = foot();
        combo(&[VK_MENU, k(key)]);
        wait(2500);
        shot(what);
        let saw = got();
        say(&format!("Alt + bracket makes the filter {what}, and the game keeps the keyboard"), front() && saw.is_empty() && apart(&bare, &foot()) > 0, saw);
    }
    fine
}

/// What the app holds: memory with everything it started, and what Windows counts for itself.
fn holds(what: &str, app: u32, from: Instant) {
    let (set, own) = memory(app);
    let (mut handles, mut drawing) = (0, 0);
    unsafe {
        if let Ok(h) = OpenProcess(PROCESS_QUERY_INFORMATION, false, app) {
            let _ = GetProcessHandleCount(h, &mut handles);
            drawing = GetGuiResources(h, GR_GDIOBJECTS) + GetGuiResources(h, GR_USEROBJECTS);
            let _ = CloseHandle(h);
        }
    }
    println!("LONG {what}: {own} MB of its own, {set} MB in use, {} processes, {handles} handles, {drawing} windows and drawing objects, {} s in", tree(app).len(), from.elapsed().as_secs());
}

fn long(files: &[std::path::PathBuf], shots: &str, (sw, sh): (i32, i32), h: isize, app: u32) -> bool {
    let wait = |ms| std::thread::sleep(Duration::from_millis(ms));
    let combo = |keys: &[VIRTUAL_KEY]| {
        press(&keys.iter().map(|k| (*k, true)).collect::<Vec<_>>());
        wait(40);
        press(&keys.iter().rev().map(|k| (*k, false)).collect::<Vec<_>>());
    };
    let click = |x: i32, y: i32| {
        unsafe { let _ = SetCursorPos(x, y); }
        nudge(1, 0);
        wait(100);
        for flag in [MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP] {
            let one = INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: MOUSEINPUT { dwFlags: flag, ..Default::default() } } };
            unsafe { SendInput(&[one], size_of::<INPUT>() as i32) };
            wait(40);
        }
        wait(400);
    };
    let front = || unsafe { GetForegroundWindow() }.0 as isize == h;
    let from = Instant::now();
    let count: usize = std::env::var("PRESS_CHECKS").ok().and_then(|n| n.parse().ok()).unwrap_or(300);
    holds("at rest", app, from);
    let mut opened = 0;
    for n in 0..count {
        if !in_front(h, app) { println!("LONG stopped: something else is in front"); return false }
        *ITEM.lock().unwrap() = std::fs::read_to_string(&files[n % files.len()]).unwrap();
        unsafe { let _ = SetCursorPos(sw * 3 / 4, sh / 2); }
        wait(60);
        let before = grab(0, 0, sw * 2 / 3, sh);
        press(&[(VK_CONTROL, true)]);
        wait(30);
        press(&[(VIRTUAL_KEY(0x44), true), (VIRTUAL_KEY(0x44), false)]);
        // Long enough for the listings, which take 0.2 s here.
        wait(700);
        if apart(&before, &grab(0, 0, sw * 2 / 3, sh)) > before.len() as u64 / 4 { opened += 1 }
        if n == 20 { save(&format!("{shots}/long-check.png")); }
        press(&[(VK_CONTROL, false)]);
        for _ in 0..10 { nudge(16, 16); wait(8) }
        wait(250);
        if (n + 1) % 50 == 0 { holds(&format!("{} price checks", n + 1), app, from) }
    }
    let mut fine = opened * 10 >= count * 9;
    println!("{} {opened} of {count} price checks came up", if fine { "PASS" } else { "FAIL" });
    for n in 1..=100 {
        combo(&[VK_SHIFT, VK_SPACE]);
        wait(250);
        combo(&[VK_SHIFT, VK_SPACE]);
        wait(250);
        if n % 50 == 0 { holds(&format!("dock opened and shut {n} times"), app, from) }
    }
    if !front() { combo(&[VK_ESCAPE]); wait(500) }
    // The loot filter's window: the first opening reads and builds the filter.
    let mut seen = 0;
    for n in 1..=50 {
        let before = grab(0, 0, sw, sh);
        combo(&[VK_SHIFT, VK_SPACE]);
        wait(400);
        click(27, (sh as f64 * 0.105) as i32 + 94);
        for c in "LOOT FILTER".bytes() { combo(&[VIRTUAL_KEY(c as u16)]); wait(20) }
        wait(200);
        combo(&[VK_RETURN]);
        wait(if n == 1 { 5000 } else { 700 });
        if apart(&before, &grab(0, 0, sw, sh)) > before.len() as u64 / 4 { seen += 1 }
        if n == 1 { save(&format!("{shots}/long-filter.png")); }
        if [1, 25, 50].contains(&n) { holds(&format!("loot filter open, time {n}"), app, from) }
        combo(&[VK_ESCAPE]);
        wait(500);
        if [1, 25, 50].contains(&n) { holds(&format!("loot filter shut, time {n}"), app, from) }
    }
    fine &= seen == 50;
    println!("{} the loot filter came up {seen} of 50 times", if seen == 50 { "PASS" } else { "FAIL" });
    if !front() { combo(&[VK_ESCAPE]); wait(500) }
    let (alone, mut left, mut up) = (tree(app).len(), 0, 0);
    for n in 1..=20 {
        combo(&[VK_SHIFT, VK_SPACE]);
        wait(500);
        click(27, (sh as f64 * 0.105) as i32 + 94);
        for c in "REGEX".bytes() { combo(&[VIRTUAL_KEY(c as u16)]); wait(30) }
        wait(250);
        click(743, 204);
        wait(2500);
        if tree(app).len() > alone { up += 1 }
        if [1, 10, 20].contains(&n) { holds(&format!("browser window open, time {n}"), app, from) }
        click(CROSS.0, CROSS.1);
        let shut = Instant::now();
        while tree(app).len() > alone && shut.elapsed() < Duration::from_secs(15) { wait(100) }
        if tree(app).len() > alone { left += 1 }
        combo(&[VK_ESCAPE]);
        wait(400);
        if [1, 10, 20].contains(&n) { holds(&format!("browser window shut, time {n}"), app, from) }
    }
    save(&format!("{shots}/long-end.png"));
    fine &= up == 20 && left == 0;
    println!("{} the browser window opened {up} of 20 times, and its browser stayed behind {left} times", if up == 20 && left == 0 { "PASS" } else { "FAIL" });
    wait(60_000);
    holds("a minute later", app, from);
    fine
}

/// Ends it all when another program came to the front: somebody wants their PC.
fn still_ours(app: u32) {
    let front = unsafe { GetForegroundWindow() };
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(front, Some(&mut pid)) };
    if front.is_invalid() || pid == std::process::id() || tree(app).contains(&pid) { return }
    let mut title = [0u16; 80];
    let t = unsafe { GetWindowTextW(front, &mut title) };
    println!("in front: \"{}\", process {pid}", String::from_utf16_lossy(&title[..t.max(0) as usize]));
    // Not `taskkill /T`: it goes by numbers alone, and could end somebody else's program.
    for pid in tree(app) { unsafe { if let Ok(p) = OpenProcess(PROCESS_TERMINATE, false, pid) { let _ = TerminateProcess(p, 1); let _ = CloseHandle(p); } } }
    std::process::exit(IN_USE)
}
/// Where to click on this screen: `PRESS_AT` is "x,y" of the tool's ×, the
/// filter's "Got it", the filter's × and the dock's All tools, with ; between.
fn spots(sh: i32) -> [(i32, i32); 4] {
    let given: Vec<(i32, i32)> = std::env::var("PRESS_AT").unwrap_or_default().split(';').filter_map(|p| { let (x, y) = p.split_once(',')?; Some((x.parse().ok()?, y.parse().ok()?)) }).collect();
    given.try_into().unwrap_or([CROSS, (240, 393), (994, 77), (27, (sh as f64 * 0.105) as i32 + 94)])
}

/// Everything else a player waits for, in either app: the dock, the loot filter,
/// and tools that are today's own page. The same clicks work in both. A line a
/// time, and the memory and the processor time while nothing is open.
fn actions(shots: &str, (sw, sh): (i32, i32), h: isize, app: u32) -> bool {
    let tag = std::env::var("PRESS_TAG").unwrap_or_default();
    let [cross, got_it, filter_cross, tools] = spots(sh);
    let wait = |ms| std::thread::sleep(Duration::from_millis(ms));
    let combo = |keys: &[VIRTUAL_KEY]| {
        press(&keys.iter().map(|k| (*k, true)).collect::<Vec<_>>());
        wait(40);
        press(&keys.iter().rev().map(|k| (*k, false)).collect::<Vec<_>>());
    };
    let click = |x: i32, y: i32| {
        unsafe { let _ = SetCursorPos(x, y); }
        nudge(1, 0);
        wait(120);
        for flag in [MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP] {
            let one = INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: MOUSEINPUT { dwFlags: flag, ..Default::default() } } };
            unsafe { SendInput(&[one], size_of::<INPUT>() as i32) };
            wait(40);
        }
    };
    // Only where the window comes: a picture of the whole screen takes long, and holds the app up.
    let u = |v: i32| v * sh / 768;
    let rail = (0, sh * 11 / 100, u(50), sh * 28 / 100);
    let (tool, middle) = ((cross.0 - u(200), cross.1 + u(20), u(190), u(200)), (sw / 2 - u(150), sh / 2 - u(60), u(300), u(120)));
    let look = |(x, y, w, h): (i32, i32, i32, i32)| grab(x, y, w, h);
    let away = |a: &[u8], b: &[u8], i: usize| apart(&a[i * 4..i * 4 + 3], &b[i * 4..i * 4 + 3]);
    // From `go` to a picture within a tenth of the final one, looked at only where
    // the final one differs from `bare`: what else goes or comes doesn't count.
    let time = |what: &str, area: (i32, i32, i32, i32), go: &dyn Fn()| -> bool {
        still_ours(app);
        let bare = look(area);
        let t = Instant::now();
        go();
        let mut seen: Vec<(Duration, Vec<u8>)> = vec![];
        loop {
            let p = look(area);
            let now = t.elapsed();
            if seen.last().is_none_or(|s| s.1 != p) { seen.push((now, p)) }
            if seen.len() > 300 { seen.drain(..100); }
            if now > Duration::from_secs(20) || now > Duration::from_millis(2500) && now - seen.last().unwrap().0 > Duration::from_millis(1200) { break }
            wait(1);
        }
        let end = seen.last().unwrap().1.clone();
        let there: Vec<usize> = (0..end.len() / 4).filter(|i| away(&bare, &end, *i) > 24).collect();
        let off = |p: &[u8]| there.iter().map(|i| away(p, &end, *i)).sum::<u64>();
        let whole = off(&bare);
        let up = there.len() * 10 > end.len() / 4;
        let at = seen.iter().find(|s| off(&s.1) * 10 <= whole).filter(|_| up).map(|s| s.0.as_secs_f64() * 1000.);
        println!("{{{tag}\"action\":\"{what}\",\"ms\":{}}}", at.map_or("null".into(), |ms| format!("{ms:.0}")));
        up
    };
    let held = |when: &str| {
        still_ours(app);
        let busy = || tree(app).iter().map(|p| cpu(*p)).sum::<u64>();
        let from = busy();
        wait(10_000);
        let used = busy().saturating_sub(from) as f64 / 10_000. / 100.;
        let (set, own) = memory(app);
        println!("{{{tag}\"idle\":\"{when}\",\"working\":{set},\"private\":{own},\"processes\":{},\"cpu\":{used:.2}}}", tree(app).len());
    };
    let find = |name: &str| {
        click(tools.0, tools.1);
        wait(700);
        for c in name.bytes() { combo(&[VIRTUAL_KEY(c as u16)]); wait(30) }
        wait(500);
    };
    let enter = || press(&[(VK_RETURN, true), (VK_RETURN, false)]);
    let open = |what: &str, name: &str, shot: &str, area| -> bool {
        find(name);
        let up = time(what, area, &enter);
        save(&format!("{shots}/{shot}.png"));
        up
    };
    held("nothing opened yet");
    if !in_front(h, app) { return false }
    let mut fine = true;
    for n in 0..6 {
        unsafe { let _ = SetCursorPos(sw / 2, sh / 2); }
        wait(300);
        fine &= time(if n == 0 { "dock, first time" } else { "dock, again" }, rail, &|| combo(&[VK_SHIFT, VK_SPACE]));
        if n == 0 { save(&format!("{shots}/act-dock.png")); }
        if n < 5 { combo(&[VK_ESCAPE]); wait(900) }
    }
    let alone = tree(app).len();
    for n in 0..4 {
        fine &= open(if n == 0 { "browser window, first time" } else { "browser window, again after closing" }, "REGEX", &format!("act-tool-{n}"), tool);
        if n == 0 { held("a browser window open") }
        let shut = Instant::now();
        click(cross.0, cross.1);
        while tree(app).len() > alone && shut.elapsed() < Duration::from_secs(4) { wait(20) }
        println!("{{{tag}\"left\":{},\"ms\":{:.0}}}", tree(app).len() as i64 - alone as i64, shut.elapsed().as_secs_f64() * 1000.);
        wait(2000);
    }
    save(&format!("{shots}/act-tool-shut.png"));
    combo(&[VK_ESCAPE]);
    wait(3000);
    held("the browser window shut");
    combo(&[VK_SHIFT, VK_SPACE]);
    wait(1500);
    fine &= open("browser window, again after closing", "REGEX", "act-tool-5", tool);
    fine &= open("browser window, beside another", "TRADE SEARCHES", "act-tool-second", (cross.0 + u(55), cross.1 + u(60), u(100), u(300)));
    combo(&[VK_ESCAPE]);
    wait(1500);
    // The filter last: what is left open doesn't lie over it.
    combo(&[VK_SHIFT, VK_SPACE]);
    wait(1500);
    for n in 0..4 {
        let clear = look(middle);
        fine &= open(if n == 0 { "loot filter, first time" } else { "loot filter, again" }, "LOOT FILTER", &format!("act-filter-{n}"), middle);
        if n == 3 { break }
        // The first-run tour lies over it: "Got it", then its own ×.
        click(got_it.0, got_it.1);
        wait(600);
        click(filter_cross.0, filter_cross.1);
        wait(700);
        combo(&[VK_ESCAPE]);
        wait(1200);
        let now = look(middle);
        save(&format!("{shots}/act-filter-shut.png"));
        if (0..now.len() / 4).filter(|i| away(&clear, &now, *i) > 90).count() * 20 > now.len() / 4 { println!("the filter didn't shut"); break }
        combo(&[VK_SHIFT, VK_SPACE]);
        wait(1500);
    }
    held("after all of it");
    fine
}
/// Processor time a program has used, in tenths of a microsecond.
fn cpu(pid: u32) -> u64 {
    use windows::Win32::Foundation::FILETIME;
    use windows::Win32::System::Threading::GetProcessTimes;
    unsafe {
        let Ok(h) = OpenProcess(PROCESS_QUERY_INFORMATION, false, pid) else { return 0 };
        let mut t = [FILETIME::default(); 4];
        let [a, b, k, u] = &mut t;
        let _ = GetProcessTimes(h, a, b, k, u);
        let _ = CloseHandle(h);
        [t[2], t[3]].iter().map(|t| (t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64).sum()
    }
}

/// The stand-in's window, its thread, and what that is asked for: a window belongs to its thread.
static GAME: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);
static THREAD: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static DONE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static TITLE: Mutex<String> = Mutex::new(String::new());
const LEAVE: u32 = WM_APP + 1;
const ENTER: u32 = WM_APP + 2;
const OTHER: u32 = WM_APP + 3;
const BACK_TO_GAME: u32 = WM_APP + 4;
const LIGHTS: u32 = WM_APP + 5;
/// Another program's window beside the game's, and the keys it was sent.
static BESIDE: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);
static BESIDE_GOT: Mutex<Vec<String>> = Mutex::new(vec![]);
unsafe extern "system" fn beside(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if matches!(m, WM_KEYDOWN | WM_SYSKEYDOWN) && !matches!(VIRTUAL_KEY(wp.0 as u16), VK_CONTROL | VK_MENU | VK_SHIFT) { BESIDE_GOT.lock().unwrap().push(format!("{:#x}", wp.0)) }
    unsafe { DefWindowProcW(h, m, wp, lp) }
}
fn ask_window(what: u32) {
    let was = DONE.load(Ordering::SeqCst);
    let _ = unsafe { PostThreadMessageW(THREAD.load(Ordering::SeqCst), what, WPARAM(0), LPARAM(0)) };
    let from = Instant::now();
    while DONE.load(Ordering::SeqCst) == was && from.elapsed() < Duration::from_secs(3) { std::thread::sleep(Duration::from_millis(10)) }
}
/// The loudest the program and all it started were, 0 to 1. None: nothing here plays sound.
/// What a muted page would play doesn't count, as nobody hears it.
fn sound(app: u32, long: Duration) -> Option<f32> {
    use windows::Win32::Media::Audio::Endpoints::IAudioMeterInformation;
    use windows::Win32::Media::Audio::{IAudioSessionControl2, IAudioSessionManager2, IMMDeviceEnumerator, MMDeviceEnumerator, eConsole, eRender};
    use windows::Win32::System::Com::{CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx};
    use windows::core::Interface;
    let mut top = 0f32;
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let all: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
        let sessions: IAudioSessionManager2 = all.GetDefaultAudioEndpoint(eRender, eConsole).ok()?.Activate(CLSCTX_ALL, None).ok()?;
        let from = Instant::now();
        while from.elapsed() < long {
            // A session is new once something first plays; so may be the process.
            let ours = family(app);
            let list = sessions.GetSessionEnumerator().ok()?;
            for i in 0..list.GetCount().unwrap_or(0) {
                let Ok(one) = list.GetSession(i) else { continue };
                if !one.cast::<IAudioSessionControl2>().and_then(|c| c.GetProcessId()).is_ok_and(|p| ours.contains(&p)) { continue }
                if let Ok(peak) = one.cast::<IAudioMeterInformation>().and_then(|m| m.GetPeakValue()) { top = top.max(peak) }
            }
            std::thread::sleep(Duration::from_millis(15));
        }
    }
    Some(top)
}
/// A program, what it started, and what those started.
fn family(app: u32) -> Vec<u32> {
    use windows::Win32::System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS};
    let mut all = vec![];
    unsafe {
        let Ok(s) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return vec![app] };
        let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut more = Process32FirstW(s, &mut e).is_ok();
        while more { all.push((e.th32ProcessID, e.th32ParentProcessID)); more = Process32NextW(s, &mut e).is_ok() }
        let _ = CloseHandle(s);
    }
    let mut ours = vec![app];
    let mut i = 0;
    while i < ours.len() { let p = ours[i]; ours.extend(all.iter().filter(|a| a.1 == p && !ours.contains(&a.0)).map(|a| a.0).collect::<Vec<_>>()); i += 1 }
    ours
}

/// The program in front, by its file's name.
fn front_name() -> String { woke_desktop::snip::in_front() }
/// "true" once `now` holds, or why it doesn't.
fn came(what: &str, now: impl Fn() -> bool) -> String {
    let from = Instant::now();
    while !now() && from.elapsed() < Duration::from_millis(600) { std::thread::sleep(Duration::from_millis(5)) }
    if now() { "true".into() } else { format!("false: {what}, in front is {}", Some(front_name()).filter(|n| !n.is_empty()).unwrap_or("nothing".into())) }
}
fn has_front(h: &std::sync::atomic::AtomicIsize) -> bool { let h = h.load(Ordering::SeqCst); h != 0 && unsafe { GetForegroundWindow() }.0 as isize == h }
/// The stand-in's window. None: it was shut.
fn the_game() -> Option<HWND> { Some(GAME.load(Ordering::SeqCst)).filter(|h| *h != 0).map(|h| HWND(h as *mut _)) }
fn kind(h: HWND) -> String { let mut class = [0u16; 80]; let n = unsafe { GetClassNameW(h, &mut class) }; String::from_utf16_lossy(&class[..n.max(0) as usize]) }
/// The kind of window that gets a click where the mouse is, and whose child it is of. No title: a player's own could be there.
fn under() -> String {
    let mut at = POINT::default();
    let h = unsafe { let _ = GetCursorPos(&mut at); WindowFromPoint(at) };
    if h.is_invalid() { return "nothing".into() }
    let top = unsafe { GetAncestor(h, GA_ROOT) };
    if top == h || top.is_invalid() { kind(h) } else { format!("{} in {}", kind(h), kind(top)) }
}
/// The app's windows on the screen by Windows' own word, its browser's with them: "none", or each one's kind,
/// where it is and whether a click goes through it. Visible to Windows is one nobody sees too.
fn ours() -> String {
    struct Look { ours: Vec<u32>, found: Vec<String> }
    unsafe extern "system" fn one(h: HWND, l: LPARAM) -> windows::core::BOOL {
        let look = unsafe { &mut *(l.0 as *mut Look) };
        let (mut r, mut pid, mut cloaked) = (RECT::default(), 0, 0u32);
        unsafe {
            GetWindowThreadProcessId(h, Some(&mut pid));
            if !look.ours.contains(&pid) || !IsWindowVisible(h).as_bool() || GetWindowRect(h, &mut r).is_err() { return true.into() }
            let _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut cloaked as *mut _ as *mut _, 4);
            let [x, y, w, high] = [SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN].map(|m| GetSystemMetrics(m));
            if cloaked != 0 || r.right.min(x + w) <= r.left.max(x) || r.bottom.min(y + high) <= r.top.max(y) { return true.into() }
            let through = GetWindowLongPtrW(h, GWL_EXSTYLE) as u32 & WS_EX_TRANSPARENT.0 != 0;
            look.found.push(format!("{} at {} {} {} {}{}", kind(h), r.left, r.top, r.right - r.left, r.bottom - r.top, if through { ", clicks go through" } else { "" }));
        }
        true.into()
    }
    let mut look = Look { ours: of_app(), found: vec![] };
    unsafe { let _ = EnumWindows(Some(one), LPARAM(&mut look as *mut _ as isize)); }
    if look.found.is_empty() { "none".into() } else { look.found.join("; ") }
}
/// The app and what it started.
fn of_app() -> Vec<u32> { apps().into_iter().flat_map(tree).collect() }
/// Who would get a click there, with the mouse left where it is. Of another program no more than that it's another.
fn hits(x: i32, y: i32) -> String {
    let h = unsafe { WindowFromPoint(POINT { x, y }) };
    let top = unsafe { GetAncestor(h, GA_ROOT) };
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(top, Some(&mut pid)) };
    if h.is_invalid() { "nothing".into() }
    else if top.0 as isize == GAME.load(Ordering::SeqCst) { "the game".into() }
    else if of_app().contains(&pid) { format!("ours: {}", kind(top)) }
    else { "another program".into() }
}
/// Another program's window comes to the front. Windows lets it only while the game or it is there: else it's clicked, as a player would.
fn other() -> String {
    let Some(game) = the_game() else { return "false: the game's window is shut".into() };
    if unsafe { IsIconic(game) }.as_bool() { return "false: the game is minimised, and it opens over nothing else".into() }
    if !has_front(&BESIDE) { BESIDE_GOT.lock().unwrap().clear() }
    ask_window(OTHER);
    let mut r = RECT::default();
    let h = HWND(BESIDE.load(Ordering::SeqCst) as *mut _);
    if h.is_invalid() || unsafe { GetWindowRect(h, &mut r) }.is_err() { return "false: its window didn't open".into() }
    if !has_front(&BESIDE) {
        let at = POINT { x: (r.left + r.right) / 2, y: (r.top + r.bottom) / 2 };
        // Never on what isn't ours.
        if unsafe { SetCursorPos(at.x, at.y).is_err() || WindowFromPoint(at) != h } { return "false: something lies over its window".into() }
        for flags in [MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP] {
            let one = INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: MOUSEINPUT { dwFlags: flags, ..Default::default() } } };
            unsafe { SendInput(&[one], size_of::<INPUT>() as i32) };
        }
    }
    came("Windows didn't give it the front", || has_front(&BESIDE))
}
fn game_again() -> String {
    if the_game().is_none() { return "false: the game's window is shut".into() }
    ask_window(BACK_TO_GAME);
    came("Windows didn't give the game the front", || has_front(&GAME))
}
fn place(x: i32, y: i32, w: i32, h: i32) -> String {
    let Some(game) = the_game() else { return "false: the game's window is shut".into() };
    let done = unsafe { SetWindowPos(game, None, x, y, w, h, SWP_NOZORDER | SWP_NOACTIVATE) };
    let mut r = RECT::default();
    let _ = unsafe { GetWindowRect(game, &mut r) };
    let now = (r.left, r.top, r.right - r.left, r.bottom - r.top);
    if now == (x, y, w, h) { "true".into() } else { format!("false: it is at {now:?}{}", done.err().map(|e| format!(", {}", e.message())).unwrap_or_default()) }
}
fn shrink(on: bool) -> String {
    let Some(game) = the_game() else { return "false: the game's window is shut".into() };
    let _ = unsafe { ShowWindow(game, if on { SW_MINIMIZE } else { SW_RESTORE }) };
    came(if on { "it isn't minimised" } else { "it is still minimised" }, || unsafe { IsIconic(game) }.as_bool() == on)
}
/// Windows' own snipping bar, no other program's.
fn snipping_bar() -> bool { ["SnippingTool", "ScreenClippingHost", "ScreenSketch"].iter().any(|t| t.eq_ignore_ascii_case(&front_name())) }
/// Whether a window of the app's as wide as the game is on the screen.
fn overlay_shows() -> bool {
    struct Look { ours: Vec<u32>, found: bool }
    unsafe extern "system" fn one(h: HWND, l: LPARAM) -> windows::core::BOOL {
        let look = unsafe { &mut *(l.0 as *mut Look) };
        let (mut r, mut pid) = (RECT::default(), 0);
        unsafe {
            GetWindowThreadProcessId(h, Some(&mut pid));
            if look.ours.contains(&pid) && IsWindowVisible(h).as_bool() && GetWindowRect(h, &mut r).is_ok() && r.right - r.left >= GetSystemMetrics(SM_CXSCREEN) { look.found = true }
        }
        true.into()
    }
    let mut look = Look { ours: apps(), found: false };
    unsafe { let _ = EnumWindows(Some(one), LPARAM(&mut look as *mut _ as isize)); }
    look.found
}
/// How many files are in the folders Windows and OneDrive save screenshots to. Only counted, and no folder is made.
fn screenshots() -> usize {
    use windows::Win32::System::Com::CoTaskMemFree;
    use windows::Win32::UI::Shell::{FOLDERID_Pictures, FOLDERID_Screenshots, KF_FLAG_DONT_VERIFY, SHGetKnownFolderPath};
    let known = |id| unsafe { SHGetKnownFolderPath(id, KF_FLAG_DONT_VERIFY, None).ok().map(|p| { let s = p.to_string().unwrap_or_default(); CoTaskMemFree(Some(p.0 as *const _)); std::path::PathBuf::from(s) }) };
    let mut all: Vec<_> = known(&FOLDERID_Screenshots).into_iter().chain(known(&FOLDERID_Pictures).map(|p| p.join("Screenshots")))
        .chain(["OneDrive", "OneDriveConsumer", "OneDriveCommercial"].iter().filter_map(std::env::var_os).map(|d| std::path::Path::new(&d).join("Pictures").join("Screenshots"))).collect();
    all.sort();
    all.dedup();
    all.iter().filter_map(|d| std::fs::read_dir(d).ok()).map(|d| d.count()).sum()
}
/// Print Screen opens Windows' snipping bar and does nothing else. Read only. With the setting off or not there
/// the key may put the whole desktop on the clipboard or in a file; so may another program that has the key.
fn print_screen_is_safe() -> Result<(), String> {
    use windows::Win32::System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS};
    use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
    let (mut on, mut size) = (0u32, 4u32);
    let read = unsafe { RegGetValueW(HKEY_CURRENT_USER, w!("Control Panel\\Keyboard"), w!("PrintScreenKeyForSnippingEnabled"), RRF_RT_REG_DWORD, None, Some(&mut on as *mut u32 as *mut _), Some(&mut size)) };
    if read.is_err() || on != 1 { return Err("Windows isn't set to open the snipping bar with it".into()) }
    const OTHERS: [&str; 7] = ["ShareX", "Greenshot", "Lightshot", "Flameshot", "Snagit32", "SnagitCapture", "Dropbox"];
    unsafe {
        let s = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).map_err(|e| e.message())?;
        let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let (mut more, mut found) = (Process32FirstW(s, &mut e).is_ok(), None);
        while more {
            let name = String::from_utf16_lossy(&e.szExeFile[..e.szExeFile.iter().position(|c| *c == 0).unwrap_or(0)]);
            found = found.or(OTHERS.iter().find(|o| name.eq_ignore_ascii_case(&format!("{o}.exe"))));
            more = Process32NextW(s, &mut e).is_ok();
        }
        let _ = CloseHandle(s);
        found.map_or(Ok(()), |o| Err(format!("{o} runs and may take the picture itself")))
    }
}
/// Opens Windows' snipping bar, looks whether the overlay stays, and shuts the bar with Escape. Nothing is ever
/// picked in it, and the mouse stays still, so no picture is taken. What it can't shut stays open and is told.
fn snip(with: &str) -> serde_json::Value {
    use serde_json::json;
    let wait = |ms| std::thread::sleep(Duration::from_millis(ms));
    let until = |ms, f: &dyn Fn() -> bool| { let from = Instant::now(); while !f() && from.elapsed() < Duration::from_millis(ms) { wait(30) } f() };
    if snipping_bar() { return json!({ "no": "the snipping bar is open already" }) }
    if with == "print" { if let Err(why) = print_screen_is_safe() { return json!({ "no": why }) } }
    let (clip, files, shown) = (unsafe { GetClipboardSequenceNumber() }, screenshots(), overlay_shows());
    let keys: &[VIRTUAL_KEY] = if with == "print" { &[VK_SNAPSHOT] } else { &[VK_LWIN, VK_SHIFT, VIRTUAL_KEY(0x53)] };
    // One by one: Win alone would open Start.
    for k in keys { press(&[(*k, true)]); wait(30) }
    for k in keys.iter().rev() { press(&[(*k, false)]); wait(30) }
    let came = until(8000, &snipping_bar);
    let (mut stayed, mut shut) = (shown, true);
    if came {
        // Longer than a hide waits for another program.
        for _ in 0..15 { wait(100); stayed &= overlay_shows() }
        if snipping_bar() { press(&[(VK_ESCAPE, true)]); wait(40); press(&[(VK_ESCAPE, false)]) }
        shut = until(5000, &|| !snipping_bar());
        wait(800);
    }
    json!({ "came": came, "front": front_name(), "before": shown, "during": stayed, "shut": shut, "after": overlay_shows(),
        "clipboard": unsafe { GetClipboardSequenceNumber() } == clip, "files": screenshots() as i64 - files as i64 })
}

/// A key by its name: a letter or number, or one of these. None for any other name.
fn named(name: &str) -> Option<VIRTUAL_KEY> {
    Some(match name {
        "Tab" => VK_TAB, "Delete" => VK_DELETE, "Insert" => VK_INSERT, "Home" => VK_HOME, "End" => VK_END, "PageUp" => VK_PRIOR, "PageDown" => VK_NEXT,
        "Up" => VK_UP, "Down" => VK_DOWN, "Left" => VK_LEFT, "Right" => VK_RIGHT, "Plus" => VK_OEM_PLUS, "Minus" => VK_OEM_MINUS,
        "Shift" => VK_SHIFT, "Ctrl" => VK_CONTROL, "Alt" => VK_MENU, "Space" => VK_SPACE, "Escape" => VK_ESCAPE, "Enter" => VK_RETURN, "Back" => VK_BACK, "CapsLock" => VK_CAPITAL, "NumLock" => VK_NUMLOCK,
        "NumpadAdd" => VK_ADD, "NumpadSubtract" => VK_SUBTRACT, "NumpadMultiply" => VK_MULTIPLY, "NumpadDivide" => VK_DIVIDE, "NumpadDecimal" => VK_DECIMAL, "[" => VIRTUAL_KEY(0xDB), "]" => VIRTUAL_KEY(0xDD),
        k if k.len() == 1 && k.as_bytes()[0].is_ascii_alphanumeric() => VIRTUAL_KEY(k.as_bytes()[0].to_ascii_uppercase() as u16),
        k => VIRTUAL_KEY(VK_F1.0 - 1 + k.strip_prefix('F')?.parse::<u16>().ok().filter(|n| (1..=12).contains(n))?),
    })
}
/// The keys that make a letter or sign on this PC's keyboard, in the order they go down.
fn typed(c: char) -> Option<Vec<VIRTUAL_KEY>> {
    let mut two = [0; 2];
    let [one] = c.encode_utf16(&mut two) else { return None };
    let n = unsafe { VkKeyScanW(*one) } as u16;
    let (key, with) = (n & 255, n >> 8);
    (n != u16::MAX && with < 8).then(|| [(1, VK_SHIFT), (2, VK_CONTROL), (4, VK_MENU)].into_iter().filter(|(bit, _)| with & bit != 0).map(|(_, k)| k).chain([VIRTUAL_KEY(key)]).collect())
}
/// Hotkeys another program has: this one, for the app to find them taken.
fn take(chord: &str, n: i32) -> Result<(), String> {
    let (mut with, mut last) = (MOD_NOREPEAT, None);
    for k in chord.split('+') { match k { "Ctrl" => with |= MOD_CONTROL, "Alt" => with |= MOD_ALT, "Shift" => with |= MOD_SHIFT, k => last = named(k) } }
    let last = last.ok_or_else(|| format!("no key {chord}"))?;
    unsafe { RegisterHotKey(None, n, with, last.0 as u32) }.map_err(|e| e.message())
}
/// Whether a folder lies beside or in the app's own of this start, where it really is: the run's data folder has them all.
fn of_this_run(folder: &str) -> bool {
    let run = || std::fs::canonicalize(std::env::var_os("WOKE_NATIVE_KEPT")?).ok()?.parent().map(|p| p.to_path_buf());
    let at = std::path::Path::new(folder);
    // One that is there already may be a link.
    let real = if at.exists() { std::fs::canonicalize(at).ok() } else { at.parent().and_then(|p| std::fs::canonicalize(p).ok()) };
    at.is_absolute() && !folder.contains("..") && run().zip(real).is_some_and(|(run, real)| real != run && real.starts_with(&run))
}

/// Keys are pressed only while the game or a window of this test is in front, or none: else "false: <who> is in front".
/// "key Shift+Space", "type map", "click 10 20", "move 10 20", "wheel -120", "drag 1 2 3 4",
/// "shot name", "front", "got", "memory", "item <file>", "quit". "leave" shuts the game's
/// window, "enter <title>" opens one, "sound 1500" is the loudest the app and its browsers were
/// for that long, 0 to 1000, or "none" with nothing to play on. "take Ctrl+Alt+J" is another program that
/// has that hotkey, "give" lets go of them all. "end" has the app quit as its menu does and says whether it
/// did. A key by a name it doesn't know: "?? <name>", and nothing is pressed.
/// "browser 9333 <folder>" is Edge without a window, asked by that port, all it keeps in that folder, and
/// only this PC to reach; "browser" alone ends it. "none" where Edge isn't, "refused" for a folder that isn't
/// this run's: a player's own profile is never opened. It ends with this program too.
/// "scene [1920x1080 900,500] <png>"
/// shows a picture as the game, or that part of a black one, and says how big the game is now;
/// "watch 700 Alt+Q" presses keys and says, as `reads` does, the ms until what they bring stands
/// and how many pixels are other. Both want `READS` set, which has the game draw in its corner only.
/// "other" is another program's window in front, over a corner of the game, which stays; "other-got" the keys that
/// one was sent; "game" closes it and has the game in front again. "place x y w h" puts the game there, "minimise"
/// and "restore" do that to it. Each of these says "true", or "false: why" if it didn't happen. "over" is whether
/// the overlay is on the screen, in a game that fills it. "ours" is every window of the app's that is on the
/// screen, whatever its size, and "hits x y" who would get a click there: see `ours` and `hits`.
/// "snip win" opens Windows' snipping bar by Win + Shift + S and shuts it with Escape, "snip print" by Print
/// Screen: see `snip`. It answers in JSON; with `no`, nothing was pressed.
/// "clip" is what is on the clipboard, "clip <words>" puts some there; "held" is the keys that are down, by number;
/// "light CapsLock" and "light NumLock" are whether that light is on. "type" types the letters asked for, light or not.
/// "second" starts the app once more, "crash" has it die as of a memory fault.
fn drive(shots: &str, child: &mut Kill, start: &[String], mut tell: std::process::ChildStdin, mut taken: i32) {
    let app = child.0.id();
    let mut web: Option<Kill> = None;
    let wait = |ms| std::thread::sleep(Duration::from_millis(ms));
    let mouse = |flags, data: i32| { let one = INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: MOUSEINPUT { dwFlags: flags, mouseData: data as u32, ..Default::default() } } }; unsafe { SendInput(&[one], size_of::<INPUT>() as i32) }; };
    let go = |x: i32, y: i32| { unsafe { let _ = SetCursorPos(x, y); } nudge(1, 0); wait(60) };
    for line in std::io::stdin().lines().map_while(Result::ok) {
        let (what, rest) = line.split_once(' ').unwrap_or((&line, ""));
        let n: Vec<i32> = rest.split(' ').filter_map(|v| v.parse().ok()).collect();
        let mut told = String::new();
        if matches!(what, "key" | "type" | "down") && let Some(who) = foreign() {
            println!("NOTE {what} wasn't pressed: {who} is in front, which isn't the test's");
            println!("did {what} false: {who} is in front");
            continue
        }
        match what {
            "key" => {
                let Some(keys) = rest.split('+').map(named).collect::<Option<Vec<_>>>() else { println!("did key ?? {rest}"); continue };
                press(&keys.iter().map(|k| (*k, true)).collect::<Vec<_>>());
                wait(40);
                press(&keys.iter().rev().map(|k| (*k, false)).collect::<Vec<_>>());
            }
            "type" => {
                // With Caps Lock's light left on, Shift is the other way round for letters: typed is what was asked.
                ask_window(LIGHTS);
                let caps = LIT.lock().unwrap().contains(&VK_CAPITAL.0);
                let Some(all) = rest.chars().map(|c| typed(if caps && c.is_ascii_alphabetic() { (c as u8 ^ 0x20) as char } else { c })).collect::<Option<Vec<_>>>() else { println!("did type ?? {rest}"); continue };
                for keys in all { press(&keys.iter().map(|k| (*k, true)).chain(keys.iter().rev().map(|k| (*k, false))).collect::<Vec<_>>()); wait(30) }
            }
            "click" => { go(n[0], n[1]); mouse(MOUSEEVENTF_LEFTDOWN, 0); wait(40); mouse(MOUSEEVENTF_LEFTUP, 0) }
            "move" => go(n[0], n[1]),
            "right" => { go(n[0], n[1]); mouse(MOUSEEVENTF_RIGHTDOWN, 0); wait(40); mouse(MOUSEEVENTF_RIGHTUP, 0) }
            "back" => { mouse(MOUSEEVENTF_XDOWN, 1); wait(40); mouse(MOUSEEVENTF_XUP, 1) }
            "down" | "up" => match named(rest) { Some(k) => press(&[(k, what == "down")]), None => told = format!("?? {rest}") },
            "take" => { taken += 1; told = take(rest, taken).err().unwrap_or("true".into()) }
            "give" => for n in 1..=std::mem::take(&mut taken) { let _ = unsafe { UnregisterHotKey(None, n) }; },
            "end" => {
                use std::io::Write;
                let _ = writeln!(tell, "quit").and_then(|_| tell.flush());
                let from = Instant::now();
                // One it was started again by counts too.
                let runs = |child: &mut Kill| matches!(child.0.try_wait(), Ok(None)) || !apps().is_empty();
                while runs(child) && from.elapsed() < Duration::from_secs(12) { wait(50) }
                told = (!runs(child)).to_string()
            }
            // The player starts it once more, the same way.
            "second" => {
                let mut two = Kill(Command::new(&start[0]).args(&start[1..]).stdin(Stdio::null()).stdout(Stdio::null()).spawn().expect("the app"));
                let from = Instant::now();
                while matches!(two.0.try_wait(), Ok(None)) && from.elapsed() < Duration::from_secs(5) { wait(20) }
                told = if matches!(two.0.try_wait(), Ok(Some(_))) { format!("ended after {} ms", from.elapsed().as_millis()) } else { "still runs".into() }
            }
            // The app dies as of a memory fault. Started as a player does it's the second process: the first starts it again.
            "crash" => {
                let one = if start.iter().any(|a| a == "--title") { None } else { let all = apps(); tree(app).into_iter().skip(1).find(|p| all.contains(p)) }.unwrap_or(app);
                told = unsafe { OpenProcess(PROCESS_TERMINATE, false, one).is_ok_and(|p| { let ok = TerminateProcess(p, 0xC000_0005).is_ok(); let _ = CloseHandle(p); ok }) }.to_string()
            }
            "wheel" => mouse(MOUSEEVENTF_WHEEL, n[0]),
            "under" => told = under(),
            "pointer" => told = pointer::now(),
            "drag" => {
                go(n[0], n[1]);
                mouse(MOUSEEVENTF_LEFTDOWN, 0);
                for i in 1..=10 { go(n[0] + (n[2] - n[0]) * i / 10, n[1] + (n[3] - n[1]) * i / 10) }
                mouse(MOUSEEVENTF_LEFTUP, 0);
            }
            "shot" => told = save(&format!("{shots}/{rest}.png")).map_or("none".into(), |at| format!("{} {}", at.x, at.y)),
            "front" => told = (unsafe { GetForegroundWindow() }.0 as isize == GAME.load(Ordering::SeqCst)).to_string(),
            "leave" => { ask_window(LEAVE); told = (GAME.load(Ordering::SeqCst) == 0).to_string() }
            "enter" => { *TITLE.lock().unwrap() = rest.into(); ask_window(ENTER); told = (GAME.load(Ordering::SeqCst) != 0).to_string() }
            "other" => told = other(),
            "other-got" => told = BESIDE_GOT.lock().unwrap().join(" "),
            "game" => told = game_again(),
            "place" => told = if n.len() == 4 { place(n[0], n[1], n[2], n[3]) } else { "false: x y w h".into() },
            "minimise" => told = shrink(true),
            "restore" => told = shrink(false),
            "ours" => told = ours(),
            "hits" => told = if n.len() == 2 { hits(n[0], n[1]) } else { "?? x y".into() },
            "over" => told = overlay_shows().to_string(),
            "snip" => told = if matches!(rest, "win" | "print") { snip(rest).to_string() } else { "?".into() },
            "sound" => told = sound(app, Duration::from_millis(n[0] as u64)).map_or("none".into(), |p| ((p * 1000.).round() as i32).to_string()),
            // What was copied last, as a player would paste it. With words: those are copied now.
            "clip" => told = if rest.is_empty() { clipboard().replace(['\r', '\n'], " ") } else { copied(rest).to_string() },
            // The keys Windows says are down.
            "held" => told = (0x08u16..0xFF).filter(|k| unsafe { GetAsyncKeyState(*k as i32) } < 0).map(|k| format!("{k:#x}")).collect::<Vec<_>>().join(" "),
            "light" => match named(rest) { Some(k) => { ask_window(LIGHTS); told = LIT.lock().unwrap().contains(&k.0).to_string() } None => told = format!("?? {rest}") },
            "got" => told = std::mem::take(&mut *GOT.lock().unwrap()).join(" "),
            "item" => *ITEM.lock().unwrap() = std::fs::read_to_string(rest).unwrap_or_default(),
            "browser" => {
                web = None;
                if let Some((port, folder)) = rest.split_once(' ') {
                    if !of_this_run(folder) { println!("NOTE {folder} isn't in this run's folder: no browser is started"); told = "refused".into() } else {
                    let edge = ["ProgramFiles(x86)", "ProgramFiles", "LOCALAPPDATA"].iter().filter_map(std::env::var_os).map(|d| std::path::Path::new(&d).join("Microsoft/Edge/Application/msedge.exe")).find(|f| f.exists());
                    web = edge.and_then(|e| Command::new(e).args(["--headless=new", "--disable-gpu", "--no-first-run", "--no-default-browser-check", "--disable-extensions", "--disable-sync", "--window-size=1600,1000", "--host-resolver-rules=MAP * ~NOTFOUND , EXCLUDE 127.0.0.1"])
                        .arg(format!("--remote-debugging-port={port}")).arg(format!("--user-data-dir={folder}")).arg("about:blank").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().ok()).map(Kill);
                    told = if web.is_some() { "up" } else { "none" }.into();
                    }
                }
            }
            "scene" => told = scene(rest).map_or_else(|why| format!("none: {why}"), |(w, h)| format!("{w} {h}")),
            "watch" => {
                let (long, keys) = rest.split_once(' ').unwrap_or((rest, ""));
                let (w, h) = SCREEN.lock().unwrap().as_ref().map_or((0, 0), |s| (s.1, s.2));
                told = if keys.is_empty() || w < 8 { "none".into() } else {
                    let mut eye = Eye::new(4, w - 4, h);
                    let before = eye.look();
                    let (seen, _) = eye.watch(chord(keys), &before, long.parse().unwrap_or(700));
                    let ms = readable(&before, &seen).map_or("none".into(), |d| format!("{:.1}", d.as_secs_f64() * 1000.));
                    let other = seen.last().map_or(0, |s| s.1.chunks_exact(4).zip(before.chunks_exact(4)).filter(|(a, b)| apart(&a[..3], &b[..3]) > 24).count());
                    format!("{ms} {other}")
                };
            }
            "memory" => { let (set, own) = memory(app); told = format!("{set} {own}") }
            "quit" => return,
            _ => told = "?".into(),
        }
        println!("did {what} {told}");
    }
}

/// A picture as the game, whose window is as big as it; or on a black game of a size, at a place.
fn scene(what: &str) -> Result<(i32, i32), String> {
    let two = |s: &str, cut| s.split_once(cut).and_then(|(a, b)| Some((a.parse::<u32>().ok()?, b.parse::<u32>().ok()?)));
    let mut words = what.splitn(3, ' ');
    let on = words.next().and_then(|s| two(s, 'x')).zip(words.next().and_then(|p| two(p, ',')));
    let file = if on.is_some() { words.next().unwrap_or_default() } else { what };
    let mut pic = image::open(file).map_err(|e| e.to_string())?.into_rgba8();
    if let Some(((w, h), (x, y))) = on {
        let mut all = image::RgbaImage::from_pixel(w, h, image::Rgba([0, 0, 0, 255]));
        image::imageops::replace(&mut all, &pic, x as i64, y as i64);
        pic = all;
    }
    for p in pic.pixels_mut() { p.0.swap(0, 2) }
    let (w, h) = (pic.width() as i32, pic.height() as i32);
    let (sw, sh) = unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) };
    if w > sw || h > sh { return Err(format!("{w}x{h} on a screen of {sw}x{sh}")) }
    *SCREEN.lock().unwrap() = Some((pic.into_raw(), w, h));
    let game = HWND(GAME.load(Ordering::SeqCst) as *mut _);
    // Drawn over what was there: wiped first, the app could look in between and see a game with nothing on it.
    unsafe { let _ = SetWindowPos(game, None, 0, 0, w, h, SWP_NOZORDER | SWP_NOACTIVATE); let _ = InvalidateRect(Some(game), None, false); }
    Ok((w, h))
}
/// "Ctrl + Alt + Q" pressed and let go, as a player does. The clock starts with the last key.
fn chord(keys: &str) -> Instant {
    let keys: Vec<VIRTUAL_KEY> = keys.split('+').map(|k| match k.trim() { "Ctrl" => VK_CONTROL, "Alt" => VK_MENU, "Shift" => VK_SHIFT, k => VIRTUAL_KEY(k.bytes().next().expect("a key") as u16) }).collect();
    let (last, held) = keys.split_last().unwrap();
    for k in held { press(&[(*k, true)]) }
    std::thread::sleep(Duration::from_millis(30));
    let t = Instant::now();
    press(&[(*last, true), (*last, false)]);
    std::thread::sleep(Duration::from_millis(30));
    for k in held.iter().rev() { press(&[(*k, false)]) }
    t
}
/// What the app says of where its things are over the game: the row's icons now, all their places
/// since a scene began, and the marks.
struct Places { icons: Vec<Rect>, seen: Vec<Rect>, marks: Vec<Rect> }
static PLACES: Mutex<Places> = Mutex::new(Places { icons: vec![], seen: vec![], marks: vec![] });
fn places(line: &str) {
    let rect = |v: &serde_json::Value| serde_json::from_value::<[i32; 4]>(v.clone()).ok().map(|[x, y, w, h]| Rect { x, y, w, h });
    let read = |l: &str| serde_json::from_str::<serde_json::Value>(l).ok();
    if let Some(v) = line.strip_prefix("dock where ").and_then(read) {
        let icons: Vec<Rect> = v["areas"].as_array().into_iter().flatten().filter(|a| a[0].as_str().is_some_and(|n| n.starts_with("icon "))).filter_map(|a| rect(&a[1])).collect();
        let mut p = PLACES.lock().unwrap();
        p.seen.extend(&icons);
        p.icons = icons;
    } else if let Some(v) = line.strip_prefix("marks where ").and_then(read) { PLACES.lock().unwrap().marks = v.as_array().into_iter().flatten().filter_map(rect).collect() }
}
/// Saved screenshots as the game. `READS` is a file with a scene a line, its parts
/// split by tabs: a name, the picture, the mouse as `x,y`, the key that reads, the
/// key that reads again with the marks up (or nothing), the key that ends it (or
/// nothing: they go by themselves). For each, `PRESS_PASSES` times, a line of JSON:
/// `marks`, ms from the key to the marks as they stay; `blink`, ms the marks were
/// off or other while read again; `moved`, pixels that differ after it: 0 when our own
/// marks don't spoil a read. Pictures of both go in the shots folder.
///
/// The app's row of icons isn't compared: Watch puts the solver's icon there, with its green
/// light, and leaves it there when it's turned off, as today's does. Where the row is, before
/// and after it moves for that, is as the app says (`dock where`). `dock`: pixels that differ
/// there, after the second key and at the end. `under`: marks that lie there, so aren't all compared.
fn reads(shots: &str, (sw, sh): (i32, i32), h: isize, app: u32) -> bool {
    let list = std::fs::read_to_string(std::env::var("READS").expect("READS")).unwrap();
    let passes: usize = std::env::var("PRESS_PASSES").ok().and_then(|p| p.parse().ok()).unwrap_or(1);
    let tag = std::env::var("PRESS_TAG").unwrap_or_default();
    let ms = |d: Duration| (d.as_secs_f64() * 10000.).round() / 10.;
    for pass in 0..passes {
        for line in list.lines().filter(|l| !l.trim().is_empty()) {
            let part: Vec<&str> = line.split('\t').collect();
            let [name, png, mouse, first, again, off] = part[..] else { panic!("six parts a line: {line}") };
            let mut pic = image::open(png).expect("the picture").into_rgba8();
            for p in pic.pixels_mut() { p.0.swap(0, 2) }
            let (w, high) = (pic.width() as i32, pic.height() as i32);
            if w > sw || high > sh { println!("{{{tag}\"read\":\"{name}\",\"skipped\":\"{w}x{high} on a screen of {sw}x{sh}\"}}"); continue }
            *SCREEN.lock().unwrap() = Some((pic.into_raw(), w, high));
            unsafe { let _ = SetWindowPos(HWND(h as *mut _), None, 0, 0, w, high, SWP_NOZORDER | SWP_NOACTIVATE); let _ = InvalidateRect(Some(HWND(h as *mut _)), None, true); }
            let (x, y) = mouse.split_once(',').unwrap();
            unsafe { let _ = SetCursorPos(x.parse().unwrap(), y.parse().unwrap()); }
            nudge(1, 0);
            std::thread::sleep(Duration::from_millis(900));
            if !in_front(h, app) { return false }
            // Beside the corner that keeps drawing.
            let mut eye = Eye::new(4, w - 4, high);
            { let mut p = PLACES.lock().unwrap(); p.seen = p.icons.clone() }
            let before = eye.look();
            let (seen, _) = eye.watch(chord(first), &before, 700);
            let marks = readable(&before, &seen);
            if pass == 0 { save(&format!("{shots}/{name}.png")); }
            let Some((_, up)) = seen.last() else { println!("{{{tag}\"read\":\"{name}\",\"pass\":{pass},\"marks\":null}}"); if !off.is_empty() { chord(off); } continue };
            // An icon's light, number and glow reach a little out of its place.
            let edge = (8 * unsafe { windows::Win32::UI::HiDpi::GetDpiForWindow(HWND(h as *mut _)) } as i32 + 95) / 96;
            let row = || PLACES.lock().unwrap().seen.iter().map(|r| Rect { x: r.x - edge, y: r.y - edge, w: r.w + 2 * edge, h: r.h + 2 * edge }).collect::<Vec<_>>();
            let both = |a: &[u8], b: &[u8]| woke_desktop::shot::differ(a, b, Rect { x: 4, y: 0, w: w - 4, h: high }, eye::ROWS as i32, &row());
            let differ = |a: &[u8], b: &[u8]| both(a, b).0;
            let under = || { let row = row(); PLACES.lock().unwrap().marks.iter().filter(|m| row.iter().any(|r| r.both(**m).is_some())).count() };
            let (mut dock, mut hid) = ("null".to_string(), under());
            let (mut blink, mut moved) = ("null".to_string(), "null".to_string());
            if !again.is_empty() {
                let (seen, _) = eye.watch(chord(again), up, 1200);
                let end = seen.last().map_or(&up[..], |s| &s.1);
                // From the first picture without them to the first that has them all again.
                let gone = seen.iter().find(|s| differ(&s.1, end) > 40).map(|s| s.0);
                let back = seen.iter().rev().take_while(|s| differ(&s.1, end) <= 40).last().map(|s| s.0);
                blink = ms(gone.zip(back).map_or(Duration::ZERO, |(g, b)| b.saturating_sub(g))).to_string();
                moved = differ(up, end).to_string();
                dock = both(up, end).1.to_string();
                hid = hid.max(under());
                if pass == 0 { save(&format!("{shots}/{name}-again.png")); }
            }
            if !off.is_empty() { chord(off); }
            // The next one starts on a clean game.
            let from = Instant::now();
            while differ(&eye.look(), &before) > 40 && from.elapsed() < Duration::from_secs(13) { std::thread::sleep(Duration::from_millis(100)) }
            let end = eye.look();
            println!("{{{tag}\"read\":\"{name}\",\"pass\":{pass},\"marks\":{},\"changed\":{},\"blink\":{blink},\"moved\":{moved},\"dock\":[{dock},{}],\"under\":{hid},\"cleared\":{}}}", marks.map_or("null".into(), |m| ms(m).to_string()), differ(&before, up), both(&end, &before).1, differ(&end, &before) <= 40);
        }
    }
    true
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    // How fast the screen can be read here. Opens nothing, keeps nothing.
    if a.get(1).is_some_and(|w| w == "probe") {
        unsafe { let _ = windows::Win32::UI::HiDpi::SetProcessDpiAwarenessContext(windows::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2); }
        println!("exact frame times: {}", Eye::new(1013, 601, 1440).exact());
        for (w, h) in [(601, 1440), (601, 300), (200, 1440), (601, 8), (8, 8)] {
            for op in [SRCCOPY | CAPTUREBLT, SRCCOPY] {
                let t = Instant::now();
                for _ in 0..30 { std::hint::black_box(grab_as(1013, 100.min(1440 - h), w, h, op)); }
                println!("{w}x{h} {}: {:.1} ms a picture", if op == SRCCOPY { "plain" } else { "with layered windows" }, t.elapsed().as_secs_f64() * 1000. / 30.);
            }
        }
        return
    }
    let cut = a.iter().position(|x| x == "--").expect("-- <app>");
    let (title, items, shots, word, wait) = (a[1].clone(), &a[2], a[3].clone(), a[4].clone(), a[5].parse::<u64>().unwrap());
    let mut files: Vec<_> = std::fs::read_dir(items).expect("items").flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|e| e == "txt")).collect();
    files.sort();
    std::fs::create_dir_all(&shots).unwrap();
    if touched() { println!("the mouse or keyboard was used"); std::process::exit(IN_USE) }
    let (tx, rx) = mpsc::channel();
    unsafe { let _ = windows::Win32::UI::HiDpi::SetProcessDpiAwarenessContext(windows::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2); }
    let (sw, sh) = unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) };
    std::thread::spawn(move || unsafe {
        let wide: Vec<u16> = title.encode_utf16().chain([0]).collect();
        let wc = WNDCLASSW { lpfnWndProc: Some(game), lpszClassName: w!("WokeGame"), hbrBackground: CreateSolidBrush(COLORREF(0x0040_3020)), ..Default::default() };
        RegisterClassW(&wc);
        let open = |title: PCWSTR| {
            let h = CreateWindowExW(Default::default(), w!("WokeGame"), title, WS_POPUP | WS_VISIBLE, 0, 0, sw, sh, None, None, None, None).unwrap();
            // Windows only lets the program with the newest key in front.
            press(&[(VK_MENU, true)]);
            let _ = SetForegroundWindow(h);
            press(&[(VK_CONTROL, true), (VK_CONTROL, false), (VK_MENU, false)]);
            GAME.store(h.0 as isize, Ordering::SeqCst);
            h
        };
        tx.send(open(PCWSTR(wide.as_ptr())).0 as isize).unwrap();
        THREAD.store(windows::Win32::System::Threading::GetCurrentThreadId(), Ordering::SeqCst);
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            let now = GAME.load(Ordering::SeqCst);
            match m.message {
                LEAVE | ENTER if m.hwnd.is_invalid() => {
                    if now != 0 { GAME.store(0, Ordering::SeqCst); let _ = DestroyWindow(HWND(now as *mut _)); }
                    if m.message == ENTER {
                        let wide: Vec<u16> = TITLE.lock().unwrap().encode_utf16().chain([0]).collect();
                        open(PCWSTR(wide.as_ptr()));
                    }
                    DONE.fetch_add(1, Ordering::SeqCst);
                }
                // Both answer by who is in front then: Windows may refuse.
                OTHER if m.hwnd.is_invalid() => {
                    let mut r = RECT::default();
                    if now != 0 && GetWindowRect(HWND(now as *mut _), &mut r).is_ok() {
                        if BESIDE.load(Ordering::SeqCst) == 0 {
                            RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(beside), lpszClassName: w!("WokeOther"), hbrBackground: CreateSolidBrush(COLORREF(0x0080_8080)), ..Default::default() });
                            // Over the overlay, which is over everything else: there it can be clicked.
                            if let Ok(h) = CreateWindowExW(WS_EX_TOPMOST, w!("WokeOther"), w!("Another program"), WS_POPUP | WS_VISIBLE, r.right - 340, r.bottom - 240, 300, 200, None, None, None, None) { BESIDE.store(h.0 as isize, Ordering::SeqCst) }
                        }
                        let _ = SetForegroundWindow(HWND(BESIDE.load(Ordering::SeqCst) as *mut _));
                    }
                    DONE.fetch_add(1, Ordering::SeqCst);
                }
                LIGHTS if m.hwnd.is_invalid() => {
                    *LIT.lock().unwrap() = [VK_CAPITAL, VK_NUMLOCK].iter().filter(|k| GetKeyState(k.0 as i32) & 1 != 0).map(|k| k.0).collect();
                    DONE.fetch_add(1, Ordering::SeqCst);
                }
                BACK_TO_GAME if m.hwnd.is_invalid() => {
                    if now != 0 { let _ = SetForegroundWindow(HWND(now as *mut _)); }
                    let was = BESIDE.swap(0, Ordering::SeqCst);
                    if was != 0 { let _ = DestroyWindow(HWND(was as *mut _)); }
                    DONE.fetch_add(1, Ordering::SeqCst);
                }
                _ => { DispatchMessageW(&m); }
            }
        }
    });
    let h = rx.recv().unwrap();
    // A game draws all the time. On a still screen Windows hands a picture over only
    // at the next change, so an app that keeps drawing would be read sooner.
    if std::env::var_os("PRESS_STILL").is_none() {
        std::thread::spawn(move || unsafe {
            let (a, b) = (CreateSolidBrush(COLORREF(0x0040_3020)), CreateSolidBrush(COLORREF(0x0050_4030)));
            // Out of a picture's way.
            let at = if std::env::var_os("READS").is_some() { RECT { left: 0, top: 0, right: 2, bottom: 2 } } else { RECT { left: sw - 60, top: sh - 60, right: sw - 20, bottom: sh - 20 } };
            for n in 0u64.. {
                let hwnd = HWND(GAME.load(Ordering::SeqCst) as *mut _);
                // No window: never the desktop.
                if hwnd.is_invalid() { std::thread::sleep(Duration::from_millis(20)); continue }
                let dc = GetDC(Some(hwnd));
                FillRect(dc, &at, if n % 2 == 0 { a } else { b });
                let _ = GdiFlush();
                ReleaseDC(Some(hwnd), dc);
                // Once a frame of the screen.
                if DwmFlush().is_err() { std::thread::sleep(Duration::from_millis(4)) }
            }
        });
    }
    // Neither the PC nor its screen goes to sleep meanwhile.
    unsafe { SetThreadExecutionState(0x8000_0003) };
    std::thread::sleep(Duration::from_millis(500));
    println!("screen {sw}x{sh}, stand-in in front: {}", unsafe { GetForegroundWindow() }.0 as isize == h);
    let start = Instant::now();
    let mut run = Command::new(&a[cut + 1]);
    // A made-up user's folder: the native app won't start for a test without one.
    if let (Some(kept), None) = (std::env::var_os("WOKE_NATIVE_KEPT"), std::env::var_os("WOKE_TEST_HOME")) {
        let home = std::path::absolute(kept).unwrap().join("user");
        std::fs::create_dir_all(&home).unwrap();
        run.env("WOKE_TEST_HOME", home);
    }
    // Hotkeys that are gone before the app asks for them: "Ctrl+Alt+J,Ctrl+D".
    let mut taken = 0;
    for k in std::env::var("PRESS_TAKE").unwrap_or_default().split(',').filter(|k| !k.is_empty()) { taken += 1; println!("taken {k}: {:?}", take(k, taken)) }
    // Only driven has the app words of ours to read: else it may share the input this one reads.
    if word == "drive" { run.stdin(Stdio::piped()); }
    let mut app = Kill(run.args(&a[cut + 2..]).stdout(Stdio::piped()).spawn().expect("app"));
    let pid = app.0.id();
    let (line, lines) = mpsc::channel();
    let out = BufReader::new(app.0.stdout.take().unwrap());
    std::thread::spawn(move || for l in out.lines().map_while(Result::ok) { places(&l); println!("  app: {l}"); let _ = line.send((Instant::now(), l)); });
    if word == "measure" {
        std::thread::sleep(Duration::from_millis(wait));
        println!("stand-in in front: {}", unsafe { GetForegroundWindow() }.0 as isize == h);
        let tag = std::env::var("PRESS_TAG").unwrap_or_default();
        let told = |when: &str| { let (set, own) = memory(pid); println!("{{{tag}\"memory\":\"{when}\",\"working\":{set},\"private\":{own}}}") };
        told("rest");
        let count = std::env::var("PRESS_SWEEP").ok().and_then(|n| n.parse().ok()).unwrap_or(0);
        let fine = if count > 0 && band().is_some() { sweep(&files, count, (sw, sh), h, pid) } else { measure(&files, &shots, (sw, sh), h, pid) };
        std::thread::sleep(Duration::from_secs(5));
        if fine { told("after") }
        drop(app);
        std::process::exit(if fine { 0 } else { IN_USE });
    }
    if word == "reads" {
        std::thread::sleep(Duration::from_millis(wait));
        let fine = reads(&shots, (sw, sh), h, pid);
        drop(app);
        std::process::exit(if fine { 0 } else { IN_USE });
    }
    // Steps from another program, one a line, answered with one line each.
    if word == "drive" {
        std::thread::sleep(Duration::from_millis(wait));
        let tell = app.0.stdin.take().expect("its input");
        drive(&shots, &mut app, &a[cut + 1..], tell, taken);
        drop(app);
        return
    }
    if word == "actions" {
        std::thread::sleep(Duration::from_millis(wait));
        let fine = actions(&shots, (sw, sh), h, pid);
        drop(app);
        std::process::exit(if fine { 0 } else { 1 });
    }
    if word == "launch" {
        *ITEM.lock().unwrap() = std::fs::read_to_string(&files[0]).unwrap();
        unsafe { let _ = SetCursorPos(sw * 3 / 4, sh / 2); }
        std::thread::sleep(Duration::from_millis(50));
        if !in_front(h, pid) { drop(app); std::process::exit(IN_USE) }
        let (x, w) = band().unwrap_or((0, sw * 2 / 3));
        let mut eye = Eye::new(x, w, sh);
        press(&[(VK_CONTROL, true)]);
        // The key every 100 ms until the app takes it, then hands off: another
        // press would start its check over.
        let shown = loop {
            if start.elapsed() > Duration::from_millis(wait) { break None }
            if !in_front(h, pid) { press(&[(VK_CONTROL, false)]); drop(app); std::process::exit(IN_USE) }
            let (asked, before) = (ASKED.load(Ordering::Relaxed), eye.look());
            press(&[(VIRTUAL_KEY(0x44), true), (VIRTUAL_KEY(0x44), false)]);
            let t = Instant::now();
            while t.elapsed() < Duration::from_millis(100) && ASKED.load(Ordering::Relaxed) == asked { std::thread::sleep(Duration::from_millis(1)); }
            if ASKED.load(Ordering::Relaxed) == asked { continue }
            let (seen, _) = eye.watch(t, &before, 600);
            // A dock or a loading note isn't the check: that covers most of the band.
            let Some((_, end)) = seen.last() else { continue };
            let changed = before.chunks_exact(4).zip(end.chunks_exact(4)).filter(|(a, b)| apart(&a[..3], &b[..3]) > 24).count();
            println!("launch: a check asked for, {} % of the ground it is looked for on changed", changed * 400 / before.len());
            if changed * 10 > before.len() / 4 { break readable(&before, &seen).map(|r| t - start + r) }
        };
        press(&[(VK_CONTROL, false)]);
        std::thread::sleep(Duration::from_millis(1500));
        save(&format!("{shots}/launch.png"));
        match shown { Some(t) => println!("launch: first check readable {:.0} ms after start", t.as_secs_f64() * 1000.), None => println!("launch: nothing on screen in {wait} ms") }
        return;
    }
    let ready = loop {
        let left = Duration::from_millis(wait).saturating_sub(start.elapsed());
        match lines.recv_timeout(left) { Ok((t, l)) if l.contains(if word == "keys" || word == "long" { "ready" } else { &word }) => break Some(t - start), Ok(_) => {} Err(_) => break None }
    };
    match ready { Some(t) => println!("ready {:.0} ms after start", t.as_secs_f64() * 1000.), None => println!("no \"{word}\" line in {wait} ms; going on") }
    std::thread::sleep(Duration::from_millis(1500));
    println!("stand-in in front: {}", unsafe { GetForegroundWindow() }.0 as isize == h);
    memory(pid);
    // Its places are read off a screen of that size; at any other it clicks beside them.
    if word == "keys" && ((sw, sh) != (1024, 768) || unsafe { windows::Win32::UI::HiDpi::GetDpiForWindow(HWND(h as *mut _)) } != 96) {
        println!("keys needs a 1024x768 screen at 100 %. On any other: node tools/drive/keys.mjs <1 or 2>, which asks the page for its places.");
        drop(app);
        std::process::exit(2);
    }
    if word == "keys" {
        let fine = play(&shots, &std::fs::read_to_string(&files[0]).unwrap(), (sw, sh), h, pid);
        drop(app);
        std::process::exit(if fine { 0 } else { 1 });
    }
    if word == "long" {
        let fine = long(&files, &shots, (sw, sh), h, pid);
        drop(app);
        std::process::exit(if fine { 0 } else { 1 });
    }
    let mut times = vec![];
    for (i, f) in files.iter().enumerate() {
        *ITEM.lock().unwrap() = std::fs::read_to_string(f).unwrap();
        // On the right half: the window stands left of the inventory.
        unsafe { let _ = SetCursorPos(sw * 3 / 4 + (i as i32 % 5) * 9, sh / 2); }
        std::thread::sleep(Duration::from_millis(150));
        // A strip across the screen's middle, away from the mouse.
        let strip = || grab(0, 60, sw * 2 / 3, 2);
        let before = strip();
        press(&[(VK_CONTROL, true)]);
        std::thread::sleep(Duration::from_millis(30));
        let t = Instant::now();
        press(&[(VIRTUAL_KEY(0x44), true), (VIRTUAL_KEY(0x44), false)]);
        let (mut first, mut last, mut seen) = (None, None, before.clone());
        while t.elapsed() < Duration::from_millis(900) {
            let now = strip();
            if now != seen { first.get_or_insert(t.elapsed()); last = Some(t.elapsed()); seen = now }
            std::thread::sleep(Duration::from_millis(1));
        }
        let name = f.file_stem().unwrap().to_string_lossy().into_owned();
        save(&format!("{shots}/{name}.png"));
        press(&[(VK_CONTROL, false)]);
        for _ in 0..10 {
            nudge(16, 16);
            std::thread::sleep(Duration::from_millis(8));
        }
        std::thread::sleep(Duration::from_millis(500));
        let gone = strip() == before;
        let ms = |d: Option<Duration>| d.map_or("never".into(), |d| format!("{:.0} ms", d.as_secs_f64() * 1000.));
        println!("{name}: first pixel {}, fully shown {}, closes on moving away: {gone}", ms(first), ms(last));
        if let Some(l) = last { times.push(l.as_secs_f64() * 1000.) }
    }
    memory(pid);
    let first = times.first().copied().unwrap_or(0.);
    times.sort_by(f64::total_cmp);
    if !times.is_empty() { println!("fully shown: first check {first:.0} ms, middle {:.0} ms, slowest {:.0} ms of {}", times[times.len() / 2], times[times.len() - 1], times.len()) }
}
