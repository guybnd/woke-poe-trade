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
use crate::game_actions::{Ask, Front, GameActions, Kept, Key, Lost, Out, Pc, What, Who};
use crate::touch::{self, Act, Touch};
pub use crate::touch::{HitArea, Rect};
use woke_pages::hover::Button;
use std::cell::Cell;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering};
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
use woke_desktop::{front, snip, turns::Turns};
use woke_pages::Said;
use woke_settings::keys::RESCUE;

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
    /// Not over another program: that one stays as it is.
    OpenOverlay,
    /// The same from the menu by the clock, which any program can be behind.
    OpenFromMenu,
    /// From a window beside the overlay, a tool of the page say, to the overlay itself.
    Front,
    FocusGame,
    /// The overlay is drawn as an open one: where is the mouse?
    MouseAgain { slipped: bool },
    /// The overlay's key, while a site inside a tool has the keyboard: the browser
    /// tells nobody of a key that types something (Shift + Space).
    SiteKey(Option<String>),
    Track { from: (i32, i32), area: Rect, close_px: f64, hold: Hold },
    StopTrack,
    /// See [`set_hit_areas`] and [`set_shown_without_focus`].
    HitAreas(Vec<HitArea>),
    ShownWithoutFocus(bool),
    /// See [`ask_keyboard`] and [`give_back_keyboard`].
    AskKeyboard(u32),
    GiveBackKeyboard,
    /// Says when the mouse goes in and out of here, with the game in front too.
    Zone(Option<Rect>),
    RestoreClipboard(bool),
    /// Types a chat line or a stash search, in its turn: [`Event::Lost`] when it
    /// can't go out in time. `idle`: once the player stops typing, so it never
    /// lands in the middle of a message or a held key. `version`: the same text
    /// in another one is a line of its own, not a double click.
    Line { what: What, idle: bool, version: Option<String>, who: Who },
    /// Ctrl + wheel turns the stash's tabs, anywhere but over the stash.
    StashScroll(bool),
    /// Every key pressed in the game is written to the log.
    LogKeys(bool),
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
    /// The hit areas under the mouse now, all of them; with the overlay open too.
    MouseOver(Vec<u32>),
    /// A press on a hit area that the game got. One on an area that has the
    /// mouse comes to the window as any click does.
    Pressed { id: u32, right: bool },
    /// The box on a hit area has the keyboard no longer, or didn't get it: it closes.
    KeyboardLost,
    /// The overlay's key, pressed on a site.
    SiteKey,
    /// Alt went down or up in the game, which gets it too; only while there are hit areas.
    Alt(bool),
    /// Alt held to see the game, with a tooltip of ours left over it: only that is to be drawn. Else the whole window goes.
    Peek(bool),
    /// Hotkeys another program holds, or the game's own.
    HotkeysFailed(Vec<String>),
    /// The game never got this line, and won't: whose it was, and why.
    Lost(Lost),
    /// What became of the line with this number ([`type_line`]), once: its keys went
    /// to the game, or why they didn't. The game says nothing about what it did with them.
    Line { number: u32, sent: Result<(), &'static str> },
    Log(String),
    /// A key pressed in the game or the overlay, while the player has "Log keys" on. It never leaves this PC by itself.
    Key(String),
    /// A key pressed outside the game and the overlay, while the player has "Log keys" on. For the
    /// app's own log on screen only, never for a file or a report.
    KeyElsewhere(String),
}

const WM_CMD: u32 = WM_APP + 1;
/// From [`watcher`].
const WM_FRONT: u32 = WM_APP + 2;
const RESCUE_ID: i32 = 1;
const SITE_ID: i32 = 2;
const FIRST_ID: i32 = 10;
const TIMER_ACTIONS: usize = 1;
const TIMER_UNHOOK: usize = 2;
/// While no game is there.
const TIMER_FIND: usize = 3;
const TIMER_WATCH: usize = 4;
const TIMER_PEEK: usize = 5;
const TIMER_SNIP: usize = 6;
/// Alt held alone this long, in ms, hides the overlay until it's let go.
const PEEK_AFTER: u32 = 275;
/// How often the real mouse is looked at while an area of ours has it.
const WATCH: u32 = 250;
/// On every key this app sends, so the listener knows them from the player's.
const OURS: usize = 0x574F_4B45;
/// The game asked to the front is on its way for this long at most.
const COMING: Duration = Duration::from_millis(600);

/// Windows' own number; its bindings keep it with the controls.
const WM_MOUSELEAVE: u32 = 0x02A3;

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

/// What a tool's page asks of the game. False: it wasn't that.
#[allow(dead_code)]
pub fn page_asked(said: &Said) -> bool {
    match said {
        Said::StashSearch(text) => send(Cmd::Line { what: What::Stash(text.clone()), idle: false, version: None, who: Who::Page(None) }),
        Said::Chat { text, at_once, id, version } => send(Cmd::Line { what: chat(text), idle: !at_once, version: version.clone(), who: Who::Page(id.clone()) }),
        _ => return false,
    }
    true
}

fn chat(text: &str) -> What { What::Chat { text: text.into(), send: true } }
/// A chat line for a click on a window the app draws itself, at once.
pub fn send_chat(text: &str, version: Option<String>) { send(Cmd::Line { what: chat(text), idle: false, version, who: Who::App(None) }) }
/// The same for a stash search.
pub fn search_stash(text: &str) { send(Cmd::Line { what: What::Stash(text.into()), idle: false, version: None, who: Who::App(None) }) }

/// Where our window answers the mouse while the game has the keyboard: from the
/// overlay window's top left, in real pixels. Send it only when it changed. An
/// area counts while the window is on screen and the game or the overlay is in
/// front. Empty: every click is the game's at once, and nothing here runs.
#[allow(dead_code)]
pub fn set_hit_areas(areas: &[HitArea]) { send(Cmd::HitAreas(areas.to_vec())) }
/// Keeps the overlay window on screen with the game in front, which keeps the
/// keyboard. Say it once what it shows is drawn. Still hidden with any other
/// program in front.
#[allow(dead_code)]
pub fn set_shown_without_focus(on: bool) { send(Cmd::ShownWithoutFocus(on)) }
/// A box to type in opened on this area after a click there: our window gets the
/// keyboard, and the overlay doesn't open. [`Event::KeyboardLost`] when it can't,
/// and when it ends by itself. The game's hotkeys are off meanwhile.
#[allow(dead_code)]
pub fn ask_keyboard(id: u32) { send(Cmd::AskKeyboard(id)) }
/// The box closed: the game has the keyboard again once no key is down.
#[allow(dead_code)]
pub fn give_back_keyboard() { send(Cmd::GiveBackKeyboard) }
/// The overlay knows that it's open, on its own thread: a move it hears from now on is taken for one over it.
pub fn knows_open() { catcher::AGAIN.opened() }
/// The opened overlay hears where a resting mouse is. `slipped`: its icons moved since it was last asked.
pub fn mouse_again(slipped: bool) { send(Cmd::MouseAgain { slipped }) }

/// A chat line for a click, at once. [`Event::Line`] with the number that comes
/// back says what became of it.
#[allow(dead_code)]
pub fn type_line(text: impl Into<String>) -> u32 {
    static NEXT: AtomicU32 = AtomicU32::new(1);
    let number = NEXT.fetch_add(1, Ordering::Relaxed);
    send(Cmd::Line { what: chat(&text.into()), idle: false, version: None, who: Who::App(Some(number)) });
    number
}

/// The main screen, for what is laid out before a game says where it is.
pub fn screen() -> Rect { let of = |i| unsafe { GetSystemMetrics(i) }; Rect { x: 0, y: 0, w: of(SM_CXSCREEN), h: of(SM_CYSCREEN) } }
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

struct Track { from: (i32, i32), area: Rect, close_px: f64, hold: Hold }

#[derive(Default)]
struct State {
    titles: Vec<String>,
    game: isize,
    overlay: isize,
    friends: Vec<isize>,
    /// Its window went, and moved.
    game_hooks: [isize; 2],
    mouse_hook: Option<HHOOK>,
    key_hook: Option<HHOOK>,
    rect: Rect,
    hotkeys: Vec<Shortcut>,
    registered: usize,
    game_active: bool,
    /// The overlay has the keyboard and mouse.
    open: bool,
    show: bool,
    /// On screen without `show` and without the keyboard.
    quiet: bool,
    touch: Touch,
    /// Our window is in front for a box on one of its areas, not opened.
    typing: bool,
    /// Alt is held to see the game: nothing of ours is on screen.
    peek: bool,
    /// Runs from the press until Alt is let go.
    peek_timer: usize,
    track: Option<Track>,
    zone: Option<Rect>,
    in_zone: bool,
    /// Hears the keyboard and, with Ctrl held, the wheel.
    listener: isize,
    stash_scroll: bool,
    log_keys: bool,
    /// What of them may be named: never what is typed.
    keys_named: woke_desktop::typing::Typing,
    wheel_on: bool,
    /// The overlay stays on screen for a picture of it.
    snip: snip::Hold,
    snip_timer: usize,
    /// The key that went down last, until it's let go.
    down: u16,
    /// The overlay is open, but Windows refused it the front and the player is still
    /// in the game: the hotkeys work and the game takes what is typed.
    kept: bool,
    /// The game was asked to the front then.
    asked_front: Option<Instant>,
    unhook_timer: usize,
    /// The stay-open check's key left Ctrl held at the press, so a second D isn't a
    /// plain D in the game. It's let go as the overlay opens, for plain clicks there.
    ctrl_kept: bool,
    /// Left Alt let go for a copy (3.30 copies nothing on Ctrl+Alt+C).
    alt_released: bool,
}

thread_local!(static S: Turns<State, Came> = Turns::new(State::default()));
/// Short borrows only, with no call of Windows' and nothing sent inside: Windows calls back into the hooks
/// from within many calls. tools/test/source.test.mjs holds it to that. A call that comes all the same waits, see [`Came`].
#[track_caller]
fn with<R>(f: impl FnOnce(&mut State) -> R) -> R { S.with(|s| s.with(f, Came::now)) }

