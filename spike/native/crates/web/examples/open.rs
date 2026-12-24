//! Opens the browser window on a page served from here, and prints how long it
//! took to show, what memory every process it added holds, and whether all of
//! them are gone after closing. Fails when one isn't. It puts windows on the
//! screen, so it's for GitHub's machines.
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::Path;
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{CloseHandle, HWND, RECT};
use windows::Win32::Graphics::Gdi::{GetDC, GetPixel, ReleaseDC};
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX};
use windows::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};
use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetThreadDpiAwarenessContext};
use windows::Win32::UI::WindowsAndMessaging::GetWindowRect;
use woke_net::cookies::{Jar, SESSION, Secret};
use woke_web::{Browser, Event, Options, Place, vault};

/// The page's colour, as GetPixel gives it (blue first).
const PAGE: &str = "#1e90b4";
const PIXEL: u32 = 0x00b4_901e;
const SLOW: Duration = Duration::from_secs(60);

enum Seen { Asked(String), Web(Event) }

struct Process { pid: u32, parent: u32, name: String }
fn processes() -> Vec<Process> {
    let mut all = vec![];
    unsafe {
        let shot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).expect("snapshot");
        let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut more = Process32FirstW(shot, &mut e).is_ok();
        while more {
            let end = e.szExeFile.iter().position(|c| *c == 0).unwrap_or(260);
            all.push(Process { pid: e.th32ProcessID, parent: e.th32ParentProcessID, name: String::from_utf16_lossy(&e.szExeFile[..end]) });
            more = Process32NextW(shot, &mut e).is_ok();
        }
        let _ = CloseHandle(shot);
    }
    all
}
fn engines() -> Vec<u32> {
    processes().iter().filter(|p| p.name.eq_ignore_ascii_case("msedgewebview2.exe")).map(|p| p.pid).collect()
}
/// `root` and all it started.
fn family(root: u32) -> Vec<Process> {
    let (mut left, mut out) = (processes(), vec![]);
    let mut want = vec![root];
    while let Some(pid) = want.pop() {
        want.extend(left.iter().filter(|p| p.parent == pid && p.pid != pid).map(|p| p.pid));
        if let Some(i) = left.iter().position(|p| p.pid == pid) { out.push(left.swap_remove(i)) }
    }
    out
}
/// Private bytes and working set, in MB.
fn memory(pid: u32) -> (f64, f64) {
    let mut m = PROCESS_MEMORY_COUNTERS_EX { cb: size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32, ..Default::default() };
    unsafe {
        if let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
            let _ = GetProcessMemoryInfo(p, (&raw mut m).cast(), m.cb);
            let _ = CloseHandle(p);
        }
    }
    (m.PrivateUsage as f64 / 1048576., m.WorkingSetSize as f64 / 1048576.)
}

/// A page that says when it was drawn. It hands out a made-up login cookie.
fn serve(tell: impl Fn(String) + Clone + Send + 'static) -> u16 {
    let server = TcpListener::bind("127.0.0.1:0").expect("port");
    let port = server.local_addr().expect("address").port();
    std::thread::spawn(move || {
        // The browser opens spare connections and sends nothing on them: none may hold up another.
        for mut s in server.incoming().flatten() {
            let tell = tell.clone();
            std::thread::spawn(move || {
            let _ = s.set_read_timeout(Some(Duration::from_secs(2)));
            let mut buf = [0; 4096];
            let n = s.read(&mut buf).unwrap_or(0);
            let head = String::from_utf8_lossy(&buf[..n]).into_owned();
            let Some(path) = head.split(' ').nth(1).map(String::from) else { return };
            let page = format!(
                "<!doctype html><title>Local</title><body style='margin:0;background:{PAGE}'><script>\
                 requestAnimationFrame(()=>requestAnimationFrame(()=>fetch('/drawn')));window.open('/popup');\
                 setTimeout(()=>location='woke-nothing://x',50)</script>"
            );
            let _ = write!(
                s,
                "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nSet-Cookie: {SESSION}=made-up-login; Path=/; HttpOnly\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{page}",
                page.len()
            );
            tell(path);
            });
        }
    });
    port
}

