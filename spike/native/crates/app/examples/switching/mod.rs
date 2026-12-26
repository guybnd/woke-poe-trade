//! Back and forth between the game and another program, for examples/acts.rs: does the overlay ever stay over the other
//! one, or a hotkey of ours stay on there or off in the game? Looked at from outside, never by the app's own word: what
//! Windows shows of the overlay, whether clicks go through it, and whether this program can have the hotkeys. Also with
//! the app deaf to Windows' word on who is in front (`rig events`), so that it has only its own looks.
use super::*;

/// From the last switch to all being right, at most. A look is every 220 ms, and one more after 15.
const BOUND: u128 = 500;
/// Then it is watched for this long: it has to stay right.
const STAYS: u128 = 450;
const ENOUGH: Duration = Duration::from_secs(4);
/// The windows and keys a program of its own would have while it is in front.
const KEYS: [(&str, HOT_KEY_MODIFIERS, u16); 8] = [
    ("Ctrl + D", MOD_CONTROL, b'D' as u16), ("Shift + Space", MOD_SHIFT, 0x20), ("Alt + I", MOD_ALT, b'I' as u16), ("Alt + Q", MOD_ALT, b'Q' as u16), ("F5", HOT_KEY_MODIFIERS(0), 0x74),
    ("D", HOT_KEY_MODIFIERS(0), b'D' as u16), ("Escape", HOT_KEY_MODIFIERS(0), 0x1B), ("Shift + Escape", MOD_SHIFT, 0x1B),
];
const PROBE: i32 = 0x3A00;
/// Nobody has it: this program could.
fn free(i: usize) -> bool {
    let (_, m, vk) = KEYS[i];
    let got = unsafe { RegisterHotKey(None, PROBE + i as i32, m | MOD_NOREPEAT, vk as u32) }.is_ok();
    if got { unsafe { let _ = UnregisterHotKey(None, PROBE + i as i32); } }
    got
}
fn taken() -> Vec<usize> { (0..KEYS.len()).filter(|i| !free(*i)).collect() }
fn names(l: &[usize]) -> String { l.iter().map(|i| KEYS[*i].0).collect::<Vec<_>>().join(", ") }

/// The overlay's window, if it is on screen.
fn window_of(pid: u32) -> Option<HWND> {
    struct Look { pid: u32, found: isize }
    unsafe extern "system" fn one(h: HWND, l: LPARAM) -> BOOL {
        let look = unsafe { &mut *(l.0 as *mut Look) };
        let mut r = RECT::default();
        unsafe { if owner(h) == look.pid && IsWindowVisible(h).as_bool() && !cloaked(h) && GetWindowRect(h, &mut r).is_ok() && r.right - r.left >= screen().0 { look.found = h.0 as isize } }
        true.into()
    }
    let mut look = Look { pid, found: 0 };
    unsafe { let _ = EnumWindows(Some(one), LPARAM(&mut look as *mut _ as isize)); }
    (look.found != 0).then_some(HWND(look.found as *mut _))
}
fn through(h: HWND) -> bool { (unsafe { GetWindowLongPtrW(h, GWL_EXSTYLE) }) & WS_EX_TRANSPARENT.0 as isize != 0 }

/// The same each run, so that a fault comes again.
struct Dice(u64);
impl Dice {
    fn upto(&mut self, n: u64) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 % n }
}

#[derive(Clone, Copy, PartialEq)]
enum From { Nothing, Open, Check, Kept, Typing }
impl From {
    fn name(self) -> &'static str { match self { From::Nothing => "only the dock drawn", From::Open => "the overlay open", From::Check => "a check open", From::Kept => "a check without the keyboard", From::Typing => "typing in a box of the dock" } }
    /// The game in front, and that on it. False: it didn't come.
    fn set(self, t: &mut Try) -> bool {
        t.fresh();
        t.tell("areas on");
        match self {
            From::Nothing => { wait(200); t.playing() }
            From::Open => { combo(&[VK_SHIFT, VK_SPACE]); wait(500); t.ours() }
            From::Check => { combo(&[VK_CONTROL, letter('D')]); wait(700); t.ours() }
            From::Kept => { t.tell("refuse on"); combo(&[VK_CONTROL, letter('D')]); wait(700); t.playing() && window_of(t.pid).is_some_and(|w| !through(w)) }
            From::Typing => { go(BOX); click(); wait(500); t.ours() }
        }
    }
}

