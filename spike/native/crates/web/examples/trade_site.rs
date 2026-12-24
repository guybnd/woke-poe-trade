//! Opens the app's own browser window on the real trade site, signed out, and
//! says what the window reports. Pictures are taken from outside.
//! `trade_site <seconds> <address>...`: one after the other in the same window.
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};
use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetThreadDpiAwarenessContext};
use woke_web::{Browser, Event, Options, Place};

fn main() {
    unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    let args: Vec<String> = std::env::args().skip(1).collect();
    let stay = Duration::from_secs(args[0].parse().expect("seconds"));
    let (tell, seen) = channel();
    let data = std::env::temp_dir().join(format!("woke-trade-{}", std::process::id()));
    let from = Instant::now();
    let browser = Browser::open(Options {
        title: "Trade".into(), url: args[1].clone(), place: Place::At { x: 60, y: 40, w: 1300, h: 900 },
        data: data.clone(), new_windows_here: false, login: None, own: None
    }, move |e| { let _ = tell.send(e); }).expect("thread");
    for (i, url) in args[1..].iter().enumerate() {
        if i > 0 { browser.go(url.clone()) }
        println!("{:.1}s open {}", from.elapsed().as_secs_f32(), url.chars().take(110).collect::<String>());
        let until = Instant::now() + stay;
        while let Ok(e) = seen.recv_timeout(until.saturating_duration_since(Instant::now())) {
            let what = match e {
                Event::Opened { .. } => "window open".to_string(),
                Event::Started { .. } => "engine started".into(),
                Event::Login(_) => "a login was handed over".into(),
                Event::Failed(e) => format!("FAILED {e}"),
                Event::Closed { cleanly } => format!("closed, cleanly: {cleanly}"),
                #[allow(unreachable_patterns)]
                _ => "something else".into(),
            };
            println!("{:.1}s {what}", from.elapsed().as_secs_f32());
        }
    }
    drop(browser);
    while let Ok(e) = seen.recv_timeout(Duration::from_secs(10)) { if matches!(e, Event::Closed { .. }) { break } }
    std::thread::sleep(Duration::from_secs(2));
    println!("the data folder could be deleted: {}", std::fs::remove_dir_all(&data).is_ok());
}
