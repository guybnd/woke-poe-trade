//! Tries the game's own actions, the dock's places and Alt on a real PC, with a
//! window that stands in for the game and one for another program.
//!
//! `acts <title> <items folder> -- <woke-app.exe> --log --offline --title <title> --rig --key "item-check.hotkey=Alt + I"`
//!
//! A line for each check: PASS or FAIL, and what was seen. NOTE is for a person
//! to judge. It ends with an error when one failed.
//! With `--serve` before the title it waits for `part <name>` on its input, one of
//! `PARTS`, and answers `## end <name> rested`, or why the next one needs a fresh
//! start: tools/test/run.mjs plays it that way. `--no-files` leaves the game's files out.
//! PoE 2 starts the app once more at the end, with the game's files missing, and
//! leaves pictures `out/toolkit-*.png` of the icon that says so.
//! It takes the keyboard, the mouse and the clipboard for two to four minutes:
//! only for a PC nobody is using, and never with the game open.
mod pointer;
#[allow(dead_code)]
mod shot;
#[path = "switching/mod.rs"]
mod switching;
use std::collections::BTreeSet;
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicI64, AtomicU32, AtomicU64, Ordering};
use std::sync::{Mutex, mpsc};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::*;
use windows::Win32::System::DataExchange::*;
use windows::Win32::System::Memory::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, PCWSTR, w};

const TEXT: u32 = 13;
const PICTURE: u32 = 8;
/// What the stand-in got, in order; and the keys it saw go down but not up.
static GOT: Mutex<Vec<String>> = Mutex::new(vec![]);
static DOWN: Mutex<BTreeSet<u16>> = Mutex::new(BTreeSet::new());
/// Those of them that were up when it got the keyboard back. A key held as the overlay opens comes up in the overlay, and
/// Windows tells no program of that: one that wants to know looks at the keys again. Only what was pressed on the
/// keyboard: a key this app sent has to come up in the game.
static GONE: Mutex<BTreeSet<u16>> = Mutex::new(BTreeSet::new());
/// What the app marks its own keys with: `OURS` in platform.rs.
const THEIR_MARK: usize = 0x574F_4B45;
static SENT: Mutex<BTreeSet<u16>> = Mutex::new(BTreeSet::new());
/// The same of the other program's window.
static OTHER: Mutex<Vec<String>> = Mutex::new(vec![]);
static ITEM: Mutex<String> = Mutex::new(String::new());
/// A window of the test stops for so many ms.
const HANG: u32 = WM_APP + 1;
/// 1: this key is down by the window's own record, which is what a game goes by that asks at each picture.
const ASKS: u32 = WM_APP + 2;
/// The game heard Ctrl come up, and it wasn't the app's.
static CTRL_ENDS: AtomicU32 = AtomicU32::new(0);
/// How long the stand-in takes to copy it, in ms.
static LAG: AtomicU64 = AtomicU64::new(0);
/// How long after the C it looks which keys are down, in ms, as a game may that does so once a picture. Below 0: it goes
/// by what was down as the C was sent.
static LOOKS: AtomicI64 = AtomicI64::new(-1);
/// It reads one message in so many ms, as a game does that looks once a picture. And how long it takes over no longer being in front.
static READS: AtomicU64 = AtomicU64::new(0);
static LEAVES: AtomicU64 = AtomicU64::new(0);
static SAID: Mutex<Vec<String>> = Mutex::new(vec![]);
/// What the app last said keeps its window over the game.
static HOLDS: Mutex<String> = Mutex::new(String::new());
/// And what its dock shows there.
static DOCK: Mutex<String> = Mutex::new(String::new());
fn holds() -> String { format!("{}; {}", HOLDS.lock().unwrap(), DOCK.lock().unwrap()) }

/// Who had the clipboard open when the stand-in couldn't copy.
static HELD: Mutex<Vec<String>> = Mutex::new(vec![]);
/// Who has the clipboard open: the program's file name alone, for its folder may hold the player's name.
fn clipboard_holder() -> String {
    unsafe {
        let Ok(h) = GetOpenClipboardWindow() else { return "a program that doesn't say".into() };
        let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, owner(h)) else { return "a program Windows won't name".into() };
        let (mut path, mut n) = ([0u16; 1024], 1024);
        let got = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, windows::core::PWSTR(path.as_mut_ptr()), &mut n);
        let _ = CloseHandle(p);
        if got.is_err() { return "a program Windows won't name".into() }
        String::from_utf16_lossy(&path[..n as usize]).rsplit(['\\', '/']).next().unwrap_or_default().to_string()
    }
}
fn open(h: HWND) -> bool { (0..100).any(|_| { let ok = unsafe { OpenClipboard(Some(h)) }.is_ok(); if !ok { wait(1) } ok }) }
fn read(h: HWND, format: u32) -> Option<Vec<u8>> {
    if !open(h) { return None }
    unsafe {
        let out = GetClipboardData(format).ok().map(|d| { let g = HGLOBAL(d.0); let v = std::slice::from_raw_parts(GlobalLock(g) as *const u8, GlobalSize(g)).to_vec(); let _ = GlobalUnlock(g); v });
        let _ = CloseClipboard();
        out
    }
}
fn text(h: HWND) -> String {
    let w: Vec<u16> = read(h, TEXT).unwrap_or_default().as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).take_while(|c| *c != 0).collect();
    String::from_utf16_lossy(&w)
}
fn put(h: HWND, format: u32, bytes: &[u8]) {
    if !open(h) {
        let by = clipboard_holder();
        println!("NOTE the clipboard was busy: {by} has it open");
        return HELD.lock().unwrap().push(by)
    }
    unsafe {
        let _ = EmptyClipboard();
        let g = GlobalAlloc(GMEM_MOVEABLE, bytes.len()).unwrap();
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), GlobalLock(g) as *mut u8, bytes.len());
        let _ = GlobalUnlock(g);
        let _ = SetClipboardData(format, Some(HANDLE(g.0)));
        let _ = CloseClipboard();
    }
}
fn put_text(h: HWND, t: &str) { put(h, TEXT, &t.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect::<Vec<_>>()) }

fn name(vk: u16) -> String {
    match VIRTUAL_KEY(vk) { VK_CONTROL => "Ctrl".into(), VK_SHIFT => "Shift".into(), VK_MENU => "Alt".into(), VK_RETURN => "Enter".into(), VK_ESCAPE => "Esc".into(), VK_UP => "Up".into(), VK_SPACE => "Space".into(),
        // The letters' own numbers are the capitals'; the small ones' are other keys: F5 is 't'.
        VIRTUAL_KEY(f @ 0x70..=0x87) => format!("F{}", f - 0x6F),
        _ => char::from_u32(vk as u32).filter(|c| c.is_ascii_uppercase() || c.is_ascii_digit()).map_or(format!("key{vk}"), |c| c.to_string()) }
}
unsafe extern "system" fn seen(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let game = unsafe { GetWindowLongPtrW(h, GWL_USERDATA) } == 1;
    let got = |s: String| if game { GOT.lock().unwrap().push(s) } else { OTHER.lock().unwrap().push(s) };
    let vk = wp.0 as u16;
    match m {
        HANG => wait(wp.0 as u64),
        WM_KEYDOWN | WM_SYSKEYDOWN => {
            if game {
                DOWN.lock().unwrap().insert(vk);
                GONE.lock().unwrap().remove(&vk);
                if unsafe { GetMessageExtraInfo() }.0 as usize & 0xFFFF_FFFF == THEIR_MARK { SENT.lock().unwrap().insert(vk); } else { SENT.lock().unwrap().remove(&vk); }
            }
            let again = lp.0 & (1 << 30) != 0;
            got(format!("{}{}", if again { "again " } else { "+" }, name(vk)));
            let looks = LOOKS.load(Ordering::Relaxed);
            if game && looks >= 0 {
                let down = |k: VIRTUAL_KEY| unsafe { GetAsyncKeyState(k.0 as i32) } < 0;
                if vk == b'C' as u16 {
                    let to = h.0 as isize;
                    std::thread::spawn(move || {
                        wait(looks as u64);
                        let (ctrl, alt) = (down(VK_CONTROL), down(VK_MENU));
                        GOT.lock().unwrap().push(format!("looked: Ctrl {}, Alt {}", if ctrl { "down" } else { "up" }, if alt { "down" } else { "up" }));
                        let item = ITEM.lock().unwrap().clone();
                        if ctrl && !alt && !item.is_empty() { put_text(HWND(to as *mut _), &item) }
                    });
                } else if ![VK_CONTROL, VK_MENU, VK_SHIFT].iter().any(|k| k.0 == vk) && down(VK_CONTROL) { got(format!("{} with Ctrl", name(vk))) }
            } else if unsafe { GetKeyState(VK_CONTROL.0 as i32) } < 0 && !again {
                if vk == b'V' as u16 { got(format!("paste[{}]", text(h))) }
                if vk == b'C' as u16 { let item = ITEM.lock().unwrap().clone(); if game && !item.is_empty() {
                    let (lag, to) = (LAG.load(Ordering::Relaxed), h.0 as isize);
                    if lag == 0 { put_text(h, &item); COPIED.fetch_add(1, Ordering::SeqCst); } else { std::thread::spawn(move || { wait(lag); put_text(HWND(to as *mut _), &item) }); }
                } }
            }
        }
        ASKS => return LRESULT((unsafe { GetKeyState(wp.0 as i32) } < 0) as isize),
        WM_KEYUP | WM_SYSKEYUP => { if game { if vk == VK_CONTROL.0 && unsafe { GetMessageExtraInfo() }.0 as usize & 0xFFFF_FFFF != THEIR_MARK { CTRL_ENDS.fetch_add(1, Ordering::SeqCst); } DOWN.lock().unwrap().remove(&vk); } got(format!("-{}", name(vk))) }
        WM_SETFOCUS if game => {
            let sent = SENT.lock().unwrap().clone();
            let up: Vec<u16> = DOWN.lock().unwrap().iter().copied().filter(|k| !sent.contains(k) && unsafe { GetAsyncKeyState(*k as i32) } >= 0).collect();
            GONE.lock().unwrap().extend(up);
        }
        WM_ACTIVATE if game && wp.0 & 0xFFFF == 0 => { wait(LEAVES.swap(0, Ordering::Relaxed)); return unsafe { DefWindowProcW(h, m, wp, lp) } }
        WM_CAPTURECHANGED if game && lp.0 != 0 && lp.0 != h.0 as isize => got("another has the right".into()),
        // See `odd`.
        WM_MOUSEACTIVATE if unsafe { GetWindowLongPtrW(h, GWL_USERDATA) } == 2 => return LRESULT(MA_NOACTIVATE as isize),
        // As a game does that turns or walks with it: it hears the end wherever the mouse is by then.
        WM_RBUTTONDOWN if game => { let _ = unsafe { SetCapture(h) }; got("+right".into()) }
        WM_RBUTTONUP if game => { got("-right".into()); let _ = unsafe { ReleaseCapture() }; }
        WM_LBUTTONDOWN => got(if game && LOOKS.load(Ordering::Relaxed) >= 0 && unsafe { GetKeyState(VK_CONTROL.0 as i32) } < 0 { "press with Ctrl".into() } else { "press".into() }),
        WM_LBUTTONUP => got("let go".into()),
        _ => return unsafe { DefWindowProcW(h, m, wp, lp) },
    }
    LRESULT(0)
}
fn window(title: &str, at: (i32, i32, i32, i32), game: bool) -> HWND { window_as(title, at, if game { "WokeActsGame" } else { "WokeActsOther" }) }
fn window_as(title: &str, at: (i32, i32, i32, i32), class: &str) -> HWND {
    let game = class == "WokeActsGame";
    let named: Vec<u16> = class.encode_utf16().chain([0]).collect();
    let (tx, rx) = mpsc::channel();
    let wide: Vec<u16> = title.encode_utf16().chain([0]).collect();
    std::thread::spawn(move || unsafe {
        let class = PCWSTR(named.as_ptr());
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(seen), lpszClassName: class, hbrBackground: windows::Win32::Graphics::Gdi::CreateSolidBrush(COLORREF(if game { 0x0040_3020 } else { 0x0080_8080 })), hCursor: LoadCursorW(None, IDC_ARROW).unwrap(), ..Default::default() });
        let h = CreateWindowExW(Default::default(), class, PCWSTR(wide.as_ptr()), WS_POPUP | WS_VISIBLE, at.0, at.1, at.2, at.3, None, None, None, None).unwrap();
        SetWindowLongPtrW(h, GWL_USERDATA, game as isize);
        tx.send(h.0 as isize).unwrap();
        if game && std::env::var_os("ACTS_GAME_MOVES").is_some() { let h = h.0 as isize; std::thread::spawn(move || moves(HWND(h as *mut _))); }
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() { if game { wait(READS.load(Ordering::Relaxed)) } DispatchMessageW(&m); }
    });
    HWND(rx.recv().unwrap() as *mut _)
}

fn wait(ms: u64) { std::thread::sleep(Duration::from_millis(ms)) }
fn keys(list: &[(VIRTUAL_KEY, bool)]) {
    let list: Vec<INPUT> = list.iter().map(|(k, down)| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT {
        wVk: *k, wScan: unsafe { MapVirtualKeyW(k.0 as u32, MAPVK_VK_TO_VSC) } as u16, dwFlags: if *down { Default::default() } else { KEYEVENTF_KEYUP }, ..Default::default()
    } } }).collect();
    unsafe { SendInput(&list, size_of::<INPUT>() as i32) };
}
fn combo(list: &[VIRTUAL_KEY]) {
    keys(&list.iter().map(|k| (*k, true)).collect::<Vec<_>>());
    wait(40);
    keys(&list.iter().rev().map(|k| (*k, false)).collect::<Vec<_>>());
}
fn letter(c: char) -> VIRTUAL_KEY { VIRTUAL_KEY(c as u16) }
fn mouse(flags: MOUSE_EVENT_FLAGS, dx: i32, dy: i32, data: u32) {
    let one = INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: MOUSEINPUT { dx, dy, mouseData: data, dwFlags: flags, ..Default::default() } } };
    unsafe { SendInput(&[one], size_of::<INPUT>() as i32) };
}
/// By an event, as a hand does: SetCursorPos never reaches a mouse hook.
fn go((x, y): (i32, i32)) {
    let (sw, sh) = screen();
    let at = |v: i32, of: i32| ((v as i64 * 65536 + 32768) / of as i64) as i32;
    mouse(MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE, at(x, sw), at(y, sh), 0);
    wait(120);
}
fn button(down: bool) { mouse(if down { MOUSEEVENTF_LEFTDOWN } else { MOUSEEVENTF_LEFTUP }, 0, 0, 0); wait(60) }
fn click() { button(true); button(false); wait(100) }
fn screen() -> (i32, i32) { unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) } }
fn front() -> HWND { unsafe { GetForegroundWindow() } }
/// Who has the front, for the log.
fn who() -> String {
    let h = front();
    if h.is_invalid() { return "nobody".into() }
    let mut b = [0u16; 128];
    let n = unsafe { GetClassNameW(h, &mut b) }.max(0) as usize;
    format!("{} {:#x} of process {}", String::from_utf16_lossy(&b[..n]), h.0 as isize, owner(h))
}
fn owner(h: HWND) -> u32 { let mut pid = 0; unsafe { GetWindowThreadProcessId(h, Some(&mut pid)) }; pid }
fn to_front(h: HWND) {
    unsafe {
        let (me, fg) = (GetCurrentThreadId(), GetWindowThreadProcessId(front(), None));
        let on = AttachThreadInput(me, fg, true).as_bool();
        let _ = SetForegroundWindow(h);
        if on { let _ = AttachThreadInput(me, fg, false); }
    }
}
/// Windows leaves it off the screen though it is shown: so the app takes a window that hangs out of the way.
fn cloaked(h: HWND) -> bool {
    use windows::Win32::Graphics::Dwm::*;
    let mut on = 0u32;
    let _ = unsafe { DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut on as *mut _ as *mut _, 4) };
    on != 0
}
/// A window of the app's as big as the screen, on it now.
/// For run.mjs --game-moves: the stand-in draws at every frame, as a real game does, so that neither the screen nor
/// the graphics card rests. Along its top edge alone, by a thread of its own: its keys are as slow as ever.
fn moves(game: HWND) {
    use windows::Win32::Graphics::{Dwm::DwmFlush, Gdi::*};
    println!("NOTE the stand-in game moves: it draws at every frame");
    let (w, _) = screen();
    for n in 0.. {
        // The end of a frame.
        if unsafe { DwmFlush() }.is_err() { wait(4) }
        unsafe {
            let dc = GetDC(Some(game));
            if dc.is_invalid() { return }
            let brush = CreateSolidBrush(COLORREF(0x0040_3020 + (n % 64) * 0x0001_0101));
            FillRect(dc, &RECT { left: 0, top: 0, right: w, bottom: 40 }, brush);
            let _ = DeleteObject(brush.into());
            ReleaseDC(Some(game), dc);
        }
    }
}
fn overlay_shows(pid: u32) -> bool {
    struct Look { pid: u32, found: bool }
    unsafe extern "system" fn one(h: HWND, l: LPARAM) -> BOOL {
        let look = unsafe { &mut *(l.0 as *mut Look) };
        let mut r = RECT::default();
        unsafe { if owner(h) == look.pid && IsWindowVisible(h).as_bool() && !cloaked(h) && GetWindowRect(h, &mut r).is_ok() && r.right - r.left >= screen().0 { look.found = true } }
        true.into()
    }
    let mut look = Look { pid, found: false };
    unsafe { let _ = EnumWindows(Some(one), LPARAM(&mut look as *mut _ as isize)); }
    look.found
}
fn cpu(pid: u32) -> Duration {
    unsafe {
        let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return Duration::ZERO };
        let (mut a, mut b, mut k, mut u) = Default::default();
        let _ = GetProcessTimes(p, &mut a, &mut b, &mut k, &mut u);
        let _ = CloseHandle(p);
        let n = |f: FILETIME| ((f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64) * 100;
        Duration::from_nanos(n(k) + n(u))
    }
}
struct Kill(Child);
impl Drop for Kill { fn drop(&mut self) { let _ = self.0.kill(); } }

struct Try { game: HWND, app: Kill, pid: u32, fine: bool }
impl Try {
    fn tell_now(&mut self, line: &str) { let i = self.app.0.stdin.as_mut().unwrap(); let _ = writeln!(i, "{line}"); let _ = i.flush(); }
    fn tell(&mut self, line: &str) { let i = self.app.0.stdin.as_mut().unwrap(); let _ = writeln!(i, "{line}"); let _ = i.flush(); wait(150) }
    fn say(&mut self, what: &str, ok: bool, saw: impl std::fmt::Display) { self.fine &= ok; println!("{} {what}: {saw}", if ok { "PASS" } else { "FAIL" }) }
    fn playing(&self) -> bool { front() == self.game }
    fn ours(&self) -> bool { owner(front()) == self.pid }
    /// Back to where each check starts: the game in front, nothing held, nothing heard.
    fn fresh(&mut self) {
        for vk in [VK_CONTROL, VK_SHIFT, VK_MENU, letter('W')] { if unsafe { GetAsyncKeyState(vk.0 as i32) } < 0 { keys(&[(vk, false)]) } }
        go((900, 700));
        if !self.playing() { to_front(self.game); wait(400) }
        for keys in [&DOWN, &GONE, &SENT] { keys.lock().unwrap().clear() }
        got();
        said();
        OTHER.lock().unwrap().clear();
    }
    /// Everything put away for the next part. Or why that isn't so.
    fn rest(&mut self) -> Result<(), String> {
        self.tell("areas off");
        if said().iter().rev().find_map(|l| l.split_once("hidden=")).is_some_and(|l| l.1 == "true") { self.tell("hide") }
        self.tell("restore on");
        self.fresh();
        ITEM.lock().unwrap().clear();
        put_text(self.game, "between two parts");
        // The last note's time.
        let from = Instant::now();
        while overlay_shows(self.pid) && from.elapsed() < Duration::from_secs(10) { wait(100) }
        if !self.app.0.try_wait().is_ok_and(|e| e.is_none()) { return Err("the app ended".into()) }
        self.tell("state");
        if !said().iter().any(|l| l.contains("did state: open=false active=false pinned=false hidden=false")) { return Err("the app doesn't answer, or something is open".into()) }
        if overlay_shows(self.pid) { return Err(format!("something of ours still shows: {}", holds())) }
        if !self.playing() { return Err(format!("the game isn't in front, but {}", who())) }
        let down: Vec<String> = (0x01u16..0xFF).filter(|k| unsafe { GetAsyncKeyState(*k as i32) } < 0).map(name).collect();
        if !down.is_empty() { return Err(format!("keys still down: {down:?}")) }
        if text(self.game) != "between two parts" { return Err("the clipboard doesn't keep what is put there".into()) }
        Ok(())
    }
    /// Nothing is held, but what of `normal` came up elsewhere. For parts of many rounds: `fresh` lets go of all.
    fn free(&self, normal: &BTreeSet<u16>) -> Result<(), String> {
        let (down, gone) = (DOWN.lock().unwrap().clone(), GONE.lock().unwrap().clone());
        let names = |l: &BTreeSet<u16>| l.iter().map(|k| name(*k)).collect::<Vec<_>>();
        let real: Vec<String> = (0x08u16..0xFF).filter(|k| unsafe { GetAsyncKeyState(*k as i32) } < 0).map(name).collect();
        let own: BTreeSet<u16> = down.iter().copied().filter(|k| unsafe { SendMessageW(self.game, ASKS, Some(WPARAM(*k as usize)), None) }.0 != 0).collect();
        if down.is_subset(normal) && down.is_subset(&gone) && real.is_empty() { Ok(()) } else { Err(format!("stuck: the game thinks {:?}, Windows says {real:?}; asked now, the game's own record says {:?}, and it heard last {:?}", names(&down), names(&own), GOT.lock().unwrap())) }
    }
    /// The same for a key that was still held as the game came back, whose end no window heard: asked again now, with the
    /// game in front. Up by its own record, which is what a game reads, it isn't stuck.
    fn free_by_now(&self, normal: &BTreeSet<u16>) -> Result<(), String> {
        self.free(normal).or_else(|e| {
            let down = DOWN.lock().unwrap().clone();
            let held: Vec<String> = (0x08u16..0xFF).filter(|k| unsafe { SendMessageW(self.game, ASKS, Some(WPARAM(*k as usize)), None).0 != 0 || GetAsyncKeyState(*k as i32) < 0 }).map(name).collect();
            if self.playing() && down.is_subset(normal) && held.is_empty() { Ok(()) } else { Err(format!("{e}; of all keys its record or Windows has down {held:?}, in front {}", who())) }
        })
    }
    /// Keys the game thinks are held, and keys Windows does.
    fn stuck(&mut self, what: &str) {
        let game: Vec<String> = DOWN.lock().unwrap().iter().map(|k| name(*k)).collect();
        let real: Vec<String> = (0x08u16..0xFF).filter(|k| unsafe { GetAsyncKeyState(*k as i32) } < 0).map(name).collect();
        self.say(&format!("no key stuck after {what}"), game.is_empty() && real.is_empty(), format!("the game thinks {game:?}, Windows says {real:?}"));
    }
    /// The same after the overlay was opened by its key and shut by nobody's: that key may have come up in the overlay. `normal`: that
    /// key, see the control in `hung_alone`. A hang may leave no more than that, and none that a look at the keys doesn't clear.
    fn stuck_but(&mut self, what: &str, normal: &BTreeSet<u16>) {
        let (down, gone) = (DOWN.lock().unwrap().clone(), GONE.lock().unwrap().clone());
        let names = |l: &BTreeSet<u16>| l.iter().map(|k| name(*k)).collect::<Vec<_>>();
        let real: Vec<String> = (0x08u16..0xFF).filter(|k| unsafe { GetAsyncKeyState(*k as i32) } < 0).map(name).collect();
        self.say(&format!("no key stuck after {what}"), down.is_subset(normal) && down.is_subset(&gone) && real.is_empty(),
            format!("the game was told of no end of {:?}, and may be of {:?}, as with an overlay that doesn't hang; up as it got the keyboard back: {:?}; Windows says {real:?}", names(&down), names(normal), names(&gone)));
    }
}
fn got() -> Vec<String> { std::mem::take(&mut *GOT.lock().unwrap()) }
fn said() -> Vec<String> { std::mem::take(&mut *SAID.lock().unwrap()) }
fn has(l: &[String], what: &str) -> bool { l.iter().any(|s| s == what) }
fn pastes(l: &[String]) -> usize { l.iter().filter(|s| s.starts_with("paste[")).count() }
/// The keys that went down, as one line.
fn line(l: &[String]) -> String { l.iter().filter(|s| s.starts_with(['+', 'p'])).map(|s| s.trim_start_matches('+')).collect::<Vec<_>>().join(" ") }

