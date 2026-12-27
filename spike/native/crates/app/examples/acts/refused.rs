//! Windows refuses the overlay the front: it opens over the game all the same, without the keyboard.
use super::*;

/// The stand-in couldn't copy, or the app couldn't write its line, for another program had the clipboard: that is said, and no fault of the app's.
pub fn not_ours(s: &[String], what: &str) -> bool {
    let mut by = std::mem::take(&mut *HELD.lock().unwrap());
    by.extend(s.iter().filter_map(|l| l.split_once("the clipboard is held open by ").map(|l| l.1.to_string())));
    // This app opens it without saying who: only a name of another program clears it.
    let named = by.iter().any(|b| b != "a program that doesn't say" && !b.starts_with("woke") && !b.starts_with("acts"));
    let ours = s.iter().any(|l| l.contains("the clipboard is open in this app"));
    if named && !ours { println!("UNPROVEN {what}: another program had the clipboard open, {by:?}") }
    named && !ours
}
/// The overlay opens, and Windows leaves the front with the game.
pub fn refused(t: &mut Try, other: HWND) {
    fn opened(t: &mut Try) { t.fresh(); t.tell("refuse on"); t.tell("open"); wait(500); }
    t.tell("restore on");
    opened(t);
    let open = is_open(t);
    t.say("refused the front, the overlay is open over the game, which keeps the keyboard", open && overlay_shows(t.pid) && t.playing(), format!("open: {open}, in front {}", who()));
    combo(&[VK_F5]);
    wait(1200);
    let (g, open) = (got(), is_open(t));
    t.say("F5 works there: its line reaches the game once, and the overlay shuts", pastes(&g) == 1 && has(&g, "paste[/hideout]") && !open && t.playing(), format!("open: {open}, game {g:?}"));
    t.stuck("F5 with a refused overlay");
    opened(t);
    got();
    t.tell("stash life");
    wait(1200);
    let (g, open) = (got(), is_open(t));
    t.say("so does a page's stash search", pastes(&g) == 1 && has(&g, "paste[life]") && !open && t.playing(), format!("open: {open}, game {g:?}"));
    opened(t);
    t.tell("refuse off");
    combo(&[VK_SHIFT, VK_SPACE]);
    wait(700);
    let shut = !is_open(t) && t.playing();
    combo(&[VK_SHIFT, VK_SPACE]);
    wait(700);
    t.say("its key shuts it, and the next press gets the front", shut && t.ours(), format!("shut: {shut}, in front {}", who()));
    combo(&[VK_SHIFT, VK_SPACE]);
    wait(700);
    opened(t);
    to_front(other);
    wait(700);
    got();
    OTHER.lock().unwrap().clear();
    combo(&[VK_F5]);
    wait(700);
    let (g, o, shows) = (got(), std::mem::take(&mut *OTHER.lock().unwrap()), overlay_shows(t.pid));
    t.say("then to another program: the overlay is gone and the hotkeys are that program's", g.is_empty() && has(&o, "+F5") && !shows && front() == other, format!("shows: {shows}, game {g:?}, other {o:?}"));
    t.tell("refuse off");
    t.fresh();
    t.stuck("a refused overlay");
}
/// `opens` brings a check up, and Windows may give it the keyboard or not. Whichever it is, the player can do with it what
/// they want, and the game has its keys. How often it had the keyboard, of how many.
pub fn usable(t: &mut Try, other: HWND, what: &str, opens: impl Fn(&mut Try)) -> (usize, usize) {
    let (mut had, mut all) = (0, 0);
    for way in ["Escape", "a click on it", "the check key again", "the overlay's key", "another program"] {
        t.fresh();
        opens(t);
        let (from, mut s) = (Instant::now(), vec![]);
        while from.elapsed() < Duration::from_millis(2000) && !(s.iter().any(|l: &String| l.starts_with("check: copied")) && on_check(&s).is_some()) { s.extend(said()); wait(10) }
        // Whoever is to have the front has it by then.
        wait(400);
        s.extend(said());
        let (at, front, shows) = (on_check(&s), t.ours(), overlay_shows(t.pid));
        all += 1;
        had += front as usize;
        let why: Vec<&String> = s.iter().filter(|l| l.contains("refused") || l.contains("without the keyboard")).collect();
        let up = s.iter().filter(|l| l.starts_with("check: copied")).count() == 1 && at.is_some() && shows && (front || t.playing());
        let has_it = if front { "with the keyboard" } else { "without the keyboard, which the game keeps" };
        t.say(&format!("{what}, for {way}: the check is open, once"), up, format!("{has_it}; {why:?}, in front {}", who()));
        if !up { combo(&RESCUE); back_in(t, 1500); continue }
        got();
        if front {
            combo(&[VK_ESCAPE]);
            let took = back_in(t, 1500);
            wait(300);
            let (g, s) = (got(), state(t));
            t.say(&format!("{what}, it has the keyboard: Escape shuts it, and the game hears nothing of that"), took.is_some() && all_shut(&s) && !has(&g, "+Esc"), format!("{took:?} ms, {s}, game {g:?}"));
            // Its keys may have come up in the overlay.
            t.stuck_but(&format!("{what}, {way}"), &BTreeSet::from([VK_CONTROL.0, letter('D').0, VK_ESCAPE.0]));
            continue
        }
        match way {
            "Escape" => {
                combo(&[letter('K')]);
                wait(200);
                let (g, open) = (got(), is_open(t));
                t.say(&format!("{what}, it has no keyboard: the player's keys are the game's, and it stays"), line(&g) == "K" && open && t.playing(), format!("game {g:?}, open: {open}"));
                // Held for longer than Windows waits with its repeats.
                keys(&[(VK_ESCAPE, true)]);
                wait(500);
                for _ in 0..8 { keys(&[(VK_ESCAPE, true)]); wait(33) }
                keys(&[(VK_ESCAPE, false)]);
                wait(200);
                let (g, s) = (got(), state(t));
                t.say(&format!("{what}, it has no keyboard: Escape shuts it, and the game hears nothing of that, held for long too"), all_shut(&s) && t.playing() && !g.iter().any(|k| k.ends_with("Esc") && !k.starts_with('-')), format!("{s}, game {g:?}"));
                combo(&[VK_ESCAPE]);
                wait(200);
                let g = got();
                t.say(&format!("{what}: the next Escape is the game's again"), line(&g) == "Esc" && t.playing(), format!("game {g:?}"));
            }
            "a click on it" => {
                go(at.unwrap());
                click();
                let from = Instant::now();
                while !(t.ours() && is_open(t)) && from.elapsed() < Duration::from_millis(2500) { wait(50) }
                wait(200);
                let (g, open) = (got(), is_open(t));
                t.say(&format!("{what}, it has no keyboard: a click on it gives it the keyboard"), t.ours() && open && !has(&g, "press"), format!("in front {}, open: {open}, game {g:?}", who()));
                combo(&[VK_ESCAPE]);
                let took = back_in(t, 1500);
                wait(300);
                let (g, s) = (got(), state(t));
                t.say(&format!("{what}: and then Escape shuts it, and the game hears nothing of that"), took.is_some() && all_shut(&s) && !has(&g, "+Esc"), format!("{took:?} ms, {s}, game {g:?}"));
            }
            "the check key again" => {
                said();
                combo(&[VK_CONTROL, letter('D')]);
                wait(900);
                let (g, s) = (got(), said());
                let (copies, checks) = (g.iter().filter(|k| *k == "+C").count(), s.iter().filter(|l| l.starts_with("check: copied")).count());
                let open = is_open(t);
                t.say(&format!("{what}, it has no keyboard: the check key checks the item under the mouse, once"), copies == 1 && checks == 1 && open, format!("{copies} copies, {checks} checks, open: {open}, in front {}", who()));
                combo(&[VK_ESCAPE]);
                back_in(t, 1500);
                wait(300);
                let (g, s) = (got(), state(t));
                t.say(&format!("{what}: and Escape shuts that one, unheard by the game"), all_shut(&s) && t.playing() && !has(&g, "+Esc"), format!("{s}, game {g:?}, in front {}", who()));
            }
            "the overlay's key" => {
                combo(&[VK_SHIFT, VK_SPACE]);
                wait(500);
                let s = state(t);
                t.say(&format!("{what}, it has no keyboard: the overlay's own key shuts it"), all_shut(&s) && t.playing(), format!("{s}, in front {}", who()));
            }
            _ => {
                to_front(other);
                wait(500);
                OTHER.lock().unwrap().clear();
                combo(&[VK_ESCAPE]);
                wait(200);
                let o = std::mem::take(&mut *OTHER.lock().unwrap());
                t.say(&format!("{what}, it has no keyboard, and the player goes to another program: Escape is that program's"), has(&o, "+Esc") && front_is(other) && !overlay_shows(t.pid), format!("it got {o:?}, in front {}", who()));
            }
        }
        // The overlay's own key goes down in the game and may come up elsewhere, as ever.
        t.stuck_but(&format!("{what}, {way}"), &BTreeSet::from([VK_SHIFT.0]));
    }
    t.fresh();
    (had, all)
}
/// The check key where Windows refuses the front.
pub fn refused_check(t: &mut Try, other: HWND, item: &std::path::Path) {
    *ITEM.lock().unwrap() = std::fs::read_to_string(item).unwrap();
    t.tell("refuse on");
    let (had, _) = usable(t, other, "refused the front", |_| combo(&[VK_CONTROL, letter('D')]));
    // Shift may be held from the overlay's key, or to attack in place.
    t.fresh();
    combo(&[VK_CONTROL, letter('D')]);
    wait(900);
    let up = is_open(t);
    got();
    combo(&[VK_SHIFT, VK_ESCAPE]);
    wait(300);
    let (g, s) = (got(), state(t));
    t.say("refused the front: Escape with Shift held shuts it too, unheard by the game", up && all_shut(&s) && t.playing() && !has(&g, "+Esc"), format!("open before: {up}, {s}, game {g:?}"));
    t.stuck("Escape with Shift");
    // A line that waited for the one before is typed over a check that opened since. Its own Escape is the game's.
    t.fresh();
    t.tell_now("chat @Ann one");
    t.tell_now("chat @Ann two");
    wait(90);
    combo(&[VK_CONTROL, letter('D')]);
    wait(1500);
    let (g, s) = (got(), said());
    let shut = state(t);
    let opened = s.iter().any(|l| l.contains("without the keyboard"));
    let last = g.iter().rposition(|k| k.starts_with("paste["));
    t.say("refused the front, and a line that waited is typed: both lines come whole, and the game gets their last Escape", pastes(&g) == 2 && last.is_some_and(|i| has(&g[i..], "+Esc")) && opened && all_shut(&shut), format!("the check opened without the keyboard: {opened}, then {shut}, game {g:?}"));
    t.say("refused the front, no check had the keyboard by itself", had == 0, format!("{had} had it"));
    t.tell("refuse off");
    t.fresh();
    t.stuck("a refused check");
}