fn wait<T>(seen: &Receiver<Seen>, what: &str, mut is: impl FnMut(Seen) -> Option<T>) -> T {
    let until = Instant::now() + SLOW;
    loop {
        match seen.recv_timeout(until.saturating_duration_since(Instant::now())) {
            Ok(Seen::Web(Event::Failed(e))) => panic!("the window failed: {e}"),
            Ok(s) => if let Some(t) = is(s) { return t },
            Err(RecvTimeoutError::Timeout) => panic!("no {what} within {SLOW:?}"),
            Err(e) => panic!("{e}"),
        }
    }
}
fn all_gone(before: &[u32], from: Instant) -> Option<f64> {
    while from.elapsed() < Duration::from_secs(20) {
        if engines().iter().all(|p| before.contains(p)) { return Some(from.elapsed().as_secs_f64() * 1000.) }
        std::thread::sleep(Duration::from_millis(10));
    }
    None
}

fn round(name: &str, data: &Path, port: u16, open: &dyn Fn(Options) -> Browser, seen: &Receiver<Seen>) {
    let (before, own) = (engines(), memory(std::process::id()));
    let site = format!("http://127.0.0.1:{port}");
    let from = Instant::now();
    let browser = open(Options {
        title: "Local page".into(),
        url: format!("{site}/login"),
        place: Place::At { x: 100, y: 60, w: 800, h: 600 },
        data: data.into(),
        new_windows_here: false,
        login: Some((site.clone(), SESSION.into())), own: None
    });
    let ms = || from.elapsed().as_secs_f64() * 1000.;
    let window = wait(seen, "window", |s| if let Seen::Web(Event::Opened { window }) = s { Some(window) } else { None });
    let opened = ms();
    let pid = wait(seen, "engine", |s| if let Seen::Web(Event::Started { process }) = s { Some(process) } else { None });
    let started = ms();
    wait(seen, "page", |s| match s {
        Seen::Asked(p) => { assert_ne!(p, "/popup", "a page opened a window"); (p == "/drawn").then_some(()) }
        Seen::Web(Event::Login(_)) => panic!("the login was looked for on the sign-in page"),
        _ => None,
    });
    let drawn = ms();
    let mut r = RECT::default();
    let on_screen = unsafe {
        GetWindowRect(HWND(window as _), &mut r).expect("window's place");
        let screen = GetDC(None);
        let mut at = None;
        while at.is_none() && ms() < drawn + 20_000. {
            if GetPixel(screen, (r.left + r.right) / 2, (r.top + r.bottom) / 2).0 == PIXEL { at = Some(ms()) } else { std::thread::sleep(Duration::from_millis(2)) }
        }
        ReleaseDC(None, screen);
        at
    };
    println!("\n{name}: window {opened:.0} ms, engine {started:.0} ms, page drawn {drawn:.0} ms, seen on the screen {}", on_screen.map_or("NEVER".into(), |m| format!("{m:.0} ms")));
    std::thread::sleep(Duration::from_secs(3));
    let (mut private, mut working) = (0., 0.);
    let family = family(pid);
    for p in &family {
        let m = memory(p.pid);
        (private, working) = (private + m.0, working + m.1);
        println!("  {:<22} {:>6.1} MB private {:>6.1} MB working set", p.name, m.0, m.1);
    }
    let now = memory(std::process::id());
    println!("  {} processes: {private:.1} MB private, {working:.1} MB working set (shared pages counted in each)", family.len());
    println!("  this program itself: {:+.1} MB private, {:+.1} MB working set", now.0 - own.0, now.1 - own.1);

    // Past the sign-in page the cookie is handed over, kept, and used.
    browser.go(format!("{site}/my-account"));
    let login = wait(seen, "login", |s| if let Seen::Web(Event::Login(v)) = s { Some(v) } else { None });
    let file = data.with_extension("bin");
    vault::save(&file, &login).expect("kept");
    let raw = std::fs::read(&file).expect("file");
    assert!(!raw.windows(login.len()).any(|w| w == login.as_bytes()), "the login is in the file as plain text");
    let jar = Jar::default();
    jar.set_session(vault::load(&file).and_then(Secret::new).as_ref());
    assert_eq!(jar.header("www.pathofexile.com", "/my-account"), Some(format!("{SESSION}={login}")));
    vault::forget(&file).expect("forgotten");
    println!("  made-up login: window -> encrypted file -> the client's cookies, ok");

    let from = Instant::now();
    drop(browser);
    let cleanly = wait(seen, "close", |s| if let Seen::Web(Event::Closed { cleanly }) = s { Some(cleanly) } else { None });
    let closed = from.elapsed().as_secs_f64() * 1000.;
    let gone = all_gone(&before, from);
    let after = memory(std::process::id());
    println!("  closed in {closed:.0} ms{}; every process gone: {}", if cleanly { "" } else { ", by force" }, gone.map_or("NO".into(), |m| format!("yes, {m:.0} ms")));
    println!("  this program after: {:+.1} MB private", after.0 - own.0);
    assert!(gone.is_some() && cleanly && on_screen.is_some());
}

