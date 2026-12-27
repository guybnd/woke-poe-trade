//! Other programs beside the game: back to the one the overlay was opened over, one in front of it, and another window of the same name.
use super::*;

/// Nothing of ours opens or stays over another program, and the game is the window the player went to.
/// Opened from the menu by the clock over another program: that one comes back as the overlay shuts, and not the game.
pub fn back_to_theirs(t: &mut Try, other: HWND) {
    let (sw, _) = screen();
    let second = window("A second program", (sw - 400, 100, 300, 200), false);
    // On the way to the menu by the clock the taskbar has the front, or the box of hidden icons.
    let tray = window_as("", (sw - 200, 400, 100, 100), "NotifyIconOverflowWindow");
    let opened = |t: &mut Try, from: HWND| {
        to_front(from);
        // No event tells of one that was minimised, in Wine: the app looks by itself every 220 ms.
        wait(500);
        if front() != from { return false }
        to_front(tray);
        wait(300);
        said();
        // A click on the real icon lets the app take the front: Windows gives that to the program whose icon it is. Nobody
        // clicks here, and without it Windows refuses until the app gets a hotkey of its own.
        if let Err(e) = unsafe { AllowSetForegroundWindow(t.pid) } { println!("NOTE the app couldn't be let through to the front as by a click on its icon: {e}") }
        t.tell("menu");
        let at = Instant::now();
        while !t.ours() && at.elapsed() < Duration::from_secs(3) { wait(20) }
        wait(400);
        t.ours()
    };
    let shut = |t: &mut Try, how: &str| {
        match how {
            "Escape" => for _ in 0..3 { if !t.ours() { break } combo(&[VK_ESCAPE]); wait(500) },
            "the overlay's key" => { combo(&[VK_SHIFT, VK_SPACE]); wait(700) }
            "the rescue key" => { combo(&[VK_CONTROL, VK_SHIFT, VK_MENU, VK_SPACE]); wait(700) }
            // Its thread stops for a while, and the app lets go by itself after a second.
            "a hang" => { t.tell_now("hang 2500"); wait(3500) }
            _ => { t.tell("shut"); wait(500) }
        }
    };
    let which = |h: HWND, game: HWND| if h == other { "the program" } else if h == second { "the second program" } else if h == game { "the game" } else { "neither" };
    for drawn in [false, true] {
        let dock = if drawn { "the dock drawn all game long" } else { "nothing drawn in play" };
        for how in ["Escape", "the overlay's key", "its own way", "the rescue key", "a hang"] {
            t.fresh();
            t.tell(if drawn { "areas on" } else { "areas off" });
            let up = opened(t, other);
            shut(t, how);
            let s = said();
            t.say(&format!("{dock}, shut by {how}: the program used before is back, and nothing of ours lies over it"), up && front() == other && !overlay_shows(t.pid), format!("it came up: {up}, in front {} ({}), ours on screen {}, app {s:?}", which(front(), t.game), who(), overlay_shows(t.pid)));
        }
        t.fresh();
        t.tell(if drawn { "areas on" } else { "areas off" });
        let up = opened(t, t.game);
        shut(t, "its own way");
        t.say(&format!("{dock}, opened there from the game: the game is back"), up && t.playing(), format!("it came up: {up}, in front {}", who()));

        for (gone, how) in [("minimised", SW_SHOWMINNOACTIVE), ("hidden", SW_HIDE)] {
            t.fresh();
            t.tell(if drawn { "areas on" } else { "areas off" });
            to_front(second);
            wait(200);
            let up = opened(t, other);
            unsafe { let _ = ShowWindow(other, how); }
            wait(300);
            let held = t.ours();
            shut(t, "its own way");
            let (at, s) = (front(), said());
            t.say(&format!("{dock}, that program {gone} meanwhile: nothing is brought up in its place"), up && held && which(at, t.game) == "neither" && !t.ours() && !overlay_shows(t.pid), format!("it came up: {up}, still ours then: {held}, in front {} ({}), app {s:?}", which(at, t.game), who()));
            unsafe { let _ = ShowWindow(other, SW_SHOWNOACTIVATE); }
            wait(200);
        }
        t.fresh();
        t.tell(if drawn { "areas on" } else { "areas off" });
        let up = opened(t, other);
        to_front(second);
        shut(t, "its own way");
        t.say(&format!("{dock}, gone on to a second program meanwhile: that one stays in front"), up && front() == second && !overlay_shows(t.pid), format!("it came up: {up}, in front {} ({})", which(front(), t.game), who()));
    }
    unsafe { for w in [second, tray] { let _ = PostMessageW(Some(w), WM_CLOSE, WPARAM(0), LPARAM(0)); } }
    t.fresh();
    combo(&[VK_CONTROL, letter('D')]);
    wait(700);
    combo(&[VK_ESCAPE]);
    wait(500);
    t.say("and a check opened over the game after all that goes back to the game", t.playing(), format!("in front {}", who()));
    t.stuck("the overlay opened over another program");
}
pub fn went_elsewhere(t: &mut Try, other: HWND, item: &std::path::Path) {
    t.fresh();
    *ITEM.lock().unwrap() = std::fs::read_to_string(item).unwrap();
    LAG.store(300, Ordering::Relaxed);
    combo(&[VK_MENU, letter('I')]);
    to_front(other);
    wait(1000);
    LAG.store(0, Ordering::Relaxed);
    let s = said();
    t.say("off to another program during a copy: nothing opens over it", front() == other && !overlay_shows(t.pid) && s.iter().any(|l| l.contains("is dropped: another program is in front")), format!("in front {}, app {s:?}", who()));
    t.tell("open");
    wait(500);
    t.say("nor does the overlay, asked for late", front() == other && !overlay_shows(t.pid), format!("in front {}", who()));
    t.tell("keys on");
    said();
    combo(&[VK_F9]);
    combo(&[letter('A')]);
    wait(300);
    let on = said();
    t.tell("keys off");
    said();
    combo(&[VK_F9]);
    combo(&[letter('A')]);
    wait(300);
    let off = said();
    let heard = |l: &[String], what: &str| l.iter().any(|x| x.contains(what));
    t.say("\"Log keys\" hears another program's keys only while it's on", heard(&on, "elsewhere key F9 down") && !heard(&off, "elsewhere"), format!("on {on:?}, off {off:?}"));
    t.say("\"Log keys\" doesn't name a letter that was typed", heard(&on, "elsewhere a key down") && !heard(&on, "key A "), format!("{on:?}"));

    t.fresh();
    combo(&[VK_CONTROL, letter('D')]);
    wait(1000);
    let up = overlay_shows(t.pid);
    to_front(other);
    wait(500);
    let gone = !overlay_shows(t.pid);
    to_front(t.game);
    wait(700);
    let (sw, sh) = screen();
    to_front(other);
    wait(300);
    OTHER.lock().unwrap().clear();
    go((sw - 250, sh - 200));
    click();
    let o = std::mem::take(&mut *OTHER.lock().unwrap());
    t.say("that program gets its clicks", has(&o, "press") && has(&o, "let go"), format!("{o:?}"));
    to_front(t.game);
    wait(500);
    t.say("a price check left open is gone after a trip to another program", up && gone && !overlay_shows(t.pid), format!("it was up: {up}, gone there: {gone}, {}", holds()));
    t.stuck("a price check");
    ITEM.lock().unwrap().clear();

    // Started twice: a window of the same name.
    t.fresh();
    let mut title = [0u16; 128];
    let n = unsafe { GetWindowTextW(t.game, &mut title) } as usize;
    let twin = window(&String::from_utf16_lossy(&title[..n]), (100, 100, 900, 600), true);
    to_front(twin);
    wait(800);
    got();
    combo(&[VK_F5]);
    wait(900);
    let (g, there) = (got(), front() == twin);
    t.say("a second window of the game: the hotkeys go with the player", there && pastes(&g) == 1, format!("game {g:?}, in front {}", who()));
    unsafe { let _ = PostMessageW(Some(twin), WM_CLOSE, WPARAM(0), LPARAM(0)); }
    wait(400);
    to_front(t.game);
    wait(2500);
    got();
    combo(&[VK_F5]);
    wait(900);
    let g = got();
    t.say("and back to the first one once that is closed", t.playing() && pastes(&g) == 1, format!("game {g:?}, in front {}", who()));
    t.stuck("two windows of the game");
}

