//! Who has the front before and after a click on a window like ours? No app
//! needed: this is the game (a full screen window) and the hand, and it starts
//! itself once more as the app, so the two are different programs as in play.
//!
//! `front.exe` runs for about 45 s and prints. It takes the mouse and the front
//! meanwhile. Each case has one line that starts with RESULT.
//!
//! `front.exe nobody` does the other half instead, for about two minutes: which
//! ways leave the front to nobody, and what brings the game back from there?
//!
//! `front.exe late`, for about a minute and a half: a hotkey is pressed, and the overlay asks for the front 5 to 600 ms
//! after it, with and without a Ctrl + C sent to the game first. Which ways of asking does Windows still let through?
//! It asks as the app may: no key is made up to get the front, and none of Windows' settings is changed.
//!
//! `front.exe copy`, for about two minutes: the same for three hotkeys, Ctrl + F9, Alt + F9 and F9, once the
//! game was sent a Ctrl + C. Which key takes the right away, which documented way around it works, and what gives it back
//! after a refusal? One case copies a text in the game's window: a text that was copied before is put back, and with
//! anything else on the clipboard that case is left out.
//!
//! `front.exe clipboard`, for about 25 s: what does a copy in the game wait for while the program that
//! copied last hangs, and who has the clipboard open then? A text that was copied before is put back,
//! anything else isn't.
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering::SeqCst};
use std::sync::{Mutex, mpsc};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::{DWMWA_CLOAK, DwmSetWindowAttribute};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::DataExchange::*;
use windows::Win32::System::Memory::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, w};

const PLACE: (i32, i32, i32, i32) = (100, 200, 200, 100);
const ON: (i32, i32) = (200, 250);
const OFF: (i32, i32) = (900, 700);

fn wait(ms: u64) { std::thread::sleep(Duration::from_millis(ms)) }
fn hwnd(v: isize) -> HWND { HWND(v as *mut _) }
fn front() -> HWND { unsafe { GetForegroundWindow() } }
fn owner(h: HWND) -> u32 { let mut pid = 0; unsafe { GetWindowThreadProcessId(h, Some(&mut pid)) }; pid }
fn named(h: HWND) -> String {
    if h.0.is_null() { return "NOBODY".into() }
    let mut b = [0u16; 128];
    let n = unsafe { GetClassNameW(h, &mut b) }.max(0) as usize;
    format!("{} {:#x} of process {}", String::from_utf16_lossy(&b[..n]), h.0 as isize, owner(h))
}
fn now() -> String {
    let mut g = GUITHREADINFO { cbSize: size_of::<GUITHREADINFO>() as u32, ..Default::default() };
    let ok = unsafe { GetGUIThreadInfo(0, &mut g) }.is_ok();
    format!("front: {}; that thread's active: {}, focus: {}, capture: {}", named(front()), if ok { named(g.hwndActive) } else { "?".into() }, if ok { named(g.hwndFocus) } else { "?".into() }, if ok { named(g.hwndCapture) } else { "?".into() })
}
fn to_front(h: HWND) {
    unsafe {
        let (me, fg) = (GetCurrentThreadId(), GetWindowThreadProcessId(front(), None));
        let on = fg != 0 && fg != me && AttachThreadInput(me, fg, true).as_bool();
        let _ = SetForegroundWindow(h);
        let _ = BringWindowToTop(h);
        if on { let _ = AttachThreadInput(me, fg, false); }
    }
}
fn message(m: u32) -> Option<&'static str> {
    Some(match m { WM_LBUTTONDOWN => "press", WM_LBUTTONUP => "let go", WM_ACTIVATE => "WM_ACTIVATE", WM_SETFOCUS => "WM_SETFOCUS", WM_KILLFOCUS => "WM_KILLFOCUS", WM_ACTIVATEAPP => "WM_ACTIVATEAPP", WM_CAPTURECHANGED => "WM_CAPTURECHANGED", _ => return None })
}
/// A window on a thread of its own.
fn window(class: PCWSTR, proc: WNDPROC, ex: WINDOW_EX_STYLE, at: (i32, i32, i32, i32), layered: Option<u8>, show: bool, colour: u32) -> HWND {
    let (tx, rx) = mpsc::channel();
    let class = class.0 as usize;
    std::thread::spawn(move || unsafe {
        let class = PCWSTR(class as *const u16);
        RegisterClassW(&WNDCLASSW { lpfnWndProc: proc, lpszClassName: class, hbrBackground: CreateSolidBrush(COLORREF(colour)), hCursor: LoadCursorW(None, IDC_ARROW).unwrap(), ..Default::default() });
        let h = CreateWindowExW(ex, class, class, WS_POPUP, at.0, at.1, at.2, at.3, None, None, None, None).unwrap();
        if let Some(a) = layered { let _ = SetLayeredWindowAttributes(h, COLORREF(0), a, LWA_ALPHA); }
        if show { let _ = ShowWindow(h, SW_SHOWNOACTIVATE); }
        tx.send(h.0 as isize).unwrap();
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() { DispatchMessageW(&m); }
    });
    hwnd(rx.recv().unwrap())
}

// ---- The app's part ----

static GAME: AtomicIsize = AtomicIsize::new(0);
static PLATFORM: AtomicIsize = AtomicIsize::new(0);
/// The way back to try at the next trigger, and what has to set it off.
static ARMED: Mutex<Option<(String, String)>> = Mutex::new(None);
const WM_BACK: u32 = WM_APP + 2;

