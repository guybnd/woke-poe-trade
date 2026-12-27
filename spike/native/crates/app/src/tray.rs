//! The icon by the clock: whether the game was found, and the way to the
//! settings, the setup and out, as today's app has it. Its window and menu are
//! on a thread of their own; what is picked goes to the overlay as a `Word`.
use crate::host::Word;
use crate::paths;
use futures::channel::mpsc::UnboundedSender;
use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::Mutex;
use windows::Win32::Foundation::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PCWSTR, w};

/// What the overlay tells the icon.
#[derive(Clone, Default, PartialEq)]
pub struct Now { /** A game's window was found. */ pub found: bool, /** What opens the overlay, "Shift + Space". */ pub key: String, /** The picture the player picked. */ pub icon: String }
#[derive(Default)]
struct Shared { now: Now, window: isize, /** Notes to show, title and words. */ notes: Vec<(String, String)> }
static SHARED: Mutex<Shared> = Mutex::new(Shared { now: Now { found: false, key: String::new(), icon: String::new() }, window: 0, notes: vec![] });
fn shared() -> std::sync::MutexGuard<'static, Shared> { SHARED.lock().unwrap_or_else(|e| e.into_inner()) }

const CLICKED: u32 = WM_APP + 1;
const CHANGED: u32 = WM_APP + 2;
const END: u32 = WM_APP + 3;
const NOTES: u32 = WM_APP + 4;
/// From a second copy, before it ends.
const AGAIN: u32 = WM_APP + 5;
/// The key every player starts with (settings' default).
pub const FIRST_KEY: &str = "Shift + Space";

