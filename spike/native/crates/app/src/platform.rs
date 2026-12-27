//! Everything Windows: finding the game, keeping the overlay over it, who has
//! focus, hotkeys, copying the item under the mouse, and the mouse tracking
//! that hands a price check the mouse or closes it.
//!
//! One thread owns the hooks and a message loop. Others send it [`Cmd`]s and
//! get [`Event`]s back through the callback given to [`start`]. Positions are
//! physical screen pixels.
//!
//! This thread never waits for the overlay's: what would is asked by `overlay_window`, on a
//! thread of its own. And the overlay opens only once its thread has answered, and lets go when it
//! hangs (`woke_desktop::answers`): the game never loses a click or a key to one that is stuck. `catcher` takes the clicks on the dock, `clipboard` reads and writes it.
//!
//! Ported from the earlier overlay test (PR 79) and today's app:
//! Shortcuts.ts, HostClipboard.ts, synthetic-keys.ts, OverlayWindow.ts,
//! WidgetAreaTracker.ts.
mod catcher;
mod clipboard;
mod overlay_window;
mod shared;

use crate::game_actions::{Ask, Front, GameActions, Kept, Key, Lost, Out, Pc, What, Who};
use crate::touch::{self, Act, Touch};
use woke_base::sync::{Anyway, lock};
pub use crate::touch::{HitArea, Rect};
use woke_pages::hover::Button;
use std::cell::Cell;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::System::DataExchange::*;
use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Input::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::PCWSTR;
pub use woke_settings::{Action, Shortcut};
use woke_desktop::{answers::{self, Beat, Look, Opening}, front::{self, Before, Last}, lifted::{End, Lifted}, quick, snip, through::Through, turns::Turns};
use woke_pages::Said;
use woke_web::above;
use woke_settings::keys::RESCUE;

impl Rect {
    fn has(&self, x: i32, y: i32) -> bool {
        x > self.x && x < self.x + self.w && y > self.y && y < self.y + self.h
    }
    /// The smallest that holds both.
    pub fn with(self, o: Rect) -> Rect {
        let (x, y) = (self.x.min(o.x), self.y.min(o.y));
        Rect { x, y, w: (self.x + self.w).max(o.x + o.w) - x, h: (self.y + self.h).max(o.y + o.h) - y }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hold { Ctrl, Alt }

pub enum Cmd {
    Overlay(isize),
    /// A window of ours beside the overlay: in front, it counts as the overlay.
    Friend(isize),
    /// The overlay's window has gone up, or a site in a native window has its place: those beside it belong over it.
    Lift,
    /// The game windows to look for from now on.
    Titles(Vec<String>),
    Hotkeys(Vec<Shortcut>),
    /// Something to draw: the overlay window is only on screen while true.
    Show(bool),
    /// Not over another program: that one stays as it is.
    /// See [`open_overlay_now`].
    OpenOverlay { heard: u32 },
    /// The same from the menu by the clock, which any program can be behind.
    OpenFromMenu,
    /// For examples/acts.rs: as the keys for a screen snip.
    RigSnip,
    /// From a window beside the overlay, a tool of the page say, to the overlay itself.
    Front,
    /// The same, from that window of ours only: it is about to close.
    FrontFrom(isize),
    FocusGame,
    /// The PC was asleep: Windows may have dropped the mouse hook and says nothing of it.
    PcWoke,
    /// See [`own_key`] and [`own_key_took`].
    OwnKey { repeats: bool },
    OwnKeyTook,
    /// The overlay is drawn as an open one: where is the mouse?
    MouseAgain { slipped: bool },
    /// The overlay's key, while a site inside a tool has the keyboard: the browser
    /// tells nobody of a key that types something (Shift + Space).
    SiteKey(Option<String>),
    /// The window for sites alone, and the overlay's key: while it is in front that works there.
    Sites(isize, String),
    /// `also`: a menu of it that reaches past `area`.
    Track { from: (i32, i32), area: Rect, also: Option<Rect>, close_px: f64, hold: Hold },
    /// The tracked window's menu opened, moved or shut. Nothing when none is tracked.
    TrackAlso(Option<Rect>),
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
    /// `came`: see [`wanted`].
    ItemText { target: String, focus_overlay: bool, text: String, at: (i32, i32), pressed: Instant, came: Sent },
    /// The game copied nothing: no item under the mouse.
    ItemFailed { target: String, at: (i32, i32), came: Sent, /** Another program has the clipboard. */ held: bool },
    Trigger { target: String, focus_overlay: bool, came: Sent },
    /// The game got everything back, for so many times: what the overlay's thread asked for before it heard this is void.
    LetGo(u32),
    /// For examples/acts.rs: that thread does nothing for so many ms.
    Busy(u32),
    /// The overlay was to open and doesn't. `late`: its thread was stuck, which the player is told.
    NotOpened { late: bool },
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
    /// And when it was said: with the overlay's thread held it is heard later.
    Log(String, Instant),
    /// A key pressed in the game or the overlay, while the player has "Log keys" on. It never leaves this PC by itself.
    Key(String),
    /// A key pressed outside the game and the overlay, while the player has "Log keys" on. For the
    /// app's own log on screen only, never for a file or a report.
    KeyElsewhere(String),
}

const WM_CMD: u32 = WM_APP + 1;
/// From [`watcher`].
const WM_FRONT: u32 = WM_APP + 2;
/// From [`watcher`]: the overlay hangs.
const WM_HUNG: u32 = WM_APP + 3;
/// From `overlay_window`: the overlay's thread has answered the opening with this number.
const WM_OPENS: u32 = WM_APP + 4;
/// From `overlay_window`: whether the overlay hangs has changed.
const WM_THERE: u32 = WM_APP + 5;
/// From [`watcher`]: the game's window is no more.
const WM_GONE: u32 = WM_APP + 6;
/// From [`watcher`]: time to try a hotkey again that another program had.
const WM_KEYS: u32 = WM_APP + 7;
/// To the overlay's window, which says that it's there.
const PING: u32 = WM_APP + 0x3A2;
const RESCUE_ID: i32 = 1;
const SITE_ID: i32 = 2;
/// Escape, and the same with Shift held, as while attacking in place.
const ESCAPE_ID: i32 = 3;
const SHIFT_ESCAPE_ID: i32 = 4;
/// The check's key by itself, and with what is held beside it, while the check opens: see [`front::Again`].
const BARE_ID: i32 = 5;
const AGAIN_ID: i32 = 6;
const FIRST_ID: i32 = 10;
/// Those with Alt in them, without it: while Alt is up for a copy and the player holds it, see [`Lifted`].
const ALT_ID: i32 = 1000;
/// The same with our own Ctrl, which is down for that copy.
const CTRL_ALT_ID: i32 = 2000;
const TIMER_ACTIONS: usize = 1;
const TIMER_UNHOOK: usize = 2;
/// While no game is there.
const TIMER_FIND: usize = 3;
const TIMER_WATCH: usize = 4;
const TIMER_PEEK: usize = 5;
const TIMER_SNIP: usize = 6;
const TIMER_OPENS: usize = 7;
const TIMER_ESCAPE: usize = 8;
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
/// Each with when that was: the time of what its sender was at.
static CMDS: Mutex<VecDeque<(Cmd, u32)>> = Mutex::new(VecDeque::new());
static EMIT: OnceLock<Box<dyn Fn(Event) + Send + Sync>> = OnceLock::new();

/// The game's window for other threads, as last seen here.
#[derive(Clone, Copy, Default)]
pub struct Now { pub window: isize, /** Its picture; none without a window. */ pub game: Option<Rect>, /** It has the keyboard. */ pub focused: bool, /** The overlay has. */ pub open: bool }
static NOW: Mutex<Now> = Mutex::new(Now { window: 0, game: None, focused: false, open: false });
pub fn now() -> Now { *NOW.lock().unwrap_or_else(|e| e.into_inner()) }

static OPENING: Mutex<Opening> = Mutex::new(Opening::new());
static BEAT: Mutex<Beat> = Mutex::new(Beat::new());
/// When a key's event was sent, and the opening it goes with, if the overlay comes to the front for it.
#[derive(Clone, Copy, Debug)]
pub struct Sent { pub opening: Option<u32>, at: Duration }
fn came(opening: Option<u32>) -> Sent { Sent { opening, at: since_start() } }
/// Whether what a key brought is still to be shown, for the overlay's thread. It isn't once that thread was
/// stuck for too long, or the game got everything back since.
pub fn wanted(it: Sent) -> bool {
    let now = since_start();
    let o = lock(&OPENING);
    let Some(n) = it.opening else { return o.fresh(it.at, now) };
    let wanted = o.wanted(n, now);
    if wanted { TAKEN.store(n, Ordering::SeqCst) }
    wanted
}
/// The opening whose item or key the overlay's thread took last. Back to the game, asked for after that, is its answer
/// to it: there was nothing to show, and the overlay may not even be open yet.
static TAKEN: AtomicU32 = AtomicU32::new(0);
/// The same as it last asked for the game. One asked for before a newer key's item was taken says nothing of that.
static BACK_FROM: AtomicU32 = AtomicU32::new(0);
/// The last [`Event::LetGo`] the overlay's thread has heard of.
static HEARD: AtomicU32 = AtomicU32::new(0);
fn has_heard() -> bool { HEARD.load(Ordering::SeqCst) == lock(&OPENING).times() }
pub fn heard_let_go(n: u32) { HEARD.store(n, Ordering::SeqCst) }
/// The overlay's thread wants it open, for something it does itself. If that began before the game got
/// everything back, it comes to nothing.
pub fn open_overlay_now() { send(Cmd::OpenOverlay { heard: HEARD.load(Ordering::SeqCst) }) }
/// When that was last, in Windows' ticks; 0: never.
static LET_GO: AtomicU32 = AtomicU32::new(0);
/// The overlay's thread is told, and what was pressed on it until now counts no more.
fn all_is_back() {
    let n = lock(&OPENING).times();
    LET_GO.store((ticks() as u32).max(1), Ordering::SeqCst);
    emit(Event::LetGo(n));
}

fn emit(e: Event) { if let Some(f) = EMIT.get() { f(e) } }
pub fn log(s: impl Into<String>) {
    emit(Event::Log(s.into(), Instant::now()))
}
/// How long ago the player pressed one of the hotkeys.
pub fn since_key() -> Duration { since_start().saturating_sub(Duration::from_millis(LAST_KEY.load(Ordering::Relaxed))) }
/// When that was: this thread's state is no other thread's.
static LAST_KEY: AtomicU64 = AtomicU64::new(0);
/// Longer than this for one step is said in the log: a key waits meanwhile.
pub const SLOW: Duration = Duration::from_millis(60);
/// Its time, if it was long.
fn timed<R>(what: &str, f: impl FnOnce() -> R) -> R {
    let from = Instant::now();
    let r = f();
    let took = from.elapsed();
    if took >= SLOW { log(format!("slow: {what} took {} ms", took.as_millis())) }
    r
}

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
pub fn knows_open() { KNOWS_AT.store((ticks() as u32).max(1), Ordering::SeqCst); catcher::AGAIN.opened() }
/// When it heard so, in Windows' ticks. 0: it opens, and that thread is busy yet. Windows gives a key pressed in that time to nobody.
static KNOWS_AT: AtomicU32 = AtomicU32::new(0);
/// The Escape that shut it then, should that thread get it after all: it did what it was for.
static ESCAPE_DONE: AtomicU32 = AtomicU32::new(0);
/// The same for the overlay's own key: when, and which key.
static OWN_DONE: AtomicU32 = AtomicU32::new(0);
static OWN_DONE_KEY: AtomicU32 = AtomicU32::new(0);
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
    if matches!(c, Cmd::FocusGame) { GOING.fetch_add(1, Ordering::SeqCst); BACK_FROM.store(TAKEN.load(Ordering::SeqCst), Ordering::SeqCst) }
    // 0: a thread that has no messages.
    let at = match unsafe { GetMessageTime() } as u32 { 0 => ticks() as u32, at => at };
    CMDS.lock().anyway().push_back((c, at));
    wake();
}
fn wake() {
    let t = THREAD.load(Ordering::SeqCst);
    if t != 0 { unsafe { let _ = PostThreadMessageW(t, WM_CMD, WPARAM(0), LPARAM(0)); } }
}

/// `titles`: the game windows to attach to ("Path of Exile", "Path of Exile 2").
pub fn start(titles: Vec<String>, on_event: impl Fn(Event) + Send + Sync + 'static) {
    let _ = EMIT.set(Box::new(on_event));
    // Else Windows puts a window of its own over one that hangs, as big as it: over the whole game.
    unsafe { DisableProcessWindowsGhosting() };
    std::thread::Builder::new().name("platform".into()).stack_size(512 << 10).spawn(move || run(titles)).unwrap();
}

struct Track { from: (i32, i32), area: Rect, also: Option<Rect>, close_px: f64, hold: Hold }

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
    /// The game window's, as last told.
    dpi: u32,
    hotkeys: Vec<Shortcut>,
    registered: usize,
    /// Those of them that another program has, and how often they were tried since.
    refused: Vec<String>,
    tries: usize,
    /// The overlay's own key is one of ours without the others, while the front goes from one to the other.
    own_registered: bool,
    own_key: quick::OwnKey,
    beside: quick::Beside,
    /// The last Escape, in ticks.
    escape_at: Option<u32>,
    /// The newest opening is for the overlay's own key, pressed then, in ticks; and when that one had the front.
    own_opens: bool,
    own_asked: Option<u32>,
    own_front: Option<u32>,
    /// The key on a site: that the overlay's thread was told of it, and that it came once more since.
    site_told: bool,
    site_again: Option<u32>,
    site_key: front::SiteKey,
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
    through: Through,
    /// See [`HOTKEYS_ONLY`]: the last hotkeys' keys, and when.
    eaten: Vec<(u16, u32)>,
    /// The key that is to open the overlay with an item was pressed then, and the overlay came to the front then.
    check_at: Option<u32>,
    /// What else they pressed. And the opening under way: when it was asked for, and by which of those keys.
    plays_on: answers::PlaysOn,
    opening: (Duration, Option<u32>),
    check_front: Option<u32>,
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
    /// Until an opening that got no answer is over.
    opens_timer: usize,
    /// A box waits for the keyboard, and the overlay's thread didn't answer yet.
    take_again: bool,
    snip_keys: snip::Keys,
    /// The overlay is open, but Windows refused it the front and the player is still
    /// in the game: the hotkeys work and the game takes what is typed.
    kept: bool,
    /// Escape as a hotkey, while it is so.
    escape: front::Escape,
    escape_on: bool,
    escape_timer: usize,
    /// When the last hotkey came, and its keys.
    hotkey: (Duration, Vec<u16>),
    /// The game was asked to the front then.
    asked_front: Option<Instant>,
    /// Where the player was before the overlay.
    before: Before,
    unhook_timer: usize,
    /// The stay-open check's key left Ctrl held at the press, so a second D isn't a
    /// plain D in the game. It's let go as the overlay opens, for plain clicks there.
    ctrl_kept: bool,
    /// The key of the check that opens, pressed once more.
    again: front::Again,
    again_on: (bool, bool),
    check: Option<Shortcut>,
    /// What a copy did to the keys the player holds (3.30 copies nothing on Ctrl+Alt+C).
    lifted: Lifted,
    /// The hotkeys taken without their Alt: under which numbers, and each key with whether Shift goes with it. And whether
    /// our own Ctrl is among them.
    alt_on: Vec<(i32, u16, bool)>,
    alt_with_ctrl: bool,
    /// Our Ctrl went up in another window: the game still has it as down.
    ctrl_owed: bool,
    /// The item key pressed last.
    alt_by: Option<Shortcut>,
    /// The copy under way, for the log: its hotkeys, when it began, and whether right Alt was down.
    copy: Option<(String, Instant, bool)>,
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
    /// A key, during a copy.
    Key { vk: u16, down: bool, ours: bool },
}
impl Came {
    fn now(self) {
        match self {
            Came::Event { ev, w, obj } => win_event(ev, hwnd(w), obj),
            Came::Mouse { m, at, data } => mouse(m, at, data),
            Came::Key { vk, down, ours } => key_in_copy(vk, down, ours),
        }
    }
    /// Now, or as soon as the state is free: then the log names it, once for each kind.
    fn take(self) {
        static TOLD: [AtomicBool; 3] = [const { AtomicBool::new(false) }; 3];
        let Some(by) = S.with(|s| s.came(self, Came::now)) else { return };
        let (n, what) = match self {
            Came::Event { ev, .. } => (0, format!("event {ev:#x}")),
            Came::Mouse { m, .. } => (1, format!("mouse message {m:#x}")),
            Came::Key { .. } => (2, "a key".into()),
        };
        if !TOLD[n].swap(true, Ordering::Relaxed) { log(format!("Windows called in the middle of platform.rs:{}: {what}. It waited its turn", by.line())) }
    }
}
fn hwnd(v: isize) -> HWND { HWND(v as *mut _) }
/// Where the inside of a window of ours begins on the screen, in real pixels.
pub fn corner_of(w: &gpui::Window) -> (i32, i32) {
    let Ok(RawWindowHandle::Win32(h)) = HasWindowHandle::window_handle(w).map(|h| h.as_raw()) else { return (0, 0) };
    let mut pt = POINT::default();
    let _ = unsafe { ClientToScreen(hwnd(h.hwnd.get()), &mut pt) };
    (pt.x, pt.y)
}