/// What is wrong right now. `kept`: a check that lies there without the keyboard may still have the clicks, if the way
/// out and back was too short for anybody to see. `has`: the hotkeys the app has as the game is played.
fn wrong(t: &Try, kept: bool, has: &[usize], keys: bool) -> Vec<String> {
    let mut out = vec![];
    let over = window_of(t.pid);
    if t.playing() {
        match over { None => out.push("the overlay isn't there".into()), Some(w) if !kept && !through(w) => out.push("the overlay keeps the clicks".into()), _ => {} }
        // Not as the app takes them: asking takes each for a moment.
        if keys && out.is_empty() { let free: Vec<usize> = has.iter().copied().filter(|i| free(*i)).collect(); if !free.is_empty() { out.push(format!("off: {}", names(&free))) } }
    } else {
        if over.is_some() { out.push("the overlay lies over it".into()) }
        let on = taken();
        if !on.is_empty() { out.push(format!("still ours: {}", names(&on))) }
    }
    out
}
/// How many ms after `from` it was right, and stayed so. Else what is still wrong.
fn right_after(t: &Try, kept: bool, has: &[usize], from: Instant) -> Result<u128, (u128, String)> {
    let mut last: Option<(u128, String)> = None;
    loop {
        let at = from.elapsed().as_millis();
        let w = wrong(t, kept, has, at >= 280);
        if !w.is_empty() { last = Some((from.elapsed().as_millis(), w.join("; "))) }
        let since = last.as_ref().map_or(0, |l| l.0);
        if w.is_empty() && at > since + STAYS && at > 700 { return Ok(since) }
        if from.elapsed() > ENOUGH { return Err(last.unwrap_or((at, "it changes all the time".into()))) }
        wait(if at < 100 { 5 } else { 20 });
    }
}
#[derive(Default)]
struct Tally { rounds: u32, switches: u32, game: Vec<u128>, other: Vec<u128>, bad: Vec<String>, unset: u32, astray: u32 }
impl Tally {
    fn add(&mut self, there: bool, what: String, r: Result<u128, (u128, String)>) {
        match r {
            Ok(ms) => { if there { self.game.push(ms) } else { self.other.push(ms) } if ms > BOUND { self.bad.push(format!("{what}: right only after {ms} ms")) } }
            Err((ms, why)) => self.bad.push(format!("{what}: STAYS WRONG, {ms} ms later {why}")),
        }
    }
    fn words(&self) -> String {
        let of = |l: &[u128]| { let mut l = l.to_vec(); l.sort_unstable(); if l.is_empty() { "none".to_string() } else { format!("{} times, half within {} ms, the worst {} ms", l.len(), l[l.len() / 2], l[l.len() - 1]) } };
        format!("{} switches in {} rounds; back in the game right {}; in the other program right {}; {} wrong{}{}", self.switches, self.rounds, of(&self.game), of(&self.other), self.bad.len(),
            if self.bad.is_empty() { String::new() } else { format!(": {}", self.bad.iter().take(4).cloned().collect::<Vec<_>>().join(" | ")) }, if self.unset > 0 { format!("; {} rounds never began", self.unset) } else { String::new() })
    }
}
/// To the front, by a second and third ask if Windows says no.
fn bring(h: HWND) -> bool {
    for _ in 0..3 { to_front(h); for _ in 0..10 { if front() == h { return true } wait(2) } }
    false
}

