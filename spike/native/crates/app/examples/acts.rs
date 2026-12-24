//! Tries the game's own actions, the dock's places and Alt on a real PC, with a
//! window that stands in for the game and one for another program.
//!
//! `acts <title> <items folder> -- <woke-app.exe> --log --offline --title <title> --rig --key "item-check.hotkey=Alt + I"`
//!
//! A line for each check: PASS or FAIL, and what was seen. NOTE is for a person
//! to judge. It ends with an error when one failed.
//! It takes the keyboard, the mouse and the clipboard for about two minutes:
//! only for a PC nobody is using, and never with the game open.
use std::collections::BTreeSet;
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};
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
/// The same of the other program's window.
static OTHER: Mutex<Vec<String>> = Mutex::new(vec![]);
static ITEM: Mutex<String> = Mutex::new(String::new());
static SAID: Mutex<Vec<String>> = Mutex::new(vec![]);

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
    if !open(h) { return println!("NOTE the clipboard was busy") }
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
        _ => char::from_u32(vk as u32).filter(|c| c.is_ascii_alphanumeric()).map_or(format!("key{vk}"), |c| c.to_string()) }
}
unsafe extern "system" fn seen(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let game = unsafe { GetWindowLongPtrW(h, GWL_USERDATA) } == 1;
    let got = |s: String| if game { GOT.lock().unwrap().push(s) } else { OTHER.lock().unwrap().push(s) };
    let vk = wp.0 as u16;
    match m {
        WM_KEYDOWN | WM_SYSKEYDOWN => {
            if game { DOWN.lock().unwrap().insert(vk); }
            let again = lp.0 & (1 << 30) != 0;
            got(format!("{}{}", if again { "again " } else { "+" }, name(vk)));
            if unsafe { GetKeyState(VK_CONTROL.0 as i32) } < 0 && !again {
                if vk == b'V' as u16 { got(format!("paste[{}]", text(h))) }
                if vk == b'C' as u16 { let item = ITEM.lock().unwrap().clone(); if game && !item.is_empty() { put_text(h, &item) } }
            }
        }
        WM_KEYUP | WM_SYSKEYUP => { if game { DOWN.lock().unwrap().remove(&vk); } got(format!("-{}", name(vk))) }
        WM_LBUTTONDOWN => got("press".into()),
        WM_LBUTTONUP => got("let go".into()),
        _ => return unsafe { DefWindowProcW(h, m, wp, lp) },
    }
    LRESULT(0)
}
fn window(title: &str, at: (i32, i32, i32, i32), game: bool) -> HWND {
    let (tx, rx) = mpsc::channel();
    let wide: Vec<u16> = title.encode_utf16().chain([0]).collect();
    std::thread::spawn(move || unsafe {
        let class = if game { w!("WokeActsGame") } else { w!("WokeActsOther") };
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(seen), lpszClassName: class, hbrBackground: windows::Win32::Graphics::Gdi::CreateSolidBrush(COLORREF(if game { 0x0040_3020 } else { 0x0080_8080 })), hCursor: LoadCursorW(None, IDC_ARROW).unwrap(), ..Default::default() });
        let h = CreateWindowExW(Default::default(), class, PCWSTR(wide.as_ptr()), WS_POPUP | WS_VISIBLE, at.0, at.1, at.2, at.3, None, None, None, None).unwrap();
        SetWindowLongPtrW(h, GWL_USERDATA, game as isize);
        tx.send(h.0 as isize).unwrap();
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() { DispatchMessageW(&m); }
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
fn owner(h: HWND) -> u32 { let mut pid = 0; unsafe { GetWindowThreadProcessId(h, Some(&mut pid)) }; pid }
fn to_front(h: HWND) {
    unsafe {
        let (me, fg) = (GetCurrentThreadId(), GetWindowThreadProcessId(front(), None));
        let on = AttachThreadInput(me, fg, true).as_bool();
        let _ = SetForegroundWindow(h);
        if on { let _ = AttachThreadInput(me, fg, false); }
    }
}
/// A window of the app's as big as the screen, on it now.
fn overlay_shows(pid: u32) -> bool {
    struct Look { pid: u32, found: bool }
    unsafe extern "system" fn one(h: HWND, l: LPARAM) -> BOOL {
        let look = unsafe { &mut *(l.0 as *mut Look) };
        let mut r = RECT::default();
        unsafe { if owner(h) == look.pid && IsWindowVisible(h).as_bool() && GetWindowRect(h, &mut r).is_ok() && r.right - r.left >= screen().0 { look.found = true } }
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
    fn tell(&mut self, line: &str) { let i = self.app.0.stdin.as_mut().unwrap(); let _ = writeln!(i, "{line}"); let _ = i.flush(); wait(150) }
    fn say(&mut self, what: &str, ok: bool, saw: impl std::fmt::Display) { self.fine &= ok; println!("{} {what}: {saw}", if ok { "PASS" } else { "FAIL" }) }
    fn playing(&self) -> bool { front() == self.game }
    fn ours(&self) -> bool { owner(front()) == self.pid }
    /// Back to where each check starts: the game in front, nothing held, nothing heard.
    fn fresh(&mut self) {
        for vk in [VK_CONTROL, VK_SHIFT, VK_MENU, letter('W')] { if unsafe { GetAsyncKeyState(vk.0 as i32) } < 0 { keys(&[(vk, false)]) } }
        go((900, 700));
        if !self.playing() { to_front(self.game); wait(400) }
        DOWN.lock().unwrap().clear();
        got();
        said();
        OTHER.lock().unwrap().clear();
    }
    /// Keys the game thinks are held, and keys Windows does.
    fn stuck(&mut self, what: &str) {
        let game: Vec<String> = DOWN.lock().unwrap().iter().map(|k| name(*k)).collect();
        let real: Vec<String> = (0x08u16..0xFF).filter(|k| unsafe { GetAsyncKeyState(*k as i32) } < 0).map(name).collect();
        self.say(&format!("no key stuck after {what}"), game.is_empty() && real.is_empty(), format!("the game thinks {game:?}, Windows says {real:?}"));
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
    t.say("OPEN QUESTION 1a: a click on a place reaches our window, and the game keeps the keyboard", has(&s, "rig click 1") && t.playing() && !has(&g, "press"), format!("app {s:?}, game {g:?}, game in front {}", t.playing()));
    t.fresh();
    go(BOX);
    click();
    wait(500);
    let s = said();
    t.say("OPEN QUESTION 1b: our window comes to the front after such a click", t.ours() && !has(&s, "rig lost"), format!("{s:?}, ours in front {}", t.ours()));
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
    wait(1200);
    let at = Instant::now();
    button(true);
    button(false);
    wait(100);
    let g = got();
    t.say("OPEN QUESTION 2: with our window hung, a click off every place reaches the game", has(&g, "press"), format!("{g:?}, {} ms into the click", at.elapsed().as_millis()));
    wait(4000);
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
    go(TAKES);
    button(true);
    go(OFF);
    button(false);
    let g = got();
    t.say("a press begun on a place and let go outside never reaches the game", !has(&g, "press") && !has(&g, "let go"), format!("{g:?}"));
    wait(150);
    click();
    let g = got();
    t.say("the next click there is the game's again", has(&g, "press"), format!("{g:?}"));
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

fn alt(t: &mut Try) {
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
    keys(&[(VK_CONTROL, true), (VK_MENU, true)]);
    wait(600);
    let shows = overlay_shows(t.pid);
    keys(&[(VK_MENU, false), (VK_CONTROL, false)]);
    t.say("Ctrl and Alt together hide nothing", shows, "");
    t.fresh();
    keys(&[(VK_MENU, true)]);
    wait(600);
    let other = front();
    to_front(HWND(unsafe { GetShellWindow() }.0));
    wait(300);
    keys(&[(VK_MENU, false)]);
    wait(100);
    to_front(other);
    wait(500);
    let s = said();
    t.say("Alt let go in another program doesn't leave it hidden", overlay_shows(t.pid), format!("{s:?}"));
    t.stuck("Alt");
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
    let typed = o.iter().filter(|k| !k.contains("key116")).count();
    t.say("another program in front: nothing is typed anywhere, and the page is told", g.is_empty() && typed == 0 && front() == other && has(&s, "rig dropped hello"), format!("game {g:?}, other {o:?}, app {s:?}"));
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

fn back(t: &mut Try, item: &std::path::Path) {
    let side = || { mouse(MOUSEEVENTF_XDOWN, 0, 0, 1); wait(40); mouse(MOUSEEVENTF_XUP, 0, 0, 1); wait(400) };
    t.fresh();
    t.tell("areas off");
    t.tell("hide");
    let s = said();
    t.say("hide all keeps its note on screen in the game", overlay_shows(t.pid) && t.playing() && s.iter().any(|l| l.contains("hidden=true")), format!("{s:?}"));
    t.tell("hide");
    wait(200);
    t.say("and nothing once it's pressed again", !overlay_shows(t.pid), "");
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

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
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
    let mut app = Kill(Command::new(&a[cut + 1]).args(&a[cut + 2..]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().expect("app"));
    let pid = app.0.id();
    let out = BufReader::new(app.0.stdout.take().unwrap());
    std::thread::spawn(move || for l in out.lines().map_while(Result::ok) { println!("  app: {l}"); SAID.lock().unwrap().push(l) });
    let from = Instant::now();
    while !SAID.lock().unwrap().iter().any(|l| l == "ready") { if from.elapsed() > Duration::from_secs(90) { eprintln!("The app never said it's ready."); drop(app); std::process::exit(2) } wait(100) }
    // Its first unseen drawings, and the note that it's ready.
    wait(8000);
    let mut t = Try { game, app, pid, fine: true };
    t.fresh();
    if !t.playing() { println!("FAIL the stand-in doesn't come to the front: is somebody using the PC?"); t.fine = false } else {
        places(&mut t, other);
        alt(&mut t);
        typing(&mut t, other);
        items(&mut t, &files);
        back(&mut t, &files[0]);
    }
    t.fresh();
    let fine = t.fine;
    drop(t);
    println!("{}", if fine { "ALL PASS" } else { "SOME FAILED" });
    std::process::exit(if fine { 0 } else { 1 });
}
