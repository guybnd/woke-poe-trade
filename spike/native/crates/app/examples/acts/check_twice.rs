//! The key of a price check pressed twice, with Ctrl held all along.
use super::*;

/// Ctrl held and D pressed twice: one check, and never a plain D for the game or the overlay.
pub fn check_key_twice(t: &mut Try, files: &[std::path::PathBuf]) {
    let items: Vec<String> = files.iter().take(2).map(|f| std::fs::read_to_string(f).unwrap()).collect();
    let d = letter('D');
    // Which of the two the check shows, by its last words.
    let shows = |s: &[String]| -> Option<usize> {
        let v: serde_json::Value = s.iter().rev().filter_map(|l| serde_json::from_str::<serde_json::Value>(l.strip_prefix("overlay where ")?).ok()).find(|v| v["areas"].as_array().is_some_and(|a| a.iter().any(|a| a[0] == "name")))?;
        let words: Vec<&str> = v["words"].as_array()?.iter().filter_map(|w| w[0].as_str()).collect();
        // By its name or base, else by what it is ("Body Armour"), where the two differ in that.
        let class = |i: &String| i.lines().next().and_then(|l| l.strip_prefix("Item Class: ")).unwrap_or("").trim().trim_end_matches('s').to_string();
        items.iter().position(|i| i.lines().skip(2).take(2).any(|l| !l.starts_with("--") && words.contains(&l.trim())))
            .or_else(|| items.iter().position(|i| class(&items[0]) != class(&items[1]) && words.contains(&class(i).as_str())))
    };
    t.tell("restore on");
    let opened = |t: &mut Try, s: &mut Vec<String>| { let from = Instant::now(); while from.elapsed() < Duration::from_millis(1500) && !(s.iter().any(|l| l.starts_with("check: copied")) && on_check(s).is_some()) { s.extend(said()); wait(10) } wait(200); s.extend(said()); t.ours() };
    // (Wine lets go of every held key as the mouse moves, so it stays put there.)
    let shut = |t: &mut Try| { combo(&[VK_ESCAPE]); let back = back_in(t, 1500); wait(300); back.is_some() };
    // `ACTS_AGAIN=8`: only the steps "D again as the copy ends", so many times over, for what goes wrong once in many tries.
    // `ACTS_WAY=refused`: only the ways of it with that in their words.
    let again: usize = std::env::var("ACTS_AGAIN").ok().and_then(|n| n.parse().ok()).unwrap_or(0);
    // `ACTS_ESC=30`: only the step "Escape, and D right after it", 1 to 12 ms after, so many times over.
    let escs: usize = std::env::var("ACTS_ESC").ok().and_then(|n| n.parse().ok()).unwrap_or(0);
    // `ACTS_LATE_ESC=40`: only Escape 20 ms after the check's key, in a game that copies after 60 ms, so many times over.
    let late: usize = std::env::var("ACTS_LATE_ESC").ok().and_then(|n| n.parse().ok()).unwrap_or(0);
    for (what, moves, pinned) in [("on one item", false, false), ("the mouse on another item for the second", true, false), ("with another check pinned", false, true)] {
        if again > 0 || escs > 0 || late > 0 { break }
        for lag in [15u64, 60] {
            for gap in [20u64, 80, 400] {
                t.fresh();
                LAG.store(0, Ordering::Relaxed);
                let mut pin = None;
                if pinned {
                    *ITEM.lock().unwrap() = items[1].clone();
                    combo(&[VK_CONTROL, d]);
                    let mut s = vec![];
                    opened(t, &mut s);
                    pin = on_part(&s, "pin");
                    if let Some(at) = pin { go(at); click(); }
                    shut(t);
                    let s = state(t);
                    if !(s.contains("pinned=true") && t.playing()) { t.say(&format!("Ctrl held and D twice, {what}: a check is pinned, with the game in front"), false, format!("{s}, in front {}", who())); continue }
                    go((900, 700));
                }
                put_text(t.game, "MINE");
                got();
                said();
                *ITEM.lock().unwrap() = items[0].clone();
                LAG.store(lag, Ordering::Relaxed);
                let from = Instant::now();
                let until = |ms: u64| while from.elapsed() < Duration::from_millis(ms) { std::hint::spin_loop() };
                keys(&[(VK_CONTROL, true), (d, true)]);
                until(gap / 2);
                keys(&[(d, false)]);
                if moves { until(gap * 3 / 4); if std::env::var_os("WOKE_WINE").is_none() { mouse(MOUSEEVENTF_MOVE, 40, 0, 0) } *ITEM.lock().unwrap() = items[1].clone() }
                until(gap);
                keys(&[(d, true)]);
                until(gap + 15);
                keys(&[(d, false)]);
                let mut s = vec![];
                let ours = opened(t, &mut s);
                wait(500);
                s.extend(said());
                keys(&[(VK_CONTROL, false)]);
                wait(200);
                s.extend(said());
                let g = got();
                let (checks, copies) = (s.iter().filter(|l| l.starts_with("check: copied")).count(), g.iter().filter(|k| *k == "+C").count());
                let (plain, item, up) = (g.iter().filter(|k| k.ends_with('D') && !k.starts_with('-')).count(), shows(&s), overlay_shows(t.pid));
                // Without the keyboard the hotkeys are on, and the second one checks once more, as today.
                let kept = s.iter().any(|l| l.contains("open without the keyboard"));
                let search = on_part(&s, "search-box").is_some();
                // Off again by the same click on its pin.
                if pinned && ours && let Some(at) = on_part(&s, "pin").or(pin) { go(at); click(); }
                let back = shut(t);
                let (g2, s2, free, clip) = (got(), state(t), t.free_by_now(&BTreeSet::from([VK_ESCAPE.0])), text(t.game));
                // One in the moment between the copy and the check on screen takes the first one's place: the newest press counts.
                let newer = copies == 2 && gap > lag && gap < lag + 40 && item == Some(if moves { 1 } else { 0 });
                let right = (checks == 1 || (kept || newer) && checks == 2) && plain == 0 && up && !search && back && all_shut(&s2) && s2.contains("pinned=false") && free.is_ok() && clip == "MINE" && item.is_some() && (moves || item == Some(0));
                t.say(&format!("Ctrl held and D twice, {gap} ms apart, {what}, copied after {lag} ms: one check, no plain D, nothing typed, and the clipboard is put back"), right,
                    format!("{checks} checks, {copies} copies, plain D in the game: {plain}, it shows the item of press {:?}, the keyboard: {ours}, on screen: {up}, search open: {search}, shut: {back}, {s2}, {free:?}, clipboard {:?}, game {g:?} then {g2:?}", item.map(|i| i + 1), clip.lines().next().unwrap_or("")));
                if !right {
                    combo(&RESCUE);
                    back_in(t, 1500);
                    wait(200);
                    // Not to be in the way of all that follows.
                    if state(t).contains("pinned=true") {
                        combo(&[VK_CONTROL, d]);
                        let mut s = vec![];
                        opened(t, &mut s);
                        if let Some(at) = on_part(&s, "pin") { go(at); click(); }
                        shut(t);
                    }
                }
            }
        }
    }
    // Wine lets go of keys pressed by a program as a window comes up, and tells the game nothing: such a try says nothing.
    let dropped = |s: &[String]| std::env::var_os("WOKE_WINE").is_some() && s.iter().any(|l| l.contains("Ctrl is up already as the overlay opens"));
    // Pressed again as the first copy ends and the overlay is on its way, is refused the front, or gets it the other way.
    for (way, tell) in [("", "refuse off"), (", the overlay refused the front", "refuse on"), (", with the ordinary way off", "refuse plain")] {
        if escs > 0 || late > 0 { break }
        if again > 0 && std::env::var("ACTS_WAY").is_ok_and(|w| !way.contains(&w)) { continue }
        t.tell("bare on");
        let (mut wrong, mut tries, mut bare, mut lost) = (vec![], 0, 0, 0);
        // Given the front, the overlay has Ctrl up for a few ms only before the keyboard is its own: the last ones make that longer.
        let slower = if tell == "refuse on" { vec![] } else { vec![(30u64, 160), (36, 160), (42, 160), (48, 160)] };
        for (gap, busy) in (0..again.max(1)).flat_map(|_| (10..=60u64).step_by(2)).map(|gap| (gap, 0)).chain(slower) {
            t.fresh();
            t.tell(tell);
            t.tell(&format!("busy-opening {busy}"));
            put_text(t.game, "MINE");
            *ITEM.lock().unwrap() = items[0].clone();
            LAG.store(15, Ordering::Relaxed);
            wait(60);
            got();
            said();
            CTRL_ENDS.store(0, Ordering::SeqCst);
            let from = Instant::now();
            let until = |ms: u64| while from.elapsed() < Duration::from_millis(ms) { std::hint::spin_loop() };
            keys(&[(VK_CONTROL, true), (d, true)]);
            until(gap / 2);
            keys(&[(d, false)]);
            until(gap * 3 / 4);
            // Wine lets go of keys pressed by a program as the mouse moves: Ctrl would be up before the second D.
            if std::env::var_os("WOKE_WINE").is_none() { mouse(MOUSEEVENTF_MOVE, 40, 0, 0) }
            until(gap);
            keys(&[(d, true)]);
            until(gap + 15);
            keys(&[(d, false)]);
            let mut s = vec![];
            opened(t, &mut s);
            wait(300);
            // Or before the copy ended: the game heard an end of Ctrl that is neither the test's nor the app's.
            // Or as the overlay's window comes up, told by the keyboard alone: the test still holds it here. On Windows nobody
            // else may let go of it, so there it stays a fault.
            let spoilt = dropped(&s) || std::env::var_os("WOKE_WINE").is_some() && (CTRL_ENDS.load(Ordering::SeqCst) > 0 || s.iter().any(|l| l.contains("by the keyboard: Ctrl up")));
            keys(&[(VK_CONTROL, false)]);
            wait(100);
            s.extend(said());
            t.tell("refuse off");
            for _ in 0..3 { if t.playing() && all_shut(&state(t)) { break } combo(&[VK_ESCAPE]); back_in(t, 800); wait(150); }
            tries += 1;
            bare += s.iter().any(|l| l.contains("the check's key again") || l.contains("it came as the overlay opened")) as usize;
            let g = got();
            let (plain, copied, check, search) = (g.iter().any(|k| k == "+D" || k == "again D"), g.iter().any(|k| k == "+C"), s.iter().any(|l| l.starts_with("check: copied")), on_part(&s, "search-box").is_some());
            let free = t.free(&BTreeSet::from([VK_ESCAPE.0]));
            if spoilt { lost += 1; println!("NOTE {gap} ms{way}: Wine let go of Ctrl by itself, {} times heard by the game, game {g:?}", CTRL_ENDS.load(Ordering::SeqCst)) } else if plain || !copied || !check || search || free.is_err() { wrong.push(format!("{gap} ms: plain D {plain}, copied {copied}, check {check}, search {search}, {free:?}, {g:?}, the app {:?}", s.iter().filter(|l| !l.starts_with("overlay where")).collect::<Vec<_>>())) }
        }
        t.tell("busy-opening 0");
        t.say(&format!("Ctrl held and D again as the copy ends, 10 to 60 ms after the first{way}: a check each time and never a plain D"), wrong.is_empty() && lost < tries / 2, format!("{tries} tries, in {bare} the second D came with Ctrl up for Windows, {lost} spoilt by Wine, wrong {wrong:?}"));
        if bare == 0 { println!("UNPROVEN Ctrl held and D again{way}: no second D came with Ctrl up for Windows, so that this app takes that one isn't shown") }
    }
    if again > 0 && escs == 0 { t.tell("bare off"); t.tell("refuse off"); return ITEM.lock().unwrap().clear() }
    // Right after Escape, on the way back to the game, with Ctrl held still.
    t.tell("bare on");
    let afters: Vec<u64> = if escs > 0 { (0..escs).flat_map(|_| 1..=12).collect() } else { vec![2, 6, 12, 20, 35, 60, 120] };
    for (way, tell) in [("", "refuse off"), (", the check without the keyboard", "refuse on")] {
        if late > 0 { break }
        let mut wrong = vec![];
        for after in &afters {
            t.fresh();
            t.tell(tell);
            put_text(t.game, "MINE");
            *ITEM.lock().unwrap() = items[0].clone();
            LAG.store(15, Ordering::Relaxed);
            got();
            said();
            keys(&[(VK_CONTROL, true), (d, true)]);
            wait(20);
            keys(&[(d, false)]);
            let mut s = vec![];
            opened(t, &mut s);
            let up = s.iter().any(|l| l.starts_with("check: copied"));
            got();
            keys(&[(VK_ESCAPE, true)]);
            let from = Instant::now();
            while from.elapsed() < Duration::from_millis(*after) { std::hint::spin_loop() }
            keys(&[(d, true)]);
            wait(20);
            keys(&[(d, false), (VK_ESCAPE, false)]);
            wait(700);
            s.extend(said());
            keys(&[(VK_CONTROL, false)]);
            wait(100);
            t.tell("refuse off");
            for _ in 0..3 { if t.playing() && all_shut(&state(t)) { break } combo(&[VK_ESCAPE]); back_in(t, 800); wait(150); }
            let (g, free) = (got(), t.free(&BTreeSet::from([VK_ESCAPE.0])));
            if g.iter().any(|k| k == "+D" || k == "again D") || free.is_err() || !up { wrong.push(format!("{after} ms: a check before it: {up}, {free:?}, {g:?}, the app {:?}", s.iter().filter(|l| !l.starts_with("overlay where")).collect::<Vec<_>>())) }
        }
        t.say(&format!("Ctrl held, Escape, and D {} to {} ms after it{way}: never a plain D", afters[0], afters.last().unwrap()), wrong.is_empty(), format!("{} tries, wrong {wrong:?}", afters.len()));
    }
    t.tell("bare off");
    if escs > 0 { t.tell("refuse off"); return ITEM.lock().unwrap().clear() }
    // Ctrl let go while the check is up: D is the game's from then on.
    for (way, tell) in [("", "refuse off"), (", the check without the keyboard", "refuse on")] {
        if late > 0 { break }
        t.fresh();
        t.tell(tell);
        put_text(t.game, "MINE");
        got();
        keys(&[(VK_CONTROL, true), (d, true)]);
        wait(20);
        keys(&[(d, false)]);
        let mut s = vec![];
        opened(t, &mut s);
        let up = s.iter().any(|l| l.starts_with("check: copied"));
        keys(&[(VK_CONTROL, false)]);
        wait(60);
        t.tell("refuse off");
        combo(&[VK_ESCAPE]);
        back_in(t, 1500);
        wait(300);
        got();
        said();
        combo(&[d]);
        combo(&[d]);
        wait(200);
        let (g, s, now) = (got(), said(), state(t));
        t.say(&format!("Ctrl let go while the check is up{way}, then Escape: D is the game's, both times"), up && g.iter().filter(|k| *k == "+D").count() == 2 && !g.iter().any(|k| k == "+C") && !s.iter().any(|l| l.starts_with("check: copied")), format!("a check before it: {up}, game {g:?}, {now}"));
    }
    // Escape while the game still copies: the check stays shut, and its key works the next time. With the keys in the app's
    // log, so that it shows whether Windows told of that Escape. ACTS_KEYS=off: without, as that asks Windows for the keys anew.
    if std::env::var("ACTS_KEYS").as_deref() != Ok("off") { t.tell("keys on") }
    let tries = if late > 0 { vec![(20u64, 60u64); late] } else { vec![(20, 60), (60, 300), (100, 120)] };
    for (n, (escape, lag)) in tries.into_iter().enumerate() {
        t.fresh();
        put_text(t.game, "MINE");
        *ITEM.lock().unwrap() = items[0].clone();
        LAG.store(lag, Ordering::Relaxed);
        got();
        said();
        // Many times over: at another moment of Windows' own clock each time, which goes on every 15.6 ms.
        let before = Instant::now();
        while late > 0 && before.elapsed() < Duration::from_millis(n as u64 % 16) { std::hint::spin_loop() }
        let from = Instant::now();
        keys(&[(VK_CONTROL, true), (d, true)]);
        while from.elapsed() < Duration::from_millis(escape / 2) { std::hint::spin_loop() }
        // With Ctrl it would be Windows' own Start menu.
        keys(&[(d, false), (VK_CONTROL, false)]);
        while from.elapsed() < Duration::from_millis(escape) { std::hint::spin_loop() }
        combo(&[VK_ESCAPE]);
        wait(900);
        let (g, s, now, clip) = (got(), said(), state(t), text(t.game));
        let (shut_, escapes) = (t.playing() && all_shut(&now) && !overlay_shows(t.pid), g.iter().filter(|k| k.starts_with("+Esc")).count());
        let heard = s.iter().any(|l| l.contains("nothing opens for it") || l.contains("before the overlay was in front: it"));
        LAG.store(15, Ordering::Relaxed);
        combo(&[VK_CONTROL, d]);
        let mut s2 = vec![];
        opened(t, &mut s2);
        let next = s2.iter().any(|l| l.starts_with("check: copied"));
        shut(t);
        t.say(&format!("Escape {escape} ms after the check's key, in a game that copies after {lag} ms: no check comes, the game hears one Escape at most, the clipboard is put back, and the next press checks"), shut_ && escapes == 1 && g.iter().filter(|k| *k == "+C").count() == 1 && heard && clip == "MINE" && next && t.free(&BTreeSet::from([VK_ESCAPE.0])).is_ok(), format!("shut: {shut_}, {now}, clipboard {:?}, the next one: {next}, game {g:?}, {:?}", clip.lines().next().unwrap_or(""), s.iter().filter(|l| l.contains("Escape")).collect::<Vec<_>>()));
    }
    t.tell("keys off");
    if late > 0 { LAG.store(0, Ordering::Relaxed); return ITEM.lock().unwrap().clear() }
    // One item after the other with Ctrl held all along, the check of the first shut by Escape.
    t.fresh();
    put_text(t.game, "MINE");
    LAG.store(15, Ordering::Relaxed);
    got();
    let mut n = 0;
    keys(&[(VK_CONTROL, true)]);
    for i in 0..3 {
        *ITEM.lock().unwrap() = items[i % 2].clone();
        wait(60);
        keys(&[(d, true)]);
        wait(30);
        keys(&[(d, false)]);
        let mut s = vec![];
        n += opened(t, &mut s) as usize;
        combo(&[VK_ESCAPE]);
        back_in(t, 1500);
        wait(300);
    }
    keys(&[(VK_CONTROL, false)]);
    wait(100);
    combo(&[d]);
    wait(100);
    let g = got();
    let (copies, plain) = (g.iter().filter(|k| *k == "+C").count(), g.iter().filter(|k| *k == "+D").count());
    t.say("Ctrl held all along, D and Escape three times: three checks and no plain D, and with Ctrl let go D is the game's", n == 3 && copies == 3 && plain == 1 && g.iter().rposition(|k| k == "+D") > g.iter().rposition(|k| k == "+C"), format!("{n} checks, {copies} copies, game {g:?}"));
    LAG.store(0, Ordering::Relaxed);
    // Refused the front: the hotkeys are on there, and Ctrl was let go for the overlay.
    let (mut g, mut s) = (vec![], vec![]);
    for _ in 0..3 {
        t.fresh();
        put_text(t.game, "MINE");
        t.tell("refuse on");
        *ITEM.lock().unwrap() = items[0].clone();
        got();
        keys(&[(VK_CONTROL, true), (d, true)]);
        wait(20);
        keys(&[(d, false)]);
        wait(600);
        *ITEM.lock().unwrap() = items[1].clone();
        keys(&[(d, true)]);
        wait(20);
        keys(&[(d, false)]);
        wait(900);
        keys(&[(VK_CONTROL, false)]);
        wait(100);
        (g, s) = (got(), said());
        if !dropped(&s) { break }
        combo(&[VK_ESCAPE]);
        wait(300);
    }
    let (checks, plain, item) = (s.iter().filter(|l| l.starts_with("check: copied")).count(), g.iter().filter(|k| k.ends_with('D') && !k.starts_with('-')).count(), shows(&s));
    t.say("Ctrl held and D twice, where the check has no keyboard: the second one checks the item under the mouse, and the game gets no plain D", checks == 2 && plain == 0 && item == Some(1), format!("{checks} checks, plain D in the game: {plain}, it shows the item of press {:?}, game {g:?}", item.map(|i| i + 1)));
    // Let go, D is the game's again.
    combo(&[d]);
    let g = got();
    t.say("and with Ctrl let go D is the game's again, over the check too", line(&g) == "D" && t.playing(), format!("game {g:?}"));
    combo(&[VK_ESCAPE]);
    wait(300);
    t.tell("refuse off");
    let (s, clip) = (state(t), text(t.game));
    t.say("and Escape shuts it, with the clipboard put back", all_shut(&s) && clip == "MINE", format!("{s}, clipboard {:?}", clip.lines().next().unwrap_or("")));
    ITEM.lock().unwrap().clear();
    t.stuck("the check key pressed twice");
}
