//! The app's end, in a process of its own: no window opens after it. With the
//! engine there (not in Wine) its browsers are real ones.
#![cfg(windows)]
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};
use woke_web::{Browser, Event, Options, Place, browsers_on, end_all};

#[test]
fn nothing_outlives_the_app_or_opens_after_it() {
    let kept = std::env::temp_dir().join(format!("woke-end-{}", std::process::id()));
    let (tell, heard) = channel();
    let open = |folder: &str, n: usize| {
        let tell = tell.clone();
        let o = Options { title: String::new(), url: "about:blank".into(), place: Place::At { x: 0, y: 0, w: 50, h: 50 }, data: kept.join(folder), new_windows_here: false, login: None, own: None };
        Browser::open(o, move |e| { let _ = tell.send((n, match e { Event::Closed { .. } => "closed".to_string(), Event::Failed(w) => format!("failed: {w}"), _ => return })); }).unwrap()
    };
    let mut all = vec![open("web", 0), open("tools", 1)];
    std::thread::sleep(Duration::from_millis(1500));
    // One only just asked for, as a page loaded again right after a sign-out.
    all.push(open("web", 2));
    let start = Instant::now();
    let ended = end_all(Duration::from_secs(8));
    println!("{ended} had to be ended, after {:?}", start.elapsed());
    for d in ["web", "tools"] { assert!(browsers_on(&kept.join(d)).is_empty(), "{d}") }
    all.push(open("web", 3));
    let mut closed = vec![];
    while closed.len() < 4 {
        let (n, what) = heard.recv_timeout(Duration::from_secs(20)).unwrap();
        println!("{n} {what}");
        assert!(n != 3 || what == "closed", "one that comes too late is no failure");
        if what == "closed" { closed.push(n) }
    }
    closed.sort();
    assert_eq!(closed, [0, 1, 2, 3]);
    let _ = std::fs::remove_dir_all(&kept);
}