thread_local! {
    static TELL: RefCell<Option<UnboundedSender<Word>>> = const { RefCell::new(None) };
    /// Explorer started again: it asks for every icon anew.
    static BORN: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

pub fn start(tell: UnboundedSender<Word>) {
    let _ = std::thread::Builder::new().name("tray".into()).stack_size(256 << 10).spawn(move || {
        TELL.with(|t| *t.borrow_mut() = Some(tell));
        // SAFETY: a window of this thread's own, and plain calls on it.
        unsafe {
            let Ok(module) = GetModuleHandleW(None) else { return };
            BORN.set(RegisterWindowMessageW(w!("TaskbarCreated")));
            RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc), hInstance: module.into(), lpszClassName: w!("woke-tray"), ..Default::default() });
            let Ok(window) = CreateWindowExW(Default::default(), w!("woke-tray"), w!("Woke PoE Trade"), WS_POPUP, 0, 0, 0, 0, None, None, Some(module.into()), None) else { return };
            shared().window = window.0 as isize;
            // A second copy may tell this one that runs as admin.
            let _ = ChangeWindowMessageFilterEx(window, AGAIN, MSGFLT_ALLOW, None);
            // Nor may Explorer, when it starts again.
            if BORN.get() != 0 { let _ = ChangeWindowMessageFilterEx(window, BORN.get(), MSGFLT_ALLOW, None); }
            show(window, NIM_ADD);
            notes(window);
            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).0 > 0 { DispatchMessageW(&msg); }
        }
    });
}
fn post(what: u32) {
    let window = shared().window;
    if window != 0 { unsafe { let _ = PostMessageW(Some(HWND(window as _)), what, WPARAM(0), LPARAM(0)); } }
}
pub fn set(now: Now) {
    if std::mem::replace(&mut shared().now, now.clone()) != now { post(CHANGED) }
}
/// A note of Windows' own, from the icon: for what the player has to know
/// where the overlay can't say it. From any thread; one said early waits for the icon.
pub fn say(title: &str, words: &str) {
    // Its words can hold a name of the player's: the title alone.
    crate::faults::note(&format!("by the clock: {title}"));
    shared().notes.push((title.into(), words.into()));
    post(NOTES);
}
/// What it says changed elsewhere (admin.rs).
pub fn again() { post(CHANGED) }
/// A copy of the app runs, and its icon is up.
pub fn is_there() -> bool { unsafe { FindWindowW(w!("woke-tray"), None) }.is_ok_and(|w| !w.is_invalid()) }
/// In a second copy: the first one says that it runs. It may still be starting.
pub fn tell_first() {
    for _ in 0..20 {
        // SAFETY: a plain message to the window of the first copy.
        unsafe { if let Ok(first) = FindWindowW(w!("woke-tray"), None) && PostMessageW(Some(first), AGAIN, WPARAM(0), LPARAM(0)).is_ok() { return } }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}
/// The player opened it again.
pub fn first_again() { post(AGAIN) }
/// Before the app ends: Windows keeps the picture until the mouse passes otherwise.
pub fn end() { post(END) }

fn status(now: &Now) -> String { if crate::admin::is_out() { "PoE runs as admin: restart this app as admin".into() } else if now.found { format!("Attached: press {} in game", now.key) } else { "Waiting for Path of Exile".into() } }

fn show(window: HWND, how: NOTIFY_ICON_MESSAGE) {
    let now = shared().now.clone();
    let mut d = NOTIFYICONDATAW { cbSize: size_of::<NOTIFYICONDATAW>() as u32, hWnd: window, uID: 1, uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP, uCallbackMessage: CLICKED, ..Default::default() };
    let tip = format!("{}: {}", crate::faults::name(), status(&now));
    for (to, c) in d.szTip.iter_mut().take(127).zip(tip.encode_utf16()) { *to = c }
    unsafe {
        d.hIcon = picture(&now.icon);
        // Explorer may not be there yet: it says so when it is.
        let _ = Shell_NotifyIconW(how, &d);
        if !d.hIcon.is_invalid() { let _ = DestroyIcon(d.hIcon); }
    }
}
fn notes(window: HWND) {
    let list = std::mem::take(&mut shared().notes);
    for (title, words) in list {
        let mut d = NOTIFYICONDATAW { cbSize: size_of::<NOTIFYICONDATAW>() as u32, hWnd: window, uID: 1, uFlags: NIF_INFO, dwInfoFlags: NIIF_INFO, ..Default::default() };
        for (to, c) in d.szInfoTitle.iter_mut().take(63).zip(title.encode_utf16()) { *to = c }
        for (to, c) in d.szInfo.iter_mut().take(255).zip(words.encode_utf16()) { *to = c }
        unsafe { let _ = Shell_NotifyIconW(NIM_MODIFY, &d); }
    }
}
/// The id is from the settings file: only a plain name is one.
fn picture_file(id: &str) -> PathBuf {
    let dir = paths::data().join("images").join("app-icons");
    let plain = !id.is_empty() && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    let own = dir.join(format!("{id}.ico"));
    if plain && own.is_file() { own } else { dir.join("eternal-orb.ico") }
}
unsafe fn picture(id: &str) -> HICON {
    unsafe {
        let (w, h) = (GetSystemMetrics(SM_CXSMICON), GetSystemMetrics(SM_CYSMICON));
        let file = HSTRING::from(picture_file(id).as_os_str());
        LoadImageW(None, &file, IMAGE_ICON, w, h, LR_LOADFROMFILE).map(|h| HICON(h.0)).or_else(|_| LoadIconW(None, IDI_APPLICATION).and_then(|i| CopyIcon(i))).unwrap_or_default()
    }
}

const SETTINGS: usize = 1;
const SETUP: usize = 2;
const KEY: usize = 3;
const FOLDER: usize = 4;
const QUIT: usize = 5;
/// Going back a version, or not after all.
const BACK: usize = 6;
const ADMIN: usize = 7;
const ALWAYS_ADMIN: usize = 8;
const TAKE_OVER: usize = 9;
const TAB: usize = 10;
const TAB_LINK: usize = 11;
const NEXT: usize = 12;
const BEFORE: usize = 13;

unsafe fn menu(window: HWND) {
    let now = shared().now.clone();
    unsafe {
        let Ok(m) = CreatePopupMenu() else { return };
        let row = |id: usize, words: &str, on: bool| { let _ = AppendMenuW(m, if on { MF_STRING } else { MF_STRING | MF_GRAYED }, id, &HSTRING::from(words)); };
        let line = || { let _ = AppendMenuW(m, MF_SEPARATOR, 0, PCWSTR::null()); };
        row(0, &status(&now), false);
        if let Some((offered, always)) = crate::admin::menu() {
            if offered { row(ADMIN, woke_desktop::admin::RESTART, true) }
            let _ = AppendMenuW(m, if always { MF_STRING | MF_CHECKED } else { MF_STRING }, ALWAYS_ADMIN, &HSTRING::from(woke_desktop::admin::ALWAYS));
        }
        line();
        // They're drawn over the game: without one there's no place for them.
        row(SETTINGS, if now.found { "Settings" } else { "Settings (with the game open)" }, now.found);
        row(TAB, "Open in Browser", true);
        if crate::tab::from_afar() { row(TAB_LINK, "Copy a browser link for another device", true) }
        row(KEY, &format!("Reset overlay key to {FIRST_KEY}"), now.key != FIRST_KEY);
        row(SETUP, "Run setup again", true);
        if woke_setup::takeover::problem(&crate::paths::kept()).is_some() { row(TAKE_OVER, "Bring over your old settings (restarts)", true) }
        line();
        row(FOLDER, "Open config folder", true);
        let back = crate::updates::menu();
        for (i, (words, _)) in back.iter().enumerate() { row(BACK + i * 100, words, true) }
        if crate::next::waits() { row(NEXT, "Restart on the new version", true) }
        if let Some(title) = crate::next::before() { row(BEFORE, &format!("Back to: {title}"), true) }
        row(QUIT, "Quit", true);
        let mut at = POINT::default();
        let _ = GetCursorPos(&mut at);
        // Or it stays open when you click elsewhere.
        let _ = SetForegroundWindow(window);
        let picked = TrackPopupMenu(m, TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_NONOTIFY, at.x, at.y, None, window, None).0 as usize;
        let _ = PostMessageW(Some(window), WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(m);
        if picked != 0 { crate::updates::used() }
        if picked >= BACK && (picked - BACK) % 100 == 0 && let Some((_, op)) = back.get((picked - BACK) / 100) { return crate::updates::picked(op) }
        if picked == BEFORE { crate::next::go_back() }
        let word = match picked { SETTINGS => Word::OpenSettings, SETUP => Word::OpenSetup, TAB => Word::OpenTab, TAB_LINK => Word::TabLink, TAKE_OVER => Word::TakeOver, NEXT | BEFORE => Word::Restart, KEY => Word::ResetKey, FOLDER => Word::OpenFolder, QUIT => Word::Quit, ADMIN => return crate::admin::restart(), ALWAYS_ADMIN => return crate::admin::turn_always(), _ => return };
        TELL.with(|t| if let Some(t) = &*t.borrow() { let _ = t.unbounded_send(word); });
    }
}

extern "system" fn proc(window: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        CLICKED => if matches!(lp.0 as u32, WM_RBUTTONUP | WM_LBUTTONUP) { unsafe { menu(window) } },
        CHANGED => show(window, NIM_MODIFY),
        NOTES => notes(window),
        AGAIN => {
            let key = shared().now.key.clone();
            say("Woke PoE Trade is already running", &format!("It's by the clock. Press {key} in game to open it."));
        }
        END => unsafe {
            let _ = Shell_NotifyIconW(NIM_DELETE, &NOTIFYICONDATAW { cbSize: size_of::<NOTIFYICONDATAW>() as u32, hWnd: window, uID: 1, ..Default::default() });
            let _ = DestroyWindow(window);
        },
        // The PC slept. Its own two follow each other: once is enough.
        WM_POWERBROADCAST if wp.0 as u32 == PBT_APMRESUMEAUTOMATIC => { crate::platform::send(crate::platform::Cmd::PcWoke); return LRESULT(1) }
        WM_DESTROY => { shared().window = 0; unsafe { PostQuitMessage(0) } }
        m if m != 0 && m == BORN.get() => show(window, NIM_ADD),
        _ => return unsafe { DefWindowProcW(window, msg, wp, lp) },
    }
    LRESULT(0)
}
