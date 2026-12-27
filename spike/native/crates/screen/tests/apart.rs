//! The reader in a process of its own: when it's there, when it isn't, and
//! what happens when it breaks.
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use woke_screen::Ocr;
use woke_screen::apart::Helper;
use woke_screen::image::Line;

fn model() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public/data/ocr/poe.traineddata") }
fn reader() -> Ocr { Ocr::with(model(), 4).apart(Helper { program: env!("CARGO_BIN_EXE_woke-reader").into(), args: vec![] }) }
/// An empty line: enough to make it work.
fn lines() -> Vec<Line> { vec![Line { w: 300, h: 40, data: vec![255; 300 * 40] }; 5] }

#[cfg(not(windows))]
fn runs(id: u32) -> bool { std::fs::read_to_string(format!("/proc/{id}/stat")).is_ok_and(|s| !s.rsplit(')').next().unwrap().trim_start().starts_with('Z')) }
#[cfg(windows)]
fn runs(id: u32) -> bool { String::from_utf8_lossy(&Command::new("tasklist").args(["/FI", &format!("PID eq {id}"), "/NH"]).output().unwrap().stdout).contains(&id.to_string()) }
#[track_caller]
fn ends(id: u32) {
    let from = Instant::now();
    while runs(id) { assert!(from.elapsed() < Duration::from_secs(10), "the reader is still there"); std::thread::sleep(Duration::from_millis(5)) }
}

#[test]
fn it_starts_at_the_first_line_and_goes_when_dropped() {
    let r = reader();
    assert_eq!((r.process(), r.loaded()), (None, false));
    assert_eq!(r.lines(&[]).unwrap().len(), 0);
    assert_eq!(r.process(), None, "nothing to read starts nothing");
    assert_eq!(r.lines(&lines()).unwrap().len(), 5);
    let id = r.process().unwrap();
    r.lines(&lines()).unwrap();
    assert_eq!(r.process(), Some(id), "the same one");
    r.rest();
    assert_eq!(r.process(), None);
    ends(id);
    r.lines(&lines()).unwrap();
    let id = r.process().unwrap();
    drop(r);
    ends(id);
}

#[test]
fn a_memory_fault_is_an_error_and_the_next_read_works() {
    // For the reader's own process only: nothing here looks at it.
    unsafe { std::env::set_var("WOKE_READER_FAULT", "1") };
    let r = reader();
    let (mut restarts, mut usual) = (vec![], vec![]);
    for _ in 0..8 {
        r.lines(&lines()).unwrap();
        let from = Instant::now();
        r.lines(&lines()).unwrap();
        usual.push(from.elapsed().as_secs_f64() * 1e3);
        let id = r.process().unwrap();
        assert_eq!(r.fault(false).unwrap_err(), "The text reader crashed. The next read starts it again.");
        ends(id);
        let from = Instant::now();
        assert_eq!(r.lines(&lines()).unwrap().len(), 5);
        restarts.push(from.elapsed().as_secs_f64() * 1e3);
        assert_ne!(r.process(), Some(id));
    }
    restarts.sort_by(f64::total_cmp);
    usual.sort_by(f64::total_cmp);
    println!("RESTART after a fault, up to the next read's answer: median {:.1} ms, slowest {:.1} ms (8 runs); the same read without a restart {:.1} ms", restarts[4], restarts[7], usual[4]);
}

#[test]
fn a_stuck_reader_is_given_up_on_and_the_next_read_works() {
    unsafe { std::env::set_var("WOKE_READER_FAULT", "1") };
    let r = reader().late(Duration::from_millis(400));
    r.lines(&lines()).unwrap();
    let id = r.process().unwrap();
    let from = Instant::now();
    assert_eq!(r.fault(true).unwrap_err(), "The text reader got stuck. The next read starts it again.");
    let took = from.elapsed();
    assert!(took >= Duration::from_millis(400) && took < Duration::from_secs(3), "gave up after {took:?}");
    ends(id);
    assert_eq!(r.lines(&lines()).unwrap().len(), 5);
}

#[test]
fn a_program_that_isnt_there_is_an_error() {
    let r = Ocr::with(model(), 4).apart(Helper { program: "/no/such/reader".into(), args: vec![] });
    assert!(r.lines(&lines()).unwrap_err().starts_with("The text reader didn't start: "));
}

/// The app that's killed below.
#[test]
#[ignore]
fn an_app() {
    let r = reader();
    r.lines(&lines()).unwrap();
    println!("READER {}", r.process().unwrap());
    std::thread::sleep(Duration::from_secs(60));
}
#[test]
fn it_goes_when_the_app_is_killed() {
    let mut app = Command::new(std::env::current_exe().unwrap()).args(["--ignored", "--exact", "an_app", "--nocapture"]).stdout(Stdio::piped()).spawn().unwrap();
    let id = BufReader::new(app.stdout.take().unwrap()).lines().find_map(|l| l.unwrap().split("READER ").nth(1)?.trim().parse().ok()).unwrap();
    assert!(runs(id));
    // No chance to tidy up.
    app.kill().unwrap();
    app.wait().unwrap();
    ends(id);
}