/// Wine: a mouse moved by SendInput isn't there for GetCursorPos.
fn astray() -> bool {
    let mut p = POINT::default();
    let read = unsafe { windows::Win32::UI::WindowsAndMessaging::GetCursorPos(&mut p) };
    read.is_ok() && (p.x - BOX.0).abs().max((p.y - BOX.1).abs()) > 5
}
/// `events`: what the app hears of Windows' word on who is in front.
pub fn many(t: &mut Try, other: HWND, item: &std::path::Path, events: &str, rounds: u32) {
    let words = match events { "all" => "with Windows' word on each", "half" => "with half of Windows' words lost", _ => "with none of Windows' words" };
    *ITEM.lock().unwrap() = std::fs::read_to_string(item).unwrap();
    t.fresh();
    t.tell("areas on");
    wait(400);
    let has = taken();
    t.say("in the game the app has its hotkeys, and none that are the game's", has.len() >= 4 && !has.iter().any(|i| *i > 4), names(&has));
    t.tell(&format!("events {events}"));
    let mut dice = Dice(0x9E37_79B9_7F4A_7C15 ^ events.len() as u64);
    for from in [From::Nothing, From::Open, From::Check, From::Kept, From::Typing] {
        let mut n = Tally::default();
        for round in 0..rounds {
            if !from.set(t) { n.unset += 1; n.astray += u32::from(from == From::Typing && astray()); t.tell("refuse off"); continue }
            let slow = dice.upto(3) == 0;
            // An odd number of them ends in the other program.
            let k = if slow { 1 + dice.upto(3) } else { 3 + dice.upto(6) } as u32;
            let (mut gaps, mut last) = (vec![], Instant::now());
            for i in 0..k {
                if i > 0 { let g = if slow { 700 + dice.upto(600) } else { 10 + dice.upto(91) }; gaps.push(g); wait(g) }
                last = Instant::now();
                if !bring(if i % 2 == 0 { other } else { t.game }) { gaps.push(9999) }
            }
            (n.rounds, n.switches) = (n.rounds + 1, n.switches + k);
            let ends = if k % 2 == 1 { other } else { t.game };
            if front() != ends { n.bad.push(format!("round {round}: the end isn't in front, but {}", who())); t.tell("refuse off"); continue }
            let what = format!("round {round}, gaps {gaps:?}, ends in the {}", if ends == other { "other program" } else { "game" });
            let r = right_after(t, from == From::Kept, &has, last);
            n.add(ends == t.game, what.clone(), r);
            if ends == other {
                // What is typed there is its own.
                if round % 3 == 0 { OTHER.lock().unwrap().clear(); combo(&[letter('D')]); wait(60); let o = OTHER.lock().unwrap().clone(); if !has_line(&o, "+D") || !has_line(&o, "-D") { n.bad.push(format!("{what}: its D came as {o:?}")) } }
                let last = Instant::now();
                bring(t.game);
                n.switches += 1;
                let r = right_after(t, from == From::Kept, &has, last);
                n.add(true, format!("{what}, and back"), r);
            }
            t.tell("refuse off");
            // The hotkeys do what they are for.
            if round % 3 == 1 {
                combo(&[VK_CONTROL, letter('D')]);
                let at = Instant::now();
                while !t.ours() && at.elapsed() < Duration::from_secs(2) { wait(10) }
                let up = t.ours();
                wait(200);
                combo(&[VK_ESCAPE]);
                wait(400);
                if !up || !t.playing() { n.bad.push(format!("{what}: the check key after it: opened {up}, then in front {}", who())) }
            }
            // One left open there would spoil the next.
            if from == From::Kept && window_of(t.pid).is_some_and(|w| !through(w)) { combo(&[VK_ESCAPE]); wait(300) }
        }
        let what = format!("{words}, from {}", from.name());
        // The app then finds the mouse off the box and lets go of the keyboard, as it should.
        if n.bad.is_empty() && n.rounds * 4 < rounds * 3 && n.astray == n.unset { println!("UNPROVEN {what}: Windows says the mouse is elsewhere than the test put it: {}", n.words()) }
        else { t.say(&what, n.bad.is_empty() && n.rounds * 4 >= rounds * 3, n.words()) }
    }
    t.tell("events all");
    t.tell("refuse off");
    t.fresh();
    t.stuck("all that switching");
    ITEM.lock().unwrap().clear();
}
fn has_line(l: &[String], what: &str) -> bool { l.iter().any(|s| s == what) }