const TAKES: (i32, i32) = (200, 250);
const TOLD: (i32, i32) = (200, 400);
const BOX: (i32, i32) = (200, 550);
const OFF: (i32, i32) = (900, 700);

/// `ACTS_ALL=1`: also what can wait, see "Later" in tools/stand-in.md.
fn all() -> bool { std::env::var_os("ACTS_ALL").is_some() }

fn places(t: &mut Try, other: HWND) {
    t.tell("areas on");
    t.say("the window shows and the game keeps the keyboard", overlay_shows(t.pid) && t.playing(), "");

    t.fresh();
    go(TAKES);
    click();
    let (g, s) = (got(), said());
    t.say("OPEN QUESTION 1a: a click on a place reaches our window, and the game keeps the keyboard", has(&s, "rig click 1") && t.playing() && !has(&g, "press"), format!("app {s:?}, game {g:?}, in front {}", who()));
    t.fresh();
    go(BOX);
    click();
    wait(500);
    let s = said();
    t.say("OPEN QUESTION 1b: our window comes to the front after such a click", t.ours() && !has(&s, "rig lost"), format!("{s:?}, in front {}", who()));
    for c in ['A', 'B'] { combo(&[letter(c)]); wait(40) }
    combo(&[VK_RETURN]);
    wait(400);
    let (g, s) = (got(), said());
    t.say("typing lands in the box, and Enter gives the keyboard back", has(&s, "rig typed a") && has(&s, "rig typed b") && t.playing(), format!("{s:?}"));
    t.say("the game got none of it, and the overlay didn't open", !g.iter().any(|k| k.starts_with(['+', 'a'])) && !s.iter().any(|l| l.contains("overlay=true")), format!("{g:?}"));
    t.stuck("a box");

    t.fresh();
    go(TAKES);
    t.tell("hang 4000");
    go(OFF);
    click();
    let early = got();
    wait(1000);
    click();
    let late = got();
    t.say("OPEN QUESTION 2: with our window hung, clicks off every place reach the game, at once and later", has(&early, "press") && has(&late, "press"), format!("at once {early:?}, a second later {late:?}, in front {}", who()));
    wait(3500);
    t.fresh();
    go(TAKES);
    click();
    let s = said();
    t.say("after the hang the place works again and is drawn", has(&s, "rig click 1") && overlay_shows(t.pid), format!("{s:?}"));

    t.fresh();
    click();
    let g = got();
    t.say("a click beside the places is the game's", has(&g, "press") && has(&g, "let go") && t.playing(), format!("{g:?}"));
    if !all() { return t.tell("areas on") }
    go(TOLD);
    click();
    let (g, s) = (got(), said());
    t.say("a place that's only told of leaves the click to the game", has(&g, "press") && has(&s, "rig told 2 left"), format!("game {g:?}, app {s:?}"));

    t.fresh();
    button(true);
    go(TAKES);
    button(false);
    let (g, s) = (got(), said());
    t.say("a press begun in the game stays the game's over a place", has(&g, "press") && has(&g, "let go") && !has(&s, "rig click 1"), format!("game {g:?}, app {s:?}"));

    t.fresh();
    go(TAKES);
    t.tell("areas off");
    wait(200);
    click();
    let (g, s) = (got(), said());
    t.say("the list emptied under the mouse: the click is the game's", has(&g, "press") && !has(&s, "rig click 1"), format!("game {g:?}, app {s:?}"));
    t.tell("areas on");

    let into_box = |t: &mut Try| { t.fresh(); go(BOX); click(); wait(500); t.ours() };
    let up = into_box(t);
    go(OFF);
    wait(400);
    let s = said();
    t.say("the mouse leaving the box gives the keyboard back", up && has(&s, "rig lost") && t.playing(), format!("{s:?}, game in front {}", t.playing()));
    let up = into_box(t);
    to_front(other);
    wait(1500);
    let s = said();
    t.say("another program to the front while a box is open: the game isn't pulled forward", up && has(&s, "rig lost") && front() == other, format!("{s:?}, other in front {}", front() == other));
    t.fresh();
    keys(&[(letter('W'), true)]);
    go(BOX);
    click();
    wait(400);
    let waits = t.playing();
    keys(&[(letter('W'), false)]);
    wait(400);
    let g = got();
    t.say("a key held in the game comes up there before the box has the keyboard", waits && has(&g, "-W") && t.ours(), format!("{g:?}, ours in front {}", t.ours()));
    combo(&[VK_RETURN]);
    wait(400);
    t.stuck("a held key and a box");

    t.fresh();
    combo(&[VK_MENU]);
    wait(100);
    let (g, s) = (got(), said());
    t.say("Alt is told of and the game still gets it", has(&s, "rig alt true") && has(&s, "rig alt false") && has(&g, "+Alt") && has(&g, "-Alt"), format!("game {g:?}, app {s:?}"));

    for (what, at) in [("off every place", OFF), ("on a place", TAKES)] {
        t.fresh();
        go(at);
        wait(500);
        let (from, was) = (Instant::now(), cpu(t.pid));
        wait(5000);
        let share = (cpu(t.pid) - was).as_secs_f64() / from.elapsed().as_secs_f64() * 100.;
        t.say(&format!("no work with the list unchanged and the mouse still, {what}"), share < 1., format!("{share:.2} % of one core"));
    }
}

/// Our window gets no mouse of its own while you play: all of it is handed on.
fn handed_on(t: &mut Try) {
    t.tell("areas on");
    // `rig <what> at x,y`, a pixel off at most.
    let near = |l: &[String], what: &str, (x, y): (i32, i32)| l.iter().filter_map(|s| s.strip_prefix(what)?.strip_prefix(" at ")?.split_once(',')).any(|(a, b)| a.parse().is_ok_and(|a: i32| (a - x).abs() < 2) && b.parse().is_ok_and(|b: i32| (b - y).abs() < 2));
    t.fresh();
    go(TAKES);
    go((TAKES.0 + 41, TAKES.1 + 23));
    let over = pointer::now();
    let s = said();
    t.say("the mouse on a place is seen there, with the gold arrow as its pointer", has(&s, "rig hover 1 true") && over.starts_with("gold "), format!("{s:?}, the pointer {over}"));
    click();
    let s = said();
    t.say("a click lands where the mouse is", near(&s, "rig pressed 1", (TAKES.0 + 41, TAKES.1 + 23)) && has(&s, "rig let go 1"), format!("{s:?}"));
    mouse(MOUSEEVENTF_RIGHTDOWN, 0, 0, 0);
    wait(60);
    mouse(MOUSEEVENTF_RIGHTUP, 0, 0, 0);
    wait(100);
    for by in [120i32, -120] { mouse(MOUSEEVENTF_WHEEL, 0, 0, by as u32); wait(100) }
    let (g, s) = (got(), said());
    let at = (TAKES.0 + 41, TAKES.1 + 23);
    t.say("so do a right click and the wheel, up and down", near(&s, "rig right 1", at) && near(&s, "rig wheel 1 up", at) && near(&s, "rig wheel 1 down", at) && t.playing(), format!("app {s:?}, game {g:?}, in front {}", who()));
    go(OFF);
    let s = said();
    t.say("the mouse gone from the place is seen too", has(&s, "rig hover 1 false"), format!("{s:?}"));

    t.fresh();
    go(TAKES);
    button(true);
    go(OFF);
    button(false);
    // Who is told of its end is asked here, not how soon: while the app draws it hears of it later.
    let (mut s, until) = (vec![], Instant::now() + Duration::from_secs(1));
    loop {
        wait(100);
        s.extend(said());
        if has(&s, "rig let go outside 1") || Instant::now() > until { break }
    }
    let g = got();
    t.say("a drag from a place ends outside it for us, and the game gets nothing of it", has(&s, "rig let go outside 1") && !has(&g, "press") && !has(&g, "let go") && t.playing(), format!("app {s:?}, game {g:?}, in front {}", who()));
    click();
    let g = got();
    t.say("the next click there is the game's again", has(&g, "press") && has(&g, "let go"), format!("{g:?}"));
    t.fresh();
    mouse(MOUSEEVENTF_WHEEL, 0, 0, 120);
    wait(100);
    let s = said();
    t.say("the wheel beside the places isn't ours", !s.iter().any(|l| l.contains("wheel")), format!("{s:?}"));

    t.tell("moves");
    go(TAKES);
    button(true);
    // Well ahead of the place each time, as a quick hand is.
    for at in [(500, 300), (800, 420), (1100, 600)] { go(at) }
    button(false);
    wait(150);
    let (g, s) = (got(), said());
    t.say("a place dragged across the screen goes along to the end", s.iter().any(|l| near(std::slice::from_ref(&l.replace("dragged to", "dragged at")), "rig dragged", (1000, 550))) && !has(&s, "rig drag lost") && g.is_empty() && t.playing(), format!("app {s:?}, game {g:?}, in front {}", who()));
    go((1110, 610));
    click();
    let (g, s) = (got(), said());
    t.say("and takes clicks where it is now", has(&s, "rig click 1") && !has(&g, "press"), format!("app {s:?}, game {g:?}"));
    t.tell("areas on");

    t.fresh();
    go(TOLD);
    t.tell("takes on");
    click();
    let (g, s) = (got(), said());
    t.say("a place that starts taking clicks under a still mouse has the next one", has(&s, "rig click 2") && !has(&g, "press") && t.playing(), format!("app {s:?}, game {g:?}, in front {}", who()));
    t.tell("areas on");

    t.fresh();
    go(TAKES);
    button(true);
    t.tell("areas off");
    button(false);
    wait(100);
    go(OFF);
    click();
    let g = got();
    t.say("the place gone in the middle of a press leaves nothing behind", g.ends_with(&["press".into(), "let go".into()]), format!("{g:?}"));
    t.tell("areas on");
}

/// A line a click on the dock asks for, as Invite does, and getting the front back.
fn asked_by_a_click(t: &mut Try, other: HWND) {
    t.tell("areas on");
    let line = |s: &[String], how: &str| s.iter().filter(|l| l.starts_with("rig line ") && l.contains(how)).count();
    t.fresh();
    t.tell("says /invite Someone");
    go(TAKES);
    click();
    wait(900);
    let (g, s) = (got(), said());
    t.say("a click on a place that types a line: once, with the game in front all along", pastes(&g) == 1 && has(&g, "paste[/invite Someone]") && line(&s, "sent") == 1 && t.playing() && !s.iter().any(|l| l.contains("rig focus")), format!("app {s:?}, game {g:?}, in front {}", who()));
    t.stuck("a line asked for by a click");
    t.tell("areas on");

    // Nobody has the front after a click on another program's overlay that takes
    // clicks and refuses the front: the one way a player gets there (front.rs).
    let mut odd = Kill(Command::new(std::env::current_exe().unwrap()).arg("--odd").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().expect("the other program's overlay"));
    let _ = BufReader::new(odd.0.stdout.take().unwrap()).read_line(&mut String::new());
    // By a click, as a player: Windows doesn't let this program take the front back then.
    let into_the_game = || { go(OFF); click(); wait(300) };
    let nobody = |t: &mut Try, what: &str| {
        into_the_game();
        t.fresh();
        go((700, 550));
        click();
        go(OFF);
        got();
        said();
        let none = front().is_invalid();
        if !none { t.say(&format!("nobody in front for {what}"), false, format!("couldn't be brought about, in front {}", who())) }
        none
    };
    if nobody(t, "F5") {
        combo(&[VK_F5]);
        wait(1200);
        let (g, s) = (got(), said());
        t.say("nobody in front: F5 brings the game back and types its line once", pastes(&g) == 1 && has(&g, "paste[/hideout]") && t.playing(), format!("app {s:?}, game {g:?}, in front {}", who()));
        t.stuck("F5 with nobody in front");
    }
    t.tell("says /invite Someone");
    if nobody(t, "a click on a place") {
        go(TAKES);
        click();
        wait(1200);
        let (g, s) = (got(), said());
        t.say("nobody in front: a click on a place brings the game back and types its line once", pastes(&g) == 1 && has(&g, "paste[/invite Someone]") && line(&s, "sent") == 1 && t.playing(), format!("app {s:?}, game {g:?}, in front {}", who()));
        t.stuck("a click on a place with nobody in front");
    }
    t.tell("areas on");
    if nobody(t, "a line with no input") {
        t.tell("chat hello");
        let still = front().is_invalid();
        // The app asks for the front first, and tells once that is refused.
        let (from, mut s) = (Instant::now(), said());
        while !has(&s, "rig dropped hello") && from.elapsed() < Duration::from_millis(1000) { wait(10); s.extend(said()) }
        let mut g = got();
        into_the_game();
        wait(1000);
        g.extend(got());
        t.say("nobody in front: a line with no key or click behind it is dropped and told, and not typed later", has(&s, "rig dropped hello") && still && has(&g, "press") && pastes(&g) == 0 && !g.iter().any(|k| k.starts_with('+')) && t.playing(), format!("app {s:?}, game {g:?}, in front {}", who()));
    }
    // The refusal costs the hotkeys nothing.
    if nobody(t, "F5 after a refusal") {
        t.tell("chat hello");
        combo(&[VK_F5]);
        wait(1200);
        let (g, s) = (got(), said());
        t.say("nobody in front: F5 still works after such a line, and types only its own", pastes(&g) == 1 && has(&g, "paste[/hideout]") && t.playing(), format!("app {s:?}, game {g:?}, in front {}", who()));
        t.stuck("F5 after a refused line");
    }
    drop(odd);
    into_the_game();
    t.fresh();
    to_front(other);
    wait(400);
    got();
    t.tell("chat hello");
    wait(1000);
    let (g, s) = (got(), said());
    t.say("another program in front: a line doesn't pull the game over it", front() == other && g.is_empty(), format!("app {s:?}, game {g:?}, in front {}", who()));
}

fn alt(t: &mut Try, other: HWND) {
    t.tell("areas on");
    t.fresh();
    keys(&[(VK_MENU, true)]);
    wait(150);
    let early = overlay_shows(t.pid);
    wait(450);
    let held = overlay_shows(t.pid);
    keys(&[(VK_MENU, false)]);
    wait(250);
    let s = said();
    t.say("Alt held alone hides everything and lets it back", early && !held && overlay_shows(t.pid), format!("{s:?}"));
    t.stuck("Alt held alone, the game in front all along");
    keys(&[(VK_CONTROL, true), (VK_MENU, true)]);
    wait(600);
    let shows = overlay_shows(t.pid);
    keys(&[(VK_MENU, false), (VK_CONTROL, false)]);
    t.say("Ctrl and Alt together hide nothing", shows, "");
    wait(150);
    t.stuck("Ctrl and Alt, the game in front all along");
    // As Alt + Tab does it: this script takes the front from the game with Alt
    // down, so Windows gives the key-up to the other window, with or without us.
    t.fresh();
    keys(&[(VK_MENU, true)]);
    wait(600);
    to_front(other);
    wait(300);
    keys(&[(VK_MENU, false)]);
    wait(150);
    let o = std::mem::take(&mut *OTHER.lock().unwrap());
    to_front(t.game);
    wait(500);
    let (g, s) = (got(), said());
    t.say("Alt let go in another program doesn't leave it hidden", overlay_shows(t.pid), format!("{s:?}"));
    t.say("and that program got the key-up, the game nothing more", has(&o, "-Alt") && !g.iter().any(|k| k != "+Alt" && k != "again Alt"), format!("other {o:?}, game {g:?}"));
    combo(&[VK_MENU]);
    wait(150);
    t.stuck("Alt let go elsewhere and pressed once more in the game");
}

/// Two different lines both go out, in order; a double click is one; and what can't go out in time is told, and never typed later.
fn lines_close_together(t: &mut Try, other: HWND) {
    let g0 = t.game;
    let pasted = |g: &[String]| g.iter().filter(|k| k.starts_with("paste[")).cloned().collect::<Vec<_>>();
    t.tell("restore on");
    let lost = |s: &[String]| s.iter().filter(|l| l.starts_with("rig dropped ")).cloned().collect::<Vec<_>>();
    t.fresh();
    put_text(g0, "MINE");
    // 150 ms after each.
    t.tell("chat @Ann hi");
    t.tell("stash life");
    combo(&[VK_F5]);
    wait(1500);
    let (g, s, now) = (got(), said(), text(g0));
    t.say("a whisper, a stash search and F5 close together all go out, in order", pasted(&g) == ["paste[@Ann hi]", "paste[life]", "paste[/hideout]"] && lost(&s).is_empty() && now == "MINE", format!("{:?}, app {s:?}, clipboard {now}", pasted(&g)));
    t.stuck("three lines close together");
    wait(600);
    for ask in ["chat @Ann hi", "stash life"] {
        t.fresh();
        for _ in 0..2 { t.tell(ask) }
        wait(1200);
        let g = got();
        t.say(&format!("a double click sends once ({ask})"), pastes(&g) == 1, format!("{:?}", pasted(&g)));
    }
    t.fresh();
    for q in ["a", "b", "c", "d", "e"] { t.tell_now(&format!("stash {q}")) }
    wait(1500);
    let (g, s, up) = (pasted(&got()), said(), holds());
    wait(2000);
    let (late, gone) = (pasted(&got()), lost(&s));
    let all: Vec<String> = g.iter().map(|p| p[6..p.len() - 1].to_string()).chain(gone.iter().map(|l| l["rig dropped ".len()..].to_string())).collect();
    let note: Vec<&String> = s.iter().filter(|l| l.starts_with("note: Not sent: ")).collect();
    // By what stands on the screen at one moment: a line for each note comes again whenever the list changes.
    let most = s.iter().filter_map(|l| serde_json::from_str::<serde_json::Value>(l.strip_prefix("overlay where ")?).ok())
        .map(|w| w["words"].as_array().map_or(0, |w| w.iter().filter(|w| w[0].as_str().is_some_and(|t| t.starts_with("Not sent"))).count())).max().unwrap_or(0);
    t.say("five searches at once: the first ones in order, the rest told with one note over the game and never typed", most == 1 && all == ["a", "b", "c", "d", "e"] && !g.is_empty() && !gone.is_empty() && late.is_empty() && has(&s, "rig why busy") && !note.is_empty() && note.iter().all(|n| n.contains("the stash search. Too many at once")) && up.contains("a note"), format!("typed {g:?}, dropped {gone:?}, later {late:?}, notes {note:?}, at one time {most}, on screen: {up}"));
    t.stuck("five searches at once");
    // As fast as the game takes them: one each 250 ms.
    t.fresh();
    let all: Vec<String> = (1..=10).map(|n| format!("@Buyer_{n} line {n} of ten, whole to its end")).collect();
    for l in &all { t.tell_now(&format!("chat {l}")); wait(250) }
    wait(1500);
    let (g, s) = (got(), said());
    t.say("ten chat lines close together all go out, whole, in order and once", pasted(&g) == all.iter().map(|l| format!("paste[{l}]")).collect::<Vec<_>>() && lost(&s).is_empty() && t.playing(), format!("{:?}, app {s:?}", pasted(&g)));
    t.stuck("ten chat lines");
    t.fresh();
    to_front(other);
    wait(400);
    got();
    OTHER.lock().unwrap().clear();
    t.tell("chat @Buyer_1 thanks");
    wait(1000);
    // It hears what is typed: a key of its own shows that.
    combo(&[letter('A')]);
    wait(100);
    let (g, o, s) = (got(), std::mem::take(&mut *OTHER.lock().unwrap()), said());
    t.say("one asked for with another program in front isn't typed, and is told", front() == other && g.is_empty() && o == ["+A", "-A"] && lost(&s) == ["rig dropped @Buyer_1 thanks"], format!("game {g:?}, other {o:?}, app {s:?}"));
}
fn typing(t: &mut Try, other: HWND) {
    let g0 = t.game;
    let f5 = |t: &mut Try, ms: u64| { combo(&[VK_F5]); wait(ms); let g = got(); (pastes(&g), line(&g), t.playing()) };
    t.tell("restore on");
    t.fresh();
    put_text(g0, "MINE");
    let (n, keys_, _) = f5(t, 900);
    t.say("F5 types /hideout once", n == 1 && keys_.contains("paste[/hideout]"), &keys_);
    let now = text(g0);
    t.say("the clipboard is put back", now == "MINE", &now);
    t.stuck("F5");
    // One pixel, as a 32-bit picture.
    let picture: Vec<u8> = [40u32, 1, 1, 0x0020_0001, 0, 4, 0, 0, 0, 0, 0x00AA_BBCC].iter().flat_map(|v| v.to_le_bytes()).collect();
    put(g0, PICTURE, &picture);
    f5(t, 900);
    let back = read(g0, PICTURE).is_some_and(|p| p.windows(3).any(|b| b == [0xCC, 0xBB, 0xAA]));
    t.say("a picture is put back too", back, "");
    t.fresh();
    for _ in 0..30 { keys(&[(VK_F5, true)]); wait(33) }
    keys(&[(VK_F5, false)]);
    wait(500);
    let n = pastes(&got());
    t.say("F5 held for a second types one line", n == 1, n);
    wait(1200);
    got();
    combo(&[VK_F5]);
    wait(60);
    combo(&[VK_F5]);
    wait(600);
    let n = pastes(&got());
    t.say("F5 twice within a quarter of a second types one line", n == 1, n);

    for (what, open) in [("the game in front", false), ("the overlay open", true)] {
        t.fresh();
        if open { combo(&[VK_SHIFT, VK_SPACE]); wait(700); got(); }
        keys(&[(VK_SHIFT, true)]);
        t.tell("stash life");
        wait(900);
        let g = got();
        keys(&[(VK_SHIFT, false)]);
        wait(200);
        let (shift, find) = (g.iter().position(|k| k == "-Shift"), g.iter().position(|k| k == "+F"));
        t.say(&format!("a page's stash search with {what} and Shift held"), t.playing() && pastes(&g) == 1 && line(&g).ends_with("Ctrl F Ctrl V paste[life] Enter") && find.is_some() && (open || shift < find && shift.is_some()), format!("{g:?}"));
        t.stuck("a stash search");
    }
    t.fresh();
    to_front(other);
    wait(400);
    got();
    OTHER.lock().unwrap().clear();
    combo(&[VK_F5]);
    t.tell("stash life");
    t.tell("chat hello");
    wait(1000);
    let (g, o, s) = (got(), std::mem::take(&mut *OTHER.lock().unwrap()), said());
    // Its own F5, which also shows that this window hears what is typed. Nothing else.
    let only_f5 = o == ["+F5", "-F5"];
    t.say("another program in front: nothing is typed anywhere, and the page is told", g.is_empty() && only_f5 && front() == other && has(&s, "rig dropped hello") && has(&s, "rig dropped life"), format!("game {g:?}, other {o:?}, app {s:?}"));
}