fn main() {
    unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    let (tell, seen) = channel();
    let asked = tell.clone();
    let port = serve(move |path| { let _ = asked.send(Seen::Asked(path)); });
    let open = |o: Options| {
        let tell = tell.clone();
        Browser::open(o, move |e| { let _ = tell.send(Seen::Web(e)); }).expect("thread")
    };
    let data = std::env::temp_dir().join(format!("woke-web-{}", std::process::id()));
    round("First time (new data folder)", &data, port, &open, &seen);
    round("Again", &data, port, &open, &seen);

    // Closed before the engine is up: nothing may stay behind.
    let before = engines();
    for ms in [0, 60, 250] {
        let b = open(Options {
            title: "Gone".into(), url: "about:blank".into(), place: Place::Middle { w: 520, h: 760 }, data: data.clone(), new_windows_here: true, login: None, own: None
        });
        std::thread::sleep(Duration::from_millis(ms));
        let from = Instant::now();
        drop(b);
        wait(&seen, "close", |s| matches!(s, Seen::Web(Event::Closed { .. })).then_some(()));
        let gone = all_gone(&before, from);
        println!("\nClosed {ms} ms after opening: every process gone: {}", gone.map_or("NO".into(), |m| format!("yes, {m:.0} ms")));
        assert!(gone.is_some());
    }
    // Two at once share one browser: closing the first must leave the second whole.
    let two = || open(Options {
        title: "Two".into(), url: format!("http://127.0.0.1:{port}/two"), place: Place::Middle { w: 520, h: 760 }, data: data.clone(), new_windows_here: false, login: None, own: None
    });
    let drawn = |s: Seen| matches!(s, Seen::Asked(p) if p == "/drawn").then_some(());
    let first = two();
    wait(&seen, "first page", drawn);
    let second = two();
    wait(&seen, "second page", drawn);
    drop(first);
    let cleanly = wait(&seen, "close", |s| if let Seen::Web(Event::Closed { cleanly }) = s { Some(cleanly) } else { None });
    std::thread::sleep(Duration::from_secs(1));
    second.go(format!("http://127.0.0.1:{port}/still"));
    wait(&seen, "page in the second", |s| matches!(s, Seen::Asked(p) if p == "/still").then_some(()));
    let from = Instant::now();
    drop(second);
    let gone = all_gone(&before, from);
    println!("\nTwo windows: the second outlived the first (closed cleanly: {cleanly}); after both, every process gone: {}", gone.map_or("NO".into(), |m| format!("yes, {m:.0} ms")));
    assert!(gone.is_some());

    std::fs::remove_dir_all(&data).expect("the data folder is free again");
    println!("\nThe data folder could be deleted: nothing holds it.");
}
