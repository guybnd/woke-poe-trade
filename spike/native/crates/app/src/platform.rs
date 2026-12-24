//! Everything Windows: finding the game, keeping the overlay over it, who has
//! focus, hotkeys, copying the item under the mouse, and the mouse tracking
//! that hands a price check the mouse or closes it.
//!
//! One thread owns the hooks and a message loop. Others send it [`Cmd`]s and
//! get [`Event`]s back through the callback given to [`start`]. Positions are
//! physical screen pixels.
//!
//! Ported from the earlier overlay test (PR 79) and today's app:
//! Shortcuts.ts, HostClipboard.ts, synthetic-keys.ts, OverlayWindow.ts,
//! WidgetAreaTracker.ts.
use std::cell::RefCell;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::System::DataExchange::*;
use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock};
use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Input::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::PCWSTR;
pub use woke_settings::{Action, Shortcut};
use woke_settings::keys::RESCUE;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect { pub x: i32, pub y: i32, pub w: i32, pub h: i32 }
impl Rect {
    fn has(&self, x: i32, y: i32) -> bool {
        x > self.x && x < self.x + self.w && y > self.y && y < self.y + self.h
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hold { Ctrl, Alt }

pub enum Cmd {
    Overlay(isize),
    /// A window of ours beside the overlay: in front, it counts as the overlay.
    Friend(isize),
    /// The game windows to look for from now on.
    Titles(Vec<String>),
    Hotkeys(Vec<Shortcut>),
    /// Something to draw: the overlay window is only on screen while true.
    Show(bool),
    OpenOverlay,
    FocusGame,
    Track { from: (i32, i32), area: Rect, close_px: f64, hold: Hold },
    StopTrack,
    /// Says when the mouse goes in and out of here, with the game in front too.
    Zone(Option<Rect>),
    RestoreClipboard(bool),
    /// Paste into the game's chat and send it. `idle`: once the player stops
    /// typing, so it never lands in the middle of a message or a held key.
    Chat { text: String, idle: bool },
    /// Ctrl + wheel turns the stash's tabs, anywhere but over the stash.
    StashScroll(bool),
}

#[derive(Debug)]
pub enum Event {
    GameFound { title: String },
    GameRect { rect: Rect, scale: f32 },
    GameGone,
    Focus { game: bool, overlay: bool },
    ItemText { target: String, focus_overlay: bool, text: String, at: (i32, i32), pressed: Instant },
    /// The game copied nothing: no item under the mouse.
    ItemFailed { target: String, at: (i32, i32) },
    Trigger { target: String, focus_overlay: bool },
    /// The mouse left a quick check's area.
    HideExclusive,
    /// The mouse is in the zone, or left it.
    InZone(bool),
    /// Hotkeys another program holds, or the game's own.
    HotkeysFailed(Vec<String>),
    /// The game didn't come to the front, so nothing was typed.
    ChatFailed,
    Log(String),
}

const WM_CMD: u32 = WM_APP + 1;
const RESCUE_ID: i32 = 1;
const FIRST_ID: i32 = 10;
const TIMER_COPY: usize = 1;
const TIMER_UNHOOK: usize = 2;
const TIMER_FIND: usize = 3;
const TIMER_CHAT: usize = 4;
/// The game disconnects a player for too many actions: one line this often at most.
const CHAT_GAP: Duration = Duration::from_millis(250);
/// A pause in typing this long lets a chat command in; it waits no longer than the second.
const IDLE: Duration = Duration::from_millis(1500);
const IDLE_LIMIT: Duration = Duration::from_secs(30);
/// Today's app looks every 24 ms by reading the clipboard's text. Asking only
/// whether it changed costs nothing, so this looks more often.
const POLL: Duration = Duration::from_millis(5);
const POLL_LIMIT: Duration = Duration::from_millis(500);

static THREAD: AtomicU32 = AtomicU32::new(0);
static CMDS: Mutex<VecDeque<Cmd>> = Mutex::new(VecDeque::new());
static EMIT: OnceLock<Box<dyn Fn(Event) + Send + Sync>> = OnceLock::new();

/// The game's window for other threads, as last seen here.
#[derive(Clone, Copy, Default)]
pub struct Now { pub window: isize, /** Its picture; none without a window. */ pub game: Option<Rect>, /** It has the keyboard. */ pub focused: bool, /** The overlay has. */ pub open: bool }
static NOW: Mutex<Now> = Mutex::new(Now { window: 0, game: None, focused: false, open: false });
pub fn now() -> Now { *NOW.lock().unwrap_or_else(|e| e.into_inner()) }

fn emit(e: Event) { if let Some(f) = EMIT.get() { f(e) } }
fn log(s: impl Into<String>) { emit(Event::Log(s.into())) }

pub fn send(c: Cmd) {
    CMDS.lock().unwrap().push_back(c);
    wake();
}
fn wake() {
    let t = THREAD.load(Ordering::SeqCst);
    if t != 0 { unsafe { let _ = PostThreadMessageW(t, WM_CMD, WPARAM(0), LPARAM(0)); } }
}

/// `titles`: the game windows to attach to ("Path of Exile", "Path of Exile 2").
pub fn start(titles: Vec<String>, on_event: impl Fn(Event) + Send + Sync + 'static) {
    let _ = EMIT.set(Box::new(on_event));
    std::thread::Builder::new().name("platform".into()).stack_size(512 << 10).spawn(move || run(titles)).unwrap();
}

#[derive(Clone)]
struct Copy {
    target: String, focus_overlay: bool, at: (i32, i32), pressed: Instant,
    seq: u32, before: Option<String>, restore: bool,
}
struct Track { from: (i32, i32), area: Rect, close_px: f64, hold: Hold }

#[derive(Default)]
struct State {
    titles: Vec<String>,
    game: isize,
    overlay: isize,
    friends: Vec<isize>,
    location_hook: isize,
    mouse_hook: Option<HHOOK>,
    key_hook: Option<HHOOK>,
    rect: Rect,
    hotkeys: Vec<Shortcut>,
    registered: usize,
    game_active: bool,
    /// The overlay has the keyboard and mouse.
    open: bool,
    show: bool,
    restore: bool,
    copy: Option<Copy>,
    track: Option<Track>,
    zone: Option<Rect>,
    in_zone: bool,
    /// Hears the keyboard and, with Ctrl held, the wheel.
    listener: isize,
    stash_scroll: bool,
    wheel_on: bool,
    last_key: Option<Instant>,
    typed: Option<Instant>,
    waiting: Option<(String, Instant)>,
    /// The stay-open check's key left Ctrl held at the press, so a second D isn't a
    /// plain D in the game. It's let go as the overlay opens, for plain clicks there.
    ctrl_kept: bool,
    /// Left Alt let go for a copy (3.30 copies nothing on Ctrl+Alt+C).
    alt_released: bool,
}

thread_local!(static S: RefCell<State> = RefCell::new(State::default()));
/// Short borrows only: Windows calls back into the hooks from inside many calls.
fn with<R>(f: impl FnOnce(&mut State) -> R) -> R { S.with(|s| f(&mut s.borrow_mut())) }
fn hwnd(v: isize) -> HWND { HWND(v as *mut _) }

fn run(titles: Vec<String>) {
    unsafe {
        let mut msg = MSG::default();
        // Makes the message queue exist before anyone posts to it.
        let _ = PeekMessageW(&mut msg, None, WM_USER, WM_USER, PM_NOREMOVE);
        THREAD.store(GetCurrentThreadId(), Ordering::SeqCst);
        with(|s| s.titles = titles);
        for ev in [EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_MINIMIZEEND] {
            SetWinEventHook(ev, ev, None, Some(on_win_event), 0, 0, WINEVENT_OUTOFCONTEXT);
        }
        let (m, vk) = parse_keys(RESCUE).unwrap();
        if RegisterHotKey(None, RESCUE_ID, m, vk).is_err() { log(format!("rescue hotkey {RESCUE} is taken")) }
        // Tells this thread the moment the clipboard changes: a timer only ticks every 16 ms.
        let listener = CreateWindowExW(WINDOW_EX_STYLE(0), windows::core::w!("STATIC"), PCWSTR::null(), WINDOW_STYLE(0), 0, 0, 0, 0, Some(HWND_MESSAGE), None, None, None);
        match listener {
            Ok(w) => {
                with(|s| s.listener = w.0 as isize);
                if let Err(e) = AddClipboardFormatListener(w) { log(format!("clipboard listener: {e}")) }
            }
            Err(e) => log(format!("listener window: {e}")),
        }
        let copy_timer = &mut 0usize;
        let unhook_timer = &mut 0usize;
        let chat_timer = &mut 0usize;
        let find_timer = SetTimer(None, TIMER_FIND, 2000, None);
        find_game();
        wake();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            match msg.message {
                WM_CMD => {
                    loop {
                        let Some(c) = CMDS.lock().unwrap().pop_front() else { break };
                        command(c);
                    }
                    if *chat_timer == 0 && with(|s| s.waiting.is_some()) { *chat_timer = SetTimer(None, TIMER_CHAT, 100, None) }
                }
                WM_HOTKEY => {
                    let id = msg.wParam.0 as i32;
                    if id == RESCUE_ID { rescue() }
                    else if let Some(hk) = with(|s| s.hotkeys.get((id - FIRST_ID) as usize).cloned()) {
                        pressed(&hk, copy_timer, unhook_timer);
                        log(format!("hotkey {}", hk.shortcut));
                    }
                }
                // The timer still ends a copy that never came.
                WM_CLIPBOARDUPDATE if *copy_timer != 0 => {
                    if poll_copy() { let _ = KillTimer(None, *copy_timer); *copy_timer = 0; }
                }
                WM_TIMER if msg.wParam.0 == *copy_timer => {
                    if poll_copy() { let _ = KillTimer(None, *copy_timer); *copy_timer = 0; }
                }
                WM_TIMER if msg.wParam.0 == *unhook_timer => {
                    let _ = KillTimer(None, *unhook_timer);
                    *unhook_timer = 0;
                    if let Some(h) = with(|s| s.key_hook.take()) { let _ = UnhookWindowsHookEx(h); }
                }
                WM_TIMER if msg.wParam.0 == *chat_timer => {
                    if let Some(text) = chat_due() { let _ = KillTimer(None, *chat_timer); *chat_timer = 0; chat(&text, true) }
                }
                WM_INPUT => { on_input(HRAWINPUT(msg.lParam.0 as *mut _)); DispatchMessageW(&msg); }
                WM_TIMER if msg.wParam.0 == find_timer => {
                    if with(|s| s.game) == 0 { find_game() }
                }
                _ => { let _ = TranslateMessage(&msg); DispatchMessageW(&msg); }
            }
        }
    }
}

fn command(c: Cmd) {
    match c {
        // The game may have been found before the window was made: place it over the game now.
        Cmd::Overlay(h) => { with(|s| { s.overlay = h; s.rect = Rect::default() }); bare(); click_through(true); place(); }
        Cmd::Friend(w) => {
            with(|s| s.friends.push(w));
            on_foreground();
        }
        Cmd::Titles(titles) => {
            if with(|s| s.titles == titles) { return }
            let title = title_of(hwnd(with(|s| s.game)));
            let other = with(|s| s.game != 0) && !titles.contains(&title);
            with(|s| s.titles = titles);
            if other { game_gone() }
            if with(|s| s.game) == 0 { find_game() }
        }
        Cmd::Hotkeys(list) => {
            unregister();
            let picked = woke_settings::keys::pick(list);
            with(|s| s.hotkeys = picked.keep);
            for k in &picked.reserved { log(format!("hotkey {k} is the game's own, so it stays off")) }
            for k in &picked.clash { log(format!("hotkey {k} is on more than one action; only one works")) }
            if with(|s| s.game_active) { register() }
        }
        Cmd::Show(on) => { with(|s| s.show = on); place(); }
        Cmd::OpenOverlay => open_overlay(),
        Cmd::FocusGame => focus_game(),
        Cmd::Track { from, area, close_px, hold } => {
            with(|s| s.track = Some(Track { from, area, close_px, hold }));
            hook_mouse();
        }
        Cmd::Zone(zone) => {
            let on = zone.is_some();
            // One that only changed its size keeps the mouse it has.
            with(|s| { s.in_zone &= on && s.zone.is_some(); s.zone = zone });
            if on { hook_mouse() } else { unhook_mouse() }
        }
        Cmd::StopTrack => stop_track(),
        Cmd::Chat { text, idle: false } => chat(&text, true),
        Cmd::Chat { text, idle: true } => with(|s| s.waiting = Some((text, Instant::now()))),
        Cmd::StashScroll(on) => { with(|s| s.stash_scroll = on); listen() }
        Cmd::RestoreClipboard(on) => with(|s| s.restore = on),
    }
}

/// The low-level mouse hook runs only while a check is tracked or pinned, never all game long.
fn hook_mouse() {
    if with(|s| s.mouse_hook.is_some()) { return }
    let h = unsafe { SetWindowsHookExW(WH_MOUSE_LL, Some(on_mouse), None, 0) }.ok();
    with(|s| s.mouse_hook = h);
}
fn unhook_mouse() {
    let hook = with(|s| if s.track.is_none() && s.zone.is_none() { s.mouse_hook.take() } else { None });
    if let Some(h) = hook { unsafe { let _ = UnhookWindowsHookEx(h); } }
}
fn stop_track() {
    with(|s| s.track = None);
    unhook_mouse();
}

// ---- The game window ----

fn title_of(w: HWND) -> String {
    let mut b = [0u16; 256];
    let n = unsafe { GetWindowTextW(w, &mut b) };
    String::from_utf16_lossy(&b[..n.max(0) as usize])
}

fn find_game() {
    for t in with(|s| s.titles.clone()) {
        let wide: Vec<u16> = t.encode_utf16().chain([0]).collect();
        if let Ok(h) = unsafe { FindWindowW(None, PCWSTR(wide.as_ptr())) } && !h.is_invalid() {
            set_game(h);
            on_foreground();
            return;
        }
    }
}

fn set_game(w: HWND) {
    if with(|s| std::mem::replace(&mut s.game, w.0 as isize)) == w.0 as isize { return }
    emit(Event::GameFound { title: title_of(w) });
    let mut pid = 0;
    unsafe {
        GetWindowThreadProcessId(w, Some(&mut pid));
        let old = with(|s| std::mem::take(&mut s.location_hook));
        if old != 0 { let _ = UnhookWinEvent(HWINEVENTHOOK(old as *mut _)); }
        // From the game's process only, so nothing else moving wakes us.
        let h = SetWinEventHook(EVENT_OBJECT_DESTROY, EVENT_OBJECT_LOCATIONCHANGE, None, Some(on_win_event), pid, 0, WINEVENT_OUTOFCONTEXT);
        with(|s| s.location_hook = h.0 as isize);
    }
}

unsafe extern "system" fn on_win_event(_h: HWINEVENTHOOK, ev: u32, w: HWND, obj: i32, _c: i32, _t: u32, _ms: u32) {
    let game = with(|s| s.game);
    match ev {
        EVENT_SYSTEM_FOREGROUND | EVENT_SYSTEM_MINIMIZEEND => {
            if (game == 0 || !unsafe { IsWindow(Some(hwnd(game))) }.as_bool()) && with(|s| s.titles.contains(&title_of(w))) { set_game(w) }
            on_foreground();
        }
        EVENT_OBJECT_LOCATIONCHANGE if w.0 as isize == game && obj == OBJID_WINDOW.0 => place(),
        EVENT_OBJECT_DESTROY if w.0 as isize == game && obj == OBJID_WINDOW.0 => game_gone(),
        _ => {}
    }
}
fn game_gone() {
    with(|s| { s.game = 0; s.game_active = false; s.open = false; s.rect = Rect::default() });
    stop_track();
    unregister();
    listen();
    place();
    emit(Event::GameGone);
}

fn on_foreground() {
    let fg = unsafe { GetForegroundWindow() }.0 as isize;
    let (game, overlay, was_game, was_open) = with(|s| (s.game, s.overlay, s.game_active, s.open));
    let is_game = game != 0 && fg == game;
    let friends = with(|s| {
        s.friends.retain(|w| unsafe { IsWindow(Some(hwnd(*w))) }.as_bool());
        s.friends.clone()
    });
    let is_overlay = overlay != 0 && fg == overlay || friends.contains(&fg);
    // The overlay covers the whole game: in front, it would take their clicks.
    if fg == overlay {
        for w in friends { unsafe { let _ = SetWindowPos(hwnd(w), Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS); } }
    }
    let open = is_overlay;
    if is_game == was_game && open == was_open { place(); return }
    with(|s| { s.game_active = is_game; s.open = open });
    if was_open != open { click_through(!open) }
    if is_game != was_game { if is_game { register() } else { unregister() } listen() }
    if !is_game && !is_overlay { stop_track() }
    place();
    emit(Event::Focus { game: is_game, overlay: open });
}

/// Over the game's picture, on screen only with something to show while the
/// game or the overlay has focus.
fn place() {
    let (game, overlay, show, last) = with(|s| (s.game, s.overlay, s.show && (s.game_active || s.open), s.rect));
    let ov = hwnd(overlay);
    unsafe {
        let mut r = last;
        if game != 0 && !IsIconic(hwnd(game)).as_bool() {
            let mut rc = RECT::default();
            let mut pt = POINT::default();
            if GetClientRect(hwnd(game), &mut rc).is_ok() && ClientToScreen(hwnd(game), &mut pt).as_bool() && rc.right > 0 && rc.bottom > 0 {
                r = Rect { x: pt.x, y: pt.y, w: rc.right, h: rc.bottom };
            }
        }
        if r != last && r.w > 0 {
            with(|s| s.rect = r);
            if overlay != 0 { let _ = SetWindowPos(ov, None, r.x, r.y, r.w, r.h, SWP_NOACTIVATE | SWP_NOZORDER); }
            let dpi = GetDpiForWindow(hwnd(game)).max(96);
            emit(Event::GameRect { rect: r, scale: dpi as f32 / 96.0 });
        }
        *NOW.lock().unwrap_or_else(|e| e.into_inner()) = with(|s| Now { window: s.game, game: (s.game != 0).then_some(s.rect), focused: s.game_active, open: s.open });
        if overlay == 0 { return }
        let visible = IsWindowVisible(ov).as_bool();
        if show && !visible {
            crate::overlay::mark("window shown");
            let _ = SetWindowPos(ov, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW);
        } else if !show && visible && !(std::env::var_os("WOKE_STAY").is_some() && with(|s| s.game_active)) {
            let _ = ShowWindow(ov, SW_HIDE);
        }
    }
}

/// The window comes with a caption's frame: a white line along the game's top
/// edge, and 8 px lost at the other three.
fn bare() {
    let ov = with(|s| s.overlay);
    unsafe {
        let style = GetWindowLongPtrW(hwnd(ov), GWL_STYLE);
        let frame = (WS_CAPTION | WS_THICKFRAME | WS_SYSMENU | WS_MINIMIZEBOX | WS_MAXIMIZEBOX).0 as isize;
        SetWindowLongPtrW(hwnd(ov), GWL_STYLE, (style & !frame) | WS_POPUP.0 as isize);
        let _ = SetWindowPos(hwnd(ov), None, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED);
    }
}

/// On the window's own thread. A hidden window stays "to be painted" whatever
/// the toolkit says, and Windows asks again at once: a whole core, all the
/// time the app waits in the background. Only a real paint ends it.
pub fn calm(window: isize) {
    use windows::Win32::Graphics::Gdi::{BeginPaint, EndPaint, PAINTSTRUCT};
    use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
    unsafe extern "system" fn proc(h: HWND, msg: u32, w: WPARAM, l: LPARAM, _: usize, _: usize) -> LRESULT {
        unsafe {
            let done = DefSubclassProc(h, msg, w, l);
            if msg == WM_PAINT && !IsWindowVisible(h).as_bool() {
                let mut p = PAINTSTRUCT::default();
                BeginPaint(h, &mut p);
                let _ = EndPaint(h, &p);
            }
            done
        }
    }
    unsafe { let _ = SetWindowSubclass(hwnd(window), Some(proc), 1, 0); }
}

fn click_through(on: bool) {
    let ov = with(|s| s.overlay);
    if ov == 0 { return }
    unsafe {
        let ex = GetWindowLongPtrW(hwnd(ov), GWL_EXSTYLE);
        let (t, l) = (WS_EX_TRANSPARENT.0 as isize, WS_EX_LAYERED.0 as isize);
        let next = if on { ex | l | t } else { (ex | l) & !t };
        if next != ex {
            SetWindowLongPtrW(hwnd(ov), GWL_EXSTYLE, next);
            let _ = SetLayeredWindowAttributes(hwnd(ov), COLORREF(0), 255, LWA_ALPHA);
        }
    }
}

// ---- Focus ----

fn force_foreground(target: HWND) {
    unsafe {
        let me = GetCurrentThreadId();
        let fg = GetWindowThreadProcessId(GetForegroundWindow(), None);
        let attach = fg != 0 && fg != me && AttachThreadInput(me, fg, true).as_bool();
        let _ = SetForegroundWindow(target);
        let _ = BringWindowToTop(target);
        if attach { let _ = AttachThreadInput(me, fg, false); }
    }
}

fn open_overlay() {
    let (ov, open) = with(|s| (s.overlay, s.open));
    if ov == 0 || open { return }
    if with(|s| std::mem::take(&mut s.ctrl_kept)) && unsafe { GetAsyncKeyState(VK_CONTROL.0 as i32) } < 0 { send_keys(&[key(0x11, false)]) }
    // Clickable and on screen before it's focused.
    with(|s| { s.open = true; s.show = true; s.game_active = false });
    click_through(false);
    unregister();
    listen();
    place();
    force_foreground(hwnd(ov));
    emit(Event::Focus { game: false, overlay: true });
}

fn focus_game() {
    let (game, open) = with(|s| (s.game, s.open));
    if !open || game == 0 { return }
    click_through(true);
    force_foreground(hwnd(game));
    // The rest follows from Windows saying the game has focus (on_foreground).
}

/// Brings the game in front and waits for it: keys go to whoever has focus,
/// and a command must never be typed into another program. Also false too soon
/// after the last line.
fn ready_to_type() -> bool {
    if with(|s| s.typed.is_some_and(|t| t.elapsed() < CHAT_GAP)) { return false }
    focus_game();
    let game = with(|s| s.game);
    let front = || unsafe { GetForegroundWindow() }.0 as isize == game;
    let from = Instant::now();
    while !front() && from.elapsed() < Duration::from_millis(300) { std::thread::sleep(Duration::from_millis(5)) }
    if game == 0 || !front() { return false }
    with(|s| s.typed = Some(Instant::now()));
    true
}
fn tap(vk: u16) -> [INPUT; 2] { [key(vk, true), key(vk, false)] }
fn ctrl(vk: u16) -> [INPUT; 4] { [key(0x11, true), key(vk, true), key(vk, false), key(0x11, false)] }
/// Pastes `text` with the keys around it, then puts back what was copied.
fn paste(text: &str, keys: &[INPUT]) {
    let before = clipboard_text();
    set_clipboard(text);
    send_keys(keys);
    if with(|s| s.restore) && let Some(b) = before {
        std::thread::spawn(move || { std::thread::sleep(Duration::from_millis(250)); set_clipboard(&b) });
    }
}

/// What a chat line pastes, and the keys that open the chat for it. "@last"
/// is the player who whispered last: the game fills that name in on Ctrl+Enter.
fn chat_keys(text: &str) -> (&str, Vec<INPUT>) {
    const LAST: &str = "@last";
    if let Some(rest) = text.strip_prefix(LAST) { return (rest.strip_prefix(' ').unwrap_or(rest), ctrl(VK_RETURN.0).to_vec()) }
    if let Some(rest) = text.strip_suffix(LAST) {
        let mut k = ctrl(VK_RETURN.0).to_vec();
        // Twice: with a controller the first only takes the box.
        for vk in [VK_HOME, VK_HOME, VK_DELETE] { k.extend(tap(vk.0)) }
        return (rest, k);
    }
    let mut k = tap(VK_RETURN.0).to_vec();
    // The game clears the line itself for these.
    if !text.starts_with(['#', '%', '@', '$', '&', '/']) { k.extend(ctrl(b'A' as u16)) }
    (text, k)
}

/// As today's typeInChat: the chat opens, the line goes in and, if it's sent, the last chat comes back.
fn chat(text: &str, send: bool) {
    if !ready_to_type() { return emit(Event::ChatFailed) }
    let (text, mut k) = chat_keys(text);
    k.extend(ctrl(b'V' as u16));
    if send { for vk in [VK_RETURN, VK_RETURN, VK_UP, VK_UP, VK_ESCAPE] { k.extend(tap(vk.0)) } }
    paste(text, &k);
}
/// The stash's own search box, with this in it.
fn stash_search(text: &str) {
    if !ready_to_type() { return }
    let mut k = ctrl(b'F' as u16).to_vec();
    k.extend(ctrl(b'V' as u16));
    k.extend(tap(VK_RETURN.0));
    paste(text, &k);
}
/// The line that waited for a pause in typing.
fn chat_due() -> Option<String> {
    with(|s| {
        let (_, since) = s.waiting.as_ref()?;
        let still = s.last_key.is_none_or(|k| k.elapsed() >= IDLE) || since.elapsed() >= IDLE_LIMIT;
        if still { s.waiting.take().map(|w| w.0) } else { None }
    })
}

// ---- What the player does in the game: when they last typed, and Ctrl + wheel ----

fn hear(usage: u16, on: bool) {
    let window = with(|s| s.listener);
    if window == 0 { return }
    let d = RAWINPUTDEVICE { usUsagePage: 1, usUsage: usage, dwFlags: if on { RIDEV_INPUTSINK } else { RIDEV_REMOVE }, hwndTarget: if on { hwnd(window) } else { HWND::default() } };
    if let Err(e) = unsafe { RegisterRawInputDevices(&[d], size_of::<RAWINPUTDEVICE>() as u32) } { log(format!("input listener: {e}")) }
}
/// The mouse only while Ctrl is down: it says a thing on every move.
fn hear_wheel(on: bool) {
    if with(|s| std::mem::replace(&mut s.wheel_on, on)) != on { hear(2, on) }
}
fn listen() {
    let on = with(|s| s.game_active);
    hear(6, on);
    hear_wheel(on && with(|s| s.stash_scroll) && unsafe { GetAsyncKeyState(VK_CONTROL.0 as i32) } < 0);
}
fn on_input(h: HRAWINPUT) {
    let mut raw = RAWINPUT::default();
    let mut size = size_of::<RAWINPUT>() as u32;
    let got = unsafe { GetRawInputData(h, RID_INPUT, Some(&mut raw as *mut _ as *mut _), &mut size, size_of::<RAWINPUTHEADER>() as u32) };
    if got == 0 || got == u32::MAX { return }
    if raw.header.dwType == RIM_TYPEKEYBOARD.0 {
        let k = unsafe { raw.data.keyboard };
        let down = k.Flags as u32 & RI_KEY_BREAK == 0;
        if down { with(|s| s.last_key = Some(Instant::now())) }
        if k.VKey == VK_CONTROL.0 {
            if !down { with(|s| s.ctrl_kept = false) }
            hear_wheel(down && with(|s| s.game_active && s.stash_scroll));
        }
    } else if raw.header.dwType == RIM_TYPEMOUSE.0 {
        let m = unsafe { raw.data.mouse.Anonymous.Anonymous };
        if m.usButtonFlags as u32 & RI_MOUSE_WHEEL == 0 { return }
        let mut at = POINT::default();
        unsafe { let _ = GetCursorPos(&mut at); }
        if !with(|s| s.game_active) || over_stash(at, with(|s| s.rect)) { return }
        let vk = if (m.usButtonData as i16) < 0 { VK_RIGHT } else { VK_LEFT };
        send_keys(&tap(vk.0));
    }
}
/// The game turns the wheel over an open stash itself.
fn over_stash(at: POINT, game: Rect) -> bool {
    let side = (game.h as f64 * 370. / 600.).round() as i32;
    let (x, y, h) = (at.x - game.x, (at.y - game.y) as f64, game.h as f64);
    x <= side && y > h * 154. / 1600. && y < h * 1192. / 1600.
}

fn rescue() {
    log("rescue hotkey: clicks go back to the game");
    stop_track();
    focus_game();
    click_through(true);
}

// ---- Hotkeys ----

fn vk_of(k: &str) -> Option<u32> {
    Some(match k {
        "Space" => 0x20, "Enter" => 0x0D, "Tab" => 0x09, "Backspace" => 0x08, "Escape" => 0x1B, "PageUp" => 0x21,
        "PageDown" => 0x22, "End" => 0x23, "Home" => 0x24, "ArrowLeft" => 0x25, "ArrowUp" => 0x26, "ArrowRight" => 0x27,
        "ArrowDown" => 0x28, "Insert" => 0x2D, "Delete" => 0x2E, "Semicolon" => 0xBA, "Equal" => 0xBB, "Comma" => 0xBC,
        "Minus" => 0xBD, "Period" => 0xBE, "Slash" => 0xBF, "Backquote" => 0xC0, "BracketLeft" => 0xDB,
        "Backslash" => 0xDC, "BracketRight" => 0xDD, "Quote" => 0xDE,
        _ if k.len() == 1 && k.as_bytes()[0].is_ascii_alphanumeric() => k.as_bytes()[0].to_ascii_uppercase() as u32,
        _ => {
            if let Some(n) = k.strip_prefix("Numpad").and_then(|n| n.parse::<u32>().ok()).filter(|n| *n < 10) { return Some(0x60 + n) }
            let n = k.strip_prefix('F')?.parse::<u32>().ok().filter(|n| (1..=24).contains(n))?;
            0x6F + n
        }
    })
}

/// "Ctrl + Alt + D" to what Windows takes. None: a key it can't use.
fn parse_keys(s: &str) -> Option<(HOT_KEY_MODIFIERS, u32)> {
    let (mut m, mut vk) = (MOD_NOREPEAT, None);
    for k in s.split(" + ") {
        match k {
            "Ctrl" => m |= MOD_CONTROL, "Shift" => m |= MOD_SHIFT, "Alt" => m |= MOD_ALT,
            k => vk = Some(vk_of(k)?),
        }
    }
    Some((m, vk?))
}

fn register() {
    let keys: Vec<String> = with(|s| s.hotkeys.iter().map(|h| h.shortcut.clone()).collect());
    let mut failed = vec![];
    for (i, k) in keys.iter().enumerate() {
        let ok = parse_keys(k).is_some_and(|(m, vk)| unsafe { RegisterHotKey(None, FIRST_ID + i as i32, m, vk) }.is_ok());
        if !ok { failed.push(k.clone()) }
    }
    with(|s| s.registered = keys.len());
    if !failed.is_empty() { emit(Event::HotkeysFailed(failed)) }
}
fn unregister() {
    for i in 0..with(|s| std::mem::take(&mut s.registered)) { unsafe { let _ = UnregisterHotKey(None, FIRST_ID + i as i32); } }
}

fn key(vk: u16, down: bool) -> INPUT {
    let scan = unsafe { MapVirtualKeyW(vk as u32, MAPVK_VK_TO_VSC) } as u16;
    let mut flags = if down { KEYBD_EVENT_FLAGS::default() } else { KEYEVENTF_KEYUP };
    // Else they're the number pad's.
    if matches!(VIRTUAL_KEY(vk), VK_UP | VK_DOWN | VK_LEFT | VK_RIGHT | VK_HOME | VK_END | VK_DELETE | VK_INSERT | VK_PRIOR | VK_NEXT) { flags |= KEYEVENTF_EXTENDEDKEY }
    INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT {
        wVk: VIRTUAL_KEY(vk), wScan: scan, dwFlags: flags, time: 0, dwExtraInfo: 0,
    } } }
}
fn send_keys(list: &[INPUT]) { if !list.is_empty() { unsafe { SendInput(list, size_of::<INPUT>() as i32); } } }
fn mod_vk(k: &str) -> Option<u16> { match k { "Ctrl" => Some(0x11), "Shift" => Some(0x10), "Alt" => Some(0x12), _ => None } }