/// What the many switches don't meet: a snipping tool, a key somebody holds, a game that is minimised, hangs or starts again.
pub fn odd(t: &mut Try, other: HWND, item: &std::path::Path) {
    let (sw, sh) = screen();
    *ITEM.lock().unwrap() = std::fs::read_to_string(item).unwrap();
    t.fresh();
    t.tell("areas on");
    wait(400);
    let has = taken();
    let tool = snipper();
    bring(t.game);
    wait(300);
    for events in ["all", "none"] {
        let words = if events == "all" { "with Windows' word on it" } else { "with none of Windows' words" };
        let show = |t: &mut Try, what: &str, bound: u128, r: Result<u128, (u128, String)>| match r {
            Ok(ms) => t.say(&format!("{words}: {what}"), ms <= bound, format!("right after {ms} ms, at most {bound}, in front {}", who())),
            Err((ms, why)) => t.say(&format!("{words}: {what}"), false, format!("STAYS WRONG, {ms} ms later {why}, in front {}", who())),
        };
        let fresh = |t: &mut Try| { t.tell("events all"); t.fresh(); t.tell("areas on"); wait(300); t.tell(&format!("events {events}")); };

        // The overlay waits a moment for the tool, 300 ms with another program in front.
        fresh(t);
        t.tell("snip");
        let at = Instant::now();
        bring(other);
        let r = right_after(t, false, &has, at);
        show(t, "the keys for a screen snip, then another program", 300 + BOUND, r);
        fresh(t);
        t.tell("snip");
        bring(other);
        wait(if events == "all" { 100 } else { 250 });
        let at = Instant::now();
        bring(t.game);
        let r = right_after(t, false, &has, at);
        show(t, "the same, and back in the game while the overlay waits for the tool", 300 + BOUND, r);
        // Its word on the way there comes, and the one on the way back is lost.
        if events == "none" {
            fresh(t);
            t.tell("snip");
            t.tell("events all");
            bring(other);
            wait(60);
            t.tell_now("events none");
            wait(60);
            let at = Instant::now();
            bring(t.game);
            let r = right_after(t, false, &has, at);
            show(t, "the same, with only the way back untold", 300 + BOUND, r);
        }

        // A tool that is there: the overlay lies under its picture without a gap, and all is right once it ends.
        if let Some((_, tool)) = &tool {
            for ends in ["the game", "another program"] {
                fresh(t);
                t.tell("snip");
                bring(*tool);
                let (at, mut gone, mut looks, mut on) = (Instant::now(), 0, 0, vec![]);
                while at.elapsed() < Duration::from_millis(2500) { looks += 1; if window_of(t.pid).is_none() { gone += 1 } if looks % 60 == 59 { on.extend(taken()) } wait(5) }
                let there = front() == *tool;
                t.say(&format!("{words}: a snipping tool in front for 2.5 s: the overlay stays for the picture, and no hotkey of ours"), there && gone == 0 && on.is_empty(), format!("tool in front {there}, the overlay gone in {gone} of {looks} looks, still ours: {}", names(&on)));
                let at = Instant::now();
                unsafe { let _ = ShowWindowAsync(*tool, SW_HIDE); }
                bring(if ends == "the game" { t.game } else { other });
                let r = right_after(t, false, &has, at);
                show(t, &format!("the snipping tool ends, and {ends} comes to the front"), 300 + BOUND, r);
                unsafe { let _ = ShowWindowAsync(*tool, SW_SHOWNA); }
                wait(100);
            }
        } else { t.say(&format!("{words}: a stand-in for a snipping tool"), false, "it didn't start") }

        // Another program lets go of its own hotkey a moment late.
        fresh(t);
        bring(other);
        wait(700);
        let (_, m, vk) = KEYS[0];
        let held = unsafe { RegisterHotKey(None, PROBE, m, vk as u32) }.is_ok();
        bring(t.game);
        wait(400);
        unsafe { let _ = UnregisterHotKey(None, PROBE); }
        let at = Instant::now();
        // Not asked for until it had the time to: asking takes it for a moment.
        wait(1500);
        let on = !free(0);
        // As the one it is, and once.
        let opens = |t: &mut Try| { said(); combo(&[VK_CONTROL, letter('D')]); wait(900); let (up, n) = (t.ours(), said().iter().filter(|l| l.contains("hotkey Ctrl + D") && !l.contains("free")).count()); combo(&[VK_ESCAPE]); wait(400); up && n == 1 && t.playing() };
        let on = on && opens(t);
        t.say(&format!("{words}: {} held by another program for 0.4 s as the game comes back works after that", KEYS[0].0), held && on, format!("held {held}, ours {on} after {} ms", at.elapsed().as_millis()));
        // The same, with the keys held down all along: they were pressed for the other program, and do nothing here.
        fresh(t);
        bring(other);
        wait(700);
        let held = unsafe { RegisterHotKey(None, PROBE, m, vk as u32) }.is_ok();
        bring(t.game);
        wait(400);
        keys(&[(VK_CONTROL, true), (letter('D'), true)]);
        wait(100);
        unsafe { let _ = UnregisterHotKey(None, PROBE); }
        said();
        // As a keyboard does while it's held.
        for _ in 0..50 { keys(&[(letter('D'), true)]); wait(30) }
        let quiet = t.playing() && !has_part(&said(), "hotkey Ctrl + D") && free(0);
        keys(&[(letter('D'), false), (VK_CONTROL, false)]);
        // The next try may be 4 s off by now.
        wait(4600);
        let on = !free(0) && opens(t);
        t.say(&format!("{words}: {} freed while it is held down does nothing for that press, and works from the next", KEYS[0].0), held && quiet && on, format!("held {held}, nothing happened {quiet}, ours after it {on}"));
        bring(other);
        wait(600);
        fresh(t);

        // Minimised with nothing else up, and with another program there.
        for alone in [false, true] {
            fresh(t);
            unsafe { let _ = ShowWindow(other, if alone { SW_HIDE } else { SW_SHOWNA }); }
            wait(200);
            bring(t.game);
            wait(500);
            let at = Instant::now();
            unsafe { let _ = PostMessageW(Some(t.game), WM_SYSCOMMAND, WPARAM(SC_MINIMIZE as usize), LPARAM(0)); }
            wait(200);
            let away = !t.playing();
            println!("minimised {}, in front {}", unsafe { IsIconic(t.game) }.as_bool(), who());
            let r = right_after(t, false, &has, at);
            let what = if alone { "the game minimised, with no other program up" } else { "the game minimised" };
            if away { show(t, what, BOUND, r) } else { println!("UNPROVEN {words}: {what}: it stays in front") }
            let at = Instant::now();
            unsafe { let _ = ShowWindowAsync(t.game, SW_RESTORE); }
            wait(60);
            bring(t.game);
            let r = right_after(t, false, &has, at);
            show(t, &format!("{what}, and restored"), BOUND + 100, r);
        }
        unsafe { let _ = ShowWindow(other, SW_SHOWNA); }

        // It doesn't answer for a while: left meanwhile, and come back to.
        fresh(t);
        let _ = unsafe { PostMessageW(Some(t.game), HANG, WPARAM(3000), LPARAM(0)) };
        wait(300);
        // Asking takes as long as the game does, in Wine: it counts from when that program has the front.
        let went = bring(other);
        let r = right_after(t, false, &has, Instant::now());
        if went { show(t, "a game that hangs, left for another program", BOUND, r) } else { println!("UNPROVEN {words}: a game that hangs can't be left here") }
        wait(3200);
        let _ = unsafe { PostMessageW(Some(t.game), HANG, WPARAM(2500), LPARAM(0)) };
        wait(100);
        bring(t.game);
        wait(2600);
        let at = Instant::now();
        if !t.playing() { bring(t.game); }
        let r = right_after(t, false, &has, at);
        show(t, "a game that hangs as it is gone back to, once it answers", BOUND, r);

        // Closed, and started again.
        for how in ["in front", "behind another program"] {
            fresh(t);
            // Then the app hears nothing of its end either.
            if events == "none" { t.tell("events nothing") }
            if how != "in front" { bring(other); wait(700) }
            let old = t.game;
            let at = Instant::now();
            unsafe { let _ = PostMessageW(Some(old), WM_CLOSE, WPARAM(0), LPARAM(0)); }
            wait(60);
            let gone = !unsafe { IsWindow(Some(old)) }.as_bool();
            let r = right_after(t, false, &has, at);
            show(t, &format!("the game closed {how}: nothing of ours stays"), BOUND, if gone { r } else { Err((60, "it isn't closed".into())) });
            // As a game does: its window is in front before it has its name.
            t.game = window("starting", (0, 0, sw, sh), true);
            bring(t.game);
            wait(600);
            let title: Vec<u16> = title().encode_utf16().chain([0]).collect();
            let at = Instant::now();
            unsafe { let _ = SetWindowTextW(t.game, PCWSTR(title.as_ptr())); }
            let r = right_after(t, false, &has, at);
            // It is looked for every 2 s.
            show(t, &format!("closed {how} and started again"), 2000 + BOUND, r);
        }
    }
    t.tell("events all");
    t.fresh();
    t.stuck("all that");
    ITEM.lock().unwrap().clear();
}
fn has_part(l: &[String], what: &str) -> bool { l.iter().any(|s| s.contains(what)) }
/// A program with a snipping tool's name, and its window: a copy of this one.
fn snipper() -> Option<(Kill, HWND)> {
    let file = std::path::absolute(std::env::var_os("WOKE_NATIVE_KEPT")?).ok()?.join("ShareX.exe");
    std::fs::copy(std::env::current_exe().ok()?, &file).ok()?;
    let mut tool = Kill(Command::new(&file).arg("--snipper").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().ok()?);
    let mut first = String::new();
    BufReader::new(tool.0.stdout.take()?).read_line(&mut first).ok()?;
    let h = first.trim().strip_prefix("window ")?.parse::<isize>().ok()?;
    Some((tool, HWND(h as *mut _)))
}
/// What that copy does, till this one ends.
pub fn as_snipper() {
    let (w, h) = screen();
    println!("window {}", window("a snip", (0, 0, w, h), false).0 as isize);
    for _ in std::io::stdin().lines() {}
}
/// The stand-in's.
fn title() -> String {
    let mut a = std::env::args().skip(1).skip_while(|a| a.starts_with("--"));
    a.next().unwrap()
}
