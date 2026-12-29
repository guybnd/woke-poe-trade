//! Tries the game's own actions, the dock's places and Alt on a real PC, with a
//! window that stands in for the game and one for another program.
//!
//! `acts <title> <items folder> -- <woke-app.exe> --log --offline --title <title> --rig --key "item-check.hotkey=Alt + I"`
//!
//! A line for each check: PASS or FAIL, and what was seen. NOTE is for a person
//! to judge. It ends with an error when one failed.
//! With `--serve` before the title it waits for `part <name>` on its input, one of
//! `PARTS`, and answers `## end <name> rested`, or why the next one needs a fresh
//! start: tools/test/run.mjs plays it that way. `--no-files` leaves the game's files out.
//! PoE 2 starts the app once more at the end, with the game's files missing, and
//! leaves pictures `out/toolkit-*.png` of the icon that says so.
//! What a part does is in `acts/`, one file for each subject; what they all use is `acts/rig.rs`.
//! It takes the keyboard, the mouse and the clipboard for two to four minutes:
//! only for a PC nobody is using, and never with the game open.
#[path = "acts/rig.rs"]
mod rig;
#[path = "acts/dock.rs"]
mod dock;
#[path = "acts/lines.rs"]
mod lines;
#[path = "acts/items.rs"]
mod items;
#[path = "acts/check_twice.rs"]
mod check_twice;
#[path = "acts/hung.rs"]
mod hung;
#[path = "acts/refused.rs"]
mod refused;
#[path = "acts/programs.rs"]
mod programs;
#[path = "acts/toolkit.rs"]
mod toolkit;
#[path = "acts/fast.rs"]
mod fast;
mod pointer;
#[allow(dead_code)]
mod shot;
use std::collections::BTreeSet;
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicI64, AtomicU32, AtomicU64, Ordering};
use std::sync::{Mutex, mpsc};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::*;
use windows::Win32::System::DataExchange::*;
use windows::Win32::System::Memory::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, PCWSTR, w};
use {rig::*, dock::*, lines::*, items::*, check_twice::*, hung::*, refused::*, programs::*, toolkit::*, fast::*};

