//! Where the app's files are. Beside the program once packed; a checkout sets
//! the two variables. Settings never go near the real app's.
use std::path::PathBuf;

fn beside(var: &str, dir: &str) -> PathBuf {
    std::env::var_os(var).map(PathBuf::from).unwrap_or_else(|| {
        std::env::current_exe().ok().and_then(|p| p.parent().map(|p| p.join(dir))).unwrap_or_else(|| dir.into())
    })
}
/// The folder that holds `data/en` and `data/poe2/en`.
pub fn data() -> PathBuf { beside("WOKE_NATIVE_DATA", "public") }
/// Pictures and fonts.
pub fn assets() -> PathBuf { beside("WOKE_NATIVE_ASSETS", "assets") }