fn ask(what: &str, h: HWND) {
    unsafe {
        SetLastError(WIN32_ERROR(0));
        let ok = SetForegroundWindow(h).as_bool();
        let e = GetLastError().0;
        println!("  app: SetForegroundWindow({what}) returned {ok}, last error {e}; right after it {}", now());
    }
}
/// `by` has happened in this program: asks the game back, if that's what was waited for.
fn back(by: &str) {
    let Some((_, way)) = ARMED.lock().unwrap().take_if(|a| a.0 == by) else { return };
    let (game, big) = (hwnd(GAME.load(SeqCst)), hwnd(BIG.load(SeqCst)));
    println!("  app: {by} has come; {}", now());
    // As the app: never over a program that is in front.
    if !front().is_invalid() { println!("  app: somebody is in front, so nothing is asked"); return }
    match way.as_str() {
        "attached" => unsafe {
            let (me, it) = (GetCurrentThreadId(), GetWindowThreadProcessId(game, None));
            println!("  app: AttachThreadInput to the game's thread returned {}", AttachThreadInput(me, it, true).as_bool());
            ask("game", game);
            let _ = AttachThreadInput(me, it, false);
        },
        "ours-first" => { ask("ours", big); ask("game", game) }
        _ => ask("game", game),
    }
}
/// As the app's platform thread: a hotkey, and every key as raw input.
fn platform() {
    unsafe {
        let h = CreateWindowExW(WINDOW_EX_STYLE(0), w!("STATIC"), w!("ProbePlatform"), WS_POPUP, 0, 0, 0, 0, None, None, None, None).unwrap();
        PLATFORM.store(h.0 as isize, SeqCst);
        let raw = RegisterRawInputDevices(&[RAWINPUTDEVICE { usUsagePage: 1, usUsage: 6, dwFlags: RIDEV_INPUTSINK, hwndTarget: h }], size_of::<RAWINPUTDEVICE>() as u32);
        let hot = RegisterHotKey(None, 1, MOD_NOREPEAT, VK_F9.0 as u32);
        let with_ctrl = RegisterHotKey(None, 2, MOD_NOREPEAT | MOD_CONTROL, VK_F9.0 as u32);
        let with_alt = RegisterHotKey(None, 3, MOD_NOREPEAT | MOD_ALT, VK_F9.0 as u32);
        println!("app: hotkey Ctrl + F9 {with_ctrl:?}, Alt + F9 {with_alt:?}, clipboard {:?}", AddClipboardFormatListener(h));
        println!("app: raw input {raw:?}, hotkey F9 {hot:?}");
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            match m.message {
                WM_HOTKEY if m.wParam.0 == ESCAPE as usize => asked_then("escape"),
                WM_HOTKEY if LATE.lock().unwrap().is_some() => asked_late(),
                WM_HOTKEY => back("hotkey"),
                WM_BACK => back("nothing"),
                WM_INPUT => {
                    let mut r = RAWINPUT::default();
                    let mut n = size_of::<RAWINPUT>() as u32;
                    GetRawInputData(HRAWINPUT(m.lParam.0 as *mut _), RID_INPUT, Some(&mut r as *mut _ as *mut _), &mut n, size_of::<RAWINPUTHEADER>() as u32);
                    if r.header.dwType == RIM_TYPEKEYBOARD.0 && r.data.keyboard.VKey == b'W' as u16 && r.data.keyboard.Message == WM_KEYUP { asked_then("key") }
                    if r.header.dwType == RIM_TYPEKEYBOARD.0 && r.data.keyboard.VKey == VK_ESCAPE.0 && r.data.keyboard.Message == WM_KEYDOWN { back("escape") }
                }
                _ => {}
            }
            DispatchMessageW(&m);
        }
    }
}

