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
mod asking;
mod catcher;
mod clipboard;
mod copying;
mod foreground;
mod game_window;
mod hearing;
mod hotkeys;
mod kept_keys;
mod leaving;
mod mouse;
mod opening;
mod overlay_window;
mod own_key;
mod pc;
mod places;
mod placing;
mod run;
mod shared;
mod snipping;
mod watcher;

// Each has the rest's by `use super::*`: one thread's work, in files by what it is about.
use asking::*;
use copying::*;
use foreground::*;
use game_window::*;
pub use hearing::*;
pub use hotkeys::*;
pub use kept_keys::*;
use leaving::*;
use mouse::*;
pub use opening::*;
pub use own_key::*;
use pc::*;
pub use places::*;
pub use placing::*;
use run::*;
use snipping::*;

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
use woke_desktop::{answers::{self, Beat, Look, Opening}, front::{self, Before, Last}, held::{self, Copying}, keyboard::{self, Opened}, lifted::{End, Lifted}, meaning, quick, snip, through::Through, turns::Turns};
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
    /// `also`: a menu of it that reaches past `area`. `rolls`: Alt + wheel over the game is for it.
    Track { from: (i32, i32), area: Rect, also: Option<Rect>, close_px: f64, hold: Hold, rolls: bool },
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
    /// The check's own keys, while one is open over the game: every mod off, and the best on. None there: the game has them.
    TickKeys([Option<String>; 2]),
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
    /// Alt + wheel in the game, a notch up or down, beside a quick check with rolls. The game doesn't get it.
    Wheel(bool),
    /// One of the check's own keys, pressed in the game: the best mods, or none.
    Ticks { best: bool },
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
/// `Cmd::TickKeys`, the first and the second.
const TICK_IDS: [i32; 2] = [7, 8];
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
    tick_keys: [Option<String>; 2],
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
        if !TOLD[n].swap(true, Ordering::Relaxed) { log(format!("Windows called in the middle of {}:{}: {what}. It waited its turn", by.file().rsplit(['/', '\\']).next().unwrap_or_default(), by.line())) }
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

fn since_start() -> Duration {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed()
}
/// For [`Touch`], which counts in ms.
fn clock() -> f64 { since_start().as_secs_f64() * 1000. }

fn ticks() -> u64 { unsafe { windows::Win32::System::SystemInformation::GetTickCount64() } }
