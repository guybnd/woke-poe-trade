//! Plays the game's part and the player's: a window that answers Ctrl+C with an
//! item's text, real key presses, and a clock on the pixels of the screen.
//!
//! `press <title> <items folder> <shots folder> <log word> <ready ms> -- <app> [args]`
//! The app is started with its output read here; it's ready once a line has the
//! log word (or after `ready ms` for one that prints nothing). The log word
//! `launch` measures only the start instead: the check key is pressed every
//! 200 ms until something shows, which asks the same of any app.
//! The log word `measure` waits `ready ms`, checks every item `PRESS_PASSES`
//! times and prints a line of JSON for each: ms from the key press to the first
//! changed pixel, to the contents being readable (the picture is within a tenth
//! of its final one) and to the last changed pixel. `PRESS_BAND=x,width` is the
//! part of the screen it watches, top to bottom; without it, it prints where the
//! window appeared (`band`) and measures nothing.
//! The log word `keys` plays a player's hotkeys instead: the dock, All tools, a chat
//! command, a stash search and the wheel, and says of each whether the game got what
//! it should. It ends with an error when one didn't.
//! The log word `long` plays a long session: `PRESS_CHECKS` price checks, the dock
//! opened and shut, and a browser window opened and shut, with a line that starts
//! `LONG` for what the app holds after each part.
//! The log word `reads` shows saved screenshots as the game and presses the keys of
//! the on-screen reads: see `press/reads.rs` and tools/reads/run.mjs.
//! Each of these is a file of its own in `press/`; what they all use is `press/rig.rs`.
//! It takes the keyboard and mouse: only for a machine nobody is using.
#[path = "press/rig.rs"]
mod rig;
#[path = "press/measuring.rs"]
mod measuring;
#[path = "press/keys.rs"]
mod keys;
#[path = "press/long.rs"]
mod long;
#[path = "press/drive.rs"]
mod drive;
#[path = "press/reads.rs"]
mod reads;
mod eye;
mod pointer;
use eye::Eye;
#[allow(dead_code)]
mod shot;
use shot::tree;
use woke_desktop::shot::Rect;
use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmFlush, DwmGetWindowAttribute};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::DataExchange::*;
use windows::Win32::System::Memory::*;
use windows::Win32::System::ProcessStatus::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, w};
use {rig::*, measuring::*, keys::*, long::*, drive::*, reads::*};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    // How fast the screen can be read here. Opens nothing, keeps nothing.
    if a.get(1).is_some_and(|w| w == "probe") {
        unsafe { let _ = windows::Win32::UI::HiDpi::SetProcessDpiAwarenessContext(windows::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2); }
        println!("exact frame times: {}", Eye::new(1013, 601, 1440).exact());
        for (w, h) in [(601, 1440), (601, 300), (200, 1440), (601, 8), (8, 8)] {
            for op in [SRCCOPY | CAPTUREBLT, SRCCOPY] {
                let t = Instant::now();
                for _ in 0..30 { std::hint::black_box(grab_as(1013, 100.min(1440 - h), w, h, op)); }
                println!("{w}x{h} {}: {:.1} ms a picture", if op == SRCCOPY { "plain" } else { "with layered windows" }, t.elapsed().as_secs_f64() * 1000. / 30.);
            }
        }
        return
    }
    let cut = a.iter().position(|x| x == "--").expect("-- <app>");
    let (title, items, shots, word, wait) = (a[1].clone(), &a[2], a[3].clone(), a[4].clone(), a[5].parse::<u64>().unwrap());
    let mut files: Vec<_> = std::fs::read_dir(items).expect("items").flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|e| e == "txt")).collect();
    files.sort();
    std::fs::create_dir_all(&shots).unwrap();
    if touched() { println!("the mouse or keyboard was used"); std::process::exit(IN_USE) }
    let (tx, rx) = mpsc::channel();
    unsafe { let _ = windows::Win32::UI::HiDpi::SetProcessDpiAwarenessContext(windows::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2); }
    let (sw, sh) = unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) };
    std::thread::spawn(move || unsafe {
        let wide: Vec<u16> = title.encode_utf16().chain([0]).collect();
        let wc = WNDCLASSW { lpfnWndProc: Some(game), lpszClassName: w!("WokeGame"), hbrBackground: CreateSolidBrush(COLORREF(0x0040_3020)), ..Default::default() };
        RegisterClassW(&wc);
        let open = |title: PCWSTR| {
            let h = CreateWindowExW(Default::default(), w!("WokeGame"), title, WS_POPUP | WS_VISIBLE, 0, 0, sw, sh, None, None, None, None).unwrap();
            // Windows only lets the program with the newest key in front.
            press(&[(VK_MENU, true)]);
            let _ = SetForegroundWindow(h);
            press(&[(VK_CONTROL, true), (VK_CONTROL, false), (VK_MENU, false)]);
            GAME.store(h.0 as isize, Ordering::SeqCst);
            h
        };
        tx.send(open(PCWSTR(wide.as_ptr())).0 as isize).unwrap();
        THREAD.store(windows::Win32::System::Threading::GetCurrentThreadId(), Ordering::SeqCst);
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            let now = GAME.load(Ordering::SeqCst);
            match m.message {
                LEAVE | ENTER if m.hwnd.is_invalid() => {
                    if now != 0 { GAME.store(0, Ordering::SeqCst); let _ = DestroyWindow(HWND(now as *mut _)); }
                    if m.message == ENTER {
                        let wide: Vec<u16> = TITLE.lock().unwrap().encode_utf16().chain([0]).collect();
                        open(PCWSTR(wide.as_ptr()));
                    }
                    DONE.fetch_add(1, Ordering::SeqCst);
                }
                // Both answer by who is in front then: Windows may refuse.
                OTHER if m.hwnd.is_invalid() => {
                    let mut r = RECT::default();
                    if now != 0 && GetWindowRect(HWND(now as *mut _), &mut r).is_ok() {
                        if BESIDE.load(Ordering::SeqCst) == 0 {
                            RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(beside), lpszClassName: w!("WokeOther"), hbrBackground: CreateSolidBrush(COLORREF(0x0080_8080)), ..Default::default() });
                            // Over the overlay, which is over everything else: there it can be clicked.
                            if let Ok(h) = CreateWindowExW(WS_EX_TOPMOST, w!("WokeOther"), w!("Another program"), WS_POPUP | WS_VISIBLE, r.right - 340, r.bottom - 240, 300, 200, None, None, None, None) { BESIDE.store(h.0 as isize, Ordering::SeqCst) }
                        }
                        let _ = SetForegroundWindow(HWND(BESIDE.load(Ordering::SeqCst) as *mut _));
                    }
                    DONE.fetch_add(1, Ordering::SeqCst);
                }
                LIGHTS if m.hwnd.is_invalid() => {
                    *LIT.lock().unwrap() = [VK_CAPITAL, VK_NUMLOCK].iter().filter(|k| GetKeyState(k.0 as i32) & 1 != 0).map(|k| k.0).collect();
                    DONE.fetch_add(1, Ordering::SeqCst);
                }
                BACK_TO_GAME if m.hwnd.is_invalid() => {
                    if now != 0 { let _ = SetForegroundWindow(HWND(now as *mut _)); }
                    let was = BESIDE.swap(0, Ordering::SeqCst);
                    if was != 0 { let _ = DestroyWindow(HWND(was as *mut _)); }
                    DONE.fetch_add(1, Ordering::SeqCst);
                }
                _ => { DispatchMessageW(&m); }
            }
        }
    });
    let h = rx.recv().unwrap();
    // A game draws all the time. On a still screen Windows hands a picture over only
    // at the next change, so an app that keeps drawing would be read sooner.
    if std::env::var_os("PRESS_STILL").is_none() {
        std::thread::spawn(move || unsafe {
            let (a, b) = (CreateSolidBrush(COLORREF(0x0040_3020)), CreateSolidBrush(COLORREF(0x0050_4030)));
            // Out of a picture's way.
            let at = if std::env::var_os("READS").is_some() { RECT { left: 0, top: 0, right: 2, bottom: 2 } } else { RECT { left: sw - 60, top: sh - 60, right: sw - 20, bottom: sh - 20 } };
            for n in 0u64.. {
                let hwnd = HWND(GAME.load(Ordering::SeqCst) as *mut _);
                // No window: never the desktop.
                if hwnd.is_invalid() { std::thread::sleep(Duration::from_millis(20)); continue }
                let dc = GetDC(Some(hwnd));
                FillRect(dc, &at, if n % 2 == 0 { a } else { b });
                let _ = GdiFlush();
                ReleaseDC(Some(hwnd), dc);
                // Once a frame of the screen.
                if DwmFlush().is_err() { std::thread::sleep(Duration::from_millis(4)) }
            }
        });
    }
    // Neither the PC nor its screen goes to sleep meanwhile.
    unsafe { SetThreadExecutionState(0x8000_0003) };
    std::thread::sleep(Duration::from_millis(500));
    println!("screen {sw}x{sh}, stand-in in front: {}", unsafe { GetForegroundWindow() }.0 as isize == h);
    let start = Instant::now();
    let mut run = Command::new(&a[cut + 1]);
    // A made-up user's folder: the native app won't start for a test without one.
    if let (Some(kept), None) = (std::env::var_os("WOKE_NATIVE_KEPT"), std::env::var_os("WOKE_TEST_HOME")) {
        let home = std::path::absolute(kept).unwrap().join("user");
        std::fs::create_dir_all(&home).unwrap();
        run.env("WOKE_TEST_HOME", home);
    }
    // Hotkeys that are gone before the app asks for them: "Ctrl+Alt+J,Ctrl+D".
    let mut taken = 0;
    for k in std::env::var("PRESS_TAKE").unwrap_or_default().split(',').filter(|k| !k.is_empty()) { taken += 1; println!("taken {k}: {:?}", take(k, taken)) }
    // Only driven has the app words of ours to read: else it may share the input this one reads.
    if word == "drive" { run.stdin(Stdio::piped()); }
    let mut app = Kill(run.args(&a[cut + 2..]).stdout(Stdio::piped()).spawn().expect("app"));
    let pid = app.0.id();
    let (line, lines) = mpsc::channel();
    let out = BufReader::new(app.0.stdout.take().unwrap());
    std::thread::spawn(move || for l in out.lines().map_while(Result::ok) { places(&l); println!("  app: {l}"); let _ = line.send((Instant::now(), l)); });
    if word == "measure" {
        std::thread::sleep(Duration::from_millis(wait));
        println!("stand-in in front: {}", unsafe { GetForegroundWindow() }.0 as isize == h);
        let tag = std::env::var("PRESS_TAG").unwrap_or_default();
        let told = |when: &str| { let (set, own) = memory(pid); println!("{{{tag}\"memory\":\"{when}\",\"working\":{set},\"private\":{own}}}") };
        told("rest");
        let count = std::env::var("PRESS_SWEEP").ok().and_then(|n| n.parse().ok()).unwrap_or(0);
        let fine = if count > 0 && band().is_some() { sweep(&files, count, (sw, sh), h, pid) } else { measure(&files, &shots, (sw, sh), h, pid) };
        std::thread::sleep(Duration::from_secs(5));
        if fine { told("after") }
        drop(app);
        std::process::exit(if fine { 0 } else { IN_USE });
    }
    if word == "reads" {
        std::thread::sleep(Duration::from_millis(wait));
        let fine = reads(&shots, (sw, sh), h, pid);
        drop(app);
        std::process::exit(if fine { 0 } else { IN_USE });
    }
    // Steps from another program, one a line, answered with one line each.
    if word == "drive" {
        std::thread::sleep(Duration::from_millis(wait));
        let tell = app.0.stdin.take().expect("its input");
        drive(&shots, &mut app, &a[cut + 1..], tell, taken);
        drop(app);
        return
    }
    if word == "actions" {
        std::thread::sleep(Duration::from_millis(wait));
        let fine = actions(&shots, (sw, sh), h, pid);
        drop(app);
        std::process::exit(if fine { 0 } else { 1 });
    }
    if word == "launch" {
        *ITEM.lock().unwrap() = std::fs::read_to_string(&files[0]).unwrap();
        unsafe { let _ = SetCursorPos(sw * 3 / 4, sh / 2); }
        std::thread::sleep(Duration::from_millis(50));
        if !in_front(h, pid) { drop(app); std::process::exit(IN_USE) }
        let (x, w) = band().unwrap_or((0, sw * 2 / 3));
        let mut eye = Eye::new(x, w, sh);
        press(&[(VK_CONTROL, true)]);
        // The key every 100 ms until the app takes it, then hands off: another
        // press would start its check over.
        let shown = loop {
            if start.elapsed() > Duration::from_millis(wait) { break None }
            if !in_front(h, pid) { press(&[(VK_CONTROL, false)]); drop(app); std::process::exit(IN_USE) }
            let (asked, before) = (ASKED.load(Ordering::Relaxed), eye.look());
            press(&[(VIRTUAL_KEY(0x44), true), (VIRTUAL_KEY(0x44), false)]);
            let t = Instant::now();
            while t.elapsed() < Duration::from_millis(100) && ASKED.load(Ordering::Relaxed) == asked { std::thread::sleep(Duration::from_millis(1)); }
            if ASKED.load(Ordering::Relaxed) == asked { continue }
            let (seen, _) = eye.watch(t, &before, 600);
            // A dock or a loading note isn't the check: that covers most of the band.
            let Some((_, end)) = seen.last() else { continue };
            let changed = before.chunks_exact(4).zip(end.chunks_exact(4)).filter(|(a, b)| apart(&a[..3], &b[..3]) > 24).count();
            println!("launch: a check asked for, {} % of the ground it is looked for on changed", changed * 400 / before.len());
            if changed * 10 > before.len() / 4 { break readable(&before, &seen).map(|r| t - start + r) }
        };
        press(&[(VK_CONTROL, false)]);
        std::thread::sleep(Duration::from_millis(1500));
        save(&format!("{shots}/launch.png"));
        match shown { Some(t) => println!("launch: first check readable {:.0} ms after start", t.as_secs_f64() * 1000.), None => println!("launch: nothing on screen in {wait} ms") }
        return;
    }
    let ready = loop {
        let left = Duration::from_millis(wait).saturating_sub(start.elapsed());
        match lines.recv_timeout(left) { Ok((t, l)) if l.contains(if word == "keys" || word == "long" { "ready" } else { &word }) => break Some(t - start), Ok(_) => {} Err(_) => break None }
    };
    match ready { Some(t) => println!("ready {:.0} ms after start", t.as_secs_f64() * 1000.), None => println!("no \"{word}\" line in {wait} ms; going on") }
    std::thread::sleep(Duration::from_millis(1500));
    println!("stand-in in front: {}", unsafe { GetForegroundWindow() }.0 as isize == h);
    memory(pid);
    // Its places are read off a screen of that size; at any other it clicks beside them.
    if word == "keys" && ((sw, sh) != (1024, 768) || unsafe { windows::Win32::UI::HiDpi::GetDpiForWindow(HWND(h as *mut _)) } != 96) {
        println!("keys needs a 1024x768 screen at 100 %. On any other: node tools/drive/keys.mjs <1 or 2>, which asks the page for its places.");
        drop(app);
        std::process::exit(2);
    }
    if word == "keys" {
        let fine = play(&shots, &std::fs::read_to_string(&files[0]).unwrap(), (sw, sh), h, pid);
        drop(app);
        std::process::exit(if fine { 0 } else { 1 });
    }
    if word == "long" {
        let fine = long(&files, &shots, (sw, sh), h, pid);
        drop(app);
        std::process::exit(if fine { 0 } else { 1 });
    }
    let mut times = vec![];
    for (i, f) in files.iter().enumerate() {
        *ITEM.lock().unwrap() = std::fs::read_to_string(f).unwrap();
        // On the right half: the window stands left of the inventory.
        unsafe { let _ = SetCursorPos(sw * 3 / 4 + (i as i32 % 5) * 9, sh / 2); }
        std::thread::sleep(Duration::from_millis(150));
        // A strip across the screen's middle, away from the mouse.
        let strip = || grab(0, 60, sw * 2 / 3, 2);
        let before = strip();
        press(&[(VK_CONTROL, true)]);
        std::thread::sleep(Duration::from_millis(30));
        let t = Instant::now();
        press(&[(VIRTUAL_KEY(0x44), true), (VIRTUAL_KEY(0x44), false)]);
        let (mut first, mut last, mut seen) = (None, None, before.clone());
        while t.elapsed() < Duration::from_millis(900) {
            let now = strip();
            if now != seen { first.get_or_insert(t.elapsed()); last = Some(t.elapsed()); seen = now }
            std::thread::sleep(Duration::from_millis(1));
        }
        let name = f.file_stem().unwrap().to_string_lossy().into_owned();
        save(&format!("{shots}/{name}.png"));
        press(&[(VK_CONTROL, false)]);
        for _ in 0..10 {
            nudge(16, 16);
            std::thread::sleep(Duration::from_millis(8));
        }
        std::thread::sleep(Duration::from_millis(500));
        let gone = strip() == before;
        let ms = |d: Option<Duration>| d.map_or("never".into(), |d| format!("{:.0} ms", d.as_secs_f64() * 1000.));
        println!("{name}: first pixel {}, fully shown {}, closes on moving away: {gone}", ms(first), ms(last));
        if let Some(l) = last { times.push(l.as_secs_f64() * 1000.) }
    }
    memory(pid);
    let first = times.first().copied().unwrap_or(0.);
    times.sort_by(f64::total_cmp);
    if !times.is_empty() { println!("fully shown: first check {first:.0} ms, middle {:.0} ms, slowest {:.0} ms of {}", times[times.len() / 2], times[times.len() - 1], times.len()) }
}
