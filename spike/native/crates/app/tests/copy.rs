//! What the player copies arrives though another program has the clipboard open for a moment. With the real
//! clipboard of the PC, whose text it replaces: `cargo test -p woke-app --test copy -- --ignored`.
#![cfg(windows)]
use gpui::{ClipboardItem, Platform};
use gpui_platform_windows::WindowsPlatform;
use std::sync::mpsc::channel;
use std::thread::{JoinHandle, sleep, spawn};
use std::time::{Duration, Instant};
use windows::Win32::System::DataExchange::{CloseClipboard, OpenClipboard};
use windows::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, HWND_MESSAGE, WINDOW_EX_STYLE, WINDOW_STYLE};
use windows::core::w;

/// Another window on another thread has it open for so many ms, from before this returns.
fn held(ms: u64) -> JoinHandle<()> {
    let (tx, rx) = channel();
    let holder = spawn(move || unsafe {
        let h = CreateWindowExW(WINDOW_EX_STYLE(0), w!("STATIC"), w!(""), WINDOW_STYLE(0), 0, 0, 0, 0, Some(HWND_MESSAGE), None, None, None).unwrap();
        let from = Instant::now();
        while OpenClipboard(Some(h)).is_err() {
            assert!(from.elapsed() < Duration::from_secs(5), "the clipboard never came free");
            sleep(Duration::from_millis(2));
        }
        tx.send(()).unwrap();
        sleep(Duration::from_millis(ms));
        CloseClipboard().unwrap();
        DestroyWindow(h).unwrap();
    });
    rx.recv().unwrap();
    holder
}

#[test]
#[ignore = "writes to the clipboard of this PC"]
fn a_copy_waits_for_a_program_that_has_the_clipboard_open() {
    let app = WindowsPlatform::new(true).unwrap();
    let copy = |text: &str| { let from = Instant::now(); app.write_to_clipboard(ClipboardItem::new_string(text.into())); from.elapsed() };
    // Another program may be looking at what came just now.
    let there = |text: &str| (0..40).any(|_| { let is = app.read_from_clipboard().and_then(|c| c.text()).as_deref() == Some(text); if !is { sleep(Duration::from_millis(25)) } is });

    copy("before");
    assert!(there("before"));
    let other = held(100);
    copy("copied beside it");
    other.join().unwrap();
    assert!(there("copied beside it"), "the copy was lost");

    // One that keeps it doesn't keep the window waiting for it.
    let other = held(3000);
    let took = copy("too late");
    assert!(took < Duration::from_millis(1500), "{took:?}");
    other.join().unwrap();
    assert!(there("copied beside it"));
}