fn timing(t: &mut Try, files: &[std::path::PathBuf]) {
    let mut own = vec![];
    for f in files.iter().cycle().take(11) {
        t.fresh();
        *ITEM.lock().unwrap() = std::fs::read_to_string(f).unwrap();
        go((screen().0 * 3 / 4, screen().1 / 2));
        said();
        keys(&[(VK_CONTROL, true)]);
        wait(30);
        combo(&[letter('D')]);
        wait(700);
        keys(&[(VK_CONTROL, false)]);
        let s = said();
        let ms = |l: &str, what: &str| l.split(what).nth(1).and_then(|r| r.split_whitespace().next()).and_then(|n| n.parse::<f64>().ok());
        if let Some(l) = s.iter().find(|l| l.starts_with("check: copied")) && let (Some(c), Some(b)) = (ms(l, "copied "), ms(l, "built ")) { own.push(b - c) }
        go((60, screen().1 - 60));
        wait(400);
    }
    // The first one also waits for what is only read then.
    let mut rest = own.get(1..).unwrap_or_default().to_vec();
    rest.sort_by(f64::total_cmp);
    let middle = rest.get(rest.len() / 2).copied().unwrap_or(f64::NAN);
    t.say("from the item's text to the window the main thread works for about 1 ms", rest.len() >= 8 && middle <= 1.5, format!("middle {middle:.1} ms of {rest:.1?}"));
    t.stuck("the price checks");
}
fn items(t: &mut Try, files: &[std::path::PathBuf]) {
    if all() { timing(t, files) }
    t.fresh();
    *ITEM.lock().unwrap() = std::fs::read_to_string(&files[0]).unwrap();
    keys(&[(VK_MENU, true)]);
    wait(60);
    keys(&[(letter('I'), true), (letter('I'), false)]);
    wait(600);
    keys(&[(VK_MENU, false)]);
    wait(300);
    let g = got();
    let copies = g.iter().filter(|k| *k == "+C").count();
    t.say("Alt + I copies the item once", copies == 1, format!("{g:?}"));
    t.stuck("an item key with Alt held");
    t.fresh();
    ITEM.lock().unwrap().clear();
    put_text(t.game, "MINE");
    combo(&[VK_MENU, letter('I')]);
    wait(900);
    let (now, s) = (text(t.game), said());
    t.say("no item under the mouse: the clipboard is as it was", now == "MINE" && s.iter().any(|l| l.contains("no item text")), format!("{now:?}, {s:?}"));
}

/// The game looks at the keys only a while after the C was sent, and copies nothing with Alt down or Ctrl up.
fn items_late(t: &mut Try, other: HWND, files: &[std::path::PathBuf]) {
    let item = std::fs::read_to_string(&files[0]).unwrap();
    let (f, q) = (letter('F'), letter('Q'));
    let up = |k: VIRTUAL_KEY| unsafe { GetAsyncKeyState(k.0 as i32) } >= 0;
    // Wine lets go of what is held as a window changes, and tells the game nothing of it: then the game's word counts.
    let held_by_game = |k: VIRTUAL_KEY| std::env::var_os("WOKE_WINE").is_some() && DOWN.lock().unwrap().contains(&k.0);
    let tap = |k: VIRTUAL_KEY| { keys(&[(k, true)]); wait(15); keys(&[(k, false)]) };
    t.tell("restore on");
    // Then nobody is told of the item.
    const AWAY: &str = "wasn't in front all along";
    // `ends`: what the app may say of left Alt at the end; any, where that is a matter of a moment.
    let round = |t: &mut Try, late: i64, what: &str, main: VIRTUAL_KEY, with_item: bool, ends: &[&str], play: &dyn Fn(&mut Try) -> Result<(), String>| {
        t.fresh();
        LOOKS.store(late, Ordering::Relaxed);
        *ITEM.lock().unwrap() = if with_item { item.clone() } else { String::new() };
        put_text(t.game, "MINE");
        wait(60);
        got();
        said();
        let played = play(t);
        let (from, mut s) = (Instant::now(), said());
        while from.elapsed() < Duration::from_millis(900) && !s.iter().any(|l| l.contains("item key ")) { wait(10); s.extend(said()) }
        wait(250);
        for k in [main, VK_MENU, VK_SHIFT, VK_CONTROL] { if !up(k) || held_by_game(k) { keys(&[(k, false)]) } }
        wait(60);
        s.extend(said());
        let g = got();
        let (copies, looked): (usize, Vec<&String>) = (g.iter().filter(|k| *k == "+C").count(), g.iter().filter(|k| k.starts_with("looked")).collect());
        let plain = g.iter().filter(|k| **k == format!("+{}", name(main.0)) || **k == format!("again {}", name(main.0))).count();
        let told: Vec<&String> = s.iter().filter(|l| l.contains("item key ")).collect();
        let end = told.len() == 1 && (ends.is_empty() || ends.iter().any(|e| told[0].contains(e)));
        let failed = s.iter().any(|l| l.starts_with("no item text for "));
        // What the item opened, once it's there: Escape before that is the game's.
        if with_item && ends == ["it opens the overlay"] { let from = Instant::now(); while t.playing() && from.elapsed() < Duration::from_millis(2500) { wait(10) } wait(150); }
        for _ in 0..3 { if t.playing() { break } combo(&[VK_ESCAPE]); back_in(t, 800); wait(150); }
        let (free, clip, g2) = (t.free(&BTreeSet::from([VK_CONTROL.0, VK_MENU.0, VK_SHIFT.0, VK_ESCAPE.0, main.0])), text(t.game), got());
        let right = played.is_ok() && copies == 1 && looked.iter().all(|l| *l == "looked: Ctrl down, Alt up") && looked.len() == 1 && plain == 0 && end && (failed != with_item || ends == [AWAY]) && free.is_ok() && clip == "MINE";
        t.say(&format!("{what}, and the game looks at the keys {late} ms after the C: it copies once, no plain key, none stuck, the clipboard put back"), right,
            format!("{played:?}, {copies} copies, {looked:?}, plain {}: {plain}, no item: {failed}, {told:?}, {free:?}, clipboard {:?}, game {g:?} then {g2:?}, in front {}", name(main.0), clip.chars().take(12).collect::<String>(), who()));
    };
    const AGAIN: &str = "let go and pressed again";
    const GO: &[&str] = &["left Alt wasn't let go", "the player let go too", "pressed again:", "it opens the overlay", AGAIN];
    for late in [0i64, 16, 50, 120] {
        // Windows tells of a hotkey's press as the hotkey only, where Wine tells of the key too.
        t.tell(if late == 16 { "hotkeys-only off" } else { AS_WINDOWS });
        round(t, late, "Alt held and F, with an item", f, true, &["it opens the overlay"], &|_| { keys(&[(VK_MENU, true)]); wait(60); tap(f); wait(500); Ok(()) });
        round(t, late, "Alt held and F, with no item", f, false, &[AGAIN], &|_| {
            keys(&[(VK_MENU, true)]);
            wait(60);
            tap(f);
            wait(850);
            if up(VK_MENU) && !held_by_game(VK_MENU) { return Err("Alt isn't down again".into()) }
            Ok(())
        });
        round(t, late, "Alt let go together with F", f, true, &[], &|_| { keys(&[(VK_MENU, true)]); wait(60); keys(&[(f, true), (f, false), (VK_MENU, false)]); Ok(()) });
        round(t, late, "Alt let go during the copy", f, true, GO, &|_| { keys(&[(VK_MENU, true)]); wait(60); keys(&[(f, true), (f, false)]); wait(late as u64 / 2); keys(&[(VK_MENU, false)]); Ok(()) });
        round(t, late, "Alt let go right as the copy ends", f, false, &["the player let go too", AGAIN], &|_| { keys(&[(VK_MENU, true)]); wait(60); tap(f); wait(485); keys(&[(VK_MENU, false)]); Ok(()) });
        round(t, late, "Alt held and F held, so that it repeats", f, false, &[AGAIN], &|_| {
            keys(&[(VK_MENU, true)]);
            wait(60);
            keys(&[(f, true)]);
            wait(250);
            for _ in 0..20 { keys(&[(f, true)]); wait(33) }
            Ok(())
        });
        round(t, late, "Alt held and F twice, 100 ms apart", f, false, &[AGAIN], &|_| { keys(&[(VK_MENU, true)]); wait(60); tap(f); wait(85); tap(f); wait(700); Ok(()) });
        round(t, late, "Alt held, F, and Q 100 ms later", q, false, &["Alt + F, Alt + Q"], &|_| { keys(&[(VK_MENU, true)]); wait(60); tap(f); wait(85); tap(q); wait(700); Ok(()) });
        for hold in [100u64, 400, 1000] {
            // On screen soon after the item came, and from then on for as long as Alt is held.
            round(t, late, &format!("Alt held and Q, whose check leaves the game the keyboard, Alt for {hold} ms after it"), q, true, &[AGAIN], &|t| {
                keys(&[(VK_MENU, true)]);
                wait(60);
                tap(q);
                let (from, mut away, mut looks) = (Instant::now(), vec![], 0);
                let first = late as u64 + 80;
                while from.elapsed() < Duration::from_millis(hold.max(first + 60)) {
                    let at = from.elapsed().as_millis();
                    if at >= first as u128 { looks += 1; if !overlay_shows(t.pid) { away.push(at) } }
                    wait(20);
                }
                let (playing, down) = (t.playing(), !up(VK_MENU) || held_by_game(VK_MENU));
                keys(&[(VK_MENU, false)]);
                if !playing { return Err("the game lost the keyboard".into()) }
                if !down { return Err("Alt isn't down again".into()) }
                if !away.is_empty() { return Err(format!("the check doesn't show in {} of {looks} looks, first after {} ms, last after {}", away.len(), away[0], away[away.len() - 1])) }
                Ok(())
            });
        }
        for (what, held) in [("Ctrl and Alt held and W", [VK_CONTROL, VK_MENU]), ("Alt and Shift held and J", [VK_SHIFT, VK_MENU])] {
            let k = letter(if held[0] == VK_CONTROL { 'W' } else { 'J' });
            round(t, late, what, k, false, &[AGAIN], &|_| { keys(&[(held[0], true), (held[1], true)]); wait(60); tap(k); wait(700); Ok(()) });
        }
        round(t, late, "Ctrl held and D", letter('D'), true, &["wasn't let go"], &|_| { keys(&[(VK_CONTROL, true)]); wait(60); tap(letter('D')); wait(500); Ok(()) });
        round(t, late, "a tap of 40 ms on Alt + F", f, true, &[], &|_| { combo(&[VK_MENU, f]); Ok(()) });
        // To another program meanwhile, with Alt held all along.
        OTHER.lock().unwrap().clear();
        round(t, late, "Alt held and F, and to another program meanwhile", f, false, &[AWAY], &|t| {
            keys(&[(VK_MENU, true)]);
            wait(60);
            tap(f);
            wait(late as u64 + 40);
            to_front(other);
            wait(700);
            let was = up(VK_MENU);
            keys(&[(VK_MENU, false)]);
            wait(100);
            let o = std::mem::take(&mut *OTHER.lock().unwrap());
            to_front(t.game);
            wait(300);
            if !was || o.iter().any(|k| k.starts_with(['+', 'a', 'p'])) { return Err(format!("the other program got {o:?}, Alt up there: {was}")) }
            Ok(())
        });
    }
    // One item after the other with Alt held all along: the check of the first is shut by then.
    for (what, k) in [("Alt + F", f), ("Alt + Q", q)] {
        t.fresh();
        LOOKS.store(16, Ordering::Relaxed);
        *ITEM.lock().unwrap() = item.clone();
        got();
        said();
        keys(&[(VK_MENU, true)]);
        wait(60);
        tap(k);
        wait(700);
        let opened = t.ours();
        if opened { combo(&[VK_ESCAPE]); back_in(t, 1500); wait(400); }
        // Wine may have let go of it as the first check came on screen: seen the first time after a start.
        if up(VK_MENU) && held_by_game(VK_MENU) { keys(&[(VK_MENU, true)]) }
        tap(k);
        wait(700);
        keys(&[(VK_MENU, false)]);
        wait(60);
        for _ in 0..3 { if t.playing() { break } combo(&[VK_ESCAPE]); back_in(t, 800); wait(150); }
        let (g, n) = (got(), name(k.0));
        // The check that left the game the keyboard goes as the mouse does.
        go((300, 300));
        go((900, 700));
        let right = g.iter().filter(|k| *k == "+C").count() == 2 && g.iter().filter(|k| k.starts_with("looked")).all(|k| k == "looked: Ctrl down, Alt up") && !has(&g, &format!("+{n}"));
        t.say(&format!("{what} twice with Alt held all along, the second after the first was seen: both copy, no plain key"), right, format!("the overlay opened: {opened}, game {g:?}"));
    }
    // A click right after the key, with Ctrl down for the copy.
    t.fresh();
    LOOKS.store(120, Ordering::Relaxed);
    ITEM.lock().unwrap().clear();
    got();
    keys(&[(VK_MENU, true)]);
    wait(60);
    tap(f);
    mouse(MOUSEEVENTF_LEFTDOWN, 0, 0, 0);
    mouse(MOUSEEVENTF_LEFTUP, 0, 0, 0);
    wait(700);
    keys(&[(VK_MENU, false)]);
    wait(60);
    let g = got();
    t.say("a click right after Alt + F is a plain click", has(&g, "press") && !has(&g, "press with Ctrl"), format!("{g:?}"));
    // A key of the player's while Ctrl is down for the copy.
    t.fresh();
    LOOKS.store(60, Ordering::Relaxed);
    ITEM.lock().unwrap().clear();
    keys(&[(VK_MENU, true)]);
    wait(60);
    got();
    tap(f);
    tap(letter('G'));
    wait(800);
    keys(&[(VK_MENU, false)]);
    wait(100);
    let g = got();
    t.say("another key right after Alt + F reaches the game without our Ctrl", has(&g, "+G") && !g.iter().any(|k| k.ends_with("with Ctrl")), format!("{g:?}"));
    t.stuck("that key");
    // Seen through with Alt it's back at the F, and our own Alt after the copy doesn't hide it once more.
    t.tell("areas on");
    t.fresh();
    LOOKS.store(50, Ordering::Relaxed);
    wait(300);
    keys(&[(VK_MENU, true)]);
    wait(60);
    tap(f);
    let (from, mut away) = (Instant::now(), 0);
    while from.elapsed() < Duration::from_millis(1100) { away += !overlay_shows(t.pid) as usize; wait(10) }
    keys(&[(VK_MENU, false)]);
    wait(300);
    t.say("the overlay stays on screen all through Alt + F", away == 0 && overlay_shows(t.pid), format!("away {away} times"));
    // Held alone it looks at the game, and the F brings the overlay back at once.
    t.fresh();
    wait(300);
    keys(&[(VK_MENU, true)]);
    wait(500);
    let through = !overlay_shows(t.pid);
    tap(f);
    wait(150);
    let (from, mut away) = (Instant::now(), 0);
    while from.elapsed() < Duration::from_millis(900) { away += !overlay_shows(t.pid) as usize; wait(10) }
    keys(&[(VK_MENU, false)]);
    wait(300);
    t.say("Alt held alone looks at the game, and Alt + F brings the overlay back for good", through && away == 0 && overlay_shows(t.pid), format!("looked at the game: {through}, away {away} times after the F"));
    tap(letter('G'));
    wait(300);
    keys(&[(VK_MENU, true)]);
    wait(500);
    let through = !overlay_shows(t.pid);
    keys(&[(VK_MENU, false)]);
    wait(200);
    t.say("and Alt held alone after a plain key looks at the game once more", through && overlay_shows(t.pid), format!("looked at the game: {through}"));
    t.tell("areas off");
    t.tell(usual());
    t.stuck("Alt + F with the dock's places on");
    LOOKS.store(-1, Ordering::Relaxed);
}

