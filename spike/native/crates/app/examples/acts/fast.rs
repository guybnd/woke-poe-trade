//! Escape and the overlay's own key, pressed fast or held.
use super::*;

/// A player quicker than the overlay: each press goes down `every` ms after the last one, and up halfway to the next.
pub fn press_fast(list: &[&[VIRTUAL_KEY]], every: u64) {
    let from = Instant::now();
    // To the ms: a sleep alone may take a tick of Windows' clock.
    let until = |ms: u64| while from.elapsed() < Duration::from_millis(ms) { std::hint::spin_loop() };
    for (n, press) in list.iter().enumerate() {
        until(n as u64 * every);
        keys(&press.iter().map(|k| (*k, true)).collect::<Vec<_>>());
        until(n as u64 * every + every / 2);
        keys(&press.iter().rev().map(|k| (*k, false)).collect::<Vec<_>>());
    }
}
/// Escape and the overlay's own key, 20 to 80 ms from one press to the next: each counts, and one held counts once.
pub fn fast_keys(t: &mut Try, item: &std::path::Path) {
    const OWN: &[VIRTUAL_KEY] = &[VK_SHIFT, VK_SPACE];
    const ESC: &[VIRTUAL_KEY] = &[VK_ESCAPE];
    // How it ends doesn't show two lost presses, nor an own key lost before Escape: the app says how many of those counted.
    const ALL: [(&str, bool, &[&[VIRTUAL_KEY]], bool); 6] = [
        ("Escape, the overlay's key, Escape", true, &[ESC, OWN, ESC], false),
        ("Escape, the overlay's key", true, &[ESC, OWN], true),
        ("the overlay's key four times", false, &[OWN, OWN, OWN, OWN], false),
        ("the overlay's key three times", false, &[OWN, OWN, OWN], true),
        ("the overlay's key, Escape", false, &[OWN, ESC], false),
        ("the overlay's key, Escape, the overlay's key", false, &[OWN, ESC, OWN], true),
    ];
    // The presses of its own key that counted, and those of them that were to open it.
    fn counted(t: &mut Try) -> (usize, usize) {
        said();
        // Its thread may be a moment at something else.
        for _ in 0..3 {
            t.tell("own");
            let n = said().iter().find_map(|l| { let mut n = l.split_once("the own key counted ")?.1.split(' ').map_while(|n| n.parse().ok()); Some((n.next()?, n.next()?)) });
            if let Some(n) = n { return n }
            wait(500);
        }
        println!("the app didn't say how many of its key's presses counted");
        (0, 0)
    }
    // What opens by a key and goes elsewhere to come up again: see `Try::stuck_but`.
    let normal = BTreeSet::from([VK_SHIFT.0, VK_ESCAPE.0]);
    ITEM.lock().unwrap().clear();
    // Windows tells of a hotkey's press as the hotkey only, where Wine tells of the key too.
    for (every, only) in [(20, true), (40, true), (80, true), (40, false)] {
        t.tell(if only { AS_WINDOWS } else { "hotkeys-only off" });
        for (what, opened, list, ends_open) in ALL {
            let (mut fine, mut saw) = (0, vec![]);
            const ROUNDS: usize = 2;
            for _ in 0..ROUNDS {
                t.fresh();
                if opened {
                    combo(OWN);
                    let from = Instant::now();
                    while !t.ours() && from.elapsed() < Duration::from_millis(2000) { wait(10) }
                    wait(300);
                }
                let began = t.ours() == opened;
                let before = counted(t);
                got();
                said();
                press_fast(list, every);
                wait(500);
                let (s, g) = (said(), got());
                let (open, front) = (is_open(t), who());
                let now = counted(t);
                let (own, opens) = (now.0 as i64 - before.0 as i64, now.1 as i64 - before.1 as i64);
                // As it should go: each own key turns it over, and Escape shuts it.
                let (mut up, mut all, mut wants) = (opened, 0, 0);
                for k in list { if *k == OWN { up = !up; all += 1; wants += up as i64 } else { up = false } }
                let right = began && (own, opens) == (all, wants) && open == ends_open && if ends_open { t.ours() } else { t.playing() && !overlay_shows(t.pid) };
                if right { fine += 1 } else {
                    let told: Vec<&String> = s.iter().filter(|l| ["hotkey ", "overlay", "focus "].iter().any(|w| l.contains(w)) && !l.starts_with("overlay where")).collect();
                    saw.push(format!("began right: {began}, {own} of {all} presses of its key counted, {opens} of {wants} to open it, open: {open}, in front {front}, game {g:?}, the app {told:?}"));
                }
                let away = if t.ours() { combo(OWN); let back = back_in(t, 1500); wait(200); back.is_some() } else { true };
                // With the overlay in front still, what the game has of the keys is no word on how it ends.
                let after = if away || t.playing() { t.free_by_now(&normal) } else { Err(format!("its key, pressed once more, didn't bring the game back: in front {}", who())) };
                if let Err(e) = after { if right { fine -= 1 } saw.push(e) }
            }
            t.say(&format!("{every} ms from press to press{}, {what}: it ends {}", if only { "" } else { ", each told by the keyboard too" }, if ends_open { "open, with the keyboard" } else { "shut, with the game in front" }), fine == ROUNDS, format!("{fine} of {ROUNDS}; {}", saw.join("; ")));
        }
    }
    t.tell(AS_WINDOWS);
    // The app's thread was at something else, a slow picture say, and gets both at once; or is told late that the game is in front.
    const TRIES: usize = 6;
    let (mut fine, mut saw) = (0, vec![]);
    for n in 0..TRIES {
        t.fresh();
        combo(OWN);
        let from = Instant::now();
        while !t.ours() && from.elapsed() < Duration::from_millis(2000) { wait(10) }
        wait(300);
        t.tell(["slow-front 0", "slow-front 40"][n % 2]);
        let (began, before) = (t.ours(), counted(t));
        said();
        t.tell_now("hang 400");
        wait(100);
        press_fast(&[ESC, OWN], 60);
        wait(1100);
        let (s, now, open) = (said(), counted(t), is_open(t));
        t.tell("slow-front 0");
        if began && open && t.ours() && (now.0 - before.0, now.1 - before.1) == (1, 1) { fine += 1 } else { saw.push(format!("began open: {began}, counted {before:?} then {now:?}, open: {open}, in front {}, the app {s:?}", who())) }
        if t.ours() { combo(OWN); back_in(t, 1500); wait(200); }
        if let Err(e) = t.free_by_now(&normal) { saw.push(e) }
    }
    t.say("Escape and the overlay's key while its thread is busy for 0.4 s: it ends open, with the keyboard", fine == TRIES, format!("{fine} of {TRIES}; {}", saw.join("; ")));
    // Windows has given the overlay the front, and its thread is at a picture: it gives an Escape then to nobody.
    let (mut fine, mut saw) = (0, vec![]);
    for _ in 0..TRIES {
        t.fresh();
        said();
        t.tell("busy-opening 200");
        press_fast(&[OWN, ESC], 110);
        wait(700);
        t.tell("busy-opening 0");
        let (s, open) = (said(), is_open(t));
        if s.iter().any(|l| l.contains("focus game=false overlay=true")) && !open && t.playing() && !overlay_shows(t.pid) { fine += 1 } else { saw.push(format!("open: {open}, in front {}, the app {s:?}", who())) }
        if t.ours() { combo(OWN); back_in(t, 1500); wait(200); }
        if let Err(e) = t.free_by_now(&normal) { saw.push(e) }
    }
    t.say("the overlay's key and Escape while its thread is busy for 0.2 s: it ends shut, with the game in front", fine == TRIES, format!("{fine} of {TRIES}; {}", saw.join("; ")));
    // Its own key then, which is no hotkey any more either.
    let (mut fine, mut saw) = (0, vec![]);
    for _ in 0..TRIES {
        t.fresh();
        let before = counted(t);
        said();
        t.tell("busy-opening 200");
        press_fast(&[OWN, OWN], 110);
        wait(700);
        t.tell("busy-opening 0");
        let (s, open) = (said(), is_open(t));
        let now = counted(t);
        if (now.0 as i64 - before.0 as i64, now.1 as i64 - before.1 as i64) == (2, 1) && !open && t.playing() && !overlay_shows(t.pid) { fine += 1 } else { saw.push(format!("counted {before:?} then {now:?}, open: {open}, in front {}, the app {s:?}", who())) }
        if t.ours() { combo(OWN); back_in(t, 1500); wait(200); }
        if let Err(e) = t.free_by_now(&normal) { saw.push(e) }
    }
    t.say("the overlay's key twice while its thread is busy for 0.2 s: it ends shut, with the game in front", fine == TRIES, format!("{fine} of {TRIES}; {}", saw.join("; ")));
    // Held for longer than Windows waits with its repeats.
    t.fresh();
    keys(&[(VK_SHIFT, true), (VK_SPACE, true)]);
    wait(500);
    let mut seen = vec![t.ours()];
    for _ in 0..20 { keys(&[(VK_SPACE, true)]); wait(33); seen.push(t.ours()) }
    keys(&[(VK_SPACE, false), (VK_SHIFT, false)]);
    wait(400);
    let open = is_open(t);
    t.say("the overlay's key held for a second opens it, once", seen.iter().all(|s| *s) && t.ours() && open, format!("ours in front at each repeat {seen:?}, then {}", who()));
    // The other way: it shuts at once, and the repeats don't bring it back.
    if !t.ours() { t.fresh(); combo(OWN); wait(700); }
    let began = t.ours();
    keys(&[(VK_SHIFT, true), (VK_SPACE, true)]);
    wait(500);
    let mut seen = vec![t.playing()];
    for _ in 0..20 { keys(&[(VK_SPACE, true)]); wait(33); seen.push(t.playing()) }
    keys(&[(VK_SPACE, false), (VK_SHIFT, false)]);
    wait(400);
    let open = is_open(t);
    t.say("held with the overlay open it shuts it, once", began && seen.iter().all(|s| *s) && t.playing() && !open, format!("open at first: {began}, the game in front at each repeat {seen:?}, then {}", who()));
    if t.ours() { combo(OWN); back_in(t, 1500); wait(200); }
    t.tell(usual());
    t.stuck_but("the overlay's key held", &BTreeSet::from([VK_SHIFT.0, VK_ESCAPE.0, VK_SPACE.0]));
    *ITEM.lock().unwrap() = std::fs::read_to_string(item).unwrap();
    works_again(t, "after all that");
}
