//! How long grabbing the screen takes, done as today's app does it
//! (main/native/overlay-window windows.c), alone and with a look at it.
#![cfg(windows)]
use std::ffi::c_void;
use std::time::{Duration, Instant};
use woke_screen::image::{Image, Rect};
use woke_screen::ocr::Ocr;
use woke_screen::{runes, scan, tooltip::Look};

type H = *mut c_void;
#[repr(C)]
struct Info { size: u32, width: i32, height: i32, planes: u16, bits: u16, compression: u32, bytes: u32, more: [i32; 2], used: u32, important: u32, colors: u32 }
#[link(name = "user32")]
unsafe extern "system" {
    fn SetProcessDPIAware() -> i32;
    fn GetSystemMetrics(what: i32) -> i32;
    fn GetDesktopWindow() -> H;
    fn GetDC(window: H) -> H;
    fn ReleaseDC(window: H, dc: H) -> i32;
}
#[link(name = "gdi32")]
unsafe extern "system" {
    fn CreateCompatibleDC(dc: H) -> H;
    fn CreateDIBSection(dc: H, info: *const Info, usage: u32, bits: *mut *mut u8, section: H, offset: u32) -> H;
    fn SelectObject(dc: H, o: H) -> H;
    fn BitBlt(to: H, x: i32, y: i32, w: i32, h: i32, from: H, from_x: i32, from_y: i32, how: u32) -> i32;
    fn DeleteDC(dc: H) -> i32;
    fn DeleteObject(o: H) -> i32;
}

fn grab(r: Rect) -> Image {
    let bytes = (r.w * r.h * 4) as usize;
    let info = Info { size: 40, width: r.w, height: -r.h, planes: 1, bits: 32, compression: 0, bytes: bytes as u32, more: [0; 2], used: 0, important: 0, colors: 0 };
    let mut data = Vec::with_capacity(bytes);
    unsafe {
        let window = GetDesktopWindow();
        let from = GetDC(window);
        let to = CreateCompatibleDC(from);
        let mut bits = std::ptr::null_mut();
        let bmp = CreateDIBSection(from, &info, 0, &mut bits, std::ptr::null_mut(), 0);
        assert!(!bmp.is_null(), "no picture to copy into");
        let was = SelectObject(to, bmp);
        assert_ne!(BitBlt(to, 0, 0, r.w, r.h, from, r.x, r.y, 0x00CC_0020), 0, "the copy failed");
        data.extend_from_slice(std::slice::from_raw_parts(bits, bytes));
        SelectObject(to, was);
        DeleteDC(to);
        ReleaseDC(window, from);
        DeleteObject(bmp);
    }
    Image { w: r.w, h: r.h, data: data.into() }
}

fn line(mut v: Vec<f64>) -> String { v.sort_by(f64::total_cmp); format!("median {:.1} ms, slowest {:.1} ms ({} runs)", v[v.len() / 2], v[v.len() - 1], v.len()) }
fn times(n: usize, wait: u64, mut f: impl FnMut()) -> String {
    line((0..n).map(|_| { std::thread::sleep(Duration::from_millis(wait)); let from = Instant::now(); f(); from.elapsed().as_secs_f64() * 1e3 }).collect())
}

/// Reads nothing off the screen but its size and the times; saves no picture.
/// WOKE_WAIT: ms between looks (100).
#[test]
#[ignore]
fn how_long_a_capture_takes() {
    let wait = std::env::var("WOKE_WAIT").ok().and_then(|v| v.parse().ok()).unwrap_or(100);
    let (w, h) = unsafe { SetProcessDPIAware(); (GetSystemMetrics(0), GetSystemMetrics(1)) };
    let whole = Rect { x: 0, y: 0, w, h };
    let panel = runes::region(w, h);
    let first = grab(whole);
    println!("CAPTURE screen {w}x{h}, {} colours in the picture's first rows", first.data.as_chunks::<4>().0.iter().take(w as usize * 50).collect::<std::collections::HashSet<_>>().len());
    println!("CAPTURE whole screen: {}", times(50, wait, || { std::hint::black_box(grab(whole)); }));
    if panel.w > 0 { println!("CAPTURE Expedition panel's place, {}x{}: {}", panel.w, panel.h, times(50, wait, || { std::hint::black_box(grab(panel)); })) }
    let ocr = Ocr::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../renderer/public/data/ocr/poe.traineddata"));
    ocr.warm().unwrap();
    let mut found = None;
    println!("CAPTURE whole screen and a read: {}", times(50, wait, || {
        let img = grab(whole);
        let seen = scan::runeshape(&img, &Look { cursor: (w / 2, h / 2), instant: true, origin: (0, 0), ref_h: h, whole: false, stable: None, last_read: None }, None, &|l| ocr.lines(l).unwrap());
        found = seen.data.map(|d| d["kind"].to_string());
    }));
    println!("CAPTURE what the last read found: {}", found.unwrap_or("nothing".into()));
}