const RESCUE: [VIRTUAL_KEY; 4] = [VK_CONTROL, VK_SHIFT, VK_MENU, VK_SPACE];
/// Until the game has the front: after how many ms.
fn back_in(t: &Try, ms: u64) -> Option<u128> {
    let from = Instant::now();
    while !t.playing() && from.elapsed() < Duration::from_millis(ms) { wait(10) }
    t.playing().then(|| from.elapsed().as_millis())
}
/// As a player does, by its own key: only then does Windows let it have the front.
fn by_its_key(t: &mut Try, what: &str) -> bool {
    t.fresh();
    combo(&[VK_SHIFT, VK_SPACE]);
    let from = Instant::now();
    while !t.ours() && from.elapsed() < Duration::from_millis(2000) { wait(10) }
    wait(300);
    let (ours, open, shows) = (t.ours(), is_open(t), overlay_shows(t.pid));
    t.say(&format!("{what}: its own key opens the overlay, in front"), ours && open && shows, format!("open: {open}, on screen: {shows}, in front {}", who()));
    ours && open
}
/// A click and a chat key, while the overlay's thread is still stopped.
fn game_has_all(t: &mut Try, what: &str) {
    go(OFF);
    got();
    click();
    let g = got();
    t.say(&format!("{what}: a click is the game's"), has(&g, "press") && has(&g, "let go") && t.playing(), format!("{g:?}, in front {}", who()));
    combo(&[VK_F5]);
    wait(500);
    let g = got();
    t.say(&format!("{what}: a chat key types in the game, once"), pastes(&g) == 1 && has(&g, "paste[/hideout]"), format!("{g:?}"));
}
/// Waits until it answers again, for at most so long: nothing of the time before comes up over the game, and its key works as ever.
fn quiet_again(t: &mut Try, what: &str, ms: u64) { quiet_but(t, what, ms, None) }
/// `normal`: see `Try::stuck_but`.
fn quiet_but(t: &mut Try, what: &str, ms: u64, normal: Option<&BTreeSet<u16>>) {
    let mut rose = BTreeSet::new();
    let (from, mut there) = (Instant::now(), None);
    said();
    t.tell_now("state");
    // Every look, not only the last: a window that opens and shuts again is one too many.
    while there.is_none_or(|at: Instant| at.elapsed() < Duration::from_millis(1500)) && from.elapsed() < Duration::from_millis(ms) {
        if !t.playing() { rose.insert(who()); }
        if there.is_none() && said().iter().any(|l| l.contains("did state: ")) { there = Some(Instant::now()) }
        wait(5);
    }
    said();
    t.tell("state");
    let state = said().into_iter().find(|l| l.contains("did state: ")).unwrap_or("no word from the app".into());
    t.say(&format!("{what}: once it answers nothing opens, and the game keeps the front"), there.is_some() && state.contains("open=false active=false") && rose.is_empty(), format!("{state}, in front meanwhile {rose:?}"));
    match normal { Some(n) => t.stuck_but(what, n), None => t.stuck(what) }
    // A window that came back and still takes the clicks.
    game_has_all(t, &format!("{what}, once it answers"));
    let up = by_its_key(t, &format!("{what}, afterwards"));
    combo(&[VK_SHIFT, VK_SPACE]);
    let took = back_in(t, 1500);
    t.say(&format!("{what}, afterwards: the same key shuts it"), up && took.is_some(), format!("{took:?} ms, in front {}", who()));
}
/// The check key opens the check in front, and it's on screen.
fn checks(t: &mut Try, what: &str) {
    let from = Instant::now();
    let mut s = vec![];
    while from.elapsed() < Duration::from_millis(1500) && !(t.ours() && s.iter().any(|l: &String| l.starts_with("check: copied"))) { s.extend(said()); wait(10) }
    // Windows may leave the keyboard with the game after a copy: `usable` is about that.
    let (ours, shows) = (t.ours() || t.playing(), overlay_shows(t.pid));
    t.say(what, ours && shows && s.iter().any(|l| l.starts_with("check: copied")), format!("{s:?}, on screen: {shows}, in front {}", who()));
}
/// The overlay open and its thread stopped, then the rescue key. No key for an item: that is `hung_check`.
fn hung_open(t: &mut Try) {
    for (what, hung) in [("the overlay hangs while it is open", true), ("the overlay hangs as the rescue key goes down", false)] {
        t.fresh();
        t.tell("restore on");
        put_text(t.game, "MINE");
        if !by_its_key(t, what) { continue }
        if hung { t.tell("hang 5000") } else { t.tell_now("hang 5000"); wait(30) }
        let ours = t.ours();
        combo(&RESCUE);
        let took = back_in(t, 1500);
        t.say(&format!("{what}: the rescue key gives the game its front back"), ours && took.is_some(), format!("ours before: {ours}, after {took:?} ms, in front {}", who()));
        game_has_all(t, what);
        wait(1000);
        game_has_all(t, &format!("{what}, a second later"));
        quiet_again(t, what, 8000);
        let now = text(t.game);
        t.say(&format!("{what}: the clipboard is put back"), now == "MINE", now);
    }
}
/// The same with the check key pressed twice in the hang: it copies, and may not bring the stuck overlay up.
fn hung_check(t: &mut Try, item: &std::path::Path) {
    let what = "the overlay hangs, and the check key after the rescue key";
    t.fresh();
    t.tell("restore on");
    put_text(t.game, "MINE");
    *ITEM.lock().unwrap() = std::fs::read_to_string(item).unwrap();
    if !by_its_key(t, what) { return }
    t.tell("hang 6000");
    combo(&RESCUE);
    let took = back_in(t, 1500);
    t.say(&format!("{what}: the game has the front"), took.is_some(), format!("{took:?} ms, in front {}", who()));
    for n in ["first", "second"] {
        got();
        combo(&[VK_CONTROL, letter('D')]);
        wait(600);
        let g = got();
        t.say(&format!("{what}: the {n} one copies once, and the game keeps the front"), g.iter().filter(|k| *k == "+C").count() == 1 && t.playing(), format!("{g:?}, in front {}", who()));
        game_has_all(t, &format!("{what}, the {n} one"));
    }
    quiet_again(t, what, 9000);
    let now = text(t.game);
    t.say(&format!("{what}: the clipboard is put back"), now == "MINE", now);
    works_again(t, what);
}
/// The next check opens as ever.
fn works_again(t: &mut Try, what: &str) {
    t.fresh();
    combo(&[VK_CONTROL, letter('D')]);
    checks(t, &format!("{what}: the next check key opens the check"));
    combo(&RESCUE);
    let took = back_in(t, 1500);
    t.say(&format!("{what}: and the rescue key shuts it"), took.is_some(), format!("{took:?} ms, in front {}", who()));
    wait(300);
}
/// Nobody presses anything: the app itself sees that its overlay is stuck, and gives the game all back.
fn hung_alone(t: &mut Try) {
    let what = "the overlay hangs and nobody presses the rescue key";
    t.fresh();
    t.tell("restore on");
    put_text(t.game, "MINE");
    // As long as the longest step that was measured, with some to spare: that is no hang.
    if !by_its_key(t, "a long step") { return }
    t.tell("hang 700");
    wait(1300);
    let (ours, open) = (t.ours(), is_open(t));
    t.say("a step of 0.7 s is no hang: the overlay stays open and in front", ours && open, format!("open: {open}, in front {}", who()));
    combo(&[VK_SHIFT, VK_SPACE]);
    back_in(t, 1500);
    // Nothing hangs, and Escape shuts it: Shift went down in the game and came up in the overlay here too.
    let control = "the overlay opened by its key and shut with Escape";
    if !by_its_key(t, control) { return }
    combo(&[VK_ESCAPE]);
    let took = back_in(t, 1500);
    wait(300);
    // As a player is quick or slow, it came up in the one or the other.
    let normal = BTreeSet::from([VK_SHIFT.0]);
    t.say(&format!("{control}: the game has the front"), took.is_some(), format!("{took:?} ms, in front {}", who()));
    t.stuck_but(control, &normal);
    if !by_its_key(t, what) { return }
    t.tell_now("hang 6000");
    let took = back_in(t, 3000);
    t.say(&format!("{what}: the game has the front within 2 s"), took.is_some_and(|ms| ms <= 2000), format!("{took:?} ms, in front {}", who()));
    game_has_all(t, what);
    quiet_but(t, what, 9000, Some(&normal));
    // During play, with the mouse on a place of the dock: that comes back by itself, with no key.
    let what = "the overlay hangs with the mouse on the dock";
    t.fresh();
    t.tell("areas on");
    go(TAKES);
    t.tell_now("hang 5000");
    wait(2000);
    got();
    click();
    let g = got();
    t.say(&format!("{what}: after two seconds a click there is the game's"), has(&g, "press") && t.playing(), format!("{g:?}, in front {}", who()));
    go(OFF);
    go(TAKES);
    click();
    let g = got();
    t.say(&format!("{what}: also when the mouse comes back"), has(&g, "press") && t.playing(), format!("{g:?}"));
    go(OFF);
    wait(4500);
    said();
    go(TAKES);
    wait(300);
    click();
    let (g, s) = (got(), said());
    t.say(&format!("{what}: once it answers the place is on screen and works again"), has(&s, "rig click 1") && !has(&g, "press") && overlay_shows(t.pid) && t.playing(), format!("app {s:?}, game {g:?}, on screen: {}", overlay_shows(t.pid)));
    t.tell("areas off");
    t.fresh();
    t.stuck(what);
}
/// It answers the check key, and hangs on the item itself, with the overlay open or about to.
fn hung_item(t: &mut Try, item: &std::path::Path) {
    for (what, rescue) in [("the item itself hangs the overlay", false), ("the item itself hangs the overlay, and the rescue key", true)] {
        t.fresh();
        t.tell("restore on");
        put_text(t.game, "MINE");
        *ITEM.lock().unwrap() = std::fs::read_to_string(item).unwrap();
        t.tell("slow 6000");
        combo(&[VK_CONTROL, letter('D')]);
        // Either is right: it hangs on the item before it has said that it's there, or just after.
        let (from, mut opened) = (Instant::now(), false);
        while from.elapsed() < Duration::from_millis(if rescue { 400 } else { 2000 }) { opened |= t.ours(); wait(5) }
        if rescue { combo(&RESCUE); wait(300) }
        t.say(&format!("{what}: the game has the front"), t.playing(), format!("in front {}; the overlay had opened before: {opened}", who()));
        game_has_all(t, what);
        // Else the item never came, and nothing hung.
        said();
        t.tell("state");
        let hangs = !said().iter().any(|l| l.contains("did state: "));
        t.say(&format!("{what}: it hung all the while"), hangs, "");
        quiet_again(t, what, 9000);
        let now = text(t.game);
        t.say(&format!("{what}: the clipboard is put back"), now == "MINE", now);
        works_again(t, what);
    }
}
/// The overlay's thread stops while the game is played. Keys for an item, and the overlay's own.
fn hung_play(t: &mut Try, other: HWND, item: &std::path::Path) {
    t.fresh();
    t.tell("restore on");
    put_text(t.game, "MINE");
    *ITEM.lock().unwrap() = std::fs::read_to_string(item).unwrap();
    // A short one: the answer still comes in time. Whether the front does is up to Windows, as the keys are up by then.
    let (had, all) = usable(t, other, "the app is busy for 0.3 s", |t| { t.tell_now("hang 300"); wait(30); combo(&[VK_CONTROL, letter('D')]) });
    println!("NOTE the app is busy for 0.3 s: {had} of {all} checks had the keyboard by themselves");
    put_text(t.game, "MINE");
    // The same with a skill meanwhile: the check comes without the keyboard, and the next keys are the game's too.
    let what = "the app is busy for 0.5 s, and the player plays on";
    t.fresh();
    t.tell_now("hang 500");
    wait(30);
    combo(&[VK_CONTROL, letter('D')]);
    wait(150);
    combo(&[letter('Q')]);
    got();
    let (from, mut s) = (Instant::now(), vec![]);
    while from.elapsed() < Duration::from_millis(1500) && on_check(&s).is_none() { s.extend(said()); wait(10) }
    wait(300);
    combo(&[letter('W')]);
    wait(200);
    let g = got();
    let late = s.iter().chain(&said()).any(|l| l.contains("another key was pressed since"));
    t.say(&format!("{what}: the check is shown, and the game has the keys"), late && overlay_shows(t.pid) && t.playing() && has(&g, "+W"), format!("said late: {late}, in front {}, game {g:?}", who()));
    combo(&[VK_ESCAPE]);
    wait(400);
    let (g, s) = (got(), state(t));
    t.say(&format!("{what}: Escape shuts it, and the game hears nothing of that"), all_shut(&s) && t.playing() && !has(&g, "+Esc"), format!("{s}, game {g:?}"));
    let what = "the app hangs during play";
    put_text(t.game, "MINE");
    t.fresh();
    t.tell("hang 5500");
    for (key, name) in [(&[VK_CONTROL, letter('D')][..], "the check key"), (&[VK_SHIFT, VK_SPACE][..], "the overlay's key"), (&[VK_CONTROL, letter('D')][..], "the check key again")] {
        combo(key);
        wait(300);
        t.say(&format!("{what}: {name} leaves the game its front"), t.playing(), format!("in front {}", who()));
        game_has_all(t, &format!("{what}, after {name}"));
    }
    quiet_again(t, what, 9000);
    let now = text(t.game);
    t.say(&format!("{what}: the clipboard is put back"), now == "MINE", now);
    works_again(t, what);

    let what = "the app hangs, and the player goes to another program after the check key";
    t.fresh();
    t.tell("hang 1500");
    combo(&[VK_CONTROL, letter('D')]);
    wait(100);
    to_front(other);
    let (from, mut left) = (Instant::now(), String::new());
    while from.elapsed() < Duration::from_millis(3000) { if front() != other { left = who() } wait(10) }
    let open = is_open(t);
    t.say(&format!("{what}: it keeps the front, and nothing of ours is over it"), left.is_empty() && !open && !overlay_shows(t.pid), format!("open: {open}, in front meanwhile {left:?}"));
    t.fresh();
    t.stuck(what);
}
/// The game hangs, or a program that copied something: the app's keys are heard all the same.
fn hung_others(t: &mut Try, other: HWND, item: &std::path::Path) {
    const AT_ONCE: u64 = 700;
    let hang = |h: HWND, ms: usize| { let _ = unsafe { PostMessageW(Some(h), HANG, WPARAM(ms), LPARAM(0)) }; wait(100) };
    // The app logs a key as it hears it.
    let hears = |key: &str| { let from = Instant::now(); while from.elapsed() < Duration::from_millis(2000) { if said().iter().any(|l| l.contains(&format!("hotkey {key}"))) { return from.elapsed().as_millis() as u64 } wait(5) } u64::MAX };
    /// The same, and all the app says for `ms`.
    fn hears_all(key: &str, ms: u64) -> (u64, Vec<String>) {
        let (from, mut heard, mut all) = (Instant::now(), u64::MAX, vec![]);
        while from.elapsed() < Duration::from_millis(ms) {
            let new = said();
            if heard == u64::MAX && new.iter().any(|l| l.contains(&format!("hotkey {key}"))) { heard = from.elapsed().as_millis() as u64 }
            all.extend(new);
            wait(5);
        }
        (heard, all)
    }
    // A chat line, or some of its keys: none may go out without the line itself on the clipboard.
    let half = |g: &[String]| g.iter().any(|k| k.starts_with("paste[") || ["+Enter", "+V", "+A", "+F", "+Up", "+Esc"].contains(&k.as_str()));
    // Not when it is this app that has it open, waiting for the hung one.
    let told_why = |s: &[String]| s.iter().any(|l| l.starts_with("note: ") && l.contains("Another program is using the clipboard"))
        && s.iter().any(|l| l.contains("the clipboard is held open by ") && !l.ends_with("a program that doesn't say")) && !s.iter().any(|l| l.contains("the clipboard is open in this app"));
    // Its own line waits for the hung one, and it says so.
    let waits_itself = |s: &[String]| s.iter().any(|l| l.starts_with("note: Not sent")) && s.iter().any(|l| l.contains("the clipboard takes long: the program that copied last doesn't answer"));
    *ITEM.lock().unwrap() = std::fs::read_to_string(item).unwrap();
    t.fresh();
    hang(t.game, 3500);
    // This one opens the overlay, so it asks for the front of a game that hangs.
    combo(&[VK_SHIFT, VK_SPACE]);
    let first = hears("Shift + Space");
    combo(&[VK_CONTROL, VK_SHIFT, VK_MENU, VK_SPACE]);
    wait(400);
    said();
    combo(&[VK_F5]);
    let next = hears("F5");
    t.say("the game hangs: the overlay's key and the one after it are heard at once", first < AT_ONCE && next < AT_ONCE, format!("the overlay's {first} ms, F5 {next} ms, in front {}", who()));
    wait(4000);
    t.stuck("a hung game");

    // Without a key of ours: what Windows itself, or another program, makes of a promise nobody keeps.
    t.fresh();
    promise(other);
    hang(other, 3500);
    let (opened, emptied, by) = copy_beside_a_promise(t.game);
    let what = "a program that promised a text hangs, and no key of ours: another program than this app holds the clipboard, or nobody";
    let saw = format!("a copy of the stand-in's own got it after {opened:?} ms, held till then by {by:?}, and had it empty after {emptied:?} ms more");
    // This app opens it without saying who, as others may.
    // For as long as the hang: then nobody can copy, whatever this app does.
    // Or nobody has it open, and Windows itself makes whoever empties it wait for the program that promised: the game's copy,
    // and this app's line, wait as long then. Which of the two it is depends on what else runs on the PC.
    let emptying = by.is_empty() && opened.is_some_and(|ms| ms < 1000) && emptied.is_none_or(|ms| ms >= 3000);
    let outside = emptying || !by.is_empty() && by.iter().all(|b| b != "a program that doesn't say" && !b.starts_with("woke") && !b.starts_with("acts")) && opened.is_none_or(|ms| ms >= 3000);
    if by.contains("a program that doesn't say") { println!("UNPROVEN {what}: {saw}. `front.exe clipboard` does the same without the app") } else { t.say(what, !by.iter().any(|b| b.starts_with("woke")), saw) }
    wait(3500);

    // It only promises a text, and Windows waits for it as somebody reads it.
    t.tell("restore on");
    t.fresh();
    promise(other);
    hang(other, 4500);
    HELD.lock().unwrap().clear();
    combo(&[VK_CONTROL, letter('D')]);
    let (key, s) = hears_all("Ctrl + D", 900);
    let g = got();
    let copied = g.iter().filter(|k| *k == "+C").count() == 1;
    let kept = s.iter().any(|l| l.contains("can't be kept"));
    let what = "a program that promised a text hangs: the check key copies from the game, and the item arrives";
    let arrived = copied && kept && s.iter().any(|l| l.starts_with("check: copied"));
    if outside && !arrived {
        t.say("a program that promised a text hangs, and nobody can copy: the check key is heard at once, only copies, and says why nothing came", key < AT_ONCE && copied && kept && !half(&g) && told_why(&s), format!("heard after {key} ms, {s:?}, {g:?}"))
    } else if !not_ours(&s, what) { t.say(what, arrived, format!("{s:?}, {g:?}")) } else { t.say("a program that promised a text hangs: the check key copies from the game", copied && kept, format!("{s:?}, {g:?}")) }
    // The check may be open now, and a chat key is the game's.
    combo(&RESCUE);
    back_in(t, 1500);
    wait(4000);
    t.stuck("a hung program");
    works_again(t, "once the hung program answers");
    // The game's own copy took the place of the promise: a new one, and only the chat key.
    t.fresh();
    promise(other);
    hang(other, 3500);
    HELD.lock().unwrap().clear();
    combo(&[VK_F5]);
    let (key, s) = hears_all("F5", 1200);
    let g = got();
    let what = "a program that promised a text hangs: a chat key types in the game, once";
    let typed = pastes(&g) == 1 && has(&g, "paste[/hideout]");
    if outside && !typed {
        t.say("a program that promised a text hangs, and nobody can copy: a chat key is heard at once, types nothing, and says why", key < AT_ONCE && s.iter().any(|l| l.contains("can't be kept")) && !half(&g) && (told_why(&s) || emptying && waits_itself(&s)), format!("heard after {key} ms, {g:?}, {s:?}"))
    } else if !not_ours(&s, what) { t.say(what, typed && s.iter().any(|l| l.contains("can't be kept")), format!("{g:?}, {s:?}")) }
    wait(3000);
    t.stuck("a hung program and a chat key");

    // And one after the other.
    t.fresh();
    promise(other);
    hang(other, 4000);
    combo(&[VK_CONTROL, letter('D')]);
    let first = hears("Ctrl + D");
    wait(300);
    combo(&[VK_F5]);
    let next = hears("F5");
    t.say("a program that promised a text hangs: the keys after one another are heard at once", first < AT_ONCE && next < AT_ONCE, format!("the check key {first} ms, F5 {next} ms"));
    wait(4500);
    combo(&RESCUE);
    back_in(t, 1500);
    put_text(t.game, "");
    t.fresh();
    combo(&[VK_F5]);
    wait(900);
    let g = got();
    t.say("once it answers a chat key types again", pastes(&g) == 1, format!("{g:?}"));
    t.stuck("a promised text");
}
/// A text that is only made when somebody asks for it.
fn promise(by: HWND) {
    if !open(by) { return println!("NOTE nothing was promised: {} has the clipboard open", clipboard_holder()) }
    unsafe { let _ = EmptyClipboard(); let _ = SetClipboardData(TEXT, None); let _ = CloseClipboard(); }
}
/// As the game copies, with nobody's help: ms until the clipboard is open, ms until it is empty, and who had it till then.
fn copy_beside_a_promise(game: HWND) -> (Option<u128>, Option<u128>, BTreeSet<String>) {
    let (h, (tx, rx)) = (game.0 as isize, mpsc::channel());
    // On a thread of its own: if Windows waits for the hung program, this test doesn't.
    std::thread::spawn(move || unsafe {
        let from = Instant::now();
        while OpenClipboard(Some(HWND(h as *mut _))).is_err() {
            let _ = tx.send(Err(clipboard_holder()));
            if from.elapsed() > Duration::from_secs(6) { return }
            wait(2);
        }
        let _ = tx.send(Ok(from.elapsed().as_millis()));
        let from = Instant::now();
        let _ = EmptyClipboard();
        let _ = CloseClipboard();
        let _ = tx.send(Ok(from.elapsed().as_millis()));
    });
    let (mut took, mut by) = (vec![], BTreeSet::new());
    while took.len() < 2 && let Ok(m) = rx.recv_timeout(Duration::from_secs(7)) { match m { Ok(ms) => took.push(ms), Err(who) => { by.insert(who); } } }
    (took.first().copied(), took.get(1).copied(), by)
}
/// The stand-in couldn't copy, or the app couldn't write its line, for another program had the clipboard: that is said, and no fault of the app's.
fn not_ours(s: &[String], what: &str) -> bool {
    let mut by = std::mem::take(&mut *HELD.lock().unwrap());
    by.extend(s.iter().filter_map(|l| l.split_once("the clipboard is held open by ").map(|l| l.1.to_string())));
    // This app opens it without saying who: only a name of another program clears it.
    let named = by.iter().any(|b| b != "a program that doesn't say" && !b.starts_with("woke") && !b.starts_with("acts"));
    let ours = s.iter().any(|l| l.contains("the clipboard is open in this app"));
    if named && !ours { println!("UNPROVEN {what}: another program had the clipboard open, {by:?}") }
    named && !ours
}
fn is_open(t: &mut Try) -> bool { state(t).contains("active=true") }
/// The overlay opens, and Windows leaves the front with the game.
fn refused(t: &mut Try, other: HWND) {
    fn opened(t: &mut Try) { t.fresh(); t.tell("refuse on"); t.tell("open"); wait(500); }
    t.tell("restore on");
    opened(t);
    let open = is_open(t);
    t.say("refused the front, the overlay is open over the game, which keeps the keyboard", open && overlay_shows(t.pid) && t.playing(), format!("open: {open}, in front {}", who()));
    combo(&[VK_F5]);
    wait(1200);
    let (g, open) = (got(), is_open(t));
    t.say("F5 works there: its line reaches the game once, and the overlay shuts", pastes(&g) == 1 && has(&g, "paste[/hideout]") && !open && t.playing(), format!("open: {open}, game {g:?}"));
    t.stuck("F5 with a refused overlay");
    opened(t);
    got();
    t.tell("stash life");
    wait(1200);
    let (g, open) = (got(), is_open(t));
    t.say("so does a page's stash search", pastes(&g) == 1 && has(&g, "paste[life]") && !open && t.playing(), format!("open: {open}, game {g:?}"));
    opened(t);
    t.tell("refuse off");
    combo(&[VK_SHIFT, VK_SPACE]);
    wait(700);
    let shut = !is_open(t) && t.playing();
    combo(&[VK_SHIFT, VK_SPACE]);
    wait(700);
    t.say("its key shuts it, and the next press gets the front", shut && t.ours(), format!("shut: {shut}, in front {}", who()));
    combo(&[VK_SHIFT, VK_SPACE]);
    wait(700);
    opened(t);
    to_front(other);
    wait(700);
    got();
    OTHER.lock().unwrap().clear();
    combo(&[VK_F5]);
    wait(700);
    let (g, o, shows) = (got(), std::mem::take(&mut *OTHER.lock().unwrap()), overlay_shows(t.pid));
    t.say("then to another program: the overlay is gone and the hotkeys are that program's", g.is_empty() && has(&o, "+F5") && !shows && front() == other, format!("shows: {shows}, game {g:?}, other {o:?}"));
    t.tell("refuse off");
    t.fresh();
    t.stuck("a refused overlay");
}

