//! Starting the engine. Microsoft's loader comes as a static library for MSVC
//! only; other toolchains carry WebView2Loader.dll in the program (build.rs)
//! and put it into the browser's own folder with the first window.
use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2CreateCoreWebView2EnvironmentCompletedHandler as Done;
use webview2_com::CoreWebView2EnvironmentOptions;
use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2EnvironmentOptions;
use windows::core::{HSTRING, PCWSTR, Result};

/// The same for every window: those that share a folder have to agree. No page
/// process kept ready for another site, no page kept for "back": memory for nothing here.
const FLAGS: &str = "--disable-features=SpareRendererForSitePerProcess,BackForwardCache";
/// `WOKE_WEB_FLAGS`: more of them, to try one on a PC without a new build.
fn options() -> ICoreWebView2EnvironmentOptions {
    let flags = match std::env::var("WOKE_WEB_FLAGS") { Ok(more) => format!("{FLAGS} {more}"), Err(_) => FLAGS.to_string() };
    let o = CoreWebView2EnvironmentOptions::default();
    // SAFETY: nobody else has it yet.
    unsafe { o.set_additional_browser_arguments(flags) }
    o.into()
}

#[cfg(target_env = "msvc")]
pub fn start(folder: &HSTRING, done: &Done) -> Result<()> {
    use webview2_com::Microsoft::Web::WebView2::Win32::CreateCoreWebView2EnvironmentWithOptions;
    unsafe { CreateCoreWebView2EnvironmentWithOptions(PCWSTR::null(), folder, &options(), done) }
}

#[cfg(not(target_env = "msvc"))]
pub fn start(folder: &HSTRING, done: &Done) -> Result<()> {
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
        let options = options();
        create(PCWSTR::null(), PCWSTR(folder.as_ptr()), options.as_raw(), done.as_raw()).ok()
    }
}
