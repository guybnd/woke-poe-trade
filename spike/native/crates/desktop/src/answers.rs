//! A hung overlay never costs the player a click or a key. The keys, the mouse and who is in front
//! are another thread's affair than the overlay's drawing, and that one may be stuck. So:
//!
//! - Nothing brings the overlay to the front, gives it the mouse or turns the hotkeys off before its
//!   thread has answered ([`Opening`]). Until then the game keeps all of it. An answer that comes
//!   late opens nothing: the player has long gone on.
//! - One that hangs while it has the mouse is found out ([`Beat`]), and lets go by itself.
//!
//! No Windows in here, and no clock: `crates/app/src/platform.rs` brings both.
use std::time::Duration;

const fn ms(n: u64) -> Duration { Duration::from_millis(n) }
/// An overlay that opens this long after its key would come over a game the player is back in. The
/// slowest window there is, a tool's page on its first showing, was up in 480 ms.
pub const LATE: Duration = ms(700);
/// Hung from here on: twice as long as anything the overlay does in one go.
pub const HUNG: Duration = ms(1000);
/// So many looks see it hang, too. After the PC slept only the clock has gone on.
const LOOKS: u32 = 4;

/// From here on an answer is late: a player who does something else by then plays on.
const SLOW: Duration = ms(250);
/// What the player pressed since the key that asked for something, in Windows' ticks. An overlay that comes late and
/// takes the keyboard then would swallow the keys of a fight, or the next item's.
#[derive(Debug, Default)]
pub struct PlaysOn { last: Option<u32>, down: Vec<u16> }
impl PlaysOn {
    /// A key of the player's. One held repeats, which is no press.
    pub fn key(&mut self, vk: u16, down: bool, at: u32) {
        if !down { return self.down.retain(|k| *k != vk) }
        if !self.down.contains(&vk) { self.down.push(vk); self.last = Some(at) }
    }
    /// One of the app's own, of which the keyboard tells no press. Held on it repeats as a plain key, once what is beside it is up.
    pub fn hotkey(&mut self, vk: u16, at: u32) { if !self.down.contains(&vk) { self.down.push(vk) } self.last = Some(at) }
    /// Keys go up unheard from here on.
    pub fn unheard(&mut self) { self.down.clear() }
    /// The overlay comes `after` it was asked for, by the key at `asked`: it stays without the keyboard.
    pub fn since(&self, asked: u32, after: Duration) -> bool { after > SLOW && self.last.is_some_and(|at| at.wrapping_sub(asked) as i32 > 0) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Asked { since: Duration, /** From the menu by the clock, which any program can be behind. */ anywhere: bool }
/// Whether the overlay may open: asked with a number, and the newest one counts.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Opening { n: u32, waits: Option<Asked>, /** The newest one won't open any more. */ over: bool, /** When the game last got everything back, and how often. */ let_go: (Duration, u32), /** When the newest one was asked for, by a key of the player's in the game. */ key: Option<Duration> }
impl Opening {
    pub const fn new() -> Opening { Opening { n: 0, waits: None, over: false, let_go: (Duration::ZERO, 0), key: None } }
    /// `again`: a new press, which takes the place of one still waiting. Else that one goes on.
    pub fn ask(&mut self, again: bool, anywhere: bool, now: Duration) -> u32 {
        if self.waits.is_some() && !again { return self.n }
        *self = Opening { n: self.n.wrapping_add(1).max(1), waits: Some(Asked { since: now, anywhere }), over: false, let_go: self.let_go, key: (again && !anywhere).then_some(now) };
        self.n
    }
    /// The overlay's thread has answered. Some: it opens now; true: over any program.
    pub fn answered(&mut self, n: u32, now: Duration) -> Option<bool> {
        if n != self.n || self.is_late(now) { return None }
        self.waits.take().map(|a| a.anywhere)
    }
    pub fn waits(&self) -> bool { self.waits.is_some() }
    fn is_late(&self, now: Duration) -> bool { self.waits.is_some_and(|a| now.saturating_sub(a.since) >= LATE) }
    /// True, once: no answer came in time.
    pub fn late(&mut self, now: Duration) -> bool { self.is_late(now) && self.let_go(now) }
    /// The player went to another program. True: one was waiting, and is over.
    pub fn left(&mut self) -> bool { !self.waits.is_some_and(|a| a.anywhere) && self.end() }
    /// The game has closed. What came with the newest one is over too, though it had opened already.
    pub fn end(&mut self) -> bool { self.over = true; self.waits.take().is_some() }
    /// The overlay's thread has nothing to show for what came with this number. True: that one was still on its way,
    /// and is over. A newer one goes on.
    pub fn called_off(&mut self, n: u32) -> bool { n == self.n && self.waits() && self.end() }
    /// The game gets everything back, by the rescue key or by itself. All the overlay's thread asks for before it
    /// has heard of that is for a time that's over, also what it is only now done with.
    pub fn let_go(&mut self, now: Duration) -> bool { self.let_go = (now, self.let_go.1 + 1); self.end() }
    /// How often it was let go.
    pub fn times(&self) -> u32 { self.let_go.1 }
    /// Some: the newest one is by a key pressed in the game, and wanted for so long still.
    pub fn pressed(&self, now: Duration) -> Option<Duration> {
        self.key.filter(|_| !self.over).and_then(|since| LATE.checked_sub(now.saturating_sub(since))).filter(|left| !left.is_zero())
    }
    /// Whether what came with this number is still to be shown.
    pub fn wanted(&self, n: u32, now: Duration) -> bool { n == self.n && !self.over && !self.is_late(now) }
    /// The same of what came without one, at `came`.
    pub fn fresh(&self, came: Duration, now: Duration) -> bool { now.saturating_sub(came) < LATE && (self.let_go.1 == 0 || came > self.let_go.0) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look { Rest, /** Its thread is to say something back. */ Ask, /** It hangs. Said again each second. */ Hung }
/// Asks the overlay's thread now and then whether it is there, only while it keeps clicks or keys from the game.
#[derive(Debug, Default)]
pub struct Beat { since: Option<Duration>, looks: u32, told: bool }
impl Beat {
    pub const fn new() -> Beat { Beat { since: None, looks: 0, told: false } }
    /// A few times a second. `takes`: the overlay has the mouse or the keyboard.
    pub fn look(&mut self, takes: bool, now: Duration) -> Look {
        if !takes { *self = Beat::new(); return Look::Rest }
        let Some(since) = self.since else { self.since = Some(now); return Look::Ask };
        self.looks += 1;
        if self.looks < LOOKS || now.saturating_sub(since) < HUNG { return Look::Rest }
        // Windows may have refused the game its front: then once more.
        (self.told, self.since, self.looks) = (true, Some(now), 0);
        Look::Hung
    }
    pub fn answered(&mut self) { *self = Beat::new() }
    /// Found hung, and not a word since.
    pub fn hangs(&self) -> bool { self.told }
}

/// A program that doesn't hand over what was copied in it. Its text is given up after a while, so that
/// a line can be typed all the same.
#[derive(Debug, Default)]
pub struct Deaf { who: isize, since: Duration, last: Duration }
impl Deaf {
    pub const fn new() -> Deaf { Deaf { who: 0, since: Duration::ZERO, last: Duration::ZERO } }
    /// `who` didn't answer. True: long enough not to wait for it. Asked again only after a while, it has its time anew.
    pub fn silent(&mut self, who: isize, now: Duration) -> bool {
        if self.who != who || now.saturating_sub(self.last) > ms(1000) { *self = Deaf { who, since: now, last: now } }
        self.last = now;
        now.saturating_sub(self.since) >= ms(250)
    }
    pub fn answered(&mut self) { *self = Deaf::new() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_opening_is_called_off_by_its_own_number_only() {
        let mut o = Opening::new();
        let first = o.ask(true, false, ms(1000));
        assert!(o.called_off(first) && !o.waits() && !o.wanted(first, ms(1001)));
        assert!(o.answered(first, ms(1002)).is_none() && o.pressed(ms(1002)).is_none(), "it doesn't open after that");
        assert!(!o.called_off(first), "once");
        // A second key right after: the word for the first one is no word on it.
        let first = o.ask(true, false, ms(2000));
        let second = o.ask(true, false, ms(2005));
        assert!(!o.called_off(first) && o.waits() && o.answered(second, ms(2010)) == Some(false));
        // Open already: that is shut the ordinary way, and what came with it stays wanted.
        assert!(!o.called_off(second) && o.wanted(second, ms(2011)));
        // None has a number of 0.
        o.ask(true, false, ms(3000));
        assert!(!o.called_off(0) && o.waits());
    }

    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Front { Game, Overlay, Other }
    enum Told { Item(&'static str, u32), Beat, LetGo(u32) }
    /// The input thread as `platform.rs` has it, and an overlay thread that hangs until `hung`.
    struct Pc { now: Duration, hung: Duration, front: Front, open: bool, opening: Opening, asks: Vec<u32>, beat: Beat, looked: Duration, queue: Vec<Told>, shown: Vec<&'static str>, notes: usize, typed: Vec<&'static str>, let_go: usize, /** The next item's own work takes so many ms. */ long: u64, heard: u32, asks_later: Vec<(Duration, u32)> }
    impl Pc {
        fn new() -> Pc { Pc { now: ms(10_000), hung: ms(0), front: Front::Game, open: false, opening: Opening::new(), asks: vec![], beat: Beat::new(), looked: ms(0), queue: vec![], shown: vec![], notes: 0, typed: vec![], let_go: 0, long: 0, heard: 0, asks_later: vec![] } }
        fn hang(&mut self, n: u64) { self.hung = self.now + ms(n) }
        fn keys_work(&self) -> bool { self.front == Front::Game }
        fn check(&mut self, item: &'static str) {
            assert!(self.keys_work(), "the check key is the game's hotkey");
            let n = self.opening.ask(true, false, self.now);
            self.asks.push(n);
            self.queue.push(Told::Item(item, n));
            self.go(0);
        }
        fn overlay(&mut self) { let n = self.opening.ask(true, false, self.now); self.asks.push(n); self.go(0) }
        fn chat(&mut self, line: &'static str) { if self.keys_work() { self.typed.push(line) } }
        fn rescue(&mut self) { self.released(); self.back() }
        fn released(&mut self) { self.opening.let_go(self.now); self.queue.push(Told::LetGo(self.opening.times())) }
        fn back(&mut self) { if self.front == Front::Overlay { self.front = Front::Game } self.open = false }
        fn elsewhere(&mut self) { self.front = Front::Other; self.open = false; self.opening.left(); }
        /// Time goes by, in steps of 10 ms.
        fn go(&mut self, n: u64) {
            for _ in 0..=n / 10 {
                if self.now >= self.hung {
                    for n in std::mem::take(&mut self.asks) { if self.opening.answered(n, self.now).is_some() { (self.open, self.front) = (true, Front::Overlay) } }
                    // What an item's own work ended with: it asks for the overlay once more, with what it had heard by then.
                    self.asks_later.retain(|a| a.0 > self.now || { if a.1 == self.opening.times() && !self.open { self.asks.push(self.opening.ask(false, false, self.now)) } false });
                    // One after the other: a long one keeps all that follows waiting.
                    while self.now >= self.hung && !self.queue.is_empty() {
                        match self.queue.remove(0) {
                            Told::Item(i, n) => if self.opening.wanted(n, self.now) {
                                self.shown.push(i);
                                self.hung = self.now + ms(std::mem::take(&mut self.long));
                                self.asks_later.push((self.hung, self.heard));
                            },
                            Told::Beat => self.beat.answered(),
                            Told::LetGo(n) => { self.heard = n; if !self.open { self.shown.clear() } }
                        }
                    }
                }
                if self.opening.late(self.now) { self.notes += 1; self.queue.push(Told::LetGo(self.opening.times())) }
                if self.now - self.looked >= ms(220) {
                    self.looked = self.now;
                    match self.beat.look(self.open, self.now) { Look::Ask => self.queue.push(Told::Beat), Look::Hung => { self.let_go += 1; self.released(); self.back() } Look::Rest => {} }
                }
                if n > 0 { self.now += ms(10) }
            }
        }
    }

    #[test]
    fn late_over_a_player_who_plays_on_it_stays_without_the_keyboard() {
        let mut p = PlaysOn::default();
        // Alt, then the item's key, which only comes as a hotkey. Nothing since: late or not, it has the keyboard.
        p.key(0x12, true, 940);
        p.hotkey(b'F' as u16, 1000);
        // Held for longer than what is beside it.
        p.key(b'F' as u16, true, 1100);
        assert!(!p.since(1000, ms(130)) && !p.since(1000, ms(500)));
        // Held on it repeats.
        p.key(0x12, true, 1200);
        assert!(!p.since(1000, ms(500)));
        // Let go and down again for the next item: only a late one stays without.
        p.key(0x12, false, 1300);
        p.key(0x12, true, 1450);
        assert!(p.since(1000, ms(500)) && !p.since(1000, ms(200)));
        // That next item's own.
        p.key(b'F' as u16, false, 1460);
        p.hotkey(b'F' as u16, 1500);
        assert!(p.since(1000, ms(600)) && !p.since(1500, ms(600)));
        // A skill, and over the end of Windows' clock.
        p.unheard();
        p.hotkey(b'F' as u16, u32::MAX - 50);
        p.key(b'Q' as u16, true, 100);
        assert!(p.since(u32::MAX - 50, ms(400)));
    }
    #[test]
    fn one_that_answers_opens_at_once() {
        let mut pc = Pc::new();
        pc.check("ring");
        assert!(pc.open && pc.front == Front::Overlay && pc.shown == ["ring"]);
        pc.go(60_000);
        assert!(pc.open && pc.let_go == 0 && pc.notes == 0);
    }
    #[test]
    fn a_check_key_on_a_hung_overlay_leaves_the_game_all_it_has() {
        let mut pc = Pc::new();
        pc.hang(5000);
        pc.check("ring");
        pc.go(300);
        assert_eq!((pc.front, pc.open), (Front::Game, false));
        pc.chat("/hideout");
        pc.go(1000);
        pc.chat("ty");
        assert_eq!(pc.typed, ["/hideout", "ty"]);
        pc.go(6000);
        assert!(!pc.open && pc.shown.is_empty() && pc.notes == 1, "nothing old comes up, and it is told once");
        pc.check("belt");
        assert!(pc.open && pc.shown == ["belt"], "the next press works again");
    }
    #[test]
    fn a_second_check_takes_the_place_of_the_first() {
        let mut pc = Pc::new();
        pc.hang(900);
        pc.check("ring");
        pc.go(500);
        pc.check("belt");
        pc.go(300);
        assert!(!pc.open);
        pc.go(300);
        assert!(pc.open && pc.shown == ["belt"] && pc.notes == 0);
    }
    #[test]
    fn a_hang_while_it_is_open_ends_by_itself() {
        for n in [1500, 5000, 60_000] {
            let mut pc = Pc::new();
            pc.overlay();
            assert!(pc.open);
            pc.hang(n);
            pc.go(1500);
            assert!(pc.front == Front::Game && pc.let_go == 1 && pc.keys_work());
            pc.chat("ty");
            pc.go(n);
            assert!(!pc.open && pc.let_go == 1 && pc.typed == ["ty"]);
            pc.overlay();
            pc.go(3000);
            assert!(pc.open && pc.let_go == 1);
        }
    }
    /// It answered, opened, and hangs on the item itself: what it does at last is for a time that's over.
    #[test]
    fn an_item_that_hangs_the_overlay_opens_nothing_when_it_is_done() {
        for rescue in [false, true] {
            let mut pc = Pc::new();
            pc.long = 5000;
            pc.check("ring");
            assert!(pc.open);
            pc.go(300);
            if rescue { pc.rescue() }
            pc.go(1500);
            assert!(pc.keys_work() && !pc.open);
            pc.chat("ty");
            for _ in 0..600 { pc.go(10); assert!(!pc.open && pc.keys_work()) }
            assert!(pc.shown.is_empty() && pc.typed == ["ty"]);
            pc.check("belt");
            pc.go(3000);
            assert!(pc.open && pc.shown == ["belt"]);
        }
    }
    #[test]
    fn an_item_still_waiting_as_the_game_got_everything_back_is_dropped() {
        let mut o = Opening::new();
        let n = o.ask(true, false, ms(1000));
        assert!(o.answered(n, ms(1010)).is_some() && o.wanted(n, ms(3000)), "a step that takes long keeps what it opened for");
        o.let_go(ms(3000));
        assert!(!o.wanted(n, ms(6000)));
        // What came without a number, a quick check or a key of a tool's.
        assert!(!o.fresh(ms(2900), ms(3100)) && o.fresh(ms(3050), ms(3100)) && !o.fresh(ms(3050), ms(3750)));
        assert!(Opening::new().fresh(ms(0), ms(100)));
    }
    #[test]
    fn only_a_key_pressed_just_now_is_a_press_of_the_player() {
        let mut o = Opening::new();
        assert_eq!(o.pressed(ms(0)), None);
        let n = o.ask(true, false, ms(1000));
        assert!(o.answered(n, ms(1100)).is_some());
        assert_eq!((o.pressed(ms(1100)), o.pressed(ms(1699)), o.pressed(ms(1700)), o.pressed(ms(9000))), (Some(ms(600)), Some(ms(1)), None, None));
        o.let_go(ms(1200));
        assert_eq!(o.pressed(ms(1300)), None, "the rescue key");
        o.ask(true, false, ms(2000));
        o.left();
        assert_eq!(o.pressed(ms(2010)), None, "the player went elsewhere");
        // A page or a note of its own asks, or the menu by the clock.
        o.ask(false, false, ms(3000));
        assert_eq!(o.pressed(ms(3010)), None);
        o.ask(true, true, ms(4000));
        assert_eq!(o.pressed(ms(4010)), None);
        // One of its own while a key's is on its way goes with that.
        o.ask(true, false, ms(5000));
        o.ask(false, false, ms(5100));
        assert_eq!(o.pressed(ms(5200)), Some(ms(500)));
    }
    #[test]
    fn a_long_step_is_no_hang() {
        let mut pc = Pc::new();
        pc.overlay();
        for _ in 0..20 { pc.hang(900); pc.go(1200); }
        assert!(pc.open && pc.let_go == 0);
    }
    #[test]
    fn the_rescue_key_and_then_keys_and_a_check() {
        let mut pc = Pc::new();
        pc.overlay();
        pc.hang(5000);
        pc.go(200);
        pc.rescue();
        pc.chat("one");
        pc.check("ring");
        pc.go(600);
        pc.chat("two");
        pc.go(6000);
        pc.chat("three");
        assert!(pc.typed == ["one", "two", "three"] && !pc.open && pc.shown.is_empty() && pc.let_go == 0);
    }
    #[test]
    fn the_rescue_key_ends_an_opening_too() {
        let mut pc = Pc::new();
        pc.hang(300);
        pc.check("ring");
        pc.rescue();
        pc.go(1000);
        assert!(!pc.open && pc.shown.is_empty() && pc.notes == 0);
    }
    #[test]
    fn an_answer_after_the_player_left_opens_nothing_over_the_other_program() {
        let mut pc = Pc::new();
        pc.hang(300);
        pc.check("ring");
        pc.elsewhere();
        pc.go(2000);
        assert!(!pc.open && pc.front == Front::Other && pc.shown.is_empty());
        // From the menu by the clock another program is in front all along.
        let n = pc.opening.ask(true, true, pc.now);
        assert!(!pc.opening.left() && pc.opening.answered(n, pc.now) == Some(true));
    }
    #[test]
    fn the_mouse_on_a_card_asks_once_and_its_time_runs_on() {
        let mut o = Opening::new();
        let n = o.ask(false, false, ms(0));
        assert_eq!(o.ask(false, false, ms(600)), n);
        assert!(!o.late(ms(699)) && o.late(ms(700)) && !o.late(ms(800)));
        assert!(o.answered(n, ms(900)).is_none() && !o.wanted(n, ms(900)));
    }
    #[test]
    fn a_pc_that_slept_is_no_hang() {
        let mut b = Beat::new();
        assert_eq!(b.look(true, ms(0)), Look::Ask);
        assert_eq!(b.look(true, ms(3_600_000)), Look::Rest);
        b.answered();
        assert_eq!(b.look(true, ms(3_600_220)), Look::Ask);
        // The game didn't get its front: it is said again.
        let mut again = Beat::new();
        let said: Vec<u64> = (0..15).map(|n| n * 220).filter(|t| again.look(true, ms(*t)) == Look::Hung).collect();
        assert_eq!(said, [1100, 2200]);
        // Nobody asks while nothing is taken.
        assert_eq!(b.look(false, ms(3_600_440)), Look::Rest);
        assert!(!b.hangs());
    }
    #[test]
    fn what_a_silent_program_copied_is_given_up_after_a_while() {
        let mut d = Deaf::new();
        assert!(!d.silent(7, ms(1000)) && !d.silent(7, ms(1200)) && d.silent(7, ms(1250)));
        assert!(!d.silent(8, ms(1300)), "another one gets its own time");
        d.answered();
        assert!(!d.silent(8, ms(5000)) && !d.silent(8, ms(9000)), "slow once, and once more much later");
    }
}