/// What Windows calls this thread with, also in the middle of a call of its own.
#[derive(Clone, Copy)]
enum Came {
    Event { ev: u32, w: isize, obj: i32 },
    Mouse { m: u32, at: POINT, data: u32 },
    /// Left Alt, during a copy.
    Alt { down: bool, sent: bool },
}
impl Came {
    fn now(self) {
        match self {
            Came::Event { ev, w, obj } => win_event(ev, hwnd(w), obj),
            Came::Mouse { m, at, data } => mouse(m, at, data),
            Came::Alt { down, sent } => left_alt(down, sent),
        }
    }
    /// Now, or as soon as the state is free: then the log names it, once for each kind.
    fn take(self) {
        static TOLD: [AtomicBool; 3] = [const { AtomicBool::new(false) }; 3];
        let Some(by) = S.with(|s| s.came(self, Came::now)) else { return };
        let (n, what) = match self {
            Came::Event { ev, .. } => (0, format!("event {ev:#x}")),
            Came::Mouse { m, .. } => (1, format!("mouse message {m:#x}")),
            Came::Alt { .. } => (2, "Alt".into()),
        };
        if !TOLD[n].swap(true, Ordering::Relaxed) { log(format!("Windows called in the middle of platform.rs:{}: {what}. It waited its turn", by.line())) }
    }
}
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
        let mut pc = Windows { start: Instant::now() };
        let mut actions = GameActions::default();
        // Ticks while something is on its way to the game or back, and how often.
        let (mut timer, mut every) = (0usize, None);
        let (mut watch_timer, mut watch_every) = (0usize, None);
        let mut find_timer = 0usize;
        woke_background::log::game_runs(false);
        find_game();
        wake();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            if gpui::wakes::on() { count_wake(&msg, [("game", find_timer), ("touch", watch_timer), ("actions", timer)]) }
            match msg.message {
                WM_CMD => {
                    loop {
                        let Some(c) = CMDS.lock().unwrap().pop_front() else { break };
                        command(c, &mut actions, &mut pc);
                    }
                }
                WM_HOTKEY => {
                    let id = msg.wParam.0 as i32;
                    if id == RESCUE_ID { rescue() }
                    else if id == SITE_ID { emit(Event::SiteKey) }
                    else if let Some(hk) = with(|s| s.hotkeys.get((id - FIRST_ID) as usize).cloned()) {
                        pressed(&hk, &mut actions, &mut pc);
                        log(format!("hotkey {}", hk.shortcut));
                    }
                }
                WM_FRONT => look_front(),
                // An item is here the moment the game wrote it; the timer ends a copy that never came.
                WM_CLIPBOARDUPDATE => done(actions.tick(&mut pc)),
                WM_TIMER if timer != 0 && msg.wParam.0 == timer => done(actions.tick(&mut pc)),
                WM_TIMER if msg.wParam.0 == with(|s| s.unhook_timer) => {
                    let _ = KillTimer(None, with(|s| std::mem::take(&mut s.unhook_timer)));
                    if let Some(h) = with(|s| s.key_hook.take()) { let _ = UnhookWindowsHookEx(h); }
                }
                WM_TIMER if watch_timer != 0 && msg.wParam.0 == watch_timer => watch(),
                WM_TIMER if with(|s| s.peek_timer != 0 && s.peek_timer == msg.wParam.0) => peek_tick(),
                WM_INPUT => {
                    let key = on_input(HRAWINPUT(msg.lParam.0 as *mut _));
                    if let Some((vk, down, false, _)) = key { snip_key(vk, down) }
                    if let Some((vk, down, ours, right)) = key.filter(|_| with(|s| s.log_keys)) {
                        let line = format!("{} {}{}", key_for_log(vk, down, right), if down { "down" } else { "up" }, if ours { ", sent by the app" } else { "" });
                        let fg = GetForegroundWindow().0 as isize;
                        // Not the sign-in window either: what is typed there is nobody's.
                        emit(if ours || with(|s| fg != 0 && (fg == s.game || fg == s.overlay)) { Event::Key(line) } else { Event::KeyElsewhere(line) });
                    }
                    // In the overlay or another program the rest isn't about the game.
                    if let Some((vk, down, ours, right)) = key.filter(|_| with(|s| s.game_active || s.kept)) {
                        actions.key(vk, down, ours, pc.now());
                        if vk == VK_MENU.0 && !ours { touched(with(|s| s.touch.alt(down))) }
                        if !ours && !with(|s| s.open) { peek_key(vk, down, right) }
                    }
                    DispatchMessageW(&msg);
                }
                WM_TIMER if with(|s| s.snip_timer != 0 && s.snip_timer == msg.wParam.0) => snip_tick(),
                WM_TIMER if find_timer != 0 && msg.wParam.0 == find_timer => {
                    if with(|s| s.game) == 0 { find_game() }
                }
                _ => { let _ = TranslateMessage(&msg); DispatchMessageW(&msg); }
            }
            if !with(|s| s.game_active || s.kept) { actions.keys_unseen() }
            match (with(|s| s.game) == 0, find_timer) {
                (true, 0) => find_timer = SetTimer(None, TIMER_FIND, 2000, None),
                (false, t) if t != 0 => { let _ = KillTimer(None, std::mem::take(&mut find_timer)); }
                _ => {}
            }
            let watched = with(|s| s.touch.watch());
            if watched != watch_every {
                if watch_timer != 0 { let _ = KillTimer(None, std::mem::take(&mut watch_timer)); }
                if let Some(t) = watched { watch_timer = SetTimer(None, TIMER_WATCH, t, None) }
                watch_every = watched;
            }
            let next = actions.wait();
            if next != every {
                if timer != 0 { let _ = KillTimer(None, std::mem::take(&mut timer)); }
                if let Some(t) = next { timer = SetTimer(None, TIMER_ACTIONS, t.as_millis() as u32, None) }
                every = next;
            }
        }
    }
}

/// For `WOKE_WAKES`: which message it was, never what was in it.
fn count_wake(msg: &MSG, timers: [(&str, usize); 3]) {
    let what = match msg.message {
        WM_CMD => "command",
        WM_FRONT => "someone else in front",
        WM_INPUT => "key or wheel",
        WM_HOTKEY => "hotkey",
        WM_CLIPBOARDUPDATE => "clipboard",
        WM_TIMER => return gpui::wakes::count(&format!("platform: timer {}", timers.iter().find(|t| t.1 == msg.wParam.0).map_or("other", |t| t.0))),
        m => return gpui::wakes::count(&format!("platform: message {m:#x}")),
    };
    gpui::wakes::count(&format!("platform: {what}"));
}

/// What came of the game's keys.
fn done(list: Vec<Out>) {
    for o in list {
        match o {
            // The player went elsewhere during the copy: nothing of ours opens there.
            Out::Item(a, _) | Out::NoItem(a) if elsewhere() => log(format!("the item for {} is dropped: another program is in front", a.target)),
            Out::Item(a, text) => {
                stop_track();
                emit(Event::ItemText { target: a.target, focus_overlay: a.focus_overlay, text, at: a.at, pressed: a.pressed });
                if a.focus_overlay { open_overlay() }
            }
            Out::NoItem(a) => emit(Event::ItemFailed { target: a.target, at: a.at }),
            Out::Lost(l) => emit(Event::Lost(l)),
            Out::Line(number, sent) => emit(Event::Line { number, sent }),
            Out::Log(line) => log(line),
        }
    }
}

fn command(c: Cmd, actions: &mut GameActions, pc: &mut Windows) {
    match c {
        // The game may have been found before the window was made: place it over the game now.
        Cmd::Overlay(h) => { with(|s| { s.overlay = h; s.rect = Rect::default() }); clicks::OVERLAY.store(h, Ordering::SeqCst); bare(); click_through(true); place(); }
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
            let picked = woke_settings::keys::pick(list);
            // Every save of the settings comes by here, also one right after a tool is left for the
            // game. A key pressed while they're all let go and taken again would be the game's.
            if with(|s| s.hotkeys == picked.keep) { return }
            unregister();
            with(|s| s.hotkeys = picked.keep);
            for k in &picked.reserved { log(format!("hotkey {k} is the game's own, so it stays off")) }
            for k in &picked.clash { log(format!("hotkey {k} is on more than one action; only one works")) }
            if with(|s| s.game_active || s.kept) { register() }
        }
        Cmd::Show(on) => { with(|s| s.show = on); place(); }
        Cmd::OpenOverlay => open_overlay(),
        Cmd::OpenFromMenu => open_now(),
        Cmd::Front => {
            let fg = unsafe { GetForegroundWindow() }.0 as isize;
            if with(|s| s.open && s.friends.contains(&fg)) { force_foreground(hwnd(with(|s| s.overlay))); }
        }
        Cmd::FocusGame => focus_game(),
        Cmd::MouseAgain { slipped } => if with(|s| s.open) { catcher::mouse_again(slipped) },
        // Late, with the game in front again: its own hotkeys are on.
        Cmd::SiteKey(key) => site_key(key.filter(|_| with(|s| s.open))),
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
        Cmd::HitAreas(list) => {
            let (at, down) = (mouse_at(), buttons_down());
            touched(with(|s| s.touch.areas(&list, at, &down, clock())));
        }
        Cmd::ShownWithoutFocus(on) => if with(|s| std::mem::replace(&mut s.quiet, on)) != on { place() },
        Cmd::AskKeyboard(id) => {
            touched(with(|s| s.touch.ask(id, clock())));
            // At once, unless a key is held.
            watch_keys();
        }
        Cmd::GiveBackKeyboard => { with(|s| s.touch.done(clock())); watch_keys() }
        Cmd::Line { what, idle, version, who } => {
            if !idle { shut_kept() }
            done(actions.asked(what, idle, version.as_deref(), who, pc))
        }
        Cmd::LogKeys(on) => { with(|s| { s.log_keys = on; s.keys_named = Default::default() }); hear_keys() }
        Cmd::StashScroll(on) => { with(|s| s.stash_scroll = on); listen() }
        Cmd::RestoreClipboard(on) => actions.restore = on,
    }
}

