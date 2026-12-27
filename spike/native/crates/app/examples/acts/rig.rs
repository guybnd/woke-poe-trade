//! What every part uses: the stand-in windows, the keys and the mouse, what each of them got, and [`Try`], one start of the app.
use super::*;

pub const TEXT: u32 = 13;
pub const PICTURE: u32 = 8;
/// What the stand-in got, in order; and the keys it saw go down but not up.
pub static GOT: Mutex<Vec<String>> = Mutex::new(vec![]);
pub static DOWN: Mutex<BTreeSet<u16>> = Mutex::new(BTreeSet::new());
/// Those of them that were up when it got the keyboard back. A key held as the overlay opens comes up in the overlay, and
/// Windows tells no program of that: one that wants to know looks at the keys again. Only what was pressed on the
/// keyboard: a key this app sent has to come up in the game.
pub static GONE: Mutex<BTreeSet<u16>> = Mutex::new(BTreeSet::new());
/// What the app marks its own keys with: `OURS` in platform.rs.
pub const THEIR_MARK: usize = 0x574F_4B45;
pub static SENT: Mutex<BTreeSet<u16>> = Mutex::new(BTreeSet::new());
/// The same of the other program's window.
pub static OTHER: Mutex<Vec<String>> = Mutex::new(vec![]);
pub static ITEM: Mutex<String> = Mutex::new(String::new());
/// A window of the test stops for so many ms.
pub const HANG: u32 = WM_APP + 1;
/// 1: this key is down by the window's own record, which is what a game goes by that asks at each picture.
pub const ASKS: u32 = WM_APP + 2;
/// The game heard Ctrl come up, and it wasn't the app's.
pub static CTRL_ENDS: AtomicU32 = AtomicU32::new(0);
/// How long the stand-in takes to copy it, in ms.
pub static LAG: AtomicU64 = AtomicU64::new(0);
/// How long after the C it looks which keys are down, in ms, as a game may that does so once a picture. Below 0: it goes
/// by what was down as the C was sent.
pub static LOOKS: AtomicI64 = AtomicI64::new(-1);
/// It reads one message in so many ms, as a game does that looks once a picture. And how long it takes over no longer being in front.
pub static READS: AtomicU64 = AtomicU64::new(0);
pub static LEAVES: AtomicU64 = AtomicU64::new(0);
pub static SAID: Mutex<Vec<String>> = Mutex::new(vec![]);
/// What the app last said keeps its window over the game.
pub static HOLDS: Mutex<String> = Mutex::new(String::new());
/// And what its dock shows there.
pub static DOCK: Mutex<String> = Mutex::new(String::new());
pub fn holds() -> String { format!("{}; {}", HOLDS.lock().unwrap(), DOCK.lock().unwrap()) }

