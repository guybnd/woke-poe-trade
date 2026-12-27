//! What a press or a click makes the game do: search the stash, send a chat
//! line, copy the item under the mouse; and what a tool's page hears of it.
//! No Windows in here: `platform.rs` does the calls ([`Pc`]) on its own thread,
//! so nothing below ever waits on the window's.
//!
//! Today's rules (Shortcuts.ts, text-box.ts, HostClipboard.ts, repeat-guard.ts,
//! synthetic-keys.ts), the same in both games:
//!
//! - **A hotkey** works only while the game has the keyboard. Its keys are let
//!   go first, last one first; with `keep_mod_keys` only the main key, so its
//!   next repeat isn't a bare letter in the game. A held key acts once.
//! - **Stash search**: Ctrl+F, Ctrl+V, Enter.
//! - **Chat**: Enter (Ctrl+A too, unless the line starts with # % @ $ & /, for
//!   which the game clears the box), Ctrl+V; sent with Enter, and then Enter,
//!   Up, Up, Escape bring the last chat back. "@last text" opens the chat with
//!   Ctrl+Enter, where the game fills in who whispered last; "text @last" does
//!   that and removes the @ (Home twice, for a controller, then Delete).
//!   All of one line goes in at once, with no waits between its keys.
//! - **Asked for by a page**: typed at once if the game has the keyboard. If
//!   our overlay has it, the game comes to the front, has 600 ms for that, and
//!   is typed into once it had the keyboard for 120 ms. Anything else in front:
//!   dropped. A chat line that isn't `at_once` first waits for 1.5 s without a
//!   key, 30 s at most.
//! - **One queue** for all of them, hotkeys too: one line every 250 ms, in the
//!   order they were asked for. A line goes out within 760 ms of its click or
//!   key, or never.
//! - **A double click** sends once: the same line as the last one, within half a
//!   second or while that one waits or was just typed. It shares the first one's
//!   fate. After another line between, or once the first was dropped, it's a
//!   line of its own; so is the same text in another `version` (a filter saved
//!   again), unless the first still waits: then one line does for both.
//! - **A dropped line** is always told, a hotkey's too ([`Out::Lost`]).
//! - **The clipboard**: the game has 250 ms to read a pasted line, then what
//!   was there comes back. Only with "Restore clipboard" on, as today: it's off
//!   unless the player turns it on.
//! - **Item**: Ctrl+C, always (3.29 and later copy the full text with it). A
//!   held Ctrl isn't pressed again; a held left Alt is let go until the copy has
//!   ended and pressed after ([`Pc::copied`]). An item text left from before is cleared first, so it can't
//!   pass for the new one. 500 ms without an item text: nothing was under the
//!   mouse. They count from when Windows took the keys, and only while this app gets its turn ([`Waited`]): a
//!   stall of ours or of the whole PC isn't the game's. One that comes within a second after that is still used, if
//!   the player is in the game and pressed nothing since, and what was on the clipboard comes back either way.
//!   A press meanwhile is answered with the first one's item. After 150 ms
//!   without one it copies once more and starts the 500 ms again.
//! - **No item**: the price check opens its last check; every other key says so
//!   in words. No page is told: the app has the words itself.
//!
//! | Keys | Games |
//! |---|---|
//! | Item to a tool: Map mods, Craft, item info, wiki, poedb, Craft of Exile, find in stash | both |
//! | Item to the app's own: price check, loot filter rule | both |
//! | Stash search: Regex library entries, the map regex (waystone or tablet in PoE 2) | both |
//! | Chat: the player's own commands, Trades replies (through its page) | both |
//! | Action: search, bookmarks, Campaign, Run timer, Trades, Net worth, Trade searches | both |
//! | Action: Lab, Challenges, Essence scan, Faustus listings, passive tree | PoE 1 |
//! | Action: Expedition Solver | PoE 2 |
//!
//! Stricter than today:
//!
//! - The game is checked to be in front again right before the keys go out, for
//!   hotkeys too, and nothing is typed when the line didn't reach the clipboard:
//!   the game would paste, and send, whatever the player had copied.
//! - Ctrl, Shift or Alt held while a page's line goes in are let go first
//!   (Alt+Enter would switch the game to a window). They're never pressed
//!   again for the player, so none can stay down.
//! - A line waits for an item copy under way: the two would swap texts.
//! - Something copied elsewhere meanwhile isn't overwritten, and a clipboard
//!   another program holds is tried again for 2 s.
//! - A held key also doesn't act twice at its first repeat.
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use woke_desktop::lifted::{ANSWERS, Waited};
use woke_settings::opens::{Opens, opens};

const fn ms(n: u64) -> Duration { Duration::from_millis(n) }
/// The game has the keyboard this long before it's typed into, if it had to come back.
const SETTLE: Duration = ms(120);
const FOCUS_WAIT: Duration = ms(600);
/// From a line's click or key to its own keys, at most: the time the game has to come back.
const LINE_WAIT: Duration = ms(600 + 120 + 40);
/// Two clicks this close on the same thing are one.
const DOUBLE_CLICK: Duration = ms(500);
/// The game reads the clipboard within this; one line this often at most.
const RESTORE_AFTER: Duration = ms(250);
const RESTORE_LIMIT: Duration = ms(2000);
const PAUSE: Duration = ms(1500);
const PAUSE_LIMIT: Duration = ms(30_000);
const COPY_LIMIT: Duration = ms(500);
/// After giving up, an item that comes within this was still ours.
const COPY_LATE: Duration = ms(1000);
/// So long a line waits for that.
const LINE_AFTER: Duration = ms(300);
/// Another program holds the clipboard, with what may be the item: so much longer.
const COPY_HELD: Duration = ms(300);
/// A repeat of a held key comes sooner than any second press by hand...
const SAME_HOLD: Duration = ms(80);
/// ...but the first one only after up to a second.
const FIRST_REPEAT: Duration = ms(1100);

pub mod vk {
    pub const ENTER: u16 = 0x0D;
    pub const CTRL: u16 = 0x11;
    pub const ESCAPE: u16 = 0x1B;
    pub const HOME: u16 = 0x24;
    pub const UP: u16 = 0x26;
    pub const DELETE: u16 = 0x2E;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Key { pub vk: u16, pub down: bool }

/// Who has the keyboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Front { Game, /** A window of ours. */ Overlay, /** Windows has given the front to nobody, and the game had it last. */ Nobody, /** Nobody yet: the game was asked to the front, or the overlay is on its way. */ Coming, Other }

/// What was on the clipboard.
#[derive(Clone, Debug, PartialEq)]
pub enum Kept { Nothing, Text(String), /** A picture or files, by format. */ Data(u32, Vec<u8>) }

/// The calls to Windows.
pub trait Pc {
    /// Since any fixed moment.
    fn now(&self) -> Duration;
    fn front(&self) -> Front;
    /// False: Windows refused, so it won't come.
    fn game_to_front(&mut self) -> bool;
    /// Ctrl, Shift and Alt keys that are down, each side by itself.
    fn held(&self) -> Vec<u16>;
    /// All at once, with nothing of the player's in between. False: none got through.
    fn send(&mut self, keys: &[Key]) -> bool;
    /// Ctrl+C, with these held by the player.
    fn copy(&mut self, ctrl_held: bool, alt_held: bool);
    /// That copy has ended: the player's keys are put right. `changed`: the clipboard did, so long after the press.
    /// `item`: with an item. `opens`: the overlay opens now, or may.
    fn copied(&mut self, changed: Option<Duration>, item: bool, opens: bool);
    /// What is on the clipboard may be the game's: Windows names no other program for it.
    fn from_game(&self) -> bool;
    /// None: another program holds the clipboard. `whole`: a picture or files too, not only text.
    fn read(&mut self, whole: bool) -> Option<Kept>;
    /// False: the clipboard may hold anything now.
    fn write(&mut self, what: &Kept) -> bool;
    /// Changes whenever anyone writes to the clipboard.
    fn seq(&self) -> u32;
}

/// Who gets the item under the mouse.
#[derive(Clone, Debug, PartialEq)]
pub struct Ask { pub target: String, pub focus_overlay: bool, pub at: (i32, i32), pub pressed: Instant }

#[derive(Debug, PartialEq)]
pub enum Out {
    Item(Ask, String),
    NoItem(Ask),
    /// A line the game never got.
    Lost(Lost),
    /// What became of a line asked for with a number: its keys went to the game, or why not.
    Line(u32, Result<(), &'static str>),
    Log(String),
}

#[derive(Clone, Debug, PartialEq)]
pub enum What { Stash(String), Chat { text: String, send: bool } }
impl What {
    /// As the pages know them.
    pub fn name(&self) -> &'static str { match self { What::Stash(_) => "stash search", What::Chat { .. } => "chat command" } }
    pub fn text(&self) -> &str { match self { What::Stash(text) | What::Chat { text, .. } => text } }
}
/// Who asked for a line.
#[derive(Clone, Debug, PartialEq)]
pub enum Who { /** With its own name for the line. */ Page(Option<String>), /** A window the app draws itself; one with a number hears what became of it. */ App(Option<u32>), /** Its own hotkey. */ Key }
/// `asks`: everyone whose click this line was for. `busy`: the game was in front, but the lines before took too long.
#[derive(Clone, Debug, PartialEq)]
pub struct Lost { pub what: What, pub asks: Vec<Who>, pub busy: bool, /** Busy, and the clipboard is why: another program had it. */ pub held: bool }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why { /** The game wasn't in front. */ Away, /** Too many lines before it. */ Busy, /** Another program had the clipboard. */ Held }
impl Lost { pub fn why(&self) -> Why { match (self.busy, self.held) { (false, _) => Why::Away, (_, true) => Why::Held, _ => Why::Busy } } }
/// Why a line is dropped, in the log's words.
const LOCKED: &str = "another program holds the clipboard";
const NOT_TAKEN: &str = "the clipboard didn't take it";

/// `had`: the game has the keyboard since then.
#[derive(Clone, Copy)]
enum Step { Start, Wait { had: Option<Duration> } }
/// `since`: asked for then, or let go by the player's pause in typing. `n`: tells it from the same line asked for later.
struct Line { what: What, asks: Vec<Who>, since: Duration, step: Step, n: u64, /** Another program holds the clipboard. */ locked: bool }
struct Last { key: String, at: Duration, n: u64 }
/// `before`: goes back when it's over. `open`: how many times Ctrl+C was sent that the game may still answer, those of
/// the copy before too. `theirs`: the player pressed Ctrl+C, so what comes is theirs.
struct Copying { asks: Vec<Ask>, /** The last Ctrl+C was on its way. */ since: Duration, waited: Waited, /** The first Ctrl+C. */ from: Duration, changed: Option<Duration>, seq: u32, before: Option<Kept>, /** What's on the clipboard is our own line. */ ours: bool, open: u8, theirs: bool }
/// One that is over, with an answer that may still come. `quiet`: the player pressed nothing since. `had`: the answer there was.
struct Late { asks: Vec<Ask>, seq: u32, before: Option<Kept>, until: Duration, quiet: bool, open: u8, had: Option<String> }
/// A copy that has ended: who was told, and what.
struct Ended { targets: Vec<String>, since: Duration, at: Duration, text: Option<String> }
struct Owed { kept: Kept, seq: u32, due: Duration, until: Duration, /** Until then an item may come after all, and isn't the player's. */ late: Option<Duration> }
impl Owed {
    /// What it goes back over is still there, or an item that came late: nothing the player copied since.
    fn is_there(&self, pc: &mut impl Pc) -> bool {
        self.seq == pc.seq() || self.late.is_some() && pc.read(false).is_none_or(|k| matches!(k, Kept::Text(t) if is_item(&t))) && pc.from_game()
    }
}

#[derive(Default)]
pub struct GameActions {
    pub restore: bool,
    /// The item key about to be copied for was pressed so long before it's handled.
    pub press_late: Duration,
    /// Until the player stops typing.
    pausing: Vec<(Duration, What, String, Who)>,
    /// Not typed yet, oldest first.
    lines: Vec<Line>,
    last: Option<Last>,
    count: u64,
    copying: Option<Copying>,
    ended: Option<Ended>,
    late: Option<Late>,
    /// Ctrl is down, and the player's last key, if that still is.
    ctrl: bool,
    down: Option<u16>,
    /// The clipboard changed last then, by Windows' own word.
    written: Option<Duration>,
    owed: Option<Owed>,
    typed: Option<Duration>,
    last_key: Option<Duration>,
    holds: Holds,
}

impl GameActions {
    /// Stash search or chat on its own hotkey.
    pub fn pressed(&mut self, what: What, pc: &mut impl Pc) -> Vec<Out> { self.asked(what, false, None, Who::Key, pc) }
    /// `pause`: once the player stops typing. `version`: the same text in another one is no double click.
    pub fn asked(&mut self, what: What, pause: bool, version: Option<&str>, who: Who, pc: &mut impl Pc) -> Vec<Out> {
        // Put in the chat box to finish by hand, it isn't the line that gets sent.
        let more = match (&what, version) { (What::Chat { send: false, .. }, _) => " (not sent)".into(), (_, Some(v)) => format!(" {v}"), _ => String::new() };
        let key = format!("{} {}{more}", what.name(), what.text());
        let mut out = vec![];
        // An earlier version still waits: one line does for both, and is as late as this one may be.
        if version.is_some() && !pause && self.last.as_ref().is_none_or(|l| l.key != key) && let Some(l) = self.lines.iter_mut().find(|l| l.what == what) {
            self.count += 1;
            (l.n, l.since) = (self.count, pc.now());
            l.asks.push(who);
            self.last = Some(Last { key, at: l.since, n: l.n });
            return self.tick(pc);
        }
        if pause { self.pausing.push((pc.now(), what, key, who)) } else { self.line_up(what, key, who, pc.now(), &mut out) }
        out.extend(self.tick(pc));
        out
    }
    fn line_up(&mut self, what: What, key: String, who: Who, now: Duration, out: &mut Vec<Out>) {
        if let Some(l) = self.last.as_ref().filter(|l| l.key == key) {
            if let Some(first) = self.lines.iter_mut().find(|x| x.n == l.n) { return first.asks.push(who) }
            if now.saturating_sub(l.at) < DOUBLE_CLICK || self.just_typed(now) {
                if let Who::App(Some(n)) = who { out.push(Out::Line(n, Ok(()))) }
                return
            }
        }
        self.count += 1;
        self.last = Some(Last { key, at: now, n: self.count });
        self.lines.push(Line { what, asks: vec![who], since: now, step: Step::Start, n: self.count, locked: false });
    }
    fn just_typed(&self, now: Duration) -> bool { self.typed.is_some_and(|t| now.saturating_sub(t) < RESTORE_AFTER) }
    /// An item hotkey. False: the game isn't in front, so nothing was pressed.
    pub fn copy(&mut self, ask: Ask, ctrl_held: bool, alt_held: bool, pc: &mut impl Pc) -> bool {
        let late = std::mem::take(&mut self.press_late);
        if pc.front() != Front::Game { return false }
        let now = pc.now();
        let mut open = 0;
        if let Some(l) = self.late.take().filter(|l| now <= l.until) {
            open = l.open;
            // The answer to the one before is here right now: not the player's own, and not this one's.
            if l.seq != pc.seq() && let Some(Kept::Text(t)) = pc.read(false) && is_item(&t) && pc.from_game() {
                open -= 1;
                if let Some(kept) = l.before { self.put_back(kept, pc); }
            }
        }
        if let Some(c) = &mut self.copying {
            c.asks.retain(|a| a.target != ask.target);
            c.asks.push(ask);
            // By the press's own time, not by when a stall of ours lets it be handled: much later the mouse may be on another item.
            if now.saturating_sub(late).saturating_sub(c.since) < ANSWERS { return true }
            c.since = now;
            c.open = c.open.saturating_add(1);
            c.waited = Waited::from(now);
        } else {
            // A line just typed is still there: what it took the place of goes back after this.
            let own = self.owed.take().filter(|o| o.is_there(pc));
            // An item there now is none of this copy: it's cleared like any.
            let ours = own.as_ref().is_some_and(|o| o.seq == pc.seq());
            if own.is_some() && !ours { pc.write(&Kept::Text(String::new())); }
            let before = if let Some(o) = own { Some(o.kept) } else {
                let there = pc.read(self.restore);
                let item = matches!(&there, Some(Kept::Text(t)) if is_item(t));
                if item { pc.write(&Kept::Text(String::new())); }
                there.filter(|_| self.restore).map(|k| if item { Kept::Nothing } else { k })
            };
            self.copying = Some(Copying { asks: vec![ask], since: now, waited: Waited::from(now), from: now, changed: None, seq: pc.seq(), before, ours, open: open.saturating_add(1), theirs: false });
        }
        pc.copy(ctrl_held, alt_held);
        // Reading the clipboard and handing over the keys may have taken a while.
        let now = pc.now();
        if let Some(c) = &mut self.copying { c.waited = Waited::from(now) }
        true
    }

