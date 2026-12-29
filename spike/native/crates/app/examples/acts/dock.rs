//! The dock over the game: its places, a mouse handed on, what a click asks for, and Alt to see through.
use super::*;

pub fn places(t: &mut Try, other: HWND) {
    t.tell("areas on");
    t.say("the window shows and the game keeps the keyboard", overlay_shows(t.pid) && t.playing(), "");

    t.fresh();
    go(TAKES);
    click();
    let (g, s) = (got(), said());
    t.say("OPEN QUESTION 1a: a click on a place reaches our window, and the game keeps the keyboard", has(&s, "rig click 1") && t.playing() && !has(&g, "press"), format!("app {s:?}, game {g:?}, in front {}", who()));
    t.fresh();
    go(BOX);
    click();
    wait(500);
    let s = said();
    t.say("OPEN QUESTION 1b: our window comes to the front after such a click", t.ours() && !has(&s, "rig lost"), format!("{s:?}, in front {}", who()));
    for c in ['A', 'B'] { combo(&[letter(c)]); wait(40) }
    combo(&[VK_RETURN]);
    wait(400);
    let (g, s) = (got(), said());
    t.say("typing lands in the box, and Enter gives the keyboard back", has(&s, "rig typed a") && has(&s, "rig typed b") && t.playing(), format!("{s:?}"));
    t.say("the game got none of it, and the overlay didn't open", !g.iter().any(|k| k.starts_with(['+', 'a'])) && !s.iter().any(|l| l.contains("overlay=true")), format!("{g:?}"));
    t.stuck("a box");

    t.fresh();
    go(TAKES);
    t.tell("hang 4000");
    go(OFF);
    click();
    let early = got();
    wait(1000);
    click();
    let late = got();
    t.say("OPEN QUESTION 2: with our window hung, clicks off every place reach the game, at once and later", has(&early, "press") && has(&late, "press"), format!("at once {early:?}, a second later {late:?}, in front {}", who()));
    wait(3500);
    t.fresh();
    go(TAKES);
    click();
    let s = said();
    t.say("after the hang the place works again and is drawn", has(&s, "rig click 1") && overlay_shows(t.pid), format!("{s:?}"));

    t.fresh();
    click();
    let g = got();
    t.say("a click beside the places is the game's", has(&g, "press") && has(&g, "let go") && t.playing(), format!("{g:?}"));
    if !all() { return t.tell("areas on") }
    go(TOLD);
    click();
    let (g, s) = (got(), said());
    t.say("a place that's only told of leaves the click to the game", has(&g, "press") && has(&s, "rig told 2 left"), format!("game {g:?}, app {s:?}"));

    t.fresh();
    button(true);
    go(TAKES);
    button(false);
    let (g, s) = (got(), said());
    t.say("a press begun in the game stays the game's over a place", has(&g, "press") && has(&g, "let go") && !has(&s, "rig click 1"), format!("game {g:?}, app {s:?}"));

    t.fresh();
    go(TAKES);
    t.tell("areas off");
    wait(200);
    click();
    let (g, s) = (got(), said());
    t.say("the list emptied under the mouse: the click is the game's", has(&g, "press") && !has(&s, "rig click 1"), format!("game {g:?}, app {s:?}"));
    t.tell("areas on");

    let into_box = |t: &mut Try| { t.fresh(); go(BOX); click(); wait(500); t.ours() };
    let up = into_box(t);
    go(OFF);
    wait(400);
    let s = said();
    t.say("the mouse leaving the box gives the keyboard back", up && has(&s, "rig lost") && t.playing(), format!("{s:?}, game in front {}", t.playing()));
    let up = into_box(t);
    to_front(other);
    wait(1500);
    let s = said();
    t.say("another program to the front while a box is open: the game isn't pulled forward", up && has(&s, "rig lost") && front() == other, format!("{s:?}, other in front {}", front() == other));
    t.fresh();
    keys(&[(letter('W'), true)]);
    go(BOX);
    click();
    wait(400);
    let waits = t.playing();
    keys(&[(letter('W'), false)]);
    wait(400);
    let g = got();
    t.say("a key held in the game comes up there before the box has the keyboard", waits && has(&g, "-W") && t.ours(), format!("{g:?}, ours in front {}", t.ours()));
    combo(&[VK_RETURN]);
    wait(400);
    t.stuck("a held key and a box");

    t.fresh();
    combo(&[VK_MENU]);
    wait(100);
    let (g, s) = (got(), said());
    t.say("Alt is told of and the game still gets it", has(&s, "rig alt true") && has(&s, "rig alt false") && has(&g, "+Alt") && has(&g, "-Alt"), format!("game {g:?}, app {s:?}"));

    for (what, at) in [("off every place", OFF), ("on a place", TAKES)] {
        t.fresh();
        go(at);
        wait(500);
        let (from, was) = (Instant::now(), cpu(t.pid));
        wait(5000);
        let share = (cpu(t.pid) - was).as_secs_f64() / from.elapsed().as_secs_f64() * 100.;
        t.say(&format!("no work with the list unchanged and the mouse still, {what}"), share < 1., format!("{share:.2} % of one core"));
    }
}