/// The same, refused by Windows itself: the program in front, this one, asks it to let no other come there.
/// Windows forgets that at an Alt, a click or a change of who is in front.
pub fn refused_by_windows(t: &mut Try, other: HWND, item: &std::path::Path) {
    let keys_ = |s: &[String], k: &str| s.iter().filter(|l| **l == format!("hotkey {k}")).count();
    let opened = |t: &mut Try| {
        t.fresh();
        let asked = unsafe { LockSetForegroundWindow(LSFW_LOCK) };
        t.tell("open");
        wait(600);
        let s = said();
        let refused = s.iter().any(|l| l.starts_with("Windows refused to change who is in front"));
        if !refused { println!("UNPROVEN Windows didn't refuse here: asked for it {}, in front {}", asked.map_or_else(|e| e.message(), |_| "well".into()), who()) }
        refused
    };
    let unlock = || unsafe { let _ = LockSetForegroundWindow(LSFW_UNLOCK); };
    *ITEM.lock().unwrap() = std::fs::read_to_string(item).unwrap();
    if opened(t) {
        let open = is_open(t);
        t.say("Windows refuses the overlay the front: it is open over the game, which keeps the keyboard", open && overlay_shows(t.pid) && t.playing(), format!("open: {open}, in front {}", who()));
        got();
        combo(&[VK_CONTROL, letter('D')]);
        wait(900);
        let (g, s) = (got(), said());
        t.say("the check key works there: one press, one copy", keys_(&s, "Ctrl + D") == 1 && g.iter().filter(|k| *k == "+C").count() == 1, format!("app {s:?}, game {g:?}"));
        // The check has the keyboard in the overlay by now, which hears the key itself: no "hotkey" line then.
        let was = is_open(t);
        combo(&[VK_SHIFT, VK_SPACE]);
        wait(700);
        let s = said();
        let open = is_open(t);
        t.say("the overlay key shuts it", was && !open && t.playing(), format!("open before: {was}, after: {open}, app {s:?}, in front {}", who()));
        t.stuck("an overlay Windows refused");
        // With nothing opened over it since, the game has the keyboard still: here it's the hotkey itself.
        if opened(t) {
            let was = is_open(t);
            got();
            combo(&[VK_ESCAPE]);
            wait(300);
            let (g, still) = (got(), is_open(t));
            t.say("Escape shuts it, and the game hears nothing of that", was && !has(&g, "+Esc") && !still && t.playing(), format!("open before: {was}, after: {still}, game {g:?}"));
        }
        if opened(t) {
            let was = is_open(t);
            said();
            combo(&[VK_SHIFT, VK_SPACE]);
            wait(700);
            let s = said();
            let open = is_open(t);
            t.say("the overlay key shuts one that never got the keyboard", was && !open && keys_(&s, "Shift + Space") == 1 && t.playing(), format!("open before: {was}, after: {open}, app {s:?}, in front {}", who()));
        }
        if opened(t) {
            unlock();
            to_front(other);
            wait(700);
            got();
            said();
            OTHER.lock().unwrap().clear();
            combo(&[VK_F5]);
            combo(&[VK_CONTROL, letter('D')]);
            wait(700);
            let (g, o, s, shows) = (got(), std::mem::take(&mut *OTHER.lock().unwrap()), said(), overlay_shows(t.pid));
            t.say("then to another program: the overlay is gone and no hotkey works there", front() == other && !shows && g.is_empty() && has(&o, "+F5") && has(&o, "+D") && !s.iter().any(|l| l.starts_with("hotkey ")), format!("shows: {shows}, game {g:?}, other {o:?}, app {s:?}, in front {}", who()));
        }
    }
    unlock();
    ITEM.lock().unwrap().clear();
    t.fresh();
    if is_open(t) { combo(&[VK_SHIFT, VK_SPACE]); wait(700) }
}