/// What the next hotkey does: send nothing, let its own key go as the app always does (`up`), or copy too, how many ms later it asks, and in which way.
static LATE: Mutex<Option<(String, u64, String, u32)>> = Mutex::new(None);
const WM_ASK: u32 = WM_APP + 3;
/// The ways, with what each is.
const WAYS: [(&str, &str); 5] = [
    ("joined", "as the app does it: joined to the game's thread for the call"),
    ("alone", "the same thread, not joined"),
    ("window", "the overlay's own thread, not joined"),
    ("again", "joined, and asked again 30, 60, 100 and 150 ms after the first"),
    ("allow", "AllowSetForegroundWindow for this program at the hotkey, then not joined"),
];
/// As the app's thread between the hotkey and the overlay's answer: it goes on with its messages.
fn pump(ms: u64) { pump_till(ms, || false) }
fn pump_till(ms: u64, ends: impl Fn() -> bool) {
    let from = Instant::now();
    while from.elapsed() < Duration::from_millis(ms) {
        let mut m = MSG::default();
        while unsafe { PeekMessageW(&mut m, None, 0, 0, PM_REMOVE) }.as_bool() {
            if m.message == WM_CLIPBOARDUPDATE { COPIED.store(true, SeqCst) }
            unsafe { DispatchMessageW(&m); }
        }
        if ends() { return }
        wait(1);
    }
}
fn down(vk: VIRTUAL_KEY) -> bool { unsafe { GetAsyncKeyState(vk.0 as i32) < 0 } }
/// (Windows said yes, its error, joined), of one try.
fn try_front(big: HWND, join: bool) -> (bool, u32, bool) {
    unsafe {
        let (me, fg) = (GetCurrentThreadId(), GetWindowThreadProcessId(front(), None));
        let answers = join && SendMessageTimeoutW(front(), WM_NULL, WPARAM(0), LPARAM(0), SMTO_ABORTIFHUNG, 250, None).0 != 0;
        let on = answers && fg != 0 && fg != me && AttachThreadInput(me, fg, true).as_bool();
        SetLastError(WIN32_ERROR(0));
        let ok = SetForegroundWindow(big).as_bool();
        let e = GetLastError().0;
        if on { let _ = AttachThreadInput(me, fg, false); }
        (ok, e, on)
    }
}
/// The clipboard has changed since the hotkey.
static COPIED: AtomicBool = AtomicBool::new(false);
/// Escape as a hotkey, only after a refusal.
const ESCAPE: i32 = 4;
/// What gives the right back, for the next that happens.
static THEN: Mutex<String> = Mutex::new(String::new());
const F9: VIRTUAL_KEY = VK_F9;
const C: VIRTUAL_KEY = VIRTUAL_KEY(b'C' as u16);
/// The ways of `front.exe copy`.
const AROUND: [(&str, &str); 13] = [
    ("joined", "as the app does it"),
    ("alone", "not joined"),
    ("unlock", "LockSetForegroundWindow(LSFW_UNLOCK) at the hotkey, then joined"),
    ("unlock-alone", "the same, not joined"),
    ("any", "AllowSetForegroundWindow(ASFW_ANY) at the hotkey, then not joined"),
    ("automation", "UI Automation's SetFocus on our window"),
    ("clipboard", "joined, as WM_CLIPBOARDUPDATE comes; the game copies 80 ms after its C"),
    ("clipboard-alone", "the same, not joined"),
    ("helper", "a second program of ours, let through by AllowSetForegroundWindow at the hotkey"),
    ("started", "a second program of ours, started at the hotkey and let through"),
    ("switch", "SwitchToThisWindow"),
    ("both", "joined to the game's thread and the window's, then SetForegroundWindow"),
    ("active", "joined to both, then SetActiveWindow and SetFocus"),
];
/// Several keys in one go, as the app sends them.
fn send(list: &[(VIRTUAL_KEY, bool)]) {
    let list: Vec<INPUT> = list.iter().map(|(vk, down)| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: *vk, wScan: unsafe { MapVirtualKeyW(vk.0 as u32, MAPVK_VK_TO_VSC) } as u16, dwFlags: if *down { KEYBD_EVENT_FLAGS(0) } else { KEYEVENTF_KEYUP }, ..Default::default() } } }).collect();
    unsafe { SendInput(&list, size_of::<INPUT>() as i32) };
}
/// `copy_keys` in platform/copying.rs.
fn app_copies() {
    let (ctrl, alt) = (down(VK_CONTROL), down(VK_LMENU));
    let mut k = vec![];
    if alt { k.push((VK_LMENU, false)) }
    if !ctrl { k.push((VK_CONTROL, true)) }
    k.extend([(C, true), (C, false)]);
    if !ctrl { k.push((VK_CONTROL, false)) }
    if alt { k.push((VK_LMENU, true)) }
    send(&k);
}
/// All the player holds is up.
fn let_go() -> bool { ![VK_CONTROL, VK_MENU, F9].into_iter().any(down) }
/// Joined to the game's thread and the window's for one call.
fn both(big: HWND, f: impl Fn() -> String) -> String {
    unsafe {
        let (me, fg, its) = (GetCurrentThreadId(), GetWindowThreadProcessId(front(), None), GetWindowThreadProcessId(big, None));
        if SendMessageTimeoutW(front(), WM_NULL, WPARAM(0), LPARAM(0), SMTO_ABORTIFHUNG, 250, None).0 == 0 { return "the game didn't answer".into() }
        let on = [fg, its].map(|t| t != 0 && t != me && AttachThreadInput(me, t, true).as_bool());
        let said = f();
        for (t, on) in [fg, its].into_iter().zip(on) { if on { let _ = AttachThreadInput(me, t, false); } }
        format!("{said}, joined {on:?}")
    }
}
/// UI Automation has a thread of its own to call from.
fn automation(big: isize) -> String {
    use windows::Win32::System::Com::*;
    use windows::Win32::UI::Accessibility::{CUIAutomation, IUIAutomation};
    std::thread::spawn(move || unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let done = (|| { let a: IUIAutomation = CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)?; a.ElementFromHandle(hwnd(big))?.SetFocus() })();
        format!("{done:?}")
    }).join().unwrap_or("it failed".into())
}
/// `front.exe asks <window>`: waits for its input to say so, and asks for the front for that window.
fn asks(big: isize) {
    println!("ready");
    let _ = std::io::stdin().read_line(&mut String::new());
    println!("{:?}", try_front(hwnd(big), false));
}
struct Asks(Child, BufReader<std::process::ChildStdout>);
impl Asks {
    fn new() -> Self {
        let mut c = Command::new(std::env::current_exe().unwrap()).args(["asks", &BIG.load(SeqCst).to_string()]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        let out = BufReader::new(c.stdout.take().unwrap());
        Self(c, out)
    }
    fn line(&mut self) -> String { let mut l = String::new(); let _ = self.1.read_line(&mut l); l.trim().into() }
    fn ask(&mut self) -> String { let i = self.0.stdin.as_mut().unwrap(); let _ = writeln!(i, "now"); let _ = i.flush(); self.line() }
}
impl Drop for Asks { fn drop(&mut self) { let _ = self.0.kill(); let _ = self.0.wait(); } }

/// One case of `front.exe copy`, on the hotkey: `copy:<what is sent>:<way>:<what comes after a refusal>`.
fn asked_copy(case: &str, key: &str, ms: u64, n: u32) {
    let from = Instant::now();
    let big = hwnd(BIG.load(SeqCst));
    let [sends, way, then] = case.splitn(3, ':').collect::<Vec<_>>()[..] else { return };
    COPIED.store(false, SeqCst);
    let mut helper = None;
    unsafe {
        match way {
            "unlock" | "unlock-alone" => println!("  app: LockSetForegroundWindow: {:?}", LockSetForegroundWindow(LSFW_UNLOCK)),
            "any" => println!("  app: AllowSetForegroundWindow: {:?}", AllowSetForegroundWindow(u32::MAX)),
            "helper" | "started" => {
                let mut h = if way == "helper" { READY.lock().unwrap().take() } else { None }.unwrap_or_else(Asks::new);
                println!("  app: AllowSetForegroundWindow: {:?}", AllowSetForegroundWindow(h.0.id()));
                if way == "started" { h.line(); }
                helper = Some(h);
            }
            _ => {}
        }
    }
    let mut after: Vec<(VIRTUAL_KEY, bool)> = vec![];
    if sends != "unlifted" && sends != "nothing" { send(&[(F9, false)]) }
    match sends {
        "copy" | "unlifted" => app_copies(),
        // Its end only once the front was asked for.
        "c-down" => {
            let ctrl = down(VK_CONTROL);
            if !ctrl { send(&[(VK_CONTROL, true)]); after.push((VK_CONTROL, false)) }
            send(&[(C, true)]);
            after.insert(0, (C, false));
        }
        "bare-c" => send(&[(C, true), (C, false)]),
        "only-ctrl" => send(&[(VK_CONTROL, true), (VK_CONTROL, false)]),
        "after" | "after-apart" => {
            pump_till(300, let_go);
            let all = [(VK_CONTROL, true), (C, true), (C, false), (VK_CONTROL, false)];
            if sends == "after" { send(&all) } else { for k in all { send(&[k]); pump(2) } }
        }
        _ => {}
    }
    let left = ms.saturating_sub(from.elapsed().as_millis() as u64);
    if way.starts_with("clipboard") { pump_till(400, || COPIED.load(SeqCst)) } else { pump(left) }
    let (at, before) = (from.elapsed().as_millis(), front());
    let held: Vec<&str> = [("Ctrl", VK_CONTROL), ("Alt", VK_MENU), ("F9", F9), ("C", C)].into_iter().filter(|k| down(k.1)).map(|k| k.0).collect();
    through(false);
    let said = unsafe {
        match way {
            "automation" => automation(big.0 as isize),
            "helper" | "started" => helper.as_mut().map(Asks::ask).unwrap_or_default(),
            "switch" => { SwitchToThisWindow(big, true); String::new() }
            "both" => both(big, || format!("SetForegroundWindow returned {}", SetForegroundWindow(big).as_bool())),
            "active" => both(big, || format!("SetActiveWindow {:?}, SetFocus {:?}", SetActiveWindow(big).is_ok(), SetFocus(Some(big)).is_ok())),
            _ => format!("(yes, error, joined) = {:?}", try_front(big, matches!(way, "joined" | "unlock" | "clipboard"))),
        }
    };
    if !after.is_empty() { send(&after) }
    // Did it stay so, and has the window the keyboard too?
    pump(120);
    let got = front() == big;
    let mut g = GUITHREADINFO { cbSize: size_of::<GUITHREADINFO>() as u32, ..Default::default() };
    let keys = unsafe { GetGUIThreadInfo(0, &mut g) }.is_ok() && g.hwndFocus == big;
    let copied = if way.starts_with("clipboard") { format!(", the copy had come: {}", COPIED.load(SeqCst)) } else { String::new() };
    println!("RESULT copy: {key}, {sends}, {way}: {} | asked after {at} ms with {held:?} down and {} in front{copied} | {said}, it has the keyboard: {keys}", if got { "GOT the front" } else { "REFUSED" }, if owner(before) == owner(hwnd(GAME.load(SeqCst))) { "the game" } else { "NOT the game" });
    if got { unsafe { let _ = SetForegroundWindow(hwnd(GAME.load(SeqCst))); } }
    if got || then == "-" { through(true) } else {
        *THEN.lock().unwrap() = then.into();
        if then == "escape" { println!("  app: Escape as a hotkey: {:?}", unsafe { RegisterHotKey(None, ESCAPE, MOD_NOREPEAT, VK_ESCAPE.0 as u32) }) }
    }
    println!("late {n} {}", if got { "got" } else { "refused" });
}
/// After a refusal: this has happened, so the front is asked for once more.
fn asked_then(what: &str) {
    if what == "escape" { let _ = unsafe { UnregisterHotKey(None, ESCAPE) }; }
    { let mut then = THEN.lock().unwrap(); if *then != what { return } then.clear() }
    let big = hwnd(BIG.load(SeqCst));
    let alone = try_front(big, false);
    let joined = (!alone.0).then(|| try_front(big, true));
    println!("  app: after {what}, (yes, error, joined) = {alone:?}, then {joined:?}");
}
/// The helper that is there before the hotkey.
static READY: Mutex<Option<Asks>> = Mutex::new(None);

fn asked_late() {
    let Some((sends, ms, way, n)) = LATE.lock().unwrap().take() else { return };
    if let Some(case) = sends.strip_prefix("copy:") { return asked_copy(case, &way, ms, n) }
    let (from, big) = (Instant::now(), hwnd(BIG.load(SeqCst)));
    if way == "allow" { println!("  app: AllowSetForegroundWindow: {:?}", unsafe { AllowSetForegroundWindow(std::process::id()) }) }
    // As platform/copying.rs: the hotkey's main key goes up, and C with the Ctrl that is held.
    if sends != "nothing" { key(VK_F9, false) }
    if sends == "copy" {
        let ctrl = down(VK_CONTROL);
        if !ctrl { key(VK_CONTROL, true) }
        key(VIRTUAL_KEY(b'C' as u16), true);
        key(VIRTUAL_KEY(b'C' as u16), false);
        if !ctrl { key(VK_CONTROL, false) }
    }
    pump(ms.saturating_sub(from.elapsed().as_millis() as u64));
    let (at, held, before) = (from.elapsed().as_millis(), [("Ctrl", VK_CONTROL), ("F9", VK_F9)].into_iter().filter(|k| down(k.1)).map(|k| k.0).collect::<Vec<_>>(), front());
    let mut tries = vec![];
    // As the app has it by then: clicks don't go through.
    through(false);
    match way.as_str() {
        "window" => { unsafe { let _ = PostMessageW(Some(big), WM_ASK, WPARAM(0), LPARAM(0)); } }
        "again" => for next in [30, 30, 40, 50, 0] {
            tries.push(try_front(big, true));
            if front() == big { break }
            pump(next);
        },
        _ => tries.push(try_front(big, way == "joined")),
    }
    pump(120);
    let got = front() == big;
    through(true);
    let said = tries.iter().map(|(ok, e, on)| format!("returned {ok}, error {e}, {}", if *on { "joined" } else { "not joined" })).collect::<Vec<_>>().join("; ");
    println!("RESULT late: {sends}, {ms} ms, {way}: {} | asked after {at} ms with {held:?} down and {} in front | {said}", if got { "GOT the front" } else { "REFUSED" }, if owner(before) == owner(hwnd(GAME.load(SeqCst))) { "the game" } else { "NOT the game" });
    // It is this program's to give back.
    if got { unsafe { let _ = SetForegroundWindow(hwnd(GAME.load(SeqCst))); } }
    println!("late {n} {}", if got { "got" } else { "refused" });
}

static BIG: AtomicIsize = AtomicIsize::new(0);
static SMALL: AtomicIsize = AtomicIsize::new(0);
/// What the big window answers to WM_MOUSEACTIVATE.
static ANSWER: AtomicU32 = AtomicU32::new(MA_NOACTIVATE);
static HANG: AtomicU32 = AtomicU32::new(0);
const WM_HANG: u32 = WM_APP + 1;

unsafe extern "system" fn big(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if m == WM_MOUSEACTIVATE { let a = ANSWER.load(SeqCst); println!("  big: WM_MOUSEACTIVATE, answered {a}; {}", now()); return LRESULT(a as isize) }
    if let Some(n) = message(m) { println!("  big: {n} ({:#x}); {}", w.0, now()) }
    match m {
        WM_HANG => { println!("  big: hangs"); std::thread::sleep(Duration::from_millis(HANG.load(SeqCst) as u64)); println!("  big: goes on"); LRESULT(0) }
        WM_ASK => { let (ok, e, _) = try_front(h, false); println!("  big: its own thread asked: returned {ok}, error {e}"); LRESULT(0) }
        // As the toolkit does.
        WM_LBUTTONDOWN => { unsafe { SetCapture(h); if SMALL.load(SeqCst) != 0 { let _ = ReleaseCapture(); } } LRESULT(0) }
        WM_LBUTTONUP => { unsafe { let _ = ReleaseCapture(); } LRESULT(0) }
        _ => unsafe { DefWindowProcW(h, m, w, l) },
    }
}
unsafe extern "system" fn small(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if m == WM_MOUSEACTIVATE { println!("  small: WM_MOUSEACTIVATE, answered {MA_NOACTIVATE}"); return LRESULT(MA_NOACTIVATE as isize) }
    if matches!(m, WM_LBUTTONDOWN | WM_LBUTTONUP) {
        println!("  small: {}; {}", message(m).unwrap_or(""), now());
        unsafe {
            if m == WM_LBUTTONDOWN { SetCapture(h); } else { let _ = ReleaseCapture(); }
            let mut at = [POINT { x: l.0 as i16 as i32, y: (l.0 >> 16) as i16 as i32 }];
            MapWindowPoints(Some(h), Some(hwnd(BIG.load(SeqCst))), &mut at);
            println!("  small: handed on as {},{}", at[0].x, at[0].y);
            let _ = PostMessageW(Some(hwnd(BIG.load(SeqCst))), m, w, LPARAM((at[0].y as isize) << 16 | at[0].x as isize));
        }
        if m == WM_LBUTTONUP { back("click") }
        return LRESULT(0);
    }
    unsafe { DefWindowProcW(h, m, w, l) }
}
fn through(on: bool) {
    unsafe {
        let h = hwnd(BIG.load(SeqCst));
        let (ex, t) = (GetWindowLongPtrW(h, GWL_EXSTYLE), WS_EX_TRANSPARENT.0 as isize);
        SetWindowLongPtrW(h, GWL_EXSTYLE, if on { ex | t } else { ex & !t });
    }
}
fn app() {
    let (sw, sh) = unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) };
    for line in std::io::stdin().lines().map_while(Result::ok) {
        let mut words = line.split(' ');
        let (word, rest) = (words.next().unwrap_or(""), words.collect::<Vec<_>>());
        let on = rest.first() == Some(&"on");
        match word {
            // As ours: no surface of its own, on top, layered, clicks go through.
            "big" => {
                ANSWER.store(if rest.contains(&"activate") { MA_ACTIVATE } else { MA_NOACTIVATE }, SeqCst);
                let more = if rest.contains(&"noactivate") { WS_EX_NOACTIVATE } else { WINDOW_EX_STYLE(0) };
                let h = window(w!("ProbeBig"), Some(big), WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOREDIRECTIONBITMAP | more, (0, 0, sw, sh), Some(255), true, 0);
                BIG.store(h.0 as isize, SeqCst);
            }
            // Asked from a thread that isn't the window's, as the app does.
            "through" => { std::thread::spawn(move || through(on)); }
            "small" => { let h = window(w!("ProbeSmall"), Some(small), WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_LAYERED | WS_EX_NOACTIVATE, PLACE, Some(1), true, 0); SMALL.store(h.0 as isize, SeqCst); }
            "hang" => { HANG.store(rest[0].parse().unwrap(), SeqCst); unsafe { let _ = PostMessageW(Some(hwnd(BIG.load(SeqCst))), WM_HANG, WPARAM(0), LPARAM(0)); } }
            "alpha" => { let r = unsafe { SetLayeredWindowAttributes(hwnd(BIG.load(SeqCst)), COLORREF(0), rest[0].parse().unwrap(), LWA_ALPHA) }; println!("  app: alpha {}: {r:?}", rest[0]) }
            // Off the screen by Windows' own drawing, asked by a thread that isn't the window's.
            "cloak" => {
                let (from, set) = (Instant::now(), windows::core::BOOL(on as i32));
                let r = unsafe { DwmSetWindowAttribute(hwnd(BIG.load(SeqCst)), DWMWA_CLOAK, (&raw const set).cast(), 4) };
                println!("RESULT cloak {}: {r:?} after {:.1} ms", rest[0], from.elapsed().as_secs_f64() * 1000.);
            }
            "hide" => { let from = Instant::now(); unsafe { let _ = ShowWindowAsync(hwnd(BIG.load(SeqCst)), SW_HIDE); } println!("  app: asked to hide, {:.1} ms", from.elapsed().as_secs_f64() * 1000.) }
            // Copies a text, or only promises one.
            "copy" => { let h = hwnd(BIG.load(SeqCst)); println!("  app: copied: {}", put(h, (rest[0] == "whole").then_some("woke probe"))) }
            // What the app does for a box to type in.
            "keys" => to_front(hwnd(BIG.load(SeqCst))),
            "game" => { GAME.store(rest[0].parse().unwrap(), SeqCst); std::thread::spawn(platform); }
            "late" => *LATE.lock().unwrap() = Some((rest[0].into(), rest[1].parse().unwrap(), rest[2].into(), rest[3].parse().unwrap())),
            "helper" => { let mut h = Asks::new(); h.line(); *READY.lock().unwrap() = Some(h) }
            "then" => { *THEN.lock().unwrap() = String::new(); through(true) }
            "arm" => *ARMED.lock().unwrap() = Some((rest[0].into(), rest[1].into())),
            "ask" => unsafe { let _ = PostMessageW(Some(hwnd(PLATFORM.load(SeqCst))), WM_BACK, WPARAM(0), LPARAM(0)); },
            "gone" => for w in [&BIG, &SMALL] { let h = w.swap(0, SeqCst); if h != 0 { unsafe { let _ = ShowWindowAsync(hwnd(h), SW_HIDE); } } },
            _ => {}
        }
        println!("did {line}");
    }
}

