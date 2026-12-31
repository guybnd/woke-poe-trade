//! Every way of grabbing the screen, on this PC: how long, whether the pixels
//! are right, and whether what's over the window is in the picture. Opens a
//! window of its own with a picture it knows, and one over it.
//!
//! With WOKE_TITLE=<exact window title> it grabs that window instead and only
//! times it. Saves no picture.
#![cfg(windows)]
use std::sync::atomic::{AtomicI32, AtomicU32, Ordering};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX};
use windows::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};
use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForWindow, SetProcessDpiAwarenessContext};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, HSTRING, w};
use woke_capture::{Grab, Picture, Rect, Way, blank, may_go_without_border};

const WAYS: [Way; 3] = [Way::Window, Way::Desktop, Way::Gdi];
/// Moves all the time, as a game does: left out of what's compared.
const LIVE: i32 = 60;
/// The overlay: where, and its one colour (blue, green, red).
const OVER: Rect = Rect { x: 200, y: 150, w: 300, h: 200 };
const PINK: [u8; 3] = [200, 0, 250];
static TICK: AtomicU32 = AtomicU32::new(0);
static LAYER: AtomicI32 = AtomicI32::new(0);

/// The known picture: every pixel tells where it is.
fn at(x: i32, y: i32) -> [u8; 3] { [(x % 251) as u8, (y % 241) as u8, ((x / 7 + y / 5) % 199) as u8] }

unsafe extern "system" fn game(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        let mut r = RECT::default();
        match msg {
            WM_PAINT => {
                let mut ps = PAINTSTRUCT::default();
                let dc = BeginPaint(hwnd, &mut ps);
                let _ = GetClientRect(hwnd, &mut r);
                let (part, tick) = (ps.rcPaint, TICK.load(Ordering::Relaxed) as u8);
                let (w, h) = (part.right - part.left, part.bottom - part.top);
                if w > 0 && h > 0 {
                    let live = |x: i32, y: i32| x >= r.right - LIVE && y >= r.bottom - LIVE;
                    let data: Vec<u8> = (part.top..part.bottom).flat_map(|y| (part.left..part.right).flat_map(move |x| { let [b, g, r] = if live(x, y) { [tick, 255 - tick, 90] } else { at(x, y) }; [b, g, r, 255] })).collect();
                    let info = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
                    SetDIBitsToDevice(dc, part.left, part.top, w as u32, h as u32, 0, 0, 0, h as u32, data.as_ptr().cast(), &info, DIB_RGB_COLORS);
                }
                let _ = EndPaint(hwnd, &ps);
                LRESULT(0)
            }
            WM_TIMER => {
                TICK.fetch_add(1, Ordering::Relaxed);
                let _ = GetClientRect(hwnd, &mut r);
                let _ = InvalidateRect(Some(hwnd), Some(&RECT { left: r.right - LIVE, top: r.bottom - LIVE, ..r }), false);
                LRESULT(0)
            }
            WM_ERASEBKGND => LRESULT(1),
            WM_SIZE => { let _ = InvalidateRect(Some(hwnd), None, false); LRESULT(0) }
            WM_CLOSE => { let _ = DestroyWindow(hwnd); LRESULT(0) }
            WM_DESTROY => { PostQuitMessage(0); LRESULT(0) }
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
}
unsafe extern "system" fn over(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT { unsafe { DefWindowProcW(hwnd, msg, wp, lp) } }

/// Our own window and the one over it, on a thread of their own.
struct Scene { hwnd: isize, over: isize, thread: Option<std::thread::JoinHandle<()>> }
impl Scene {
    fn open(place: Rect, framed: bool) -> Scene {
        let (tell, told) = std::sync::mpsc::channel();
        let thread = std::thread::spawn(move || unsafe {
            let me = GetModuleHandleW(None).unwrap();
            let n = LAYER.fetch_add(1, Ordering::Relaxed);
            let (a, b) = (HSTRING::from(format!("woke-test-game-{n}")), HSTRING::from(format!("woke-test-over-{n}")));
            RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(game), hInstance: me.into(), lpszClassName: windows::core::PCWSTR(a.as_ptr()), ..Default::default() });
            RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(over), hInstance: me.into(), lpszClassName: windows::core::PCWSTR(b.as_ptr()), hbrBackground: CreateSolidBrush(COLORREF(u32::from_le_bytes([PINK[2], PINK[1], PINK[0], 0]))), ..Default::default() });
            let style = if framed { WS_OVERLAPPEDWINDOW } else { WS_POPUP };
            let g = CreateWindowExW(WS_EX_TOPMOST | WS_EX_NOACTIVATE, &a, w!("woke capture test"), style | WS_VISIBLE, place.x, place.y, place.w, place.h, None, None, Some(me.into()), None).unwrap();
            let mut c = POINT::default();
            let _ = ClientToScreen(g, &mut c);
            let o = CreateWindowExW(WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW, &b, w!("woke capture overlay"), WS_POPUP | WS_VISIBLE, c.x + OVER.x, c.y + OVER.y, OVER.w, OVER.h, Some(g), None, Some(me.into()), None).unwrap();
            SetLayeredWindowAttributes(o, COLORREF(0), 255, LWA_ALPHA).unwrap();
            SetTimer(Some(g), 1, 16, None);
            tell.send((g.0 as isize, o.0 as isize)).unwrap();
            let mut m = MSG::default();
            while GetMessageW(&mut m, None, 0, 0).as_bool() { let _ = TranslateMessage(&m); DispatchMessageW(&m); }
        });
        let (hwnd, over) = told.recv().unwrap();
        std::thread::sleep(Duration::from_millis(700));
        Scene { hwnd, over, thread: Some(thread) }
    }
    fn size(&self) -> (i32, i32) { inside(self.hwnd) }
}
impl Drop for Scene { fn drop(&mut self) { unsafe { let _ = PostMessageW(Some(HWND(self.hwnd as _)), WM_CLOSE, WPARAM(0), LPARAM(0)); } let _ = self.over; let _ = self.thread.take().unwrap().join(); } }

