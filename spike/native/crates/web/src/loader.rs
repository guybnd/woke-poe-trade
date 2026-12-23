//! Starting the engine. Microsoft's loader comes as a static library for MSVC
//! only; other toolchains get WebView2Loader.dll, which goes beside the program
//! (tools/webview2-loader.sh). It's loaded with the first window, so the app
//! starts the same with or without it.
use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2CreateCoreWebView2EnvironmentCompletedHandler as Done;
use windows::core::{HSTRING, PCWSTR, Result};

#[cfg(target_env = "msvc")]
pub fn start(folder: &HSTRING, done: &Done) -> Result<()> {
    use webview2_com::Microsoft::Web::WebView2::Win32::{CreateCoreWebView2EnvironmentWithOptions, ICoreWebView2EnvironmentOptions};
    unsafe { CreateCoreWebView2EnvironmentWithOptions(PCWSTR::null(), folder, None::<&ICoreWebView2EnvironmentOptions>, done) }
}

#[cfg(not(target_env = "msvc"))]
pub fn start(folder: &HSTRING, done: &Done) -> Result<()> {
    use std::ffi::c_void;
    use windows::Win32::Foundation::ERROR_MOD_NOT_FOUND;
    use windows::Win32::System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW};
    use windows::core::{Error, HRESULT, Interface, s};
    type Create = unsafe extern "system" fn(PCWSTR, PCWSTR, *mut c_void, *mut c_void) -> HRESULT;
    // By its full path: never one that happens to lie in the current folder.
    let file = std::env::current_exe().ok().and_then(|exe| Some(exe.parent()?.join("WebView2Loader.dll"))).ok_or_else(|| Error::from(ERROR_MOD_NOT_FOUND))?;
    unsafe {
        let library = LoadLibraryExW(&HSTRING::from(file.as_os_str()), None, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32)?;
        let create = GetProcAddress(library, s!("CreateCoreWebView2EnvironmentWithOptions")).ok_or_else(Error::from_thread)?;
        let create: Create = std::mem::transmute(create);
        create(PCWSTR::null(), PCWSTR(folder.as_ptr()), std::ptr::null_mut(), done.as_raw()).ok()
    }
}