/// The middle of the check's name, from its last "overlay where".
fn on_check(all: &[String]) -> Option<(i32, i32)> { on_part(all, "name") }
fn on_part(all: &[String], part: &str) -> Option<(i32, i32)> {
    let v: serde_json::Value = all.iter().rev().find_map(|l| serde_json::from_str(l.strip_prefix("overlay where ")?).ok())?;
    let at = v["areas"].as_array()?.iter().find(|a| a[0] == part)?[1].as_array()?.iter().filter_map(|n| n.as_f64()).collect::<Vec<_>>();
    (at.len() == 4).then(|| ((at[0] + at[2] / 2.) as i32, (at[1] + at[3] / 2.) as i32))
}
/// Its thread may be a moment at something else, on a busy PC: a second is no hang.
fn state(t: &mut Try) -> String {
    said();
    t.tell("state");
    let from = Instant::now();
    loop {
        if let Some(l) = said().into_iter().find(|l| l.contains("did state: ")) { return l }
        if from.elapsed() > Duration::from_millis(1000) { return "no word from the app".into() }
        wait(10)
    }
}
fn all_shut(s: &str) -> bool { s.contains("open=false active=false") }
/// `opens` brings a check up, and Windows may give it the keyboard or not. Whichever it is, the player can do with it what
/// they want, and the game has its keys. How often it had the keyboard, of how many.
fn usable(t: &mut Try, other: HWND, what: &str, opens: impl Fn(&mut Try)) -> (usize, usize) {
    let (mut had, mut all) = (0, 0);
    for way in ["Escape", "a click on it", "the check key again", "the overlay's key", "another program"] {
        t.fresh();
        opens(t);
        let (from, mut s) = (Instant::now(), vec![]);
        while from.elapsed() < Duration::from_millis(2000) && !(s.iter().any(|l: &String| l.starts_with("check: copied")) && on_check(&s).is_some()) { s.extend(said()); wait(10) }
        // Whoever is to have the front has it by then.
        wait(400);
        s.extend(said());
        let (at, front, shows) = (on_check(&s), t.ours(), overlay_shows(t.pid));
        all += 1;
        had += front as usize;
        let why: Vec<&String> = s.iter().filter(|l| l.contains("refused") || l.contains("without the keyboard")).collect();
        let up = s.iter().filter(|l| l.starts_with("check: copied")).count() == 1 && at.is_some() && shows && (front || t.playing());
        let has_it = if front { "with the keyboard" } else { "without the keyboard, which the game keeps" };
        t.say(&format!("{what}, for {way}: the check is open, once"), up, format!("{has_it}; {why:?}, in front {}", who()));
        if !up { combo(&RESCUE); back_in(t, 1500); continue }
        got();
        if front {
            combo(&[VK_ESCAPE]);
            let took = back_in(t, 1500);
            wait(300);
            let (g, s) = (got(), state(t));
            t.say(&format!("{what}, it has the keyboard: Escape shuts it, and the game hears nothing of that"), took.is_some() && all_shut(&s) && !has(&g, "+Esc"), format!("{took:?} ms, {s}, game {g:?}"));
            // Its keys may have come up in the overlay.
            t.stuck_but(&format!("{what}, {way}"), &BTreeSet::from([VK_CONTROL.0, letter('D').0, VK_ESCAPE.0]));
            continue
        }
        match way {
            "Escape" => {
                combo(&[letter('K')]);
                wait(200);
                let (g, open) = (got(), is_open(t));
                t.say(&format!("{what}, it has no keyboard: the player's keys are the game's, and it stays"), line(&g) == "K" && open && t.playing(), format!("game {g:?}, open: {open}"));
                // Held for longer than Windows waits with its repeats.
                keys(&[(VK_ESCAPE, true)]);
                wait(500);
                for _ in 0..8 { keys(&[(VK_ESCAPE, true)]); wait(33) }
                keys(&[(VK_ESCAPE, false)]);
                wait(200);
                let (g, s) = (got(), state(t));
                t.say(&format!("{what}, it has no keyboard: Escape shuts it, and the game hears nothing of that, held for long too"), all_shut(&s) && t.playing() && !g.iter().any(|k| k.ends_with("Esc") && !k.starts_with('-')), format!("{s}, game {g:?}"));
                combo(&[VK_ESCAPE]);
                wait(200);
                let g = got();
                t.say(&format!("{what}: the next Escape is the game's again"), line(&g) == "Esc" && t.playing(), format!("game {g:?}"));
            }
            "a click on it" => {
                go(at.unwrap());
                click();
                let from = Instant::now();
                while !(t.ours() && is_open(t)) && from.elapsed() < Duration::from_millis(2500) { wait(50) }
                wait(200);
                let (g, open) = (got(), is_open(t));
                t.say(&format!("{what}, it has no keyboard: a click on it gives it the keyboard"), t.ours() && open && !has(&g, "press"), format!("in front {}, open: {open}, game {g:?}", who()));
                combo(&[VK_ESCAPE]);
                let took = back_in(t, 1500);
                wait(300);
                let (g, s) = (got(), state(t));
                t.say(&format!("{what}: and then Escape shuts it, and the game hears nothing of that"), took.is_some() && all_shut(&s) && !has(&g, "+Esc"), format!("{took:?} ms, {s}, game {g:?}"));
            }
            "the check key again" => {
                said();
                combo(&[VK_CONTROL, letter('D')]);
                wait(900);
                let (g, s) = (got(), said());
                let (copies, checks) = (g.iter().filter(|k| *k == "+C").count(), s.iter().filter(|l| l.starts_with("check: copied")).count());
                let open = is_open(t);
                t.say(&format!("{what}, it has no keyboard: the check key checks the item under the mouse, once"), copies == 1 && checks == 1 && open, format!("{copies} copies, {checks} checks, open: {open}, in front {}", who()));
                combo(&[VK_ESCAPE]);
                back_in(t, 1500);
                wait(300);
                let (g, s) = (got(), state(t));
                t.say(&format!("{what}: and Escape shuts that one, unheard by the game"), all_shut(&s) && t.playing() && !has(&g, "+Esc"), format!("{s}, game {g:?}, in front {}", who()));
            }
            "the overlay's key" => {
                combo(&[VK_SHIFT, VK_SPACE]);
                wait(500);
                let s = state(t);
                t.say(&format!("{what}, it has no keyboard: the overlay's own key shuts it"), all_shut(&s) && t.playing(), format!("{s}, in front {}", who()));
            }
            _ => {
                to_front(other);
                wait(500);
                OTHER.lock().unwrap().clear();
                combo(&[VK_ESCAPE]);
                wait(200);
                let o = std::mem::take(&mut *OTHER.lock().unwrap());
                t.say(&format!("{what}, it has no keyboard, and the player goes to another program: Escape is that program's"), has(&o, "+Esc") && front_is(other) && !overlay_shows(t.pid), format!("it got {o:?}, in front {}", who()));
            }
        }
        // The overlay's own key goes down in the game and may come up elsewhere, as ever.
        t.stuck_but(&format!("{what}, {way}"), &BTreeSet::from([VK_SHIFT.0]));
    }
    t.fresh();
    (had, all)
}
fn front_is(h: HWND) -> bool { front() == h }
/// The check key where Windows refuses the front.
fn refused_check(t: &mut Try, other: HWND, item: &std::path::Path) {
    *ITEM.lock().unwrap() = std::fs::read_to_string(item).unwrap();
    t.tell("refuse on");
    let (had, _) = usable(t, other, "refused the front", |_| combo(&[VK_CONTROL, letter('D')]));
    // Shift may be held from the overlay's key, or to attack in place.
    t.fresh();
    combo(&[VK_CONTROL, letter('D')]);
    wait(900);
    let up = is_open(t);
    got();
    combo(&[VK_SHIFT, VK_ESCAPE]);
    wait(300);
    let (g, s) = (got(), state(t));
    t.say("refused the front: Escape with Shift held shuts it too, unheard by the game", up && all_shut(&s) && t.playing() && !has(&g, "+Esc"), format!("open before: {up}, {s}, game {g:?}"));
    t.stuck("Escape with Shift");
    // A line that waited for the one before is typed over a check that opened since. Its own Escape is the game's.
    t.fresh();
    t.tell_now("chat @Ann one");
    t.tell_now("chat @Ann two");
    wait(90);
    combo(&[VK_CONTROL, letter('D')]);
    wait(1500);
    let (g, s) = (got(), said());
    let shut = state(t);
    let opened = s.iter().any(|l| l.contains("without the keyboard"));
    let last = g.iter().rposition(|k| k.starts_with("paste["));
    t.say("refused the front, and a line that waited is typed: both lines come whole, and the game gets their last Escape", pastes(&g) == 2 && last.is_some_and(|i| has(&g[i..], "+Esc")) && opened && all_shut(&shut), format!("the check opened without the keyboard: {opened}, then {shut}, game {g:?}"));
    t.say("refused the front, no check had the keyboard by itself", had == 0, format!("{had} had it"));
    t.tell("refuse off");
    t.fresh();
    t.stuck("a refused check");
}
/// A quick tap, and a game that takes its time to copy: Windows may keep the front from the overlay then, as the key is up by
/// the time the item is here. The check is of use all the same, and how often it had the keyboard is told.
fn quick_tap(t: &mut Try, other: HWND, item: &std::path::Path) {
    const TIMES: usize = 4;
    for lag in [30u64, 60, 120] {
        for (name, press) in [("Ctrl + D", [VK_CONTROL, letter('D')]), ("Alt + I", [VK_MENU, letter('I')])] {
            let (mut had, mut fine, mut saw) = (0, 0, vec![]);
            for _ in 0..TIMES {
                t.fresh();
                *ITEM.lock().unwrap() = std::fs::read_to_string(item).unwrap();
                LAG.store(lag, Ordering::Relaxed);
                combo(&press);
                let (from, mut s, mut front) = (Instant::now(), vec![], false);
                while from.elapsed() < Duration::from_millis(900) { s.extend(said()); front |= t.ours(); wait(5) }
                let g = got();
                let (copies, checked, shows) = (g.iter().filter(|k| *k == "+C").count(), s.iter().any(|l| l.starts_with("check: copied")), overlay_shows(t.pid));
                had += front as usize;
                // What Alt + I opens depends on the item: there it's only who had the front.
                let right = copies == 1 && (name == "Alt + I" || checked && shows);
                combo(&[VK_ESCAPE]);
                back_in(t, 1500);
                wait(200);
                let (g, s2) = (got(), state(t));
                let shut = name == "Alt + I" || all_shut(&s2) && t.playing() && !has(&g, "+Esc");
                let free = t.free(&BTreeSet::from([VK_CONTROL.0, VK_MENU.0, letter('D').0, letter('I').0, VK_ESCAPE.0]));
                if right && shut && free.is_ok() { fine += 1 } else { saw.push(format!("{copies} copies, checked: {checked}, on screen: {shows}, after Escape {s2}, game {g:?}, {free:?}, in front {}, {:?}", who(), s.iter().filter(|l| l.contains("refused") || l.contains("Escape") || l.contains("no item")).collect::<Vec<_>>())) }
                if !t.playing() || !all_shut(&s2) { combo(&RESCUE); back_in(t, 1500); wait(200) }
            }
            let does = if name == "Alt + I" { "copies the item once" } else { "opens the check, which has the keyboard, and Escape shuts it unheard by the game" };
            t.say(&format!("a tap of 40 ms on {name}, and the game copies after {lag} ms: it {does}"), fine == TIMES && had == TIMES, format!("{fine} of {TIMES}; the overlay had the keyboard {had} of {TIMES} times; {}", saw.join("; ")));
        }
    }
    LAG.store(60, Ordering::Relaxed);
    let (had, all) = usable(t, other, "a tap, and the copy 60 ms later", |_| combo(&[VK_CONTROL, letter('D')]));
    LAG.store(0, Ordering::Relaxed);
    t.say("each of those checks had the keyboard", had == all, format!("{had} of {all} had the keyboard"));
}

