//! Who has the front before and after a click on a window like ours? No app
//! needed: this is the game (a full screen window) and the hand, and it starts
//! itself once more as the app, so the two are different programs as in play.
//!
//! `front.exe` runs for about 20 s and prints. It takes the mouse and the front
//! meanwhile. Each case has one line that starts with RESULT.
//!
//! `front.exe nobody` does the other half instead, for about two minutes: which
//! ways leave the front to nobody, and what brings the game back from there?
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering::SeqCst};
use std::sync::{Mutex, mpsc};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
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
        println!("app: raw input {raw:?}, hotkey F9 {hot:?}");
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            match m.message {
                WM_HOTKEY => back("hotkey"),
                WM_BACK => back("nothing"),
                WM_INPUT => {
                    let mut r = RAWINPUT::default();
                    let mut n = size_of::<RAWINPUT>() as u32;
                    GetRawInputData(HRAWINPUT(m.lParam.0 as *mut _), RID_INPUT, Some(&mut r as *mut _ as *mut _), &mut n, size_of::<RAWINPUTHEADER>() as u32);
                    if r.header.dwType == RIM_TYPEKEYBOARD.0 && r.data.keyboard.VKey == VK_ESCAPE.0 && r.data.keyboard.Message == WM_KEYDOWN { back("escape") }
                }
                _ => {}
            }
            DispatchMessageW(&m);
        }
    }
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
            // What the app does for a box to type in.
            "keys" => to_front(hwnd(BIG.load(SeqCst))),
            "game" => { GAME.store(rest[0].parse().unwrap(), SeqCst); std::thread::spawn(platform); }
            "arm" => *ARMED.lock().unwrap() = Some((rest[0].into(), rest[1].into())),
            "ask" => unsafe { let _ = PostMessageW(Some(hwnd(PLATFORM.load(SeqCst))), WM_BACK, WPARAM(0), LPARAM(0)); },
            "gone" => for w in [&BIG, &SMALL] { let h = w.swap(0, SeqCst); if h != 0 { unsafe { let _ = ShowWindowAsync(hwnd(h), SW_HIDE); } } },
            _ => {}
        }
        println!("did {line}");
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
unsafe extern "system" fn game(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if let Some(n) = message(m) && LOUD.load(SeqCst) { println!("  game: {n} ({:#x})", w.0); GOT.lock().unwrap().push(n) }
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
impl Hand {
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
    if std::env::args().nth(1).as_deref() == Some("other") { return other(std::env::args().nth(2).as_deref() == Some("shy")) }
    for real in [w!("Path of Exile"), w!("Path of Exile 2")] {
        if unsafe { FindWindowW(None, real) }.is_ok_and(|h| !h.is_invalid()) { eprintln!("The game is open: close it first."); std::process::exit(2) }
    }
    let (sw, sh) = unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) };
    let game = window(w!("ProbeGame"), Some(game), WINDOW_EX_STYLE(0), (0, 0, sw, sh), None, true, 0x0040_3020);
    let mut app = Command::new(std::env::current_exe().unwrap()).arg("app").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    println!("game: process {}, app: process {}, screen {sw}x{sh}, {} dpi", std::process::id(), app.id(), unsafe { GetDpiForWindow(game) });
    let out = BufReader::new(app.stdout.take().unwrap());
    std::thread::spawn(move || for l in out.lines().map_while(Result::ok) { println!("  {l}") });
    let mut h = Hand { app, game };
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
    h.tell("gone");
    let _ = h.app.kill();
}