/// Our window gets no mouse of its own while you play: all of it is handed on.
pub fn handed_on(t: &mut Try) {
    t.tell("areas on");
    // `rig <what> at x,y`, a pixel off at most.
    let near = |l: &[String], what: &str, (x, y): (i32, i32)| l.iter().filter_map(|s| s.strip_prefix(what)?.strip_prefix(" at ")?.split_once(',')).any(|(a, b)| a.parse().is_ok_and(|a: i32| (a - x).abs() < 2) && b.parse().is_ok_and(|b: i32| (b - y).abs() < 2));
    t.fresh();
    go(TAKES);
    go((TAKES.0 + 41, TAKES.1 + 23));
    let over = pointer::now();
    let s = said();
    t.say("the mouse on a place is seen there, with the gold arrow as its pointer", has(&s, "rig hover 1 true") && over.starts_with("gold "), format!("{s:?}, the pointer {over}"));
    click();
    let s = said();
    t.say("a click lands where the mouse is", near(&s, "rig pressed 1", (TAKES.0 + 41, TAKES.1 + 23)) && has(&s, "rig let go 1"), format!("{s:?}"));
    mouse(MOUSEEVENTF_RIGHTDOWN, 0, 0, 0);
    wait(60);
    mouse(MOUSEEVENTF_RIGHTUP, 0, 0, 0);
    wait(100);
    for by in [120i32, -120] { mouse(MOUSEEVENTF_WHEEL, 0, 0, by as u32); wait(100) }
    let (g, s) = (got(), said());
    let at = (TAKES.0 + 41, TAKES.1 + 23);
    t.say("so do a right click and the wheel, up and down", near(&s, "rig right 1", at) && near(&s, "rig wheel 1 up", at) && near(&s, "rig wheel 1 down", at) && t.playing(), format!("app {s:?}, game {g:?}, in front {}", who()));
    go(OFF);
    let s = said();
    t.say("the mouse gone from the place is seen too", has(&s, "rig hover 1 false"), format!("{s:?}"));

    t.fresh();
    go(TAKES);
    button(true);
    go(OFF);
    button(false);
    // Who is told of its end is asked here, not how soon: while the app draws it hears of it later.
    let (mut s, until) = (vec![], Instant::now() + Duration::from_secs(1));
    loop {
        wait(100);
        s.extend(said());
        if has(&s, "rig let go outside 1") || Instant::now() > until { break }
    }
    let g = got();
    t.say("a drag from a place ends outside it for us, and the game gets nothing of it", has(&s, "rig let go outside 1") && !has(&g, "press") && !has(&g, "let go") && t.playing(), format!("app {s:?}, game {g:?}, in front {}", who()));
    click();
    let g = got();
    t.say("the next click there is the game's again", has(&g, "press") && has(&g, "let go"), format!("{g:?}"));
    t.fresh();
    mouse(MOUSEEVENTF_WHEEL, 0, 0, 120);
    wait(100);
    let s = said();
    t.say("the wheel beside the places isn't ours", !s.iter().any(|l| l.contains("wheel")), format!("{s:?}"));

    t.tell("moves");
    go(TAKES);
    button(true);
    // Well ahead of the place each time, as a quick hand is.
    for at in [(500, 300), (800, 420), (1100, 600)] { go(at) }
    button(false);
    wait(150);
    let (g, s) = (got(), said());
    t.say("a place dragged across the screen goes along to the end", s.iter().any(|l| near(std::slice::from_ref(&l.replace("dragged to", "dragged at")), "rig dragged", (1000, 550))) && !has(&s, "rig drag lost") && g.is_empty() && t.playing(), format!("app {s:?}, game {g:?}, in front {}", who()));
    go((1110, 610));
    click();
    let (g, s) = (got(), said());
    t.say("and takes clicks where it is now", has(&s, "rig click 1") && !has(&g, "press"), format!("app {s:?}, game {g:?}"));
    t.tell("areas on");

    t.fresh();
    go(TOLD);
    t.tell("takes on");
    click();
    let (g, s) = (got(), said());
    t.say("a place that starts taking clicks under a still mouse has the next one", has(&s, "rig click 2") && !has(&g, "press") && t.playing(), format!("app {s:?}, game {g:?}, in front {}", who()));
    t.tell("areas on");

    t.fresh();
    go(TAKES);
    button(true);
    t.tell("areas off");
    button(false);
    wait(100);
    go(OFF);
    click();
    let g = got();
    t.say("the place gone in the middle of a press leaves nothing behind", g.ends_with(&["press".into(), "let go".into()]), format!("{g:?}"));
    t.tell("areas on");
}