/// What the game's own window heard, in `same_name`.
pub static TWIN: Mutex<Vec<String>> = Mutex::new(vec![]);
/// The copy of this program that is the game by its name. guard.exe knows it, and only it, and only as one of the run's own.
pub const TWIN_NAME: &str = "PathOfExile_WokeTest.exe";
pub const TWIN_AT: (i32, i32, i32, i32) = (100, 100, 900, 600);
pub fn twin(title: &str) {
    std::thread::spawn(|| { for _ in std::io::stdin().lines() {} std::process::exit(0) });
    println!("window {}", window(title, TWIN_AT, true).0 as isize);
    loop { for l in got() { println!("{l}") } wait(20) }
}
/// To a window as a player goes there: Windows is asked, and where it refuses the window is clicked. Never one of somebody else.
pub fn visit(h: HWND, at: (i32, i32)) -> bool {
    let there = || { let from = Instant::now(); while front() != h && from.elapsed() < Duration::from_millis(500) { wait(10) } front() == h };
    let _ = unsafe { SetForegroundWindow(h) };
    if !there() {
        go(at);
        if unsafe { WindowFromPoint(POINT { x: at.0, y: at.1 }) } != h { return false }
        click();
    }
    there()
}
/// Whether a window of the app's lies over just this part of the screen.
pub fn lies_over(pid: u32, at: (i32, i32, i32, i32)) -> bool {
    struct Look { pid: u32, at: (i32, i32, i32, i32), found: bool }
    unsafe extern "system" fn one(h: HWND, l: LPARAM) -> BOOL {
        let look = unsafe { &mut *(l.0 as *mut Look) };
        let mut r = RECT::default();
        unsafe { if owner(h) == look.pid && IsWindowVisible(h).as_bool() && !cloaked(h) && GetWindowRect(h, &mut r).is_ok() && (r.left, r.top, r.right - r.left, r.bottom - r.top) == look.at { look.found = true } }
        true.into()
    }
    let mut look = Look { pid, at, found: false };
    unsafe { let _ = EnumWindows(Some(one), LPARAM(&mut look as *mut _ as isize)); }
    look.found
}
/// Two windows of the game's name, and only one is a program of the game's, by its file's name: the stand-in is
/// the other, as a folder's window would be.
pub fn same_name(t: &mut Try) {
    t.tell("restore on");
    t.fresh();
    let folder = std::path::absolute(std::env::var_os("WOKE_NATIVE_KEPT").expect("WOKE_NATIVE_KEPT")).unwrap();
    let file = folder.join(TWIN_NAME);
    std::fs::copy(std::env::current_exe().unwrap(), &file).expect("a copy of this program");
    let mut title = [0u16; 128];
    let n = unsafe { GetWindowTextW(t.game, &mut title) } as usize;
    let mut game = Kill(Command::new(&file).args(["--twin", &String::from_utf16_lossy(&title[..n])]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().expect("the game's own program"));
    let mut out = BufReader::new(game.0.stdout.take().unwrap());
    let mut first = String::new();
    let _ = out.read_line(&mut first);
    let own = first.trim().strip_prefix("window ").and_then(|n| n.parse::<isize>().ok()).map(|n| HWND(n as *mut _));
    std::thread::spawn(move || for l in out.lines().map_while(Result::ok) { TWIN.lock().unwrap().push(l) });
    let heard = || std::mem::take(&mut *TWIN.lock().unwrap());
    // Beside the game's own window, on the stand-in alone.
    let beside = (1150, 750);
    if let Some(own) = own && visit(own, (400, 400)) {
        wait(900);
        (heard(), got(), said());
        combo(&[VK_F5]);
        wait(900);
        let (h, g, s) = (heard(), got(), said());
        t.say("the game's own window comes to the front: F5 types its line there, once", front() == own && pastes(&h) == 1 && has(&h, "paste[/hideout]") && g.is_empty(), format!("the game {h:?}, the folder {g:?}, app {s:?}, in front {}", who()));
        combo(&[VK_SHIFT, VK_SPACE]);
        wait(800);
        let (ours, over) = (t.ours(), lies_over(t.pid, TWIN_AT));
        t.say("and the overlay opens over just that window", ours && over, format!("in front {}, over it {over}", who()));
        combo(&[VK_SHIFT, VK_SPACE]);
        wait(800);
        t.say("and gives the keyboard back to it", front() == own, format!("in front {}", who()));
        if visit(t.game, beside) {
            wait(900);
            (heard(), got(), said());
            combo(&[VK_F5]);
            wait(700);
            combo(&[VK_SHIFT, VK_SPACE]);
            wait(800);
            let (h, g, s) = (heard(), got(), said());
            // It has the keys themselves, so they were pressed and nobody took them.
            t.say("the folder of the same name comes to the front: no hotkey works there and no overlay opens", t.playing() && has(&g, "+F5") && has(&g, "+Space") && pastes(&g) == 0 && h.is_empty() && !s.iter().any(|l| l.starts_with("hotkey ")) && !lies_over(t.pid, TWIN_AT) && !overlay_shows(t.pid), format!("the folder {g:?}, the game {h:?}, app {s:?}, in front {}", who()));
            if visit(own, (400, 400)) {
                wait(900);
                (heard(), got());
                combo(&[VK_F5]);
                wait(900);
                let (h, g) = (heard(), got());
                t.say("back in the game's own window they work again", pastes(&h) == 1 && g.is_empty(), format!("the game {h:?}, the folder {g:?}"));
            } else { t.say("back to the game's own window", false, format!("in front {}", who())) }
        } else { println!("UNPROVEN the folder's window couldn't be brought to the front, which is {}", who()) }
    } else { println!("UNPROVEN the game's own window couldn't be brought to the front: {}, in front {}", first.trim(), who()) }
    drop(game.0.stdin.take());
    let from = Instant::now();
    while matches!(game.0.try_wait(), Ok(None)) && from.elapsed() < Duration::from_secs(5) { wait(50) }
    drop(game);
    // No other window has the name now, so the app goes back to this one.
    visit(t.game, beside);
    wait(2500);
    let _ = std::fs::remove_file(&file);
    t.stuck("the game and a folder of its name");
}

pub fn back(t: &mut Try, item: &std::path::Path) {
    let side = || { mouse(MOUSEEVENTF_XDOWN, 0, 0, 1); wait(40); mouse(MOUSEEVENTF_XUP, 0, 0, 1); wait(400) };
    t.fresh();
    t.tell("areas off");
    // The last check's "no item" note stays for 4 s, hidden panels or not.
    let from = Instant::now();
    while overlay_shows(t.pid) && from.elapsed() < Duration::from_secs(8) { wait(100) }
    t.say("nothing of ours is on screen once the last note is gone", !overlay_shows(t.pid), format!("after {} ms, {}", from.elapsed().as_millis(), holds()));
    said();
    t.tell("hide");
    let s = said();
    t.say("hide all keeps its note on screen in the game", overlay_shows(t.pid) && t.playing() && s.iter().any(|l| l.contains("hidden=true")), format!("{s:?}"));
    t.tell("hide");
    wait(200);
    let s = said();
    t.say("and nothing once it's pressed again", !overlay_shows(t.pid), format!("{s:?}, {}", holds()));
    t.fresh();
    *ITEM.lock().unwrap() = std::fs::read_to_string(item).unwrap();
    combo(&[VK_SHIFT, VK_SPACE]);
    wait(700);
    let open = t.ours();
    go(OFF);
    // The stand-in is a dark blue, darkened a little by the overlay. Black: the window hides the game.
    let beside = shot::read(woke_desktop::shot::Rect { x: OFF.0 + 40, y: OFF.1, w: 1, h: 1 });
    t.say("the game shows beside the open overlay", open && beside.as_ref().is_ok_and(|p| p[0] >= 0x20 && p[0] > p[2]), format!("{beside:?}"));
    side();
    t.say("the mouse's Back beside everything goes back to the game", open && t.playing(), format!("game in front {}", t.playing()));
    let up = said().iter().any(|l| l.contains("panicked"));
    let runs = t.app.0.try_wait().is_ok_and(|e| e.is_none());
    t.say("no crash", !up && runs, "");
}
