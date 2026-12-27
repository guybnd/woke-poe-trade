//! A price check's key: the copy, a late one, a quick tap, keys held as it opens, and with nothing to show.
use super::*;

pub fn timing(t: &mut Try, files: &[std::path::PathBuf]) {
    let mut own = vec![];
    for f in files.iter().cycle().take(11) {
        t.fresh();
        *ITEM.lock().unwrap() = std::fs::read_to_string(f).unwrap();
        go((screen().0 * 3 / 4, screen().1 / 2));
        said();
        keys(&[(VK_CONTROL, true)]);
        wait(30);
        combo(&[letter('D')]);
        wait(700);
        keys(&[(VK_CONTROL, false)]);
        let s = said();
        let ms = |l: &str, what: &str| l.split(what).nth(1).and_then(|r| r.split_whitespace().next()).and_then(|n| n.parse::<f64>().ok());
        if let Some(l) = s.iter().find(|l| l.starts_with("check: copied")) && let (Some(c), Some(b)) = (ms(l, "copied "), ms(l, "built ")) { own.push(b - c) }
        go((60, screen().1 - 60));
        wait(400);
    }
    // The first one also waits for what is only read then.
    let mut rest = own.get(1..).unwrap_or_default().to_vec();
    rest.sort_by(f64::total_cmp);
    let middle = rest.get(rest.len() / 2).copied().unwrap_or(f64::NAN);
    t.say("from the item's text to the window the main thread works for about 1 ms", rest.len() >= 8 && middle <= 1.5, format!("middle {middle:.1} ms of {rest:.1?}"));
    t.stuck("the price checks");
}
pub fn items(t: &mut Try, files: &[std::path::PathBuf]) {
    if all() { timing(t, files) }
    t.fresh();
    *ITEM.lock().unwrap() = std::fs::read_to_string(&files[0]).unwrap();
    keys(&[(VK_MENU, true)]);
    wait(60);
    keys(&[(letter('I'), true), (letter('I'), false)]);
    wait(600);
    keys(&[(VK_MENU, false)]);
    wait(300);
    let g = got();
    let copies = g.iter().filter(|k| *k == "+C").count();
    t.say("Alt + I copies the item once", copies == 1, format!("{g:?}"));
    t.stuck("an item key with Alt held");
    t.fresh();
    ITEM.lock().unwrap().clear();
    put_text(t.game, "MINE");
    combo(&[VK_MENU, letter('I')]);
    wait(900);
    let (now, s) = (text(t.game), said());
    t.say("no item under the mouse: the clipboard is as it was", now == "MINE" && s.iter().any(|l| l.contains("no item text")), format!("{now:?}, {s:?}"));
}