/// This program once more, as another program's overlay that takes clicks and
/// refuses the front. Gone when the first one is.
fn odd() {
    std::thread::spawn(|| { for _ in std::io::stdin().lines() {} std::process::exit(0) });
    unsafe {
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(seen), lpszClassName: w!("WokeActsOdd"), hbrBackground: windows::Win32::Graphics::Gdi::CreateSolidBrush(COLORREF(0x0080_4020)), hCursor: LoadCursorW(None, IDC_ARROW).unwrap(), ..Default::default() });
        let h = CreateWindowExW(WS_EX_TOPMOST, w!("WokeActsOdd"), w!("Another program's overlay"), WS_POPUP, 600, 500, 200, 100, None, None, None, None).unwrap();
        SetWindowLongPtrW(h, GWL_USERDATA, 2);
        let _ = ShowWindow(h, SW_SHOWNOACTIVATE);
        println!("ready");
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() { DispatchMessageW(&m); }
    }
}
/// Settings of a new player for this run, with the game's log and settings file
/// where they're said to be: there from fixtures, or missing. Never the player's own.
fn profile(poe2: bool, files: bool) -> std::path::PathBuf {
    let base = std::env::var_os("WOKE_NATIVE_KEPT").expect("WOKE_NATIVE_KEPT, see tools/stand-in.md");
    let dir = std::path::absolute(base).unwrap().join(match (poe2, files) { (false, _) => "poe1", (true, true) => "poe2", (true, false) => "poe2-no-files" });
    std::fs::create_dir_all(dir.join("apt-data")).unwrap();
    let (log, config) = (dir.join("Client.txt"), dir.join("game.ini"));
    if files {
        // The game's start, and no area: that would bring icons of its own.
        let ours = if poe2 { "poe2_production" } else { "PoE release" };
        let lines: String = include_str!("../../../../../testing/fixtures/client-logs/version-lines.txt").lines().filter(|l| !l.starts_with('#') && l.contains(ours)).map(|l| format!("{l}\r\n")).collect();
        assert!(!lines.is_empty());
        std::fs::write(&log, lines).unwrap();
        std::fs::write(&config, "[DISPLAY]\r\nborderless_windowed_fullscreen=true\r\nfullscreen=false\r\n[ACTION_KEYS]\r\nuse_flask_in_slot1=49\r\n").unwrap();
    } else { assert!(!log.exists() && !config.exists()) }
    let game = if poe2 { woke_settings::Game::Poe2 } else { woke_settings::Game::Poe1 };
    let mut c = woke_settings::Book::of(game).default.clone();
    let at = if poe2 {
        if !c["woke"].is_object() { c["woke"] = serde_json::json!({}) }
        if !c["woke"]["poe2"].is_object() { c["woke"]["poe2"] = serde_json::json!({}) }
        &mut c["woke"]["poe2"]
    } else { &mut c };
    at["clientLog"] = log.to_str().unwrap().into();
    at["gameConfig"] = config.to_str().unwrap().into();
    // Its icon is over the game all along, and "nothing of ours shows" couldn't be told.
    if !c["woke"].is_object() { c["woke"] = serde_json::json!({}) }
    c["woke"]["dock"] = serde_json::json!({ "x": 50, "y": 92, "centred": true, "vertical": false, "peeks": true, "noPeek": [], "hidden": ["net-worth", "loot-filter"], "dismissed": {} });
    // Item keys of each kind beside Alt + F: a check that leaves the game the keyboard, and two with one more key held.
    for w in c["widgets"].as_array_mut().unwrap() {
        match w["wmType"].as_str() {
            Some("price-check") => (w["hotkey"], w["hotkeyHold"]) = ("Q".into(), "Alt".into()),
            Some("item-check") => (w["wikiKey"], w["poedbKey"]) = ("Ctrl + Alt + W".into(), "Alt + Shift + J".into()),
            _ => {}
        }
    }
    std::fs::write(dir.join("apt-data/config.json"), c.to_string()).unwrap();
    dir
}
/// The app, once it's ready and its first unseen drawings and notes are over.
fn start(app: &[String], kept: &std::path::Path) -> Kill {
    said();
    HOLDS.lock().unwrap().clear();
    DOCK.lock().unwrap().clear();
    // A made-up user's folder: the app won't start for a test without one.
    let home = std::env::var_os("WOKE_TEST_HOME").map_or_else(|| kept.join("user"), std::path::PathBuf::from);
    std::fs::create_dir_all(&home).unwrap();
    let mut app = Kill(Command::new(&app[0]).args(&app[1..]).env("WOKE_NATIVE_KEPT", kept).env("WOKE_TEST_HOME", home).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().expect("app"));
    let out = BufReader::new(app.0.stdout.take().unwrap());
    std::thread::spawn(move || for l in out.lines().map_while(Result::ok) {
        println!("  app: {l}");
        if l.starts_with("window kept up by: ") { *HOLDS.lock().unwrap() = l.clone() }
        if l.starts_with("dock over the game: ") { *DOCK.lock().unwrap() = l.clone() }
        SAID.lock().unwrap().push(l)
    });
    let from = Instant::now();
    while !SAID.lock().unwrap().iter().any(|l| l == "ready") {
        if let Ok(Some(end)) = app.0.try_wait() { wait(200); eprintln!("The app ended before it was ready: {end}"); std::process::exit(2) }
        if from.elapsed() > Duration::from_secs(90) { eprintln!("The app never said it's ready."); drop(app); std::process::exit(2) }
        wait(100)
    }
    wait(8000);
    app
}

/// Windows never tells the raw keyboard of a press that is a hotkey (desktop/src/quick.rs). Wine does, which hid faults.
const AS_WINDOWS: &str = "hotkeys-only on";
/// Every part runs so. `WOKE_RAW_DOWNS`: as Wine has it, one more run.
fn usual() -> &'static str { if std::env::var_os("WOKE_RAW_DOWNS").is_some() { "hotkeys-only off" } else { AS_WINDOWS } }