/// The low-level mouse hook runs only while a check is tracked or pinned, or the
/// dock is on screen with places to click. It never waits for the drawing thread.
fn hook_mouse() {
    if with(|s| s.mouse_hook.is_some()) { return }
    let h = unsafe { SetWindowsHookExW(WH_MOUSE_LL, Some(on_mouse), None, 0) }.ok();
    with(|s| s.mouse_hook = h);
}
fn unhook_mouse() {
    let hook = with(|s| if s.track.is_none() && s.zone.is_none() && !s.touch.live() { s.mouse_hook.take() } else { None });
    if let Some(h) = hook { unsafe { let _ = UnhookWindowsHookEx(h); } }
}
fn stop_track() {
    with(|s| s.track = None);
    unhook_mouse();
}

// ---- The dock's places, while the game has the keyboard ----

/// For [`Touch`], which counts in ms.
fn clock() -> f64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_secs_f64() * 1000.
}
/// From the window's top left, as the areas are.
fn in_window(p: POINT) -> (i32, i32) { with(|s| (p.x - s.rect.x, p.y - s.rect.y)) }
fn mouse_at() -> (i32, i32) {
    let mut p = POINT::default();
    unsafe { let _ = GetCursorPos(&mut p); }
    in_window(p)
}
fn buttons_down() -> Vec<Button> {
    [(VK_LBUTTON, Button::Left), (VK_RBUTTON, Button::Right), (VK_MBUTTON, Button::Other(0)), (VK_XBUTTON1, Button::Other(1)), (VK_XBUTTON2, Button::Other(2))]
        .into_iter().filter(|(vk, _)| unsafe { GetAsyncKeyState(vk.0 as i32) } < 0).map(|b| b.1).collect()
}
/// Called from the hook too, so nothing in here waits.
fn touched(acts: Vec<Act>) {
    for a in acts {
        match a {
            // The catcher follows below. The window itself lets every click through.
            Act::Take | Act::Give => {}
            Act::Over(ids) => emit(Event::MouseOver(ids)),
            Act::Pressed { id, right } => emit(Event::Pressed { id, right }),
            Act::TakeKeys => if !elsewhere() { force_foreground(hwnd(with(|s| s.overlay))); },
            Act::GiveKeys => keys_to_game(),
            Act::KeysLost => emit(Event::KeyboardLost),
            Act::Alt(down) => emit(Event::Alt(down)),
        }
    }
    catcher::follow();
    if with(|s| s.touch.live()) { hook_mouse() } else { unhook_mouse() }
}
/// Who is in front or what is shown may have changed.
fn touch_state() {
    let (front, shown) = with(|s| (if s.open { touch::Front::Open } else if s.typing { touch::Front::Typing } else if s.game_active { touch::Front::Game } else { touch::Front::Away }, s.overlay != 0 && (s.show || s.quiet) && !gone(s)));
    let (at, down) = (mouse_at(), buttons_down());
    touched(with(|s| s.touch.state(front, shown, at, &down, clock())));
}
/// The game gets the keyboard from a box, unless the player is somewhere else by now.
fn keys_to_game() {
    let (game, overlay, open) = with(|s| (s.game, s.overlay, s.open));
    let fg = unsafe { GetForegroundWindow() }.0 as isize;
    if open || game == 0 || fg != overlay && fg != 0 { return }
    with(|s| s.asked_front = Some(Instant::now()));
    force_foreground(hwnd(game));
}
fn watch_keys() {
    let down = |vk: u16| unsafe { GetAsyncKeyState(vk as i32) } < 0;
    // The keys only: the first few are the mouse's buttons.
    let any = with(|s| s.touch.typing()) && (0x08..0xFF).any(down);
    let alt = down(VK_MENU.0);
    touched(with(|s| s.touch.keys(any, alt, clock())));
}
/// An area has the mouse: does it still? And did the window hear that it hasn't?
fn watch() {
    // The mouse is on the dock: no update restarts the app now.
    if catcher::ON.load(Ordering::SeqCst) { crate::updates::used() }
    let acts = { let at = mouse_at(); with(|s| s.touch.check(at, clock())) };
    if !acts.is_empty() {
        log("clicks go back to the game: the mouse is off every area and no hook said so");
        // Windows dropped the hook: it's put in again.
        if let Some(h) = with(|s| s.mouse_hook.take()) { unsafe { let _ = UnhookWindowsHookEx(h); } }
    }
    touched(acts);
    watch_keys();
}

/// Over the place under the mouse, while the game has the keyboard, lies a small
/// window nobody sees. It takes the clicks there and hands them to the overlay,
/// which lets every real click through. So a click never makes Windows turn to
/// the overlay's thread, and the game keeps the keyboard; and with that thread
/// hung, only the place itself is dead: this one belongs to the platform thread.
mod catcher {
    use super::*;
    use windows::Win32::Graphics::Gdi::{BLACK_BRUSH, GetStockObject, HBRUSH, MapWindowPoints};
    thread_local!(static AT: Cell<(isize, Option<Rect>)> = const { Cell::new((0, None)) });
    /// The mouse on a place is on the window here, not on the overlay's.
    pub static ON: AtomicBool = AtomicBool::new(false);
    /// What the overlay has yet to take, one [`HANDED`] for each. Of moves only the
    /// newest since the last button waits, not the hundreds behind a slow drawing.
    static WAITING: Mutex<VecDeque<(u32, usize, isize)>> = Mutex::new(VecDeque::new());
    pub const HANDED: u32 = WM_APP + 0x3A1;
    pub static AGAIN: woke_desktop::again::Again = woke_desktop::again::Again::new();
    /// What the overlay shows as the mouse's pointer.
    static POINTER: AtomicIsize = AtomicIsize::new(0);

    fn overlay() -> HWND { hwnd(clicks::OVERLAY.load(Ordering::SeqCst)) }
    fn hand(m: u32, w: usize, l: isize) {
        let mut waiting = WAITING.lock().unwrap_or_else(|e| e.into_inner());
        if m == WM_MOUSEMOVE && let Some(last) = waiting.back_mut().filter(|e| e.0 == m) { return *last = (m, w, l) }
        waiting.push_back((m, w, l));
        if unsafe { PostMessageW(Some(overlay()), HANDED, WPARAM(0), LPARAM(0)) }.is_err() { waiting.pop_back(); }
    }
    /// Where the clicks are ours may have changed.
    pub fn follow() {
        let (mut window, was) = AT.get();
        // A press that landed on it is still down: Windows brings its end here too, as long as it lies there.
        let pressed = window != 0 && unsafe { GetCapture() } == hwnd(window) && !buttons_down().is_empty();
        let (next, from, open) = with(|s| (s.touch.catch(was, pressed), s.rect, s.open));
        if next == was { return }
        unsafe {
            if window == 0 {
                match make() { Ok(w) => window = w.0 as isize, Err(e) => { log(format!("the window for clicks on the dock: {e}")); return } }
            }
            AT.set((window, next));
            match next {
                Some(r) => {
                    ON.store(true, Ordering::SeqCst);
                    let _ = SetWindowPos(hwnd(window), Some(HWND_TOPMOST), from.x + r.x, from.y + r.y, r.w, r.h, SWP_NOACTIVATE | SWP_SHOWWINDOW);
                }
                None => {
                    let _ = ShowWindow(hwnd(window), SW_HIDE);
                    ON.store(false, Ordering::SeqCst);
                    // Its end goes elsewhere: a drag ends here, and nothing was clicked.
                    if pressed && !open { hand(WM_LBUTTONUP, 0, 0xFFFF_FFFF) }
                    // Nothing on it is under the mouse any more. The toolkit only puts a button
                    // out on a move, and an open overlay gets real ones.
                    if !open { hand(WM_MOUSEMOVE, 0, 0xFFFF_FFFF) }
                    hand(WM_MOUSELEAVE, 0, 0);
                }
            }
        }
    }
    /// The overlay has opened. While the game was played it heard nothing of the mouse, and the toolkit
    /// takes a move to where it last saw it for none: what is there now would never know. So it hears that
    /// the mouse was away, and where it is, if nothing lies over it there. The overlay asks for it once it knows
    /// that it's open and has drawn itself so: told sooner, it would take the mouse for one over the game.
    /// Nothing is said to one that has moved since: what a real move opened there stays as it is.
    pub fn mouse_again(slipped: bool) {
        if !AGAIN.wanted(slipped) { return }
        let mut at = POINT::default();
        unsafe {
            if !buttons_down().is_empty() || GetCursorPos(&mut at).is_err() { return }
            let on = WindowFromPoint(at);
            log(format!("the overlay is open, the mouse is on {}", if on == overlay() { "it" } else if on == hwnd(AT.get().0) { "the window for clicks on the dock" } else if on.0 as isize == with(|s| s.game) { "the game" } else { "another window" }));
            if on != overlay() { return }
            let mut on = [at];
            MapWindowPoints(None, Some(overlay()), &mut on);
            let at = (on[0].y as u16 as isize) << 16 | on[0].x as u16 as isize;
            AGAIN.told(at);
            hand(WM_MOUSELEAVE, 0, 0);
            hand(WM_MOUSEMOVE, 0, at);
        }
    }
    unsafe fn make() -> windows::core::Result<HWND> {
        unsafe {
            let class = windows::core::w!("WokeCatcher");
            RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc), lpszClassName: class, hbrBackground: HBRUSH(GetStockObject(BLACK_BRUSH).0), ..Default::default() });
            let w = CreateWindowExW(WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_LAYERED, class, PCWSTR::null(), WS_POPUP, 0, 0, 0, 0, None, None, None, None)?;
            // The least that Windows still counts as there: at 0 clicks go through.
            SetLayeredWindowAttributes(w, COLORREF(0), 1, LWA_ALPHA)?;
            POINTER.store(LoadCursorW(None, IDC_ARROW)?.0 as isize, Ordering::SeqCst);
            Ok(w)
        }
    }
    unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        unsafe {
            match m {
                WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
                WM_SETCURSOR => { SetCursor(Some(HCURSOR(POINTER.load(Ordering::SeqCst) as *mut _))); return LRESULT(1) }
                WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONUP | WM_RBUTTONDOWN | WM_RBUTTONUP | WM_MBUTTONDOWN | WM_MBUTTONUP | WM_XBUTTONDOWN | WM_XBUTTONUP => {
                    let mut at = [POINT { x: l.0 as i16 as i32, y: (l.0 >> 16) as i16 as i32 }];
                    MapWindowPoints(Some(h), Some(overlay()), &mut at);
                    let l = LPARAM((at[0].y as u16 as isize) << 16 | at[0].x as u16 as isize);
                    if matches!(m, WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN | WM_XBUTTONDOWN) { SetCapture(h); }
                    // Windows' own buttons still down, in the low word: a drag goes on until the last.
                    else if m != WM_MOUSEMOVE && w.0 & 0x73 == 0 { let _ = ReleaseCapture(); }
                    hand(m, w.0, l.0);
                    if matches!(m, WM_LBUTTONUP | WM_RBUTTONUP | WM_MBUTTONUP | WM_XBUTTONUP) && w.0 & 0x73 == 0 { follow() }
                    if m == WM_LBUTTONUP { log(format!("click on a place: {}", in_front())) }
                    return LRESULT(if matches!(m, WM_XBUTTONDOWN | WM_XBUTTONUP) { 1 } else { 0 });
                }
                // In the screen's pixels already.
                WM_MOUSEWHEEL | WM_MOUSEHWHEEL => { hand(m, w.0, l.0); return LRESULT(0) }
                _ => {}
            }
            DefWindowProcW(h, m, w, l)
        }
    }
    /// On the overlay's thread: a mouse message handed on, done as if it were a real one.
    pub unsafe fn handed(h: HWND, then: impl Fn(u32, WPARAM, LPARAM) -> LRESULT) -> LRESULT {
        let next = WAITING.lock().unwrap_or_else(|e| e.into_inner()).pop_front();
        let Some((m, w, l)) = next.map(|(m, w, l)| (m, WPARAM(w), LPARAM(l))) else { return LRESULT(0) };
        if m == WM_MOUSELEAVE { return then(m, w, l) }
        unsafe {
            // Windows tells a thread of Shift and its like only along with real input. That record of the keys is
            // only read around here, never written: a Space that closed the overlay and was let go in the game
            // would stay down in it, and the next Shift + Space would count as one held.
            let done = if GetForegroundWindow() == h { then(m, w, l) } else { gpui_platform_windows::with_keys_as_held(|| then(m, w, l)) };
            // The toolkit takes the mouse for a drag. The catcher has it.
            if GetCapture() == h { let _ = ReleaseCapture(); }
            if m == WM_MOUSEMOVE {
                AGAIN.heard(l.0);
                then(WM_SETCURSOR, WPARAM(h.0 as usize), LPARAM((WM_MOUSEMOVE as isize) << 16 | HTCLIENT as isize));
                POINTER.store(GetCursor().0 as isize, Ordering::SeqCst);
            }
            done
        }
    }
}
/// For the log: who has the front, and whether that's the game or the overlay.
fn in_front() -> String {
    let fg = unsafe { GetForegroundWindow() };
    let who = if fg.0.is_null() { "nobody" } else if fg.0 as isize == clicks::OVERLAY.load(Ordering::SeqCst) { "the overlay" } else if fg.0 as isize == now().window { "the game" } else { "another window" };
    format!("in front is {who} ({:#x}), the overlay is {}", fg.0 as isize, if IS_OPEN.load(Ordering::SeqCst) { "open" } else { "shut" })
}

