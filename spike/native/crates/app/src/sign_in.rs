//! `woke-app sign-in`: the sign-in window on its own, with no game open.
//! `woke-app signed-in`: whether the kept login still counts. Neither says whose it is.
use woke_signin::{Ended, Status};

pub fn run(check: bool) {
    let Ok(login) = crate::web::login() else { return println!("no connection") };
    if check {
        return println!("{}", match login.check() { Status::In(_) => "signed in", Status::Kept => "the site didn't answer", Status::Out | Status::Expired => "not signed in" });
    }
    println!("{}", match login.sign_in() {
        Ended::Done(_) => "signed in",
        Ended::Unsure => "signed in, though the site didn't say as whom",
        Ended::Already(_) => "already signed in",
        Ended::Closed => "closed without signing in",
        Ended::Failed(e) => return println!("failed: {e}"),
    });
    // The window's own process ends first.
    std::thread::sleep(std::time::Duration::from_secs(1));
}