type Part = fn(&mut Try, HWND, &[std::path::PathBuf]);
/// Each stands by itself. The last one needs a start of its own.
const PARTS: [(&str, Part); 26] = [
    ("dock-places", |t, other, _| places(t, other)),
    ("dock-mouse", |t, _, _| handed_on(t)),
    ("dock-lines", |t, other, _| asked_by_a_click(t, other)),
    ("alt-see-through", |t, other, _| alt(t, other)),
    ("game-typing", |t, other, _| typing(t, other)),
    ("game-lines", |t, other, _| lines_close_together(t, other)),
    ("item-keys", |t, _, files| items(t, files)),
    ("item-keys-late", |t, other, files| items_late(t, other, files)),
    ("refused-front", |t, other, files| { refused(t, other); refused_check(t, other, &files[0]) }),
    ("refused-by-windows", |t, other, files| refused_by_windows(t, other, &files[0])),
    ("hung-open", |t, _, _| hung_open(t)),
    ("hung-check", |t, _, files| hung_check(t, &files[0])),
    ("hung-alone", |t, _, _| hung_alone(t)),
    ("hung-item", |t, _, files| hung_item(t, &files[0])),
    ("hung-play", |t, other, files| hung_play(t, other, &files[0])),
    ("hung-game", |t, other, files| hung_others(t, other, &files[0])),
    ("nothing-to-show", |t, _, files| nothing_to_show(t, &files[0])),
    ("quick-tap", |t, other, files| quick_tap(t, other, &files[0])),
    ("check-key-twice", |t, _, files| check_key_twice(t, files)),
    ("held-as-it-opens", |t, _, files| held_as_it_opens(t, &files[0])),
    ("fast-keys", |t, _, files| fast_keys(t, &files[0])),
    ("same-name", |t, _, _| same_name(t)),
    ("other-program", |t, other, files| went_elsewhere(t, other, &files[0])),
    ("back-to-theirs", |t, other, _| back_to_theirs(t, other)),
    ("hide-and-back", |t, _, files| back(t, &files[0])),
    ("toolkit-no-files", |t, _, _| toolkit(t)),
];
/// Parts as they're asked for, until the input ends.
fn serve(t: &mut Try, other: HWND, files: &[std::path::PathBuf]) {
    println!("## ready");
    for line in std::io::stdin().lines().map_while(Result::ok) {
        let Some(id) = line.strip_prefix("part ") else { continue };
        let Some((_, part)) = PARTS.iter().find(|p| p.0 == id) else { println!("## end {id} unknown"); continue };
        t.tell(usual());
        part(t, other, files);
        println!("## end {id} {}", t.rest().err().unwrap_or("rested".into()));
    }
}

fn main() {
    let mut a: Vec<String> = std::env::args().skip(1).collect();
    let mut flag = |f: &str| { let on = a.first().is_some_and(|x| x == f); if on { a.remove(0); } on };
    let (serves, no_files) = (flag("--serve"), flag("--no-files"));
    if a.first().is_some_and(|x| x == "--odd") { unsafe { let _ = windows::Win32::UI::HiDpi::SetProcessDpiAwarenessContext(windows::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2); } return odd() }
    if a.first().is_some_and(|x| x == "--twin") { unsafe { let _ = windows::Win32::UI::HiDpi::SetProcessDpiAwarenessContext(windows::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2); } return twin(&a[1]) }
    let cut = a.iter().position(|x| x == "--").expect("-- <app>");
    let mut files: Vec<_> = std::fs::read_dir(&a[1]).expect("items folder").flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|e| e == "txt")).collect();
    files.sort();
    unsafe { let _ = windows::Win32::UI::HiDpi::SetProcessDpiAwarenessContext(windows::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2); }
    for real in [w!("Path of Exile"), w!("Path of Exile 2")] {
        if unsafe { FindWindowW(None, real) }.is_ok_and(|h| !h.is_invalid()) { eprintln!("The game is open: close it first."); std::process::exit(2) }
    }
    let (sw, sh) = screen();
    if sw < 1280 || sh < 800 { eprintln!("The screen has to be 1280x800 or more."); std::process::exit(2) }
    let other = window("Another program", (sw - 400, sh - 300, 300, 200), false);
    let game = window(&a[0], (0, 0, sw, sh), true);
    to_front(game);
    wait(500);
    let poe2 = a[0].ends_with('2');
    let app = start(&a[cut + 1..], &profile(poe2, !no_files));
    let pid = app.0.id();
    let mut t = Try { game, app, pid, fine: true };
    t.fresh();
    if serves {
        if t.playing() { serve(&mut t, other, &files) } else { println!("## in use, in front {}", who()) }
        drop(t);
        std::process::exit(0)
    }
    if !t.playing() { println!("FAIL the stand-in doesn't come to the front: is somebody using the PC?"); t.fine = false } else {
        for (_, part) in &PARTS[..PARTS.len() - 1] { t.tell(usual()); part(&mut t, other, &files) }
    }
    t.fresh();
    let mut fine = t.fine;
    drop(t);
    if poe2 {
        wait(1000);
        let app = start(&a[cut + 1..], &profile(true, false));
        let pid = app.0.id();
        let mut t = Try { game, app, pid, fine };
        toolkit(&mut t);
        fine = t.fine;
    }
    println!("{}", if fine { "ALL PASS" } else { "SOME FAILED" });
    std::process::exit(if fine { 0 } else { 1 });
}