/// Whether clicks go through the window, a style only its own thread can change
/// on it: Windows asks that thread, and waits. So this one asks from a third
/// thread where it mustn't wait. While the game is played it lets them through
/// all along, so a window that hangs then holds none (see `catcher`). Opened, it
/// has them, and one that hangs keeps them until it answers.
mod clicks {
    use super::*;
    pub static OVERLAY: AtomicIsize = AtomicIsize::new(0);
    static THROUGH: AtomicBool = AtomicBool::new(true);
    static CHANGING: Mutex<()> = Mutex::new(());
    static HELPER: OnceLock<std::thread::Thread> = OnceLock::new();

    /// Waits for the window's thread.
    pub fn now(through: bool) {
        THROUGH.store(through, Ordering::SeqCst);
        apply();
    }
    pub fn soon(through: bool) {
        THROUGH.store(through, Ordering::SeqCst);
        HELPER.get_or_init(|| std::thread::Builder::new().name("clicks".into()).stack_size(256 << 10).spawn(|| loop { std::thread::park(); apply() }).unwrap().thread().clone()).unpark();
    }
    fn apply() {
        // Windows waits for the window's thread in here, and may call this one meanwhile with who is in
        // front now. The loop below sees what that asked for; the lock would never come free.
        thread_local!(static IN: Cell<bool> = const { Cell::new(false) });
        if IN.replace(true) { return }
        change();
        IN.set(false);
    }
    fn change() {
        let _one = CHANGING.lock().unwrap_or_else(|e| e.into_inner());
        let ov = OVERLAY.load(Ordering::SeqCst);
        if ov == 0 { return }
        loop {
            let on = THROUGH.load(Ordering::SeqCst);
            unsafe {
                let ex = GetWindowLongPtrW(hwnd(ov), GWL_EXSTYLE);
                // Only while the game is played. There a click would take the front from it
                // before the window is even asked (WM_MOUSEACTIVATE); the open overlay takes
                // it back from a tool's browser window with a click.
                let (t, l) = ((WS_EX_TRANSPARENT | WS_EX_NOACTIVATE).0 as isize, WS_EX_LAYERED.0 as isize);
                let next = if on { ex | l | t } else { (ex | l) & !t };
                if next != ex { SetWindowLongPtrW(hwnd(ov), GWL_EXSTYLE, next); let _ = SetLayeredWindowAttributes(hwnd(ov), COLORREF(0), 255, LWA_ALPHA); }
            }
            if THROUGH.load(Ordering::SeqCst) == on { return }
        }
    }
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
        // All of that title: a folder can have the game's name too.
        let mut last = None;
        while let Ok(h) = unsafe { FindWindowExW(None, last, None, PCWSTR(wide.as_ptr())) } && !h.is_invalid() {
            if front::is_one(&named(h), unsafe { GetForegroundWindow() } == h) {
                set_game(h);
                on_foreground();
                return;
            }
            last = Some(h);
        }
    }
}
/// A window's title, and whether one of the game's programs has it. Yes too when
/// Windows doesn't say.
fn named(w: HWND) -> front::Named { front::Named { title: title_of(w), real: program_of(w).is_none_or(|exe| woke_install::rules::is_game(&exe)) } }
fn program_of(w: HWND) -> Option<String> {
    use windows::Win32::System::Threading::{OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW};
    let (mut path, mut n) = ([0u16; 1024], 1024);
    unsafe {
        let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process_of(w)).ok()?;
        let got = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, windows::core::PWSTR(path.as_mut_ptr()), &mut n);
        let _ = CloseHandle(p);
        got.ok()?;
    }
    String::from_utf16_lossy(&path[..n as usize]).rsplit('\\').next().map(Into::into)
}
fn process_of(w: HWND) -> u32 {
    let mut id = 0;
    unsafe { GetWindowThreadProcessId(w, Some(&mut id)) };
    id
}
/// The player went to this window: is it the game from now on? As when it was
/// started twice, or a folder of its name was taken for it.
fn follow(w: HWND) {
    let game = hwnd(with(|s| s.game));
    // A window of ours is never the game, and it would answer from its own thread: one that hangs would hold
    // this one, with the hotkeys and the mouse hook.
    if w.0.is_null() || w == game || process_of(w) == std::process::id() { return }
    let title = title_of(w);
    if !with(|s| s.titles.contains(&title)) { return }
    let old = (!game.0.is_null() && unsafe { IsWindow(Some(game)) }.as_bool()).then(|| named(game));
    if front::follows(old.as_ref(), &named(w)) { set_game(w) }
}
/// Another program has the front: not the game, nobody, or any window of this app.
fn elsewhere() -> bool {
    let fg = unsafe { GetForegroundWindow() };
    !fg.0.is_null() && !in_game_or_ours() && process_of(fg) != std::process::id()
}
fn in_game_or_ours() -> bool {
    let fg = unsafe { GetForegroundWindow() }.0 as isize;
    fg != 0 && with(|s| fg == s.game || fg == s.overlay || s.friends.contains(&fg))
}

fn set_game(w: HWND) {
    if with(|s| std::mem::replace(&mut s.game, w.0 as isize)) == w.0 as isize { return }
    emit(Event::GameFound { title: title_of(w) });
    // One before it, if the player only went to another: its size isn't this one's.
    with(|s| s.rect = Rect::default());
    watcher::again();
    woke_background::log::game_runs(true);
    crate::admin::game(w.0 as isize);
    let mut pid = 0;
    unsafe {
        GetWindowThreadProcessId(w, Some(&mut pid));
        for old in with(|s| std::mem::take(&mut s.game_hooks)) { if old != 0 { let _ = UnhookWinEvent(HWINEVENTHOOK(old as *mut _)); } }
        // From the game's process only, and one for each: a range would bring all that lies between.
        let hooks = [EVENT_OBJECT_DESTROY, EVENT_OBJECT_LOCATIONCHANGE].map(|ev| SetWinEventHook(ev, ev, None, Some(on_win_event), pid, 0, WINEVENT_OUTOFCONTEXT).0 as isize);
        with(|s| s.game_hooks = hooks);
    }
}

