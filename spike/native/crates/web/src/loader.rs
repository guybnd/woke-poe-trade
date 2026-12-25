//! Starting the engine. Microsoft's loader comes as a static library for MSVC
//! only; other toolchains carry WebView2Loader.dll in the program (build.rs)
//! and put it into a folder beside the browser's own with the first window: once
//! loaded it can't be deleted while the app runs, and a sign-out deletes the browser's.
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2CreateCoreWebView2EnvironmentCompletedHandler as Done;
use webview2_com::CoreWebView2EnvironmentOptions;
use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2EnvironmentOptions;
use windows::core::{HSTRING, PCWSTR, Result};

/// The same for every window: those that share a folder have to agree. No page
/// process kept ready for another site, no page kept for "back": memory for nothing here.
const FLAGS: &str = "--disable-features=SpareRendererForSitePerProcess,BackForwardCache";
/// Drawn without the graphics card, as today's app does: its process holds 24 MB
/// then, not 78, and it stays out of the game's way. What is left of that process
/// and the network's then lives in the browser's own, and none waits for a crash:
/// 20 to 26 MB less, and every tool as fast (laptop, PoE 1).
const NO_CARD: &str = "--disable-gpu --disable-software-rasterizer --in-process-gpu --enable-features=NetworkServiceInProcess2 --disable-breakpad";
/// Our own pages play a whisper's or a live search's sound before the first click,
/// as in today's app. Only in their folder: the trade site and the sign-in have
/// another, and a site inside a tool is silent until it is clicked
/// (crates/pages/src/windows.rs `listen`).
const SOUND: &str = "--autoplay-policy=no-user-gesture-required";
/// A start on saved answers (`WOKE_SAVED_WEB`, for tests) reaches no site at
/// all, in no page, frame or picture: only this PC, where the tests' own are.
const NOWHERE: &str = "--no-proxy-server --host-resolver-rules=\"MAP * ~NOTFOUND , EXCLUDE 127.0.0.1 , EXCLUDE localhost";
/// But for those of `WOKE_SAVED_REAL` (crates/net/src/saved.rs), by plain name. Never the game's own.
fn nowhere(named: &str) -> String {
    let plain = |h: &&str| h.contains('.') && !h.contains("pathofexile") && h.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'.' || b == b'-');
    format!("{NOWHERE}{}\"", named.split(',').map(str::trim).filter(plain).map(|h| format!(" , EXCLUDE {h}")).collect::<String>())
}
/// The player's "Graphics card drawing" as this run started.
pub static CARD: AtomicBool = AtomicBool::new(false);
/// `WOKE_WEB_FLAGS`: these in place of `NO_CARD`, to try some on a PC without a
/// new build. A space alone: with the graphics card.
fn flags(card: bool, own: bool, saved: bool, tried: Option<&str>) -> String {
    let mut base = if own { format!("{FLAGS} {SOUND}") } else { FLAGS.into() };
    if saved { base = format!("{base} {}", nowhere(&std::env::var("WOKE_SAVED_REAL").unwrap_or_default())) }
    match tried.unwrap_or(if card { "" } else { NO_CARD }).trim() { "" => base, more => format!("{base} {more}") }
}
fn options(own: bool) -> ICoreWebView2EnvironmentOptions {
    let flags = flags(CARD.load(Relaxed), own, std::env::var_os("WOKE_SAVED_WEB").is_some(), std::env::var("WOKE_WEB_FLAGS").ok().as_deref());
    let o = CoreWebView2EnvironmentOptions::default();
    // SAFETY: nobody else has it yet.
    unsafe { o.set_additional_browser_arguments(flags) }
    o.into()
}

#[cfg(target_env = "msvc")]
pub fn start(folder: &HSTRING, own: bool, done: &Done) -> Result<()> {
    use super::window::by;
    use webview2_com::Microsoft::Web::WebView2::Win32::CreateCoreWebView2EnvironmentWithOptions;
    by("CreateCoreWebView2EnvironmentWithOptions", unsafe { CreateCoreWebView2EnvironmentWithOptions(PCWSTR::null(), folder, &options(own), done) })
}

#[cfg(not(target_env = "msvc"))]
pub fn start(folder: &HSTRING, own: bool, done: &Done) -> Result<()> {
    use super::window::by;
    use std::ffi::c_void;
    use std::sync::Mutex;
    use windows::Win32::Foundation::ERROR_MOD_NOT_FOUND;
    use windows::Win32::System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW};
    use windows::core::{Error, HRESULT, Interface, s};
    type Create = unsafe extern "system" fn(PCWSTR, PCWSTR, *mut c_void, *mut c_void) -> HRESULT;
    const LOADER: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/WebView2Loader.dll"));
    // Once for the whole run: it stays loaded.
    static CREATE: Mutex<Option<Create>> = Mutex::new(None);
    let mut create = CREATE.lock().unwrap_or_else(|e| e.into_inner());
    if create.is_none() {
        // By its full path: never one that happens to lie in the current folder,
        // and never one that isn't Microsoft's as built in.
        let data = std::path::PathBuf::from(folder.to_os_string());
        let dir = data.parent().unwrap_or(&data).join("engine");
        let file = dir.join("WebView2Loader.dll");
        if std::fs::read(&file).ok().as_deref() != Some(LOADER) {
            std::fs::create_dir_all(&dir).and_then(|()| std::fs::write(&file, LOADER)).or_else(|e| by(&format!("writing WebView2Loader.dll: {e}"), Err(ERROR_MOD_NOT_FOUND.into())))?
        }
        unsafe {
            let library = by("LoadLibrary, WebView2Loader.dll", LoadLibraryExW(&HSTRING::from(file.as_os_str()), None, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32))?;
            let found = GetProcAddress(library, s!("CreateCoreWebView2EnvironmentWithOptions")).ok_or_else(Error::from_thread)?;
            *create = Some(std::mem::transmute::<unsafe extern "system" fn() -> isize, Create>(found));
        }
    }
    let Some(create) = *create else { return Err(ERROR_MOD_NOT_FOUND.into()) };
    unsafe {
        // The engine takes its own hold of them.
        let options = options(own);
        by("CreateCoreWebView2EnvironmentWithOptions", create(PCWSTR::null(), PCWSTR(folder.as_ptr()), options.as_raw(), done.as_raw()).ok())
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_card_is_used_only_when_asked() {
        use super::{FLAGS, NO_CARD, SOUND};
        let flags = |card, tried| super::flags(card, false, false, tried);
        assert_eq!(super::flags(false, true, false, None), format!("{FLAGS} {SOUND} {NO_CARD}"));
        assert_eq!(flags(false, None), format!("{FLAGS} {NO_CARD}"));
        assert_eq!(flags(true, None), FLAGS);
        assert_eq!(flags(false, Some(" ")), FLAGS);
        assert_eq!(flags(false, Some("--in-process-gpu")), format!("{FLAGS} --in-process-gpu"));
    }
    #[test]
    fn a_start_on_saved_answers_reaches_no_site() {
        use super::{NOWHERE, flags};
        // The tools' browser and the one with the login, whatever flags are tried.
        for (own, tried) in [(true, None), (false, None), (true, Some(" ")), (false, Some("--in-process-gpu"))] {
            assert!(flags(false, own, true, tried).contains(NOWHERE));
            assert!(!flags(false, own, false, tried).contains("resolver"));
        }
        assert_eq!(super::nowhere(""), format!("{NOWHERE}\""));
        assert_eq!(super::nowhere("www.poelab.com, www.pathofexile.com,*,*.com,a.b\" --x"), format!("{NOWHERE} , EXCLUDE www.poelab.com\""));
    }
}