/// A line a click on the dock asks for, as Invite does, and getting the front back.
pub fn asked_by_a_click(t: &mut Try, other: HWND) {
    t.tell("areas on");
    let line = |s: &[String], how: &str| s.iter().filter(|l| l.starts_with("rig line ") && l.contains(how)).count();
    t.fresh();
    t.tell("says /invite Someone");
    go(TAKES);
    click();
    wait(900);
    let (g, s) = (got(), said());
    t.say("a click on a place that types a line: once, with the game in front all along", pastes(&g) == 1 && has(&g, "paste[/invite Someone]") && line(&s, "sent") == 1 && t.playing() && !s.iter().any(|l| l.contains("rig focus")), format!("app {s:?}, game {g:?}, in front {}", who()));
    t.stuck("a line asked for by a click");
    t.tell("areas on");

    // Nobody has the front after a click on another program's overlay that takes
    // clicks and refuses the front: the one way a player gets there (front.rs).
    let mut odd = Kill(Command::new(std::env::current_exe().unwrap()).arg("--odd").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().expect("the other program's overlay"));
    let _ = BufReader::new(odd.0.stdout.take().unwrap()).read_line(&mut String::new());
    // By a click, as a player: Windows doesn't let this program take the front back then.
    let into_the_game = || { go(OFF); click(); wait(300) };
    let nobody = |t: &mut Try, what: &str| {
        into_the_game();
        t.fresh();
        go((700, 550));
        click();
        go(OFF);
        got();
        said();
        let none = front().is_invalid();
        if !none { t.say(&format!("nobody in front for {what}"), false, format!("couldn't be brought about, in front {}", who())) }
        none
    };
    if nobody(t, "F5") {
        combo(&[VK_F5]);
        wait(1200);
        let (g, s) = (got(), said());
        t.say("nobody in front: F5 brings the game back and types its line once", pastes(&g) == 1 && has(&g, "paste[/hideout]") && t.playing(), format!("app {s:?}, game {g:?}, in front {}", who()));
        t.stuck("F5 with nobody in front");
    }
    t.tell("says /invite Someone");
    if nobody(t, "a click on a place") {
        go(TAKES);
        click();
        wait(1200);
        let (g, s) = (got(), said());
        t.say("nobody in front: a click on a place brings the game back and types its line once", pastes(&g) == 1 && has(&g, "paste[/invite Someone]") && line(&s, "sent") == 1 && t.playing(), format!("app {s:?}, game {g:?}, in front {}", who()));
        t.stuck("a click on a place with nobody in front");
    }
    t.tell("areas on");
    if nobody(t, "a line with no input") {
        t.tell("chat hello");
        let still = front().is_invalid();
        // The app asks for the front first, and tells once that is refused.
        let (from, mut s) = (Instant::now(), said());
        while !has(&s, "rig dropped hello") && from.elapsed() < Duration::from_millis(1000) { wait(10); s.extend(said()) }
        let mut g = got();
        into_the_game();
        wait(1000);
        g.extend(got());
        t.say("nobody in front: a line with no key or click behind it is dropped and told, and not typed later", has(&s, "rig dropped hello") && still && has(&g, "press") && pastes(&g) == 0 && !g.iter().any(|k| k.starts_with('+')) && t.playing(), format!("app {s:?}, game {g:?}, in front {}", who()));
    }
    // The refusal costs the hotkeys nothing.
    if nobody(t, "F5 after a refusal") {
        t.tell("chat hello");
        combo(&[VK_F5]);
        wait(1200);
        let (g, s) = (got(), said());
        t.say("nobody in front: F5 still works after such a line, and types only its own", pastes(&g) == 1 && has(&g, "paste[/hideout]") && t.playing(), format!("app {s:?}, game {g:?}, in front {}", who()));
        t.stuck("F5 after a refused line");
    }
    drop(odd);
    into_the_game();
    t.fresh();
    to_front(other);
    wait(400);
    got();
    t.tell("chat hello");
    wait(1000);
    let (g, s) = (got(), said());
    t.say("another program in front: a line doesn't pull the game over it", front() == other && g.is_empty(), format!("app {s:?}, game {g:?}, in front {}", who()));
}