unsafe extern "system" fn on_win_event(_h: HWINEVENTHOOK, ev: u32, w: HWND, obj: i32, _c: i32, _t: u32, _ms: u32) { Came::Event { ev, w: w.0 as isize, obj }.take() }
fn win_event(ev: u32, w: HWND, obj: i32) {
    let game = with(|s| s.game);
    gpui::wakes::count(match ev { EVENT_OBJECT_DESTROY => "event: gone", EVENT_OBJECT_LOCATIONCHANGE => "event: moved", _ => "event: front" });
    match ev {
        EVENT_SYSTEM_FOREGROUND | EVENT_SYSTEM_MINIMIZEEND => {
            // The event's own window may not be in front yet, or no more.
            if game == 0 || w == unsafe { GetForegroundWindow() } { follow(w) }
            on_foreground();
        }
        EVENT_OBJECT_LOCATIONCHANGE if w.0 as isize == game && obj == OBJID_WINDOW.0 => place(),
        EVENT_OBJECT_DESTROY if w.0 as isize == game && obj == OBJID_WINDOW.0 => game_gone(),
        _ => {}
    }
}
/// Puts right what no event told, see `front::missed`.
fn look_front() {
    if with(|s| s.game) == 0 { return }
    let fg = unsafe { GetForegroundWindow() }.0 as isize;
    watcher::seen(fg);
    if !with(|s| s.snip.watches()) { follow(hwnd(fg)) }
    let (who, seen, snips) = with(|s| (
        if fg == 0 { front::Front::Nobody } else if fg == s.game { front::Front::Game } else if fg == s.overlay || s.friends.contains(&fg) { front::Front::Ours } else { front::Front::Other },
        front::Seen { game: s.game_active, open: s.open, kept: s.kept, typing: s.typing },
        s.snip.watches(),
    ));
    if snips || !front::missed(who, seen) { return }
    log(format!("no event told who is in front: {who:?}, the app had {seen:?}"));
    on_foreground();
}
/// Looks who is in front, only while there is a game and with the look at its log
/// (`woke_base::pulse`): one read of a number each time. The platform thread hears of
/// it when it's someone else than that thread last saw, twice within 15 ms, so one on
/// its way is mostly left alone; if not, that thread finds nothing amiss. Today's app
/// looks every 83 ms; here a change nobody told of is put right within 250: 220 and at
/// most 14 later to share a waking, then 15.
mod watcher {
    use super::*;
    use woke_base::pulse;
    const EVERY: Duration = Duration::from_millis(220);
    const AGAIN: Duration = Duration::from_millis(15);
    const NAME: &str = "front look";
    static SEEN: AtomicIsize = AtomicIsize::new(-1);
    static ON: AtomicBool = AtomicBool::new(false);
    static LOOK: OnceLock<pulse::Look> = OnceLock::new();

    pub fn seen(front: isize) { SEEN.store(front, Ordering::Relaxed) }
    /// A game was found.
    pub fn again() {
        // To measure what the look costs. Without it a change Windows doesn't tell of is missed.
        if std::env::var_os("WOKE_NO_FRONT_LOOK").is_some() { return }
        seen(-1);
        ON.store(true, Ordering::Relaxed);
        LOOK.get_or_init(|| {
            let mut odd = None;
            pulse::look(NAME, move || {
                if !ON.load(Ordering::Relaxed) { return None }
                let fg = unsafe { GetForegroundWindow() }.0 as isize;
                let before = odd.take();
                if fg == SEEN.load(Ordering::Relaxed) { return Some(EVERY) }
                if before != Some(fg) { odd = Some(fg); return Some(AGAIN) }
                let _ = unsafe { PostThreadMessageW(super::THREAD.load(Ordering::SeqCst), WM_FRONT, WPARAM(0), LPARAM(0)) };
                Some(EVERY)
            })
        });
        pulse::again(NAME);
    }
    pub fn stop() { ON.store(false, Ordering::Relaxed) }
}
fn game_gone() {
    watcher::stop();
    woke_background::log::game_runs(false);
    crate::admin::game(0);
    with(|s| s.snip.back());
    with(|s| { s.game = 0; s.game_active = false; s.open = false; s.kept = false; s.typing = false; s.rect = Rect::default() });
    stop_track();
    unregister();
    site_key(None);
    listen();
    place();
    emit(Event::GameGone);
}

fn on_foreground() {
    let fg = unsafe { GetForegroundWindow() }.0 as isize;
    watcher::seen(fg);
    let (game, overlay, was_game, was_open) = with(|s| (s.game, s.overlay, s.game_active, s.open));
    let is_game = game != 0 && fg == game;
    let mut friends = with(|s| s.friends.clone());
    friends.retain(|w| unsafe { IsWindow(Some(hwnd(*w))) }.as_bool());
    with(|s| s.friends = friends.clone());
    let is_overlay = overlay != 0 && fg == overlay || friends.contains(&fg);
    if snipping(is_game, is_overlay, was_game, was_open || with(|s| s.typing)) { return }
    // Nobody has it, or not yet: the game was the last, and stays that until a window
    // has it. Its hotkeys are the way back, see `game_from_nobody`.
    let (kept, asked) = with(|s| (s.kept, s.asked_front.is_some()));
    // Windows may tell of the game once more right after it refused the overlay.
    if is_game && front::told_again(kept, asked) { return place() }
    if fg == 0 && (was_game || kept) && !unsafe { IsIconic(hwnd(game)) }.as_bool() { return place() }
    if kept { with(|s| s.kept = false); if !is_game { unregister() } }
    // The overlay covers the whole game: in front, it would take their clicks.
    if fg == overlay {
        for w in friends { unsafe { let _ = SetWindowPos(hwnd(w), Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS); } }
    }
    // In front for a box on the dock: that doesn't open it.
    let typing = fg == overlay && overlay != 0 && !was_open && with(|s| s.touch.typing());
    let was_typing = with(|s| std::mem::replace(&mut s.typing, typing));
    let open = is_overlay && !typing;
    if is_game == was_game && open == was_open && typing == was_typing { place(); return }
    with(|s| { s.game_active = is_game; s.open = open });
    if was_open != open { click_through(!open) }
    // Asked by us, there is a line of who did it before this one.
    if was_open && !open && !with(|s| s.asked_front).is_some_and(|t| t.elapsed() < COMING) { log(format!("the overlay lost the front unasked, to {}", if is_game { "the game" } else if fg == 0 { "nobody" } else { "another program" })) }
    if !open { site_key(None) }
    if is_game != was_game { if is_game { register() } else { unregister() } }
    if is_game != was_game || open != was_open { listen() }
    if !is_game && !is_overlay { stop_track() }
    place();
    // Which window took the keyboard, and when, is what tells why a hotkey wasn't heard.
    log(format!("another one in front: {}", in_front()));
    // For the rest of the app the game was in front all along.
    if typing || was_typing && is_game { return }
    emit(Event::Focus { game: is_game, overlay: open });
}

