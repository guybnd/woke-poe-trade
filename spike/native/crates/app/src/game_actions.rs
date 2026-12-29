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
mod tests;
