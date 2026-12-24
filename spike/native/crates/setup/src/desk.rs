//! What only the app or Windows can do for these pages. Each has a default, so
//! an app wires up what it has.
use crate::game_config::Places;
use std::path::{Path, PathBuf};

/// A file dialog, in the words of today's app.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ask {
    pub what: What,
    pub title: Option<String>,
    /// Where it opens; for `Save`, the name to start with.
    pub start: Option<String>,
    /// The file kinds' label and their endings, without a dot.
    pub kinds: Option<(String, Vec<String>)>,
    /// From the setup window: the dialog belongs to it.
    pub from_setup: bool,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum What {
    #[default]
    File,
    Folder,
    Save,
}

/// Called on the thread that asked `Setup`. Only `pick` may take long.
pub trait Desk: Send + Sync {
    /// Shows the dialog and waits for it. None: cancelled.
    fn pick(&self, _ask: &Ask) -> Option<PathBuf> {
        None
    }
    fn places(&self) -> Places;

    /// The log in use, from the part that follows it (crates/background).
    fn game_log(&self) -> Option<String> {
        None
    }

    /// Opens the setup window, or brings the open one to the front. True when
    /// it is a new one.
    fn open_setup(&self) -> bool {
        false
    }
    fn close_setup(&self) {}

    /// The app can start itself again.
    fn can_restart(&self) -> bool {
        false
    }
    fn restart(&self) {}

    /// Start with Windows. None: this copy can't.
    fn opens_at_login(&self) -> Option<bool> {
        None
    }
    fn set_opens_at_login(&self, _on: bool) {}

    fn can_update(&self) -> bool {
        false
    }
    /// The player flipped automatic updates.
    fn auto_update(&self, _on: bool) {}
    /// The player flipped updates while playing.
    fn update_while_playing(&self, _on: bool) {}

    fn version(&self) -> String;
}

/// `process.platform`.
pub fn platform() -> &'static str {
    match std::env::consts::OS {
        "windows" => "win32",
        "macos" => "darwin",
        other => other,
    }
}

/// Today's settings folder on this PC, whether or not it is there. Nothing is read.
pub fn todays_folder(app_data: &Path) -> PathBuf {
    app_data.join("woke-poe-trade")
}
