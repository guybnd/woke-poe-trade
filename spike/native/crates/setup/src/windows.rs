//! Windows' own file dialogs and folders, for the app's `Desk`.
//! Compiled for Windows but never run yet: nobody has seen these dialogs.
use crate::desk::{Ask, What};
use crate::game_config::Places;
use std::ffi::c_void;
use std::path::PathBuf;
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize};
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::{
    FOLDERID_Documents, FOLDERID_Profile, FOLDERID_RoamingAppData, FOS_FORCEFILESYSTEM, FOS_NOCHANGEDIR, FOS_PICKFOLDERS, FileOpenDialog, FileSaveDialog, IFileDialog, IShellItem, KF_FLAG_DEFAULT, SHCreateItemFromParsingName,
    SHGetKnownFolderPath, SIGDN_FILESYSPATH,
};
use windows::core::{GUID, HSTRING, PCWSTR, PWSTR, Result};

/// Shows the dialog and waits for it, on a thread of its own: Windows wants
/// one, and the caller's may be set up otherwise. `owner`: the window it
/// belongs to, which takes no clicks meanwhile.
pub fn pick(ask: &Ask, owner: Option<isize>) -> Option<PathBuf> {
    let mut ask = ask.clone();
    // Where it opens; for `Save` only a name.
    ask.start = ask.start.filter(|s| (ask.what == What::Save && !s.contains(['\\', '/', ':'])) || woke_made_up::may(std::path::Path::new(s)));
    woke_base::spawn("file window", move || unsafe {
        let com = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        let out = show(&ask, owner).ok();
        if com {
            CoUninitialize();
        }
        out
    })
    .join()
    .ok()?
    .filter(|p| woke_made_up::may(p))
}

unsafe fn show(ask: &Ask, owner: Option<isize>) -> Result<PathBuf> {
    unsafe {
        let dialog: IFileDialog = CoCreateInstance(if ask.what == What::Save { &FileSaveDialog } else { &FileOpenDialog }, None, CLSCTX_INPROC_SERVER)?;
        let mut options = dialog.GetOptions()? | FOS_FORCEFILESYSTEM | FOS_NOCHANGEDIR;
        if ask.what == What::Folder {
            options |= FOS_PICKFOLDERS;
        }
        dialog.SetOptions(options)?;
        if let Some(title) = &ask.title {
            dialog.SetTitle(&HSTRING::from(title))?;
        }
        if let Some((label, endings)) = &ask.kinds {
            let (label, spec) = (HSTRING::from(label), HSTRING::from(endings.iter().map(|e| format!("*.{e}")).collect::<Vec<_>>().join(";")));
            // Windows copies the list.
            dialog.SetFileTypes(&[COMDLG_FILTERSPEC { pszName: PCWSTR(label.as_ptr()), pszSpec: PCWSTR(spec.as_ptr()) }])?;
            if ask.what == What::Save {
                dialog.SetDefaultExtension(&HSTRING::from(&endings[0]))?;
            }
        }
        match (&ask.start, ask.what) {
            (Some(name), What::Save) => dialog.SetFileName(&HSTRING::from(name))?,
            // A file opens its folder with the name filled in. One that has gone changes nothing.
            (Some(at), _) => {
                let at = PathBuf::from(at);
                let folder = if at.is_dir() { Some(at.as_path()) } else { at.parent() };
                if let Some(item) = folder.and_then(|f| SHCreateItemFromParsingName::<_, _, IShellItem>(&HSTRING::from(f.as_os_str()), None).ok()) {
                    dialog.SetFolder(&item)?;
                }
                if let Some(name) = at.file_name().filter(|_| !at.is_dir()) {
                    dialog.SetFileName(&HSTRING::from(name))?;
                }
            }
            _ => {}
        }
        // An error is a cancelled dialog too.
        dialog.Show(owner.map(|h| HWND(h as *mut c_void)))?;
        text(dialog.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?)
    }
}

unsafe fn text(p: PWSTR) -> Result<PathBuf> {
    unsafe {
        let s = p.to_hstring();
        CoTaskMemFree(Some(p.0 as *const c_void));
        Ok(PathBuf::from(s.to_os_string()))
    }
}

/// `made`: where it lies in a test's made-up home.
fn known(id: &GUID, made: &str) -> Option<PathBuf> {
    if let Some(at) = woke_home::at(made) { return Some(at) }
    unsafe { text(SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok()?).ok() }
}

/// Documents (wherever the player moved them) and the user's own folder.
pub fn places() -> Places {
    if let Some(pc) = woke_made_up::pc() { return Places { documents: pc.documents.clone(), home: pc.home.clone() } }
    Places { documents: known(&FOLDERID_Documents, woke_home::DOCUMENTS).unwrap_or_default(), home: known(&FOLDERID_Profile, "").unwrap_or_default() }
}

/// Where today's app keeps its settings, whether or not they are there.
pub fn todays_folder() -> Option<PathBuf> {
    if let Some(pc) = woke_made_up::pc() { return Some(crate::desk::todays_folder(&pc.roaming)) }
    known(&FOLDERID_RoamingAppData, woke_home::ROAMING).map(|d| crate::desk::todays_folder(&d))
}
/// The one the first start takes over.
pub fn source() -> Option<PathBuf> {
    if let Some(pc) = woke_made_up::pc() { return crate::takeover::source(&pc.roaming) }
    known(&FOLDERID_RoamingAppData, woke_home::ROAMING).and_then(|d| crate::takeover::source(&d))
}