    /// The clipboard changed at `at`, though this may hear of it later.
    pub fn written(&mut self, at: Duration) { self.written = Some(at) }
    /// A key handled `late`, pressed while the copy that has ended since was under way: it's answered with that one, as
    /// it would have been in time. Windows' own times go in steps of 16 ms, so only one that's clearly late counts.
    pub fn too_late(&mut self, ask: &Ask, late: Duration, now: Duration) -> Option<Vec<Out>> {
        let pressed = now.saturating_sub(late);
        let e = self.ended.as_mut().filter(|e| self.copying.is_none() && late > ms(32) && pressed + ms(16) < e.at && pressed >= e.since && pressed.saturating_sub(e.since) < ANSWERS)?;
        if e.targets.contains(&ask.target) { return Some(vec![]) }
        e.targets.push(ask.target.clone());
        Some(vec![match &e.text { Some(t) => Out::Item(ask.clone(), t.clone()), None => Out::NoItem(ask.clone()) }])
    }

    /// Does what is due. Call it on a press, when the clipboard changes and after [`GameActions::wait`].
    pub fn tick(&mut self, pc: &mut impl Pc) -> Vec<Out> {
        let mut out = vec![];
        self.look_for_item(pc, &mut out);
        self.look_for_late(pc, &mut out);
        self.pay_back(pc, &mut out);
        let (now, last_key) = (pc.now(), self.last_key);
        for (since, what, key, who) in std::mem::take(&mut self.pausing) {
            let still = last_key.is_none_or(|k| now.saturating_sub(k) >= PAUSE);
            if still || now.saturating_sub(since) >= PAUSE_LIMIT { self.line_up(what, key, who, now, &mut out) } else { self.pausing.push((since, what, key, who)) }
        }
        for mut line in std::mem::take(&mut self.lines) {
            // Those before it are back in `lines` while they wait.
            let first = self.lines.is_empty();
            // What keeps the first one waiting keeps them all.
            line.locked |= self.lines.first().is_some_and(|l| l.locked);
            match self.go_on(&mut line, first, pc, &mut out) {
                Go::Waits => self.lines.push(line),
                Go::Typed => for w in line.asks { if let Who::App(Some(n)) = w { out.push(Out::Line(n, Ok(()))) } },
                Go::Dropped(why) => {
                    out.push(Out::Log(format!("dropped a {}: {why}", line.what.name())));
                    for w in &line.asks { if let Who::App(Some(n)) = w { out.push(Out::Line(*n, Err(why))) } }
                    // Asked for again, it's no double click.
                    self.last.take_if(|l| l.n == line.n);
                    out.push(Out::Lost(Lost { what: line.what, asks: line.asks, busy: pc.front() == Front::Game, held: matches!(why, LOCKED | NOT_TAKEN) }));
                }
            }
        }
        out
    }
    /// How soon to call `tick` again. None: nothing is under way.
    pub fn wait(&self) -> Option<Duration> {
        if self.copying.is_some() { return Some(ms(5)) }
        if self.owed.is_some() || !self.lines.is_empty() { return Some(ms(20)) }
        (!self.pausing.is_empty() || self.late.is_some()).then_some(ms(100))
    }

    fn look_for_item(&mut self, pc: &mut impl Pc, out: &mut Vec<Out>) {
        let Some(c) = &mut self.copying else { return };
        // Clearing an old item counts as a change too: `seq` is from after that.
        let mut changed = pc.seq() != c.seq;
        let there = if changed { pc.read(false) } else { None };
        let held = changed && there.is_none();
        let mut text = there.and_then(|k| if let Kept::Text(t) = k { Some(t).filter(|t| is_item(t)) } else { None });
        // (A game that is streamed has its text put there by another program.)
        if c.theirs { text = None }
        else if changed && !held && !pc.from_game() && (text.is_none() || pc.front() != Front::Game) {
            // Another program's, so that is what the player wants there after this.
            let restore = self.restore;
            let seq = pc.seq();
            let Some(theirs) = pc.read(true) else { return };
            (c.before, c.ours, c.seq, changed, text) = (Some(theirs).filter(|_| restore), false, seq, false, None);
        }
        if changed { c.changed.get_or_insert(pc.now().saturating_sub(c.from)); }
        let limit = if held { COPY_LIMIT + COPY_HELD } else { COPY_LIMIT };
        if c.waited.till(pc.now()) < limit && text.is_none() && !c.theirs { return }
        let Some(c) = self.copying.take() else { return };
        // With no item the price check may bring its last one back.
        let opens = c.asks.iter().any(|a| if text.is_some() { a.focus_overlay } else { a.target == woke_settings::keys::PRICE_CHECK });
        let now = pc.now();
        // With an item the copy was over once the game had written it: the mouse may be on another one since.
        let ended = self.written.take().filter(|w| text.is_some() && *w >= c.since && *w < now).unwrap_or(now);
        pc.copied(c.changed, text.is_some(), opens);
        if !c.theirs {
            let open = c.open - text.is_some() as u8;
            // The count from before our keys went up, unless we write: an item that comes in that very moment is seen.
            let mut seq = c.seq;
            if changed || c.ours {
                if let Some(kept) = c.before.clone() { self.put_back(kept, pc) }
                seq = pc.seq();
            }
            if open > 0 { self.late = Some(Late { asks: c.asks.clone(), seq, before: c.before, until: now + COPY_LATE, quiet: true, open, had: text.clone() }) }
        }
        self.ended = Some(Ended { targets: c.asks.iter().map(|a| a.target.clone()).collect(), since: c.since, at: ended, text: text.clone() });
        for ask in c.asks { out.push(match &text { Some(t) => Out::Item(ask, t.clone()), None => Out::NoItem(ask) }) }
    }

    fn put_back(&mut self, kept: Kept, pc: &mut impl Pc) {
        let now = pc.now();
        if pc.write(&kept) { return }
        self.owed = Some(Owed { kept, seq: pc.seq(), due: now, until: now + RESTORE_LIMIT, late: None });
    }
    /// The game was slower than the wait for it, or was asked twice: what it still writes is no copy of the player's.
    fn look_for_late(&mut self, pc: &mut impl Pc, out: &mut Vec<Out>) {
        let (now, seq) = (pc.now(), pc.seq());
        let Some(mut l) = self.late.take_if(|l| now > l.until || l.seq != seq) else { return };
        if l.seq == seq { return }
        // Held by another program: looked at again.
        let Some(there) = pc.read(false) else { if now <= l.until { self.late = Some(l) } return };
        let item = match there { Kept::Text(t) if is_item(&t) && (pc.from_game() || pc.front() == Front::Game) => Some(t), _ => None };
        let Some(text) = item else {
            // What still goes back is put there after this.
            if self.owed.is_none() && let Some(now_there) = pc.read(true) { l.before = Some(now_there).filter(|_| self.restore) }
            l.seq = seq;
            if now <= l.until { self.late = Some(l) }
            return
        };
        if let Some(kept) = l.before.clone() { self.put_back(kept, pc) }
        // The check of the answer before may be open by now.
        let there = matches!((pc.front(), &l.had), (Front::Game, _) | (Front::Overlay | Front::Coming, Some(_)));
        let used = l.quiet && now <= l.until && there && l.had.as_ref() != Some(&text) && !l.asks.is_empty();
        out.push(Out::Log(format!("an item came {} ms after its copy was over: {}", (now + COPY_LATE).saturating_sub(l.until).as_millis(), if used { "used all the same" } else { "not used" })));
        if used { for ask in l.asks.iter().cloned() { out.push(Out::Item(ask, text.clone())) } }
        (l.open, l.had, l.seq) = (l.open - 1, Some(text), pc.seq());
        if l.open > 0 && now <= l.until { self.late = Some(l) }
    }