// ---- The clipboard ----

const TEXT: u32 = 13;
fn open(h: HWND) -> bool { (0..200).any(|_| { let ok = unsafe { OpenClipboard(Some(h)) }.is_ok(); if !ok { wait(2) } ok }) }
/// None: only promised.
fn put(h: HWND, text: Option<&str>) -> bool {
    if !open(h) { return false }
    unsafe {
        let _ = EmptyClipboard();
        let given = text.and_then(|t| {
            let w: Vec<u16> = t.encode_utf16().chain([0]).collect();
            let g = GlobalAlloc(GMEM_MOVEABLE, w.len() * 2).ok()?;
            std::ptr::copy_nonoverlapping(w.as_ptr(), GlobalLock(g) as *mut u16, w.len());
            let _ = GlobalUnlock(g);
            Some(HANDLE(g.0))
        });
        let _ = SetClipboardData(TEXT, given);
        let _ = CloseClipboard();
    }
    true
}
fn text(h: HWND) -> Option<String> {
    if !open(h) { return None }
    unsafe {
        let out = GetClipboardData(TEXT).ok().map(|d| {
            let g = HGLOBAL(d.0);
            let w: Vec<u16> = std::slice::from_raw_parts(GlobalLock(g) as *const u16, GlobalSize(g) / 2).iter().copied().take_while(|c| *c != 0).collect();
            let _ = GlobalUnlock(g);
            String::from_utf16_lossy(&w)
        });
        let _ = CloseClipboard();
        out
    }
}
/// The program's file name alone, for its folder may hold the player's name.
fn holder() -> String {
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

// ---- Another program ----

const THEIRS: (i32, i32, i32, i32) = (600, 400, 300, 200);
static SHY: AtomicBool = AtomicBool::new(false);
unsafe extern "system" fn theirs(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if m == WM_MOUSEACTIVATE && SHY.load(SeqCst) { return LRESULT(MA_NOACTIVATE as isize) }
    unsafe { DefWindowProcW(h, m, w, l) }
}
/// `shy`: an overlay of theirs that takes clicks and doesn't want the front.
fn other(shy: bool) {
    SHY.store(shy, SeqCst);
    let h = window(w!("ProbeOther"), Some(theirs), WS_EX_TOPMOST, THEIRS, None, true, 0x0080_4020);
    println!("ready");
    for line in std::io::stdin().lines().map_while(Result::ok) {
        unsafe {
            match line.as_str() {
                "close" => { let _ = PostMessageW(Some(h), WM_CLOSE, WPARAM(0), LPARAM(0)); }
                "minimise" => { let _ = ShowWindowAsync(h, SW_MINIMIZE); }
                _ => {}
            }
        }
    }
}

// ---- The game's part, and the hand ----

static GOT: Mutex<Vec<&str>> = Mutex::new(vec![]);
static LOUD: AtomicBool = AtomicBool::new(false);
/// The game copies so many ms after its C; 0: not at all. And it heard Escape.
static COPIES: AtomicU32 = AtomicU32::new(0);
static ESCAPED: AtomicBool = AtomicBool::new(false);
unsafe extern "system" fn game(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if let Some(n) = message(m) && LOUD.load(SeqCst) { println!("  game: {n} ({:#x})", w.0); GOT.lock().unwrap().push(n) }
    if m == WM_KEYDOWN && w.0 == VK_ESCAPE.0 as usize { ESCAPED.store(true, SeqCst) }
    if m == WM_KEYDOWN && w.0 == C.0 as usize && COPIES.load(SeqCst) > 0 { let h = h.0 as isize; std::thread::spawn(move || { wait(COPIES.load(SeqCst) as u64); put(hwnd(h), Some("woke probe")) }); }
    // Alt alone would open a menu, and stop there.
    if m == WM_SYSCOMMAND && w.0 & 0xFFF0 == SC_KEYMENU as usize { return LRESULT(0) }
    unsafe { DefWindowProcW(h, m, w, l) }
}
fn mouse(flags: MOUSE_EVENT_FLAGS, dx: i32, dy: i32) {
    let one = INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: MOUSEINPUT { dx, dy, dwFlags: flags, ..Default::default() } } };
    unsafe { SendInput(&[one], size_of::<INPUT>() as i32) };
}
fn key(vk: VIRTUAL_KEY, down: bool) {
    let one = INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: vk, wScan: unsafe { MapVirtualKeyW(vk.0 as u32, MAPVK_VK_TO_VSC) } as u16, dwFlags: if down { KEYBD_EVENT_FLAGS(0) } else { KEYEVENTF_KEYUP }, ..Default::default() } } };
    unsafe { SendInput(&[one], size_of::<INPUT>() as i32) };
}
fn tap(vk: VIRTUAL_KEY) { key(vk, true); wait(30); key(vk, false) }
fn press() { mouse(MOUSEEVENTF_LEFTDOWN, 0, 0); wait(40); mouse(MOUSEEVENTF_LEFTUP, 0, 0); wait(150) }