fn run(titles: Vec<String>) {
    unsafe {
        let mut msg = MSG::default();
        // Makes the message queue exist before anyone posts to it.
        let _ = PeekMessageW(&mut msg, None, WM_USER, WM_USER, PM_NOREMOVE);
        THREAD.store(GetCurrentThreadId(), Ordering::SeqCst);
        with(|s| s.titles = titles);
        for ev in [EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_MINIMIZEEND, EVENT_SYSTEM_DESKTOPSWITCH] {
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
                        let Some((c, at)) = CMDS.lock().anyway().pop_front() else { break };
                        command(c, at, &mut actions, &mut pc);
                    }
                }
                WM_HOTKEY => {
                    let id = msg.wParam.0 as i32;
                    let late = (ticks() as u32).wrapping_sub(msg.time);
                    if (SLOW.as_millis() as u32..60_000).contains(&late) { log(format!("slow: a hotkey is handled {late} ms after the press")) }
                    if HOTKEYS_ONLY.load(Ordering::Relaxed) { with(|s| { s.eaten.truncate(7); s.eaten.insert(0, ((msg.lParam.0 >> 16) as u16, msg.time)) }) }
                    if id == RESCUE_ID { rescue() }
                    else if id == ESCAPE_ID || id == SHIFT_ESCAPE_ID { actions.escaped(); escape_pressed() }
                    else if id == BARE_ID {
                        catch_up(msg.time, &mut actions, &mut pc);
                        // With Ctrl let go since, it was no press of the check's.
                        if with(|s| s.again.wants(false).0) && let Some(hk) = with(|s| s.check.clone()) {
                            log("the check's key again, with Ctrl held all along");
                            pressed(&hk, msg.time, &mut actions, &mut pc)
                        }
                        else if with(|s| s.again.is_lifted()) { bare_says(|| "it came as the overlay opened: it does nothing, and isn't the game's".into()) }
                    }
                    // Its Alt is held, and up for a copy. With the overlay about to open it does nothing, and isn't the game's.
                    else if id >= ALT_ID {
                        if let Some(hk) = with(|s| s.hotkeys.get((id % ALT_ID) as usize).filter(|_| s.game_active || s.kept).cloned()) {
                            pressed(&hk, msg.time, &mut actions, &mut pc);
                            log(format!("hotkey {}, its Alt up for a copy", hk.shortcut));
                        }
                    }
                    // The check is about to open: one more press does nothing, and isn't the game's.
                    else if id == AGAIN_ID {}
                    else if id == SITE_ID {
                        catch_up(msg.time, &mut actions, &mut pc);
                        // The overlay's thread shuts it, and may take a moment: one more press opens it again after that.
                        if own_hotkey_acts(false, msg.time) {
                            log("the overlay's key in a site");
                            if LEAVING.load(Ordering::SeqCst) || !with(|s| s.open) { own_key_pressed(msg.time) }
                            else if with(|s| if s.site_told { s.site_again = if s.site_again.is_some() { None } else { Some(msg.time) }; false } else { s.site_told = true; true }) { emit(Event::SiteKey) }
                        } else { own_ignored(false, msg.time) }
                    }
                    else if let Some(hk) = with(|s| s.hotkeys.get((id - FIRST_ID) as usize).cloned()) {
                        let hk = with_its_alt(hk);
                        pressed(&hk, msg.time, &mut actions, &mut pc);
                        log(format!("hotkey {}", hk.shortcut));
                    }
                }
                WM_FRONT => look_front(),
                WM_GONE => look_gone(),
                WM_KEYS => refused_again(),
                WM_HUNG => hung(),
                WM_OPENS => opens(msg.wParam.0 as u32),
                // The overlay was found hung, or is back: its places on the dock go or come with it.
                WM_THERE => touch_state(),
                WM_TIMER if with(|s| s.opens_timer != 0 && s.opens_timer == msg.wParam.0) => too_late(),
                // An item is here the moment the game wrote it; the timer ends a copy that never came.
                WM_CLIPBOARDUPDATE => {
                    let late = Duration::from_millis((ticks() as u32).wrapping_sub(msg.time).min(60_000) as u64);
                    let at = pc.now().saturating_sub(late);
                    catch_up(msg.time, &mut actions, &mut pc);
                    actions.written(at);
                    done(actions.tick(&mut pc))
                }
                WM_TIMER if timer != 0 && msg.wParam.0 == timer => {
                    done(actions.tick(&mut pc));
                    let now = since_start();
                    if with(|s| s.lifted.ctrl_due(now)) { ctrl_off() }
                }
                WM_TIMER if msg.wParam.0 == with(|s| s.unhook_timer) => {
                    end_unhook_timer();
                    // One more copy may be under way.
                    if with(|s| s.copy.is_none()) { unhook_keys() }
                }
                WM_TIMER if watch_timer != 0 && msg.wParam.0 == watch_timer => watch(),
                WM_TIMER if with(|s| s.peek_timer != 0 && s.peek_timer == msg.wParam.0) => peek_tick(),
                WM_TIMER if with(|s| s.escape_timer != 0 && s.escape_timer == msg.wParam.0) => escape_tick(),
                WM_INPUT => {
                    heard(&msg, &mut actions, &mut pc);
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
        WM_OPENS => "the overlay opens",
        WM_GONE => "the game is gone",
        WM_KEYS => "a taken hotkey",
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
                let came = came(if a.focus_overlay { open_overlay(true) } else { None });
                emit(Event::ItemText { target: a.target, focus_overlay: a.focus_overlay, text, at: a.at, pressed: a.pressed, came });
            }
            Out::NoItem(a) => {
                let held = clipboard::say_holder();
                emit(Event::ItemFailed { target: a.target, at: a.at, came: came(None), held });
            }
            Out::Lost(l) => {
                if l.busy { clipboard::say_holder(); }
                emit(Event::Lost(l));
            }
            Out::Line(number, sent) => emit(Event::Line { number, sent }),
            Out::Log(line) => log(line),
        }
    }
}