    /// Escape after an item's key: nothing is to open for it. (Another tool's key of the same copy still gets the item.)
    pub fn escaped(&mut self) -> bool {
        let opens = |a: &Ask| a.focus_overlay || a.target == woke_settings::keys::PRICE_CHECK;
        let mut any = false;
        for asks in [self.copying.as_mut().map(|c| &mut c.asks), self.late.as_mut().map(|l| &mut l.asks)].into_iter().flatten() {
            let had = asks.len();
            asks.retain(|a| !opens(a));
            any |= asks.len() < had;
        }
        any
    }

    fn pay_back(&mut self, pc: &mut impl Pc, out: &mut Vec<Out>) {
        let now = pc.now();
        if self.owed.as_ref().is_none_or(|o| now < o.due) { return }
        let Some(mut o) = self.owed.take() else { return };
        // The player copied something since: that's what they want there.
        if !o.is_there(pc) { return }
        if pc.write(&o.kept) {
            // The line came before the answer: that may still take the place of what was put back.
            if let Some(until) = o.late.filter(|t| now < *t) && self.late.is_none() && self.copying.is_none() { self.late = Some(Late { asks: vec![], seq: pc.seq(), before: Some(o.kept), until, quiet: false, open: 1, had: None }) }
            return
        }
        // A write that got halfway counts as a change, and it's ours.
        o.seq = pc.seq();
        if now < o.until { self.owed = Some(o) } else { out.push(Out::Log("the clipboard couldn't be put back: another program holds it".into())) }
    }

    /// One step of a line on its way.
    fn go_on(&mut self, line: &mut Line, first: bool, pc: &mut impl Pc, out: &mut Vec<Out>) -> Go {
        const AWAY: &str = "the game doesn't have the keyboard";
        let (now, front) = (pc.now(), pc.front());
        let waited = now.saturating_sub(line.since);
        let had = match line.step {
            Step::Start => match front {
                // In front already, it needs no moment to settle.
                Front::Game => Some(now.saturating_sub(SETTLE)),
                Front::Other => return Go::Dropped(AWAY),
                // A window of ours came as the key was pressed.
                Front::Overlay if line.asks.contains(&Who::Key) => return Go::Dropped(AWAY),
                // Refused, it's over at once: a click of the player's into the game mustn't set it off later.
                Front::Overlay | Front::Nobody if !pc.game_to_front() => return Go::Dropped("the game didn't take the keyboard"),
                Front::Overlay | Front::Nobody | Front::Coming => None,
            },
            Step::Wait { had } => (front == Front::Game).then(|| had.unwrap_or(now)),
        };
        line.step = Step::Wait { had };
        if waited > LINE_WAIT {
            return Go::Dropped(if front != Front::Game { AWAY } else if self.copying.is_some() { "an item was being copied all along" } else if line.locked { LOCKED } else { "the lines before it took too long" })
        }
        let Some(had) = had else { return if waited >= FOCUS_WAIT { Go::Dropped("the game didn't take the keyboard") } else { Go::Waits } };
        // One at a time, in order. An item on its way comes first: the two would swap texts.
        // So does one the game was slow to copy: it would copy it now, over this text, and paste that.
        let slow = self.late.as_ref().is_some_and(|l| now + COPY_LATE < l.until + LINE_AFTER);
        if now.saturating_sub(had) < SETTLE || !first || slow || self.copying.is_some() || self.just_typed(now) { return Go::Waits }
        let (text, keys) = match &line.what { What::Stash(t) => (t.as_str(), stash_keys()), What::Chat { text, send } => chat_keys(text, *send) };
        // Not put back yet: this line may not take the place of the last one's text.
        let own = self.owed.take().filter(|o| o.seq == pc.seq()).map(|o| o.kept);
        let Some(kept) = own.or_else(|| pc.read(true)) else { line.locked = true; return Go::Waits };
        let late = self.late.take().map(|l| l.until).filter(|t| now <= *t);
        let written = pc.write(&Kept::Text(text.into()));
        let seq = pc.seq();
        // Seen again by the clipboard's own count: nobody else wrote in between.
        let there = written && matches!(pc.read(false), Some(Kept::Text(t)) if t == text) && pc.seq() == seq;
        let mut all: Vec<Key> = pc.held().into_iter().map(|vk| Key { vk, down: false }).collect();
        all.extend(keys);
        let sent = there && pc.front() == Front::Game && pc.send(&all);
        // The clipboard may have taken its time.
        let now = pc.now();
        let due = if sent { now + RESTORE_AFTER } else { now };
        if sent { self.typed = Some(now) }
        if !sent || self.restore { self.owed = Some(Owed { kept, seq, due, until: due + RESTORE_LIMIT, late }) }
        if sent { return Go::Typed }
        let gone = pc.front() != Front::Game;
        self.pay_back(pc, out);
        Go::Dropped(if gone { AWAY } else if there { "Windows didn't take the keys" } else { NOT_TAKEN })
    }

    // ---- the player's own keys ----

