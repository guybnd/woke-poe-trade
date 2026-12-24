//! Opens tools off the screen, never in front, and saves a picture of each:
//! `open_tool <page> <out> <1|2> <kind>...`. Says what each asked for and
//! didn't get.
use std::path::PathBuf;
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use woke_net::http::{Transport, WinHttp};
use woke_settings::{Game, Settings};
use woke_tools::{Home, Said, focus};
use woke_web::{Browser, Event, Options, Place, page};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (out, poe2) = (PathBuf::from(&args[1]), args[2] == "2");
    let size = std::env::var("WOKE_SIZE").ok().and_then(|s| { let (w, h) = s.split_once('x')?; Some((w.parse().ok()?, h.parse().ok()?)) }).unwrap_or((1920, 1080));
    let online = std::env::var_os("WOKE_OFFLINE").is_none();
    std::fs::create_dir_all(&out).expect("out folder");
    let out = std::path::absolute(out).expect("out folder");
    for kind in &args[3..] {
        let kept = out.join("kept");
        let _ = std::fs::remove_dir_all(&kept);
        let game = if poe2 { Game::Poe2 } else { Game::Poe1 };
        let mut s = Settings::open(&kept.join("settings.json"), game);
        s.migrate_dock();
        s.value["woke"]["setupDone"] = true.into();
        if s.widget(kind).is_null() { s.place(kind); }
        let Some(w) = s.widget_mut(kind) else { println!("{kind}: not a tool here"); continue };
        w["wmWants"] = "show".into();
        let http = if online { WinHttp::new(woke_net::client::USER_AGENT).ok().map(|h| Arc::new(h) as Arc<dyn Transport>) } else { None };
        let home = Arc::new(Home { page: std::path::absolute(&args[0]).expect("page"), kept, poe2, http, key: None });
        let (tell, heard) = channel();
        let (theirs, asked) = (home.clone(), Arc::new(Mutex::new(vec![])));
        let missing = asked.clone();
        let start = Instant::now();
        let web = Browser::open(Options {
            title: "Tools".into(), url: woke_tools::address(), place: Place::Over { x: -8000, y: 0, w: size.0, h: size.1 }, data: out.join("browser"), new_windows_here: false, login: None,
            own: Some(woke_tools::own(home, Arc::new(Mutex::new(s.value.to_string())))),
        }, move |e| {
            let Event::Said(words) = &e else { let _ = tell.send(Err(e)); return };
            match theirs.hear(words) {
                Said::Answer(a) => {
                    if let Some((_, op)) = a.split_once("Not in the native app yet: ") { missing.lock().unwrap().push(op.split('"').next().unwrap_or("").to_string()) }
                    page::say(&a);
                }
                other => { let _ = tell.send(Ok(other)); }
            }
        }).expect("browser");
        let (mut ready, mut seen, mut spots) = (None, None, vec![]);
        let mut until = Instant::now() + Duration::from_secs(40);
        loop {
            match heard.recv_timeout(until.saturating_duration_since(Instant::now())) {
                Ok(Ok(Said::Ready)) => if ready.is_none() { ready = Some(start.elapsed()); web.show(true); web.say(focus(true)) },
                Ok(Ok(Said::Showing { kinds, spots: s })) => {
                    if seen.is_none() && kinds.contains(kind) { seen = Some(start.elapsed()); until = Instant::now() + Duration::from_secs(5) }
                    spots = s.unwrap_or_default();
                }
                Ok(Err(Event::Failed(e))) => { println!("failed: {e}"); break }
                Ok(Err(Event::Closed { .. })) => break,
                Ok(_) => {}
                Err(RecvTimeoutError::Timeout) => break,
                Err(_) => break,
            }
        }
        web.picture(out.join(format!("{kind}.png")));
        std::thread::sleep(Duration::from_millis(900));
        let mut ops = asked.lock().unwrap().clone();
        ops.sort();
        ops.dedup();
        println!("{kind}: listens after {ready:?}, shows after {seen:?}, drawn at {spots:?}, missing {ops:?}");
        web.close();
        while !matches!(heard.recv_timeout(Duration::from_secs(20)), Ok(Err(Event::Closed { .. })) | Err(_)) {}
    }
}
