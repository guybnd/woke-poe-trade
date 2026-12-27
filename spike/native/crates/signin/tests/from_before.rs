//! A login made before this crate, written here by the old code itself: it is
//! taken up as it is, and nothing at a start changes, moves or deletes it.
#![cfg(windows)]
#[allow(dead_code)]
#[path = "old/vault.rs"]
mod old;
use woke_signin::{Status, pc};

#[test]
fn it_is_taken_up_and_left_alone() {
    let kept = std::env::temp_dir().join(format!("woke-from-before-{}", std::process::id()));
    let (file, cookies) = (kept.join("login.bin"), kept.join("web/EBWebView/Default/Cookies"));
    old::save(&file, "made-up-login").unwrap();
    std::fs::create_dir_all(cookies.parent().unwrap()).unwrap();
    std::fs::write(&cookies, "made-up cookies").unwrap();
    let before = std::fs::read(&file).unwrap();
    for _ in 0..2 {
        // Asks the site nothing.
        let login = pc(kept.clone(), |_| ()).unwrap();
        assert_eq!(login.status(), Status::Kept);
        drop(login);
        assert_eq!(std::fs::read(&file).unwrap(), before);
        assert_eq!(std::fs::read(&cookies).unwrap(), b"made-up cookies");
        assert_eq!(std::fs::read_dir(&kept).unwrap().count(), 2);
    }
    assert_eq!(old::load(&file).as_deref(), Some("made-up-login"));
    std::fs::remove_dir_all(kept).unwrap();
}

/// A sign-out with the app's own parts: the encrypted file and the browser's folder.
#[test]
fn it_is_gone_after_a_sign_out() {
    let kept = std::env::temp_dir().join(format!("woke-from-before-out-{}", std::process::id()));
    old::save(&kept.join("login.bin"), "made-up-login").unwrap();
    std::fs::write(kept.join("login.new"), "cut short").unwrap();
    std::fs::create_dir_all(kept.join("web/EBWebView")).unwrap();
    let login = pc(kept.clone(), |_| ()).unwrap();
    login.sign_out().unwrap();
    assert_eq!(login.status(), Status::Out);
    assert_eq!(std::fs::read_dir(&kept).unwrap().count(), 0);
    // A file where the folder was: Windows calls all in it "not found", and that is no sign-out.
    std::fs::remove_dir(&kept).unwrap();
    std::fs::write(&kept, "").unwrap();
    assert_eq!(login.sign_out(), Err(woke_signin::NOT_DELETED.to_string()));
    std::fs::remove_file(kept).unwrap();
}