    /// A key went down or up while the game has the keyboard. `ours`: one this app sent.
    pub fn key(&mut self, vk: u16, down: bool, ours: bool, now: Duration) {
        if matches!(vk, 0x11 | 0xA2 | 0xA3) { self.ctrl = down }
        let alone = matches!(vk, 0x10..=0x12 | 0xA0..=0xA5);
        let held = !ours && self.down == Some(vk);
        if !ours && !alone && down { self.down = Some(vk) } else if held { self.down = None }
        if down && !ours && !held && !alone {
            if self.ctrl && [b'C' as u16, b'X' as u16, 0x2D].contains(&vk) {
                self.late = None;
                if let Some(c) = &mut self.copying { c.theirs = true }
                if let Some(o) = &mut self.owed { o.late = None }
            } else if let Some(l) = &mut self.late { l.quiet = false }
        }
        if down { self.last_key = Some(now) }
    }
    /// The player let go of it, at `at` in Windows' ticks.
    pub fn let_go(&mut self, vk: u16, at: u32) { self.holds.up(vk, at) }
    pub fn ctrl_down(&mut self) { self.ctrl = true }
    /// The game lost the keyboard: keys go up unseen.
    pub fn keys_unseen(&mut self) { (self.ctrl, self.down) = (false, None); self.holds.unseen() }
    /// The keyboard tells of keys let go: a hotkey with none since its last press is one still held.
    pub fn hears(&mut self) { self.holds.hears = true }
    /// Our end of it wasn't taken, as in a game that runs as administrator: Windows' own guard holds, and no end is heard.
    pub fn not_let_go(&mut self, vk: u16) { for p in self.holds.last.values_mut().filter(|p| p.vk == vk) { p.end = End::Unseen } }
    /// This hotkey only repeats: it's still held from its last press. `at`: its own time, in Windows' ticks. `now`: it's handled then.
    pub fn repeats(&mut self, shortcut: &str, vk: u16, at: u32, now: u32) -> bool {
        // The keyboard tells of it too, after this: then it's no key of the player's for the game.
        self.down = Some(vk);
        self.holds.repeats(shortcut, vk, at, now)
    }
}

enum Go { Waits, Typed, Dropped(&'static str) }

/// What is known of a key's end. `Unseen`: it may be up.
#[derive(Clone, Copy, PartialEq)]
enum End { No, Unseen, Heard }
/// `at`: as it was handled, and our own end of it went out. A repeat comes within a second of that.
struct Press { vk: u16, at: u32, end: End }
/// Letting go of a hotkey's main key (the first rule above) makes Windows take
/// the next repeat for a new press, so its own guard against repeats is no help:
/// measured, a second hotkey in spite of MOD_NOREPEAT. The keyboard itself never
/// tells of a hotkey's key going down, only of the player letting it go: that end
/// is what makes the next hotkey a new press.
#[derive(Default)]
struct Holds { last: HashMap<String, Press>, /** Real keys going up are heard. */ hears: bool,
    /** One was, with no press known: that one may be handled later. */ early: Option<(u16, u32)> }
impl Holds {
    fn up(&mut self, vk: u16, at: u32) {
        self.hears = true;
        self.early = Some((vk, at));
        for p in self.last.values_mut().filter(|p| p.vk == vk) {
            if p.end == End::No { self.early = None }
            p.end = End::Heard;
        }
    }
    fn unseen(&mut self) {
        self.hears = false;
        for p in self.last.values_mut() { p.end = End::Unseen }
    }
    fn repeats(&mut self, shortcut: &str, vk: u16, at: u32, now: u32) -> bool {
        let ended = self.early.take().is_some_and(|(k, end)| k == vk && end.wrapping_sub(at) as i32 >= 0);
        let Some(p) = self.last.insert(shortcut.into(), Press { vk, at: now, end: if ended { End::Heard } else { End::No } }) else { return false };
        // Pressed before that one was handled: none in between.
        let gap = ms((at.wrapping_sub(p.at) as i32).max(0) as u64);
        p.end != End::Heard && (gap < SAME_HOLD || self.hears && p.end == End::No && gap < FIRST_REPEAT)
    }
}

// ---- keys ----

fn tap(vk: u16) -> [Key; 2] { [Key { vk, down: true }, Key { vk, down: false }] }
fn ctrl(vk: u16) -> [Key; 4] { [Key { vk: vk::CTRL, down: true }, Key { vk, down: true }, Key { vk, down: false }, Key { vk: vk::CTRL, down: false }] }

fn stash_keys() -> Vec<Key> {
    let mut k = ctrl(b'F' as u16).to_vec();
    k.extend(ctrl(b'V' as u16));
    k.extend(tap(vk::ENTER));
    k
}
/// What a chat line pastes, and its keys.
fn chat_keys(text: &str, send: bool) -> (&str, Vec<Key>) {
    const LAST: &str = "@last";
    let (text, mut k) = if let Some(rest) = text.strip_prefix(LAST) {
        (rest.strip_prefix(' ').unwrap_or(rest), ctrl(vk::ENTER).to_vec())
    } else if let Some(rest) = text.strip_suffix(LAST) {
        let mut k = ctrl(vk::ENTER).to_vec();
        for key in [vk::HOME, vk::HOME, vk::DELETE] { k.extend(tap(key)) }
        (rest, k)
    } else {
        let mut k = tap(vk::ENTER).to_vec();
        if !text.starts_with(['#', '%', '@', '$', '&', '/']) { k.extend(ctrl(b'A' as u16)) }
        (text, k)
    };
    k.extend(ctrl(b'V' as u16));
    if send { for key in [vk::ENTER, vk::ENTER, vk::UP, vk::UP, vk::ESCAPE] { k.extend(tap(key)) } }
    (text, k)
}

const FIRST_LINES: &[&str] = &[
    "Item Class: ", "Класс предмета: ", "Classe d'objet: ", "Gegenstandsklasse: ", "Classe do Item: ", "Clase de objeto: ",
    "ชนิดไอเทม: ", "아이템 종류: ", "物品種類: ", "物品类别: ",
];
pub fn is_item(t: &str) -> bool { FIRST_LINES.iter().any(|l| t.starts_with(l)) }

// ---- to the tools' pages ----

/// Words for the page. `wake`: it's for a tool there, so the page has to be
/// loaded for it, and hears it once it listens. Else only if it's loaded now.
#[derive(Clone, Debug, PartialEq)]
pub struct Hand { pub words: String, pub wake: bool }

type Taker = Box<dyn Fn(Hand) + Send>;
static TAKER: Mutex<Option<Taker>> = Mutex::new(None);
/// Whoever keeps the tools' page takes them from here on.
pub fn on_hand(f: impl Fn(Hand) + Send + 'static) { *TAKER.lock().unwrap_or_else(|e| e.into_inner()) = Some(Box::new(f)) }
/// False: nobody takes them yet.
pub fn hand(h: Hand) -> bool {
    let taker = TAKER.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(f) = &*taker { f(h) }
    taker.is_some()
}

/// The tool that key copies an item for has its window drawn here: its feature hears of the item
/// (`topics::ITEM`) and opens it.
pub fn drawn_here(target: &str) -> bool { opens(woke_settings::keys::tool_of(target)) == Opens::Native }

/// The item under the mouse for a tool. `corner`: the game's, in the same pixels as `at`.
pub fn item(target: &str, text: &str, at: (i32, i32), corner: (i32, i32), focus: bool, pressed: Instant) -> Hand {
    let at = [(at.0 - corner.0) as f64, (at.1 - corner.1) as f64];
    // The page passes its own price check on to the app: this one was the app's
    // already, and so is what a window drawn here is for. Sessions still counts the map in it, and Builds looks again.
    let own = matches!(target, "price-check" | "woke-loot-filter") || drawn_here(target);
    let words = woke_pages::tell::item(if own { "seen" } else { target }, text, at, focus && !own, pressed.elapsed().as_secs_f64() * 1000.);
    Hand { words, wake: !own }
}
/// The same for a browser tab, which has a price check of its own. It counts from the screen's corner.
pub fn item_for_tab(target: &str, text: &str, at: (i32, i32), focus: bool, pressed: Instant) -> String {
    woke_pages::event("MAIN->CLIENT::item-text", serde_json::json!({ "target": target, "clipboard": text, "position": { "x": at.0, "y": at.1 }, "focusOverlay": focus, "pressedMs": pressed.elapsed().as_secs_f64() * 1000. }))
}
pub fn no_item_for_tab(target: &str, at: (i32, i32)) -> String { woke_pages::event("MAIN->CLIENT::item-text-failed", serde_json::json!({ "target": target, "position": { "x": at.0, "y": at.1 } })) }
/// A tool's own key. `focus`: the overlay is up, or comes up with it. Else the game stays in front.
pub fn action(target: &str, focus: bool) -> Hand { Hand { words: woke_pages::tell::action(target, focus), wake: target != woke_settings::keys::HIDE_ALL } }

/// The tools' page now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page { /** No browser runs. */ None, /** On its way up. */ Starting, /** Loaded, with no tool open. */ Resting, Up }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Give { Say, /** The page comes back from its rest, then hears it. */ WakeAndSay, Keep, /** Kept too, and a browser starts for it. */ KeepAndStart, Drop }
pub fn give(wake: bool, page: Page) -> Give {
    match (page, wake) {
        (Page::Up, _) | (Page::Resting, false) => Give::Say,
        (Page::Resting, true) => Give::WakeAndSay,
        (Page::Starting, true) => Give::Keep,
        (Page::None, true) => Give::KeepAndStart,
        (Page::Starting | Page::None, false) => Give::Drop,
    }
}
/// What waits for a page that isn't up yet, in the order of the presses. After
/// [`KEPT_FOR`] a press counts as forgotten: a tool opening by itself long
/// after would only be in the way.
#[derive(Default)]
pub struct Waiting(Vec<(Instant, String)>);
/// A browser that has to start first takes a few seconds, more on the first start after Windows did.
const KEPT_FOR: Duration = Duration::from_secs(20);
/// Of more presses than this, the first ones are dropped.
const KEPT_MOST: usize = 8;
impl Waiting {
    pub fn keep(&mut self, words: String, now: Instant) {
        self.0.retain(|w| now.saturating_duration_since(w.0) < KEPT_FOR);
        if self.0.len() == KEPT_MOST { self.0.remove(0); }
        self.0.push((now, words));
    }
    pub fn any(&self, now: Instant) -> bool { self.0.iter().any(|w| now.saturating_duration_since(w.0) < KEPT_FOR) }
    /// The page listens now.
    pub fn take(&mut self, now: Instant) -> Vec<String> {
        std::mem::take(&mut self.0).into_iter().filter(|w| now.saturating_duration_since(w.0) < KEPT_FOR).map(|w| w.1).collect()
    }
}
/// A page's own line, lost: once for each name it gave it. See `lost_lines::who_tells`.
pub fn chat_dropped(l: &Lost, id: &str) -> Hand { Hand { words: woke_pages::tell::chat_dropped(l.what.name(), l.what.text(), id, l.busy), wake: false } }

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use woke_core::{Game, GameData};

    /// A PC with a game that answers keys as PoE does: Ctrl+C writes the item
    /// under the mouse, Ctrl+V reads the clipboard, both a little later.
    struct Fake {
        t: Duration, front: Front, /** When the game gets the keyboard after it's asked. */ comes_in: Option<Duration>, /** Windows says no when it is asked. */ refused: bool, coming: Option<Duration>,
        clip: Kept, seq: u32, /** Held by another program. */ locked: bool, held: Vec<u16>,
        under_mouse: Option<String>, lag: Duration, later: Vec<(Duration, u16)>,
        sent: Vec<Key>, copies: Vec<(bool, bool)>, ends: Vec<(Option<Duration>, bool, bool)>, pasted: Vec<Kept>, no_keys: bool,
        /** Another window comes to the front as the line lands on the clipboard. */ lost_on_write: bool, /** What is on the clipboard is another program's. */ others: bool, /** So many writes fail. */ no_write: u8,
    }
    impl Fake {
        fn new() -> Fake {
            Fake { t: ms(60_000), front: Front::Game, comes_in: Some(ms(30)), refused: false, coming: None, clip: Kept::Text("mine".into()), seq: 1, locked: false, held: vec![],
                under_mouse: None, lag: ms(10), later: vec![], sent: vec![], copies: vec![], ends: vec![], pasted: vec![], no_keys: false, lost_on_write: false, others: false, no_write: 0 }
        }
        fn put(&mut self, k: Kept) { (self.clip, self.others) = (k, false); self.seq += 1 }
        /// From another program.
        fn put_other(&mut self, k: Kept) { self.put(k); self.others = true }
        fn step(&mut self, by: Duration) {
            self.t += by;
            if self.coming.is_some_and(|c| self.t >= c) { self.coming = None; self.front = Front::Game }
            let due: Vec<u16> = self.later.iter().filter(|l| l.0 <= self.t).map(|l| l.1).collect();
            self.later.retain(|l| l.0 > self.t);
            for what in due {
                if what == b'V' as u16 { self.pasted.push(self.clip.clone()) } else if let Some(i) = self.under_mouse.clone() { self.put(Kept::Text(i)) }
            }
        }
        fn typed(&self) -> String {
            let name = |vk: u16| match vk { vk::ENTER => "Enter".into(), vk::CTRL => "Ctrl".into(), vk::ESCAPE => "Esc".into(), vk::HOME => "Home".into(), vk::UP => "Up".into(), vk::DELETE => "Del".into(), v => (v as u8 as char).to_string() };
            self.sent.iter().map(|k| format!("{}{}", if k.down { "+" } else { "-" }, name(k.vk))).collect::<Vec<_>>().join(" ")
        }
    }
    impl Pc for Fake {
        fn now(&self) -> Duration { self.t }
        fn front(&self) -> Front { self.front }
        fn game_to_front(&mut self) -> bool {
            if self.refused { return false }
            self.front = Front::Coming;
            self.coming = self.comes_in.map(|d| self.t + d);
            true
        }
        fn held(&self) -> Vec<u16> { self.held.clone() }
        fn send(&mut self, keys: &[Key]) -> bool {
            assert_eq!(self.front, Front::Game, "typed into another window");
            if self.no_keys { return false }
            if keys.iter().any(|k| k.vk == b'V' as u16) { self.later.push((self.t + self.lag, b'V' as u16)) }
            self.sent.extend(keys);
            true
        }
        fn copy(&mut self, ctrl_held: bool, alt_held: bool) {
            assert_eq!(self.front, Front::Game, "copied in another window");
            self.copies.push((ctrl_held, alt_held));
            self.later.push((self.t + self.lag, b'C' as u16));
        }
        fn copied(&mut self, changed: Option<Duration>, item: bool, opens: bool) { self.ends.push((changed, item, opens)) }
        fn read(&mut self, whole: bool) -> Option<Kept> {
            if self.locked { return None }
            Some(match &self.clip { Kept::Data(..) if !whole => Kept::Nothing, k => k.clone() })
        }
        fn write(&mut self, what: &Kept) -> bool {
            if self.locked { return false }
            if self.no_write > 0 { self.no_write -= 1; return false }
            self.put(what.clone());
            if std::mem::take(&mut self.lost_on_write) { self.front = Front::Other }
            true
        }
        fn seq(&self) -> u32 { self.seq }
        fn from_game(&self) -> bool { !self.others }
    }
    /// As the platform's loop does it, 5 ms at a time.
    fn run(a: &mut GameActions, pc: &mut Fake, time: u64) -> Vec<Out> {
        let mut out = vec![];
        for _ in 0..time / 5 {
            pc.step(ms(5));
            if a.wait().is_some() { out.extend(a.tick(pc)) }
        }
        out
    }
    fn with_restore() -> GameActions { GameActions { restore: true, ..Default::default() } }
    fn ask(target: &str) -> Ask { Ask { target: target.into(), focus_overlay: true, at: (500, 400), pressed: Instant::now() } }
    fn chat(text: &str) -> What { What::Chat { text: text.into(), send: true } }
    fn mine() -> Kept { Kept::Text("mine".into()) }
    fn text(t: &str) -> Kept { Kept::Text(t.into()) }
    fn stash(text: &str) -> What { What::Stash(text.into()) }
    fn lost(out: &[Out]) -> Vec<&Lost> { out.iter().filter_map(|o| if let Out::Lost(l) = o { Some(l) } else { None }).collect() }
    fn drops(out: &[Out]) -> usize { lost(out).len() }
    fn page(id: &str) -> Who { Who::Page(Some(id.into())) }
    /// A page's click, at once.
    fn click(a: &mut GameActions, what: What, pc: &mut Fake) -> Vec<Out> { a.asked(what, false, None, Who::Page(None), pc) }
    fn texts(all: &[&str]) -> Vec<Kept> { all.iter().map(|t| text(t)).collect() }
    /// Every key that went down came up, after it.
    fn all_up(pc: &Fake) {
        let mut down = vec![];
        for k in &pc.sent { if k.down { down.push(k.vk) } else { down.retain(|d| *d != k.vk) } }
        assert!(down.is_empty(), "stuck: {down:?}");
    }

    #[test]
    fn a_stash_search_types_todays_keys_and_puts_the_clipboard_back() {
        let (mut a, mut pc) = (with_restore(), Fake::new());
        a.pressed(What::Stash("\"!reflect\"".into()), &mut pc);
        assert_eq!(pc.typed(), "+Ctrl +F -F -Ctrl +Ctrl +V -V -Ctrl +Enter -Enter");
        assert_eq!(pc.clip, text("\"!reflect\""));
        run(&mut a, &mut pc, 245);
        assert_eq!((pc.pasted.clone(), pc.clip.clone()), (vec![text("\"!reflect\"")], text("\"!reflect\"")), "the game has its 250 ms");
        run(&mut a, &mut pc, 40);
        assert_eq!(pc.clip, mine());
        assert!(a.wait().is_none(), "nothing left to tick for");
        all_up(&pc);
    }
    #[test]
    fn chat_lines_as_today_types_them() {
        let typed = |t: &str, send| { let mut pc = Fake::new(); GameActions::default().pressed(What::Chat { text: t.into(), send }, &mut pc); all_up(&pc); (pc.typed(), pc.clip) };
        const PASTE: &str = "+Ctrl +V -V -Ctrl";
        const SENT: &str = "+Enter -Enter +Enter -Enter +Up -Up +Up -Up +Esc -Esc";
        assert_eq!(typed("/hideout", true), (format!("+Enter -Enter {PASTE} {SENT}"), text("/hideout")));
        assert_eq!(typed("hello", false), (format!("+Enter -Enter +Ctrl +A -A -Ctrl {PASTE}"), text("hello")));
        assert_eq!(typed("@last ty", true), (format!("+Ctrl +Enter -Enter -Ctrl {PASTE} {SENT}"), text("ty")));
        assert_eq!(typed("/invite @last", true), (format!("+Ctrl +Enter -Enter -Ctrl +Home -Home +Home -Home +Del -Del {PASTE} {SENT}"), text("/invite ")));
    }
    #[test]
    fn without_the_setting_the_line_stays_on_the_clipboard_as_today() {
        let (mut a, mut pc) = (GameActions::default(), Fake::new());
        a.pressed(chat("/hideout"), &mut pc);
        run(&mut a, &mut pc, 3000);
        assert_eq!(pc.clip, text("/hideout"));
    }
    #[test]
    fn a_picture_comes_back_too() {
        for restore in [true, false] {
            let (mut a, mut pc) = (GameActions { restore, ..Default::default() }, Fake::new());
            let picture = Kept::Data(17, vec![1, 2, 3]);
            pc.clip = picture.clone();
            a.pressed(chat("/hideout"), &mut pc);
            run(&mut a, &mut pc, 300);
            assert_eq!(pc.clip == picture, restore);
        }
    }
    #[test]
    fn asked_for_in_the_overlay_the_game_comes_first_and_settles() {
        let (mut a, mut pc) = (with_restore(), Fake::new());
        pc.front = Front::Overlay;
        click(&mut a, What::Stash("maps".into()), &mut pc);
        run(&mut a, &mut pc, 145);
        assert!(pc.sent.is_empty() && pc.clip == mine(), "30 ms to the front and 120 ms there");
        run(&mut a, &mut pc, 15);
        assert!(!pc.sent.is_empty());
        run(&mut a, &mut pc, 300);
        assert_eq!((pc.pasted, pc.clip), (vec![text("maps")], mine()));
    }
    #[test]
    fn nothing_is_typed_unless_the_game_has_the_keyboard() {
        // Another program in front.
        let (mut a, mut pc) = (with_restore(), Fake::new());
        pc.front = Front::Other;
        assert_eq!(drops(&click(&mut a, chat("ty"), &mut pc)), 1);
        let out = click(&mut a, stash("x"), &mut pc);
        assert_eq!(lost(&out), [&Lost { what: stash("x"), asks: vec![Who::Page(None)], busy: false, held: false }]);
        // A hotkey that was still on its way as another window came, one of ours too: told as well.
        for front in [Front::Other, Front::Overlay] {
            pc.front = front;
            let out = a.pressed(chat("/hideout"), &mut pc);
            assert_eq!(lost(&out), [&Lost { what: chat("/hideout"), asks: vec![Who::Key], busy: false, held: false }]);
        }
        pc.front = Front::Other;
        assert!(!a.copy(ask("woke-map-mods"), false, false, &mut pc));
        // The game never comes to the front.
        (pc.front, pc.comes_in) = (Front::Overlay, None);
        click(&mut a, chat("ty"), &mut pc);
        assert_eq!(drops(&run(&mut a, &mut pc, 590)), 0);
        assert_eq!(drops(&run(&mut a, &mut pc, 20)), 1);
        // It comes, and loses it again before it settled.
        (pc.front, pc.comes_in) = (Front::Overlay, Some(ms(30)));
        click(&mut a, chat("ty"), &mut pc);
        run(&mut a, &mut pc, 60);
        pc.front = Front::Other;
        assert_eq!(drops(&run(&mut a, &mut pc, 600)), 1);
        assert!(pc.sent.is_empty() && pc.copies.is_empty() && pc.clip == mine() && pc.seq == 1);
        assert!(a.wait().is_none());
    }
    #[test]
    fn with_nobody_in_front_the_game_comes_back_first_and_never_over_another_program() {
        for hotkey in [false, true] {
            let (mut a, mut pc) = (with_restore(), Fake::new());
            pc.front = Front::Nobody;
            let out = if hotkey { a.pressed(chat("/hideout"), &mut pc) } else { click(&mut a, chat("/invite Someone"), &mut pc) };
            assert!(out.is_empty() && pc.sent.is_empty(), "nothing before the game is there");
            run(&mut a, &mut pc, 1500);
            assert_eq!(pc.pasted.len(), 1);
            all_up(&pc);
        }
        // It doesn't come, or the player is somewhere else: nothing is typed, and the game isn't asked for.
        let (mut a, mut pc) = (with_restore(), Fake::new());
        (pc.front, pc.comes_in) = (Front::Nobody, None);
        let mut out = click(&mut a, chat("hello"), &mut pc);
        out.extend(run(&mut a, &mut pc, 3000));
        assert_eq!((drops(&out), pc.sent.len()), (1, 0));
        // Windows refuses, as with no key or click behind it: told at once, and nothing
        // is left to be typed when the player clicks into the game right after.
        let (mut a, mut pc) = (with_restore(), Fake::new());
        (pc.front, pc.refused) = (Front::Nobody, true);
        assert_eq!(drops(&click(&mut a, chat("hello"), &mut pc)), 1);
        pc.front = Front::Game;
        run(&mut a, &mut pc, 3000);
        assert!(pc.sent.is_empty() && pc.clip == mine() && a.wait().is_none());
        let (mut a, mut pc) = (with_restore(), Fake::new());
        pc.front = Front::Other;
        assert_eq!(drops(&click(&mut a, chat("hello"), &mut pc)), 1);
        assert_eq!((pc.front, pc.coming, pc.sent.len()), (Front::Other, None, 0));
    }
    // ---- today's own tests of the queue (game-lines.test.ts), the same in both games ----

    #[test]
    fn two_whispers_right_after_each_other_both_arrive_in_order() {
        // From the game, and from the overlay, where the game comes back first.
        for front in [Front::Game, Front::Overlay] {
            let (mut a, mut pc) = (with_restore(), Fake::new());
            pc.front = front;
            let mut out = click(&mut a, chat("@Ann hi"), &mut pc);
            out.extend(run(&mut a, &mut pc, 100));
            out.extend(click(&mut a, chat("@Bob hi"), &mut pc));
            out.extend(run(&mut a, &mut pc, 1000));
            assert_eq!((pc.pasted.clone(), drops(&out), pc.clip.clone(), a.wait()), (texts(&["@Ann hi", "@Bob hi"]), 0, mine(), None));
            all_up(&pc);
        }
    }
    #[test]
    fn a_whisper_a_search_a_reload_and_two_hotkeys_nothing_is_swallowed() {
        let (mut a, mut pc) = (with_restore(), Fake::new());
        let asks = [(chat("@Ann hi"), Who::Page(None)), (stash("jewel"), Who::Page(None)), (chat("/itemfilter woke"), Who::App(None)), (chat("/hideout"), Who::Key), (stash("maps"), Who::Key)];
        let mut out = vec![];
        for (what, who) in asks {
            out.extend(a.asked(what, false, None, who, &mut pc));
            out.extend(run(&mut a, &mut pc, 130));
        }
        out.extend(run(&mut a, &mut pc, 2000));
        assert_eq!((pc.pasted.clone(), drops(&out), pc.clip.clone()), (texts(&["@Ann hi", "jewel", "/itemfilter woke", "/hideout", "maps"]), 0, mine()));
        all_up(&pc);
    }
    #[test]
    fn a_double_click_sends_once() {
        for (what, who) in [(chat("@Ann hi"), Who::Page(None)), (stash("jewel"), Who::App(None)), (chat("/hideout"), Who::Key), (stash("maps"), Who::Key)] {
            let (mut a, mut pc, mut out) = (with_restore(), Fake::new(), vec![]);
            for gap in [100, 400] {
                for wait in [gap, 2000] {
                    out.extend(a.asked(what.clone(), false, None, who.clone(), &mut pc));
                    out.extend(run(&mut a, &mut pc, wait));
                }
            }
            assert_eq!((pc.pasted.len(), drops(&out)), (2, 0), "{what:?}");
        }
        // Finished by hand in the chat box, it isn't the line that was sent.
        let (mut a, mut pc) = (with_restore(), Fake::new());
        for send in [true, false] { a.pressed(What::Chat { text: "hi".into(), send }, &mut pc); }
        run(&mut a, &mut pc, 1000);
        assert_eq!(pc.pasted.len(), 2);
    }
    #[test]
    fn a_double_click_while_the_line_waits_for_the_game_shares_its_fate() {
        let (mut a, mut pc) = (with_restore(), Fake::new());
        (pc.front, pc.comes_in) = (Front::Overlay, None);
        let mut out = a.asked(chat("/invite Ann"), false, None, page("a"), &mut pc);
        out.extend(run(&mut a, &mut pc, 550));
        out.extend(a.asked(chat("/invite Ann"), false, None, page("b"), &mut pc));
        out.extend(run(&mut a, &mut pc, 2000));
        assert!(pc.sent.is_empty());
        assert_eq!(lost(&out), [&Lost { what: chat("/invite Ann"), asks: vec![page("a"), page("b")], busy: false, held: false }]);
        // Asked again once the game is back: not taken for a double click.
        pc.front = Front::Game;
        a.asked(chat("/invite Ann"), false, None, page("c"), &mut pc);
        assert!(!pc.sent.is_empty());
    }
    #[test]
    fn a_filter_saved_again_is_reloaded_again_but_not_by_a_double_click() {
        let (mut a, mut pc, mut out) = (with_restore(), Fake::new(), vec![]);
        for (version, wait) in [("strict", 350), ("stricter", 0), ("stricter", 1000)] {
            out.extend(a.asked(chat("/itemfilter woke"), false, Some(version), page("filter-reload"), &mut pc));
            out.extend(run(&mut a, &mut pc, wait));
        }
        assert_eq!((pc.pasted.len(), drops(&out)), (2, 0));
    }
    /// The first save's reload ran out of time by itself, and the filter was said to wait though the game had the newest.
    #[test]
    fn a_filter_saved_again_while_its_reload_waits_for_the_game_is_reloaded_once() {
        let (mut a, mut pc) = (with_restore(), Fake::new());
        (pc.front, pc.comes_in) = (Front::Overlay, None);
        let mut out = a.asked(chat("/itemfilter woke"), false, Some("strict"), page("a"), &mut pc);
        out.extend(run(&mut a, &mut pc, 500));
        out.extend(a.asked(chat("/itemfilter woke"), false, Some("stricter"), page("b"), &mut pc));
        out.extend(run(&mut a, &mut pc, 100));
        pc.front = Front::Game;
        out.extend(run(&mut a, &mut pc, 2000));
        assert_eq!((pc.pasted.len(), drops(&out)), (1, 0));
    }
    #[test]
    fn the_same_search_after_another_one_is_its_own() {
        let (mut a, mut pc) = (with_restore(), Fake::new());
        for t in ["a", "b", "a"] { click(&mut a, stash(t), &mut pc); run(&mut a, &mut pc, 150); }
        run(&mut a, &mut pc, 1000);
        assert_eq!(pc.pasted, texts(&["a", "b", "a"]));
    }
    #[test]
    fn what_is_left_after_the_wait_for_the_game_is_dropped_told_and_never_typed() {
        // Named lines have the same limit.
        for named in [false, true] {
            let (mut a, mut pc, mut out) = (with_restore(), Fake::new(), vec![]);
            let all = ["a", "b", "c", "d", "e"];
            for t in all { out.extend(a.asked(stash(t), false, None, if named { page(t) } else { Who::Page(None) }, &mut pc)) }
            out.extend(run(&mut a, &mut pc, 765));
            let in_time = pc.sent.len();
            out.extend(run(&mut a, &mut pc, 60_000));
            assert_eq!(pc.sent.len(), in_time);
            let gone = lost(&out);
            let mut seen = pc.pasted.clone();
            seen.extend(gone.iter().map(|l| text(l.what.text())));
            assert_eq!(seen, texts(&all));
            assert!(pc.pasted.len() >= 3 && !gone.is_empty() && gone.iter().all(|l| l.busy && l.what.name() == "stash search"));
            assert_eq!((pc.clip.clone(), a.wait()), (mine(), None));
        }
    }
    #[test]
    fn a_line_waiting_its_turn_goes_to_nobody_else_and_is_not_typed_later() {
        let (mut a, mut pc) = (with_restore(), Fake::new());
        click(&mut a, stash("a"), &mut pc);
        click(&mut a, stash("b"), &mut pc);
        run(&mut a, &mut pc, 100);
        pc.front = Front::Other;
        let out = run(&mut a, &mut pc, 5000);
        assert_eq!(lost(&out), [&Lost { what: stash("b"), asks: vec![Who::Page(None)], busy: false, held: false }]);
        pc.front = Front::Game;
        run(&mut a, &mut pc, 5000);
        assert_eq!(pc.pasted, texts(&["a"]));
    }
    #[test]
    fn a_thread_held_up_too_long_drops_the_line_instead_of_typing_it_late() {
        let (mut a, mut pc) = (with_restore(), Fake::new());
        click(&mut a, stash("a"), &mut pc);
        click(&mut a, stash("b"), &mut pc);
        pc.step(ms(3000));
        assert_eq!((drops(&a.tick(&mut pc)), pc.pasted.len()), (1, 1));
    }
    #[test]
    fn a_page_hears_of_its_own_lost_lines_with_all_that_it_reads() {
        for (what, name) in [(stash("life"), "stash search"), (chat("life"), "chat command")] {
            for (id, busy) in [("a:2", true), ("a:1", false)] {
                let h = chat_dropped(&Lost { what: what.clone(), asks: vec![], busy, held: false }, id);
                let v: serde_json::Value = serde_json::from_str(&h.words).unwrap();
                assert_eq!((v["name"].as_str(), v["payload"]["topic"].as_str(), h.wake), (Some("MAIN->CLIENT::woke-event"), Some("chat-dropped"), false));
                assert_eq!(v["payload"]["data"], serde_json::json!({ "what": name, "text": "life", "id": id, "busy": busy }));
            }
        }
    }
    #[test]
    fn whoever_asked_with_a_number_hears_once_what_became_of_the_line() {
        let lines = |out: &[Out]| out.iter().filter_map(|o| if let Out::Line(n, r) = o { Some((*n, *r)) } else { None }).collect::<Vec<_>>();
        let ask = |a: &mut GameActions, t: &str, n, pc: &mut Fake| a.asked(chat(t), false, None, Who::App(Some(n)), pc);
        let (mut a, mut pc) = (with_restore(), Fake::new());
        let mut out = ask(&mut a, "/invite Someone", 1, &mut pc);
        out.extend(ask(&mut a, "/invite Another", 2, &mut pc));
        out.extend(ask(&mut a, "/invite Another", 3, &mut pc));
        out.extend(run(&mut a, &mut pc, 300));
        out.extend(ask(&mut a, "/invite Another", 4, &mut pc));
        out.extend(run(&mut a, &mut pc, 1500));
        assert_eq!(lines(&out), [1, 2, 3, 4].map(|n| (n, Ok(()))));
        assert_eq!(pc.pasted, texts(&["/invite Someone", "/invite Another"]));
        pc.front = Front::Other;
        assert_eq!(lines(&ask(&mut a, "hello", 5, &mut pc)), [(5, Err("the game doesn't have the keyboard"))]);
        (pc.front, pc.locked) = (Front::Game, true);
        let mut out = ask(&mut a, "hello", 6, &mut pc);
        out.extend(run(&mut a, &mut pc, 3000));
        assert_eq!(lines(&out), [(6, Err("another program holds the clipboard"))]);
        pc.locked = false;
        assert!(lines(&click(&mut a, chat("hello"), &mut pc)).is_empty(), "nobody asked");
    }
    #[test]
    fn a_window_that_comes_at_the_last_moment_gets_no_keys_and_the_clipboard_goes_back() {
        for restore in [true, false] {
            let (mut a, mut pc) = (GameActions { restore, ..Default::default() }, Fake::new());
            pc.lost_on_write = true;
            let out = click(&mut a, chat("ty"), &mut pc);
            assert_eq!((drops(&out), pc.sent.len(), pc.clip.clone()), (1, 0, mine()));
            // The keys themselves refused: the same.
            (pc.front, pc.no_keys) = (Front::Game, true);
            assert_eq!((drops(&click(&mut a, chat("ty"), &mut pc)), pc.clip.clone()), (1, mine()));
            // It counts as no line: the next one isn't too soon.
            pc.no_keys = false;
            assert_eq!(drops(&click(&mut a, chat("ty"), &mut pc)), 0);
            assert!(!pc.sent.is_empty());
        }
    }
    #[test]
    fn a_clipboard_held_elsewhere_never_pastes_what_the_player_copied() {
        let (mut a, mut pc) = (with_restore(), Fake::new());
        pc.locked = true;
        click(&mut a, chat("ty"), &mut pc);
        run(&mut a, &mut pc, 100);
        assert!(pc.sent.is_empty());
        pc.locked = false;
        run(&mut a, &mut pc, 50);
        assert!(!pc.sent.is_empty(), "it was free again in time");
        // Held as it should go back: tried until it's free.
        pc.locked = true;
        run(&mut a, &mut pc, 500);
        assert_eq!(pc.clip, text("ty"));
        pc.locked = false;
        run(&mut a, &mut pc, 30);
        assert_eq!((pc.clip.clone(), a.wait()), (mine(), None));
        // Held for good: given up, and said.
        pc.locked = true;
        pc.sent.clear();
        click(&mut a, chat("ty"), &mut pc);
        let out = run(&mut a, &mut pc, 800);
        assert_eq!(lost(&out).iter().map(|l| l.why()).collect::<Vec<_>>(), [Why::Held]);
        assert!(pc.sent.is_empty() && a.wait().is_none());
        // Two of them: the second waited for the same.
        click(&mut a, chat("one"), &mut pc);
        let mut out = click(&mut a, chat("two"), &mut pc);
        out.extend(run(&mut a, &mut pc, 1600));
        assert_eq!(lost(&out).iter().map(|l| l.why()).collect::<Vec<_>>(), [Why::Held; 2]);
    }
    #[test]
    fn what_the_player_copies_meanwhile_stays() {
        let (mut a, mut pc) = (with_restore(), Fake::new());
        a.pressed(chat("ty"), &mut pc);
        run(&mut a, &mut pc, 100);
        pc.put(text("new"));
        run(&mut a, &mut pc, 500);
        assert_eq!(pc.clip, text("new"));
    }
    #[test]
    fn a_line_that_can_wait_lets_the_player_finish_typing() {
        let (mut a, mut pc) = (GameActions::default(), Fake::new());
        a.key(b'H' as u16, true, false, pc.t);
        a.asked(chat("/itemfilter Woke"), true, None, Who::Page(None), &mut pc);
        run(&mut a, &mut pc, 1000);
        a.key(b'I' as u16, true, false, pc.t);
        run(&mut a, &mut pc, 1400);
        assert!(pc.sent.is_empty());
        run(&mut a, &mut pc, 200);
        assert_eq!(pc.pasted.len(), 1);
        run(&mut a, &mut pc, 500);
        // Never stops: 30 s at most.
        a.key(b'W' as u16, true, false, pc.t);
        a.asked(chat("/itemfilter Woke"), true, None, Who::Page(None), &mut pc);
        for _ in 0..29 { a.key(b'W' as u16, true, false, pc.t); run(&mut a, &mut pc, 1000); }
        assert_eq!(pc.pasted.len(), 1);
        for _ in 0..2 { a.key(b'W' as u16, true, false, pc.t); run(&mut a, &mut pc, 1000); }
        assert_eq!(pc.pasted.len(), 2);
    }
    #[test]
    fn held_modifiers_go_up_before_a_line_and_are_never_pressed_for_the_player() {
        let (mut a, mut pc) = (GameActions::default(), Fake::new());
        (pc.front, pc.held) = (Front::Overlay, vec![0xA4, 0xA1]);
        click(&mut a, chat("ty"), &mut pc);
        run(&mut a, &mut pc, 300);
        assert_eq!(pc.sent[..2], [Key { vk: 0xA4, down: false }, Key { vk: 0xA1, down: false }]);
        assert!(!pc.sent.iter().any(|k| k.down && [0xA4, 0xA1].contains(&k.vk)));
        all_up(&pc);
    }

    // ---- items ----

    fn root() -> PathBuf { PathBuf::from(std::env::var("WOKE_ROOT").unwrap_or(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../..").into())) }
    /// Every item text of a game among today's app's own test items.
    fn items(game: Game) -> Vec<(String, String)> {
        let dir = root().join(if game == Game::Poe2 { "testing/fixtures/poe2" } else { "testing/fixtures/items" });
        let mut all: Vec<_> = std::fs::read_dir(dir).unwrap().flatten().filter(|f| f.path().extension().is_some_and(|e| e == "txt"))
            .map(|f| (f.file_name().to_string_lossy().into_owned(), std::fs::read_to_string(f.path()).unwrap())).filter(|(_, t)| is_item(t)).collect();
        all.sort();
        all
    }
    #[test]
    fn every_test_item_of_both_games_reaches_the_tool_whole() {
        for game in [Game::Poe1, Game::Poe2] {
            let data = GameData::load(&root().join("renderer/public"), game).unwrap();
            let all = items(game);
            let mut read = 0;
            for (name, item) in &all {
                let (mut a, mut pc) = (with_restore(), Fake::new());
                pc.under_mouse = Some(item.clone());
                assert!(a.copy(ask("woke-craft-item"), false, false, &mut pc));
                let out = run(&mut a, &mut pc, 30);
                let [Out::Item(who, text)] = &out[..] else { panic!("{name}: {out:?}") };
                assert_eq!((who.target.as_str(), text, &pc.clip), ("woke-craft-item", item, &mine()), "{name}");
                let h = super::item(&who.target, text, who.at, (100, 50), true, who.pressed);
                let v: serde_json::Value = serde_json::from_str(&h.words).unwrap();
                assert_eq!((v["payload"]["clipboard"].as_str(), v["payload"]["px"]["x"].as_f64(), h.wake), (Some(item.as_str()), Some(400.), true));
                read += woke_core::parse(&data, text).is_ok() as usize;
            }
            println!("{game:?}: {} items, {read} of them read by the parser", all.len());
            assert!(all.len() > 20 && read * 10 > all.len() * 9);
        }
    }
    #[test]
    fn the_last_item_never_passes_for_the_new_one() {
        for game in [Game::Poe1, Game::Poe2] {
            let all = items(game);
            let (mut a, mut pc) = (with_restore(), Fake::new());
            pc.clip = text(&all[0].1);
            a.copy(ask("woke-map-mods"), false, false, &mut pc);
            let out = run(&mut a, &mut pc, 495);
            assert!(out.is_empty());
            let out = run(&mut a, &mut pc, 10);
            assert!(matches!(&out[..], [Out::NoItem(a)] if a.target == "woke-map-mods"));
            // The same item again under the mouse is one, though.
            pc.clip = text(&all[0].1);
            pc.under_mouse = Some(all[0].1.clone());
            a.copy(ask("woke-map-mods"), false, false, &mut pc);
            assert!(matches!(&run(&mut a, &mut pc, 30)[..], [Out::Item(_, t)] if *t == all[0].1));
        }
    }
    #[test]
    fn a_second_press_starts_the_wait_again_and_both_tools_hear() {
        let (mut a, mut pc) = (with_restore(), Fake::new());
        a.copy(ask("woke-map-mods"), false, false, &mut pc);
        run(&mut a, &mut pc, 400);
        pc.under_mouse = Some(items(Game::Poe2)[0].1.clone());
        pc.lag = ms(200);
        a.copy(ask("woke-craft-item"), true, false, &mut pc);
        a.copy(ask("woke-craft-item"), true, false, &mut pc);
        let out = run(&mut a, &mut pc, 300);
        let who: Vec<&str> = out.iter().map(|o| if let Out::Item(a, _) = o { a.target.as_str() } else { "?" }).collect();
        assert_eq!((who, pc.clip.clone()), (vec!["woke-map-mods", "woke-craft-item"], mine()));
        assert_eq!((pc.copies.len(), &pc.ends[..]), (2, &[(Some(ms(600)), true, true)][..]), "the last press was at the same item, and the keys are put right once");
        // Nothing under the mouse: they are too.
        (pc.under_mouse, pc.ends) = (None, vec![]);
        a.copy(ask("woke-craft-item"), false, true, &mut pc);
        run(&mut a, &mut pc, 510);
        assert_eq!(pc.ends, [(None, false, false)]);
    }
    #[test]
    fn a_press_during_a_copy_that_is_handled_after_it_belongs_to_that_copy() {
        for item in [Some(items(Game::Poe1)[0].1.clone()), Some(items(Game::Poe2)[0].1.clone()), None] {
            let (mut a, mut pc) = (with_restore(), Fake::new());
            (pc.under_mouse, pc.lag) = (item.clone(), ms(140));
            a.copy(ask("woke-craft-item"), false, false, &mut pc);
            let end = if item.is_some() { 140 } else { 500 };
            assert_eq!(run(&mut a, &mut pc, end + 20).len(), 1);
            // 100 ms after the first, and only heard of now.
            let late = ms(end + 20 - 100);
            assert_eq!(a.too_late(&ask("woke-craft-item"), late, pc.now()), Some(vec![]), "answered already");
            let other = a.too_late(&ask("woke-map-mods"), late, pc.now()).unwrap();
            assert!(match &other[..] { [Out::Item(a, t)] => a.target == "woke-map-mods" && Some(t) == item.as_ref(), [Out::NoItem(a)] => a.target == "woke-map-mods" && item.is_none(), _ => false });
            assert_eq!(a.too_late(&ask("woke-map-mods"), late, pc.now()), Some(vec![]), "once each");
            // In time after it, before it began, or so long into it that the mouse may be elsewhere: a copy of its own.
            for late in [0, 10, 30, end + 30] { assert_eq!(a.too_late(&ask("woke-craft-item"), ms(late), pc.now()), None, "{late}") }
            if item.is_none() { assert_eq!(a.too_late(&ask("woke-craft-item"), ms(200), pc.now()), None) }
        }
    }
    #[test]
    fn a_second_press_handled_late_during_the_copy_is_no_second_ctrl_c() {
        let (mut a, mut pc) = (with_restore(), Fake::new());
        pc.lag = ms(900);
        a.copy(ask("woke-loot-filter"), false, false, &mut pc);
        // Pressed 100 ms after the first, handled at 200.
        run(&mut a, &mut pc, 200);
        a.press_late = ms(100);
        assert!(a.copy(ask("woke-loot-filter"), false, false, &mut pc) && pc.copies.len() == 1);
        // Pressed right now, the mouse may be on another item.
        assert!(a.copy(ask("woke-loot-filter"), false, false, &mut pc) && pc.copies.len() == 2);
    }
    #[test]
    fn a_press_after_the_game_wrote_the_item_copies_anew_however_late_all_is_handled() {
        let (mut a, mut pc) = (with_restore(), Fake::new());
        (pc.under_mouse, pc.lag) = (Some(items(Game::Poe1)[0].1.clone()), ms(100));
        a.copy(ask("woke-craft-item"), false, false, &mut pc);
        // Written 20 ms after the key, and handled at 100.
        a.written(pc.now() + ms(20));
        assert_eq!(run(&mut a, &mut pc, 110).len(), 1);
        assert_eq!(a.too_late(&ask("woke-craft-item"), ms(50), pc.now()), None, "60 ms after the first");
    }
    #[test]
    fn a_stall_of_the_pc_isnt_the_games_time() {
        for game in [Game::Poe1, Game::Poe2] {
            let item = items(game)[0].1.clone();
            let (mut a, mut pc) = (with_restore(), Fake::new());
            pc.lag = ms(900);
            pc.under_mouse = Some(item.clone());
            a.copy(ask("woke-loot-filter"), false, false, &mut pc);
            assert!(run(&mut a, &mut pc, 100).is_empty());
            // Nobody gets a turn for 700 ms, the game no more than this app.
            pc.t += ms(700);
            let out = run(&mut a, &mut pc, 200);
            assert!(matches!(&out[..], [Out::Item(_, t)] if *t == item), "{out:?}");
            assert_eq!(pc.clip, mine());
        }
    }
    #[test]
    fn an_item_that_comes_after_the_wait_is_still_used_and_the_clipboard_put_back() {
        let item = items(Game::Poe1)[0].1.clone();
        let late = |then: &dyn Fn(&mut GameActions, &mut Fake)| {
            let (mut a, mut pc) = (with_restore(), Fake::new());
            (pc.lag, pc.under_mouse) = (ms(800), Some(item.clone()));
            a.copy(ask("woke-loot-filter"), false, false, &mut pc);
            assert!(matches!(&run(&mut a, &mut pc, 600)[..], [Out::NoItem(_)]));
            then(&mut a, &mut pc);
            let out = run(&mut a, &mut pc, 1100);
            assert_eq!((pc.copies.len(), a.wait()), (1, None));
            (out.iter().filter(|o| matches!(o, Out::Item(..))).count(), pc.clip)
        };
        assert_eq!(late(&|_, _| ()), (1, mine()));
        assert_eq!(late(&|a, pc| a.key(0x12, true, false, pc.t)), (1, mine()), "Alt by itself");
        assert_eq!(late(&|a, pc| a.key(0x57, true, false, pc.t)), (0, mine()), "the player went on");
        assert_eq!(late(&|_, pc| pc.front = Front::Other), (0, mine()));
        // The player's own Ctrl + C: what is there is theirs.
        assert_eq!(late(&|a, pc| { a.key(0xA2, true, false, pc.t); a.key(b'C' as u16, true, false, pc.t) }), (0, text(&item)));
        assert_eq!(late(&|a, pc| a.key(b'C' as u16, true, false, pc.t)), (0, mine()), "C by itself opens the character");
        // Something else came, from another program.
        assert_eq!(late(&|_, pc| { pc.later.clear(); pc.put_other(text("theirs")) }), (0, text("theirs")));
        assert_eq!(late(&|_, pc| pc.put_other(text("theirs"))), (1, text("theirs")), "and stays when the item comes after it");
        // An item copied in another program, a trade site say, is none of ours.
        assert_eq!(late(&|_, pc| { pc.later.clear(); pc.front = Front::Other; pc.put_other(text(&item)) }), (0, text(&item)));
        // Escape: nobody wants it any more.
        assert_eq!(late(&|a, _| assert!(a.escaped())), (0, mine()));
        // Much later it's nobody's, and all this holds nothing.
        let (mut a, mut pc) = (with_restore(), Fake::new());
        a.copy(ask("woke-loot-filter"), false, false, &mut pc);
        run(&mut a, &mut pc, 1700);
        assert_eq!(a.wait(), None);
        pc.put(text(&item));
        assert!(a.tick(&mut pc).is_empty() && pc.clip == text(&item));
    }
    #[test]
    fn of_two_copies_the_newest_answer_counts_and_none_stays_on_the_clipboard() {
        let (one, two) = (items(Game::Poe1)[0].1.clone(), items(Game::Poe1)[1].1.clone());
        let got = |out: Vec<Out>| out.into_iter().filter_map(|o| if let Out::Item(_, t) = o { Some(t) } else { None }).collect::<Vec<_>>();
        // Pressed again while the first is on its way, and on another item after it was given up.
        for (lag, again, two_items) in [(300, 200, false), (700, 650, true)] {
            let (mut a, mut pc) = (with_restore(), Fake::new());
            (pc.lag, pc.under_mouse) = (ms(lag), Some(one.clone()));
            a.copy(ask("woke-price-check"), false, false, &mut pc);
            let mut out = run(&mut a, &mut pc, again);
            a.copy(ask("woke-price-check"), false, false, &mut pc);
            out.extend(run(&mut a, &mut pc, lag - again + 20));
            if two_items { pc.under_mouse = Some(two.clone()) }
            out.extend(run(&mut a, &mut pc, 1500));
            assert_eq!((got(out), pc.clip.clone(), a.wait()), (if two_items { vec![one.clone(), two.clone()] } else { vec![one.clone()] }, mine(), None));
        }
    }
    #[test]
    fn what_the_player_or_another_program_copies_meanwhile_stays() {
        let item = items(Game::Poe2)[0].1.clone();
        let (mut a, mut pc) = (with_restore(), Fake::new());
        a.copy(ask("woke-price-check"), false, false, &mut pc);
        run(&mut a, &mut pc, 200);
        pc.put_other(text("theirs"));
        assert!(matches!(&run(&mut a, &mut pc, 400)[..], [Out::NoItem(_)]));
        assert_eq!(pc.clip, text("theirs"));
        // The player's own Ctrl + C during ours.
        let (mut a, mut pc) = (with_restore(), Fake::new());
        a.copy(ask("woke-price-check"), false, false, &mut pc);
        run(&mut a, &mut pc, 300);
        a.key(0x11, true, false, pc.t);
        a.key(b'C' as u16, true, false, pc.t);
        run(&mut a, &mut pc, 10);
        pc.put(text(&item));
        assert!(run(&mut a, &mut pc, 1500).iter().all(|o| !matches!(o, Out::Item(..))) && pc.clip == text(&item));
        // One held by another program right as it came.
        let (mut a, mut pc) = (with_restore(), Fake::new());
        (pc.lag, pc.under_mouse) = (ms(480), Some(item.clone()));
        a.copy(ask("woke-price-check"), false, false, &mut pc);
        run(&mut a, &mut pc, 475);
        pc.locked = true;
        assert!(run(&mut a, &mut pc, 100).is_empty());
        pc.locked = false;
        assert!(matches!(&run(&mut a, &mut pc, 100)[..], [Out::Item(..)]) && pc.clip == mine());
    }
    #[test]
    fn a_line_after_an_item_that_didnt_come_still_puts_the_clipboard_back() {
        let (mut a, mut pc) = (with_restore(), Fake::new());
        (pc.lag, pc.under_mouse) = (ms(700), Some(items(Game::Poe1)[0].1.clone()));
        a.copy(ask("woke-price-check"), false, false, &mut pc);
        run(&mut a, &mut pc, 600);
        pc.lag = ms(10);
        a.pressed(chat("/hideout"), &mut pc);
        run(&mut a, &mut pc, 1500);
        assert_eq!((pc.pasted.clone(), pc.clip.clone()), (vec![text("/hideout")], mine()));
    }
    #[test]
    fn a_hotkey_with_c_or_x_in_it_is_no_copy_of_the_players() {
        for vk in *b"CX" {
            let (mut a, mut pc) = (with_restore(), Fake::new());
            pc.under_mouse = Some(items(Game::Poe1)[0].1.clone());
            assert!(!a.repeats("Ctrl + Shift + C", vk as u16, 1000, 1000));
            a.copy(ask("woke-price-check"), true, false, &mut pc);
            // The keyboard's word on that same press comes after the hotkey.
            a.key(0x11, true, false, pc.t);
            for down in [true, true, false] { a.key(vk as u16, down, false, pc.t) }
            assert!(matches!(&run(&mut a, &mut pc, 100)[..], [Out::Item(..)]) && pc.clip == mine());
        }
    }
    #[test]
    fn a_key_let_go_of_leaves_another_one_held() {
        let (mut a, mut pc) = (with_restore(), Fake::new());
        (pc.lag, pc.under_mouse) = (ms(800), Some(items(Game::Poe1)[0].1.clone()));
        a.repeats("Ctrl + D", b'D' as u16, 1000, 1000);
        a.copy(ask("woke-price-check"), true, false, &mut pc);
        run(&mut a, &mut pc, 600);
        a.key(0x11, false, false, pc.t);
        a.key(b'D' as u16, true, false, pc.t);
        assert!(run(&mut a, &mut pc, 300).iter().any(|o| matches!(o, Out::Item(..))));
    }
    #[test]
    fn what_the_player_copies_after_a_line_stays_there() {
        let item = items(Game::Poe2)[0].1.clone();
        let (mut a, mut pc) = (with_restore(), Fake::new());
        a.copy(ask("woke-price-check"), false, false, &mut pc);
        run(&mut a, &mut pc, 850);
        a.pressed(chat("/hideout"), &mut pc);
        run(&mut a, &mut pc, 50);
        a.key(0x11, true, false, pc.t);
        a.key(b'C' as u16, true, false, pc.t);
        pc.put(text(&item));
        run(&mut a, &mut pc, 1500);
        assert_eq!((pc.pasted.len(), pc.clip.clone()), (1, text(&item)));
    }
    #[test]
    fn a_clipboard_held_as_it_goes_back_doesnt_lose_the_second_answer() {
        let (one, two) = (items(Game::Poe1)[0].1.clone(), items(Game::Poe1)[1].1.clone());
        let (mut a, mut pc) = (with_restore(), Fake::new());
        (pc.lag, pc.under_mouse) = (ms(300), Some(one));
        a.copy(ask("woke-price-check"), false, false, &mut pc);
        run(&mut a, &mut pc, 200);
        a.copy(ask("woke-price-check"), false, false, &mut pc);
        run(&mut a, &mut pc, 95);
        pc.no_write = 3;
        run(&mut a, &mut pc, 50);
        pc.under_mouse = Some(two.clone());
        let out = run(&mut a, &mut pc, 1500);
        assert!(out.iter().any(|o| matches!(o, Out::Item(_, t) if *t == two)), "{out:?}");
        assert_eq!((pc.clip.clone(), a.wait()), (mine(), None));
    }
    #[test]
    fn a_line_right_after_an_item_that_didnt_come_waits_a_moment_for_it() {
        let (mut a, mut pc) = (with_restore(), Fake::new());
        (pc.lag, pc.under_mouse) = (ms(700), Some(items(Game::Poe1)[0].1.clone()));
        a.copy(ask("woke-price-check"), false, false, &mut pc);
        run(&mut a, &mut pc, 550);
        pc.lag = ms(10);
        a.pressed(chat("/hideout"), &mut pc);
        assert!(pc.sent.is_empty());
        run(&mut a, &mut pc, 1500);
        assert_eq!((pc.pasted.clone(), pc.clip.clone()), (vec![text("/hideout")], mine()));
    }
    #[test]
    fn an_item_and_a_line_at_once_never_swap_texts() {
        let item = items(Game::Poe1)[0].1.clone();
        // The line right after the item's key: it waits, and pastes itself.
        let (mut a, mut pc) = (with_restore(), Fake::new());
        (pc.under_mouse, pc.lag) = (Some(item.clone()), ms(60));
        a.copy(ask("search-similar"), false, false, &mut pc);
        a.pressed(What::Stash("maps".into()), &mut pc);
        assert!(pc.sent.is_empty());
        let out = run(&mut a, &mut pc, 500);
        assert!(matches!(&out[..], [Out::Item(..)]));
        assert_eq!((pc.pasted.clone(), pc.clip.clone()), (vec![text("maps")], mine()));
        // The item's key right after the line: the player's own text still comes back.
        pc.pasted.clear();
        a.pressed(chat("ty"), &mut pc);
        run(&mut a, &mut pc, 20);
        a.copy(ask("woke-craft-item"), false, false, &mut pc);
        let out = run(&mut a, &mut pc, 200);
        assert!(matches!(&out[..], [Out::Item(_, t)] if *t == item));
        assert_eq!((pc.pasted.clone(), pc.clip.clone(), a.wait()), (vec![text("ty")], mine(), None));
        // And with nothing under the mouse.
        pc.under_mouse = None;
        run(&mut a, &mut pc, 300);
        a.pressed(chat("ty"), &mut pc);
        a.copy(ask("woke-craft-item"), false, false, &mut pc);
        assert!(matches!(&run(&mut a, &mut pc, 600)[..], [Out::NoItem(_)]));
        assert_eq!((pc.clip, pc.pasted.len()), (mine(), 2));
    }

    // ---- held keys ----

    #[test]
    fn a_held_key_acts_once() {
        let mut a = GameActions::default();
        let press = |a: &mut GameActions, at: u32| !a.repeats("F5", 0x74, at, at);
        // No key was heard going up yet: today's 80 ms, which lets the first repeat through.
        assert!(press(&mut a, 1000) && press(&mut a, 1500) && !press(&mut a, 1533));
        a.let_go(0x57, 1600);
        assert!(press(&mut a, 5000));
        // Our own let-go of it is no release.
        a.key(0x74, false, true, ms(5001));
        assert!(!press(&mut a, 5500) && !press(&mut a, 5533) && !press(&mut a, 5566));
        // Let go and pressed again, as quick as a hand can.
        a.let_go(0x74, 5600);
        assert!(press(&mut a, 5700));
        // Another key's release isn't this one's.
        a.let_go(0x57, 5800);
        assert!(!press(&mut a, 6200));
        // Unseen while the game was away; and never deaf for longer than a second.
        a.keys_unseen();
        assert!(press(&mut a, 6400));
        a.let_go(0x57, 6500);
        assert!(press(&mut a, 7600));
    }
    #[test]
    fn a_hotkey_with_no_end_since_is_a_repeat_from_the_first_press_on() {
        let mut a = GameActions::default();
        // As the app does before each hotkey; what comes back from another program starts anew.
        let press = |a: &mut GameActions, at: u32| { a.hears(); !a.repeats("Ctrl + D", b'D' as u16, at, at) };
        for from in [1000, 20_000] {
            assert!(press(&mut a, from));
            // Our own end of it, then Windows' first repeat, a hotkey again in spite of MOD_NOREPEAT, and the next ones.
            a.key(b'D' as u16, false, true, ms(from as u64 + 1));
            assert!(!press(&mut a, from + 500) && !press(&mut a, from + 533));
            // The player's end, and a second press as quick as a hand can.
            a.let_go(b'D' as u16, from + 560);
            assert!(press(&mut a, from + 660));
            a.let_go(b'D' as u16, from + 700);
            a.keys_unseen();
        }
    }
    #[test]
    fn an_end_taken_in_before_its_press_counts_and_so_does_a_second_press_handled_late() {
        let mut a = GameActions::default();
        let press = |a: &mut GameActions, at: u32| { a.hears(); !a.repeats("F5", 0x74, at, at) };
        // Down and up in one tick: the end is taken in first.
        a.let_go(0x74, 1000);
        assert!(press(&mut a, 1000) && press(&mut a, 1300));
        // The end of the key by itself, from before, says nothing of this press.
        a.let_go(0x74, 1340);
        a.let_go(0x74, 5000);
        assert!(press(&mut a, 5050) && !press(&mut a, 5550));
        // Quicker than any repeat, and let go in between.
        a.let_go(0x74, 5600);
        assert!(press(&mut a, 5640));
        // Handled late, with the key still down: Windows' first repeat counts from there.
        a.let_go(0x74, 5700);
        assert!(!a.repeats("F5", 0x74, 8000, 9500) && a.repeats("F5", 0x74, 10_000, 10_000));
        a.let_go(0x74, 10_100);
        // As Windows' clock starts anew.
        a.let_go(0x74, u32::MAX - 100);
        assert!(press(&mut a, u32::MAX - 50) && !press(&mut a, 450));
        // The end wasn't taken: a hotkey is a new press then, and nobody hears of ends.
        assert!(press(&mut a, 90_000));
        a.not_let_go(0x74);
        assert!(press(&mut a, 90_400));
    }

    // ---- which keys, in each game ----

    #[test]
    fn each_games_keys_go_where_the_table_says() {
        use woke_settings::{Action, Book, Settings};
        let targets = |game| {
            let mut s = Settings::new(game, Book::of(game).default.clone());
            // Every tool there, with every key set.
            for (i, t) in Book::of(game).tools.iter().enumerate() {
                if s.widget(&t.kind).is_null() { s.value["widgets"].as_array_mut().unwrap().push(serde_json::json!({ "wmId": 900 + i, "wmType": t.kind })) }
                let w = s.widget_mut(&t.kind).unwrap();
                for k in &t.keys { w[&k.prop] = "Alt + F9".into() }
            }
            s.reader = true;
            s.value["woke"]["off"] = serde_json::json!([]);
            let mut out: Vec<String> = s.shortcuts().into_iter().filter_map(|k| match k.action {
                Action::CopyItem { target, .. } => Some(format!("item {target}")),
                Action::TriggerEvent { target, .. } => { let h = action(&target, false); assert!(h.words.contains(&target)); Some(format!("action {}", target.split(':').next().unwrap())) }
                _ => None,
            }).collect();
            out.sort();
            out.dedup();
            out
        };
        let (one, two) = (targets(woke_settings::Game::Poe1), targets(woke_settings::Game::Poe2));
        println!("PoE 1: {one:?}\nPoE 2: {two:?}");
        for t in ["item price-check", "item woke-map-mods", "item woke-craft-item"] { assert!(one.iter().any(|x| x == t) && two.iter().any(|x| x == t), "{t}") }
        // Both of its keys go to the page by name: the Listed one isn't the window's own.
        assert!(one.contains(&"action woke-net-worth".into()) && two.contains(&"action woke-net-worth".into()));
        assert!(two.iter().any(|t| t.contains("runeshape")) && !one.iter().any(|t| t.contains("runeshape")));
    }
    #[test]
    fn the_apps_own_checks_never_come_back_to_it_through_the_page() {
        for t in ["price-check", "woke-loot-filter"] {
            let h = item(t, "Item Class: Maps\n", (1, 1), (0, 0), true, Instant::now());
            assert!(!h.wake && !h.words.contains(t) && h.words.contains("\"focusOverlay\":false"));
        }
        assert!(!action(woke_settings::keys::HIDE_ALL, false).wake && action("woke-trade:3:step", false).wake);
    }
    #[test]
    fn hands_wait_for_someone_to_take_them() {
        assert!(!hand(action("a", false)));
        let (tell, heard) = std::sync::mpsc::channel();
        on_hand(move |h| { let _ = tell.send(h); });
        assert!(hand(action("b", false)) && heard.recv().unwrap() == action("b", false));
    }

    #[test]
    fn a_page_at_rest_wakes_for_an_item_or_a_key_and_for_nothing_else() {
        let wakes = [item("woke-craft-item", "x", (0, 0), (0, 0), true, Instant::now()), action("woke-trade:3:step", false)];
        let not = [item("price-check", "x", (0, 0), (0, 0), true, Instant::now()), action(woke_settings::keys::HIDE_ALL, false), chat_dropped(&Lost { what: chat("hi"), asks: vec![], busy: false, held: false }, "a:1")];
        let all = |h: &Hand| [Page::None, Page::Starting, Page::Resting, Page::Up].map(|p| give(h.wake, p));
        for h in &wakes { assert_eq!(all(h), [Give::KeepAndStart, Give::Keep, Give::WakeAndSay, Give::Say]) }
        for h in &not { assert_eq!(all(h), [Give::Drop, Give::Drop, Give::Say, Give::Say]) }
    }
    #[test]
    fn what_waits_for_the_page_comes_in_order_once() {
        let (mut w, t) = (Waiting::default(), Instant::now());
        for k in ["a", "b", "a"] { w.keep(k.into(), t) }
        assert!(w.any(t));
        assert_eq!(w.take(t), ["a", "b", "a"]);
        assert!(!w.any(t) && w.take(t).is_empty());
    }
    #[test]
    fn only_the_last_few_presses_wait() {
        let (mut w, t) = (Waiting::default(), Instant::now());
        for i in 0..KEPT_MOST + 3 { w.keep(i.to_string(), t) }
        assert_eq!(w.take(t), (3..KEPT_MOST + 3).map(|i| i.to_string()).collect::<Vec<_>>());
    }
    #[test]
    fn an_old_press_is_forgotten_and_a_page_that_never_comes_keeps_nothing() {
        let (mut w, t) = (Waiting::default(), Instant::now());
        w.keep("old".into(), t);
        let later = t + KEPT_FOR - ms(1);
        assert!(w.any(later));
        w.keep("new".into(), later);
        assert_eq!(w.take(t + KEPT_FOR), ["new"]);
        for i in 0..50 { w.keep(i.to_string(), t + KEPT_FOR * i) }
        assert_eq!(w.0.len(), 1);
        assert!(!w.any(t + KEPT_FOR * 60) && w.take(t + KEPT_FOR * 60).is_empty());
    }
}