/// Ctrl held and D pressed twice: one check, and never a plain D for the game or the overlay.
fn check_key_twice(t: &mut Try, files: &[std::path::PathBuf]) {
    let items: Vec<String> = files.iter().take(2).map(|f| std::fs::read_to_string(f).unwrap()).collect();
    let d = letter('D');
    // Which of the two the check shows, by its last words.
    let shows = |s: &[String]| -> Option<usize> {
        let v: serde_json::Value = s.iter().rev().filter_map(|l| serde_json::from_str::<serde_json::Value>(l.strip_prefix("overlay where ")?).ok()).find(|v| v["areas"].as_array().is_some_and(|a| a.iter().any(|a| a[0] == "name")))?;
        let words: Vec<&str> = v["words"].as_array()?.iter().filter_map(|w| w[0].as_str()).collect();
        // By its name or base, else by what it is ("Body Armour"), where the two differ in that.
        let class = |i: &String| i.lines().next().and_then(|l| l.strip_prefix("Item Class: ")).unwrap_or("").trim().trim_end_matches('s').to_string();
        items.iter().position(|i| i.lines().skip(2).take(2).any(|l| !l.starts_with("--") && words.contains(&l.trim())))
            .or_else(|| items.iter().position(|i| class(&items[0]) != class(&items[1]) && words.contains(&class(i).as_str())))
    };
    t.tell("restore on");
    let opened = |t: &mut Try, s: &mut Vec<String>| { let from = Instant::now(); while from.elapsed() < Duration::from_millis(1500) && !(s.iter().any(|l| l.starts_with("check: copied")) && on_check(s).is_some()) { s.extend(said()); wait(10) } wait(200); s.extend(said()); t.ours() };
    // (Wine lets go of every held key as the mouse moves, so it stays put there.)
    let shut = |t: &mut Try| { combo(&[VK_ESCAPE]); let back = back_in(t, 1500); wait(300); back.is_some() };
    // `ACTS_AGAIN=8`: only the steps "D again as the copy ends", so many times over, for what goes wrong once in many tries.
    // `ACTS_WAY=refused`: only the ways of it with that in their words.
    let again: usize = std::env::var("ACTS_AGAIN").ok().and_then(|n| n.parse().ok()).unwrap_or(0);
    // `ACTS_ESC=30`: only the step "Escape, and D right after it", 1 to 12 ms after, so many times over.
    let escs: usize = std::env::var("ACTS_ESC").ok().and_then(|n| n.parse().ok()).unwrap_or(0);
    // `ACTS_LATE_ESC=40`: only Escape 20 ms after the check's key, in a game that copies after 60 ms, so many times over.
    let late: usize = std::env::var("ACTS_LATE_ESC").ok().and_then(|n| n.parse().ok()).unwrap_or(0);
    for (what, moves, pinned) in [("on one item", false, false), ("the mouse on another item for the second", true, false), ("with another check pinned", false, true)] {
        if again > 0 || escs > 0 || late > 0 { break }
        for lag in [15u64, 60] {
            for gap in [20u64, 80, 400] {
                t.fresh();
                LAG.store(0, Ordering::Relaxed);
                let mut pin = None;
                if pinned {
                    *ITEM.lock().unwrap() = items[1].clone();
                    combo(&[VK_CONTROL, d]);
                    let mut s = vec![];
                    opened(t, &mut s);
                    pin = on_part(&s, "pin");
                    if let Some(at) = pin { go(at); click(); }
                    shut(t);
                    let s = state(t);
                    if !(s.contains("pinned=true") && t.playing()) { t.say(&format!("Ctrl held and D twice, {what}: a check is pinned, with the game in front"), false, format!("{s}, in front {}", who())); continue }
                    go((900, 700));
                }
                put_text(t.game, "MINE");
                got();
                said();
                *ITEM.lock().unwrap() = items[0].clone();
                LAG.store(lag, Ordering::Relaxed);
                let from = Instant::now();
                let until = |ms: u64| while from.elapsed() < Duration::from_millis(ms) { std::hint::spin_loop() };
                keys(&[(VK_CONTROL, true), (d, true)]);
                until(gap / 2);
                keys(&[(d, false)]);
                if moves { until(gap * 3 / 4); if std::env::var_os("WOKE_WINE").is_none() { mouse(MOUSEEVENTF_MOVE, 40, 0, 0) } *ITEM.lock().unwrap() = items[1].clone() }
                until(gap);
                keys(&[(d, true)]);
                until(gap + 15);
                keys(&[(d, false)]);
                let mut s = vec![];
                let ours = opened(t, &mut s);
                wait(500);
                s.extend(said());
                keys(&[(VK_CONTROL, false)]);
                wait(200);
                s.extend(said());
                let g = got();
                let (checks, copies) = (s.iter().filter(|l| l.starts_with("check: copied")).count(), g.iter().filter(|k| *k == "+C").count());
                let (plain, item, up) = (g.iter().filter(|k| k.ends_with('D') && !k.starts_with('-')).count(), shows(&s), overlay_shows(t.pid));
                // Without the keyboard the hotkeys are on, and the second one checks once more, as today.
                let kept = s.iter().any(|l| l.contains("open without the keyboard"));
                let search = on_part(&s, "search-box").is_some();
                // Off again by the same click on its pin.
                if pinned && ours && let Some(at) = on_part(&s, "pin").or(pin) { go(at); click(); }
                let back = shut(t);
                let (g2, s2, free, clip) = (got(), state(t), t.free_by_now(&BTreeSet::from([VK_ESCAPE.0])), text(t.game));
                // One in the moment between the copy and the check on screen takes the first one's place: the newest press counts.
                let newer = copies == 2 && gap > lag && gap < lag + 40 && item == Some(if moves { 1 } else { 0 });
                let right = (checks == 1 || (kept || newer) && checks == 2) && plain == 0 && up && !search && back && all_shut(&s2) && s2.contains("pinned=false") && free.is_ok() && clip == "MINE" && item.is_some() && (moves || item == Some(0));
                t.say(&format!("Ctrl held and D twice, {gap} ms apart, {what}, copied after {lag} ms: one check, no plain D, nothing typed, and the clipboard is put back"), right,
                    format!("{checks} checks, {copies} copies, plain D in the game: {plain}, it shows the item of press {:?}, the keyboard: {ours}, on screen: {up}, search open: {search}, shut: {back}, {s2}, {free:?}, clipboard {:?}, game {g:?} then {g2:?}", item.map(|i| i + 1), clip.lines().next().unwrap_or("")));
                if !right {
                    combo(&RESCUE);
                    back_in(t, 1500);
                    wait(200);
                    // Not to be in the way of all that follows.
                    if state(t).contains("pinned=true") {
                        combo(&[VK_CONTROL, d]);
                        let mut s = vec![];
                        opened(t, &mut s);
                        if let Some(at) = on_part(&s, "pin") { go(at); click(); }
                        shut(t);
                    }
                }
            }
        }
    }
    // Wine lets go of keys pressed by a program as a window comes up, and tells the game nothing: such a try says nothing.
    let dropped = |s: &[String]| std::env::var_os("WOKE_WINE").is_some() && s.iter().any(|l| l.contains("Ctrl is up already as the overlay opens"));
    // Pressed again as the first copy ends and the overlay is on its way, is refused the front, or gets it the other way.
    for (way, tell) in [("", "refuse off"), (", the overlay refused the front", "refuse on"), (", with the ordinary way off", "refuse plain")] {
        if escs > 0 || late > 0 { break }
        if again > 0 && std::env::var("ACTS_WAY").is_ok_and(|w| !way.contains(&w)) { continue }
        t.tell("bare on");
        let (mut wrong, mut tries, mut bare, mut lost) = (vec![], 0, 0, 0);
        // Given the front, the overlay has Ctrl up for a few ms only before the keyboard is its own: the last ones make that longer.
        let slower = if tell == "refuse on" { vec![] } else { vec![(30u64, 160), (36, 160), (42, 160), (48, 160)] };
        for (gap, busy) in (0..again.max(1)).flat_map(|_| (10..=60u64).step_by(2)).map(|gap| (gap, 0)).chain(slower) {
            t.fresh();
            t.tell(tell);
            t.tell(&format!("busy-opening {busy}"));
            put_text(t.game, "MINE");
            *ITEM.lock().unwrap() = items[0].clone();
            LAG.store(15, Ordering::Relaxed);
            wait(60);
            got();
            said();
            CTRL_ENDS.store(0, Ordering::SeqCst);
            let from = Instant::now();
            let until = |ms: u64| while from.elapsed() < Duration::from_millis(ms) { std::hint::spin_loop() };
            keys(&[(VK_CONTROL, true), (d, true)]);
            until(gap / 2);
            keys(&[(d, false)]);
            until(gap * 3 / 4);
            // Wine lets go of keys pressed by a program as the mouse moves: Ctrl would be up before the second D.
            if std::env::var_os("WOKE_WINE").is_none() { mouse(MOUSEEVENTF_MOVE, 40, 0, 0) }
            until(gap);
            keys(&[(d, true)]);
            until(gap + 15);
            keys(&[(d, false)]);
            let mut s = vec![];
            opened(t, &mut s);
            wait(300);
            // Or before the copy ended: the game heard an end of Ctrl that is neither the test's nor the app's.
            // Or as the overlay's window comes up, told by the keyboard alone: the test still holds it here. On Windows nobody
            // else may let go of it, so there it stays a fault.
            let spoilt = dropped(&s) || std::env::var_os("WOKE_WINE").is_some() && (CTRL_ENDS.load(Ordering::SeqCst) > 0 || s.iter().any(|l| l.contains("by the keyboard: Ctrl up")));
            keys(&[(VK_CONTROL, false)]);
            wait(100);
            s.extend(said());
            t.tell("refuse off");
            for _ in 0..3 { if t.playing() && all_shut(&state(t)) { break } combo(&[VK_ESCAPE]); back_in(t, 800); wait(150); }
            tries += 1;
            bare += s.iter().any(|l| l.contains("the check's key again") || l.contains("it came as the overlay opened")) as usize;
            let g = got();
            let (plain, copied, check, search) = (g.iter().any(|k| k == "+D" || k == "again D"), g.iter().any(|k| k == "+C"), s.iter().any(|l| l.starts_with("check: copied")), on_part(&s, "search-box").is_some());
            let free = t.free(&BTreeSet::from([VK_ESCAPE.0]));
            if spoilt { lost += 1; println!("NOTE {gap} ms{way}: Wine let go of Ctrl by itself, {} times heard by the game, game {g:?}", CTRL_ENDS.load(Ordering::SeqCst)) } else if plain || !copied || !check || search || free.is_err() { wrong.push(format!("{gap} ms: plain D {plain}, copied {copied}, check {check}, search {search}, {free:?}, {g:?}, the app {:?}", s.iter().filter(|l| !l.starts_with("overlay where")).collect::<Vec<_>>())) }
        }
        t.tell("busy-opening 0");
        t.say(&format!("Ctrl held and D again as the copy ends, 10 to 60 ms after the first{way}: a check each time and never a plain D"), wrong.is_empty() && lost < tries / 2, format!("{tries} tries, in {bare} the second D came with Ctrl up for Windows, {lost} spoilt by Wine, wrong {wrong:?}"));
        if bare == 0 { println!("UNPROVEN Ctrl held and D again{way}: no second D came with Ctrl up for Windows, so that this app takes that one isn't shown") }
    }
    if again > 0 && escs == 0 { t.tell("bare off"); t.tell("refuse off"); return ITEM.lock().unwrap().clear() }
    // Right after Escape, on the way back to the game, with Ctrl held still.
    t.tell("bare on");
    let afters: Vec<u64> = if escs > 0 { (0..escs).flat_map(|_| 1..=12).collect() } else { vec![2, 6, 12, 20, 35, 60, 120] };
    for (way, tell) in [("", "refuse off"), (", the check without the keyboard", "refuse on")] {
        if late > 0 { break }
        let mut wrong = vec![];
        for after in &afters {
            t.fresh();
            t.tell(tell);
            put_text(t.game, "MINE");
            *ITEM.lock().unwrap() = items[0].clone();
            LAG.store(15, Ordering::Relaxed);
            got();
            said();
            keys(&[(VK_CONTROL, true), (d, true)]);
            wait(20);
            keys(&[(d, false)]);
            let mut s = vec![];
            opened(t, &mut s);
            let up = s.iter().any(|l| l.starts_with("check: copied"));
            got();
            keys(&[(VK_ESCAPE, true)]);
            let from = Instant::now();
            while from.elapsed() < Duration::from_millis(*after) { std::hint::spin_loop() }
            keys(&[(d, true)]);
            wait(20);
            keys(&[(d, false), (VK_ESCAPE, false)]);
            wait(700);
            s.extend(said());
            keys(&[(VK_CONTROL, false)]);
            wait(100);
            t.tell("refuse off");
            for _ in 0..3 { if t.playing() && all_shut(&state(t)) { break } combo(&[VK_ESCAPE]); back_in(t, 800); wait(150); }
            let (g, free) = (got(), t.free(&BTreeSet::from([VK_ESCAPE.0])));
            if g.iter().any(|k| k == "+D" || k == "again D") || free.is_err() || !up { wrong.push(format!("{after} ms: a check before it: {up}, {free:?}, {g:?}, the app {:?}", s.iter().filter(|l| !l.starts_with("overlay where")).collect::<Vec<_>>())) }
        }
        t.say(&format!("Ctrl held, Escape, and D {} to {} ms after it{way}: never a plain D", afters[0], afters.last().unwrap()), wrong.is_empty(), format!("{} tries, wrong {wrong:?}", afters.len()));
    }
    t.tell("bare off");
    if escs > 0 { t.tell("refuse off"); return ITEM.lock().unwrap().clear() }
    // Ctrl let go while the check is up: D is the game's from then on.
    for (way, tell) in [("", "refuse off"), (", the check without the keyboard", "refuse on")] {
        if late > 0 { break }
        t.fresh();
        t.tell(tell);
        put_text(t.game, "MINE");
        got();
        keys(&[(VK_CONTROL, true), (d, true)]);
        wait(20);
        keys(&[(d, false)]);
        let mut s = vec![];
        opened(t, &mut s);
        let up = s.iter().any(|l| l.starts_with("check: copied"));
        keys(&[(VK_CONTROL, false)]);
        wait(60);
        t.tell("refuse off");
        combo(&[VK_ESCAPE]);
        back_in(t, 1500);
        wait(300);
        got();
        said();
        combo(&[d]);
        combo(&[d]);
        wait(200);
        let (g, s, now) = (got(), said(), state(t));
        t.say(&format!("Ctrl let go while the check is up{way}, then Escape: D is the game's, both times"), up && g.iter().filter(|k| *k == "+D").count() == 2 && !g.iter().any(|k| k == "+C") && !s.iter().any(|l| l.starts_with("check: copied")), format!("a check before it: {up}, game {g:?}, {now}"));
    }
    // Escape while the game still copies: the check stays shut, and its key works the next time. With the keys in the app's
    // log, so that it shows whether Windows told of that Escape. ACTS_KEYS=off: without, as that asks Windows for the keys anew.
    if std::env::var("ACTS_KEYS").as_deref() != Ok("off") { t.tell("keys on") }
    let tries = if late > 0 { vec![(20u64, 60u64); late] } else { vec![(20, 60), (60, 300), (100, 120)] };
    for (n, (escape, lag)) in tries.into_iter().enumerate() {
        t.fresh();
        put_text(t.game, "MINE");
        *ITEM.lock().unwrap() = items[0].clone();
        LAG.store(lag, Ordering::Relaxed);
        got();
        said();
        // Many times over: at another moment of Windows' own clock each time, which goes on every 15.6 ms.
        let before = Instant::now();
        while late > 0 && before.elapsed() < Duration::from_millis(n as u64 % 16) { std::hint::spin_loop() }
        let from = Instant::now();
        keys(&[(VK_CONTROL, true), (d, true)]);
        while from.elapsed() < Duration::from_millis(escape / 2) { std::hint::spin_loop() }
        // With Ctrl it would be Windows' own Start menu.
        keys(&[(d, false), (VK_CONTROL, false)]);
        while from.elapsed() < Duration::from_millis(escape) { std::hint::spin_loop() }
        combo(&[VK_ESCAPE]);
        wait(900);
        let (g, s, now, clip) = (got(), said(), state(t), text(t.game));
        let (shut_, escapes) = (t.playing() && all_shut(&now) && !overlay_shows(t.pid), g.iter().filter(|k| k.starts_with("+Esc")).count());
        let heard = s.iter().any(|l| l.contains("nothing opens for it") || l.contains("before the overlay was in front: it"));
        LAG.store(15, Ordering::Relaxed);
        combo(&[VK_CONTROL, d]);
        let mut s2 = vec![];
        opened(t, &mut s2);
        let next = s2.iter().any(|l| l.starts_with("check: copied"));
        shut(t);
        t.say(&format!("Escape {escape} ms after the check's key, in a game that copies after {lag} ms: no check comes, the game hears one Escape at most, the clipboard is put back, and the next press checks"), shut_ && escapes == 1 && g.iter().filter(|k| *k == "+C").count() == 1 && heard && clip == "MINE" && next && t.free(&BTreeSet::from([VK_ESCAPE.0])).is_ok(), format!("shut: {shut_}, {now}, clipboard {:?}, the next one: {next}, game {g:?}, {:?}", clip.lines().next().unwrap_or(""), s.iter().filter(|l| l.contains("Escape")).collect::<Vec<_>>()));
    }
    t.tell("keys off");
    if late > 0 { LAG.store(0, Ordering::Relaxed); return ITEM.lock().unwrap().clear() }
    // One item after the other with Ctrl held all along, the check of the first shut by Escape.
    t.fresh();
    put_text(t.game, "MINE");
    LAG.store(15, Ordering::Relaxed);
    got();
    let mut n = 0;
    keys(&[(VK_CONTROL, true)]);
    for i in 0..3 {
        *ITEM.lock().unwrap() = items[i % 2].clone();
        wait(60);
        keys(&[(d, true)]);
        wait(30);
        keys(&[(d, false)]);
        let mut s = vec![];
        n += opened(t, &mut s) as usize;
        combo(&[VK_ESCAPE]);
        back_in(t, 1500);
        wait(300);
    }
    keys(&[(VK_CONTROL, false)]);
    wait(100);
    combo(&[d]);
    wait(100);
    let g = got();
    let (copies, plain) = (g.iter().filter(|k| *k == "+C").count(), g.iter().filter(|k| *k == "+D").count());
    t.say("Ctrl held all along, D and Escape three times: three checks and no plain D, and with Ctrl let go D is the game's", n == 3 && copies == 3 && plain == 1 && g.iter().rposition(|k| k == "+D") > g.iter().rposition(|k| k == "+C"), format!("{n} checks, {copies} copies, game {g:?}"));
    LAG.store(0, Ordering::Relaxed);
    // Refused the front: the hotkeys are on there, and Ctrl was let go for the overlay.
    let (mut g, mut s) = (vec![], vec![]);
    for _ in 0..3 {
        t.fresh();
        put_text(t.game, "MINE");
        t.tell("refuse on");
        *ITEM.lock().unwrap() = items[0].clone();
        got();
        keys(&[(VK_CONTROL, true), (d, true)]);
        wait(20);
        keys(&[(d, false)]);
        wait(600);
        *ITEM.lock().unwrap() = items[1].clone();
        keys(&[(d, true)]);
        wait(20);
        keys(&[(d, false)]);
        wait(900);
        keys(&[(VK_CONTROL, false)]);
        wait(100);
        (g, s) = (got(), said());
        if !dropped(&s) { break }
        combo(&[VK_ESCAPE]);
        wait(300);
    }
    let (checks, plain, item) = (s.iter().filter(|l| l.starts_with("check: copied")).count(), g.iter().filter(|k| k.ends_with('D') && !k.starts_with('-')).count(), shows(&s));
    t.say("Ctrl held and D twice, where the check has no keyboard: the second one checks the item under the mouse, and the game gets no plain D", checks == 2 && plain == 0 && item == Some(1), format!("{checks} checks, plain D in the game: {plain}, it shows the item of press {:?}, game {g:?}", item.map(|i| i + 1)));
    // Let go, D is the game's again.
    combo(&[d]);
    let g = got();
    t.say("and with Ctrl let go D is the game's again, over the check too", line(&g) == "D" && t.playing(), format!("game {g:?}"));
    combo(&[VK_ESCAPE]);
    wait(300);
    t.tell("refuse off");
    let (s, clip) = (state(t), text(t.game));
    t.say("and Escape shuts it, with the clipboard put back", all_shut(&s) && clip == "MINE", format!("{s}, clipboard {:?}", clip.lines().next().unwrap_or("")));
    ITEM.lock().unwrap().clear();
    t.stuck("the check key pressed twice");
}
/// A check opens while the player holds something. Windows may give the overlay the front the ordinary way, or joined to
/// the game and the overlay (platform/shared.rs), which share their keys and the mouse for that moment: both must end the same.
fn held_as_it_opens(t: &mut Try, item: &std::path::Path) {
    *ITEM.lock().unwrap() = std::fs::read_to_string(item).unwrap();
    let w = letter('W');
    // What is held; the lines the game has of it; the key's numbers in the app's log.
    for (what, own, codes) in [("W is held", "W", &["0x57"][..]), ("Shift is held", "Shift", &["0x10", "0xa0"]), ("the right mouse button is held", "right", &[]), ("W is tapped before the item comes", "W", &[])] {
        let press = |down: bool| match own { "right" => { mouse(if down { MOUSEEVENTF_RIGHTDOWN } else { MOUSEEVENTF_RIGHTUP }, 0, 0, 0); wait(40) } "Shift" => keys(&[(VK_SHIFT, down)]), _ => keys(&[(w, down)]) };
        let of = |g: &[String]| g.iter().filter(|k| k.ends_with(own)).cloned().collect::<Vec<_>>();
        let mut ends = vec![];
        for way in ["held on", "tapped", "tapped, with the ordinary way off"] {
            let slow = way != "held on";
            t.tell(if slow && way != "tapped" { "refuse plain" } else { "refuse off" });
            for _ in 0..2 {
                t.fresh();
                LAG.store(60, Ordering::Relaxed);
                let tapped = what.starts_with("W is tapped");
                // Shift makes another hotkey of it, so it comes right after.
                if !tapped && own != "Shift" { press(true); wait(60) }
                keys(&[(VK_CONTROL, true), (letter('D'), true)]);
                wait(25);
                if slow { keys(&[(letter('D'), false), (VK_CONTROL, false)]); }
                wait(5);
                // As the item comes, in a game that reads its keys once a picture.
                if tapped { READS.store(16, Ordering::Relaxed); wait(30); press(true); wait(10); press(false) } else if own == "Shift" { press(true) }
                let (from, mut s) = (Instant::now(), vec![]);
                while from.elapsed() < Duration::from_millis(1500) && !(t.ours() && s.iter().any(|l: &String| l.starts_with("check: copied"))) { s.extend(said()); wait(10) }
                if !slow { keys(&[(letter('D'), false), (VK_CONTROL, false)]); }
                wait(400);
                READS.store(0, Ordering::Relaxed);
                s.extend(said());
                let (ours, g) = (t.ours(), got());
                let joined = s.iter().any(|l| l.contains("asked joined to the game and the overlay: given"));
                // Really held: nothing of the app's may take it for let go.
                let forgot = !tapped && s.iter().any(|l| l.contains("counted as down, put right") && codes.iter().any(|c| l.contains(c)));
                if !tapped { press(false) }
                wait(200);
                let released = of(&got());
                combo(&[VK_SHIFT, VK_SPACE]);
                let back = back_in(t, 1500);
                wait(300);
                // The end of the overlay's own key may come up in the game.
                got();
                press(true);
                wait(40);
                press(false);
                wait(100);
                let after = got();
                let again = after.iter().any(|k| k.starts_with("again "));
                let after: Vec<String> = of(&after).iter().map(|k| k.replace("again ", "+")).collect();
                if again { println!("NOTE {what}, {way}: Windows counted that key as still down in the game") }
                let g = of(&g);
                let free = t.free(&BTreeSet::from([VK_CONTROL.0, VK_SHIFT.0, VK_SPACE.0, letter('D').0, w.0]));
                let end = format!("the overlay in front: {ours}, before it the game heard {g:?}, of the end {released:?}, its key shut it: {}, the next press {after:?}, a held one taken for let go: {forgot}, {free:?}", back.is_some());
                let right = ours && back.is_some() && after == [format!("+{own}"), format!("-{own}")] && !forgot && free.is_ok() && (!tapped || g == ["+W", "-W"]);
                // Joined, the game hears the button's end, and else the overlay does: both are fine, as long as it's one end
                // and no more, and the next click counts once.
                let right = right && (own != "right" || released.is_empty() || released == ["-right"]);
                let same = if own == "right" { end.replace(&format!("of the end {released:?}, "), "") } else { end.clone() };
                ends.push((way, joined, right, end, same));
                if back.is_none() { combo(&RESCUE); back_in(t, 1500); wait(200) }
            }
        }
        LAG.store(0, Ordering::Relaxed);
        t.tell("refuse off");
        let ways: Vec<&str> = ends.iter().map(|e| if e.1 { "joined to both" } else { "the ordinary way" }).collect();
        let saw = ends.iter().map(|e| format!("{}: {}", e.0, e.3)).collect::<Vec<_>>().join("; ");
        t.say(&format!("{what} as the check opens: the overlay has the front, nothing is stuck, and the next press counts once"), ends.iter().all(|e| e.2), &saw);
        if ends.iter().any(|e| e.1) && ends.iter().any(|e| !e.1) {
            t.say(&format!("{what}: it ends the same whichever way the overlay came to the front"), ends.iter().all(|e| e.4 == ends[0].4), format!("{ways:?}"));
        } else { println!("UNPROVEN {what}: Windows gave the front one way only, {ways:?}, so the two can't be compared") }
    }
    t.fresh();
    t.stuck("what was held as a check opened");
    // The game stops right as it hears that it's no longer in front: nobody waits for it, and what comes of it late
    // doesn't bring back what the player shut.
    for shuts in [true, false] {
        let what = if shuts { "the game stops as the check asks for the front, and Escape shuts the check meanwhile" } else { "the game stops as the check asks for the front" };
        t.fresh();
        t.tell("refuse plain");
        LAG.store(60, Ordering::Relaxed);
        LEAVES.store(1200, Ordering::Relaxed);
        combo(&[VK_CONTROL, letter('D')]);
        wait(600);
        let s = said();
        let gave_up = s.iter().any(|l| l.contains("no answer in time: taken apart"));
        let up = s.iter().any(|l| l.starts_with("check: copied")) && overlay_shows(t.pid);
        if shuts { combo(&[VK_ESCAPE]) }
        wait(1500);
        let (s2, front) = (state(t), who());
        let (playing, shows) = (t.playing(), overlay_shows(t.pid));
        let right = if shuts { playing && !shows && all_shut(&s2) } else { shows && (playing || t.ours()) };
        LAG.store(0, Ordering::Relaxed);
        LEAVES.store(0, Ordering::Relaxed);
        t.tell("refuse off");
        combo(&RESCUE);
        let back = back_in(t, 1500);
        wait(300);
        t.say(what, gave_up && up && right && back.is_some(), format!("given up in time: {gave_up}, the check showed: {up}, 1.5 s later {s2}, on screen: {shows}, in front {front}, after the rescue key {back:?} ms; {:?}", s.iter().filter(|l| l.contains("asked joined") || l.contains("keyboard")).collect::<Vec<_>>()));
    }
    works_again(t, "after all that");
    ITEM.lock().unwrap().clear();
}
/// The items the game has copied at once, without a lag.
static COPIED: AtomicU32 = AtomicU32::new(0);
/// A key whose item brings no window: the overlay was asked to the front for it, and its thread says "back to the game"
/// before it is there. It has to stay shut, however Windows would have let it in, and a key right after is its own.
/// 25 December: it came up empty and stayed, and the player's next keys were its.
fn nothing_to_show(t: &mut Try, item: &std::path::Path) {
    // No game has it.
    const UNREAD: &str = "Item Class: Belts\r\nRarity: Magic\r\nSmouldering Made Up Belt of the Whale\r\n--------\r\nItem Level: 84\r\n";
    let real = std::fs::read_to_string(item).unwrap();
    // The test's own settings have it: Alt + W is none of the app's, for `items_late`.
    const WIKI: &[VIRTUAL_KEY] = &[VK_CONTROL, VK_MENU, VIRTUAL_KEY(b'W' as u16)];
    for (way, how) in [("refuse off", "the ordinary way"), ("refuse plain", "joined to the game"), ("refuse on", "refused the front")] {
        let (mut fine, mut saw, mut before) = (0, vec![], 0);
        const ROUNDS: usize = 6;
        for n in 0..ROUNDS {
            t.fresh();
            t.tell(way);
            *ITEM.lock().unwrap() = UNREAD.into();
            LAG.store([0, 16, 60][n % 3], Ordering::Relaxed);
            said();
            combo(WIKI);
            wait(900);
            let (s, g) = (said(), got());
            let (now, shows) = (state(t), overlay_shows(t.pid));
            let there = t.playing();
            combo(&[letter('K')]);
            wait(100);
            let k = got();
            let asked = s.iter().any(|l| l.starts_with("no page for the item"));
            before += s.iter().any(|l| l.starts_with("nothing to show for that key")) as usize;
            if asked && all_shut(&now) && there && line(&k) == "K" && g.iter().filter(|k| *k == "+C").count() == 1 { fine += 1 }
            else { saw.push(format!("no page said: {asked}, {now}, on screen, as for a note: {shows}, in front {}, game {g:?} then {k:?}, the app {s:?}", who())) }
            if !there { combo(&RESCUE); back_in(t, 1500); }
        }
        t.say(&format!("an item that can't be read, {how}: the overlay stays shut, and the next key is the game's"), fine == ROUNDS, format!("{fine} of {ROUNDS}, {before} of them told before the overlay was there; {}", saw.join("; ")));
        if before == 0 { println!("UNPROVEN an item that can't be read, {how}: the overlay was there first each time, and shut the ordinary way") }
        // The check's key right after: what was said about the first item doesn't shut the second one's window.
        let (mut fine, mut saw) = (0, vec![]);
        for n in 0..ROUNDS {
            t.fresh();
            *ITEM.lock().unwrap() = UNREAD.into();
            LAG.store(0, Ordering::Relaxed);
            said();
            let copied = COPIED.load(Ordering::SeqCst);
            // Without a wait before the keys go up, else the first one is long over.
            keys(&WIKI.iter().map(|k| (*k, true)).chain(WIKI.iter().rev().map(|k| (*k, false))).collect::<Vec<_>>());
            // Once the first one is copied, from right then to a little later.
            let from = Instant::now();
            while COPIED.load(Ordering::SeqCst) == copied && from.elapsed() < Duration::from_millis(500) { std::thread::yield_now() }
            wait([1, 2, 5, 10, 20, 60][n % 6]);
            *ITEM.lock().unwrap() = real.clone();
            combo(&[VK_CONTROL, letter('D')]);
            wait(1200);
            let (s, g) = (said(), got());
            let (open, shows) = (is_open(t), overlay_shows(t.pid));
            if s.iter().any(|l| l.starts_with("no page for the item")) && s.iter().any(|l| l.starts_with("check: copied")) && open && shows { fine += 1 } else { saw.push(format!("open: {open}, on screen: {shows}, in front {}, game {g:?}, the app {s:?}", who())) }
            combo(&[VK_ESCAPE]);
            back_in(t, 1500);
            wait(200);
        }
        t.say(&format!("the check's key right after it, {how}: the check opens and stays"), fine == ROUNDS, format!("{fine} of {ROUNDS}; {}", saw.join("; ")));
    }
    LAG.store(0, Ordering::Relaxed);
    t.tell("refuse off");
    t.stuck("keys with nothing to show");
    *ITEM.lock().unwrap() = real;
    works_again(t, "after all that");
    ITEM.lock().unwrap().clear();
}
/// Nothing of ours opens or stays over another program, and the game is the window the player went to.
/// Opened from the menu by the clock over another program: that one comes back as the overlay shuts, and not the game.
fn back_to_theirs(t: &mut Try, other: HWND) {
    let (sw, _) = screen();
    let second = window("A second program", (sw - 400, 100, 300, 200), false);
    // On the way to the menu by the clock the taskbar has the front, or the box of hidden icons.
    let tray = window_as("", (sw - 200, 400, 100, 100), "NotifyIconOverflowWindow");
    let opened = |t: &mut Try, from: HWND| {
        to_front(from);
        // No event tells of one that was minimised, in Wine: the app looks by itself every 220 ms.
        wait(500);
        if front() != from { return false }
        to_front(tray);
        wait(300);
        said();
        // A click on the real icon lets the app take the front: Windows gives that to the program whose icon it is. Nobody
        // clicks here, and without it Windows refuses until the app gets a hotkey of its own.
        if let Err(e) = unsafe { AllowSetForegroundWindow(t.pid) } { println!("NOTE the app couldn't be let through to the front as by a click on its icon: {e}") }
        t.tell("menu");
        let at = Instant::now();
        while !t.ours() && at.elapsed() < Duration::from_secs(3) { wait(20) }
        wait(400);
        t.ours()
    };
    let shut = |t: &mut Try, how: &str| {
        match how {
            "Escape" => for _ in 0..3 { if !t.ours() { break } combo(&[VK_ESCAPE]); wait(500) },
            "the overlay's key" => { combo(&[VK_SHIFT, VK_SPACE]); wait(700) }
            "the rescue key" => { combo(&[VK_CONTROL, VK_SHIFT, VK_MENU, VK_SPACE]); wait(700) }
            // Its thread stops for a while, and the app lets go by itself after a second.
            "a hang" => { t.tell_now("hang 2500"); wait(3500) }
            _ => { t.tell("shut"); wait(500) }
        }
    };
    let which = |h: HWND, game: HWND| if h == other { "the program" } else if h == second { "the second program" } else if h == game { "the game" } else { "neither" };
    for drawn in [false, true] {
        let dock = if drawn { "the dock drawn all game long" } else { "nothing drawn in play" };
        for how in ["Escape", "the overlay's key", "its own way", "the rescue key", "a hang"] {
            t.fresh();
            t.tell(if drawn { "areas on" } else { "areas off" });
            let up = opened(t, other);
            shut(t, how);
            let s = said();
            t.say(&format!("{dock}, shut by {how}: the program used before is back, and nothing of ours lies over it"), up && front() == other && !overlay_shows(t.pid), format!("it came up: {up}, in front {} ({}), ours on screen {}, app {s:?}", which(front(), t.game), who(), overlay_shows(t.pid)));
        }
        t.fresh();
        t.tell(if drawn { "areas on" } else { "areas off" });
        let up = opened(t, t.game);
        shut(t, "its own way");
        t.say(&format!("{dock}, opened there from the game: the game is back"), up && t.playing(), format!("it came up: {up}, in front {}", who()));

        for (gone, how) in [("minimised", SW_SHOWMINNOACTIVE), ("hidden", SW_HIDE)] {
            t.fresh();
            t.tell(if drawn { "areas on" } else { "areas off" });
            to_front(second);
            wait(200);
            let up = opened(t, other);
            unsafe { let _ = ShowWindow(other, how); }
            wait(300);
            let held = t.ours();
            shut(t, "its own way");
            let (at, s) = (front(), said());
            t.say(&format!("{dock}, that program {gone} meanwhile: nothing is brought up in its place"), up && held && which(at, t.game) == "neither" && !t.ours() && !overlay_shows(t.pid), format!("it came up: {up}, still ours then: {held}, in front {} ({}), app {s:?}", which(at, t.game), who()));
            unsafe { let _ = ShowWindow(other, SW_SHOWNOACTIVATE); }
            wait(200);
        }
        t.fresh();
        t.tell(if drawn { "areas on" } else { "areas off" });
        let up = opened(t, other);
        to_front(second);
        shut(t, "its own way");
        t.say(&format!("{dock}, gone on to a second program meanwhile: that one stays in front"), up && front() == second && !overlay_shows(t.pid), format!("it came up: {up}, in front {} ({})", which(front(), t.game), who()));
    }
    unsafe { for w in [second, tray] { let _ = PostMessageW(Some(w), WM_CLOSE, WPARAM(0), LPARAM(0)); } }
    t.fresh();
    combo(&[VK_CONTROL, letter('D')]);
    wait(700);
    combo(&[VK_ESCAPE]);
    wait(500);
    t.say("and a check opened over the game after all that goes back to the game", t.playing(), format!("in front {}", who()));
    t.stuck("the overlay opened over another program");
}
fn went_elsewhere(t: &mut Try, other: HWND, item: &std::path::Path) {
    t.fresh();
    *ITEM.lock().unwrap() = std::fs::read_to_string(item).unwrap();
    LAG.store(300, Ordering::Relaxed);
    combo(&[VK_MENU, letter('I')]);
    to_front(other);
    wait(1000);
    LAG.store(0, Ordering::Relaxed);
    let s = said();
    t.say("off to another program during a copy: nothing opens over it", front() == other && !overlay_shows(t.pid) && s.iter().any(|l| l.contains("is dropped: another program is in front")), format!("in front {}, app {s:?}", who()));
    t.tell("open");
    wait(500);
    t.say("nor does the overlay, asked for late", front() == other && !overlay_shows(t.pid), format!("in front {}", who()));
    t.tell("keys on");
    said();
    combo(&[VK_F9]);
    combo(&[letter('A')]);
    wait(300);
    let on = said();
    t.tell("keys off");
    said();
    combo(&[VK_F9]);
    combo(&[letter('A')]);
    wait(300);
    let off = said();
    let heard = |l: &[String], what: &str| l.iter().any(|x| x.contains(what));
    t.say("\"Log keys\" hears another program's keys only while it's on", heard(&on, "elsewhere key F9 down") && !heard(&off, "elsewhere"), format!("on {on:?}, off {off:?}"));
    t.say("\"Log keys\" doesn't name a letter that was typed", heard(&on, "elsewhere a key down") && !heard(&on, "key A "), format!("{on:?}"));

    t.fresh();
    combo(&[VK_CONTROL, letter('D')]);
    wait(1000);
    let up = overlay_shows(t.pid);
    to_front(other);
    wait(500);
    let gone = !overlay_shows(t.pid);
    to_front(t.game);
    wait(700);
    let (sw, sh) = screen();
    to_front(other);
    wait(300);
    OTHER.lock().unwrap().clear();
    go((sw - 250, sh - 200));
    click();
    let o = std::mem::take(&mut *OTHER.lock().unwrap());
    t.say("that program gets its clicks", has(&o, "press") && has(&o, "let go"), format!("{o:?}"));
    to_front(t.game);
    wait(500);
    t.say("a price check left open is gone after a trip to another program", up && gone && !overlay_shows(t.pid), format!("it was up: {up}, gone there: {gone}, {}", holds()));
    t.stuck("a price check");
    ITEM.lock().unwrap().clear();

    // Started twice: a window of the same name.
    t.fresh();
    let mut title = [0u16; 128];
    let n = unsafe { GetWindowTextW(t.game, &mut title) } as usize;
    let twin = window(&String::from_utf16_lossy(&title[..n]), (100, 100, 900, 600), true);
    to_front(twin);
    wait(800);
    got();
    combo(&[VK_F5]);
    wait(900);
    let (g, there) = (got(), front() == twin);
    t.say("a second window of the game: the hotkeys go with the player", there && pastes(&g) == 1, format!("game {g:?}, in front {}", who()));
    unsafe { let _ = PostMessageW(Some(twin), WM_CLOSE, WPARAM(0), LPARAM(0)); }
    wait(400);
    to_front(t.game);
    wait(2500);
    got();
    combo(&[VK_F5]);
    wait(900);
    let g = got();
    t.say("and back to the first one once that is closed", t.playing() && pastes(&g) == 1, format!("game {g:?}, in front {}", who()));
    t.stuck("two windows of the game");
}