/// Who had the clipboard open when the stand-in couldn't copy.
pub static HELD: Mutex<Vec<String>> = Mutex::new(vec![]);
/// Who has the clipboard open: the program's file name alone, for its folder may hold the player's name.
pub fn clipboard_holder() -> String {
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
pub fn open(h: HWND) -> bool { (0..100).any(|_| { let ok = unsafe { OpenClipboard(Some(h)) }.is_ok(); if !ok { wait(1) } ok }) }
pub fn read(h: HWND, format: u32) -> Option<Vec<u8>> {
    if !open(h) { return None }
    unsafe {
        let out = GetClipboardData(format).ok().map(|d| { let g = HGLOBAL(d.0); let v = std::slice::from_raw_parts(GlobalLock(g) as *const u8, GlobalSize(g)).to_vec(); let _ = GlobalUnlock(g); v });
        let _ = CloseClipboard();
        out
    }
}
pub fn text(h: HWND) -> String {
    let w: Vec<u16> = read(h, TEXT).unwrap_or_default().as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).take_while(|c| *c != 0).collect();
    String::from_utf16_lossy(&w)
}
pub fn put(h: HWND, format: u32, bytes: &[u8]) {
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
pub fn put_text(h: HWND, t: &str) { put(h, TEXT, &t.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect::<Vec<_>>()) }

pub fn name(vk: u16) -> String {
    match VIRTUAL_KEY(vk) { VK_CONTROL => "Ctrl".into(), VK_SHIFT => "Shift".into(), VK_MENU => "Alt".into(), VK_RETURN => "Enter".into(), VK_ESCAPE => "Esc".into(), VK_UP => "Up".into(), VK_SPACE => "Space".into(),
        // The letters' own numbers are the capitals'; the small ones' are other keys: F5 is 't'.
        VIRTUAL_KEY(f @ 0x70..=0x87) => format!("F{}", f - 0x6F),
        _ => char::from_u32(vk as u32).filter(|c| c.is_ascii_uppercase() || c.is_ascii_digit()).map_or(format!("key{vk}"), |c| c.to_string()) }
}
pub unsafe extern "system" fn seen(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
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
pub fn window(title: &str, at: (i32, i32, i32, i32), game: bool) -> HWND { window_as(title, at, if game { "WokeActsGame" } else { "WokeActsOther" }) }
pub fn window_as(title: &str, at: (i32, i32, i32, i32), class: &str) -> HWND {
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

pub fn wait(ms: u64) { std::thread::sleep(Duration::from_millis(ms)) }
pub fn keys(list: &[(VIRTUAL_KEY, bool)]) {
    let list: Vec<INPUT> = list.iter().map(|(k, down)| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT {
        wVk: *k, wScan: unsafe { MapVirtualKeyW(k.0 as u32, MAPVK_VK_TO_VSC) } as u16, dwFlags: if *down { Default::default() } else { KEYEVENTF_KEYUP }, ..Default::default()
    } } }).collect();
    unsafe { SendInput(&list, size_of::<INPUT>() as i32) };
}
pub fn combo(list: &[VIRTUAL_KEY]) {
    keys(&list.iter().map(|k| (*k, true)).collect::<Vec<_>>());
    wait(40);
    keys(&list.iter().rev().map(|k| (*k, false)).collect::<Vec<_>>());
}
pub fn letter(c: char) -> VIRTUAL_KEY { VIRTUAL_KEY(c as u16) }
pub fn mouse(flags: MOUSE_EVENT_FLAGS, dx: i32, dy: i32, data: u32) {
    let one = INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: MOUSEINPUT { dx, dy, mouseData: data, dwFlags: flags, ..Default::default() } } };
    unsafe { SendInput(&[one], size_of::<INPUT>() as i32) };
}
/// By an event, as a hand does: SetCursorPos never reaches a mouse hook.
pub fn go((x, y): (i32, i32)) {
    let (sw, sh) = screen();
    let at = |v: i32, of: i32| ((v as i64 * 65536 + 32768) / of as i64) as i32;
    mouse(MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE, at(x, sw), at(y, sh), 0);
    wait(120);
}
pub fn button(down: bool) { mouse(if down { MOUSEEVENTF_LEFTDOWN } else { MOUSEEVENTF_LEFTUP }, 0, 0, 0); wait(60) }
pub fn click() { button(true); button(false); wait(100) }
pub fn screen() -> (i32, i32) { unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) } }
pub fn front() -> HWND { unsafe { GetForegroundWindow() } }
/// Who has the front, for the log.
pub fn who() -> String {
    let h = front();
    if h.is_invalid() { return "nobody".into() }
    let mut b = [0u16; 128];
    let n = unsafe { GetClassNameW(h, &mut b) }.max(0) as usize;
    format!("{} {:#x} of process {}", String::from_utf16_lossy(&b[..n]), h.0 as isize, owner(h))
}
pub fn owner(h: HWND) -> u32 { let mut pid = 0; unsafe { GetWindowThreadProcessId(h, Some(&mut pid)) }; pid }
pub fn to_front(h: HWND) {
    unsafe {
        let (me, fg) = (GetCurrentThreadId(), GetWindowThreadProcessId(front(), None));
        let on = AttachThreadInput(me, fg, true).as_bool();
        let _ = SetForegroundWindow(h);
        if on { let _ = AttachThreadInput(me, fg, false); }
    }
}
/// Windows leaves it off the screen though it is shown: so the app takes a window that hangs out of the way.
pub fn cloaked(h: HWND) -> bool {
    use windows::Win32::Graphics::Dwm::*;
    let mut on = 0u32;
    let _ = unsafe { DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut on as *mut _ as *mut _, 4) };
    on != 0
}
/// A window of the app's as big as the screen, on it now.
/// For run.mjs --game-moves: the stand-in draws at every frame, as a real game does, so that neither the screen nor
/// the graphics card rests. Along its top edge alone, by a thread of its own: its keys are as slow as ever.
pub fn moves(game: HWND) {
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
pub fn overlay_shows(pid: u32) -> bool {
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
pub fn cpu(pid: u32) -> Duration {
    unsafe {
        let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return Duration::ZERO };
        let (mut a, mut b, mut k, mut u) = Default::default();
        let _ = GetProcessTimes(p, &mut a, &mut b, &mut k, &mut u);
        let _ = CloseHandle(p);
        let n = |f: FILETIME| ((f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64) * 100;
        Duration::from_nanos(n(k) + n(u))
    }
}
pub struct Kill(pub Child);
impl Drop for Kill { fn drop(&mut self) { let _ = self.0.kill(); } }

pub struct Try { pub game: HWND, pub app: Kill, pub pid: u32, pub fine: bool }
impl Try {
    pub fn tell_now(&mut self, line: &str) { let i = self.app.0.stdin.as_mut().unwrap(); let _ = writeln!(i, "{line}"); let _ = i.flush(); }
    pub fn tell(&mut self, line: &str) { let i = self.app.0.stdin.as_mut().unwrap(); let _ = writeln!(i, "{line}"); let _ = i.flush(); wait(150) }
    pub fn say(&mut self, what: &str, ok: bool, saw: impl std::fmt::Display) { self.fine &= ok; println!("{} {what}: {saw}", if ok { "PASS" } else { "FAIL" }) }
    pub fn playing(&self) -> bool { front() == self.game }
    pub fn ours(&self) -> bool { owner(front()) == self.pid }
    /// Back to where each check starts: the game in front, nothing held, nothing heard.
    pub fn fresh(&mut self) {
        for vk in [VK_CONTROL, VK_SHIFT, VK_MENU, letter('W')] { if unsafe { GetAsyncKeyState(vk.0 as i32) } < 0 { keys(&[(vk, false)]) } }
        go((900, 700));
        if !self.playing() { to_front(self.game); wait(400) }
        for keys in [&DOWN, &GONE, &SENT] { keys.lock().unwrap().clear() }
        got();
        said();
        OTHER.lock().unwrap().clear();
    }
    /// Everything put away for the next part. Or why that isn't so.
    pub fn rest(&mut self) -> Result<(), String> {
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
    pub fn free(&self, normal: &BTreeSet<u16>) -> Result<(), String> {
        let (down, gone) = (DOWN.lock().unwrap().clone(), GONE.lock().unwrap().clone());
        let names = |l: &BTreeSet<u16>| l.iter().map(|k| name(*k)).collect::<Vec<_>>();
        let real: Vec<String> = (0x08u16..0xFF).filter(|k| unsafe { GetAsyncKeyState(*k as i32) } < 0).map(name).collect();
        let own: BTreeSet<u16> = down.iter().copied().filter(|k| unsafe { SendMessageW(self.game, ASKS, Some(WPARAM(*k as usize)), None) }.0 != 0).collect();
        if down.is_subset(normal) && down.is_subset(&gone) && real.is_empty() { Ok(()) } else { Err(format!("stuck: the game thinks {:?}, Windows says {real:?}; asked now, the game's own record says {:?}, and it heard last {:?}", names(&down), names(&own), GOT.lock().unwrap())) }
    }
    /// The same for a key that was still held as the game came back, whose end no window heard: asked again now, with the
    /// game in front. Up by its own record, which is what a game reads, it isn't stuck.
    pub fn free_by_now(&self, normal: &BTreeSet<u16>) -> Result<(), String> {
        self.free(normal).or_else(|e| {
            let down = DOWN.lock().unwrap().clone();
            let held: Vec<String> = (0x08u16..0xFF).filter(|k| unsafe { SendMessageW(self.game, ASKS, Some(WPARAM(*k as usize)), None).0 != 0 || GetAsyncKeyState(*k as i32) < 0 }).map(name).collect();
            if self.playing() && down.is_subset(normal) && held.is_empty() { Ok(()) } else { Err(format!("{e}; of all keys its record or Windows has down {held:?}, in front {}", who())) }
        })
    }
    /// Keys the game thinks are held, and keys Windows does.
    pub fn stuck(&mut self, what: &str) {
        let game: Vec<String> = DOWN.lock().unwrap().iter().map(|k| name(*k)).collect();
        let real: Vec<String> = (0x08u16..0xFF).filter(|k| unsafe { GetAsyncKeyState(*k as i32) } < 0).map(name).collect();
        self.say(&format!("no key stuck after {what}"), game.is_empty() && real.is_empty(), format!("the game thinks {game:?}, Windows says {real:?}"));
    }
    /// The same after the overlay was opened by its key and shut by nobody's: that key may have come up in the overlay. `normal`: that
    /// key, see the control in `hung_alone`. A hang may leave no more than that, and none that a look at the keys doesn't clear.
    pub fn stuck_but(&mut self, what: &str, normal: &BTreeSet<u16>) {
        let (down, gone) = (DOWN.lock().unwrap().clone(), GONE.lock().unwrap().clone());
        let names = |l: &BTreeSet<u16>| l.iter().map(|k| name(*k)).collect::<Vec<_>>();
        let real: Vec<String> = (0x08u16..0xFF).filter(|k| unsafe { GetAsyncKeyState(*k as i32) } < 0).map(name).collect();
        self.say(&format!("no key stuck after {what}"), down.is_subset(normal) && down.is_subset(&gone) && real.is_empty(),
            format!("the game was told of no end of {:?}, and may be of {:?}, as with an overlay that doesn't hang; up as it got the keyboard back: {:?}; Windows says {real:?}", names(&down), names(normal), names(&gone)));
    }
}
pub fn got() -> Vec<String> { std::mem::take(&mut *GOT.lock().unwrap()) }
pub fn said() -> Vec<String> { std::mem::take(&mut *SAID.lock().unwrap()) }
pub fn has(l: &[String], what: &str) -> bool { l.iter().any(|s| s == what) }
pub fn pastes(l: &[String]) -> usize { l.iter().filter(|s| s.starts_with("paste[")).count() }
/// The keys that went down, as one line.
pub fn line(l: &[String]) -> String { l.iter().filter(|s| s.starts_with(['+', 'p'])).map(|s| s.trim_start_matches('+')).collect::<Vec<_>>().join(" ") }

pub const TAKES: (i32, i32) = (200, 250);
pub const TOLD: (i32, i32) = (200, 400);
pub const BOX: (i32, i32) = (200, 550);
pub const OFF: (i32, i32) = (900, 700);

/// `ACTS_ALL=1`: also what can wait, see "Later" in tools/stand-in.md.
pub fn all() -> bool { std::env::var_os("ACTS_ALL").is_some() }

pub const RESCUE: [VIRTUAL_KEY; 4] = [VK_CONTROL, VK_SHIFT, VK_MENU, VK_SPACE];
/// Until the game has the front: after how many ms.
pub fn back_in(t: &Try, ms: u64) -> Option<u128> {
    let from = Instant::now();
    while !t.playing() && from.elapsed() < Duration::from_millis(ms) { wait(10) }
    t.playing().then(|| from.elapsed().as_millis())
}
/// As a player does, by its own key: only then does Windows let it have the front.
pub fn by_its_key(t: &mut Try, what: &str) -> bool {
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
pub fn game_has_all(t: &mut Try, what: &str) {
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
pub fn quiet_again(t: &mut Try, what: &str, ms: u64) { quiet_but(t, what, ms, None) }
/// `normal`: see `Try::stuck_but`.
pub fn quiet_but(t: &mut Try, what: &str, ms: u64, normal: Option<&BTreeSet<u16>>) {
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
pub fn checks(t: &mut Try, what: &str) {
    let from = Instant::now();
    let mut s = vec![];
    while from.elapsed() < Duration::from_millis(1500) && !(t.ours() && s.iter().any(|l: &String| l.starts_with("check: copied"))) { s.extend(said()); wait(10) }
    // Windows may leave the keyboard with the game after a copy: `usable` is about that.
    let (ours, shows) = (t.ours() || t.playing(), overlay_shows(t.pid));
    t.say(what, ours && shows && s.iter().any(|l| l.starts_with("check: copied")), format!("{s:?}, on screen: {shows}, in front {}", who()));
}
/// The next check opens as ever.
pub fn works_again(t: &mut Try, what: &str) {
    t.fresh();
    combo(&[VK_CONTROL, letter('D')]);
    checks(t, &format!("{what}: the next check key opens the check"));
    combo(&RESCUE);
    let took = back_in(t, 1500);
    t.say(&format!("{what}: and the rescue key shuts it"), took.is_some(), format!("{took:?} ms, in front {}", who()));
    wait(300);
}
pub fn is_open(t: &mut Try) -> bool { state(t).contains("active=true") }

/// The middle of the check's name, from its last "overlay where".
pub fn on_check(all: &[String]) -> Option<(i32, i32)> { on_part(all, "name") }
pub fn on_part(all: &[String], part: &str) -> Option<(i32, i32)> {
    let v: serde_json::Value = all.iter().rev().find_map(|l| serde_json::from_str(l.strip_prefix("overlay where ")?).ok())?;
    let at = v["areas"].as_array()?.iter().find(|a| a[0] == part)?[1].as_array()?.iter().filter_map(|n| n.as_f64()).collect::<Vec<_>>();
    (at.len() == 4).then(|| ((at[0] + at[2] / 2.) as i32, (at[1] + at[3] / 2.) as i32))
}
/// Its thread may be a moment at something else, on a busy PC: a second is no hang.
pub fn state(t: &mut Try) -> String {
    said();
    t.tell("state");
    let from = Instant::now();
    loop {
        if let Some(l) = said().into_iter().find(|l| l.contains("did state: ")) { return l }
        if from.elapsed() > Duration::from_millis(1000) { return "no word from the app".into() }
        wait(10)
    }
}
pub fn all_shut(s: &str) -> bool { s.contains("open=false active=false") }
pub fn front_is(h: HWND) -> bool { front() == h }