fn command(c: Cmd, at: u32, actions: &mut GameActions, pc: &mut Windows) {
    match c {
        // The game may have been found before the window was made: place it over the game now.
        Cmd::Overlay(h) => { with(|s| { s.overlay = h; s.rect = Rect::default() }); overlay_window::is(h); place(); }
        Cmd::Friend(w) => {
            with(|s| s.friends.push(w));
            on_foreground();
        }
        Cmd::Lift => {
            let (open, overlay, friends) = with(|s| (s.open, s.overlay, s.friends.clone()));
            let friends: Vec<isize> = friends.into_iter().filter(|w| unsafe { IsWindow(Some(hwnd(*w))) }.as_bool()).collect();
            if !open || overlay == 0 || friends.iter().all(|w| above::is_over(*w, overlay)) { return }
            // Once a second at most, if its thread takes its time.
            let now = ticks() as u32;
            if now.wrapping_sub(LIFTED.swap(now, Ordering::SeqCst)) > 1000 { log("a browser window lay under the overlay, and goes over it") }
            above::lift(&friends);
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
            ctrl_ended("other hotkeys");
            with(|s| s.lifted.forget(End::Taken));
            check_again();
            with(|s| s.hotkeys = picked.keep);
            for k in &picked.reserved { log(format!("hotkey {k} is the game's own, so it stays off")) }
            for k in &picked.clash { log(format!("hotkey {k} is on more than one action; only one works")) }
            if with(|s| s.game_active || s.kept) { register() }
        }
        Cmd::Show(on) => {
            // Said for the moment the overlay was shut, between two quick presses.
            if !on && with(|s| s.open && s.own_front.is_some_and(|front| quick::before(at, front.wrapping_add(500)))) { return }
            with(|s| s.show = on);
            place();
        }
        // Open already, and refused the front: only a click or a key of the player's asks for that again.
        Cmd::OpenOverlay { .. } if with(|s| s.kept) => {}
        Cmd::OpenOverlay { heard } => {
            if heard == lock(&OPENING).times() { open_overlay(false); } else { log("the overlay stays shut: the game got everything back since that was asked for") }
        }
        Cmd::OpenFromMenu => { ask_to_open(true, true); }
        Cmd::RigSnip => snip_coming(),
        Cmd::Front => {
            let fg = unsafe { GetForegroundWindow() }.0 as isize;
            if with(|s| s.open && s.friends.contains(&fg)) { force_foreground(hwnd(with(|s| s.overlay))); }
        }
        Cmd::FrontFrom(window) => {
            let fg = unsafe { GetForegroundWindow() }.0 as isize;
            if window != 0 && fg == window && with(|s| s.open) { force_foreground(hwnd(with(|s| s.overlay))); }
        }
        Cmd::FocusGame => {
            let again = with(|s| std::mem::take(&mut s.site_again));
            if with(|s| s.own_asked.is_some_and(|press| quick::outdated(at, press))) {
                log("back to the game was asked for before the overlay's key opened it: it stays");
                // Its thread thinks it shut.
                if with(|s| s.open) { emit(Event::Focus { game: false, overlay: true }) }
            }
            else {
                // Nothing to show for an item or a key: the overlay is on its way for it, and may lie over the game
                // already without the keyboard.
                let off = lock(&OPENING).called_off(BACK_FROM.load(Ordering::SeqCst));
                if off { nothing_opens(); log("nothing to show for that key: the overlay stays shut") }
                // Or Escape, right after the overlay's key.
                if !own_opening_ends() { focus_game_now() }
            }
            GOING.fetch_sub(1, Ordering::SeqCst);
            if let Some(at) = again { own_key_pressed(at) }
        }
        Cmd::OwnKey { repeats } => {
            catch_up(at, actions, pc);
            if own_acts(repeats, at) { log("the overlay's own key, pressed while the overlay came or went"); own_key_pressed(at) }
            else {
                own_ignored(repeats, at)
            }
        }
        Cmd::OwnKeyTook => { catch_up(at, actions, pc); own_acts(false, at); }
        Cmd::MouseAgain { slipped } => if with(|s| s.open) { catcher::mouse_again(slipped) },
        // Late, with the game in front again: its own hotkeys are on.
        Cmd::SiteKey(key) => { with(|s| s.site_key.held(key)); site_key() }
        Cmd::Sites(window, key) => { with(|s| s.site_key.sites(window, key)); site_key() }
        Cmd::TrackAlso(also) => with(|s| if let Some(t) = &mut s.track { t.also = also }),
        Cmd::Track { from, area, also, close_px, hold } => {
            with(|s| s.track = Some(Track { from, area, also, close_px, hold }));
            hook_mouse();
        }
        Cmd::Zone(zone) => {
            let on = zone.is_some();
            // One that only changed its size keeps the mouse it has.
            with(|s| { s.in_zone &= on && s.zone.is_some(); s.zone = zone });
            if on { hook_mouse() } else { unhook_mouse() }
        }
        Cmd::StopTrack => stop_track(),
        Cmd::PcWoke => if let Some(h) = with(|s| s.mouse_hook.take()) {
            unsafe { let _ = UnhookWindowsHookEx(h); }
            hook_mouse();
            log("the PC was asleep: the mouse is listened to anew");
        },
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

/// A key, or the wheel with Ctrl held: wherever the player is.
fn heard(msg: &MSG, actions: &mut GameActions, pc: &mut Windows) {
    let key = on_input(HRAWINPUT(msg.lParam.0 as *mut _));
    // For the tests: as if Windows told of a hotkey's press only as a hotkey.
    if let Some((vk, true, false, _)) = key && with(|s| s.eaten.iter().any(|e| e.0 == vk && e.1.abs_diff(msg.time) <= 16)) { return }
    if let Some((vk, down, false, _)) = key { with(|s| s.plays_on.key(vk, down, msg.time)); own_key_told(vk, down, msg.time, actions) }
    if let Some((vk, down, false, _)) = key { snip_key(vk, down) }
    if let Some((vk, down, ours, right)) = key.filter(|_| with(|s| s.log_keys)) {
        let line = format!("{} {}{}", key_for_log(vk, down, right), if down { "down" } else { "up" }, if ours { ", sent by the app" } else { "" });
        let fg = unsafe { GetForegroundWindow() }.0 as isize;
        // Not the sign-in window either: what is typed there is nobody's.
        emit(if ours || with(|s| fg != 0 && (fg == s.game || fg == s.overlay)) { Event::Key(line) } else { Event::KeyElsewhere(line) });
    }
    // In the overlay or another program the rest isn't about the game.
    if let Some((vk, down, ours, right)) = key.filter(|_| with(|s| s.game_active || s.kept)) {
        // It may be down since before the game had the keyboard.
        if down && unsafe { GetAsyncKeyState(VK_CONTROL.0 as i32) } < 0 { actions.ctrl_down() }
        actions.key(vk, down, ours, pc.now());
        if !down && !ours { actions.let_go(vk, msg.time) }
        if vk == VK_MENU.0 && !ours { touched(with(|s| s.touch.alt(down))) }
        if !ours && !with(|s| s.open) { peek_key(vk, down, right, msg.time) }
    }
}
/// What the keyboard told until `at` and nobody took yet: Windows hands out a hotkey and a word of ours before it.
fn catch_up(at: u32, actions: &mut GameActions, pc: &mut Windows) {
    let mut msg = MSG::default();
    unsafe {
        while PeekMessageW(&mut msg, None, WM_INPUT, WM_INPUT, PM_NOREMOVE).as_bool() && quick::before(msg.time, at) && PeekMessageW(&mut msg, None, WM_INPUT, WM_INPUT, PM_REMOVE).as_bool() {
            heard(&msg, actions, pc);
            DispatchMessageW(&msg);
        }
    }
}

// ---- The overlay's own key, however fast: crates/desktop, quick.rs ----

/// The game was asked to the front that often, and this thread has yet to do it. Or it is at it: [`TakenIn`].
static GOING: AtomicU32 = AtomicU32::new(0);
/// The key is still held since it last did something.
static OWN_HELD: AtomicBool = AtomicBool::new(false);
/// The overlay is on its way out, and Windows has yet to give the game the front: nobody has it.
static LEAVING: AtomicBool = AtomicBool::new(false);
/// The same on its way in.
static COMES: AtomicBool = AtomicBool::new(false);
fn nobody_yet_over() { LEAVING.store(false, Ordering::SeqCst); COMES.store(false, Ordering::SeqCst) }
/// How many presses of it counted, and how many of those were to open, for examples/acts.rs.
pub static OWN_COUNT: AtomicU32 = AtomicU32::new(0);
pub static OWN_OPENS: AtomicU32 = AtomicU32::new(0);
/// For the overlay's thread, which has just heard its key: this thread has to say what it means. It may
/// be held, or the overlay is on its way out, so that this press is to open it again.
/// `active`: as far as that thread knows the overlay is open. It may have shut it a moment ago, by an Escape just before.
pub fn own_key_waits(active: bool) -> bool {
    OWN_HELD.load(Ordering::SeqCst) || LEAVING.load(Ordering::SeqCst) || GOING.load(Ordering::SeqCst) > 0 || !(active && IS_OPEN.load(Ordering::SeqCst)) && !TYPING.load(Ordering::SeqCst)
}
/// For as long as this thread takes in who is in front: [`LEAVING`] is over by then, and [`IS_OPEN`] says so only at the
/// end. The overlay's key right after Escape was taken for one that shuts it there, and got lost.
struct TakenIn;
impl TakenIn { fn new() -> TakenIn { GOING.fetch_add(1, Ordering::SeqCst); TakenIn } }
impl Drop for TakenIn { fn drop(&mut self) { GOING.fetch_sub(1, Ordering::SeqCst); } }
/// For examples/acts.rs: that takes so many ms longer.
pub static SLOW_FRONT: AtomicU32 = AtomicU32::new(0);
/// The same: the overlay's thread is busy for so many ms as the overlay opens, and Windows is asked for the front a quarter
/// of that later.
pub static BUSY_OPENING: AtomicU32 = AtomicU32::new(0);
/// It does then. `repeats`: it came as one still held.
pub fn own_key(repeats: bool) { send(Cmd::OwnKey { repeats }) }
/// The overlay's thread does what it means by itself.
pub fn own_key_took() { send(Cmd::OwnKeyTook) }

impl State {
    /// Which of the hotkeys it is.
    fn own_place(&self) -> Option<usize> { self.hotkeys.iter().position(|h| matches!(h.action, Action::ToggleOverlay)) }
}
/// The same for a hotkey, once what the keyboard told before it is taken in.
fn own_hotkey_acts(repeats: bool, at: u32) -> bool {
    // Told by the keyboard as well, and done by that already: see `own_key_told`.
    let done = OWN_DONE.load(Ordering::SeqCst);
    if done != 0 && at.abs_diff(done) <= 16 { return false }
    with(|s| s.own_key.hotkey(at));
    own_acts(repeats, at)
}
fn own_acts(repeats: bool, at: u32) -> bool {
    let (acts, held) = with(|s| (s.own_key.acts(repeats, at), s.own_key.held()));
    OWN_HELD.store(held, Ordering::SeqCst);
    if acts { OWN_COUNT.fetch_add(1, Ordering::SeqCst); }
    acts
}
/// A key of the player's went down or up.
fn own_key_told(vk: u16, down: bool, at: u32, actions: &mut GameActions) {
    with(|s| s.beside.told(vk, down));
    if let Some((held, _)) = with(|s| s.own_place().and_then(|i| parse_keys(&s.hotkeys[i].shortcut))).filter(|k| k.1 == vk as u32) {
        OWN_HELD.store(with(|s| { s.own_key.told(down, at); s.own_key.held() }), Ordering::SeqCst);
        // No hotkey any more, and Windows gives it to nobody: the overlay has the front, and its thread is at a picture.
        if down && overlay_unaware(at) && own_beside(held) && own_acts(false, at) {
            log("the overlay's own key before the overlay's thread had the keyboard: it shuts");
            OWN_DONE_KEY.store(vk as u32, Ordering::SeqCst);
            OWN_DONE.store(at, Ordering::SeqCst);
            own_key_pressed(at);
        }
    }
    if vk != VK_ESCAPE.0 { return }
    if !down {
        if with(|s| s.escape.is_held()) { log("Escape is let go, by the keyboard's word: the next is the game's") }
        with(|s| s.escape.let_go());
        return escape_as_kept()
    }
    // The game got it too: nothing can be done about that.
    let since = with(|s| { s.escape_at = Some(at); quick::escape_after(s.check_at, at) });
    let after = since.is_some();
    // 0 or less: by the two times it would have been the earlier one, and the check opened.
    if let Some(ms) = since {
        if actions.escaped() { log(format!("Escape after an item's key, during its copy: nothing opens for it, {ms} ms by Windows' clock")) }
        // So that a check that opens in spite of an Escape, with no line at all, means that Windows never told of that key.
        else if ms <= 3000 { log(format!("Escape {ms} ms after an item's key, with no copy under way")) }
    }
    if after && (with(|s| !s.open) && lock(&OPENING).end()) {
        not_opened(false);
        log("Escape right after the check's key, before the overlay was in front: it stays shut");
    }
    else if after && with(|s| s.open && s.check_front.is_some_and(|front| quick::before(at, front))) {
        log("Escape right after the check's key, before the overlay was in front: it shuts");
        focus_game_now();
    }
    else if own_opening_ends() || with(|s| s.open && s.own_front.is_some_and(|front| quick::before(at, front))) {
        log("Escape right after the overlay's key, before the overlay was in front: it shuts");
        focus_game_now();
    }
    else if overlay_unaware(at) {
        log("Escape before the overlay's thread had the keyboard: it shuts");
        ESCAPE_DONE.store(at, Ordering::SeqCst);
        focus_game_now();
    }
}
/// The overlay had the front then, and its thread had yet to hear of it.
fn overlay_unaware(at: u32) -> bool {
    with(|s| s.open && !s.kept) && match KNOWS_AT.load(Ordering::SeqCst) { 0 => true, knows => !quick::before(knows, at) }
}
/// With just what belongs beside the overlay's own key: Space alone is typed.
fn own_beside(m: HOT_KEY_MODIFIERS) -> bool {
    let down = |k: VIRTUAL_KEY| unsafe { GetAsyncKeyState(k.0 as i32) } < 0;
    let wants = quick::Beside { shift: m.contains(MOD_SHIFT), ctrl: m.contains(MOD_CONTROL), alt: m.contains(MOD_ALT) };
    let now = quick::Beside { shift: down(VK_SHIFT), ctrl: down(VK_CONTROL), alt: down(VK_MENU) };
    !down(VK_LWIN) && !down(VK_RWIN) && with(|s| s.beside).just(wants, now)
}
/// The overlay's key was pressed, and what comes after it says that the overlay is to stay shut. False: none is on its way.
fn own_opening_ends() -> bool {
    if !with(|s| s.own_opens && !s.open) || !lock(&OPENING).end() { return false }
    not_opened(false);
    true
}
/// Said once or twice a hold: its repeats come closer than this, but for the first one.
fn own_ignored(repeats: bool, at: u32) {
    static SAID: Mutex<Option<Instant>> = Mutex::new(None);
    if lock(&SAID).replace(Instant::now()).is_some_and(|t| t.elapsed() <= Duration::from_millis(300)) { return }
    log(format!("the overlay's own key came as one still held, so it does nothing: {}, {}", if repeats { "it came as a repeat" } else { "it came as a new one" }, with(|s| s.own_key.words(at))))
}
fn own_key_pressed(at: u32) {
    with(|s| s.check_at = None);
    stop_track();
    // Shut already, but for Windows' word on it.
    if LEAVING.swap(false, Ordering::SeqCst) && with(|s| std::mem::take(&mut s.open)) {
        IS_OPEN.store(false, Ordering::SeqCst);
        emit(Event::Focus { game: true, overlay: false });
    }
    if with(|s| s.open) { focus_game_now() }
    else if own_opening_ends() { log("the overlay's own key again, before the overlay was there: it stays shut") }
    else if open_overlay(true).is_some() {
        OWN_OPENS.fetch_add(1, Ordering::SeqCst);
        with(|s| (s.own_opens, s.own_asked) = (true, Some(at)));
    }
    else if with(|s| s.overlay == 0) { log("the overlay's own key does nothing: the overlay isn't made yet") }
}
/// So that no press falls between the two: the key is ours before the game has the front.
fn register_own() {
    if with(|s| s.registered > 0 || s.own_registered) { return }
    // The same key, while a site has the keyboard.
    unsafe { let _ = UnregisterHotKey(None, SITE_ID); }
    with(|s| s.site_key.refused());
    let Some((i, (m, vk))) = with(|s| s.own_place().map(|i| (i, s.hotkeys[i].shortcut.clone()))).and_then(|(i, k)| Some((i, parse_keys(&k)?))) else { return };
    let on = unsafe { RegisterHotKey(None, FIRST_ID + i as i32, m, vk) }.is_ok();
    with(|s| s.own_registered = on);
}
/// All the others go, and it stays till the overlay has the front.
fn unregister_others() {
    watcher::keys_in(0);
    let (n, own) = with(|s| (std::mem::take(&mut s.registered), s.own_place()));
    for i in (0..n).filter(|i| Some(*i) != own) { unsafe { let _ = UnregisterHotKey(None, FIRST_ID + i as i32); } }
    with(|s| s.own_registered |= n > 0 && own.is_some());
}
/// Opened over another program, from the menu by the clock: the overlay goes, and the player is back in that one, not in
/// the game. False: it isn't open, or was opened over the game.
fn back_to_theirs() -> bool {
    // Without the keyboard it lies over the game, however it came there.
    if with(|s| !s.open || s.kept) { return false }
    let theirs = match with(|s| s.before.back()) { Last::Game => return false, Last::Program(w) => w, Last::Nobody => 0 };
    with(|s| (s.site_told, s.own_asked) = (false, None));
    let fg = unsafe { GetForegroundWindow() }.0 as isize;
    // The player is somewhere else by now: nothing is brought up. Nobody in front is the overlay's own way in.
    let ours = with(|s| fg == s.overlay || s.friends.contains(&fg)) || fg == 0 && COMES.load(Ordering::SeqCst);
    if !ours { on_foreground(); return true }
    let there = theirs != 0 && on_screen(hwnd(theirs));
    // Closed or minimised since: the desktop has the keyboard then, as Windows would pick the next one by itself, maybe
    // the game. That brings no window up.
    let to = if there { hwnd(theirs) } else { unsafe { GetShellWindow() } };
    shut_for(to, &format!("the overlay was opened over another program: {}", if there { "back to that one" } else { "that one is gone or minimised, so nothing is brought up" }));
    true
}
/// The overlay goes, and this one has the front in place of the game.
fn shut_for(to: HWND, why: &str) {
    click_through(true);
    // From a window of ours Windows lets us say who is next: nothing is joined.
    let given = !to.0.is_null() && unsafe { SetForegroundWindow(to) }.as_bool();
    log(format!("{why}{}", if given { "" } else { ", which Windows refused" }));
    // Not when Windows tells of it: a program that is slow to answer isn't in front yet, and the overlay would lie over it.
    nobody_yet_over();
    let friends = with(|s| { (s.open, s.site_told, s.site_again) = (false, false, None); s.friends.clone() });
    if !friends.is_empty() { overlay_window::out_of_the_way(friends, overlay_window::LATER) }
    stop_track();
    site_key();
    check_again();
    listen();
    place();
    emit(Event::Focus { game: false, overlay: false });
    if unsafe { GetForegroundWindow() } == to { on_foreground() }
}
/// When the overlay last opened.
static OPENED: Mutex<Option<Instant>> = Mutex::new(None);
/// The game was minimised under the open overlay, by Windows + M say. The overlay has the front then, so Windows tells of
/// nobody new, and it would stay over the desktop. Not one that goes down by itself as the overlay opens, as a game in
/// fullscreen does: the player has just asked for the overlay.
fn game_minimised() -> bool {
    let (game, open) = with(|s| (s.game, s.open));
    if !open || game == 0 || !unsafe { IsIconic(hwnd(game)) }.as_bool() { return false }
    let fg = unsafe { GetForegroundWindow() }.0 as isize;
    if !with(|s| fg == s.overlay || s.friends.contains(&fg)) || lock(&OPENED).is_some_and(|t| t.elapsed() < Duration::from_secs(1)) { return false }
    if !back_to_theirs() { shut_for(unsafe { GetShellWindow() }, "the game was minimised under the open overlay, which goes with it") }
    true
}
/// Where the player can see it: not closed, hidden, minimised or on another desktop of Windows'.
fn on_screen(w: HWND) -> bool {
    use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
    let mut cloaked = 0u32;
    unsafe {
        let _ = DwmGetWindowAttribute(w, DWMWA_CLOAKED, (&raw mut cloaked).cast(), size_of::<u32>() as u32);
        IsWindow(Some(w)).as_bool() && IsWindowVisible(w).as_bool() && !IsIconic(w).as_bool() && cloaked == 0
    }
}
/// The game's hotkeys are back at once, not when Windows gets round to telling that it is in front.
fn focus_game_now() {
    let (game, open) = with(|s| (s.game, s.open));
    if !open || back_to_theirs() || game == 0 { return }
    if !elsewhere() { register_own() }
    with(|s| (s.site_told, s.own_asked) = (false, None));
    // With Ctrl held all along the check's key is ours before the game can hear it.
    let leaves = |on: bool| { with(|s| s.again.leaves(on)); check_again() };
    if !elsewhere() { leaves(true) }
    focus_game();
    if !with(|s| s.open) { return leaves(false) }
    let fg = unsafe { GetForegroundWindow() }.0 as isize;
    if fg == game { on_foreground(); return leaves(false) }
    // Given, and the game has yet to take it: the key stays ours meanwhile.
    if fg == 0 { LEAVING.store(true, Ordering::SeqCst); return leaves(false) }
    leaves(false);
    // Refused. A site still has its key.
    unregister();
}

/// The low-level mouse hook runs only while a check is tracked or pinned, or the
/// dock is on screen with places to click. It never waits for the drawing thread.
fn hook_mouse() {
    if with(|s| s.mouse_hook.is_some()) { return }
    let h = unsafe { SetWindowsHookExW(WH_MOUSE_LL, Some(on_mouse), None, 0) }.ok();
    with(|s| s.mouse_hook = h);
}
fn unhook_mouse() {
    let hook = with(|s| if s.track.is_none() && s.zone.is_none() && !s.touch.live() && !s.lifted.has_ctrl() { s.mouse_hook.take() } else { None });
    if let Some(h) = hook { unsafe { let _ = UnhookWindowsHookEx(h); } }
}
fn stop_track() {
    with(|s| s.track = None);
    unhook_mouse();
}

// ---- The dock's places, while the game has the keyboard ----

fn since_start() -> Duration {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed()
}
/// For [`Touch`], which counts in ms.
fn clock() -> f64 { since_start().as_secs_f64() * 1000. }
/// From the window's top left, as the areas are.
fn in_window(p: POINT) -> (i32, i32) { with(|s| (p.x - s.rect.x, p.y - s.rect.y)) }
fn mouse_at() -> (i32, i32) {
    let mut p = POINT::default();
    unsafe { let _ = GetCursorPos(&mut p); }
    in_window(p)
}
/// When a browser window was last found under the overlay, in Windows' ticks.
static LIFTED: AtomicU32 = AtomicU32::new(0);
/// The overlay's window.
pub fn overlay() -> isize { overlay_window::get() }
/// Of the screen, for any thread.
pub fn mouse_now() -> (i32, i32) {
    let mut p = POINT::default();
    unsafe { let _ = GetCursorPos(&mut p); }
    (p.x, p.y)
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
            // Never from the hook. The box opened a moment ago, so its thread is all but sure to answer at once.
            Act::TakeKeys => take_keys(),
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
    let (front, shown) = with(|s| (if s.open { touch::Front::Open } else if s.typing { touch::Front::Typing } else if s.game_active { touch::Front::Game } else { touch::Front::Away }, s.overlay != 0 && (s.show || s.quiet) && !gone(s) && !overlay_window::hangs()));
    let (at, down) = (mouse_at(), buttons_down());
    touched(with(|s| s.touch.state(front, shown, at, &down, clock())));
}
/// The overlay comes to the front for a box, if its thread answers. Else it is asked again soon, as long as the box waits.
fn take_keys() {
    let ov = with(|s| s.overlay);
    let there = elsewhere() || overlay_window::answers(hwnd(ov), 50);
    with(|s| s.take_again = !there);
    if there && !elsewhere() { force_foreground(hwnd(ov)); }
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
    let alt = alt_down();
    // Not with a key held: its end would go to the overlay, and the game would think it still down.
    if with(|s| { let again = s.take_again && s.touch.coming(); s.take_again = again; again }) && !any { take_keys() }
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

/// For the log: who has the front, and whether that's the game or the overlay.
fn in_front() -> String {
    let fg = unsafe { GetForegroundWindow() };
    let who = if fg.0.is_null() { "nobody" } else if fg.0 as isize == overlay_window::get() { "the overlay" } else if fg.0 as isize == now().window { "the game" } else { "another window" };
    format!("in front is {who} ({:#x}), the overlay is {}", fg.0 as isize, if IS_OPEN.load(Ordering::SeqCst) { "open" } else { "shut" })
}

// ---- The game window ----

fn title_of(w: HWND) -> String {
    let mut b = [0u16; 256];
    let n = unsafe { GetWindowTextW(w, &mut b) };
    String::from_utf16_lossy(&b[..n.max(0) as usize])
}

fn class_of(w: HWND) -> String {
    let mut b = [0u16; 256];
    let n = unsafe { GetClassNameW(w, &mut b) };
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
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(w, Some(&mut pid)) };
    watcher::again(w.0 as isize, pid);
    woke_background::log::game_runs(true);
    crate::admin::game(w.0 as isize);
    unsafe {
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
    if deaf(ev) { return }
    match ev {
        EVENT_SYSTEM_FOREGROUND | EVENT_SYSTEM_MINIMIZEEND => {
            // The event's own window may not be in front yet, or no more.
            if game == 0 || w == unsafe { GetForegroundWindow() } { follow(w) }
            on_foreground();
        }
        // To or from a screen of Windows' own, an admin prompt say: what was let go there nobody heard.
        EVENT_SYSTEM_DESKTOPSWITCH => { ctrl_ended("a screen of Windows' own"); with(|s| s.lifted.forget(End::Away)); check_again() }
        EVENT_OBJECT_LOCATIONCHANGE if w.0 as isize == game && obj == OBJID_WINDOW.0 => if !game_minimised() { place() },
        EVENT_OBJECT_DESTROY if w.0 as isize == game && obj == OBJID_WINDOW.0 => game_gone(),
        _ => {}
    }
}
/// Only examples/acts.rs sets it, by the rig: 1 loses half of the events on who is in front, 2 all, 3 also those of the game's window.
pub static DEAF: AtomicU32 = AtomicU32::new(0);
fn deaf(ev: u32) -> bool {
    let how = DEAF.load(Ordering::Relaxed);
    if how == 0 { return false }
    static N: AtomicU32 = AtomicU32::new(1);
    let odd = N.fetch_add(1, Ordering::Relaxed).wrapping_mul(2_654_435_761) >> 13 & 1 == 1;
    match ev { EVENT_SYSTEM_FOREGROUND | EVENT_SYSTEM_MINIMIZEEND => how > 1 || odd, EVENT_OBJECT_DESTROY | EVENT_OBJECT_LOCATIONCHANGE => how > 2, _ => false }
}
/// Nobody in front, and not by us: a screen of Windows' own, where Ctrl or Alt may be let go unheard.
fn with_nobody() {
    if COMES.load(Ordering::SeqCst) || LEAVING.load(Ordering::SeqCst) || with(|s| s.asked_front).is_some_and(|t| t.elapsed() < COMING) { return }
    with(|s| { s.lifted.forget(End::Away); s.again.unheard() });
    bare_says(|| "nobody in front".into());
    check_again();
}
/// This one is in front: the overlay goes back there, opened from the menu by the clock.
fn used(fg: isize) {
    if fg == 0 || with(|s| fg == s.overlay || s.friends.contains(&fg)) { return }
    let game = with(|s| s.game) == fg;
    if !game && front::passes_by(&class_of(hwnd(fg))) { return }
    with(|s| s.before.front(if game { Last::Game } else { Last::Program(fg) }))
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
    if fg == 0 { with_nobody() }
    if snips {
        if front::counts_in_a_snip(who, seen, with(|s| s.snip.waits())) { on_foreground() }
        return
    }
    // From one program to another nothing else is to be put right.
    used(fg);
    if !front::missed(who, seen) { return }
    log(format!("no event told who is in front: {who:?}, the app had {seen:?}"));
    on_foreground();
}
/// The game's end that no event told.
fn look_gone() {
    let game = with(|s| s.game);
    if game == 0 || !watcher::is_gone() { return }
    log("no event told that the game's window is gone");
    game_gone();
}
/// The overlay keeps clicks or keys from the game: open, typed in, or with the mouse on the dock. Not while a window
/// beside it has the keyboard, on a thread of its own: what is typed there mustn't end up in the game.
fn takes(fg: isize) -> bool {
    let mine = fg == 0 || fg == overlay_window::get() || fg == now().window;
    mine && (IS_OPEN.load(Ordering::SeqCst) || TYPING.load(Ordering::SeqCst)) || catcher::ON.load(Ordering::SeqCst)
}
/// Looks who is in front, only while there is a game and with the look at its log
/// (`woke_base::pulse`): one read of a number each time. The platform thread hears of
/// it when it's someone else than that thread last saw, twice within 15 ms, so one on
/// its way is mostly left alone; if not, that thread finds nothing amiss. Today's app
/// looks every 83 ms; here a change nobody told of is put right within 250: 220 and at
/// most 14 later to share a waking, then 15. Within 263 when the look before came early,
/// with one at the log that was asked for at once. Windows may add a few ms to each.
mod watcher {
    use super::*;
    use woke_base::pulse;
    const EVERY: Duration = Duration::from_millis(220);
    const AGAIN: Duration = Duration::from_millis(15);
    const NAME: &str = "front look";
    static SEEN: AtomicIsize = AtomicIsize::new(-1);
    static ON: AtomicBool = AtomicBool::new(false);
    /// The game's window and its process: Windows gives a window's number out again.
    static GAME: AtomicIsize = AtomicIsize::new(0);
    static PROCESS: AtomicU32 = AtomicU32::new(0);
    /// Looks until the refused hotkeys are tried again. 0: there are none.
    static KEYS: AtomicU32 = AtomicU32::new(0);
    static LOOK: OnceLock<pulse::Look> = OnceLock::new();

    pub fn seen(front: isize) { SEEN.store(front, Ordering::Relaxed) }
    pub fn keys_in(looks: u32) { KEYS.store(looks, Ordering::Relaxed) }
    pub fn is_gone() -> bool {
        let now = process_of(hwnd(GAME.load(Ordering::Relaxed)));
        now == 0 || now != PROCESS.load(Ordering::Relaxed)
    }
    fn post(what: u32) { let _ = unsafe { PostThreadMessageW(super::THREAD.load(Ordering::SeqCst), what, WPARAM(0), LPARAM(0)) }; }
    /// A game was found.
    pub fn again(game: isize, process: u32) {
        GAME.store(game, Ordering::Relaxed);
        PROCESS.store(process, Ordering::Relaxed);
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
                beat(fg);
                if is_gone() { post(WM_GONE); return Some(EVERY) }
                // With nobody in front too the hotkeys are on, for as long as that lasts: no tries then.
                if fg == GAME.load(Ordering::Relaxed) && KEYS.try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1)) == Ok(1) { post(WM_KEYS) }
                if fg == SEEN.load(Ordering::Relaxed) { return Some(EVERY) }
                if before != Some(fg) { odd = Some(fg); return Some(AGAIN) }
                post(WM_FRONT);
                Some(EVERY)
            })
        });
        pulse::again(NAME);
    }
    pub fn stop() { ON.store(false, Ordering::Relaxed) }
    /// The overlay's thread says a word each time, only while it has the mouse or the keyboard ([`takes`]).
    /// At rest this is one look at three switches.
    fn beat(fg: isize) {
        let takes = takes(fg);
        // Not both locks at once: what is posted may be heard right away.
        let look = lock(&BEAT).look(takes, since_start());
        unsafe {
            let _ = match look {
                Look::Rest => return,
                Look::Ask => PostMessageW(Some(hwnd(overlay_window::get())), PING, WPARAM(0), LPARAM(0)),
                Look::Hung => PostThreadMessageW(super::THREAD.load(Ordering::SeqCst), WM_HUNG, WPARAM(0), LPARAM(0)),
            };
        }
    }
}
fn game_gone() {
    watcher::stop();
    woke_background::log::game_runs(false);
    crate::admin::game(0);
    with(|s| s.snip.back());
    if lock(&OPENING).end() { not_opened(false) }
    overlay_window::ask(false, |o| o.through = true);
    nobody_yet_over();
    ctrl_off();
    with(|s| { s.lifted.forget(End::Away); s.escape.let_go(); (s.site_told, s.site_again) = (false, None); s.game = 0; s.game_active = false; s.open = false; s.kept = false; s.typing = false; s.rect = Rect::default() });
    escape_as_kept();
    stop_track();
    unregister();
    listen();
    place();
    emit(Event::GameGone);
    // An event brings no message: without one nothing starts to look for the next game.
    wake();
}