pub fn alt(t: &mut Try, other: HWND) {
    t.tell("areas on");
    t.fresh();
    keys(&[(VK_MENU, true)]);
    wait(150);
    let early = overlay_shows(t.pid);
    wait(450);
    let held = overlay_shows(t.pid);
    keys(&[(VK_MENU, false)]);
    wait(250);
    let s = said();
    t.say("Alt held alone hides everything and lets it back", early && !held && overlay_shows(t.pid), format!("{s:?}"));
    t.stuck("Alt held alone, the game in front all along");
    keys(&[(VK_CONTROL, true), (VK_MENU, true)]);
    wait(600);
    let shows = overlay_shows(t.pid);
    keys(&[(VK_MENU, false), (VK_CONTROL, false)]);
    t.say("Ctrl and Alt together hide nothing", shows, "");
    wait(150);
    t.stuck("Ctrl and Alt, the game in front all along");
    // As Alt + Tab does it: this script takes the front from the game with Alt
    // down, so Windows gives the key-up to the other window, with or without us.
    t.fresh();
    keys(&[(VK_MENU, true)]);
    wait(600);
    to_front(other);
    wait(300);
    keys(&[(VK_MENU, false)]);
    wait(150);
    let o = std::mem::take(&mut *OTHER.lock().unwrap());
    to_front(t.game);
    wait(500);
    let (g, s) = (got(), said());
    t.say("Alt let go in another program doesn't leave it hidden", overlay_shows(t.pid), format!("{s:?}"));
    t.say("and that program got the key-up, the game nothing more", has(&o, "-Alt") && !g.iter().any(|k| k != "+Alt" && k != "again Alt"), format!("other {o:?}, game {g:?}"));
    combo(&[VK_MENU]);
    wait(150);
    t.stuck("Alt let go elsewhere and pressed once more in the game");
}