fn pressed(hk: &Shortcut, copy_timer: &mut usize, unhook_timer: &mut usize) {
    let at_press = Instant::now();
    let parts: Vec<&str> = hk.shortcut.split(" + ").collect();
    let up: Vec<INPUT> = parts.iter().rev().filter(|k| !hk.keep_mod_keys || mod_vk(k).is_none())
        .filter_map(|k| mod_vk(k).or(vk_of(k).map(|v| v as u16))).map(|v| key(v, false)).collect();
    send_keys(&up);
    match hk.action.clone() {
        Action::PasteInChat { text, send } => chat(&text, send),
        Action::StashSearch { text } => stash_search(&text),
        Action::ToggleOverlay => { stop_track(); if with(|s| s.open) { focus_game() } else { open_overlay() } }
        Action::TriggerEvent { target, focus_overlay } => {
            let focus_overlay = focus_overlay == Some(true);
            emit(Event::Trigger { target, focus_overlay });
            if focus_overlay { stop_track(); open_overlay() }
        }
        Action::CopyItem { target, focus_overlay } => {
            if with(|s| s.copy.is_some()) { return }
            let focus_overlay = focus_overlay == Some(true);
            let kept = hk.keep_mod_keys && focus_overlay && target == woke_settings::keys::PRICE_CHECK && hk.shortcut.starts_with("Ctrl + ");
            with(|s| s.ctrl_kept = kept);
            let mut pt = POINT::default();
            unsafe { let _ = GetCursorPos(&mut pt); }
            let restore = with(|s| s.restore);
            let mut before = clipboard_text();
            if before.as_deref().is_some_and(is_item) { set_clipboard(""); before = Some(String::new()) }
            let seq = unsafe { GetClipboardSequenceNumber() };
            with(|s| s.copy = Some(Copy { target, focus_overlay, at: (pt.x, pt.y), pressed: at_press, seq, before, restore }));
            let held = |k: &str| hk.keep_mod_keys && parts.contains(&k);
            copy_keys(held("Ctrl"), held("Alt"), unhook_timer);
            *copy_timer = unsafe { SetTimer(None, TIMER_COPY, POLL.as_millis() as u32, None) };
        }
    }
}

