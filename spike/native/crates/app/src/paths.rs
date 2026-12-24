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
/// What this app keeps, in a folder of its own.
pub fn kept() -> PathBuf {
    if let Some(pc) = woke_made_up::pc() { return pc.data.clone() }
    std::env::var_os("WOKE_NATIVE_KEPT").or_else(|| woke_home::at(woke_home::LOCAL).or_else(|| std::env::var_os("LOCALAPPDATA").map(PathBuf::from)).map(|d| d.join("woke-native-spike").into())).map(PathBuf::from).unwrap_or_else(std::env::temp_dir)
}
/// Today's page, built, for the tools that aren't native.
pub fn page() -> PathBuf { beside("WOKE_NATIVE_PAGE", "page") }
/// Pictures and fonts.
pub fn assets() -> PathBuf { beside("WOKE_NATIVE_ASSETS", "assets") }
