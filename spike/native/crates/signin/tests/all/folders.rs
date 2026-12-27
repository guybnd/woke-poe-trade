//! The app's data folder, by the app's own code: WOKE_NATIVE_KEPT when it's
//! set, else its folder in the player's app data. The login is in that one and
//! no other, and a start leaves what it finds there as it is.
#[allow(dead_code)]
#[path = "../../../app/src/paths.rs"]
mod paths;
#[allow(dead_code)]
use crate::rig;
use crate::site;
use rig::*;
use site::*;
use std::path::{Path, PathBuf};
use std::process::Command;
use woke_signin::Status;

/// Every file under it, and what it holds.
fn all(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut found = vec![];
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        if e.path().is_dir() { found.extend(all(&e.path())) } else { found.push((e.path(), std::fs::read(e.path()).unwrap())) }
    }
    found.sort();
    found
}

/// Run by the test below, in a process of its own with the variables as asked.
#[test]
#[ignore = "started by the other test"]
fn a_start() {
    let site = Site::new();
    site.session("good", Some("Made#0001"));
    let kept = paths::kept();
    let before = all(&kept);
    let r = std::mem::ManuallyDrop::new(start(&site, kept.clone(), QUICK));
    if std::env::var("LOGIN").unwrap() == "there" {
        assert_eq!(r.login.status(), Status::Kept);
        assert_eq!(r.login.check(), me());
    } else {
        assert_eq!((r.login.status(), r.login.check()), (Status::Out, Status::Out));
    }
    assert_eq!(all(&kept), before);
    println!("started in {}", kept.display());
}

#[test]
fn the_login_is_where_the_app_keeps_its_things() {
    let (set, home) = (folder("kept-set"), folder("kept-unset"));
    let usual = home.join("woke-native-spike");
    let run = |var: Option<&Path>, login: &str, there: &Path| {
        let mut c = Command::new(std::env::current_exe().unwrap());
        c.args(["--ignored", "--exact", "folders::a_start", "--nocapture"]).env("LOCALAPPDATA", &home).env("LOGIN", login).env_remove("WOKE_NATIVE_KEPT");
        if let Some(v) = var { c.env("WOKE_NATIVE_KEPT", v); }
        let out = c.output().unwrap();
        let said = String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success() && said.contains(&format!("started in {}", there.display())), "{said}");
    };
    // Set: the login is there, and a start without it doesn't see it.
    keep(&set, "good");
    run(Some(&set), "there", &set);
    run(None, "none", &usual);
    // Both parts of it copied over: seen there too.
    std::fs::create_dir_all(usual.join("web/EBWebView")).unwrap();
    for f in ["login.bin", "web/EBWebView/Cookies"] { std::fs::copy(set.join(f), usual.join(f)).unwrap(); }
    run(None, "there", &usual);
    run(Some(&set), "there", &set);
    for d in [set, home] { std::fs::remove_dir_all(d).unwrap() }
}