fn on_foreground() {
    let _taken_in = TakenIn::new();
    let fg = unsafe { GetForegroundWindow() }.0 as isize;
    watcher::seen(fg);
    let (game, overlay, was_game, was_open) = with(|s| (s.game, s.overlay, s.game_active, s.open));
    let is_game = game != 0 && fg == game;
    let mut friends = with(|s| s.friends.clone());
    friends.retain(|w| unsafe { IsWindow(Some(hwnd(*w))) }.as_bool());
    with(|s| s.friends = friends.clone());
    let is_overlay = overlay != 0 && fg == overlay || friends.contains(&fg);
    if fg != 0 { nobody_yet_over() }
    let slow = SLOW_FRONT.load(Ordering::Relaxed);
    if slow > 0 { std::thread::sleep(Duration::from_millis(slow as u64)) }
    if fg == overlay && fg != 0 {
        let last = LAST_FRONT.load(Ordering::SeqCst);
        if MAY_COME_LATE.swap(false, Ordering::SeqCst) && !was_open && last != 0 && !with(|s| s.touch.typing()) {
            log("the overlay came to the front long after it was asked for: it stays shut");
            // Refused, or closed since: then it is open, as in front it must not be unseen.
            if force_foreground(hwnd(last)) { return }
            // That took a moment, and the player may have gone on.
            if unsafe { GetForegroundWindow() }.0 as isize != fg { return on_foreground() }
        }
    } else if fg != 0 && !is_overlay { LAST_FRONT.store(fg, Ordering::SeqCst) }
    // It was to be ready for the game, and the player went elsewhere.
    if fg != 0 && !is_game && !is_overlay && with(|s| s.own_registered) { unregister() }
    // Before all that returns here: a snipping tool has an Escape of its own.
    if fg != 0 && !is_game { with(|s| s.escape.let_go()) }
    // On the lock screen, say: Ctrl may be let go there unheard, and D is the game's again after it. A click on a check
    // without the keyboard only gives it that.
    if !is_game && with(|s| s.kept) {
        if !is_overlay && fg != 0 { ctrl_ended("another program over a check without the keyboard") }
        with(|s| s.lifted.forget(End::Away));
    }
    if fg == 0 { with_nobody() }
    if is_game && with(|s| std::mem::take(&mut s.ctrl_owed)) && unsafe { GetAsyncKeyState(VK_CONTROL.0 as i32) } >= 0 { send_keys(&[key(0x11, false)]); }
    // Nothing of a copy stays down in another window, and Alt isn't pressed again there.
    if fg != 0 && !is_game {
        ctrl_off();
        if !is_overlay { with(|s| s.lifted.forget(End::Away)); ctrl_ended("another program in front") }
    }
    escape_as_kept();
    // From one of ours to another nothing below changes. And with the game in front it goes before the game's own come.
    site_key();
    if snipping(is_game, is_overlay, was_game, was_open || with(|s| s.typing)) { return }
    used(fg);
    if fg != 0 && !is_game && !is_overlay && process_of(hwnd(fg)) != std::process::id() && lock(&OPENING).left() { not_opened(false) }
    // Nobody has it, or not yet: the game was the last, and stays that until a window
    // has it. Its hotkeys are the way back, see `game_from_nobody`.
    let (kept, asked) = with(|s| (s.kept, s.asked_front.is_some()));
    // Windows may tell of the game once more right after it refused the overlay.
    if is_game && front::told_again(kept, asked) { return place() }
    // Asked for, and the one to have it hasn't taken it yet: this is about the one before.
    if fg == 0 && (COMES.load(Ordering::SeqCst) || LEAVING.load(Ordering::SeqCst)) { return place() }
    if fg == 0 && (was_game || kept) && !unsafe { IsIconic(hwnd(game)) }.as_bool() { return place() }
    if kept { with(|s| s.kept = false); if !is_game { unregister() } }
    escape_as_kept();
    // The overlay covers the whole game: in front, it would take their clicks. It may still be on its
    // way up: then `Cmd::Lift` follows.
    if fg == overlay {
        above::lift(&friends);
    }
    // In front for a box on the dock: that doesn't open it.
    let typing = fg == overlay && overlay != 0 && !was_open && with(|s| s.touch.typing());
    let was_typing = with(|s| std::mem::replace(&mut s.typing, typing));
    let open = is_overlay && !typing;
    if is_game == was_game && open == was_open && typing == was_typing { place(); return }
    with(|s| { s.game_active = is_game; s.open = open });
    // By a click on a window of ours beside it, with no opening of its own.
    if open && !was_open { *lock(&OPENED) = Some(Instant::now()); with(|s| s.before.opens(was_game || was_typing)) }
    if was_open != open {
        click_through(!open);
        // A tool's window whose own thread is stuck doesn't hear that it is to go, and would lie over the game.
        if !open && !friends.is_empty() { overlay_window::out_of_the_way(friends, overlay_window::LATER) }
        // Windows may have told of the next one while that waited: the rest was done for it.
        if with(|s| (s.game_active, s.open)) != (is_game, open) {
            // But for the hotkeys: it took them for those of the one before.
            let (wants, has) = with(|s| (s.game_active || s.kept, s.registered > 0));
            if wants != has { if wants { register() } else { unregister() } }
            return
        }
    }
    // Asked by us, there is a line of who did it before this one.
    if was_open && !open && !with(|s| s.asked_front).is_some_and(|t| t.elapsed() < COMING) { log(format!("the overlay lost the front unasked, to {}", if is_game { "the game" } else if fg == 0 { "nobody" } else { "another program" })) }
    if !open { with(|s| (s.site_told, s.site_again) = (false, None)); site_key() }
    if is_game != was_game { if is_game { register() } else { unregister() } }
    // The Alt of the key that opened it may be held still.
    check_again();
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
/// It has the keyboard for a box on the dock.
static TYPING: AtomicBool = AtomicBool::new(false);
/// Over the game's picture, on screen only with something to show while the
/// game or the overlay has focus.
fn place() {
    let (game, overlay, show, last) = with(|s| (s.game, s.overlay, (s.show || s.quiet) && !gone(s) && (s.game_active || s.open || s.typing), s.rect));
    IS_OPEN.store(with(|s| s.open), Ordering::SeqCst);
    TYPING.store(with(|s| s.typing), Ordering::SeqCst);
    touch_state();
    // While the dock is up all game long nothing comes after this that needs it done.
    let wait = !with(|s| s.quiet);
    unsafe {
        let mut r = last;
        if game != 0 && !IsIconic(hwnd(game)).as_bool() {
            let mut rc = RECT::default();
            let mut pt = POINT::default();
            if GetClientRect(hwnd(game), &mut rc).is_ok() && ClientToScreen(hwnd(game), &mut pt).as_bool() && rc.right > 0 && rc.bottom > 0 {
                r = Rect { x: pt.x, y: pt.y, w: rc.right, h: rc.bottom };
            }
        }
        // Windows' scaling can change with the game standing where it was.
        let dpi = if r.w > 0 { GetDpiForWindow(hwnd(game)).max(96) } else { 0 };
        let scaled = dpi != 0 && game != 0 && with(|s| std::mem::replace(&mut s.dpi, dpi)) != dpi;
        if (r != last || scaled) && r.w > 0 {
            with(|s| s.rect = r);
            if overlay != 0 { overlay_window::ask(wait, |o| o.at = Some(r)) }
            emit(Event::GameRect { rect: r, scale: dpi as f32 / 96.0 });
        }
        *NOW.lock().unwrap_or_else(|e| e.into_inner()) = with(|s| Now { window: s.game, game: (s.game != 0).then_some(s.rect), focused: s.game_active, open: s.open });
        if overlay == 0 { return }
        if show && !IsWindowVisible(hwnd(overlay)).as_bool() { crate::overlay::mark("window shown") }
    }
    overlay_window::ask(wait, |o| o.shown = show);
}

/// What was pressed on the overlay before the game got everything back, or long ago with the overlay shut by now.
fn from_before() -> bool {
    let at = unsafe { GetMessageTime() } as u32;
    // Windows' clock starts over after 49 days: only what is near counts.
    let since = |t: u32| t.wrapping_sub(at) as i32;
    let let_go = LET_GO.load(Ordering::SeqCst);
    let_go != 0 && (1..600_000).contains(&since(let_go))
        || !IS_OPEN.load(Ordering::SeqCst) && !TYPING.load(Ordering::SeqCst) && since(ticks() as u32) > answers::LATE.as_millis() as i32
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
        // It hung, and the game has long had everything back: what was pressed on it then does nothing now.
        if matches!(msg, WM_LBUTTONDOWN | WM_LBUTTONDBLCLK | WM_RBUTTONDOWN | WM_RBUTTONDBLCLK | WM_MBUTTONDOWN | WM_MBUTTONDBLCLK | WM_XBUTTONDOWN | WM_XBUTTONDBLCLK | WM_KEYDOWN | WM_SYSKEYDOWN | WM_CHAR | WM_MOUSEWHEEL)
            && from_before() { return LRESULT(0) }
        if msg == WM_KEYDOWN && w.0 == VK_ESCAPE.0 as usize && ESCAPE_DONE.load(Ordering::SeqCst) == unsafe { GetMessageTime() } as u32 { return LRESULT(0) }
        // What it types comes with the same time.
        if (matches!(msg, WM_KEYDOWN | WM_SYSKEYDOWN) && w.0 == OWN_DONE_KEY.load(Ordering::SeqCst) as usize || msg == WM_CHAR)
            && match OWN_DONE.load(Ordering::SeqCst) { 0 => false, at => at == unsafe { GetMessageTime() } as u32 } { return LRESULT(0) }
        if msg == PING { lock(&BEAT).answered(); return LRESULT(0) }
        // Opened, it goes up when this thread gets to it: after the others were lifted, if it was drawing.
        if msg == WM_WINDOWPOSCHANGED && unsafe { above::rose(l) } { send(Cmd::Lift) }
        if msg == catcher::HANDED { return unsafe { catcher::handed(h, |m, w, l| DefSubclassProc(h, m, w, l)) } }
        if msg == WM_MOUSEMOVE { catcher::AGAIN.heard(l.0) }
        // The real mouse is over the catcher: that's no leaving.
        if msg == WM_MOUSELEAVE && catcher::ON.load(Ordering::SeqCst) { return LRESULT(0) }
        unsafe {
            let from = Instant::now();
            let done = DefSubclassProc(h, msg, w, l);
            if from.elapsed() >= SLOW { log(format!("slow: the overlay's window took {} ms for message {msg:#x}", from.elapsed().as_millis())) }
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

fn click_through(on: bool) { overlay_window::ask(true, |o| o.through = on) }

// ---- Focus ----

/// False: Windows refused.
fn force_foreground(target: HWND) -> bool {
    let a = timed("asking Windows for the front", || ask_front(target));
    if let Asked { given: false, gone: false, .. } = a { log(format!("Windows refused to change who is in front: {}; {}", in_front(), a.how())) }
    a.given
}
/// A call for the front that was given up still runs, and may bring the overlay there once the game goes on.
static MAY_COME_LATE: AtomicBool = AtomicBool::new(false);
/// The last window in front that isn't the overlay.
static LAST_FRONT: AtomicIsize = AtomicIsize::new(0);
/// The ordinary way was refused. Only for a press of the player's that is still wanted, and with the game in front.
fn ask_as_the_game(ov: isize) -> bool {
    let left = lock(&OPENING).pressed(since_start());
    let game = with(|s| s.game);
    let (Some(left), true) = (left, game != 0 && unsafe { GetForegroundWindow() }.0 as isize == game) else { return false };
    let from = Instant::now();
    // Windows tells of the game once more after a refusal, and that may come while this waits: it's open all the same.
    with(|s| s.kept = true);
    let said = shared::ask(game, ov, left);
    with(|s| s.kept = false);
    if said == shared::Said::TooLong { MAY_COME_LATE.store(true, Ordering::SeqCst) }
    log(format!("the overlay {}, {} ms", said.words(), from.elapsed().as_millis()));
    said == shared::Said::Given
}
/// What came of asking. `gone`: somebody else came to the front meanwhile, so nobody was asked.
struct Asked { given: bool, joined: bool, answered: bool, error: u32, gone: bool }
impl Asked {
    /// For the log: how it was asked, and how long after the hotkey that wanted it.
    fn how(&self) -> String {
        let now = since_start();
        let (since, keys) = with(|s| (now.saturating_sub(s.hotkey.0), s.hotkey.1.clone()));
        let held = keys.iter().any(|k| unsafe { GetAsyncKeyState(*k as i32) } < 0);
        let key = if keys.is_empty() { "no hotkey before it".into() } else { format!("{} ms after a hotkey, {}", since.as_millis(), if held { "still held" } else { "let go by now" }) };
        format!("{}, error {}, {key}", if self.joined { "joined to its thread" } else if self.answered { "not joined to its thread" } else { "its thread not asked, or no answer" }, self.error)
    }
}
fn ask_front(target: HWND) -> Asked {
    unsafe {
        let me = GetCurrentThreadId();
        let (front, mut pid) = (GetForegroundWindow(), 0);
        let fg = GetWindowThreadProcessId(front, Some(&mut pid));
        // Joining its thread waits for it. From a window of ours no joining is needed: Windows lets
        // the program in front say who is next. Only one that answers is joined: a game that hangs would hold
        // every key with it. A game that loads or draws slowly gets longer, as without joining Windows may refuse.
        let ours = pid == std::process::id();
        let mut given = ours && SetForegroundWindow(target).as_bool();
        let answers = !given && fg != 0 && fg != me && overlay_window::answers(front, if ours { 50 } else { 250 });
        // The player may have gone elsewhere in that time.
        if !ours && GetForegroundWindow() != front { return Asked { given: false, joined: false, answered: answers, error: 0, gone: true } }
        let attach = answers && AttachThreadInput(me, fg, true).as_bool();
        let mut error = 0;
        if !given {
            SetLastError(WIN32_ERROR(0));
            given = SetForegroundWindow(target).as_bool();
            error = GetLastError().0;
        }
        // `BringWindowToTop`, without waiting for whose it is.
        let _ = SetWindowPos(target, Some(HWND_TOP), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS);
        if attach { let _ = AttachThreadInput(me, fg, false); }
        Asked { given, joined: attach, answered: answers, error, gone: false }
    }
}

/// The player may have gone to another program since they asked for it. `again`: by a key, see [`Opening::ask`].
fn open_overlay(again: bool) -> Option<u32> {
    if elsewhere() { log(format!("the overlay stays shut: {}", in_front())); return None }
    ask_to_open(again, false)
}
/// The overlay opens in [`opens`], once its thread has said that it's there: it gets the mouse from the thread
/// that asks, and the front here. Until then the game has all of it, and its keys work. Some: the opening's number.
fn ask_to_open(again: bool, anywhere: bool) -> Option<u32> {
    let (ov, open) = with(|s| (s.overlay, s.open && !s.kept));
    if ov == 0 || open { return None }
    let new = again || !lock(&OPENING).waits();
    let n = lock(&OPENING).ask(again, anywhere, since_start());
    if new {
        let now = since_start();
        with(|s| { s.own_opens = false; s.opening = (now, s.check_at.filter(|_| again && !anywhere)) });
        end_opens_timer();
        let t = unsafe { SetTimer(None, TIMER_OPENS, answers::LATE.as_millis() as u32 + 20, None) };
        with(|s| s.opens_timer = t);
        overlay_window::ask(false, |o| { o.through = false; o.opens = n });
    }
    Some(n)
}
fn end_opens_timer() {
    let old = with(|s| std::mem::take(&mut s.opens_timer));
    if old != 0 { let _ = unsafe { KillTimer(None, old) }; }
}
/// The overlay's thread has answered.
fn opens(n: u32) {
    let Some(anywhere) = lock(&OPENING).answered(n, since_start()) else { return };
    end_opens_timer();
    overlay_window::settled();
    if !anywhere && elsewhere() {
        log(format!("the overlay stays shut: {}", in_front()));
        return not_opened(false)
    }
    open_now()
}
fn too_late() {
    if !lock(&OPENING).late(since_start()) { return }
    all_is_back();
    log(format!("the overlay didn't answer within {} ms: it stays shut, and the game keeps its keys and clicks", answers::LATE.as_millis()));
    not_opened(true);
    stop_track();
}
/// The same where the overlay's thread said so itself: it knows, and may be at the next key's item by now. True: the
/// overlay takes no clicks from here on.
fn nothing_opens() -> bool {
    end_opens_timer();
    let through = !with(|s| s.open);
    overlay_window::ask(false, |o| { o.through = through; o.opens = 0 });
    through
}
/// An opening is over without one: nothing of it stays, nor comes later.
fn not_opened(late: bool) {
    let through = nothing_opens();
    if late { overlay_window::nobody_waits() }
    // It answered, was given the mouse, and hung right then.
    if through && overlay_window::takes_clicks() { overlay_window::out_of_the_way(with(|s| s.friends.clone()), overlay_window::SOON) }
    emit(Event::NotOpened { late });
}
/// For examples/acts.rs: Windows refuses the overlay the front from now on, or no longer.
pub static REFUSES: AtomicBool = AtomicBool::new(false);
/// Or only the ordinary way.
pub static REFUSES_PLAIN: AtomicBool = AtomicBool::new(false);
/// See `heard`.
pub static HOTKEYS_ONLY: AtomicBool = AtomicBool::new(false);
fn open_now() {
    let (ov, open) = with(|s| (s.overlay, s.open));
    if ov == 0 || open && !with(|s| s.kept) { return }
    if !open { KNOWS_AT.store(0, Ordering::SeqCst) }
    // Not by who is in front: with the menu by the clock that is a window of ours.
    let fg = unsafe { GetForegroundWindow() }.0 as isize;
    with(|s| { let played = s.game_active || s.kept || s.typing || s.game != 0 && s.game == fg; s.before.opens(played) });
    // The bare key is ours before Ctrl goes up, so that one more press isn't the game's.
    let kept = with(|s| std::mem::take(&mut s.ctrl_kept));
    // Late, over a player who plays on: shown, and the keys stay the game's, that Ctrl too.
    let late = since_start().saturating_sub(with(|s| s.opening.0));
    let plays_on = with(|s| s.opening.1.is_some_and(|key| s.plays_on.since(key, late)));
    if plays_on { log(format!("the overlay comes {} ms late, and another key was pressed since: the game keeps the keyboard", late.as_millis())) }
    let lifts = kept && !plays_on && unsafe { GetAsyncKeyState(VK_CONTROL.0 as i32) } < 0;
    if kept && !lifts && !plays_on { log("Ctrl is up already as the overlay opens") }
    with(|s| {
        // Without the listener nobody hears that Ctrl is let go. With it, one that is up for Windows and still held
        // stays so: over a check without the keyboard, or pressed for the next item once that check was shut.
        if s.listener == 0 { s.again.ctrl() } else if lifts { s.again.lifted() }
        s.again.opens(true)
    });
    bare_says(|| format!("the overlay opens, Ctrl held for it {kept}, let go by us {lifts}, heard {}", with(|s| s.listener != 0)));
    check_again();
    if lifts { send_keys(&[key(0x11, false)]); }
    // Clickable and on screen before it's focused.
    *lock(&OPENED) = Some(Instant::now());
    with(|s| { s.open = true; s.show = true; s.game_active = false; s.typing = false; s.kept = false; s.asked_front = None });
    click_through(false);
    unregister_others();
    // Once more: with its Ctrl it couldn't be taken beside the hotkey itself.
    check_again();
    listen();
    place();
    nobody_yet_over();
    let busy = BUSY_OPENING.load(Ordering::Relaxed);
    if busy > 0 { emit(Event::Busy(busy)); std::thread::sleep(Duration::from_millis(busy as u64 / 4)) }
    let given = !plays_on && !REFUSES.load(Ordering::Relaxed) && (!REFUSES_PLAIN.load(Ordering::Relaxed) && force_foreground(hwnd(ov)) || ask_as_the_game(ov));
    let (game, fg) = (with(|s| s.game), unsafe { GetForegroundWindow() }.0 as isize);
    // Known before the bare key is given back: over the game it stays ours, without a moment between.
    let stays = game != 0 && (fg == game || fg == 0 && !given);
    with(|s| { s.again.opens(false); if stays && s.open { s.kept = true; s.again.kept(true) } });
    check_again();
    // The game closed or the player went elsewhere while that waited, and it is shut.
    if !with(|s| s.open) { return on_foreground() }
    let own = with(|s| std::mem::take(&mut s.own_opens));
    with(|s| (s.own_front, s.check_front) = (own.then_some(ticks() as u32), (!own).then_some(ticks() as u32)));
    // Nobody in front: the game had it last, and the hotkeys are the way back to it.
    if stays {
        register();
        log("the overlay is open without the keyboard: Escape shuts it, a click on it takes the keyboard");
    } else {
        unregister();
        // It would lie over that program and take its clicks.
        if !given && elsewhere() { return on_foreground() }
    }
    escape_as_kept();
    // An Escape until here was the game's, and still shuts it.
    with(|s| if s.kept { *if own { &mut s.own_front } else { &mut s.check_front } = Some(ticks() as u32) });
    COMES.store(given && fg == 0, Ordering::SeqCst);
    // Refused the front, or on top already, the overlay's window hears of no move.
    send(Cmd::Lift);
    // Looked at once more, should Windows have said yes and done nothing.
    watcher::seen(-1);
    if !open { emit(Event::Focus { game: false, overlay: true }) }
}

/// Escape is ours only while the overlay lies over the game without the keyboard, and till that press is over: held
/// for longer it would open the game's menu.
#[track_caller]
fn escape_as_kept() {
    let fg = unsafe { GetForegroundWindow() }.0 as isize;
    let (wants, on) = with(|s| { let kept = s.kept && (fg == s.game || fg == 0); s.escape.kept(kept); s.again.kept(kept); (s.escape.wants(), s.escape_on) });
    check_again();
    if wants == on { return }
    let mut on = false;
    for (id, held) in [(ESCAPE_ID, HOT_KEY_MODIFIERS(0)), (SHIFT_ESCAPE_ID, MOD_SHIFT)] {
        if !wants { unsafe { let _ = UnregisterHotKey(None, id); } continue }
        match unsafe { RegisterHotKey(None, id, held | MOD_NOREPEAT, VK_ESCAPE.0 as u32) } {
            Ok(()) => on = true,
            Err(e) => log(format!("Escape can't be taken: {e}")),
        }
    }
    with(|s| s.escape_on = on);
}
/// The player holds the Ctrl of the check's key, or the Alt of an item's, and Windows counts it as up.
static CTRL_LIFTED: AtomicBool = AtomicBool::new(false);
/// A letter then is the check's key once more, and nothing typed.
pub fn ctrl_lifted() -> bool { CTRL_LIFTED.load(Ordering::SeqCst) }
/// For examples/acts.rs: the log tells of each step of the check's key alone, as with the keys logged.
pub static BARE_TOLD: AtomicBool = AtomicBool::new(false);
/// One in many second presses reaches the game, and only the order of these tells why. Never of a key in another program.
fn bare_says(what: impl FnOnce() -> String) {
    let ms = since_key().as_millis();
    if ms > 3000 || !with(|s| (s.log_keys || BARE_TOLD.load(Ordering::Relaxed)) && (s.game_active || s.open)) { return }
    log(format!("the check's key alone, {ms} ms after the hotkey: {}", what()))
}
/// The player let go of the check's Ctrl, pressed it anew, or may have without a word.
fn ctrl_ended(by: &str) {
    let was = with(|s| { let was = s.again.is_lifted(); s.again.ctrl(); was });
    bare_says(|| format!("Ctrl is the player's again by {by}{}", if was { "" } else { ", as before" }))
}
/// The check's key for as long as [`front::Again`] says, and back in the game while that Ctrl is still held.
#[track_caller]
fn check_again() {
    let by = std::panic::Location::caller().line();
    CTRL_LIFTED.store(with(|s| s.again.is_lifted() || s.lifted.is_up()), Ordering::SeqCst);
    alt_keys();
    let fg = unsafe { GetForegroundWindow() }.0 as isize;
    let leaving = LEAVING.load(Ordering::SeqCst);
    let (on, keys) = with(|s| {
        s.again.game(s.game != 0 && (fg == s.game || fg == 0 && (s.game_active || leaving)));
        (s.again_on, s.check.as_ref().and_then(|c| parse_keys(&c.shortcut)))
    });
    let Some((held, vk)) = keys else { return };
    let wants = with(|s| s.again.wants(s.hotkeys.iter().any(|h| parse_keys(&h.shortcut) == Some((MOD_NOREPEAT, vk)))));
    let one = |id: i32, held: HOT_KEY_MODIFIERS, wants: bool, on: bool| {
        if wants == on { return on }
        let done = unsafe { if wants { RegisterHotKey(None, id, held | MOD_NOREPEAT, vk) } else { UnregisterHotKey(None, id) } };
        let which = if id == BARE_ID { "it" } else { "the one with Ctrl" };
        bare_says(|| format!("{which} is {}, by line {by}, in front {fg:#x}{}", if wants { "taken" } else { "given back" }, done.as_ref().map_or_else(|e| format!(", refused: {e}"), |_| String::new())));
        // With its Ctrl it can't be beside the hotkey itself, and is tried once more.
        if let Err(e) = &done && wants && id == BARE_ID { log(format!("the check's key alone can't be taken: {e}")) }
        wants && done.is_ok()
    };
    let on = (one(BARE_ID, HOT_KEY_MODIFIERS(0), wants.0, on.0), one(AGAIN_ID, held, wants.1, on.1));
    with(|s| s.again_on = on);
}
/// The Alt the player holds, also while it's up for a copy.
fn alt_down() -> bool { with(|s| s.lifted.is_up()) || unsafe { GetAsyncKeyState(VK_MENU.0 as i32) < 0 } }
/// The hotkeys with Alt in them, without it, for as long as the player holds an Alt that is up: a plain F is a skill or a flask.
fn alt_keys() {
    let (wants, ctrl, on) = with(|s| (s.lifted.is_up() && (s.game_active || s.kept || s.again.wants(false).1), s.lifted.has_ctrl(), !s.alt_on.is_empty()));
    if wants == on && (!on || with(|s| s.alt_with_ctrl) == ctrl) { return }
    for (id, ..) in with(|s| std::mem::take(&mut s.alt_on)) { unsafe { let _ = UnregisterHotKey(None, id); } }
    if !wants { return }
    let (keys, by) = with(|s| (s.hotkeys.clone(), s.alt_by.clone()));
    let mut on = vec![];
    // The one just pressed first. Of one that doesn't keep them its Shift and Ctrl are up too.
    let mut order: Vec<usize> = (0..keys.len()).collect();
    order.sort_by_key(|i| by.as_ref() != Some(&keys[*i]));
    for i in order {
        let Some((m, vk)) = parse_keys(&keys[i].shortcut).filter(|k| k.0.contains(MOD_ALT)) else { continue };
        let m = if by.as_ref() == Some(&keys[i]) && !keys[i].keep_mod_keys { MOD_NOREPEAT } else { HOT_KEY_MODIFIERS(m.0 & !MOD_ALT.0) };
        // Those with a Ctrl of their own: with ours down the player holds none.
        for (id, m, now) in [(ALT_ID, m, !(ctrl && m.contains(MOD_CONTROL))), (CTRL_ALT_ID, m | MOD_CONTROL, ctrl && !m.contains(MOD_CONTROL))] {
            // Our own Ctrl + C would set that one off. And one taken by another of ours: see `with_its_alt`.
            if !now || vk == b'C' as u32 && m.contains(MOD_CONTROL) { continue }
            if unsafe { RegisterHotKey(None, id + i as i32, m, vk) }.is_ok() { on.push((id + i as i32, vk as u16, m.contains(MOD_SHIFT))) }
        }
    }
    with(|s| (s.alt_on, s.alt_with_ctrl) = (on, ctrl));
}
/// This key is one of those, with what else is held: our Ctrl beside it does no harm.
fn taken_with_ctrl(vk: u16) -> bool {
    let shift = unsafe { GetAsyncKeyState(VK_SHIFT.0 as i32) < 0 };
    with(|s| s.alt_on.iter().any(|k| k.0 >= CTRL_ALT_ID && (k.1, k.2) == (vk, shift)))
}
/// A hotkey that came while Alt is held and up: the one with Alt, if there is one.
fn with_its_alt(hk: Shortcut) -> Shortcut {
    if !with(|s| s.lifted.is_up()) { return hk }
    let Some((m, vk)) = parse_keys(&hk.shortcut) else { return hk };
    let all = with(|s| s.hotkeys.clone());
    all.into_iter().find(|h| parse_keys(&h.shortcut) == Some((m | MOD_ALT, vk))).unwrap_or(hk)
}
fn escape_pressed() {
    if !with(|s| s.escape.pressed()) {
        // It got the front between the press and here: Windows had taken the key from both by then.
        if with(|s| s.open && !s.kept && !s.escape.wants()) { log("Escape, as the overlay got the keyboard: it shuts"); stop_track(); focus_game_now() }
        return
    }
    log("Escape: the overlay without the keyboard shuts, and the game doesn't get it");
    // What the overlay is still at for this one doesn't open it again.
    let waited = lock(&OPENING).let_go(since_start());
    all_is_back();
    if waited { not_opened(false) }
    let t = unsafe { SetTimer(None, TIMER_ESCAPE, 50, None) };
    let old = with(|s| std::mem::replace(&mut s.escape_timer, t));
    if old != 0 && old != t { let _ = unsafe { KillTimer(None, old) }; }
    stop_track();
    focus_game();
}
/// Its end may not be told: let go at Windows' own screens, or in a game that runs as administrator.
fn escape_tick() {
    if unsafe { GetAsyncKeyState(VK_ESCAPE.0 as i32) } < 0 && with(|s| s.escape_on) { return }
    let _ = unsafe { KillTimer(None, with(|s| std::mem::take(&mut s.escape_timer))) };
    // The keyboard tells it first, as a rule.
    if with(|s| s.escape.is_held()) { log("Escape counts as up for Windows, and the keyboard told of no let-go: the next is the game's") }
    with(|s| s.escape.let_go());
    escape_as_kept();
}
/// Lines end with an Escape of the app's own, which is the game's. One that waited is typed over an overlay that
/// opened since: that shuts, as for a line just asked for.
/// True: something was done about it, which may have taken a while.
fn escape_is_the_games() -> bool {
    if !with(|s| s.escape_on) { return false }
    shut_kept();
    with(|s| s.escape.let_go());
    escape_as_kept();
    true
}

/// A line is on its way to the game, and the overlay is open over it without the
/// front: it shuts first, as it does with the front.
fn shut_kept() { if with(|s| s.kept) { focus_game() } }

fn focus_game() {
    let (game, open) = with(|s| (s.game, s.open));
    if !open || game == 0 { return }
    // The player went to another program: it stays in front, the overlay just goes.
    if elsewhere() { return on_foreground() }
    with(|s| s.asked_front = Some(Instant::now()));
    click_through(true);
    // It never left the front, so Windows has nothing to say.
    if with(|s| s.kept) && unsafe { GetForegroundWindow() }.0 as isize == game { return on_foreground() }
    force_foreground(hwnd(game));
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
    fn send(&mut self, keys: &[Key]) -> bool {
        // Then all is looked at once more: who is in front, and that no Shift or Ctrl went down since.
        if escape_is_the_games() && (self.front() != Front::Game || self.held().iter().any(|vk| !keys.iter().any(|k| k.vk == *vk && !k.down))) { return false }
        // Its own Ctrl + F would be a hotkey of ours while those with Alt are taken without it.
        if !with(|s| s.alt_on.is_empty()) { with(|s| s.lifted.forget(End::Taken)); check_again() }
        woke_background::log::soon(); send_keys(&keys.iter().map(|k| key(k.vk, k.down)).collect::<Vec<_>>())
    }
    fn copy(&mut self, ctrl_held: bool, alt_held: bool) { copy_keys(ctrl_held, alt_held) }
    fn copied(&mut self, changed: Option<Duration>, item: bool, opens: bool) { copy_ends(changed, item, opens) }
    fn read(&mut self, whole: bool) -> Option<Kept> { timed("reading the clipboard", || clipboard::read(whole)) }
    fn write(&mut self, what: &Kept) -> bool { timed("writing the clipboard", || clipboard::write(what)) }
    fn seq(&self) -> u32 { unsafe { GetClipboardSequenceNumber() } }
    fn from_game(&self) -> bool {
        let Ok(owner) = (unsafe { GetClipboardOwner() }) else { return true };
        let game = with(|s| s.game);
        let of = process_of(owner);
        of == 0 || game != 0 && of == process_of(hwnd(game))
    }
}

// ---- What the player does in the game: when they last typed, and Ctrl + wheel ----

/// The keyboard tells of keys let go, whoever has it.
static HEARS: AtomicBool = AtomicBool::new(false);
fn hear(usage: u16, on: bool) {
    let window = with(|s| s.listener);
    if window == 0 { return }
    let d = RAWINPUTDEVICE { usUsagePage: 1, usUsage: usage, dwFlags: if on { RIDEV_INPUTSINK } else { RIDEV_REMOVE }, hwndTarget: if on { hwnd(window) } else { HWND::default() } };
    let done = unsafe { RegisterRawInputDevices(&[d], size_of::<RAWINPUTDEVICE>() as u32) };
    if usage == 6 { HEARS.store(on && done.is_ok(), Ordering::Relaxed) }
    if let Err(e) = done { log(format!("input listener: {e}")) }
}
/// The mouse only while Ctrl is down: it says a thing on every move.
fn hear_wheel(on: bool) {
    if with(|s| std::mem::replace(&mut s.wheel_on, on)) != on { hear(2, on) }
}
/// A key of the player's while the game has the keyboard. Any other key ends the
/// wait: Alt + D is a hotkey, not a look at the game. So does the right Alt, which
/// types letters on many keyboards.
fn peek_key(vk: u16, down: bool, right: bool, at: u32) {
    let held = |k: VIRTUAL_KEY| unsafe { GetAsyncKeyState(k.0 as i32) } < 0;
    if vk == VK_MENU.0 && down && !right && !held(VK_SHIFT) && !held(VK_CONTROL) {
        if with(|s| s.through.alt(at) && s.peek_timer == 0 && (s.show || s.quiet)) { let t = unsafe { SetTimer(None, TIMER_PEEK, PEEK_AFTER, None) }; with(|s| s.peek_timer = t) }
    } else if down { peek_over() }
    else if vk == VK_MENU.0 { peek_over() }
}
/// A hotkey: of its press Windows may tell nothing else.
fn hotkey_ends_look(at: u32) {
    with(|s| s.through.hotkey(at));
    peek_over();
}
/// Goes on while the game is seen: a let go that nobody told of ends it too.
fn peek_tick() {
    if !alt_down() { return peek_over() }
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
    let (held, now) = (snip::held(), ticks());
    if with(|s| s.snip_keys.told(vk, down, held, now) && (s.game_active || s.open)) { snip_coming() }
}
fn snip_coming() {
    let (now, front) = (ticks(), snip::in_front());
    with(|s| { s.snip.arm(now); s.snip.front(now, &front) });
    snip_later();
}
/// Another window is in front. True: nothing changes for now, as a snipping
/// tool took the keyboard and the overlay is to be in its picture.
fn snipping(game: bool, overlay: bool, was_game: bool, was_overlay: bool) -> bool {
    // The tool can be there before the S is let go, and its press may not have been told.
    if !game && !overlay && (was_game || was_overlay) && with(|s| !s.snip.watches()) && snip::is_held() { snip_coming() }
    let (watches, waits) = with(|s| (s.snip.watches(), s.snip.waits()));
    if !watches { return false }
    if game || overlay {
        if waits || game && !was_game {
            with(|s| s.snip.back());
            snip_later();
            // Else it's done with the change that follows.
            if waits && game && (was_game || with(|s| s.kept)) { register() }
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
    if with(|s| s.snip.tick(ticks())) {
        log("the screen snip is over");
        on_foreground();
        // Back in the game with no word of it: that is no change, and the hold had let go of the hotkeys.
        let fg = unsafe { GetForegroundWindow() }.0 as isize;
        if with(|s| (s.game_active || s.kept) && s.registered == 0 && (fg == 0 || fg == s.game)) { register() }
    }
    snip_later();
}

/// Print Screen counts with the overlay open too. "Log keys" is about every program, as today.
/// Windows' own "Animation effects", which a browser's pages follow too.
pub fn windows_moves() -> bool {
    let mut on = windows::core::BOOL(1);
    let read = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some((&raw mut on).cast()), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)) };
    read.is_err() || on.as_bool()
}
fn hear_keys() {
    let on = with(|s| s.game_active || s.open || s.log_keys);
    // It may be let go unheard.
    if !on { with(|s| { s.own_key = quick::OwnKey::default(); s.beside = quick::Beside::default(); s.plays_on.unheard() }); OWN_HELD.store(false, Ordering::SeqCst); ctrl_ended("the keyboard isn't heard any more"); with(|s| s.lifted.forget(End::Away)); check_again() }
    hear(6, on)
}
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
    if got == 0 || got == u32::MAX {
        let error = unsafe { windows::Win32::Foundation::GetLastError() }.0;
        // The mouse says a thing on every move: not for each of them.
        static UNREAD: AtomicU32 = AtomicU32::new(0);
        if UNREAD.fetch_add(1, Ordering::Relaxed) < 20 { log(format!("a key was told of and can't be read: {error}")) }
        return None
    }
    if raw.header.dwType == RIM_TYPEKEYBOARD.0 {
        let k = unsafe { raw.data.keyboard };
        let down = k.Flags as u32 & RI_KEY_BREAK == 0;
        let ours = k.ExtraInformation == OURS as u32;
        if k.VKey == VK_MENU.0 && !ours && k.Flags as u32 & RI_KEY_E0 == 0 {
            // During a copy the hook has told already, and a press comes late here. A release counts all the same: Windows may
            // have dropped the hook, or it went in after it.
            if !down { if with(|s| s.lifted.alt_let_go()) && unsafe { GetAsyncKeyState(VK_LMENU.0 as i32) } < 0 { send_keys(&[key(VK_LMENU.0, false)]); } }
            else if with(|s| s.key_hook.is_none() && s.lifted.is_up()) { with(|s| s.lifted.alt(true, false)); }
            check_again();
        }
        if k.VKey == VK_CONTROL.0 {
            if !down { with(|s| s.ctrl_kept = false) }
            if k.ExtraInformation != OURS as u32 { ctrl_ended(if down { "the keyboard: Ctrl down" } else { "the keyboard: Ctrl up" }); check_again() }
            else { bare_says(|| format!("the keyboard: our own Ctrl {}", if down { "down" } else { "up" })) }
            // Not for a copy's own: the wheel stays the game's.
            hear_wheel(down && !ours && with(|s| s.game_active && s.stash_scroll));
        }
        return Some((k.VKey, down, ours, k.Flags as u32 & RI_KEY_E0 != 0));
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
    let_go();
}
/// It hung as [`watcher`] looked. Does it still, with something of the player's?
fn hung() {
    if !lock(&BEAT).hangs() || !takes(unsafe { GetForegroundWindow() }.0 as isize) { return }
    log("the overlay hasn't answered for a second: clicks and keys go back to the game");
    let_go();
}
/// The game gets everything, whatever the overlay is at. Nothing here waits for it.
fn let_go() {
    let waited = lock(&OPENING).let_go(since_start());
    all_is_back();
    if waited { not_opened(false) }
    overlay_window::ask(false, |o| o.through = true);
    // It may be what hangs: what follows would wait for the clicks to go through.
    overlay_window::nobody_waits();
    touched(with(|s| s.touch.rescue(clock())));
    stop_track();
    if !back_to_theirs() { focus_game() }
    overlay_window::out_of_the_way(with(|s| s.friends.clone()), overlay_window::SOON);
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

/// The key that a key event is about, by the settings' name, what is held beside it aside: what it
/// types doesn't tell the keys of the number pad. "" for one the settings have no name for. And whether Shift is down.
pub fn key_now() -> Option<(String, bool)> {
    let name = Some(name_of(gpui_platform_windows::key_told()?.into())).filter(|n| !n.starts_with("0x")).unwrap_or_default();
    Some((name, unsafe { GetKeyState(VK_SHIFT.0.into()) } < 0))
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

fn site_key() {
    let fg = unsafe { GetForegroundWindow() }.0 as isize;
    // Nobody has it for a moment, on the way from one window to the next: whoever comes says it.
    if fg == 0 && with(|s| s.open) { return }
    // While the game's hotkeys are on, this one is among them: `unregister` comes back here.
    let new = with(|s| { let ours = !s.kept && s.registered == 0 && !s.own_registered && s.game != 0 && fg != 0 && fg != s.game && fg != s.overlay && s.friends.contains(&fg); s.site_key.turn(fg, ours) });
    let Some(key) = new else { return };
    unsafe { let _ = UnregisterHotKey(None, SITE_ID); }
    let Some((m, vk)) = key.as_deref().and_then(parse_keys) else { return };
    if unsafe { RegisterHotKey(None, SITE_ID, m, vk) }.is_err() {
        with(|s| s.site_key.refused());
        log(format!("{} doesn't work on a site: taken", key.unwrap_or_default()))
    }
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
    // The overlay's log names those that are refused.
    for k in with(|s| std::mem::replace(&mut s.refused, failed.clone())) { if !failed.contains(&k) && keys.contains(&k) { log(format!("hotkey {k} is free again, and ours")) } }
    with(|s| (s.registered, s.tries) = (keys.len(), 0));
    refused_later();
    // None too: the warning about a taken key goes once it is free, or another was picked.
    emit(Event::HotkeysFailed(failed));
}
/// Another program may give a key back a moment later, or never.
fn refused_later() {
    let (tries, refused) = with(|s| { s.tries += 1; (s.tries, s.refused.clone()) });
    // One that no key stands for never comes.
    watcher::keys_in(if refused.iter().any(|k| parse_keys(k).is_some()) { front::next_try(tries) } else { 0 });
}
/// Tries only those another program had, while ours are on.
fn refused_again() {
    let (on, game, keys, refused) = with(|s| (s.registered > 0 && (s.game_active || s.kept), s.game, s.hotkeys.clone(), s.refused.clone()));
    if !on || refused.is_empty() { return }
    let (mut left, mut asked) = (refused.clone(), false);
    // The player may have left, and nobody told yet: then not now.
    if unsafe { GetForegroundWindow() }.0 as isize == game {
        for (i, k) in keys.iter().map(|h| &h.shortcut).enumerate().filter(|(_, k)| refused.contains(k)) {
            let Some((m, vk)) = parse_keys(k) else { continue };
            // Held down now it was pressed for that other program: ours begins with the next press.
            if unsafe { GetAsyncKeyState(vk as i32) } < 0 { continue }
            asked = true;
            if unsafe { RegisterHotKey(None, FIRST_ID + i as i32, m, vk) }.is_ok() {
                log(format!("hotkey {k} is free again, and ours"));
                left.retain(|l| l != k);
            }
        }
    }
    if left != refused {
        with(|s| s.refused = left.clone());
        emit(Event::HotkeysFailed(left));
    }
    // Not a try: the next one doesn't wait longer for it.
    if asked { refused_later() } else { watcher::keys_in(front::next_try(2)) }
}
fn unregister() {
    watcher::keys_in(0);
    if with(|s| std::mem::take(&mut s.own_registered)) && let Some(i) = with(|s| s.own_place()) { unsafe { let _ = UnregisterHotKey(None, FIRST_ID + i as i32); } }
    for i in 0..with(|s| std::mem::take(&mut s.registered)) { unsafe { let _ = UnregisterHotKey(None, FIRST_ID + i as i32); } }
    // Until here that key was taken, by ourselves.
    site_key()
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
    let sent = timed("handing Windows our keys", || unsafe { SendInput(list, size_of::<INPUT>() as i32) }) as usize;
    if sent == list.len() { return true }
    let up: Vec<INPUT> = list[..sent.min(list.len())].iter().map(|i| unsafe { i.Anonymous.ki }).filter(|k| !k.dwFlags.contains(KEYEVENTF_KEYUP)).map(|k| key(k.wVk.0, false)).collect();
    if !up.is_empty() { unsafe { SendInput(&up, size_of::<INPUT>() as i32); } }
    false
}
fn mod_vk(k: &str) -> Option<u16> { match k { "Ctrl" => Some(0x11), "Shift" => Some(0x10), "Alt" => Some(0x12), _ => None } }

/// `at`: the hotkey's own time.
fn pressed(hk: &Shortcut, at: u32, actions: &mut GameActions, pc: &mut Windows) {
    crate::updates::used();
    let at_press = Instant::now();
    let parts: Vec<&str> = hk.shortcut.split(" + ").collect();
    let main = parts.iter().find(|k| mod_vk(k).is_none()).and_then(|k| vk_of(k)).unwrap_or(0) as u16;
    let own = matches!(hk.action, Action::ToggleOverlay);
    if own { with(|s| s.check_at = None) }
    // Its key may have been let go right before, which Windows hands out after the hotkey.
    catch_up(at, actions, pc);
    if HEARS.load(Ordering::Relaxed) { actions.hears() }
    hotkey_ends_look(at);
    let repeats = actions.repeats(&hk.shortcut, main, at, ticks() as u32);
    if if own { !own_hotkey_acts(repeats, at) } else { repeats } {
        if own { own_ignored(repeats, at) }
        return
    }
    let keys: Vec<u16> = parts.iter().filter_map(|k| mod_vk(k).or(vk_of(k).map(|v| v as u16))).collect();
    let now = since_start();
    with(|s| { s.hotkey = (now, keys); s.plays_on.hotkey(main, at) });
    LAST_KEY.store(now.as_millis() as u64, Ordering::Relaxed);
    // An item's Alt goes up for the copy itself, and is watched from then on.
    let copies = matches!(hk.action, Action::CopyItem { .. });
    // The Ctrl that is down is that of a copy under way.
    let ours = with(|s| s.lifted.has_ctrl());
    let up: Vec<INPUT> = parts.iter().rev().filter(|k| if hk.keep_mod_keys { mod_vk(k).is_none() } else { !(copies && (**k == "Alt" || **k == "Ctrl" && ours)) })
        .filter_map(|k| mod_vk(k).or(vk_of(k).map(|v| v as u16))).map(|v| key(v, false)).collect();
    // Alt among them: it isn't pressed again.
    if !hk.keep_mod_keys && !copies { with(|s| s.lifted.forget(End::Taken)); check_again() }
    send_keys(&up);
    if unsafe { GetAsyncKeyState(main as i32) } < 0 { actions.not_let_go(main) }
    if matches!(hk.action, Action::PasteInChat { .. } | Action::StashSearch { .. }) { shut_kept() }
    match hk.action.clone() {
        Action::PasteInChat { text, send } => done(actions.pressed(What::Chat { text, send }, pc)),
        Action::StashSearch { text } => done(actions.pressed(What::Stash(text), pc)),
        Action::ToggleOverlay => own_key_pressed(at),
        Action::TriggerEvent { target, focus_overlay } => {
            let focus_overlay = focus_overlay == Some(true);
            if focus_overlay { with(|s| s.check_at = Some(at)) }
            let came = came(if focus_overlay { stop_track(); open_overlay(true) } else { None });
            emit(Event::Trigger { target, focus_overlay, came });
        }
        Action::CopyItem { target, focus_overlay } => {
            let focus_overlay = focus_overlay == Some(true);
            let kept = hk.keep_mod_keys && focus_overlay && target == woke_settings::keys::PRICE_CHECK && hk.shortcut.starts_with("Ctrl + ");
            with(|s| s.ctrl_kept = kept);
            if focus_overlay || target == woke_settings::keys::PRICE_CHECK {
                // With the same time nothing tells which of the two came first. Said for each one near, so that a check
                // that opens in spite of an Escape, with no line about it, means that Windows never told of that key.
                let before = with(|s| { s.check_at = Some(at); s.escape_at }).map(|e| at.wrapping_sub(e)).filter(|ms| *ms <= 100);
                if let Some(ms) = before { log(format!("Escape {ms} ms before the check's key by Windows' clock: taken for the earlier one")) }
            }
            // Taken under the one before: that goes first.
            if focus_overlay && !with(|s| s.check.as_ref() == Some(hk)) { ctrl_ended("another check's key"); check_again(); with(|s| s.check = Some(hk.clone())) }
            let mut pt = POINT::default();
            unsafe { let _ = GetCursorPos(&mut pt); }
            let held = |k: &str| (hk.keep_mod_keys || k == "Alt") && parts.contains(&k);
            with(|s| s.alt_by = Some(hk.clone()));
            let ask = Ask { target, focus_overlay, at: (pt.x, pt.y), pressed: at_press };
            // It goes into the log at the copy's end, so that it's said there for each of its keys.
            let right = unsafe { GetAsyncKeyState(VK_RMENU.0 as i32) } < 0;
            // Handled late, it may have been pressed while the copy before was under way.
            let late = Duration::from_millis((ticks() as u32).wrapping_sub(at).min(60_000) as u64);
            if let Some(told) = actions.too_late(&ask, late, pc.now()) {
                log(format!("hotkey {} belongs to the copy that just ended: handled {} ms late", hk.shortcut, late.as_millis()));
                return done(told)
            }
            let before = with(|s| s.copy.take());
            if before.is_none() { with(|s| s.lifted.begins()) }
            with(|s| s.copy = Some(match before.clone() { Some((keys, from, was)) => (format!("{keys}, {}", hk.shortcut), from, was || right), None => (hk.shortcut.clone(), at_press, right) }));
            actions.press_late = late;
            if !actions.copy(ask, held("Ctrl"), held("Alt"), pc) {
                with(|s| s.copy = before);
                log("no item copied: the game doesn't have the keyboard")
            }
        }
    }
}

/// Ctrl+C. A held Ctrl isn't pressed again, and a held Alt is let go. Both are put right by [`copy_ends`]: the game may
/// look at the keys only a while after they were sent.
fn copy_keys(ctrl_held: bool, alt_held: bool) {
    // The hotkey's text says which were held; a quick player has let go by now. Pressing Alt again
    // would leave it stuck, and C without Ctrl is a key of the game's.
    let down = |vk: u16| unsafe { GetAsyncKeyState(vk as i32) } < 0;
    // First, so that no key goes up between the look at it and the hook.
    let ctrl_held = ctrl_held && down(0x11);
    if alt_held || !ctrl_held { hook_keys() }
    // Right Alt isn't lifted: that copy just fails, as in today's app.
    let lift = alt_held && !with(|s| s.lifted.is_up()) && down(VK_LMENU.0) && !down(VK_RMENU.0);
    let press = !with(|s| s.lifted.has_ctrl()) && !ctrl_held;
    // Without the hook nobody lets go of it before the player's next key.
    let stays = press && with(|s| s.key_hook.is_some());
    // The mouse too: a click beside it would be a Ctrl + click, which moves an item.
    // From here a key of the player's that comes by counts as among ours.
    with(|s| s.lifted.sends());
    if stays { let now = since_start(); with(|s| s.lifted.ctrl_down(now)); hook_mouse() }
    if lift { with(|s| s.lifted.alt_up()) }
    // The keys beside Alt are ours before it goes up.
    check_again();
    let mut k = vec![];
    if lift { k.push(key(VK_LMENU.0, false)) }
    if press { k.push(key(0x11, true)) }
    k.extend([key(b'C' as u16, true), key(b'C' as u16, false)]);
    if press && !stays { k.push(key(0x11, false)) }
    let sent = send_keys(&k);
    // A key of the player's came by among ours, and Ctrl was let go of before ours was down.
    if with(|s| s.lifted.sent()) { send_keys(&[key(0x11, false)]); }
    if !sent && press { with(|s| s.lifted.ctrl_theirs()) }
    // It counts from here: Windows may have taken a while over the keys. A copy during the one before has its own time.
    else if with(|s| s.lifted.has_ctrl()) { let now = since_start(); with(|s| s.lifted.ctrl_down(now)) }
    // It didn't go up: a game that runs as administrator takes no keys of ours, and nobody would hear the player let go.
    if lift && (!sent || down(VK_LMENU.0)) { with(|s| s.lifted.forget(End::Refused)) }
    check_again();
}
/// The item is here, or won't come. `changed`: the clipboard did, after so long. `opens`: the overlay does now.
fn copy_ends(changed: Option<Duration>, item: bool, opens: bool) {
    let playing = { let fg = unsafe { GetForegroundWindow() }.0 as isize; with(|s| fg != 0 && fg == s.game) };
    let (ctrl, end) = with(|s| (s.lifted.ctrl_ends(), s.lifted.ends(playing, opens)));
    let mut k = vec![];
    if ctrl { k.push(key(0x11, false)); with(|s| s.ctrl_owed = !playing) }
    if end == End::Press { k.push(key(VK_LMENU.0, true)) }
    send_keys(&k);
    unhook_mouse();
    // The keys beside Alt are the game's again only now that it's down.
    check_again();
    // Our press has come by, or takes a moment.
    if with(|s| s.key_hook.is_some()) && (end == End::Opens || !with(|s| s.lifted.listens())) { unhook_keys() }
    else if with(|s| s.key_hook.is_some()) {
        end_unhook_timer();
        let t = unsafe { SetTimer(None, TIMER_UNHOOK, 1000, None) };
        with(|s| s.unhook_timer = t);
    }
    if let Some((keys, _, right)) = with(|s| s.copy.take()) {
        let came = match changed { Some(t) => format!("the clipboard changed after {} ms{}", t.as_millis(), if item { "" } else { " and holds no item" }), None => "the clipboard didn't change".into() };
        log(format!("item key {keys}: {}, right Alt was {}, {came}", end.say(), if right { "down" } else { "up" }));
    }
}
/// The Ctrl of a copy goes up.
fn ctrl_off() {
    if !with(|s| s.lifted.ctrl_ends()) { return }
    let fg = unsafe { GetForegroundWindow() }.0 as isize;
    with(|s| s.ctrl_owed = fg != s.game);
    send_keys(&[key(0x11, false)]);
    check_again();
}
fn hook_keys() {
    end_unhook_timer();
    if with(|s| s.key_hook.is_some()) { return }
    let h = timed("listening to the keys", || unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(on_key), None, 0) }).ok();
    with(|s| s.key_hook = h);
}
fn unhook_keys() {
    end_unhook_timer();
    if let Some(h) = with(|s| s.key_hook.take()) { unsafe { let _ = UnhookWindowsHookEx(h); } }
}
fn end_unhook_timer() {
    let t = with(|s| std::mem::take(&mut s.unhook_timer));
    if t != 0 { unsafe { let _ = KillTimer(None, t); } }
}

/// Only during a copy that changed the player's keys: it hears of each before the game does, and keeps none.
unsafe extern "system" fn on_key(code: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if code >= 0 {
        let k = unsafe { &*(lp.0 as *const KBDLLHOOKSTRUCT) };
        Came::Key { vk: k.vkCode as u16, down: matches!(wp.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN), ours: k.dwExtraInfo == OURS }.take()
    }
    unsafe { CallNextHookEx(None, code, wp, lp) }
}
fn key_in_copy(vk: u16, down: bool, ours: bool) {
    if vk == VK_LMENU.0 {
        // Our own press turning up after the player's release: Alt has to go up again, or it would stay stuck down.
        if with(|s| s.lifted.alt(down, ours)) { send_keys(&[key(VK_LMENU.0, false)]); }
        if !ours { check_again() }
    } else if !ours && down {
        // The player's own Ctrl from here on. And any other key goes to the game without ours.
        if vk == VK_LCONTROL.0 { with(|s| s.lifted.ctrl_theirs()) }
        else if ![VK_RCONTROL, VK_LSHIFT, VK_RSHIFT, VK_RMENU].iter().any(|m| m.0 == vk) && !taken_with_ctrl(vk) { ctrl_off() }
    } else if !ours && vk == VK_LCONTROL.0 { with(|s| s.lifted.ctrl_let_go()) }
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
    // No Ctrl + click of a copy's making.
    if m != WM_MOUSEMOVE { ctrl_off() }
    let down = |vk: VIRTUAL_KEY| unsafe { GetAsyncKeyState(vk.0 as i32) } < 0;
    let crossed = with(|s| {
        let z = s.zone.filter(|_| m == WM_MOUSEMOVE)?;
        (z.has(p.x, p.y) != s.in_zone).then(|| { s.in_zone = !s.in_zone; s.in_zone })
    });
    if let Some(on) = crossed { emit(Event::InZone(on)) }
    let held = if m != WM_MOUSEMOVE || with(|s| s.track.is_none()) { None } else if down(VK_CONTROL) && !with(|s| s.lifted.has_ctrl()) { Some(Hold::Ctrl) } else if alt_down() { Some(Hold::Alt) } else { None };
    let mut left = false;
    let heard = lock(&OPENING).times();
    // Decided here, done after the hook has answered: Windows drops a slow hook.
    let next = with(|s| {
        // The mouse is a snipping tool's while the overlay waits for it.
        let Some(t) = s.track.as_ref().filter(|_| !s.snip.waits()) else { return vec![] };
        let inside = t.area.has(p.x, p.y) || t.also.is_some_and(|a| a.has(p.x, p.y));
        if m == WM_MOUSEMOVE {
            if !s.open && held != Some(t.hold) {
                let d = f64::hypot((p.x - t.from.0) as f64, (p.y - t.from.1) as f64);
                if d > t.close_px { (s.track, left) = (None, true); return vec![Cmd::StopTrack] }
                vec![]
            } else if inside { if s.open { vec![] } else { vec![Cmd::OpenOverlay { heard }] } }
            // Off the window again: the game gets the mouse back.
            else if s.open { vec![Cmd::StopTrack, Cmd::FocusGame] } else { vec![] }
        } else if matches!(m, WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN | WM_XBUTTONDOWN) && inside {
            // A click in the window means it's in use: leaving it no longer closes it.
            vec![Cmd::StopTrack, Cmd::OpenOverlay { heard }]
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