/// Ctrl+C. A held Ctrl isn't pressed again, and a held Alt is let go for the
/// copy and pressed after, unless the player let go of it meanwhile.
fn copy_keys(ctrl_held: bool, alt_held: bool, unhook_timer: &mut usize) {
    // Right Alt isn't lifted: that copy just fails, as in today's app.
    let lift = alt_held && unsafe { GetAsyncKeyState(VK_RMENU.0 as i32) } >= 0;
    if lift && with(|s| s.key_hook.is_none()) {
        with(|s| s.alt_released = false);
        let h = unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(on_key), None, 0) }.ok();
        with(|s| s.key_hook = h);
    }
    let mut k = vec![];
    if lift { k.push(key(VK_LMENU.0, false)) }
    if !ctrl_held { k.push(key(0x11, true)) }
    k.extend([key(b'C' as u16, true), key(b'C' as u16, false)]);
    if !ctrl_held { k.push(key(0x11, false)) }
    if lift { k.push(key(VK_LMENU.0, true)) }
    send_keys(&k);
    if lift { *unhook_timer = unsafe { SetTimer(None, TIMER_UNHOOK, 1000, None) } }
}

/// Only during a copy with Alt held: Windows shows key events in the order it
/// saw them, so our own Alt press turning up after the player's release means
/// Alt has to go up again, or it would stay stuck down.
unsafe extern "system" fn on_key(code: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if code >= 0 {
        let k = unsafe { &*(lp.0 as *const KBDLLHOOKSTRUCT) };
        if k.vkCode == VK_LMENU.0 as u32 {
            let down = matches!(wp.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
            if k.flags.contains(LLKHF_INJECTED) {
                if down && with(|s| s.alt_released) { send_keys(&[key(VK_LMENU.0, false)]) }
            } else {
                with(|s| s.alt_released = !down);
            }
        }
    }
    unsafe { CallNextHookEx(None, code, wp, lp) }
}

// ---- Clipboard ----

const FIRST_LINES: &[&str] = &[
    "Item Class: ", "Класс предмета: ", "Classe d'objet: ", "Gegenstandsklasse: ", "Classe do Item: ", "Clase de objeto: ",
    "ชนิดไอเทม: ", "아이템 종류: ", "物品種類: ", "物品类别: ",
];
pub fn is_item(t: &str) -> bool { FIRST_LINES.iter().any(|l| t.starts_with(l)) }

const CF_UNICODETEXT: u32 = 13;
fn open_clipboard() -> bool {
    // Another program can hold it for a moment.
    for _ in 0..5 {
        if unsafe { OpenClipboard(None) }.is_ok() { return true }
        std::thread::sleep(Duration::from_millis(1));
    }
    false
}
pub fn clipboard_text() -> Option<String> {
    if !open_clipboard() { return None }
    let out = unsafe {
        GetClipboardData(CF_UNICODETEXT).ok().and_then(|h| {
            let g = HGLOBAL(h.0);
            let p = GlobalLock(g) as *const u16;
            if p.is_null() { return None }
            let s = std::slice::from_raw_parts(p, GlobalSize(g) / 2);
            let n = s.iter().position(|c| *c == 0).unwrap_or(s.len());
            let t = String::from_utf16_lossy(&s[..n]);
            let _ = GlobalUnlock(g);
            Some(t)
        })
    };
    unsafe { let _ = CloseClipboard(); }
    out
}
pub fn set_clipboard(t: &str) {
    if !open_clipboard() { return }
    unsafe {
        let _ = EmptyClipboard();
        let w: Vec<u16> = t.encode_utf16().chain([0]).collect();
        if let Ok(g) = GlobalAlloc(GMEM_MOVEABLE, w.len() * 2) {
            let p = GlobalLock(g) as *mut u16;
            if !p.is_null() {
                std::ptr::copy_nonoverlapping(w.as_ptr(), p, w.len());
                let _ = GlobalUnlock(g);
                let _ = SetClipboardData(CF_UNICODETEXT, Some(HANDLE(g.0)));
            }
        }
        let _ = CloseClipboard();
    }
}

/// True once the copy is over, one way or the other.
fn poll_copy() -> bool {
    let Some(c) = with(|s| s.copy.clone()) else { return true };
    let changed = unsafe { GetClipboardSequenceNumber() } != c.seq;
    let text = if changed { clipboard_text().filter(|t| is_item(t)) } else { None };
    if text.is_none() && c.pressed.elapsed() < POLL_LIMIT { return false }
    with(|s| s.copy = None);
    // An image isn't put back here, so it's left alone only when nothing was copied.
    if c.restore && changed && let Some(b) = &c.before { set_clipboard(b) }
    match text {
        Some(text) => {
            stop_track();
            emit(Event::ItemText { target: c.target, focus_overlay: c.focus_overlay, text, at: c.at, pressed: c.pressed });
            if c.focus_overlay { open_overlay() }
        }
        None => emit(Event::ItemFailed { target: c.target, at: c.at }),
    }
    true
}

// ---- The mouse, while a quick check is up ----

unsafe extern "system" fn on_mouse(code: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if code >= 0 {
        let p = unsafe { &*(lp.0 as *const MSLLHOOKSTRUCT) }.pt;
        let m = wp.0 as u32;
        // Decided here, done after the hook has answered: Windows drops a slow hook.
        let next = with(|s| {
            if m == WM_MOUSEMOVE && let Some(z) = s.zone && z.has(p.x, p.y) != s.in_zone {
                s.in_zone = !s.in_zone;
                emit(Event::InZone(s.in_zone));
            }
            let Some(t) = s.track.as_ref() else { return vec![] };
            let inside = t.area.has(p.x, p.y);
            if m == WM_MOUSEMOVE {
                let down = |vk: VIRTUAL_KEY| unsafe { GetAsyncKeyState(vk.0 as i32) } < 0;
                let held = if down(VK_CONTROL) { Some(Hold::Ctrl) } else if down(VK_MENU) { Some(Hold::Alt) } else { None };
                if !s.open && held != Some(t.hold) {
                    let d = f64::hypot((p.x - t.from.0) as f64, (p.y - t.from.1) as f64);
                    if d > t.close_px { s.track = None; emit(Event::HideExclusive); return vec![Cmd::StopTrack] }
                    vec![]
                } else if inside { if s.open { vec![] } else { vec![Cmd::OpenOverlay] } }
                // Off the window again: the game gets the mouse back.
                else if s.open { vec![Cmd::StopTrack, Cmd::FocusGame] } else { vec![] }
            } else if matches!(m, WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN) && inside {
                // A click in the window means it's in use: leaving it no longer closes it.
                vec![Cmd::StopTrack, Cmd::OpenOverlay]
            } else { vec![] }
        });
        for c in next { send(c) }
    }
    unsafe { CallNextHookEx(None, code, wp, lp) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chat_lines_as_today_types_them() {
        let typed = |t: &str| { let (text, k) = chat_keys(t); (text.to_string(), k.iter().map(|i| unsafe { i.Anonymous.ki }).filter(|k| !k.dwFlags.contains(KEYEVENTF_KEYUP)).map(|k| k.wVk.0).collect::<Vec<_>>()) };
        assert_eq!(typed("/hideout"), ("/hideout".into(), vec![0x0D]));
        assert_eq!(typed("hello"), ("hello".into(), vec![0x0D, 0x11, 0x41]));
        assert_eq!(typed("@last ty"), ("ty".into(), vec![0x11, 0x0D]));
        assert_eq!(typed("/invite @last"), ("/invite ".into(), vec![0x11, 0x0D, 0x24, 0x24, 0x2E]));
    }
    #[test]
    fn the_wheel_over_the_stash_is_the_games() {
        let game = Rect { x: 100, y: 50, w: 1920, h: 1080 };
        let over = |x, y| over_stash(POINT { x, y }, game);
        assert!(over(400, 500) && over(766, 500));
        assert!(!over(767, 500) && !over(400, 100) && !over(400, 900));
    }
    /// Every key the settings can hold is one Windows takes.
    #[test]
    fn todays_default_keys_all_register() {
        for game in [woke_settings::Game::Poe1, woke_settings::Game::Poe2] {
            let s = woke_settings::Settings::new(game, woke_settings::Book::of(game).default.clone());
            let keys = s.shortcuts();
            assert!(keys.len() > 5);
            for k in keys { assert!(parse_keys(&k.shortcut).is_some(), "{}", k.shortcut) }
        }
    }
    #[test]
    fn hotkeys_read_as_today_writes_them() {
        assert_eq!(parse_keys("Ctrl + Alt + D"), Some((MOD_NOREPEAT | MOD_CONTROL | MOD_ALT, 0x44)));
        assert_eq!(parse_keys("Shift + Space"), Some((MOD_NOREPEAT | MOD_SHIFT, 0x20)));
        assert_eq!(parse_keys("F5"), Some((MOD_NOREPEAT, 0x74)));
        assert_eq!(parse_keys("Ctrl + Nope"), None);
        assert_eq!(parse_keys("Ctrl"), None);
    }
}