/// The same, refused by Windows itself: the program in front, this one, asks it to let no other come there.
/// Windows forgets that at an Alt, a click or a change of who is in front.
fn refused_by_windows(t: &mut Try, other: HWND, item: &std::path::Path) {
    let keys_ = |s: &[String], k: &str| s.iter().filter(|l| **l == format!("hotkey {k}")).count();
    let opened = |t: &mut Try| {
        t.fresh();
        let asked = unsafe { LockSetForegroundWindow(LSFW_LOCK) };
        t.tell("open");
        wait(600);
        let s = said();
        let refused = s.iter().any(|l| l.starts_with("Windows refused to change who is in front"));
        if !refused { println!("UNPROVEN Windows didn't refuse here: asked for it {}, in front {}", asked.map_or_else(|e| e.message(), |_| "well".into()), who()) }
        refused
    };
    let unlock = || unsafe { let _ = LockSetForegroundWindow(LSFW_UNLOCK); };
    *ITEM.lock().unwrap() = std::fs::read_to_string(item).unwrap();
    if opened(t) {
        let open = is_open(t);
        t.say("Windows refuses the overlay the front: it is open over the game, which keeps the keyboard", open && overlay_shows(t.pid) && t.playing(), format!("open: {open}, in front {}", who()));
        got();
        combo(&[VK_CONTROL, letter('D')]);
        wait(900);
        let (g, s) = (got(), said());
        t.say("the check key works there: one press, one copy", keys_(&s, "Ctrl + D") == 1 && g.iter().filter(|k| *k == "+C").count() == 1, format!("app {s:?}, game {g:?}"));
        // The check has the keyboard in the overlay by now, which hears the key itself: no "hotkey" line then.
        let was = is_open(t);
        combo(&[VK_SHIFT, VK_SPACE]);
        wait(700);
        let s = said();
        let open = is_open(t);
        t.say("the overlay key shuts it", was && !open && t.playing(), format!("open before: {was}, after: {open}, app {s:?}, in front {}", who()));
        t.stuck("an overlay Windows refused");
        // With nothing opened over it since, the game has the keyboard still: here it's the hotkey itself.
        if opened(t) {
            let was = is_open(t);
            got();
            combo(&[VK_ESCAPE]);
            wait(300);
            let (g, still) = (got(), is_open(t));
            t.say("Escape shuts it, and the game hears nothing of that", was && !has(&g, "+Esc") && !still && t.playing(), format!("open before: {was}, after: {still}, game {g:?}"));
        }
        if opened(t) {
            let was = is_open(t);
            said();
            combo(&[VK_SHIFT, VK_SPACE]);
            wait(700);
            let s = said();
            let open = is_open(t);
            t.say("the overlay key shuts one that never got the keyboard", was && !open && keys_(&s, "Shift + Space") == 1 && t.playing(), format!("open before: {was}, after: {open}, app {s:?}, in front {}", who()));
        }
        if opened(t) {
            unlock();
            to_front(other);
            wait(700);
            got();
            said();
            OTHER.lock().unwrap().clear();
            combo(&[VK_F5]);
            combo(&[VK_CONTROL, letter('D')]);
            wait(700);
            let (g, o, s, shows) = (got(), std::mem::take(&mut *OTHER.lock().unwrap()), said(), overlay_shows(t.pid));
            t.say("then to another program: the overlay is gone and no hotkey works there", front() == other && !shows && g.is_empty() && has(&o, "+F5") && has(&o, "+D") && !s.iter().any(|l| l.starts_with("hotkey ")), format!("shows: {shows}, game {g:?}, other {o:?}, app {s:?}, in front {}", who()));
        }
    }
    unlock();
    ITEM.lock().unwrap().clear();
    t.fresh();
    if is_open(t) { combo(&[VK_SHIFT, VK_SPACE]); wait(700) }
}

/// What the game's own window heard, in `same_name`.
static TWIN: Mutex<Vec<String>> = Mutex::new(vec![]);
/// The copy of this program that is the game by its name. guard.exe knows it, and only it, and only as one of the run's own.
const TWIN_NAME: &str = "PathOfExile_WokeTest.exe";
const TWIN_AT: (i32, i32, i32, i32) = (100, 100, 900, 600);
fn twin(title: &str) {
    std::thread::spawn(|| { for _ in std::io::stdin().lines() {} std::process::exit(0) });
    println!("window {}", window(title, TWIN_AT, true).0 as isize);
    loop { for l in got() { println!("{l}") } wait(20) }
}
/// To a window as a player goes there: Windows is asked, and where it refuses the window is clicked. Never one of somebody else.
fn visit(h: HWND, at: (i32, i32)) -> bool {
    let there = || { let from = Instant::now(); while front() != h && from.elapsed() < Duration::from_millis(500) { wait(10) } front() == h };
    let _ = unsafe { SetForegroundWindow(h) };
    if !there() {
        go(at);
        if unsafe { WindowFromPoint(POINT { x: at.0, y: at.1 }) } != h { return false }
        click();
    }
    there()
}
/// Whether a window of the app's lies over just this part of the screen.
fn lies_over(pid: u32, at: (i32, i32, i32, i32)) -> bool {
    struct Look { pid: u32, at: (i32, i32, i32, i32), found: bool }
    unsafe extern "system" fn one(h: HWND, l: LPARAM) -> BOOL {
        let look = unsafe { &mut *(l.0 as *mut Look) };
        let mut r = RECT::default();
        unsafe { if owner(h) == look.pid && IsWindowVisible(h).as_bool() && !cloaked(h) && GetWindowRect(h, &mut r).is_ok() && (r.left, r.top, r.right - r.left, r.bottom - r.top) == look.at { look.found = true } }
        true.into()
    }
    let mut look = Look { pid, at, found: false };
    unsafe { let _ = EnumWindows(Some(one), LPARAM(&mut look as *mut _ as isize)); }
    look.found
}
/// Two windows of the game's name, and only one is a program of the game's, by its file's name: the stand-in is
/// the other, as a folder's window would be.
fn same_name(t: &mut Try) {
    t.tell("restore on");
    t.fresh();
    let folder = std::path::absolute(std::env::var_os("WOKE_NATIVE_KEPT").expect("WOKE_NATIVE_KEPT")).unwrap();
    let file = folder.join(TWIN_NAME);
    std::fs::copy(std::env::current_exe().unwrap(), &file).expect("a copy of this program");
    let mut title = [0u16; 128];
    let n = unsafe { GetWindowTextW(t.game, &mut title) } as usize;
    let mut game = Kill(Command::new(&file).args(["--twin", &String::from_utf16_lossy(&title[..n])]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().expect("the game's own program"));
    let mut out = BufReader::new(game.0.stdout.take().unwrap());
    let mut first = String::new();
    let _ = out.read_line(&mut first);
    let own = first.trim().strip_prefix("window ").and_then(|n| n.parse::<isize>().ok()).map(|n| HWND(n as *mut _));
    std::thread::spawn(move || for l in out.lines().map_while(Result::ok) { TWIN.lock().unwrap().push(l) });
    let heard = || std::mem::take(&mut *TWIN.lock().unwrap());
    // Beside the game's own window, on the stand-in alone.
    let beside = (1150, 750);
    if let Some(own) = own && visit(own, (400, 400)) {
        wait(900);
        (heard(), got(), said());
        combo(&[VK_F5]);
        wait(900);
        let (h, g, s) = (heard(), got(), said());
        t.say("the game's own window comes to the front: F5 types its line there, once", front() == own && pastes(&h) == 1 && has(&h, "paste[/hideout]") && g.is_empty(), format!("the game {h:?}, the folder {g:?}, app {s:?}, in front {}", who()));
        combo(&[VK_SHIFT, VK_SPACE]);
        wait(800);
        let (ours, over) = (t.ours(), lies_over(t.pid, TWIN_AT));
        t.say("and the overlay opens over just that window", ours && over, format!("in front {}, over it {over}", who()));
        combo(&[VK_SHIFT, VK_SPACE]);
        wait(800);
        t.say("and gives the keyboard back to it", front() == own, format!("in front {}", who()));
        if visit(t.game, beside) {
            wait(900);
            (heard(), got(), said());
            combo(&[VK_F5]);
            wait(700);
            combo(&[VK_SHIFT, VK_SPACE]);
            wait(800);
            let (h, g, s) = (heard(), got(), said());
            // It has the keys themselves, so they were pressed and nobody took them.
            t.say("the folder of the same name comes to the front: no hotkey works there and no overlay opens", t.playing() && has(&g, "+F5") && has(&g, "+Space") && pastes(&g) == 0 && h.is_empty() && !s.iter().any(|l| l.starts_with("hotkey ")) && !lies_over(t.pid, TWIN_AT) && !overlay_shows(t.pid), format!("the folder {g:?}, the game {h:?}, app {s:?}, in front {}", who()));
            if visit(own, (400, 400)) {
                wait(900);
                (heard(), got());
                combo(&[VK_F5]);
                wait(900);
                let (h, g) = (heard(), got());
                t.say("back in the game's own window they work again", pastes(&h) == 1 && g.is_empty(), format!("the game {h:?}, the folder {g:?}"));
            } else { t.say("back to the game's own window", false, format!("in front {}", who())) }
        } else { println!("UNPROVEN the folder's window couldn't be brought to the front, which is {}", who()) }
    } else { println!("UNPROVEN the game's own window couldn't be brought to the front: {}, in front {}", first.trim(), who()) }
    drop(game.0.stdin.take());
    let from = Instant::now();
    while matches!(game.0.try_wait(), Ok(None)) && from.elapsed() < Duration::from_secs(5) { wait(50) }
    drop(game);
    // No other window has the name now, so the app goes back to this one.
    visit(t.game, beside);
    wait(2500);
    let _ = std::fs::remove_file(&file);
    t.stuck("the game and a folder of its name");
}

fn back(t: &mut Try, item: &std::path::Path) {
    let side = || { mouse(MOUSEEVENTF_XDOWN, 0, 0, 1); wait(40); mouse(MOUSEEVENTF_XUP, 0, 0, 1); wait(400) };
    t.fresh();
    t.tell("areas off");
    // The last check's "no item" note stays for 4 s, hidden panels or not.
    let from = Instant::now();
    while overlay_shows(t.pid) && from.elapsed() < Duration::from_secs(8) { wait(100) }
    t.say("nothing of ours is on screen once the last note is gone", !overlay_shows(t.pid), format!("after {} ms, {}", from.elapsed().as_millis(), holds()));
    said();
    t.tell("hide");
    let s = said();
    t.say("hide all keeps its note on screen in the game", overlay_shows(t.pid) && t.playing() && s.iter().any(|l| l.contains("hidden=true")), format!("{s:?}"));
    t.tell("hide");
    wait(200);
    let s = said();
    t.say("and nothing once it's pressed again", !overlay_shows(t.pid), format!("{s:?}, {}", holds()));
    t.fresh();
    *ITEM.lock().unwrap() = std::fs::read_to_string(item).unwrap();
    combo(&[VK_SHIFT, VK_SPACE]);
    wait(700);
    let open = t.ours();
    go(OFF);
    side();
    t.say("the mouse's Back beside everything goes back to the game", open && t.playing(), format!("game in front {}", t.playing()));
    let up = said().iter().any(|l| l.contains("panicked"));
    let runs = t.app.0.try_wait().is_ok_and(|e| e.is_none());
    t.say("no crash", !up && runs, "");
}

/// This program once more, as another program's overlay that takes clicks and
/// refuses the front. Gone when the first one is.
fn odd() {
    std::thread::spawn(|| { for _ in std::io::stdin().lines() {} std::process::exit(0) });
    unsafe {
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(seen), lpszClassName: w!("WokeActsOdd"), hbrBackground: windows::Win32::Graphics::Gdi::CreateSolidBrush(COLORREF(0x0080_4020)), hCursor: LoadCursorW(None, IDC_ARROW).unwrap(), ..Default::default() });
        let h = CreateWindowExW(WS_EX_TOPMOST, w!("WokeActsOdd"), w!("Another program's overlay"), WS_POPUP, 600, 500, 200, 100, None, None, None, None).unwrap();
        SetWindowLongPtrW(h, GWL_USERDATA, 2);
        let _ = ShowWindow(h, SW_SHOWNOACTIVATE);
        println!("ready");
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() { DispatchMessageW(&m); }
    }
}
/// Settings of a new player for this run, with the game's log and settings file
/// where they're said to be: there from fixtures, or missing. Never the player's own.
fn profile(poe2: bool, files: bool) -> std::path::PathBuf {
    let base = std::env::var_os("WOKE_NATIVE_KEPT").expect("WOKE_NATIVE_KEPT, see tools/stand-in.md");
    let dir = std::path::absolute(base).unwrap().join(match (poe2, files) { (false, _) => "poe1", (true, true) => "poe2", (true, false) => "poe2-no-files" });
    std::fs::create_dir_all(dir.join("apt-data")).unwrap();
    let (log, config) = (dir.join("Client.txt"), dir.join("game.ini"));
    if files {
        // The game's start, and no area: that would bring icons of its own.
        let ours = if poe2 { "poe2_production" } else { "PoE release" };
        let lines: String = include_str!("../../../../../testing/fixtures/client-logs/version-lines.txt").lines().filter(|l| !l.starts_with('#') && l.contains(ours)).map(|l| format!("{l}\r\n")).collect();
        assert!(!lines.is_empty());
        std::fs::write(&log, lines).unwrap();
        std::fs::write(&config, "[DISPLAY]\r\nborderless_windowed_fullscreen=true\r\nfullscreen=false\r\n[ACTION_KEYS]\r\nuse_flask_in_slot1=49\r\n").unwrap();
    } else { assert!(!log.exists() && !config.exists()) }
    let game = if poe2 { woke_settings::Game::Poe2 } else { woke_settings::Game::Poe1 };
    let mut c = woke_settings::Book::of(game).default.clone();
    let at = if poe2 {
        if !c["woke"].is_object() { c["woke"] = serde_json::json!({}) }
        if !c["woke"]["poe2"].is_object() { c["woke"]["poe2"] = serde_json::json!({}) }
        &mut c["woke"]["poe2"]
    } else { &mut c };
    at["clientLog"] = log.to_str().unwrap().into();
    at["gameConfig"] = config.to_str().unwrap().into();
    // Its icon is over the game all along, and "nothing of ours shows" couldn't be told.
    if !c["woke"].is_object() { c["woke"] = serde_json::json!({}) }
    c["woke"]["dock"] = serde_json::json!({ "x": 50, "y": 92, "centred": true, "vertical": false, "peeks": true, "noPeek": [], "hidden": ["net-worth", "loot-filter"], "dismissed": {} });
    // Item keys of each kind beside Alt + F: a check that leaves the game the keyboard, and two with one more key held.
    for w in c["widgets"].as_array_mut().unwrap() {
        match w["wmType"].as_str() {
            Some("price-check") => (w["hotkey"], w["hotkeyHold"]) = ("Q".into(), "Alt".into()),
            Some("item-check") => (w["wikiKey"], w["poedbKey"]) = ("Ctrl + Alt + W".into(), "Alt + Shift + J".into()),
            _ => {}
        }
    }
    std::fs::write(dir.join("apt-data/config.json"), c.to_string()).unwrap();
    dir
}
/// The app, once it's ready and its first unseen drawings and notes are over.
fn start(app: &[String], kept: &std::path::Path) -> Kill {
    said();
    HOLDS.lock().unwrap().clear();
    DOCK.lock().unwrap().clear();
    // A made-up user's folder: the app won't start for a test without one.
    let home = std::env::var_os("WOKE_TEST_HOME").map_or_else(|| kept.join("user"), std::path::PathBuf::from);
    std::fs::create_dir_all(&home).unwrap();
    let mut app = Kill(Command::new(&app[0]).args(&app[1..]).env("WOKE_NATIVE_KEPT", kept).env("WOKE_TEST_HOME", home).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().expect("app"));
    let out = BufReader::new(app.0.stdout.take().unwrap());
    std::thread::spawn(move || for l in out.lines().map_while(Result::ok) {
        println!("  app: {l}");
        if l.starts_with("window kept up by: ") { *HOLDS.lock().unwrap() = l.clone() }
        if l.starts_with("dock over the game: ") { *DOCK.lock().unwrap() = l.clone() }
        SAID.lock().unwrap().push(l)
    });
    let from = Instant::now();
    while !SAID.lock().unwrap().iter().any(|l| l == "ready") {
        if let Ok(Some(end)) = app.0.try_wait() { wait(200); eprintln!("The app ended before it was ready: {end}"); std::process::exit(2) }
        if from.elapsed() > Duration::from_secs(90) { eprintln!("The app never said it's ready."); drop(app); std::process::exit(2) }
        wait(100)
    }
    wait(8000);
    app
}
/// Where a new player's row of icons is: the middle of the screen's foot.
fn foot() -> (i32, i32, i32, i32) { let (sw, sh) = screen(); (sw * 3 / 10, sh * 4 / 5, sw * 4 / 10, sh / 5) }
/// Those pixels, as BGRA rows. Also a picture `out/<name>.png`, if the stand-in has nobody else's window over it.
fn grab(name: &str, game: HWND) -> Vec<u8> {
    use woke_desktop::shot::{Rect, crop};
    let (x, y, w, h) = foot();
    let foot = Rect { x, y, w, h };
    let out = shot::read(foot).unwrap();
    let _ = std::fs::create_dir_all("out");
    let ours = shot::tree(std::process::id());
    let saved = shot::take(game, |p| ours.contains(&p)).and_then(|p| shot::write(&format!("out/{name}.png"), w, &crop(&p.pixels, p.at, foot).ok_or("the stand-in isn't where the icons go")?));
    if let Err(why) = saved { println!("no picture {name}.png: {why}") }
    out
}
/// How many pixels are plainly another colour, and the box around them on the screen.
fn drawn(before: &[u8], after: &[u8]) -> (usize, Option<(i32, i32, i32, i32)>) {
    let (x, y, w, _) = foot();
    let (mut n, mut b) = (0, None);
    for (i, (p, q)) in before.chunks(4).zip(after.chunks(4)).enumerate() {
        if (0..3).all(|c| p[c].abs_diff(q[c]) < 16) { continue }
        let (px, py) = (x + i as i32 % w, y + i as i32 / w);
        n += 1;
        b = Some(b.map_or((px, py, px, py), |(l, t, r, u): (i32, i32, i32, i32)| (l.min(px), t.min(py), r.max(px), u.max(py))));
    }
    (n, b)
}
/// PoE 2 without its log and settings file: half a minute after the start the page
/// says so by the Toolkit icon. It keeps the window up, so it has to be there to see.
fn toolkit(t: &mut Try) {
    t.fresh();
    let from = Instant::now();
    while overlay_shows(t.pid) && from.elapsed() < Duration::from_secs(8) { wait(100) }
    let clear = !overlay_shows(t.pid);
    t.say("game files missing: nothing of ours is on screen at first", clear, holds());
    if !clear { return }
    let before = grab("toolkit-before", t.game);
    let named = || DOCK.lock().unwrap().contains("toolkit");
    while !named() && from.elapsed() < Duration::from_secs(60) { wait(100) }
    t.say("game files missing: the dock names the Toolkit icon", named(), format!("after {} s more, {}", from.elapsed().as_secs(), holds()));
    // At once, with its line, and later.
    for (name, ms) in [("toolkit-after", 2000), ("toolkit-later", 10_000)] {
        wait(ms);
        let (n, at) = drawn(&before, &grab(name, t.game));
        let up = overlay_shows(t.pid);
        // An icon is some 30 pixels wide and high at the least.
        t.say(&format!("game files missing: the window is up and something is drawn where the icons go ({name})"), up && n >= 300 && t.playing(), format!("window up: {up}, {n} pixels changed, within {at:?}, {}", holds()));
    }
}