/// The game looks at the keys only a while after the C was sent, and copies nothing with Alt down or Ctrl up.
pub fn items_late(t: &mut Try, other: HWND, files: &[std::path::PathBuf]) {
    let item = std::fs::read_to_string(&files[0]).unwrap();
    let (f, q) = (letter('F'), letter('Q'));
    let up = |k: VIRTUAL_KEY| unsafe { GetAsyncKeyState(k.0 as i32) } >= 0;
    // Wine lets go of what is held as a window changes, and tells the game nothing of it: then the game's word counts.
    let held_by_game = |k: VIRTUAL_KEY| std::env::var_os("WOKE_WINE").is_some() && DOWN.lock().unwrap().contains(&k.0);
    let tap = |k: VIRTUAL_KEY| { keys(&[(k, true)]); wait(15); keys(&[(k, false)]) };
    t.tell("restore on");
    // Then nobody is told of the item.
    const AWAY: &str = "wasn't in front all along";
    // `ends`: what the app may say of left Alt at the end; any, where that is a matter of a moment.
    let round = |t: &mut Try, late: i64, what: &str, main: VIRTUAL_KEY, with_item: bool, ends: &[&str], play: &dyn Fn(&mut Try) -> Result<(), String>| {
        t.fresh();
        LOOKS.store(late, Ordering::Relaxed);
        *ITEM.lock().unwrap() = if with_item { item.clone() } else { String::new() };
        put_text(t.game, "MINE");
        wait(60);
        got();
        said();
        let played = play(t);
        let (from, mut s) = (Instant::now(), said());
        while from.elapsed() < Duration::from_millis(900) && !s.iter().any(|l| l.contains("item key ")) { wait(10); s.extend(said()) }
        wait(250);
        for k in [main, VK_MENU, VK_SHIFT, VK_CONTROL] { if !up(k) || held_by_game(k) { keys(&[(k, false)]) } }
        wait(60);
        s.extend(said());
        let g = got();
        let (copies, looked): (usize, Vec<&String>) = (g.iter().filter(|k| *k == "+C").count(), g.iter().filter(|k| k.starts_with("looked")).collect());
        let plain = g.iter().filter(|k| **k == format!("+{}", name(main.0)) || **k == format!("again {}", name(main.0))).count();
        let told: Vec<&String> = s.iter().filter(|l| l.contains("item key ")).collect();
        let end = told.len() == 1 && (ends.is_empty() || ends.iter().any(|e| told[0].contains(e)));
        let failed = s.iter().any(|l| l.starts_with("no item text for "));
        // What the item opened, once it's there: Escape before that is the game's.
        if with_item && ends == ["it opens the overlay"] { let from = Instant::now(); while t.playing() && from.elapsed() < Duration::from_millis(2500) { wait(10) } wait(150); }
        for _ in 0..3 { if t.playing() { break } combo(&[VK_ESCAPE]); back_in(t, 800); wait(150); }
        let (free, clip, g2) = (t.free(&BTreeSet::from([VK_CONTROL.0, VK_MENU.0, VK_SHIFT.0, VK_ESCAPE.0, main.0])), text(t.game), got());
        let right = played.is_ok() && copies == 1 && looked.iter().all(|l| *l == "looked: Ctrl down, Alt up") && looked.len() == 1 && plain == 0 && end && (failed != with_item || ends == [AWAY]) && free.is_ok() && clip == "MINE";
        t.say(&format!("{what}, and the game looks at the keys {late} ms after the C: it copies once, no plain key, none stuck, the clipboard put back"), right,
            format!("{played:?}, {copies} copies, {looked:?}, plain {}: {plain}, no item: {failed}, {told:?}, {free:?}, clipboard {:?}, game {g:?} then {g2:?}, in front {}", name(main.0), clip.chars().take(12).collect::<String>(), who()));
    };
    const AGAIN: &str = "let go and pressed again";
    const GO: &[&str] = &["left Alt wasn't let go", "the player let go too", "pressed again:", "it opens the overlay", AGAIN];
    for late in [0i64, 16, 50, 120] {
        // Windows tells of a hotkey's press as the hotkey only, where Wine tells of the key too.
        t.tell(if late == 16 { "hotkeys-only off" } else { AS_WINDOWS });
        round(t, late, "Alt held and F, with an item", f, true, &["it opens the overlay"], &|_| { keys(&[(VK_MENU, true)]); wait(60); tap(f); wait(500); Ok(()) });
        round(t, late, "Alt held and F, with no item", f, false, &[AGAIN], &|_| {
            keys(&[(VK_MENU, true)]);
            wait(60);
            tap(f);
            wait(850);
            if up(VK_MENU) && !held_by_game(VK_MENU) { return Err("Alt isn't down again".into()) }
            Ok(())
        });
        round(t, late, "Alt let go together with F", f, true, &[], &|_| { keys(&[(VK_MENU, true)]); wait(60); keys(&[(f, true), (f, false), (VK_MENU, false)]); Ok(()) });
        round(t, late, "Alt let go during the copy", f, true, GO, &|_| { keys(&[(VK_MENU, true)]); wait(60); keys(&[(f, true), (f, false)]); wait(late as u64 / 2); keys(&[(VK_MENU, false)]); Ok(()) });
        round(t, late, "Alt let go right as the copy ends", f, false, &["the player let go too", AGAIN], &|_| { keys(&[(VK_MENU, true)]); wait(60); tap(f); wait(485); keys(&[(VK_MENU, false)]); Ok(()) });
        round(t, late, "Alt held and F held, so that it repeats", f, false, &[AGAIN], &|_| {
            keys(&[(VK_MENU, true)]);
            wait(60);
            keys(&[(f, true)]);
            wait(250);
            for _ in 0..20 { keys(&[(f, true)]); wait(33) }
            Ok(())
        });
        round(t, late, "Alt held and F twice, 100 ms apart", f, false, &[AGAIN], &|_| { keys(&[(VK_MENU, true)]); wait(60); tap(f); wait(85); tap(f); wait(700); Ok(()) });
        round(t, late, "Alt held, F, and Q 100 ms later", q, false, &["Alt + F, Alt + Q"], &|_| { keys(&[(VK_MENU, true)]); wait(60); tap(f); wait(85); tap(q); wait(700); Ok(()) });
        for hold in [100u64, 400, 1000] {
            // On screen soon after the item came, and from then on for as long as Alt is held.
            round(t, late, &format!("Alt held and Q, whose check leaves the game the keyboard, Alt for {hold} ms after it"), q, true, &[AGAIN], &|t| {
                keys(&[(VK_MENU, true)]);
                wait(60);
                tap(q);
                let (from, mut away, mut looks) = (Instant::now(), vec![], 0);
                let first = late as u64 + 80;
                while from.elapsed() < Duration::from_millis(hold.max(first + 60)) {
                    let at = from.elapsed().as_millis();
                    if at >= first as u128 { looks += 1; if !overlay_shows(t.pid) { away.push(at) } }
                    wait(20);
                }
                let (playing, down) = (t.playing(), !up(VK_MENU) || held_by_game(VK_MENU));
                keys(&[(VK_MENU, false)]);
                if !playing { return Err("the game lost the keyboard".into()) }
                if !down { return Err("Alt isn't down again".into()) }
                if !away.is_empty() { return Err(format!("the check doesn't show in {} of {looks} looks, first after {} ms, last after {}", away.len(), away[0], away[away.len() - 1])) }
                Ok(())
            });
        }
        for (what, held) in [("Ctrl and Alt held and W", [VK_CONTROL, VK_MENU]), ("Alt and Shift held and J", [VK_SHIFT, VK_MENU])] {
            let k = letter(if held[0] == VK_CONTROL { 'W' } else { 'J' });
            round(t, late, what, k, false, &[AGAIN], &|_| { keys(&[(held[0], true), (held[1], true)]); wait(60); tap(k); wait(700); Ok(()) });
        }
        round(t, late, "Ctrl held and D", letter('D'), true, &["wasn't let go"], &|_| { keys(&[(VK_CONTROL, true)]); wait(60); tap(letter('D')); wait(500); Ok(()) });
        round(t, late, "a tap of 40 ms on Alt + F", f, true, &[], &|_| { combo(&[VK_MENU, f]); Ok(()) });
        // To another program meanwhile, with Alt held all along.
        OTHER.lock().unwrap().clear();
        round(t, late, "Alt held and F, and to another program meanwhile", f, false, &[AWAY], &|t| {
            keys(&[(VK_MENU, true)]);
            wait(60);
            tap(f);
            wait(late as u64 + 40);
            to_front(other);
            wait(700);
            let was = up(VK_MENU);
            keys(&[(VK_MENU, false)]);
            wait(100);
            let o = std::mem::take(&mut *OTHER.lock().unwrap());
            to_front(t.game);
            wait(300);
            if !was || o.iter().any(|k| k.starts_with(['+', 'a', 'p'])) { return Err(format!("the other program got {o:?}, Alt up there: {was}")) }
            Ok(())
        });
    }
    // One item after the other with Alt held all along: the check of the first is shut by then.
    for (what, k) in [("Alt + F", f), ("Alt + Q", q)] {
        t.fresh();
        LOOKS.store(16, Ordering::Relaxed);
        *ITEM.lock().unwrap() = item.clone();
        got();
        said();
        keys(&[(VK_MENU, true)]);
        wait(60);
        tap(k);
        wait(700);
        let opened = t.ours();
        if opened { combo(&[VK_ESCAPE]); back_in(t, 1500); wait(400); }
        // Wine may have let go of it as the first check came on screen: seen the first time after a start.
        if up(VK_MENU) && held_by_game(VK_MENU) { keys(&[(VK_MENU, true)]) }
        tap(k);
        wait(700);
        keys(&[(VK_MENU, false)]);
        wait(60);
        for _ in 0..3 { if t.playing() { break } combo(&[VK_ESCAPE]); back_in(t, 800); wait(150); }
        let (g, n) = (got(), name(k.0));
        // The check that left the game the keyboard goes as the mouse does.
        go((300, 300));
        go((900, 700));
        let right = g.iter().filter(|k| *k == "+C").count() == 2 && g.iter().filter(|k| k.starts_with("looked")).all(|k| k == "looked: Ctrl down, Alt up") && !has(&g, &format!("+{n}"));
        t.say(&format!("{what} twice with Alt held all along, the second after the first was seen: both copy, no plain key"), right, format!("the overlay opened: {opened}, game {g:?}"));
    }
    // A click right after the key, with Ctrl down for the copy.
    t.fresh();
    LOOKS.store(120, Ordering::Relaxed);
    ITEM.lock().unwrap().clear();
    got();
    keys(&[(VK_MENU, true)]);
    wait(60);
    tap(f);
    mouse(MOUSEEVENTF_LEFTDOWN, 0, 0, 0);
    mouse(MOUSEEVENTF_LEFTUP, 0, 0, 0);
    wait(700);
    keys(&[(VK_MENU, false)]);
    wait(60);
    let g = got();
    t.say("a click right after Alt + F is a plain click", has(&g, "press") && !has(&g, "press with Ctrl"), format!("{g:?}"));
    // A key of the player's while Ctrl is down for the copy.
    t.fresh();
    LOOKS.store(60, Ordering::Relaxed);
    ITEM.lock().unwrap().clear();
    keys(&[(VK_MENU, true)]);
    wait(60);
    got();
    tap(f);
    tap(letter('G'));
    wait(800);
    keys(&[(VK_MENU, false)]);
    wait(100);
    let g = got();
    t.say("another key right after Alt + F reaches the game without our Ctrl", has(&g, "+G") && !g.iter().any(|k| k.ends_with("with Ctrl")), format!("{g:?}"));
    t.stuck("that key");
    // Seen through with Alt it's back at the F, and our own Alt after the copy doesn't hide it once more.
    t.tell("areas on");
    t.fresh();
    LOOKS.store(50, Ordering::Relaxed);
    wait(300);
    keys(&[(VK_MENU, true)]);
    wait(60);
    tap(f);
    let (from, mut away) = (Instant::now(), 0);
    while from.elapsed() < Duration::from_millis(1100) { away += !overlay_shows(t.pid) as usize; wait(10) }
    keys(&[(VK_MENU, false)]);
    wait(300);
    t.say("the overlay stays on screen all through Alt + F", away == 0 && overlay_shows(t.pid), format!("away {away} times"));
    // Held alone it looks at the game, and the F brings the overlay back at once.
    t.fresh();
    wait(300);
    keys(&[(VK_MENU, true)]);
    wait(500);
    let through = !overlay_shows(t.pid);
    tap(f);
    wait(150);
    let (from, mut away) = (Instant::now(), 0);
    while from.elapsed() < Duration::from_millis(900) { away += !overlay_shows(t.pid) as usize; wait(10) }
    keys(&[(VK_MENU, false)]);
    wait(300);
    t.say("Alt held alone looks at the game, and Alt + F brings the overlay back for good", through && away == 0 && overlay_shows(t.pid), format!("looked at the game: {through}, away {away} times after the F"));
    tap(letter('G'));
    wait(300);
    keys(&[(VK_MENU, true)]);
    wait(500);
    let through = !overlay_shows(t.pid);
    keys(&[(VK_MENU, false)]);
    wait(200);
    t.say("and Alt held alone after a plain key looks at the game once more", through && overlay_shows(t.pid), format!("looked at the game: {through}"));
    t.tell("areas off");
    t.tell(usual());
    t.stuck("Alt + F with the dock's places on");
    LOOKS.store(-1, Ordering::Relaxed);
}
/// A quick tap, and a game that takes its time to copy: Windows may keep the front from the overlay then, as the key is up by
/// the time the item is here. The check is of use all the same, and how often it had the keyboard is told.
pub fn quick_tap(t: &mut Try, other: HWND, item: &std::path::Path) {
    const TIMES: usize = 4;
    for lag in [30u64, 60, 120] {
        for (name, press) in [("Ctrl + D", [VK_CONTROL, letter('D')]), ("Alt + I", [VK_MENU, letter('I')])] {
            let (mut had, mut fine, mut saw) = (0, 0, vec![]);
            for _ in 0..TIMES {
                t.fresh();
                *ITEM.lock().unwrap() = std::fs::read_to_string(item).unwrap();
                LAG.store(lag, Ordering::Relaxed);
                combo(&press);
                let (from, mut s, mut front) = (Instant::now(), vec![], false);
                while from.elapsed() < Duration::from_millis(900) { s.extend(said()); front |= t.ours(); wait(5) }
                let g = got();
                let (copies, checked, shows) = (g.iter().filter(|k| *k == "+C").count(), s.iter().any(|l| l.starts_with("check: copied")), overlay_shows(t.pid));
                had += front as usize;
                // What Alt + I opens depends on the item: there it's only who had the front.
                let right = copies == 1 && (name == "Alt + I" || checked && shows);
                combo(&[VK_ESCAPE]);
                back_in(t, 1500);
                wait(200);
                let (g, s2) = (got(), state(t));
                let shut = name == "Alt + I" || all_shut(&s2) && t.playing() && !has(&g, "+Esc");
                let free = t.free(&BTreeSet::from([VK_CONTROL.0, VK_MENU.0, letter('D').0, letter('I').0, VK_ESCAPE.0]));
                if right && shut && free.is_ok() { fine += 1 } else { saw.push(format!("{copies} copies, checked: {checked}, on screen: {shows}, after Escape {s2}, game {g:?}, {free:?}, in front {}, {:?}", who(), s.iter().filter(|l| l.contains("refused") || l.contains("Escape") || l.contains("no item")).collect::<Vec<_>>())) }
                if !t.playing() || !all_shut(&s2) { combo(&RESCUE); back_in(t, 1500); wait(200) }
            }
            let does = if name == "Alt + I" { "copies the item once" } else { "opens the check, which has the keyboard, and Escape shuts it unheard by the game" };
            t.say(&format!("a tap of 40 ms on {name}, and the game copies after {lag} ms: it {does}"), fine == TIMES && had == TIMES, format!("{fine} of {TIMES}; the overlay had the keyboard {had} of {TIMES} times; {}", saw.join("; ")));
        }
    }
    LAG.store(60, Ordering::Relaxed);
    let (had, all) = usable(t, other, "a tap, and the copy 60 ms later", |_| combo(&[VK_CONTROL, letter('D')]));
    LAG.store(0, Ordering::Relaxed);
    t.say("each of those checks had the keyboard", had == all, format!("{had} of {all} had the keyboard"));
}
/// A check opens while the player holds something. Windows may give the overlay the front the ordinary way, or joined to
/// the game and the overlay (platform/shared.rs), which share their keys and the mouse for that moment: both must end the same.
pub fn held_as_it_opens(t: &mut Try, item: &std::path::Path) {
    *ITEM.lock().unwrap() = std::fs::read_to_string(item).unwrap();
    let w = letter('W');
    // What is held; the lines the game has of it; the key's numbers in the app's log.
    for (what, own, codes) in [("W is held", "W", &["0x57"][..]), ("Shift is held", "Shift", &["0x10", "0xa0"]), ("the right mouse button is held", "right", &[]), ("W is tapped before the item comes", "W", &[])] {
        let press = |down: bool| match own { "right" => { mouse(if down { MOUSEEVENTF_RIGHTDOWN } else { MOUSEEVENTF_RIGHTUP }, 0, 0, 0); wait(40) } "Shift" => keys(&[(VK_SHIFT, down)]), _ => keys(&[(w, down)]) };
        let of = |g: &[String]| g.iter().filter(|k| k.ends_with(own)).cloned().collect::<Vec<_>>();
        let mut ends = vec![];
        for way in ["held on", "tapped", "tapped, with the ordinary way off"] {
            let slow = way != "held on";
            t.tell(if slow && way != "tapped" { "refuse plain" } else { "refuse off" });
            for _ in 0..2 {
                t.fresh();
                LAG.store(60, Ordering::Relaxed);
                let tapped = what.starts_with("W is tapped");
                // Shift makes another hotkey of it, so it comes right after.
                if !tapped && own != "Shift" { press(true); wait(60) }
                keys(&[(VK_CONTROL, true), (letter('D'), true)]);
                wait(25);
                if slow { keys(&[(letter('D'), false), (VK_CONTROL, false)]); }
                wait(5);
                // As the item comes, in a game that reads its keys once a picture.
                if tapped { READS.store(16, Ordering::Relaxed); wait(30); press(true); wait(10); press(false) } else if own == "Shift" { press(true) }
                let (from, mut s) = (Instant::now(), vec![]);
                while from.elapsed() < Duration::from_millis(1500) && !(t.ours() && s.iter().any(|l: &String| l.starts_with("check: copied"))) { s.extend(said()); wait(10) }
                if !slow { keys(&[(letter('D'), false), (VK_CONTROL, false)]); }
                wait(400);
                READS.store(0, Ordering::Relaxed);
                s.extend(said());
                let (ours, g) = (t.ours(), got());
                let joined = s.iter().any(|l| l.contains("asked joined to the game and the overlay: given"));
                // Really held: nothing of the app's may take it for let go.
                let forgot = !tapped && s.iter().any(|l| l.contains("counted as down, put right") && codes.iter().any(|c| l.contains(c)));
                if !tapped { press(false) }
                wait(200);
                let released = of(&got());
                combo(&[VK_SHIFT, VK_SPACE]);
                let back = back_in(t, 1500);
                wait(300);
                // The end of the overlay's own key may come up in the game.
                got();
                press(true);
                wait(40);
                press(false);
                wait(100);
                let after = got();
                let again = after.iter().any(|k| k.starts_with("again "));
                let after: Vec<String> = of(&after).iter().map(|k| k.replace("again ", "+")).collect();
                if again { println!("NOTE {what}, {way}: Windows counted that key as still down in the game") }
                let g = of(&g);
                let free = t.free(&BTreeSet::from([VK_CONTROL.0, VK_SHIFT.0, VK_SPACE.0, letter('D').0, w.0]));
                let end = format!("the overlay in front: {ours}, before it the game heard {g:?}, of the end {released:?}, its key shut it: {}, the next press {after:?}, a held one taken for let go: {forgot}, {free:?}", back.is_some());
                let right = ours && back.is_some() && after == [format!("+{own}"), format!("-{own}")] && !forgot && free.is_ok() && (!tapped || g == ["+W", "-W"]);
                // Joined, the game hears the button's end, and else the overlay does: both are fine, as long as it's one end
                // and no more, and the next click counts once.
                let right = right && (own != "right" || released.is_empty() || released == ["-right"]);
                let same = if own == "right" { end.replace(&format!("of the end {released:?}, "), "") } else { end.clone() };
                ends.push((way, joined, right, end, same));
                if back.is_none() { combo(&RESCUE); back_in(t, 1500); wait(200) }
            }
        }
        LAG.store(0, Ordering::Relaxed);
        t.tell("refuse off");
        let ways: Vec<&str> = ends.iter().map(|e| if e.1 { "joined to both" } else { "the ordinary way" }).collect();
        let saw = ends.iter().map(|e| format!("{}: {}", e.0, e.3)).collect::<Vec<_>>().join("; ");
        t.say(&format!("{what} as the check opens: the overlay has the front, nothing is stuck, and the next press counts once"), ends.iter().all(|e| e.2), &saw);
        if ends.iter().any(|e| e.1) && ends.iter().any(|e| !e.1) {
            t.say(&format!("{what}: it ends the same whichever way the overlay came to the front"), ends.iter().all(|e| e.4 == ends[0].4), format!("{ways:?}"));
        } else { println!("UNPROVEN {what}: Windows gave the front one way only, {ways:?}, so the two can't be compared") }
    }
    t.fresh();
    t.stuck("what was held as a check opened");
    // The game stops right as it hears that it's no longer in front: nobody waits for it, and what comes of it late
    // doesn't bring back what the player shut.
    for shuts in [true, false] {
        let what = if shuts { "the game stops as the check asks for the front, and Escape shuts the check meanwhile" } else { "the game stops as the check asks for the front" };
        t.fresh();
        t.tell("refuse plain");
        LAG.store(60, Ordering::Relaxed);
        LEAVES.store(1200, Ordering::Relaxed);
        combo(&[VK_CONTROL, letter('D')]);
        wait(600);
        let s = said();
        let gave_up = s.iter().any(|l| l.contains("no answer in time: taken apart"));
        let up = s.iter().any(|l| l.starts_with("check: copied")) && overlay_shows(t.pid);
        if shuts { combo(&[VK_ESCAPE]) }
        wait(1500);
        let (s2, front) = (state(t), who());
        let (playing, shows) = (t.playing(), overlay_shows(t.pid));
        let right = if shuts { playing && !shows && all_shut(&s2) } else { shows && (playing || t.ours()) };
        LAG.store(0, Ordering::Relaxed);
        LEAVES.store(0, Ordering::Relaxed);
        t.tell("refuse off");
        combo(&RESCUE);
        let back = back_in(t, 1500);
        wait(300);
        t.say(what, gave_up && up && right && back.is_some(), format!("given up in time: {gave_up}, the check showed: {up}, 1.5 s later {s2}, on screen: {shows}, in front {front}, after the rescue key {back:?} ms; {:?}", s.iter().filter(|l| l.contains("asked joined") || l.contains("keyboard")).collect::<Vec<_>>()));
    }
    works_again(t, "after all that");
    ITEM.lock().unwrap().clear();
}
/// The items the game has copied at once, without a lag.
pub static COPIED: AtomicU32 = AtomicU32::new(0);
/// A key whose item brings no window: the overlay was asked to the front for it, and its thread says "back to the game"
/// before it is there. It has to stay shut, however Windows would have let it in, and a key right after is its own.
/// 25 December: it came up empty and stayed, and the player's next keys were its.
pub fn nothing_to_show(t: &mut Try, item: &std::path::Path) {
    // No game has it.
    const UNREAD: &str = "Item Class: Belts\r\nRarity: Magic\r\nSmouldering Made Up Belt of the Whale\r\n--------\r\nItem Level: 84\r\n";
    let real = std::fs::read_to_string(item).unwrap();
    // The test's own settings have it: Alt + W is none of the app's, for `items_late`.
    const WIKI: &[VIRTUAL_KEY] = &[VK_CONTROL, VK_MENU, VIRTUAL_KEY(b'W' as u16)];
    for (way, how) in [("refuse off", "the ordinary way"), ("refuse plain", "joined to the game"), ("refuse on", "refused the front")] {
        let (mut fine, mut saw, mut before) = (0, vec![], 0);
        const ROUNDS: usize = 6;
        for n in 0..ROUNDS {
            t.fresh();
            t.tell(way);
            *ITEM.lock().unwrap() = UNREAD.into();
            LAG.store([0, 16, 60][n % 3], Ordering::Relaxed);
            said();
            combo(WIKI);
            wait(900);
            let (s, g) = (said(), got());
            let (now, shows) = (state(t), overlay_shows(t.pid));
            let there = t.playing();
            combo(&[letter('K')]);
            wait(100);
            let k = got();
            let asked = s.iter().any(|l| l.starts_with("no page for the item"));
            before += s.iter().any(|l| l.starts_with("nothing to show for that key")) as usize;
            if asked && all_shut(&now) && there && line(&k) == "K" && g.iter().filter(|k| *k == "+C").count() == 1 { fine += 1 }
            else { saw.push(format!("no page said: {asked}, {now}, on screen, as for a note: {shows}, in front {}, game {g:?} then {k:?}, the app {s:?}", who())) }
            if !there { combo(&RESCUE); back_in(t, 1500); }
        }
        t.say(&format!("an item that can't be read, {how}: the overlay stays shut, and the next key is the game's"), fine == ROUNDS, format!("{fine} of {ROUNDS}, {before} of them told before the overlay was there; {}", saw.join("; ")));
        if before == 0 { println!("UNPROVEN an item that can't be read, {how}: the overlay was there first each time, and shut the ordinary way") }
        // The check's key right after: what was said about the first item doesn't shut the second one's window.
        let (mut fine, mut saw) = (0, vec![]);
        for n in 0..ROUNDS {
            t.fresh();
            *ITEM.lock().unwrap() = UNREAD.into();
            LAG.store(0, Ordering::Relaxed);
            said();
            let copied = COPIED.load(Ordering::SeqCst);
            // Without a wait before the keys go up, else the first one is long over.
            keys(&WIKI.iter().map(|k| (*k, true)).chain(WIKI.iter().rev().map(|k| (*k, false))).collect::<Vec<_>>());
            // Once the first one is copied, from right then to a little later.
            let from = Instant::now();
            while COPIED.load(Ordering::SeqCst) == copied && from.elapsed() < Duration::from_millis(500) { std::thread::yield_now() }
            wait([1, 2, 5, 10, 20, 60][n % 6]);
            *ITEM.lock().unwrap() = real.clone();
            combo(&[VK_CONTROL, letter('D')]);
            wait(1200);
            let (s, g) = (said(), got());
            let (open, shows) = (is_open(t), overlay_shows(t.pid));
            if s.iter().any(|l| l.starts_with("no page for the item")) && s.iter().any(|l| l.starts_with("check: copied")) && open && shows { fine += 1 } else { saw.push(format!("open: {open}, on screen: {shows}, in front {}, game {g:?}, the app {s:?}", who())) }
            combo(&[VK_ESCAPE]);
            back_in(t, 1500);
            wait(200);
        }
        t.say(&format!("the check's key right after it, {how}: the check opens and stays"), fine == ROUNDS, format!("{fine} of {ROUNDS}; {}", saw.join("; ")));
    }
    LAG.store(0, Ordering::Relaxed);
    t.tell("refuse off");
    t.stuck("keys with nothing to show");
    *ITEM.lock().unwrap() = real;
    works_again(t, "after all that");
    ITEM.lock().unwrap().clear();
}