/// The overlay has the keyboard, for the window's own thread.
static IS_OPEN: AtomicBool = AtomicBool::new(false);
/// Over the game's picture, on screen only with something to show while the
/// game or the overlay has focus.
fn place() {
    let (game, overlay, show, last) = with(|s| (s.game, s.overlay, (s.show || s.quiet) && !gone(s) && (s.game_active || s.open || s.typing), s.rect));
    let ov = hwnd(overlay);
    IS_OPEN.store(with(|s| s.open), Ordering::SeqCst);
    touch_state();
    // While the dock is up all game long, a window that hangs mustn't hold this thread.
    let quiet = with(|s| s.quiet);
    let later = if quiet { SWP_ASYNCWINDOWPOS } else { SET_WINDOW_POS_FLAGS(0) };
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
            if overlay != 0 { let _ = SetWindowPos(ov, None, r.x, r.y, r.w, r.h, SWP_NOACTIVATE | SWP_NOZORDER | later); }
            let dpi = GetDpiForWindow(hwnd(game)).max(96);
            emit(Event::GameRect { rect: r, scale: dpi as f32 / 96.0 });
        }
        *NOW.lock().unwrap_or_else(|e| e.into_inner()) = with(|s| Now { window: s.game, game: (s.game != 0).then_some(s.rect), focused: s.game_active, open: s.open });
        if overlay == 0 { return }
        let visible = IsWindowVisible(ov).as_bool();
        if show && !visible {
            crate::overlay::mark("window shown");
            let _ = SetWindowPos(ov, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW | later);
        } else if !show && visible {
            if quiet { let _ = ShowWindowAsync(ov, SW_HIDE); } else { let _ = ShowWindow(ov, SW_HIDE); }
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
        // A click on the dock with the game in front: the game keeps the keyboard.
        if msg == WM_MOUSEACTIVATE && !IS_OPEN.load(Ordering::SeqCst) {
            log(format!("the overlay ({:#x}) got a real click while shut: {}", h.0 as isize, in_front()));
            return LRESULT(MA_NOACTIVATE as isize);
        }
        if msg == WM_ACTIVATE && w.0 & 0xFFFF != 0 && !IS_OPEN.load(Ordering::SeqCst) { log(format!("the overlay ({:#x}) is made active while shut: {}", h.0 as isize, in_front())) }
        if msg == catcher::HANDED { return unsafe { catcher::handed(h, |m, w, l| DefSubclassProc(h, m, w, l)) } }
        if msg == WM_MOUSEMOVE { catcher::AGAIN.heard(l.0) }
        // The real mouse is over the catcher: that's no leaving.
        if msg == WM_MOUSELEAVE && catcher::ON.load(Ordering::SeqCst) { return LRESULT(0) }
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

fn click_through(on: bool) { clicks::now(on) }

// ---- Focus ----

/// False: Windows refused.
fn force_foreground(target: HWND) -> bool {
    unsafe {
        let me = GetCurrentThreadId();
        let fg = GetWindowThreadProcessId(GetForegroundWindow(), None);
        let attach = fg != 0 && fg != me && AttachThreadInput(me, fg, true).as_bool();
        let given = SetForegroundWindow(target).as_bool();
        let _ = BringWindowToTop(target);
        if attach { let _ = AttachThreadInput(me, fg, false); }
        if !given { log(format!("Windows refused to change who is in front: {}", in_front())) }
        given
    }
}

/// The player may have gone to another program since they asked for it.
fn open_overlay() {
    if elsewhere() { return log(format!("the overlay stays shut: {}", in_front())) }
    open_now()
}
/// For examples/acts.rs: Windows refuses the overlay the front from now on, or no longer.
pub static REFUSES: AtomicBool = AtomicBool::new(false);
fn open_now() {
    let (ov, open) = with(|s| (s.overlay, s.open));
    if ov == 0 || open && !with(|s| s.kept) { return }
    if with(|s| std::mem::take(&mut s.ctrl_kept)) && unsafe { GetAsyncKeyState(VK_CONTROL.0 as i32) } < 0 { send_keys(&[key(0x11, false)]); }
    // Clickable and on screen before it's focused.
    with(|s| { s.open = true; s.show = true; s.game_active = false; s.typing = false; s.kept = false; s.asked_front = None });
    click_through(false);
    unregister();
    listen();
    place();
    let given = !REFUSES.load(Ordering::Relaxed) && force_foreground(hwnd(ov));
    let (game, fg) = (with(|s| s.game), unsafe { GetForegroundWindow() }.0 as isize);
    // Nobody in front: the game had it last, and the hotkeys are the way back to it.
    if game != 0 && (fg == game || fg == 0 && !given) {
        with(|s| s.kept = true);
        register();
    } else if !given && elsewhere() {
        // It would lie over that program and take its clicks.
        return on_foreground()
    }
    // Looked at once more, should Windows have said yes and done nothing.
    watcher::seen(-1);
    if !open { emit(Event::Focus { game: false, overlay: true }) }
}

/// A line is on its way to the game, and the overlay is open over it without the
/// front: it shuts first, as it does with the front.
fn shut_kept() { if with(|s| s.kept) { focus_game() } }

fn focus_game() { give_back(false) }
/// `stuck`: the overlay's thread may be what hangs, so nothing here waits for it.
fn give_back(stuck: bool) {
    let (game, open) = with(|s| (s.game, s.open));
    if !open || game == 0 { return }
    // The player went to another program: it stays in front, the overlay just goes.
    if elsewhere() { return on_foreground() }
    with(|s| s.asked_front = Some(Instant::now()));
    if stuck { clicks::soon(true) } else { click_through(true) }
    // It never left the front, so Windows has nothing to say.
    if with(|s| s.kept) && unsafe { GetForegroundWindow() }.0 as isize == game { return on_foreground() }
    // Joining the front window's thread waits for it: only when Windows won't have it otherwise.
    if !(stuck && unsafe { SetForegroundWindow(hwnd(game)) }.as_bool()) { force_foreground(hwnd(game)); }
    // The rest follows from Windows saying the game has focus (on_foreground).
}

/// A click on another program's overlay that refuses the front leaves it to nobody,
/// with the game the last that had it: no key reaches the game then. Windows gives
/// it back only after a hotkey of ours or a click on a window of ours (measured with
/// examples/front.rs). Attaching to the game's thread would work without, but then a
/// game that hangs holds us too. False: refused. With a window in front nothing is asked
/// (a box of ours may be giving the keyboard back right now).
fn game_from_nobody() -> bool {
    let game = with(|s| if s.game_active || s.kept { s.game } else { 0 });
    if game == 0 || !unsafe { GetForegroundWindow() }.0.is_null() { return true }
    let given = unsafe { SetForegroundWindow(hwnd(game)) }.as_bool();
    if given { with(|s| s.asked_front = Some(Instant::now())) }
    log(format!("nobody had the front, so the game was asked back: SetForegroundWindow returned {given}"));
    given
}

fn tap(vk: u16) -> [INPUT; 2] { [key(vk, true), key(vk, false)] }

/// The calls the game's own actions need. On this thread only.
struct Windows { start: Instant }
impl Pc for Windows {
    fn now(&self) -> Duration { self.start.elapsed() }
    fn front(&self) -> Front {
        let fg = unsafe { GetForegroundWindow() }.0 as isize;
        let (game, overlay, open, friend, asked) = with(|s| (s.game, s.overlay, s.open, s.friends.contains(&fg), s.asked_front));
        let down = |vk: VIRTUAL_KEY| unsafe { GetAsyncKeyState(vk.0 as i32) } < 0;
        // With the Windows key held, keys are Windows' own shortcuts.
        if down(VK_LWIN) || down(VK_RWIN) { return Front::Other }
        // Still open: on_foreground has yet to hear of it, or the overlay is about to come.
        if game != 0 && fg == game { return if open && !with(|s| s.kept) { Front::Coming } else { Front::Game } }
        if fg != 0 && (fg == overlay || friend) { return Front::Overlay }
        if fg == 0 && game != 0 && with(|s| s.game_active || s.kept) && asked.is_none_or(|t| t.elapsed() >= COMING) { return Front::Nobody }
        if game != 0 && (fg == 0 || asked.is_some_and(|t| t.elapsed() < COMING)) { Front::Coming } else { Front::Other }
    }
    fn game_to_front(&mut self) -> bool { if with(|s| s.open) { focus_game(); true } else { game_from_nobody() } }
    fn held(&self) -> Vec<u16> {
        [VK_LCONTROL, VK_RCONTROL, VK_LSHIFT, VK_RSHIFT, VK_LMENU, VK_RMENU].into_iter().filter(|k| unsafe { GetAsyncKeyState(k.0 as i32) } < 0).map(|k| k.0).collect()
    }
    fn send(&mut self, keys: &[Key]) -> bool { woke_background::log::soon(); send_keys(&keys.iter().map(|k| key(k.vk, k.down)).collect::<Vec<_>>()) }
    fn copy(&mut self, ctrl_held: bool, alt_held: bool) { copy_keys(ctrl_held, alt_held) }
    fn read(&mut self, whole: bool) -> Option<Kept> { read_clipboard(whole) }
    fn write(&mut self, what: &Kept) -> bool { write_clipboard(what) }
    fn seq(&self) -> u32 { unsafe { GetClipboardSequenceNumber() } }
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
/// A key of the player's while the game has the keyboard. Any other key ends the
/// wait: Alt + D is a hotkey, not a look at the game. So does the right Alt, which
/// types letters on many keyboards.
fn peek_key(vk: u16, down: bool, right: bool) {
    let held = |k: VIRTUAL_KEY| unsafe { GetAsyncKeyState(k.0 as i32) } < 0;
    if vk == VK_MENU.0 && down && !right && !held(VK_SHIFT) && !held(VK_CONTROL) {
        if with(|s| s.peek_timer == 0 && (s.show || s.quiet)) { let t = unsafe { SetTimer(None, TIMER_PEEK, PEEK_AFTER, None) }; with(|s| s.peek_timer = t) }
    } else if down || vk == VK_MENU.0 { peek_over() }
}
/// Goes on while the game is seen: a let go that nobody told of ends it too.
fn peek_tick() {
    if unsafe { GetAsyncKeyState(VK_MENU.0 as i32) } >= 0 { return peek_over() }
    if !with(|s| std::mem::replace(&mut s.peek, true)) { peeked(true) }
}
/// The whole window is away, not only what isn't left over the game.
fn gone(s: &State) -> bool { s.peek && !s.touch.stays() }
fn peeked(on: bool) {
    let (at, down) = (mouse_at(), buttons_down());
    touched(with(|s| s.touch.peek(on, at, &down, clock())));
    if !on || with(|s| s.touch.stays()) { emit(Event::Peek(on)) }
    place();
}
fn peek_over() {
    let (timer, was) = with(|s| (std::mem::take(&mut s.peek_timer), std::mem::take(&mut s.peek)));
    if timer != 0 { let _ = unsafe { KillTimer(None, timer) }; }
    if was { peeked(false) }
}
// ---- The overlay stays for a picture of the screen: crates/desktop, snip.rs ----

fn ticks() -> u64 { unsafe { windows::Win32::System::SystemInformation::GetTickCount64() } }
/// A key of the player's, with the game or the overlay in front.
fn snip_key(vk: u16, down: bool) {
    if !down { return with(|s| if s.down == vk { s.down = 0 }) }
    if with(|s| std::mem::replace(&mut s.down, vk)) == vk || !snip::is_key(vk, snip::held()) || !with(|s| s.game_active || s.open) { return }
    let (now, front) = (ticks(), snip::in_front());
    with(|s| { s.snip.arm(now); s.snip.front(now, &front) });
    snip_later();
}
/// Another window is in front. True: nothing changes for now, as a snipping
/// tool took the keyboard and the overlay is to be in its picture.
fn snipping(game: bool, overlay: bool, was_game: bool, was_overlay: bool) -> bool {
    let (watches, waits) = with(|s| (s.snip.watches(), s.snip.waits()));
    if !watches { return false }
    if game || overlay {
        if waits || game && !was_game {
            with(|s| s.snip.back());
            snip_later();
            // Else it's done with the change that follows.
            if waits && game && was_game { register() }
        }
        return false
    }
    let (now, front) = (ticks(), snip::in_front());
    let stays = with(|s| { s.snip.front(now, &front); (was_game || was_overlay) && s.snip.stays(now) });
    if stays && !waits { unregister(); log(format!("a screen snip: the overlay stays, {front:?} is in front")) }
    snip_later();
    stays
}
fn snip_later() {
    let (old, next) = with(|s| (std::mem::take(&mut s.snip_timer), s.snip.next()));
    if old != 0 { let _ = unsafe { KillTimer(None, old) }; }
    if let Some(at) = next {
        let t = unsafe { SetTimer(None, TIMER_SNIP, at.saturating_sub(ticks()).max(10) as u32, None) };
        with(|s| s.snip_timer = t);
    }
}
fn snip_tick() {
    // Over: what changed meanwhile happens now.
    if with(|s| s.snip.tick(ticks())) { log("the screen snip is over"); on_foreground() }
    snip_later();
}

/// Print Screen counts with the overlay open too. "Log keys" is about every program, as today.
/// Windows' own "Animation effects", which a browser's pages follow too.
pub fn windows_moves() -> bool {
    let mut on = windows::core::BOOL(1);
    let read = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some((&raw mut on).cast()), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)) };
    read.is_err() || on.as_bool()
}
fn hear_keys() { hear(6, with(|s| s.game_active || s.open || s.log_keys)) }
/// Which keys are heard. Called as the game or the overlay gets the keyboard.
fn listen() {
    peek_over();
    let on = with(|s| s.game_active);
    hear_keys();
    hear_wheel(on && with(|s| s.stash_scroll) && unsafe { GetAsyncKeyState(VK_CONTROL.0 as i32) } < 0);
}
/// A key: which, whether it went down, whether this app sent it, and whether it's the right one of two.
fn on_input(h: HRAWINPUT) -> Option<(u16, bool, bool, bool)> {
    let mut raw = RAWINPUT::default();
    let mut size = size_of::<RAWINPUT>() as u32;
    let got = unsafe { GetRawInputData(h, RID_INPUT, Some(&mut raw as *mut _ as *mut _), &mut size, size_of::<RAWINPUTHEADER>() as u32) };
    if got == 0 || got == u32::MAX { return None }
    if raw.header.dwType == RIM_TYPEKEYBOARD.0 {
        let k = unsafe { raw.data.keyboard };
        let down = k.Flags as u32 & RI_KEY_BREAK == 0;
        if k.VKey == VK_CONTROL.0 {
            if !down { with(|s| s.ctrl_kept = false) }
            hear_wheel(down && with(|s| s.game_active && s.stash_scroll));
        }
        return Some((k.VKey, down, k.ExtraInformation == OURS as u32, k.Flags as u32 & RI_KEY_E0 != 0));
    } else if raw.header.dwType == RIM_TYPEMOUSE.0 {
        let m = unsafe { raw.data.mouse.Anonymous.Anonymous };
        if m.usButtonFlags as u32 & RI_MOUSE_WHEEL == 0 { return None }
        let mut at = POINT::default();
        unsafe { let _ = GetCursorPos(&mut at); }
        if !with(|s| s.game_active) || over_stash(at, with(|s| s.rect)) { return None }
        let vk = if (m.usButtonData as i16) < 0 { VK_RIGHT } else { VK_LEFT };
        send_keys(&tap(vk.0));
    }
    None
}
/// The game turns the wheel over an open stash itself.
fn over_stash(at: POINT, game: Rect) -> bool {
    let side = (game.h as f64 * 370. / 600.).round() as i32;
    let (x, y, h) = (at.x - game.x, (at.y - game.y) as f64, game.h as f64);
    x <= side && y > h * 154. / 1600. && y < h * 1192. / 1600.
}

