//! The real sign-in window and Windows' encryption on a made-up site on this
//! PC. No call leaves it, nobody signs in, and it keeps to a folder of its own.
//! `cargo run -p woke-signin --example window`, with WebView2Loader.dll beside
//! it (tools/webview2-loader.sh). Ends with "all good", or says what isn't.
#[cfg(windows)]
#[path = "../tests/site/mod.rs"]
mod site;

#[cfg(not(windows))]
fn main() { println!("Only on Windows.") }

#[cfg(windows)]
fn main() {
    use std::time::{Duration, Instant};
    use woke_signin::{CIPHER, Disk, Ended, Page, Parts, Signin, Status, Times};
    use woke_web::{Browser, Options, Place};
    let kept = std::env::temp_dir().join(format!("woke-signin-window-{}", std::process::id()));
    let site = site::Site::new();
    // The made-up sign-in page goes on by itself and gives this cookie.
    site.session("made-up-login", Some("Made#0001"));
    let url = format!("http://127.0.0.1:{}", site.1);
    let start = || {
        let disk = Disk::new(kept.clone(), CIPHER);
        let open = Page { site: url.clone(), data: disk.browser() }.opener();
        Signin::new(Parts { disk, open, main: site.wire(), probe: site.wire(), times: Times::default(), hear: Box::new(|e| println!("  {e:?}")) })
    };
    let at = Instant::now();
    let step = |what: &str| println!("{:>6} ms  {what}", at.elapsed().as_millis());

    let login = start();
    assert_eq!(login.status(), Status::Out);
    assert_eq!(login.sign_in(), Ended::Done("Made#0001".into()));
    step("signed in through the window, which closed by itself");
    let file = std::fs::read(kept.join("login.bin")).expect("a kept login");
    assert!(!file.windows(7).any(|w| w == b"made-up"), "the login is kept unencrypted");
    drop(login);

    let login = start();
    assert_eq!(login.status(), Status::Kept);
    assert_eq!(login.sign_in(), Ended::Already("Made#0001".into()));
    step("a second start knew the login, with no window");

    // As the trade site beside a price check: open while you sign out.
    let trade = Browser::open(Options {
        title: "Trade".into(), url: format!("{url}/signed"), place: Place::Middle { w: 500, h: 400 }, data: kept.join("web"), new_windows_here: false, login: None, own: None,
    }, |_| ()).expect("a window");
    std::thread::sleep(Duration::from_secs(4));
    login.sign_out().expect("all of it deleted");
    assert_eq!(login.status(), Status::Out);
    assert!(!kept.join("login.bin").exists() && !kept.join("web").exists() && !kept.join("sign-out-unfinished").exists());
    step("signed out with a trade window open: nothing left on disk");
    drop(trade);

    assert_eq!(login.sign_in(), Ended::Done("Made#0001".into()));
    step("signed in again after it");
    login.sign_out().expect("all of it deleted");
    let _ = std::fs::remove_dir_all(&kept);
    println!("all good");
}
