//! The overlay's thread, another program or the game hangs: the game never loses a key or a click to it.
use super::*;

/// The overlay open and its thread stopped, then the rescue key. No key for an item: that is `hung_check`.
pub fn hung_open(t: &mut Try) {
    for (what, hung) in [("the overlay hangs while it is open", true), ("the overlay hangs as the rescue key goes down", false)] {
        t.fresh();
        t.tell("restore on");
        put_text(t.game, "MINE");
        if !by_its_key(t, what) { continue }
        if hung { t.tell("hang 5000") } else { t.tell_now("hang 5000"); wait(30) }
        let ours = t.ours();
        combo(&RESCUE);
        let took = back_in(t, 1500);
        t.say(&format!("{what}: the rescue key gives the game its front back"), ours && took.is_some(), format!("ours before: {ours}, after {took:?} ms, in front {}", who()));
        game_has_all(t, what);
        wait(1000);
        game_has_all(t, &format!("{what}, a second later"));
        quiet_again(t, what, 8000);
        let now = text(t.game);
        t.say(&format!("{what}: the clipboard is put back"), now == "MINE", now);
    }
}
/// The same with the check key pressed twice in the hang: it copies, and may not bring the stuck overlay up.
pub fn hung_check(t: &mut Try, item: &std::path::Path) {
    let what = "the overlay hangs, and the check key after the rescue key";
    t.fresh();
    t.tell("restore on");
    put_text(t.game, "MINE");
    *ITEM.lock().unwrap() = std::fs::read_to_string(item).unwrap();
    if !by_its_key(t, what) { return }
    t.tell("hang 6000");
    combo(&RESCUE);
    let took = back_in(t, 1500);
    t.say(&format!("{what}: the game has the front"), took.is_some(), format!("{took:?} ms, in front {}", who()));
    for n in ["first", "second"] {
        got();
        combo(&[VK_CONTROL, letter('D')]);
        wait(600);
        let g = got();
        t.say(&format!("{what}: the {n} one copies once, and the game keeps the front"), g.iter().filter(|k| *k == "+C").count() == 1 && t.playing(), format!("{g:?}, in front {}", who()));
        game_has_all(t, &format!("{what}, the {n} one"));
    }
    quiet_again(t, what, 9000);
    let now = text(t.game);
    t.say(&format!("{what}: the clipboard is put back"), now == "MINE", now);
    works_again(t, what);
}
/// Nobody presses anything: the app itself sees that its overlay is stuck, and gives the game all back.
pub fn hung_alone(t: &mut Try) {
    let what = "the overlay hangs and nobody presses the rescue key";
    t.fresh();
    t.tell("restore on");
    put_text(t.game, "MINE");
    // As long as the longest step that was measured, with some to spare: that is no hang.
    if !by_its_key(t, "a long step") { return }
    t.tell("hang 700");
    wait(1300);
    let (ours, open) = (t.ours(), is_open(t));
    t.say("a step of 0.7 s is no hang: the overlay stays open and in front", ours && open, format!("open: {open}, in front {}", who()));
    combo(&[VK_SHIFT, VK_SPACE]);
    back_in(t, 1500);
    // Nothing hangs, and Escape shuts it: Shift went down in the game and came up in the overlay here too.
    let control = "the overlay opened by its key and shut with Escape";
    if !by_its_key(t, control) { return }
    combo(&[VK_ESCAPE]);
    let took = back_in(t, 1500);
    wait(300);
    // As a player is quick or slow, it came up in the one or the other.
    let normal = BTreeSet::from([VK_SHIFT.0]);
    t.say(&format!("{control}: the game has the front"), took.is_some(), format!("{took:?} ms, in front {}", who()));
    t.stuck_but(control, &normal);
    if !by_its_key(t, what) { return }
    t.tell_now("hang 6000");
    let took = back_in(t, 3000);
    t.say(&format!("{what}: the game has the front within 2 s"), took.is_some_and(|ms| ms <= 2000), format!("{took:?} ms, in front {}", who()));
    game_has_all(t, what);
    quiet_but(t, what, 9000, Some(&normal));
    // During play, with the mouse on a place of the dock: that comes back by itself, with no key.
    let what = "the overlay hangs with the mouse on the dock";
    t.fresh();
    t.tell("areas on");
    go(TAKES);
    t.tell_now("hang 5000");
    wait(2000);
    got();
    click();
    let g = got();
    t.say(&format!("{what}: after two seconds a click there is the game's"), has(&g, "press") && t.playing(), format!("{g:?}, in front {}", who()));
    go(OFF);
    go(TAKES);
    click();
    let g = got();
    t.say(&format!("{what}: also when the mouse comes back"), has(&g, "press") && t.playing(), format!("{g:?}"));
    go(OFF);
    wait(4500);
    said();
    go(TAKES);
    wait(300);
    click();
    let (g, s) = (got(), said());
    t.say(&format!("{what}: once it answers the place is on screen and works again"), has(&s, "rig click 1") && !has(&g, "press") && overlay_shows(t.pid) && t.playing(), format!("app {s:?}, game {g:?}, on screen: {}", overlay_shows(t.pid)));
    t.tell("areas off");
    t.fresh();
    t.stuck(what);
}
/// It answers the check key, and hangs on the item itself, with the overlay open or about to.
pub fn hung_item(t: &mut Try, item: &std::path::Path) {
    for (what, rescue) in [("the item itself hangs the overlay", false), ("the item itself hangs the overlay, and the rescue key", true)] {
        t.fresh();
        t.tell("restore on");
        put_text(t.game, "MINE");
        *ITEM.lock().unwrap() = std::fs::read_to_string(item).unwrap();
        t.tell("slow 6000");
        combo(&[VK_CONTROL, letter('D')]);
        // Either is right: it hangs on the item before it has said that it's there, or just after.
        let (from, mut opened) = (Instant::now(), false);
        while from.elapsed() < Duration::from_millis(if rescue { 400 } else { 2000 }) { opened |= t.ours(); wait(5) }
        if rescue { combo(&RESCUE); wait(300) }
        t.say(&format!("{what}: the game has the front"), t.playing(), format!("in front {}; the overlay had opened before: {opened}", who()));
        game_has_all(t, what);
        // Else the item never came, and nothing hung.
        said();
        t.tell("state");
        let hangs = !said().iter().any(|l| l.contains("did state: "));
        t.say(&format!("{what}: it hung all the while"), hangs, "");
        quiet_again(t, what, 9000);
        let now = text(t.game);
        t.say(&format!("{what}: the clipboard is put back"), now == "MINE", now);
        works_again(t, what);
    }
}
/// The overlay's thread stops while the game is played. Keys for an item, and the overlay's own.
pub fn hung_play(t: &mut Try, other: HWND, item: &std::path::Path) {
    t.fresh();
    t.tell("restore on");
    put_text(t.game, "MINE");
    *ITEM.lock().unwrap() = std::fs::read_to_string(item).unwrap();
    // A short one: the answer still comes in time. Whether the front does is up to Windows, as the keys are up by then.
    let (had, all) = usable(t, other, "the app is busy for 0.3 s", |t| { t.tell_now("hang 300"); wait(30); combo(&[VK_CONTROL, letter('D')]) });
    println!("NOTE the app is busy for 0.3 s: {had} of {all} checks had the keyboard by themselves");
    put_text(t.game, "MINE");
    // The same with a skill meanwhile: the check comes without the keyboard, and the next keys are the game's too.
    let what = "the app is busy for 0.5 s, and the player plays on";
    t.fresh();
    t.tell_now("hang 500");
    wait(30);
    combo(&[VK_CONTROL, letter('D')]);
    wait(150);
    combo(&[letter('Q')]);
    got();
    let (from, mut s) = (Instant::now(), vec![]);
    while from.elapsed() < Duration::from_millis(1500) && on_check(&s).is_none() { s.extend(said()); wait(10) }
    wait(300);
    combo(&[letter('W')]);
    wait(200);
    let g = got();
    let late = s.iter().chain(&said()).any(|l| l.contains("another key was pressed since"));
    t.say(&format!("{what}: the check is shown, and the game has the keys"), late && overlay_shows(t.pid) && t.playing() && has(&g, "+W"), format!("said late: {late}, in front {}, game {g:?}", who()));
    combo(&[VK_ESCAPE]);
    wait(400);
    let (g, s) = (got(), state(t));
    t.say(&format!("{what}: Escape shuts it, and the game hears nothing of that"), all_shut(&s) && t.playing() && !has(&g, "+Esc"), format!("{s}, game {g:?}"));
    let what = "the app hangs during play";
    put_text(t.game, "MINE");
    t.fresh();
    t.tell("hang 5500");
    for (key, name) in [(&[VK_CONTROL, letter('D')][..], "the check key"), (&[VK_SHIFT, VK_SPACE][..], "the overlay's key"), (&[VK_CONTROL, letter('D')][..], "the check key again")] {
        combo(key);
        wait(300);
        t.say(&format!("{what}: {name} leaves the game its front"), t.playing(), format!("in front {}", who()));
        game_has_all(t, &format!("{what}, after {name}"));
    }
    quiet_again(t, what, 9000);
    let now = text(t.game);
    t.say(&format!("{what}: the clipboard is put back"), now == "MINE", now);
    works_again(t, what);

    let what = "the app hangs, and the player goes to another program after the check key";
    t.fresh();
    t.tell("hang 1500");
    combo(&[VK_CONTROL, letter('D')]);
    wait(100);
    to_front(other);
    let (from, mut left) = (Instant::now(), String::new());
    while from.elapsed() < Duration::from_millis(3000) { if front() != other { left = who() } wait(10) }
    let open = is_open(t);
    t.say(&format!("{what}: it keeps the front, and nothing of ours is over it"), left.is_empty() && !open && !overlay_shows(t.pid), format!("open: {open}, in front meanwhile {left:?}"));
    t.fresh();
    t.stuck(what);
}
/// The game hangs, or a program that copied something: the app's keys are heard all the same.
pub fn hung_others(t: &mut Try, other: HWND, item: &std::path::Path) {
    const AT_ONCE: u64 = 700;
    let hang = |h: HWND, ms: usize| { let _ = unsafe { PostMessageW(Some(h), HANG, WPARAM(ms), LPARAM(0)) }; wait(100) };
    // The app logs a key as it hears it.
    let hears = |key: &str| { let from = Instant::now(); while from.elapsed() < Duration::from_millis(2000) { if said().iter().any(|l| l.contains(&format!("hotkey {key}"))) { return from.elapsed().as_millis() as u64 } wait(5) } u64::MAX };
    /// The same, and all the app says for `ms`.
    fn hears_all(key: &str, ms: u64) -> (u64, Vec<String>) {
        let (from, mut heard, mut all) = (Instant::now(), u64::MAX, vec![]);
        while from.elapsed() < Duration::from_millis(ms) {
            let new = said();
            if heard == u64::MAX && new.iter().any(|l| l.contains(&format!("hotkey {key}"))) { heard = from.elapsed().as_millis() as u64 }
            all.extend(new);
            wait(5);
        }
        (heard, all)
    }
    // A chat line, or some of its keys: none may go out without the line itself on the clipboard.
    let half = |g: &[String]| g.iter().any(|k| k.starts_with("paste[") || ["+Enter", "+V", "+A", "+F", "+Up", "+Esc"].contains(&k.as_str()));
    // Not when it is this app that has it open, waiting for the hung one.
    let told_why = |s: &[String]| s.iter().any(|l| l.starts_with("note: ") && l.contains("Another program is using the clipboard"))
        && s.iter().any(|l| l.contains("the clipboard is held open by ") && !l.ends_with("a program that doesn't say")) && !s.iter().any(|l| l.contains("the clipboard is open in this app"));
    // Its own line waits for the hung one, and it says so.
    let waits_itself = |s: &[String]| s.iter().any(|l| l.starts_with("note: Not sent")) && s.iter().any(|l| l.contains("the clipboard takes long: the program that copied last doesn't answer"));
    *ITEM.lock().unwrap() = std::fs::read_to_string(item).unwrap();
    t.fresh();
    hang(t.game, 3500);
    // This one opens the overlay, so it asks for the front of a game that hangs.
    combo(&[VK_SHIFT, VK_SPACE]);
    let first = hears("Shift + Space");
    combo(&[VK_CONTROL, VK_SHIFT, VK_MENU, VK_SPACE]);
    wait(400);
    said();
    combo(&[VK_F5]);
    let next = hears("F5");
    t.say("the game hangs: the overlay's key and the one after it are heard at once", first < AT_ONCE && next < AT_ONCE, format!("the overlay's {first} ms, F5 {next} ms, in front {}", who()));
    wait(4000);
    t.stuck("a hung game");

    // Without a key of ours: what Windows itself, or another program, makes of a promise nobody keeps.
    t.fresh();
    promise(other);
    hang(other, 3500);
    let (opened, emptied, by) = copy_beside_a_promise(t.game);
    let what = "a program that promised a text hangs, and no key of ours: another program than this app holds the clipboard, or nobody";
    let saw = format!("a copy of the stand-in's own got it after {opened:?} ms, held till then by {by:?}, and had it empty after {emptied:?} ms more");
    // This app opens it without saying who, as others may.
    // For as long as the hang: then nobody can copy, whatever this app does.
    // Or nobody has it open, and Windows itself makes whoever empties it wait for the program that promised: the game's copy,
    // and this app's line, wait as long then. Which of the two it is depends on what else runs on the PC.
    let emptying = by.is_empty() && opened.is_some_and(|ms| ms < 1000) && emptied.is_none_or(|ms| ms >= 3000);
    let outside = emptying || !by.is_empty() && by.iter().all(|b| b != "a program that doesn't say" && !b.starts_with("woke") && !b.starts_with("acts")) && opened.is_none_or(|ms| ms >= 3000);
    if by.contains("a program that doesn't say") { println!("UNPROVEN {what}: {saw}. `front.exe clipboard` does the same without the app") } else { t.say(what, !by.iter().any(|b| b.starts_with("woke")), saw) }
    wait(3500);

    // It only promises a text, and Windows waits for it as somebody reads it.
    t.tell("restore on");
    t.fresh();
    promise(other);
    hang(other, 4500);
    HELD.lock().unwrap().clear();
    combo(&[VK_CONTROL, letter('D')]);
    let (key, s) = hears_all("Ctrl + D", 900);
    let g = got();
    let copied = g.iter().filter(|k| *k == "+C").count() == 1;
    let kept = s.iter().any(|l| l.contains("can't be kept"));
    let what = "a program that promised a text hangs: the check key copies from the game, and the item arrives";
    let arrived = copied && kept && s.iter().any(|l| l.starts_with("check: copied"));
    if outside && !arrived {
        t.say("a program that promised a text hangs, and nobody can copy: the check key is heard at once, only copies, and says why nothing came", key < AT_ONCE && copied && kept && !half(&g) && told_why(&s), format!("heard after {key} ms, {s:?}, {g:?}"))
    } else if !not_ours(&s, what) { t.say(what, arrived, format!("{s:?}, {g:?}")) } else { t.say("a program that promised a text hangs: the check key copies from the game", copied && kept, format!("{s:?}, {g:?}")) }
    // The check may be open now, and a chat key is the game's.
    combo(&RESCUE);
    back_in(t, 1500);
    wait(4000);
    t.stuck("a hung program");
    works_again(t, "once the hung program answers");
    // The game's own copy took the place of the promise: a new one, and only the chat key.
    t.fresh();
    promise(other);
    hang(other, 3500);
    HELD.lock().unwrap().clear();
    combo(&[VK_F5]);
    let (key, s) = hears_all("F5", 1200);
    let g = got();
    let what = "a program that promised a text hangs: a chat key types in the game, once";
    let typed = pastes(&g) == 1 && has(&g, "paste[/hideout]");
    if outside && !typed {
        t.say("a program that promised a text hangs, and nobody can copy: a chat key is heard at once, types nothing, and says why", key < AT_ONCE && s.iter().any(|l| l.contains("can't be kept")) && !half(&g) && (told_why(&s) || emptying && waits_itself(&s)), format!("heard after {key} ms, {g:?}, {s:?}"))
    } else if !not_ours(&s, what) { t.say(what, typed && s.iter().any(|l| l.contains("can't be kept")), format!("{g:?}, {s:?}")) }
    wait(3000);
    t.stuck("a hung program and a chat key");

    // And one after the other.
    t.fresh();
    promise(other);
    hang(other, 4000);
    combo(&[VK_CONTROL, letter('D')]);
    let first = hears("Ctrl + D");
    wait(300);
    combo(&[VK_F5]);
    let next = hears("F5");
    t.say("a program that promised a text hangs: the keys after one another are heard at once", first < AT_ONCE && next < AT_ONCE, format!("the check key {first} ms, F5 {next} ms"));
    wait(4500);
    combo(&RESCUE);
    back_in(t, 1500);
    put_text(t.game, "");
    t.fresh();
    combo(&[VK_F5]);
    wait(900);
    let g = got();
    t.say("once it answers a chat key types again", pastes(&g) == 1, format!("{g:?}"));
    t.stuck("a promised text");
}
/// A text that is only made when somebody asks for it.
pub fn promise(by: HWND) {
    if !open(by) { return println!("NOTE nothing was promised: {} has the clipboard open", clipboard_holder()) }
    unsafe { let _ = EmptyClipboard(); let _ = SetClipboardData(TEXT, None); let _ = CloseClipboard(); }
}
/// As the game copies, with nobody's help: ms until the clipboard is open, ms until it is empty, and who had it till then.
pub fn copy_beside_a_promise(game: HWND) -> (Option<u128>, Option<u128>, BTreeSet<String>) {
    let (h, (tx, rx)) = (game.0 as isize, mpsc::channel());
    // On a thread of its own: if Windows waits for the hung program, this test doesn't.
    std::thread::spawn(move || unsafe {
        let from = Instant::now();
        while OpenClipboard(Some(HWND(h as *mut _))).is_err() {
            let _ = tx.send(Err(clipboard_holder()));
            if from.elapsed() > Duration::from_secs(6) { return }
            wait(2);
        }
        let _ = tx.send(Ok(from.elapsed().as_millis()));
        let from = Instant::now();
        let _ = EmptyClipboard();
        let _ = CloseClipboard();
        let _ = tx.send(Ok(from.elapsed().as_millis()));
    });
    let (mut took, mut by) = (vec![], BTreeSet::new());
    while took.len() < 2 && let Ok(m) = rx.recv_timeout(Duration::from_secs(7)) { match m { Ok(ms) => took.push(ms), Err(who) => { by.insert(who); } } }
    (took.first().copied(), took.get(1).copied(), by)
}