fn inside(hwnd: isize) -> (i32, i32) { let mut r = RECT::default(); unsafe { GetClientRect(HWND(hwnd as _), &mut r).unwrap() }; (r.right, r.bottom) }
fn line(mut v: Vec<f64>) -> String { v.sort_by(f64::total_cmp); if v.is_empty() { "none".into() } else { format!("median {:.1} slowest {:.1} ({} runs)", v[v.len() / 2], v[v.len() - 1], v.len()) } }
fn ms(from: Instant) -> f64 { from.elapsed().as_secs_f64() * 1e3 }
/// What this process holds, in MB.
fn held() -> f64 {
    let mut m = PROCESS_MEMORY_COUNTERS_EX { cb: size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32, ..Default::default() };
    unsafe { GetProcessMemoryInfo(GetCurrentProcess(), (&raw mut m).cast::<PROCESS_MEMORY_COUNTERS>(), m.cb).unwrap() };
    m.PrivateUsage as f64 / 1e6
}
/// CPU time used so far, in ms.
fn cpu() -> f64 {
    let mut t = [FILETIME::default(); 4];
    let [a, b, k, u] = &mut t;
    unsafe { GetProcessTimes(GetCurrentProcess(), a, b, k, u).unwrap() };
    [t[2], t[3]].iter().map(|f| ((f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64) as f64 / 1e4).sum()
}
/// The graphics card's share used over about 3 s: by us, and by Windows' own window drawing.
fn gpu() -> String {
    let ask = format!("$d=(Get-Process dwm).Id; $s=(Get-Counter '\\GPU Engine(*)\\Utilization Percentage' -MaxSamples 3).CounterSamples; foreach($p in {},$d){{ '{{0:N1}}' -f ((($s | Where-Object {{ $_.InstanceName -like \"pid_$($p)_*\" }}).CookedValue | Measure-Object -Sum).Sum/3) }}", std::process::id());
    let out = std::process::Command::new("powershell").args(["-NoProfile", "-Command", &ask]).output();
    out.ok().filter(|o| o.status.success()).map(|o| String::from_utf8_lossy(&o.stdout).split_whitespace().collect::<Vec<_>>().join("% ours, ") + "% Windows'").unwrap_or("not measured".into())
}

/// The part's pixels against the known picture: how many differ, and by how much at most.
fn wrong(p: &Picture, part: Rect, size: (i32, i32), skip_over: bool) -> (usize, u8) {
    let (mut n, mut most) = (0, 0);
    for (i, q) in p.data.as_chunks::<4>().0.iter().enumerate() {
        let (x, y) = (part.x + i as i32 % p.w, part.y + i as i32 / p.w);
        // Windows 11 rounds a framed window's corners.
        if x >= size.0 - LIVE && y >= size.1 - LIVE || x < 14 && y >= size.1 - 14 { continue }
        if skip_over && x >= OVER.x && x < OVER.x + OVER.w && y >= OVER.y && y < OVER.y + OVER.h { continue }
        let d = at(x, y).iter().zip(q).map(|(a, b)| a.abs_diff(*b)).max().unwrap();
        if d > 0 { n += 1; most = most.max(d) }
    }
    (n, most)
}
/// How far two pictures' colours are apart, on average.
fn apart(a: &Picture, b: &Picture) -> f64 { a.data.iter().zip(&b.data).map(|(a, b)| a.abs_diff(*b) as f64).sum::<f64>() / a.data.len().max(1) as f64 }
fn pink(p: &Picture) -> usize { p.data.as_chunks::<4>().0.iter().filter(|q| q[..3] == PINK).count() }

fn times(hwnd: isize, way: Way, what: &str, part: Rect) {
    let mut fails = vec![];
    let mut once = vec![];
    for _ in 0..10 {
        std::thread::sleep(Duration::from_millis(100));
        let from = Instant::now();
        match Grab::by(hwnd, &[way]).shot(part) { Ok(_) => once.push(ms(from)), Err(e) => fails.push(e) }
    }
    let mut g = Grab::by(hwnd, &[way]);
    let _ = g.shot(part);
    let mut open = vec![];
    for _ in 0..50 {
        std::thread::sleep(Duration::from_millis(100));
        let from = Instant::now();
        match g.shot(part) { Ok(_) => open.push(ms(from)), Err(e) => fails.push(e) }
    }
    println!("TIME {way:?} {what} {}x{}: set up and grab {} | kept open {}{}", part.w, part.h, line(once), line(open), if fails.is_empty() { String::new() } else { format!(" | FAILED {} times: {}", fails.len(), fails[0]) });
}
fn costs(hwnd: isize, way: Way, part: Rect) {
    let before = held();
    let mut g = Grab::by(hwnd, &[way]);
    if let Err(e) = g.shot(part) { println!("COST {way:?}: {e}"); return }
    let open = held();
    let look = |g: &mut Grab| { let (was, from) = (cpu(), Instant::now()); while ms(from) < 5000. { let _ = g.shot(part); std::thread::sleep(Duration::from_millis(400)) } (cpu() - was) / 50. };
    let busy = look(&mut g);
    // The window's own drawing is in all of these.
    let card = std::thread::scope(|s| { let c = s.spawn(gpu); while !c.is_finished() { let _ = g.shot(part); std::thread::sleep(Duration::from_millis(400)) } c.join().unwrap() });
    g.rest();
    std::thread::sleep(Duration::from_millis(500));
    let after = held();
    let was = cpu();
    std::thread::sleep(Duration::from_secs(5));
    println!("COST {way:?}: memory open +{:.0} MB, closed again +{:.0} MB | a look every 400 ms: CPU {busy:.1}% of a core, card {card} | closed: CPU {:.1}%, card {}", open - before, after - before, (cpu() - was) / 50., gpu());
}

#[test]
#[ignore]
fn all_ways() {
    unsafe { let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2); }
    let from = Instant::now();
    println!("ACCESS to capture a window without a border: {:?}, asked in {:.0} ms", may_go_without_border(), ms(from));
    if let Ok(title) = std::env::var("WOKE_TITLE") {
        let hwnd = unsafe { FindWindowW(None, &HSTRING::from(title.as_str())) }.expect("no window with that title").0 as isize;
        let (w, h) = inside(hwnd);
        println!("REAL {title:?}, inside {w}x{h}, dpi {}", unsafe { GetDpiForWindow(HWND(hwnd as _)) });
        // One way alone, as a scan looks: for the player to feel. WOKE_ONLY=Gdi, for 30 s.
        if let Ok(only) = std::env::var("WOKE_ONLY") {
            let way = WAYS.into_iter().find(|w| format!("{w:?}") == only).expect("Window, Desktop or Gdi");
            let (mut g, mut took, mut fails, from) = (Grab::by(hwnd, &[way]), vec![], 0, Instant::now());
            while ms(from) < 30_000. {
                let at = Instant::now();
                match g.shot(Rect { x: 0, y: 0, w, h }) { Ok(_) => took.push(ms(at)), Err(_) => fails += 1 }
                std::thread::sleep(Duration::from_millis(400).saturating_sub(at.elapsed()));
            }
            println!("ONLY {way:?}, whole window every 400 ms for 30 s: first {:.1}, {}, failed {fails}", took.first().unwrap_or(&0.), line(took.clone()));
            return;
        }
        let part = Rect { x: w * 27 / 1000, y: h * 142 / 1000, w: w * 26 / 100, h: h / 2 };
        for way in WAYS {
            times(hwnd, way, "whole window", Rect { x: 0, y: 0, w, h });
            times(hwnd, way, "a panel's place", part);
            println!("REAL {way:?}: {}", Grab::by(hwnd, &[way]).shot(part).map_or_else(|e| e, |p| if blank(&p) { "BLANK".into() } else { "a picture".into() }));
        }
        // Against today's picture of the same moment. The game moves and our overlay may be over it, so never quite 0.
        for way in WAYS {
            let (mut g, mut today) = (Grab::by(hwnd, &[way]), Grab::by(hwnd, &[Way::Gdi]));
            let all = Rect { x: 0, y: 0, w, h };
            let mean = g.shot(all).map(|p| [0, 1, 2].map(|c| p.data.iter().skip(c).step_by(4).map(|v| *v as u64).sum::<u64>() * 4 / p.data.len() as u64));
            let (was, from) = (cpu(), Instant::now());
            while ms(from) < 4000. { let _ = g.shot(all); std::thread::sleep(Duration::from_millis(400)) }
            println!("LOOK {way:?}: average colour (blue, green, red) {mean:?} | a look every 400 ms: CPU {:.1}% of a core", (cpu() - was) / ms(from) * 100.);
            let off = (0..5).filter_map(|_| { std::thread::sleep(Duration::from_millis(200)); Some(apart(&g.shot(all).ok()?, &today.shot(all).ok()?)) }).collect();
            println!("SAME {way:?} against Gdi, colours apart on average (of 255): {}", line(off));
        }
        let mut g = Grab::new(hwnd);
        let _ = g.shot(part);
        println!("REAL the app would use {:?}", g.used());
        return;
    }
    let mut bad = vec![];
    let mut screens: Vec<RECT> = vec![];
    unsafe extern "system" fn add(_: HMONITOR, _: HDC, r: *mut RECT, to: LPARAM) -> BOOL { unsafe { (*(to.0 as *mut Vec<RECT>)).push(*r) }; true.into() }
    unsafe { let _ = EnumDisplayMonitors(None, None, Some(add), LPARAM(&raw mut screens as isize)); }
    screens.sort_by_key(|r| (r.left, r.top) != (0, 0));
    println!("SCREENS {screens:?}");
    for (i, s) in screens.iter().enumerate() {
        for framed in [false, true] {
            let place = if framed { Rect { x: s.left + 60, y: s.top + 60, w: 1300, h: 800 } } else { Rect { x: s.left, y: s.top, w: s.right - s.left, h: s.bottom - s.top } };
            let scene = Scene::open(place, framed);
            let size = scene.size();
            let name = format!("screen {} {}", i + 1, if framed { "windowed" } else { "borderless" });
            println!("SCENE {name}: inside {}x{}, scaling {}%", size.0, size.1, unsafe { GetDpiForWindow(HWND(scene.hwnd as _)) } * 100 / 96);
            let whole = Rect { x: 0, y: 0, w: size.0, h: size.1 };
            let clear = Rect { x: 40, y: OVER.y + OVER.h + 20, w: 663, h: 300 };
            for way in WAYS {
                let mut g = Grab::by(scene.hwnd, &[way]);
                let checked = g.shot(whole).and_then(|all| Ok((all, g.shot(clear)?)));
                match checked {
                    Ok((all, part)) => {
                        let (n, d) = wrong(&all, whole, size, true);
                        let (n2, d2) = wrong(&part, clear, size, false);
                        let over = pink(&all);
                        println!("PIXELS {way:?} {name}: whole {n} wrong (by {d} at most), part {n2} wrong (by {d2} at most) | overlay in the picture: {}", if over == 0 { "no" } else { "YES" });
                        if n + n2 > 0 { bad.push(format!("{way:?} {name}: {} wrong pixels", n + n2)) }
                        if (over > 0) == (way == Way::Window) { bad.push(format!("{way:?} {name}: overlay {over} pixels")) }
                    }
                    Err(e) => { println!("PIXELS {way:?} {name}: FAILED {e}"); bad.push(format!("{way:?} {name}: {e}")) }
                }
                // Windows' yellow border would show on the screen round the window, not in the grab.
                if way == Way::Window && let Ok(seen) = Grab::by(scene.hwnd, &[Way::Gdi]).shot(whole) {
                    let edge = |x: i32, y: i32| x < 6 || y < 6 || x >= size.0 - 6 || y >= size.1 - 6;
                    let n = seen.data.as_chunks::<4>().0.iter().enumerate().filter(|(i, q)| { let (x, y) = (*i as i32 % size.0, *i as i32 / size.0); edge(x, y) && !(x >= size.0 - LIVE && y >= size.1 - LIVE || x < 14 && y >= size.1 - 14) && q[..3] != at(x, y) }).count();
                    println!("BORDER while it's open, {name}: {}", if n == 0 { "none".into() } else { format!("{n} pixels of the window's edge changed") });
                    if n > 0 { bad.push(format!("a border, {name}")) }
                }
            }
            if framed {
                // Resized while open: the next picture is right again.
                for way in WAYS {
                    let mut g = Grab::by(scene.hwnd, &[way]);
                    let _ = g.shot(clear);
                    let (w, h) = (1500 + 40 * way as i32, 900);
                    unsafe { SetWindowPos(HWND(scene.hwnd as _), None, 0, 0, w, h, SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE).unwrap() };
                    std::thread::sleep(Duration::from_millis(500));
                    let n = g.shot(clear).map(|p| wrong(&p, clear, scene.size(), false).0);
                    println!("RESIZED {way:?} {name}: {n:?} wrong");
                    if n != Ok(0) { bad.push(format!("{way:?} after a resize: {n:?}")) }
                }
            } else if i == 0 {
                for way in WAYS { times(scene.hwnd, way, "whole window", whole); times(scene.hwnd, way, "a panel's place", Rect { x: 40, y: 200, w: 663, h: 715 }) }
                for way in WAYS { costs(scene.hwnd, way, whole) }
            }
        }
    }
    println!("RESULT {}", if bad.is_empty() { "all right".into() } else { bad.join("\nRESULT ") });
    assert!(bad.is_empty());
}
