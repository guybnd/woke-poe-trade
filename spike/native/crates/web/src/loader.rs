//! Starting the engine. Microsoft's loader comes as a static library for MSVC
//! only; other toolchains carry WebView2Loader.dll in the program (build.rs)
//! and put it into the browser's own folder with the first window.
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2CreateCoreWebView2EnvironmentCompletedHandler as Done;
use webview2_com::CoreWebView2EnvironmentOptions;
use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2EnvironmentOptions;
use windows::core::{HSTRING, PCWSTR, Result};

/// The same for every window: those that share a folder have to agree. No page
/// process kept ready for another site, no page kept for "back": memory for nothing here.
const FLAGS: &str = "--disable-features=SpareRendererForSitePerProcess,BackForwardCache";
/// Drawn without the graphics card, as today's app does: its process holds 24 MB
/// then, not 78, and it stays out of the game's way.
const NO_CARD: &str = "--disable-gpu --disable-software-rasterizer";
/// Our own pages play a whisper's or a live search's sound before the first click,
/// as in today's app. Only in their folder: the trade site and the sign-in have
/// another, and a site inside a tool is silent until it is clicked
/// (crates/pages/src/windows.rs `listen`).
const SOUND: &str = "--autoplay-policy=no-user-gesture-required";
/// The player's "Graphics card drawing" as this run started.
pub static CARD: AtomicBool = AtomicBool::new(false);
/// `WOKE_WEB_FLAGS`: these in place of `NO_CARD`, to try some on a PC without a
/// new build. A space alone: with the graphics card.
fn flags(card: bool, own: bool, tried: Option<&str>) -> String {
    let base = if own { format!("{FLAGS} {SOUND}") } else { FLAGS.into() };
    match tried.unwrap_or(if card { "" } else { NO_CARD }).trim() { "" => base, more => format!("{base} {more}") }
}
fn options(own: bool) -> ICoreWebView2EnvironmentOptions {
    let flags = flags(CARD.load(Relaxed), own, std::env::var("WOKE_WEB_FLAGS").ok().as_deref());
    let o = CoreWebView2EnvironmentOptions::default();
    // SAFETY: nobody else has it yet.
    unsafe { o.set_additional_browser_arguments(flags) }
    o.into()
}

#[cfg(target_env = "msvc")]
pub fn start(folder: &HSTRING, own: bool, done: &Done) -> Result<()> {
    use webview2_com::Microsoft::Web::WebView2::Win32::CreateCoreWebView2EnvironmentWithOptions;
    unsafe { CreateCoreWebView2EnvironmentWithOptions(PCWSTR::null(), folder, &options(own), done) }
}

#[cfg(not(target_env = "msvc"))]
pub fn start(folder: &HSTRING, own: bool, done: &Done) -> Result<()> {
    use std::ffi::c_void;
    use windows::Win32::Foundation::ERROR_MOD_NOT_FOUND;
    use windows::Win32::System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW};
    use windows::core::{Error, HRESULT, Interface, s};
    type Create = unsafe extern "system" fn(PCWSTR, PCWSTR, *mut c_void, *mut c_void) -> HRESULT;
    const LOADER: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/WebView2Loader.dll"));
    // By its full path: never one that happens to lie in the current folder,
    // and never one that isn't Microsoft's as built in.
    let file = std::path::PathBuf::from(folder.to_os_string()).join("WebView2Loader.dll");
    if std::fs::read(&file).ok().as_deref() != Some(LOADER) { std::fs::write(&file, LOADER).map_err(|_| Error::from(ERROR_MOD_NOT_FOUND))? }
    unsafe {
        let library = LoadLibraryExW(&HSTRING::from(file.as_os_str()), None, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32)?;
        let create = GetProcAddress(library, s!("CreateCoreWebView2EnvironmentWithOptions")).ok_or_else(Error::from_thread)?;
        let create: Create = std::mem::transmute(create);
        // The engine takes its own hold of them.
        let options = options(own);
        create(PCWSTR::null(), PCWSTR(folder.as_ptr()), options.as_raw(), done.as_raw()).ok()
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_card_is_used_only_when_asked() {
        use super::{FLAGS, NO_CARD, SOUND};
        let flags = |card, tried| super::flags(card, false, tried);
        assert_eq!(super::flags(false, true, None), format!("{FLAGS} {SOUND} {NO_CARD}"));
        assert_eq!(flags(false, None), format!("{FLAGS} {NO_CARD}"));
        assert_eq!(flags(true, None), FLAGS);
        assert_eq!(flags(false, Some(" ")), FLAGS);
        assert_eq!(flags(false, Some("--in-process-gpu")), format!("{FLAGS} --in-process-gpu"));
    }
}
