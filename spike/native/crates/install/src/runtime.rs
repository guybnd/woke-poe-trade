//! Microsoft's web view (WebView2). Windows 11 has it and nearly every Windows
//! 10; the trade page and the windows that aren't native need it, the price
//! check and the loot filter don't. When it is missing it is fetched from
//! Microsoft and put in for this Windows user, with no administrator.
use crate::fetch::Web;
use std::path::Path;

/// Microsoft's small installer, always the newest.
pub const FROM: &str = "https://go.microsoft.com/fwlink/p/?LinkId=2124703";
/// For the player, when it can't be fetched.
pub const PAGE: &str = "https://developer.microsoft.com/microsoft-edge/webview2/consumer/";
#[cfg_attr(not(windows), allow(dead_code))]
const CLIENT: &str = r"Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}";

/// What the registry says, by Microsoft's own rule: a version above 0.0.0.0.
pub fn is_version(v: &str) -> bool { !v.is_empty() && v.split('.').all(|p| p.parse::<u32>().is_ok()) && v.split('.').any(|p| p.parse::<u32>() != Ok(0)) }

/// The version that is there. None: missing.
pub fn installed() -> Option<String> {
    #[cfg(windows)]
    {
        use windows::Win32::System::Registry::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
        [(HKEY_LOCAL_MACHINE, r"SOFTWARE\WOW6432Node\"), (HKEY_LOCAL_MACHINE, r"SOFTWARE\"), (HKEY_CURRENT_USER, r"Software\")].into_iter().filter_map(|(k, s)| crate::win::place::text(k, &format!("{s}{CLIENT}"), "pv")).find(|v| is_version(v))
    }
    #[cfg(not(windows))]
    None
}

/// Puts it in when it's missing; may take a minute. The version that is there then.
pub fn ensure(web: &dyn Web) -> Result<String, String> { ensure_from(web, FROM) }
#[doc(hidden)]
pub fn ensure_from(web: &dyn Web, from: &str) -> Result<String, String> {
    if let Some(v) = installed() { return Ok(v) }
    // Setup and the app may both want it: the second waits for the first.
    #[cfg(windows)]
    let _one = crate::win::Turn::take("Local\\woke-web-view", 300_000);
    if let Some(v) = installed() { return Ok(v) }
    let bytes = crate::fetch::read(web, from, 64 << 20)?;
    let folder = std::env::temp_dir().join(format!("woke-web-view-{}-{}", std::process::id(), crate::now_ms()));
    std::fs::create_dir(&folder).map_err(|e| crate::said("Couldn't make", &folder, e))?;
    let file = folder.join("MicrosoftEdgeWebview2Setup.exe");
    let done = crate::write_whole(&file, &bytes).and_then(|_| run(&file));
    let _ = std::fs::remove_dir_all(&folder);
    done?;
    installed().ok_or_else(|| "Microsoft's installer ended, but its web view still isn't there".into())
}
#[cfg(windows)]
fn run(file: &Path) -> Result<(), String> {
    // Held open so nothing can swap it between the check and the start.
    use std::os::windows::fs::OpenOptionsExt;
    let _held = std::fs::File::options().read(true).share_mode(1).open(file).map_err(|e| crate::said("Couldn't open", file, e))?;
    if !crate::win::trust::by_microsoft(file) { return Err("What came isn't signed by Microsoft, so it wasn't run".into()) }
    let end = std::process::Command::new(file).args(["/silent", "/install"]).status().map_err(|e| format!("Microsoft's installer didn't start: {e}"))?;
    if end.success() { Ok(()) } else { Err(format!("Microsoft's installer stopped with 0x{:08X}", end.code().unwrap_or(-1))) }
}
#[cfg(not(windows))]
fn run(_: &Path) -> Result<(), String> { Err("Only on Windows".into()) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn microsofts_rule() {
        for yes in ["131.0.2903.112", "0.0.0.1"] { assert!(is_version(yes)) }
        for no in ["", "0.0.0.0", "null", "1.x"] { assert!(!is_version(no)) }
    }
}