struct Theirs(Child);
impl Theirs {
    fn new(shy: bool) -> Self {
        let mut c = Command::new(std::env::current_exe().unwrap()).args(["other", if shy { "shy" } else { "plain" }]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        let _ = BufReader::new(c.stdout.take().unwrap()).read_line(&mut String::new());
        wait(150);
        Self(c)
    }
    fn tell(&mut self, line: &str) { let i = self.0.stdin.as_mut().unwrap(); let _ = writeln!(i, "{line}"); let _ = i.flush(); }
}
impl Drop for Theirs { fn drop(&mut self) { let _ = self.0.kill(); let _ = self.0.wait(); } }

const STATES: [&str; 6] = [
    "a click on another program's overlay that doesn't want the front",
    "the program in front closes its window",
    "the program in front is killed",
    "the program in front is minimised",
    "our own window has the front and hides",
    "Alt + Tab half way",
];
impl Hand {
    /// The game in front the way a player gets there: by a click on it.
    fn play(&mut self) {
        self.tell("gone");
        self.go(OFF);
        press();
        if front() != self.game { to_front(self.game); wait(300) }
        if front() != self.game { println!("NOTE the game isn't in front to begin with: {}", now()) }
        self.tell("big noactivate");
        self.tell("small");
    }
    /// Does it, and says who had the front meanwhile. Keep what it returns: that's the other program.
    fn leave(&mut self, state: usize, loud: bool) -> Option<Theirs> {
        let mut it = (state < 4).then(|| Theirs::new(state == 0));
        if it.is_some() { self.go((750, 500)); press(); self.go(OFF) }
        if loud { println!("  before: {}", now()) }
        match state {
            1 => it.as_mut().unwrap().tell("close"),
            2 => drop(it.take()),
            3 => it.as_mut().unwrap().tell("minimise"),
            4 => { self.tell("keys"); wait(200); if loud { println!("  ours asked for: {}", now()) } self.tell("gone") }
            5 => { key(VK_MENU, true); wait(30); tap(VK_TAB) }
            _ => {}
        }
        if loud {
            let (from, mut last) = (Instant::now(), String::new());
            while from.elapsed() < Duration::from_millis(800) {
                let n = named(front());
                if n != last { println!("  {} ms: {n}", from.elapsed().as_millis()); last = n }
                wait(2);
            }
            println!("  then: {}", now());
        } else { wait(500) }
        it
    }
    fn nobody(&mut self) {
        let mut ms = 0u32;
        let read = unsafe { SystemParametersInfoW(SPI_GETFOREGROUNDLOCKTIMEOUT, 0, Some(&mut ms as *mut _ as *mut _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)) };
        println!("the foreground lock timeout: {ms} ms ({read:?})");
        let game = self.game.0 as isize;
        self.tell(&format!("game {game}"));
        for (n, state) in STATES.iter().enumerate() {
            self.play();
            println!("\nWho has the front after: {state}");
            let it = self.leave(n, true);
            let none = front().is_invalid();
            println!("RESULT {state}: in front is {}", named(front()));
            // Escape first, so the switcher closes without going anywhere.
            if n == 5 { tap(VK_ESCAPE); key(VK_MENU, false); wait(300) }
            drop(it);
            if !none || n == 5 { continue }
            for by in ["nothing", "escape", "hotkey", "click"] {
                for way in ["plain", "attached", "ours-first"] {
                    self.play();
                    let it = self.leave(n, false);
                    println!("\nNobody by {state}; then {by}, {way}");
                    if n == 4 { self.tell("big noactivate"); self.tell("small") }
                    if !front().is_invalid() { println!("RESULT skipped, in front is {}", named(front())); continue }
                    self.tell(&format!("arm {by} {way}"));
                    match by {
                        "nothing" => self.tell("ask"),
                        "escape" => tap(VK_ESCAPE),
                        "hotkey" => tap(VK_F9),
                        _ => { self.go(ON); press(); self.go(OFF) }
                    }
                    let mut seen = vec![];
                    for ms in [30, 170, 400] { wait(ms); seen.push(named(front())) }
                    println!("  then: {}", now());
                    println!("RESULT after {by}, {way}: the game {} (30, 200 and 600 ms after: {})", if front() == self.game { "CAME BACK" } else { "did NOT come back" }, seen.join(" | "));
                    drop(it);
                }
            }
        }
        self.tell("gone");
    }
}
struct Hand { app: Child, game: HWND }
/// What the app said of each late ask, in order.
static LATER: Mutex<Vec<(u32, bool)>> = Mutex::new(vec![]);
impl Hand {
    /// One case: the game in front by a click on it, the hotkey held for `held` ms. None: the app never heard it.
    fn late_one(&mut self, sends: &str, ms: u64, way: &str, held: u64) -> Option<bool> {
        self.go(OFF);
        press();
        if front() != self.game { println!("RESULT skipped, in front is {}", named(front())); return None }
        static CASE: AtomicU32 = AtomicU32::new(0);
        let n = CASE.fetch_add(1, SeqCst);
        let told = || LATER.lock().unwrap().iter().find(|l| l.0 == n).map(|l| l.1);
        self.tell(&format!("late {sends} {ms} {way} {n}"));
        key(VK_CONTROL, true);
        wait(15);
        key(VK_F9, true);
        wait(held);
        key(VK_F9, false);
        key(VK_CONTROL, false);
        let from = Instant::now();
        while told().is_none() && from.elapsed() < Duration::from_millis(2500) { wait(5) }
        wait(60);
        let got = told();
        if got.is_none() { println!("RESULT late: the hotkey wasn't heard, or the ask never ended: {way}, {ms} ms") }
        got
    }
    fn late(&mut self) {
        const AFTER: [u64; 5] = [5, 50, 100, 270, 600];
        let mut ms = 0u32;
        let _ = unsafe { SystemParametersInfoW(SPI_GETFOREGROUNDLOCKTIMEOUT, 0, Some(&mut ms as *mut _ as *mut _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)) };
        println!("the foreground lock timeout: {ms} ms");
        self.tell(&format!("game {}", self.game.0 as isize));
        self.tell("big");
        let mut all = vec![];
        for sends in ["up", "copy"] {
            for (way, what) in WAYS {
                println!("\n{way}: {what}");
                let got: Vec<Option<bool>> = AFTER.iter().map(|ms| self.late_one(sends, *ms, way, 40)).collect();
                all.push((sends, way, got));
            }
        }
        println!("\nThe same with the hotkey still held as it asks");
        for sends in ["up", "copy"] { for way in ["joined", "alone"] { self.late_one(sends, 270, way, 500); } }
        println!("\nLet go, and nothing at all sent by the app");
        for way in ["joined", "alone"] { self.late_one("nothing", 270, way, 40); }
        println!("\nThe front {} ms after the hotkey", AFTER.map(|a| a.to_string()).join(", "));
        for (sends, way, got) in all {
            println!("RESULT table: {sends}, {way}: {}", got.iter().map(|g| match g { Some(true) => "got", Some(false) => "refused", None => "?" }).collect::<Vec<_>>().join(", "));
        }
        self.tell("gone");
        for vk in [VK_F9, VK_CONTROL] { if down(vk) { key(vk, false) } }
    }
    /// One case of `copy`: `hotkey` is what is held with F9, if anything. None: it never came to the ask.
    fn copy_one(&mut self, hotkey: Option<VIRTUAL_KEY>, sends: &str, ms: u64, way: &str, then: &str) -> Option<bool> {
        self.go(OFF);
        press();
        let name = match hotkey { Some(VK_CONTROL) => "Ctrl + F9", Some(_) => "Alt + F9", None => "F9" };
        if front() != self.game { println!("RESULT skipped, in front is {}", named(front())); return None }
        static CASE: AtomicU32 = AtomicU32::new(100_000);
        let n = CASE.fetch_add(1, SeqCst);
        let told = || LATER.lock().unwrap().iter().find(|l| l.0 == n).map(|l| l.1);
        self.tell(&format!("late copy:{sends}:{way}:{then} {ms} {} {n}", name.replace(' ', "")));
        println!("{name}, {ms} ms:");
        if let Some(k) = hotkey { key(k, true); wait(15) }
        key(F9, true);
        wait(40);
        key(F9, false);
        if let Some(k) = hotkey { key(k, false) }
        // The player walks on.
        if sends == "walks" { wait(5); tap(VIRTUAL_KEY(b'W' as u16)) }
        let from = Instant::now();
        while told().is_none() && from.elapsed() < Duration::from_millis(3000) { wait(5) }
        wait(60);
        let got = told();
        if got.is_none() { println!("RESULT copy: the hotkey wasn't heard, or the ask never ended: {name}, {sends}, {way}, {ms} ms") }
        if got == Some(false) && then != "-" {
            ESCAPED.store(false, SeqCst);
            match then { "click" => press(), "escape" => tap(VK_ESCAPE), _ => tap(VIRTUAL_KEY(b'W' as u16)) }
            wait(400);
            println!("RESULT after a refusal of {name}, {}: our window {} | the game heard Escape: {}", match then { "click" => "a click on our window", "escape" => "Escape as a hotkey", _ => "a key let go in the game" }, if owner(front()) == self.app.id() { "GOT the front" } else { "did NOT get it" }, ESCAPED.load(SeqCst));
            self.tell("then");
            if front() != self.game { to_front(self.game); wait(100) }
        }
        got
    }
    fn copy(&mut self) {
        let mut ms = 0u32;
        let _ = unsafe { SystemParametersInfoW(SPI_GETFOREGROUNDLOCKTIMEOUT, 0, Some(&mut ms as *mut _ as *mut _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)) };
        println!("the foreground lock timeout: {ms} ms");
        const KEYS: [(&str, Option<VIRTUAL_KEY>); 3] = [("Ctrl + F9", Some(VK_CONTROL)), ("Alt + F9", Some(VK_LMENU)), ("F9", None)];
        let began = Instant::now();
        self.tell(&format!("game {}", self.game.0 as isize));
        // A click on it is to bring it to the front.
        self.tell("big activate");
        let mut all: Vec<(String, Option<bool>)> = vec![];
        println!("\nHow it is now: the key let go after 40 ms, the app copies");
        for (name, k) in KEYS {
            for ms in [20, 60, 100, 270] { let got = self.copy_one(k, "copy", ms, "joined", "-"); all.push((format!("now, {name}, {ms} ms"), got)) }
            let got = self.copy_one(k, "copy", 100, "alone", "-");
            all.push((format!("now, {name}, 100 ms, not joined"), got));
        }
        println!("\nWhat takes the right away: asked after 100 ms, or once all is sent");
        for (name, k, sends) in [
            ("Ctrl + F9", KEYS[0].1, "c-down"), ("F9", None, "c-down"), ("Ctrl + F9", KEYS[0].1, "unlifted"), ("F9", None, "unlifted"),
            ("Ctrl + F9", KEYS[0].1, "after"), ("Ctrl + F9", KEYS[0].1, "after-apart"), ("F9", None, "after"),
            ("F9", None, "bare-c"), ("F9", None, "only-ctrl"), ("Ctrl + F9", KEYS[0].1, "walks"), ("F9", None, "walks"),
        ] {
            for way in ["joined", "alone"] { let got = self.copy_one(k, sends, 100, way, "-"); all.push((format!("sent {sends}, {name}, {way}"), got)) }
        }
        println!("\nWays around it, after 100 ms");
        let (before, empty) = (text(self.game), unsafe { CountClipboardFormats() } == 0);
        for (way, what) in AROUND.into_iter().skip(2) {
            println!("\n{way}: {what}");
            let copies = way.starts_with("clipboard");
            if copies && before.is_none() && !empty { println!("RESULT copy: {way} left out: what is on the clipboard couldn't be put back"); continue }
            COPIES.store(if copies { 80 } else { 0 }, SeqCst);
            for (name, k) in [KEYS[0], KEYS[2]] {
                for _ in 0..2 {
                    if way == "helper" { self.tell("helper") }
                    let got = self.copy_one(k, "copy", 100, way, "-");
                    all.push((format!("{way}, {name}"), got));
                }
            }
            COPIES.store(0, SeqCst);
        }
        if let Some(t) = before { put(self.game, Some(&t)); } else if empty && open(self.game) { unsafe { let _ = EmptyClipboard(); let _ = CloseClipboard(); } }
        println!("\nAfter a refusal");
        for then in ["click", "escape", "key"] { for (_, k) in [KEYS[0], KEYS[2]] { self.copy_one(k, "copy", 100, "joined", then); } }
        println!("\nIt took {} s", began.elapsed().as_secs());
        for (name, got) in all { println!("RESULT table: {name}: {}", match got { Some(true) => "got", Some(false) => "refused", None => "?" }) }
        self.tell("gone");
        for vk in [F9, C, VK_CONTROL, VK_LMENU] { if down(vk) { key(vk, false) } }
    }
    /// A copy of the game's, while the program that copied last hangs for 4 s: each call by itself.
    fn clipboard(&mut self) {
        let before = text(self.game);
        self.tell("big noactivate");
        for (name, how, hangs) in [
            ("the program that copied last answers, and gave its text", "whole", false),
            ("it hangs, and gave its text", "whole", true),
            ("it answers, and only promised a text", "promise", false),
            ("it hangs, and only promised a text", "promise", true),
        ] {
            println!("\nA copy in the game: {name}");
            self.tell(&format!("copy {how}"));
            if hangs { self.tell("hang 4000") }
            let from = Instant::now();
            let mut by: Vec<String> = vec![];
            let mut ok = unsafe { OpenClipboard(Some(self.game)) }.is_ok();
            while !ok && from.elapsed() < Duration::from_secs(8) {
                let who = holder();
                if !by.contains(&who) { by.push(who) }
                wait(2);
                ok = unsafe { OpenClipboard(Some(self.game)) }.is_ok();
            }
            let opened = from.elapsed().as_millis();
            let from = Instant::now();
            if ok { unsafe { let _ = EmptyClipboard(); let _ = CloseClipboard(); } }
            println!("RESULT {name}: open {} after {opened} ms, held till then by {by:?}; emptied in {} ms", if ok { "" } else { "NEVER" }, from.elapsed().as_millis());
            wait(if hangs { 4500 } else { 300 });
        }
        self.tell("gone");
        if let Some(t) = before { put(self.game, Some(&t)); }
    }
    fn tell(&mut self, line: &str) { let i = self.app.stdin.as_mut().unwrap(); let _ = writeln!(i, "{line}"); let _ = i.flush(); wait(150) }
    fn go(&self, (x, y): (i32, i32)) {
        let (sw, sh) = unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) };
        let at = |v: i32, of: i32| ((v as i64 * 65536 + 32768) / of as i64) as i32;
        mouse(MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE, at(x, sw), at(y, sh));
        wait(100);
    }
    /// Before each case: the game in front, the mouse off the place.
    fn fresh(&mut self, name: &str) {
        self.tell("gone");
        self.go(OFF);
        to_front(self.game);
        wait(400);
        println!("\n{name}\n  before: {}", now());
    }
    /// True: the game got the press.
    fn click(&self, name: &str) -> bool {
        GOT.lock().unwrap().clear();
        LOUD.store(true, SeqCst);
        let from = Instant::now();
        mouse(MOUSEEVENTF_LEFTDOWN, 0, 0);
        for ms in [2, 40] { wait(ms); println!("  {} ms after the press: {}", from.elapsed().as_millis(), now()) }
        mouse(MOUSEEVENTF_LEFTUP, 0, 0);
        for ms in [10, 150] { wait(ms); println!("  {} ms after the press, let go: {}", from.elapsed().as_millis(), now()) }
        LOUD.store(false, SeqCst);
        let got = GOT.lock().unwrap().contains(&"press");
        println!("RESULT {name}: the game {} the front ({}), and {} the click", if front() == self.game { "KEPT" } else { "LOST" }, named(front()), if got { "GOT" } else { "didn't get" });
        got
    }
}
fn main() {
    unsafe { let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2); }
    if std::env::args().nth(1).as_deref() == Some("app") { return app() }
    if std::env::args().nth(1).as_deref() == Some("asks") { return asks(std::env::args().nth(2).and_then(|w| w.parse().ok()).unwrap_or(0)) }
    if std::env::args().nth(1).as_deref() == Some("other") { return other(std::env::args().nth(2).as_deref() == Some("shy")) }
    for real in [w!("Path of Exile"), w!("Path of Exile 2")] {
        if unsafe { FindWindowW(None, real) }.is_ok_and(|h| !h.is_invalid()) { eprintln!("The game is open: close it first."); std::process::exit(2) }
    }
    let (sw, sh) = unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) };
    let game = window(w!("ProbeGame"), Some(game), WINDOW_EX_STYLE(0), (0, 0, sw, sh), None, true, 0x0040_3020);
    let mut app = Command::new(std::env::current_exe().unwrap()).arg("app").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    println!("game: process {}, app: process {}, screen {sw}x{sh}, {} dpi", std::process::id(), app.id(), unsafe { GetDpiForWindow(game) });
    let out = BufReader::new(app.stdout.take().unwrap());
    std::thread::spawn(move || for l in out.lines().map_while(Result::ok) {
        if let Some(got) = l.strip_prefix("late ") { if let Some((n, got)) = got.split_once(' ') { LATER.lock().unwrap().push((n.parse().unwrap_or(u32::MAX), got == "got")) } } else if l.starts_with("RESULT late") || l.starts_with("RESULT copy") { println!("{l}") } else { println!("  {l}") }
    });
    let mut h = Hand { app, game };
    if std::env::args().nth(1).as_deref() == Some("clipboard") { h.clipboard(); let _ = h.app.kill(); return }
    if std::env::args().nth(1).as_deref() == Some("copy") { h.copy(); let _ = h.app.kill(); return }
    if std::env::args().nth(1).as_deref() == Some("late") { h.late(); let _ = h.app.kill(); return }
    if std::env::args().nth(1).as_deref() == Some("nobody") { h.nobody(); let _ = h.app.kill(); return }

    for (name, big) in [("A. as the app is now: MA_NOACTIVATE", "big"), ("B. the same with WS_EX_NOACTIVATE", "big noactivate"), ("Control: MA_ACTIVATE, has to lose it", "big activate")] {
        h.fresh(name);
        h.tell(big);
        h.go(ON);
        h.tell("through off");
        h.click(name);
    }
    h.fresh("C. the small window hands it on, the big one lets every click through");
    h.tell("big");
    h.tell("small");
    h.go(ON);
    h.click("C. on the place");
    h.tell("keys");
    wait(300);
    println!("RESULT C. then asked to the front for a box: {}", named(front()));
    to_front(h.game);
    wait(300);
    h.go(OFF);
    h.click("C. off the place");

    h.fresh("D. the same with the big window's thread hung for 3 s");
    h.tell("big");
    h.tell("small");
    h.go(ON);
    h.tell("hang 3000");
    h.click("D. hung, on the place");
    h.go(OFF);
    h.click("D. hung, off the place");
    wait(3000);

    h.fresh("E. as the app is now, hung with the mouse on the place, then alpha 0");
    h.tell("big");
    h.go(ON);
    h.tell("through off");
    h.tell("hang 3000");
    h.go(OFF);
    h.tell("through on");
    h.click("E. hung, off the place, still taking clicks");
    h.tell("alpha 0");
    h.click("E. hung, off the place, alpha 0");
    wait(3000);

    // What takes a hung window's clicks away, asked by another thread? 
    for (name, word) in [("F. hung, cloaked by another thread", "cloak on"), ("G. hung, asked to hide without waiting", "hide")] {
        h.fresh(name);
        h.tell("big");
        h.go(OFF);
        h.tell("through off");
        h.tell("hang 4000");
        h.click(&format!("{name}: before it"));
        h.tell(word);
        h.click(&format!("{name}: after it"));
        wait(1000);
        h.click(&format!("{name}: a second later"));
        wait(3500);
        if word == "hide" { continue }
        h.tell("cloak off");
        h.click("F. it answers and is back: it has to take the click");
    }
    h.tell("gone");
    let _ = h.app.kill();
}