fn rescue() {
    log("rescue hotkey: clicks go back to the game");
    // First, and without waiting for the window: it may be what hangs.
    clicks::soon(true);
    touched(with(|s| s.touch.rescue(clock())));
    stop_track();
    give_back(true);
}

// ---- Hotkeys ----

fn vk_of(k: &str) -> Option<u32> {
    Some(match k {
        "Space" => 0x20, "Enter" => 0x0D, "Tab" => 0x09, "Backspace" => 0x08, "Escape" => 0x1B, "PageUp" => 0x21,
        "PageDown" => 0x22, "End" => 0x23, "Home" => 0x24, "ArrowLeft" => 0x25, "ArrowUp" => 0x26, "ArrowRight" => 0x27,
        "ArrowDown" => 0x28, "Insert" => 0x2D, "Delete" => 0x2E, "Semicolon" => 0xBA, "Equal" => 0xBB, "Comma" => 0xBC,
        "Minus" => 0xBD, "Period" => 0xBE, "Slash" => 0xBF, "Backquote" => 0xC0, "BracketLeft" => 0xDB,
        "Backslash" => 0xDC, "BracketRight" => 0xDD, "Quote" => 0xDE, "CapsLock" => 0x14,
        "NumpadMultiply" => 0x6A, "NumpadAdd" => 0x6B, "NumpadSubtract" => 0x6D, "NumpadDecimal" => 0x6E, "NumpadDivide" => 0x6F,
        _ if k.len() == 1 && k.as_bytes()[0].is_ascii_alphanumeric() => k.as_bytes()[0].to_ascii_uppercase() as u32,
        _ => {
            if let Some(n) = k.strip_prefix("Numpad").and_then(|n| n.parse::<u32>().ok()).filter(|n| *n < 10) { return Some(0x60 + n) }
            let n = k.strip_prefix('F')?.parse::<u32>().ok().filter(|n| (1..=24).contains(n))?;
            0x6F + n
        }
    })
}

/// "key F5", or "a key" for one that types: no line ever holds its name.
fn key_for_log(vk: u16, down: bool, extended: bool) -> String {
    use woke_desktop::typing::Mods;
    let held = |k: VIRTUAL_KEY| unsafe { GetAsyncKeyState(k.0 as i32) } < 0;
    let now = Mods { ctrl: held(VK_CONTROL), shift: held(VK_SHIFT), alt: held(VK_MENU) };
    let named = with(|s| {
        let hotkeys: Vec<(Mods, u16)> = s.hotkeys.iter().filter_map(|h| parse_keys(&h.shortcut)).map(|(m, vk)| (Mods { ctrl: m.contains(MOD_CONTROL), shift: m.contains(MOD_SHIFT), alt: m.contains(MOD_ALT) }, vk as u16)).collect();
        s.keys_named.named(vk, down, extended, now, &hotkeys)
    });
    if named { format!("key {}", name_of(vk as u32)) } else { "a key".into() }
}

/// The other way round, for the log.
fn name_of(vk: u32) -> String {
    const NAMED: [&str; 32] = ["Space", "Enter", "Tab", "Backspace", "Escape", "PageUp", "PageDown", "End", "Home", "ArrowLeft", "ArrowUp", "ArrowRight", "ArrowDown", "Insert", "Delete", "Semicolon", "Equal", "Comma",
        "Minus", "Period", "Slash", "Backquote", "BracketLeft", "Backslash", "BracketRight", "Quote", "CapsLock", "NumpadMultiply", "NumpadAdd", "NumpadSubtract", "NumpadDecimal", "NumpadDivide"];
    match vk {
        0x10 | 0xA0 | 0xA1 => "Shift".into(),
        0x11 | 0xA2 | 0xA3 => "Ctrl".into(),
        0x12 | 0xA4 | 0xA5 => "Alt".into(),
        0x30..=0x39 | 0x41..=0x5A => (vk as u8 as char).to_string(),
        0x60..=0x69 => format!("Numpad{}", vk - 0x60),
        0x70..=0x87 => format!("F{}", vk - 0x6F),
        _ => NAMED.iter().find(|n| vk_of(n) == Some(vk)).map_or_else(|| format!("{vk:#04x}"), |n| n.to_string()),
    }
}

/// "Ctrl + Alt + D" to what Windows takes. None: a key it can't use.
pub fn parse_keys(s: &str) -> Option<(HOT_KEY_MODIFIERS, u32)> {
    let (mut m, mut vk) = (MOD_NOREPEAT, None);
    for k in s.split(" + ") {
        match k {
            "Ctrl" => m |= MOD_CONTROL, "Shift" => m |= MOD_SHIFT, "Alt" => m |= MOD_ALT,
            k => vk = Some(vk_of(k)?),
        }
    }
    Some((m, vk?))
}

fn site_key(key: Option<String>) {
    unsafe { let _ = UnregisterHotKey(None, SITE_ID); }
    let Some((m, vk)) = key.as_deref().and_then(parse_keys) else { return };
    if unsafe { RegisterHotKey(None, SITE_ID, m, vk) }.is_err() { log(format!("{} doesn't work on a site: taken", key.unwrap_or_default())) }
}
/// Never twice: the second would find every key taken, by ourselves.
fn register() {
    unregister();
    let keys: Vec<String> = with(|s| s.hotkeys.iter().map(|h| h.shortcut.clone()).collect());
    let mut failed = vec![];
    for (i, k) in keys.iter().enumerate() {
        let ok = parse_keys(k).is_some_and(|(m, vk)| unsafe { RegisterHotKey(None, FIRST_ID + i as i32, m, vk) }.is_ok());
        if !ok { failed.push(k.clone()) }
    }
    with(|s| s.registered = keys.len());
    // None too: the warning about a taken key goes once it is free, or another was picked.
    emit(Event::HotkeysFailed(failed));
}
fn unregister() {
    for i in 0..with(|s| std::mem::take(&mut s.registered)) { unsafe { let _ = UnregisterHotKey(None, FIRST_ID + i as i32); } }
}

fn key(vk: u16, down: bool) -> INPUT {
    let scan = unsafe { MapVirtualKeyW(vk as u32, MAPVK_VK_TO_VSC) } as u16;
    let mut flags = if down { KEYBD_EVENT_FLAGS::default() } else { KEYEVENTF_KEYUP };
    // Else they're the number pad's.
    if matches!(VIRTUAL_KEY(vk), VK_UP | VK_DOWN | VK_LEFT | VK_RIGHT | VK_HOME | VK_END | VK_DELETE | VK_INSERT | VK_PRIOR | VK_NEXT | VK_DIVIDE | VK_RCONTROL | VK_RMENU) { flags |= KEYEVENTF_EXTENDEDKEY }
    INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT {
        wVk: VIRTUAL_KEY(vk), wScan: scan, dwFlags: flags, time: 0, dwExtraInfo: OURS,
    } } }
}
/// False: not all of them got through. What did go down goes up again.
fn send_keys(list: &[INPUT]) -> bool {
    if list.is_empty() { return true }
    let sent = unsafe { SendInput(list, size_of::<INPUT>() as i32) } as usize;
    if sent == list.len() { return true }
    let up: Vec<INPUT> = list[..sent.min(list.len())].iter().map(|i| unsafe { i.Anonymous.ki }).filter(|k| !k.dwFlags.contains(KEYEVENTF_KEYUP)).map(|k| key(k.wVk.0, false)).collect();
    if !up.is_empty() { unsafe { SendInput(&up, size_of::<INPUT>() as i32); } }
    false
}
fn mod_vk(k: &str) -> Option<u16> { match k { "Ctrl" => Some(0x11), "Shift" => Some(0x10), "Alt" => Some(0x12), _ => None } }

