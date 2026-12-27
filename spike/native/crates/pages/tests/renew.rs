//! When the tools' page may be loaded anew for a window that stays empty
//! (crates/app/src/renew.rs; the app itself only builds for Windows).
#[path = "../../app/src/renew.rs"]
mod renew;
use renew::{ASK_AGAIN, Do, Renew};
use std::time::{Duration, Instant};