/// A player quicker than the overlay: each press goes down `every` ms after the last one, and up halfway to the next.
fn press_fast(list: &[&[VIRTUAL_KEY]], every: u64) {
    let from = Instant::now();
    // To the ms: a sleep alone may take a tick of Windows' clock.
    let until = |ms: u64| while from.elapsed() < Duration::from_millis(ms) { std::hint::spin_loop() };
    for (n, press) in list.iter().enumerate() {
        until(n as u64 * every);
        keys(&press.iter().map(|k| (*k, true)).collect::<Vec<_>>());
        until(n as u64 * every + every / 2);
        keys(&press.iter().rev().map(|k| (*k, false)).collect::<Vec<_>>());
    }
}
/// Escape and the overlay's own key, 20 to 80 ms from one press to the next: each counts, and one held counts once.
fn fast_keys(t: &mut Try, item: &std::path::Path) {
    const OWN: &[VIRTUAL_KEY] = &[VK_SHIFT, VK_SPACE];
    const ESC: &[VIRTUAL_KEY] = &[VK_ESCAPE];
    // How it ends doesn't show two lost presses, nor an own key lost before Escape: the app says how many of those counted.
    const ALL: [(&str, bool, &[&[VIRTUAL_KEY]], bool); 6] = [
        ("Escape, the overlay's key, Escape", true, &[ESC, OWN, ESC], false),
        ("Escape, the overlay's key", true, &[ESC, OWN], true),
        ("the overlay's key four times", false, &[OWN, OWN, OWN, OWN], false),
        ("the overlay's key three times", false, &[OWN, OWN, OWN], true),
        ("the overlay's key, Escape", false, &[OWN, ESC], false),
        ("the overlay's key, Escape, the overlay's key", false, &[OWN, ESC, OWN], true),
    ];
    // The presses of its own key that counted, and those of them that were to open it.
    fn counted(t: &mut Try) -> (usize, usize) {
        said();
        // Its thread may be a moment at something else.
        for _ in 0..3 {
            t.tell("own");
            let n = said().iter().find_map(|l| { let mut n = l.split_once("the own key counted ")?.1.split(' ').map_while(|n| n.parse().ok()); Some((n.next()?, n.next()?)) });
            if let Some(n) = n { return n }
            wait(500);
        }
        println!("the app didn't say how many of its key's presses counted");
        (0, 0)
    }
    // What opens by a key and goes elsewhere to come up again: see `Try::stuck_but`.
    let normal = BTreeSet::from([VK_SHIFT.0, VK_ESCAPE.0]);
    ITEM.lock().unwrap().clear();
    // Windows tells of a hotkey's press as the hotkey only, where Wine tells of the key too.
    for (every, only) in [(20, true), (40, true), (80, true), (40, false)] {
        t.tell(if only { AS_WINDOWS } else { "hotkeys-only off" });
        for (what, opened, list, ends_open) in ALL {
            let (mut fine, mut saw) = (0, vec![]);
            const ROUNDS: usize = 2;
            for _ in 0..ROUNDS {
                t.fresh();
                if opened {
                    combo(OWN);
                    let from = Instant::now();
                    while !t.ours() && from.elapsed() < Duration::from_millis(2000) { wait(10) }
                    wait(300);
                }
                let began = t.ours() == opened;
                let before = counted(t);
                got();
                said();
                press_fast(list, every);
                wait(500);
                let (s, g) = (said(), got());
                let (open, front) = (is_open(t), who());
                let now = counted(t);
                let (own, opens) = (now.0 as i64 - before.0 as i64, now.1 as i64 - before.1 as i64);
                // As it should go: each own key turns it over, and Escape shuts it.
                let (mut up, mut all, mut wants) = (opened, 0, 0);
                for k in list { if *k == OWN { up = !up; all += 1; wants += up as i64 } else { up = false } }
                let right = began && (own, opens) == (all, wants) && open == ends_open && if ends_open { t.ours() } else { t.playing() && !overlay_shows(t.pid) };
                if right { fine += 1 } else {
                    let told: Vec<&String> = s.iter().filter(|l| ["hotkey ", "overlay", "focus "].iter().any(|w| l.contains(w)) && !l.starts_with("overlay where")).collect();
                    saw.push(format!("began right: {began}, {own} of {all} presses of its key counted, {opens} of {wants} to open it, open: {open}, in front {front}, game {g:?}, the app {told:?}"));
                }
                let away = if t.ours() { combo(OWN); let back = back_in(t, 1500); wait(200); back.is_some() } else { true };
                // With the overlay in front still, what the game has of the keys is no word on how it ends.
                let after = if away || t.playing() { t.free_by_now(&normal) } else { Err(format!("its key, pressed once more, didn't bring the game back: in front {}", who())) };
                if let Err(e) = after { if right { fine -= 1 } saw.push(e) }
            }
            t.say(&format!("{every} ms from press to press{}, {what}: it ends {}", if only { "" } else { ", each told by the keyboard too" }, if ends_open { "open, with the keyboard" } else { "shut, with the game in front" }), fine == ROUNDS, format!("{fine} of {ROUNDS}; {}", saw.join("; ")));
        }
    }
    t.tell(AS_WINDOWS);
    // The app's thread was at something else, a slow picture say, and gets both at once; or is told late that the game is in front.
    const TRIES: usize = 6;
    let (mut fine, mut saw) = (0, vec![]);
    for n in 0..TRIES {
        t.fresh();
        combo(OWN);
        let from = Instant::now();
        while !t.ours() && from.elapsed() < Duration::from_millis(2000) { wait(10) }
        wait(300);
        t.tell(["slow-front 0", "slow-front 40"][n % 2]);
        let (began, before) = (t.ours(), counted(t));
        said();
        t.tell_now("hang 400");
        wait(100);
        press_fast(&[ESC, OWN], 60);
        wait(1100);
        let (s, now, open) = (said(), counted(t), is_open(t));
        t.tell("slow-front 0");
        if began && open && t.ours() && (now.0 - before.0, now.1 - before.1) == (1, 1) { fine += 1 } else { saw.push(format!("began open: {began}, counted {before:?} then {now:?}, open: {open}, in front {}, the app {s:?}", who())) }
        if t.ours() { combo(OWN); back_in(t, 1500); wait(200); }
        if let Err(e) = t.free_by_now(&normal) { saw.push(e) }
    }
    t.say("Escape and the overlay's key while its thread is busy for 0.4 s: it ends open, with the keyboard", fine == TRIES, format!("{fine} of {TRIES}; {}", saw.join("; ")));
    // Windows has given the overlay the front, and its thread is at a picture: it gives an Escape then to nobody.
    let (mut fine, mut saw) = (0, vec![]);
    for _ in 0..TRIES {
        t.fresh();
        said();
        t.tell("busy-opening 200");
        press_fast(&[OWN, ESC], 110);
        wait(700);
        t.tell("busy-opening 0");
        let (s, open) = (said(), is_open(t));
        if s.iter().any(|l| l.contains("focus game=false overlay=true")) && !open && t.playing() && !overlay_shows(t.pid) { fine += 1 } else { saw.push(format!("open: {open}, in front {}, the app {s:?}", who())) }
        if t.ours() { combo(OWN); back_in(t, 1500); wait(200); }
        if let Err(e) = t.free_by_now(&normal) { saw.push(e) }
    }
    t.say("the overlay's key and Escape while its thread is busy for 0.2 s: it ends shut, with the game in front", fine == TRIES, format!("{fine} of {TRIES}; {}", saw.join("; ")));
    // Its own key then, which is no hotkey any more either.
    let (mut fine, mut saw) = (0, vec![]);
    for _ in 0..TRIES {
        t.fresh();
        let before = counted(t);
        said();
        t.tell("busy-opening 200");
        press_fast(&[OWN, OWN], 110);
        wait(700);
        t.tell("busy-opening 0");
        let (s, open) = (said(), is_open(t));
        let now = counted(t);
        if (now.0 as i64 - before.0 as i64, now.1 as i64 - before.1 as i64) == (2, 1) && !open && t.playing() && !overlay_shows(t.pid) { fine += 1 } else { saw.push(format!("counted {before:?} then {now:?}, open: {open}, in front {}, the app {s:?}", who())) }
        if t.ours() { combo(OWN); back_in(t, 1500); wait(200); }
        if let Err(e) = t.free_by_now(&normal) { saw.push(e) }
    }
    t.say("the overlay's key twice while its thread is busy for 0.2 s: it ends shut, with the game in front", fine == TRIES, format!("{fine} of {TRIES}; {}", saw.join("; ")));
    // Held for longer than Windows waits with its repeats.
    t.fresh();
    keys(&[(VK_SHIFT, true), (VK_SPACE, true)]);
    wait(500);
    let mut seen = vec![t.ours()];
    for _ in 0..20 { keys(&[(VK_SPACE, true)]); wait(33); seen.push(t.ours()) }
    keys(&[(VK_SPACE, false), (VK_SHIFT, false)]);
    wait(400);
    let open = is_open(t);
    t.say("the overlay's key held for a second opens it, once", seen.iter().all(|s| *s) && t.ours() && open, format!("ours in front at each repeat {seen:?}, then {}", who()));
    // The other way: it shuts at once, and the repeats don't bring it back.
    if !t.ours() { t.fresh(); combo(OWN); wait(700); }
    let began = t.ours();
    keys(&[(VK_SHIFT, true), (VK_SPACE, true)]);
    wait(500);
    let mut seen = vec![t.playing()];
    for _ in 0..20 { keys(&[(VK_SPACE, true)]); wait(33); seen.push(t.playing()) }
    keys(&[(VK_SPACE, false), (VK_SHIFT, false)]);
    wait(400);
    let open = is_open(t);
    t.say("held with the overlay open it shuts it, once", began && seen.iter().all(|s| *s) && t.playing() && !open, format!("open at first: {began}, the game in front at each repeat {seen:?}, then {}", who()));
    if t.ours() { combo(OWN); back_in(t, 1500); wait(200); }
    t.tell(usual());
    t.stuck_but("the overlay's key held", &BTreeSet::from([VK_SHIFT.0, VK_ESCAPE.0, VK_SPACE.0]));
    *ITEM.lock().unwrap() = std::fs::read_to_string(item).unwrap();
    works_again(t, "after all that");
}

/// Windows never tells the raw keyboard of a press that is a hotkey (`rawkey.rs`). Wine does, which hid faults.
const AS_WINDOWS: &str = "hotkeys-only on";
/// Every part runs so. `WOKE_RAW_DOWNS`: as Wine has it, one more run.
fn usual() -> &'static str { if std::env::var_os("WOKE_RAW_DOWNS").is_some() { "hotkeys-only off" } else { AS_WINDOWS } }

type Part = fn(&mut Try, HWND, &[std::path::PathBuf]);
/// Each stands by itself. The last one needs a start of its own.
const PARTS: [(&str, Part); 30] = [
    ("dock-places", |t, other, _| places(t, other)),
    ("dock-mouse", |t, _, _| handed_on(t)),
    ("dock-lines", |t, other, _| asked_by_a_click(t, other)),
    ("alt-see-through", |t, other, _| alt(t, other)),
    ("game-typing", |t, other, _| typing(t, other)),
    ("game-lines", |t, other, _| lines_close_together(t, other)),
    ("item-keys", |t, _, files| items(t, files)),
    ("item-keys-late", |t, other, files| items_late(t, other, files)),
    ("refused-front", |t, other, files| { refused(t, other); refused_check(t, other, &files[0]) }),
    ("refused-by-windows", |t, other, files| refused_by_windows(t, other, &files[0])),
    ("hung-open", |t, _, _| hung_open(t)),
    ("hung-check", |t, _, files| hung_check(t, &files[0])),
    ("hung-alone", |t, _, _| hung_alone(t)),
    ("hung-item", |t, _, files| hung_item(t, &files[0])),
    ("hung-play", |t, other, files| hung_play(t, other, &files[0])),
    ("hung-game", |t, other, files| hung_others(t, other, &files[0])),
    ("nothing-to-show", |t, _, files| nothing_to_show(t, &files[0])),
    ("quick-tap", |t, other, files| quick_tap(t, other, &files[0])),
    ("check-key-twice", |t, _, files| check_key_twice(t, files)),
    ("held-as-it-opens", |t, _, files| held_as_it_opens(t, &files[0])),
    ("fast-keys", |t, _, files| fast_keys(t, &files[0])),
    ("same-name", |t, _, _| same_name(t)),
    ("other-program", |t, other, files| went_elsewhere(t, other, &files[0])),
    ("back-to-theirs", |t, other, _| back_to_theirs(t, other)),
    ("front-switching", |t, other, files| switching::many(t, other, &files[0], "all", 9)),
    ("front-switching-deaf", |t, other, files| switching::many(t, other, &files[0], "none", 9)),
    ("front-switching-half", |t, other, files| switching::many(t, other, &files[0], "half", 9)),
    ("front-switching-odd", |t, other, files| switching::odd(t, other, &files[0])),
    ("hide-and-back", |t, _, files| back(t, &files[0])),
    ("toolkit-no-files", |t, _, _| toolkit(t)),
];
/// Parts as they're asked for, until the input ends.
fn serve(t: &mut Try, other: HWND, files: &[std::path::PathBuf]) {
    println!("## ready");
    for line in std::io::stdin().lines().map_while(Result::ok) {
        let Some(id) = line.strip_prefix("part ") else { continue };
        let Some((_, part)) = PARTS.iter().find(|p| p.0 == id) else { println!("## end {id} unknown"); continue };
        t.tell(usual());
        part(t, other, files);
        println!("## end {id} {}", t.rest().err().unwrap_or("rested".into()));
    }
}

fn main() {
    let mut a: Vec<String> = std::env::args().skip(1).collect();
    let mut flag = |f: &str| { let on = a.first().is_some_and(|x| x == f); if on { a.remove(0); } on };
    let (serves, no_files) = (flag("--serve"), flag("--no-files"));
    if a.first().is_some_and(|x| x == "--odd") { unsafe { let _ = windows::Win32::UI::HiDpi::SetProcessDpiAwarenessContext(windows::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2); } return odd() }
    if a.first().is_some_and(|x| x == "--snipper") { return switching::as_snipper() }
    if a.first().is_some_and(|x| x == "--twin") { unsafe { let _ = windows::Win32::UI::HiDpi::SetProcessDpiAwarenessContext(windows::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2); } return twin(&a[1]) }
    let cut = a.iter().position(|x| x == "--").expect("-- <app>");
    let mut files: Vec<_> = std::fs::read_dir(&a[1]).expect("items folder").flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|e| e == "txt")).collect();
    files.sort();
    unsafe { let _ = windows::Win32::UI::HiDpi::SetProcessDpiAwarenessContext(windows::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2); }
    for real in [w!("Path of Exile"), w!("Path of Exile 2")] {
        if unsafe { FindWindowW(None, real) }.is_ok_and(|h| !h.is_invalid()) { eprintln!("The game is open: close it first."); std::process::exit(2) }
    }
    let (sw, sh) = screen();
    if sw < 1280 || sh < 800 { eprintln!("The screen has to be 1280x800 or more."); std::process::exit(2) }
    let other = window("Another program", (sw - 400, sh - 300, 300, 200), false);
    let game = window(&a[0], (0, 0, sw, sh), true);
    to_front(game);
    wait(500);
    let poe2 = a[0].ends_with('2');
    let app = start(&a[cut + 1..], &profile(poe2, !no_files));
    let pid = app.0.id();
    let mut t = Try { game, app, pid, fine: true };
    t.fresh();
    if serves {
        if t.playing() { serve(&mut t, other, &files) } else { println!("## in use, in front {}", who()) }
        drop(t);
        std::process::exit(0)
    }
    if !t.playing() { println!("FAIL the stand-in doesn't come to the front: is somebody using the PC?"); t.fine = false } else {
        for (_, part) in &PARTS[..PARTS.len() - 1] { t.tell(usual()); part(&mut t, other, &files) }
    }
    t.fresh();
    let mut fine = t.fine;
    drop(t);
    if poe2 {
        wait(1000);
        let app = start(&a[cut + 1..], &profile(true, false));
        let pid = app.0.id();
        let mut t = Try { game, app, pid, fine };
        toolkit(&mut t);
        fine = t.fine;
    }
    println!("{}", if fine { "ALL PASS" } else { "SOME FAILED" });
    std::process::exit(if fine { 0 } else { 1 });
}