fn pressed(hk: &Shortcut, actions: &mut GameActions, pc: &mut Windows) {
    crate::updates::used();
    let at_press = Instant::now();
    let parts: Vec<&str> = hk.shortcut.split(" + ").collect();
    let main = parts.iter().find(|k| mod_vk(k).is_none()).and_then(|k| vk_of(k)).unwrap_or(0) as u16;
    if actions.repeats(&hk.shortcut, main, pc.now()) { return }
    let up: Vec<INPUT> = parts.iter().rev().filter(|k| !hk.keep_mod_keys || mod_vk(k).is_none())
        .filter_map(|k| mod_vk(k).or(vk_of(k).map(|v| v as u16))).map(|v| key(v, false)).collect();
    send_keys(&up);
    if matches!(hk.action, Action::PasteInChat { .. } | Action::StashSearch { .. }) { shut_kept() }
    match hk.action.clone() {
        Action::PasteInChat { text, send } => done(actions.pressed(What::Chat { text, send }, pc)),
        Action::StashSearch { text } => done(actions.pressed(What::Stash(text), pc)),
        Action::ToggleOverlay => { stop_track(); if with(|s| s.open) { focus_game() } else { open_overlay() } }
        Action::TriggerEvent { target, focus_overlay } => {
            let focus_overlay = focus_overlay == Some(true);
            emit(Event::Trigger { target, focus_overlay });
            if focus_overlay { stop_track(); open_overlay() }
        }
        Action::CopyItem { target, focus_overlay } => {
            let focus_overlay = focus_overlay == Some(true);
            let kept = hk.keep_mod_keys && focus_overlay && target == woke_settings::keys::PRICE_CHECK && hk.shortcut.starts_with("Ctrl + ");
            with(|s| s.ctrl_kept = kept);
            let mut pt = POINT::default();
            unsafe { let _ = GetCursorPos(&mut pt); }
            let held = |k: &str| hk.keep_mod_keys && parts.contains(&k);
            let ask = Ask { target, focus_overlay, at: (pt.x, pt.y), pressed: at_press };
            if !actions.copy(ask, held("Ctrl"), held("Alt"), pc) { log("no item copied: the game doesn't have the keyboard") }
        }
    }
}

/// Ctrl+C. A held Ctrl isn't pressed again, and a held Alt is let go for the
/// copy and pressed after, unless the player let go of it meanwhile.
fn copy_keys(ctrl_held: bool, alt_held: bool) {
    // The hotkey's text says which were held; a quick player has let go by now. Pressing Alt again
    // would leave it stuck, and C without Ctrl is a key of the game's.
    let down = |vk: u16| unsafe { GetAsyncKeyState(vk as i32) } < 0;
    let (ctrl_held, alt_held) = (ctrl_held && down(0x11), alt_held && down(VK_LMENU.0));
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
    if lift {
        let old = with(|s| std::mem::take(&mut s.unhook_timer));
        unsafe {
            if old != 0 { let _ = KillTimer(None, old); }
            let t = SetTimer(None, TIMER_UNHOOK, 1000, None);
            with(|s| s.unhook_timer = t);
        }
    }
}

/// Only during a copy with Alt held: Windows shows key events in the order it
/// saw them, so our own Alt press turning up after the player's release means
/// Alt has to go up again, or it would stay stuck down.
unsafe extern "system" fn on_key(code: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if code >= 0 {
        let k = unsafe { &*(lp.0 as *const KBDLLHOOKSTRUCT) };
        if k.vkCode == VK_LMENU.0 as u32 {
            Came::Alt { down: matches!(wp.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN), sent: k.flags.contains(LLKHF_INJECTED) }.take()
        }
    }
    unsafe { CallNextHookEx(None, code, wp, lp) }
}
fn left_alt(down: bool, sent: bool) {
    if !sent { with(|s| s.alt_released = !down) }
    else if down && with(|s| s.alt_released) { send_keys(&[key(VK_LMENU.0, false)]); }
}

// ---- Clipboard ----

const CF_UNICODETEXT: u32 = 13;
/// A picture, then files. Windows makes the first from any other kind of picture.
const WHOLE: [u32; 2] = [17, 15];
fn open_clipboard() -> bool {
    // Another program can hold it for a moment.
    for _ in 0..5 {
        if unsafe { OpenClipboard(None) }.is_ok() { return true }
        std::thread::sleep(Duration::from_millis(1));
    }
    false
}
/// Its bytes, from an open clipboard.
fn part(format: u32) -> Option<Vec<u8>> {
    unsafe {
        if IsClipboardFormatAvailable(format).is_err() { return None }
        let g = HGLOBAL(GetClipboardData(format).ok()?.0);
        let p = GlobalLock(g) as *const u8;
        if p.is_null() { return None }
        let bytes = std::slice::from_raw_parts(p, GlobalSize(g)).to_vec();
        let _ = GlobalUnlock(g);
        Some(bytes)
    }
}
/// None: another program holds it. `whole`: a picture or files too, when there's no text.
fn read_clipboard(whole: bool) -> Option<Kept> {
    if !open_clipboard() { return None }
    let text = part(CF_UNICODETEXT).map(|b| {
        let w: Vec<u16> = b.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).take_while(|c| *c != 0).collect();
        String::from_utf16_lossy(&w)
    });
    let out = match text {
        Some(t) if !t.is_empty() => Kept::Text(t),
        _ if whole => WHOLE.into_iter().find_map(|f| part(f).map(|b| Kept::Data(f, b))).unwrap_or(Kept::Nothing),
        _ => Kept::Nothing,
    };
    unsafe { let _ = CloseClipboard(); }
    Some(out)
}
fn write_clipboard(what: &Kept) -> bool {
    let (format, bytes) = match what {
        Kept::Nothing => (CF_UNICODETEXT, vec![0; 2]),
        Kept::Text(t) => (CF_UNICODETEXT, t.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect()),
        Kept::Data(f, b) => (*f, b.clone()),
    };
    if !open_clipboard() { return false }
    unsafe {
        let mut done = false;
        if EmptyClipboard().is_ok() && let Ok(g) = GlobalAlloc(GMEM_MOVEABLE, bytes.len().max(1)) {
            let p = GlobalLock(g) as *mut u8;
            if !p.is_null() {
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), p, bytes.len());
                let _ = GlobalUnlock(g);
                // Windows owns it from here, but only if it took it.
                done = SetClipboardData(format, Some(HANDLE(g.0))).is_ok();
            }
            if !done { let _ = GlobalFree(Some(g)); }
        }
        let _ = CloseClipboard();
        done
    }
}

// ---- The mouse, while a quick check is up ----

unsafe extern "system" fn on_mouse(code: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if code >= 0 {
        let e = unsafe { &*(lp.0 as *const MSLLHOOKSTRUCT) };
        Came::Mouse { m: wp.0 as u32, at: e.pt, data: e.mouseData }.take();
    }
    unsafe { CallNextHookEx(None, code, wp, lp) }
}
fn mouse(m: u32, p: POINT, data: u32) {
    let down = |vk: VIRTUAL_KEY| unsafe { GetAsyncKeyState(vk.0 as i32) } < 0;
    let crossed = with(|s| {
        let z = s.zone.filter(|_| m == WM_MOUSEMOVE)?;
        (z.has(p.x, p.y) != s.in_zone).then(|| { s.in_zone = !s.in_zone; s.in_zone })
    });
    if let Some(on) = crossed { emit(Event::InZone(on)) }
    let held = if m != WM_MOUSEMOVE || with(|s| s.track.is_none()) { None } else if down(VK_CONTROL) { Some(Hold::Ctrl) } else if down(VK_MENU) { Some(Hold::Alt) } else { None };
    let mut left = false;
    // Decided here, done after the hook has answered: Windows drops a slow hook.
    let next = with(|s| {
        // The mouse is a snipping tool's while the overlay waits for it.
        let Some(t) = s.track.as_ref().filter(|_| !s.snip.waits()) else { return vec![] };
        let inside = t.area.has(p.x, p.y);
        if m == WM_MOUSEMOVE {
            if !s.open && held != Some(t.hold) {
                let d = f64::hypot((p.x - t.from.0) as f64, (p.y - t.from.1) as f64);
                if d > t.close_px { (s.track, left) = (None, true); return vec![Cmd::StopTrack] }
                vec![]
            } else if inside { if s.open { vec![] } else { vec![Cmd::OpenOverlay] } }
            // Off the window again: the game gets the mouse back.
            else if s.open { vec![Cmd::StopTrack, Cmd::FocusGame] } else { vec![] }
        } else if matches!(m, WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN | WM_XBUTTONDOWN) && inside {
            // A click in the window means it's in use: leaving it no longer closes it.
            vec![Cmd::StopTrack, Cmd::OpenOverlay]
        } else { vec![] }
    });
    if left { emit(Event::HideExclusive) }
    for c in next { send(c) }
    if with(|s| s.touch.live() && !s.snip.waits()) {
        let (at, now) = (in_window(p), clock());
        let side = Button::Other((data >> 16) as u8);
        let any = m == WM_MOUSEMOVE && with(|s| s.touch.holds()) && !buttons_down().is_empty();
        touched(with(|s| match m {
            WM_MOUSEMOVE => s.touch.moved(at, || any, now),
            WM_LBUTTONDOWN => s.touch.pressed(Button::Left, at, now),
            WM_RBUTTONDOWN => s.touch.pressed(Button::Right, at, now),
            WM_MBUTTONDOWN => s.touch.pressed(Button::Other(0), at, now),
            WM_XBUTTONDOWN => s.touch.pressed(side, at, now),
            WM_LBUTTONUP => s.touch.released(Button::Left, at, now),
            WM_RBUTTONUP => s.touch.released(Button::Right, at, now),
            WM_MBUTTONUP => s.touch.released(Button::Other(0), at, now),
            WM_XBUTTONUP => s.touch.released(side, at, now),
            _ => vec![],
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
        for k in ["CapsLock", "NumpadAdd", "NumpadSubtract", "NumpadMultiply", "NumpadDivide", "NumpadDecimal", "Numpad5"] { assert_eq!(parse_keys(k).map(|(_, vk)| name_of(vk)).as_deref(), Some(k)) }
        assert_eq!(parse_keys("Ctrl + Nope"), None);
        assert_eq!(parse_keys("Ctrl"), None);
    }
}
