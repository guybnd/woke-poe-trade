//! The app as administrator, for players whose game runs so (run-as-admin.ts):
//! Windows then keeps this app from reading items and sending keys. Nobody else
//! sees any of it. Windows asks at each such start; that can't be skipped.
use std::sync::{Mutex, MutexGuard};

/// None: Windows didn't say.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rights { pub elevated: Option<bool>, /** The account is one of the administrators. */ pub admin: Option<bool> }

/// From the ids of this program's groups and its integrity level. The
/// administrators' group is there, "for deny only", while not elevated.
pub fn read<'a>(ids: impl IntoIterator<Item = &'a str>) -> Rights {
    let (mut level, mut admin) = (None, false);
    for id in ids {
        if let Some(l) = id.strip_prefix("S-1-16-") { level = Some(level == Some(true) || l == "12288" || l == "16384") }
        admin |= id == "S-1-5-32-544";
    }
    Rights { elevated: level, admin: level.map(|_| admin) }
}

/// Anyone else would be asked for another account's password, and the app
/// would run as that account, with its settings.
pub fn can_offer(rights: Rights, can_restart: bool) -> bool { can_restart && rights == Rights { elevated: Some(false), admin: Some(true) } }

/// Arguments as one line, the way Windows programs take them apart again.
pub fn joined(args: &[String]) -> String {
    let one = |a: &String| {
        if !a.is_empty() && !a.contains([' ', '\t', '\n', '"']) { return a.clone() }
        let (mut out, mut slashes) = (String::from("\""), 0);
        for c in a.chars() {
            match c {
                '\\' => slashes += 1,
                '"' => { out.push_str(&"\\".repeat(slashes + 1)); slashes = 0 }
                _ => slashes = 0,
            }
            out.push(c);
        }
        out.push_str(&"\\".repeat(slashes));
        out + "\""
    };
    args.iter().map(one).collect::<Vec<_>>().join(" ")
}

pub const TITLE: &str = "PoE window - No access";
pub const ASKS: &str = "Path of Exile is running as admin";
pub const WHY: &str = "Windows blocks this app from reading items and sending keys to the game until it runs as admin too.";
pub const RESTART: &str = "Restart as admin";
pub const NOT_NOW: &str = "Not now";
pub const ALWAYS: &str = "Always start as admin";
const BY_HAND: &str = "Path of Exile is running with administrator rights.\n\nYou need to restart Woke PoE Trade with administrator rights.";
const BOTH_ARE: &str = "Path of Exile is running with rights this app doesn't have, though it runs as admin too.\n\nStart both from the same Windows account.";

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Started { Yes, /** The player said no to Windows. */ Declined, Failed }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Answer { pub restart: bool, pub always: bool }

/// What only the app can do. `ask` and `start` wait for the player.
pub trait Desk {
    fn rights(&self) -> Rights;
    fn can_restart(&self) -> bool;
    /// `alwaysAdmin` of the app's own switches.
    fn always(&self) -> bool;
    fn set_always(&self, on: bool);
    /// The question, its box ticked as `always` says.
    fn ask(&self, always: bool) -> Answer;
    /// Says what the player can do by hand.
    fn tell(&self, words: &str);
    /// An elevated copy, which waits for this one to end.
    fn start(&self) -> Started;
    fn quit(&self);
}

#[derive(Default)]
struct State { asking: bool, dismissed: bool, starting: bool, quitting: bool }
/// Its calls wait for the player: never on the window's thread.
pub struct Admin<D> { desk: D, state: Mutex<State> }
impl<D: Desk> Admin<D> {
    pub fn new(desk: D) -> Self { Admin { desk, state: Mutex::default() } }
    pub fn desk(&self) -> &D { &self.desk }
    fn state(&self) -> MutexGuard<'_, State> { self.state.lock().unwrap_or_else(|e| e.into_inner()) }

    fn restart(&self) -> Started {
        {
            let mut s = self.state();
            if s.quitting || s.starting { return Started::Declined }
            s.starting = true;
        }
        let done = self.desk.start();
        let mut s = self.state();
        (s.starting, s.quitting) = (false, done == Started::Yes);
        drop(s);
        if done == Started::Yes { self.desk.quit() }
        done
    }
    fn by_hand(&self, rights: Rights) { self.desk.tell(if rights.elevated == Some(true) { BOTH_ARE } else { BY_HAND }) }

    /// The game's window is out of reach. After "Not now" it's quiet for this
    /// run; the icon by the clock still offers it.
    pub fn no_access(&self) {
        {
            let mut s = self.state();
            if s.asking || s.dismissed || s.quitting { return }
            s.asking = true;
        }
        let rights = self.desk.rights();
        if can_offer(rights, self.desk.can_restart()) {
            let always = self.desk.always();
            let answer = self.desk.ask(always);
            if answer.always != always { self.desk.set_always(answer.always) }
            if !answer.restart { self.state().dismissed = true }
            else if self.restart() == Started::Failed { self.by_hand(rights) }
        } else { self.by_hand(rights) }
        self.state().asking = false;
    }
    /// "Restart as admin" at the icon by the clock.
    pub fn picked(&self) { if self.restart() == Started::Failed { self.by_hand(self.desk.rights()) } }
    /// Whether the icon's menu has it: the game is out of reach, and it would help.
    pub fn offered(&self) -> bool { can_offer(self.desk.rights(), self.desk.can_restart()) }
    /// At the start, before the game: for a player who always wants it. True:
    /// an elevated copy starts, and this one ends. `again`: this is that copy,
    /// which never starts another.
    pub fn at_start(&self, again: bool) -> bool {
        !again && self.desk.always() && self.offered() && self.restart() == Started::Yes
    }
}

#[cfg(windows)]
mod windows_side {
    use super::*;
    use std::path::Path;
    use windows::Win32::Foundation::*;
    use windows::Win32::Security::Authorization::ConvertSidToStringSidW;
    use windows::Win32::Security::*;
    use windows::Win32::System::ApplicationInstallationAndServicing::*;
    use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoInitializeEx, CoUninitialize};
    use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
    use windows::Win32::System::WindowsProgramming::{ACTCTX_FLAG_ASSEMBLY_DIRECTORY_VALID, ACTCTX_FLAG_RESOURCE_NAME_VALID};
    use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
    use windows::Win32::UI::Controls::*;
    use windows::Win32::UI::Shell::{SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SHELLEXECUTEINFOW, ShellExecuteExW};
    use windows::Win32::UI::WindowsAndMessaging::*;
    use windows::core::{BOOL, HRESULT, HSTRING, PCWSTR, PWSTR, s, w};

    /// False: Windows keeps this app's keys from that window. As the overlay
    /// library of today's app finds it out: with a message that means nothing.
    pub fn can_reach(window: isize) -> bool {
        // SAFETY: a message of a name nobody else uses, which every window ignores.
        unsafe {
            let test = RegisterWindowMessageW(w!("woke-native-access-test"));
            match PostMessageW(Some(HWND(window as _)), test, WPARAM(0), LPARAM(0)) { Err(e) => e.code() != ERROR_ACCESS_DENIED.to_hresult(), Ok(()) => true }
        }
    }

    unsafe fn asked(token: HANDLE, what: TOKEN_INFORMATION_CLASS) -> Option<Vec<u64>> {
        unsafe {
            let mut len = 0;
            let _ = GetTokenInformation(token, what, None, 0, &mut len);
            // In eights, so that what's read from it is aligned.
            let mut room = vec![0u64; (len as usize).div_ceil(8)];
            GetTokenInformation(token, what, Some(room.as_mut_ptr().cast()), len, &mut len).ok()?;
            (len > 0).then_some(room)
        }
    }
    unsafe fn id(sid: PSID) -> Option<String> {
        unsafe {
            let mut text = PWSTR::null();
            ConvertSidToStringSidW(sid, &mut text).ok()?;
            let out = text.to_string().ok();
            let _ = LocalFree(Some(HLOCAL(text.0.cast())));
            out
        }
    }
    /// This program's.
    pub fn rights() -> Rights {
        // SAFETY: Windows fills each buffer with the struct it is read as, and the ids in it point into it.
        unsafe {
            let mut token = HANDLE::default();
            if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).is_err() { return Rights::default() }
            let mut ids = vec![];
            if let Some(room) = asked(token, TokenGroups) {
                let groups = room.as_ptr().cast::<TOKEN_GROUPS>();
                let first = (&raw const (*groups).Groups).cast::<SID_AND_ATTRIBUTES>();
                for i in 0..(*groups).GroupCount as usize { ids.extend(id((*first.add(i)).Sid)) }
            }
            if let Some(room) = asked(token, TokenIntegrityLevel) { ids.extend(id((*room.as_ptr().cast::<TOKEN_MANDATORY_LABEL>()).Label.Sid)) }
            let _ = CloseHandle(token);
            read(ids.iter().map(String::as_str))
        }
    }

    /// Starts the program as administrator: Windows asks the player first.
    pub fn start(exe: &Path, args: &[String]) -> Started {
        let (file, args) = (HSTRING::from(exe.as_os_str()), HSTRING::from(joined(args)));
        let mut info = SHELLEXECUTEINFOW {
            cbSize: size_of::<SHELLEXECUTEINFOW>() as u32, fMask: SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI, lpVerb: w!("runas"),
            lpFile: PCWSTR(file.as_ptr()), lpParameters: PCWSTR(args.as_ptr()), nShow: SW_SHOWNORMAL.0, ..Default::default()
        };
        // SAFETY: the texts outlive the call. The shell wants COM on the calling thread.
        unsafe {
            let com = CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE).is_ok();
            let done = ShellExecuteExW(&mut info);
            if com { CoUninitialize() }
            match done { Ok(()) => Started::Yes, Err(e) if e.code() == ERROR_CANCELLED.to_hresult() => Started::Declined, Err(_) => Started::Failed }
        }
    }

    pub fn tell(words: &str) {
        let words = HSTRING::from(words);
        // SAFETY: a box of Windows' own.
        unsafe { MessageBoxW(None, &words, &HSTRING::from(TITLE), MB_OK | MB_ICONWARNING | MB_SETFOREGROUND | MB_TOPMOST); }
    }

    type Dialog = unsafe extern "system" fn(*const TASKDIALOGCONFIG, *mut i32, *mut i32, *mut BOOL) -> HRESULT;
    unsafe extern "system" fn in_front(window: HWND, what: TASKDIALOG_NOTIFICATIONS, _: WPARAM, _: LPARAM, _: isize) -> HRESULT {
        // SAFETY: the dialog's own window, on its own thread. The game is in front of it otherwise.
        if what == TDN_CREATED { unsafe { let _ = SetWindowPos(window, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE); let _ = SetForegroundWindow(window); } }
        S_OK
    }
    /// A dialog with a box to tick is only in Windows' newer controls, which a
    /// program gets by asking for them: here for this one call.
    unsafe fn dialog(always: bool) -> Option<Answer> {
        const PICKED: i32 = 100;
        unsafe {
            let shell = HSTRING::from("shell32.dll");
            let folder = HSTRING::from(std::path::Path::new(&std::env::var_os("SystemRoot")?).join("System32").as_os_str());
            // Explorer's own request for them is resource 124 of shell32.
            let context = CreateActCtxW(&ACTCTXW {
                cbSize: size_of::<ACTCTXW>() as u32, dwFlags: ACTCTX_FLAG_RESOURCE_NAME_VALID | ACTCTX_FLAG_ASSEMBLY_DIRECTORY_VALID,
                lpSource: PCWSTR(shell.as_ptr()), lpAssemblyDirectory: PCWSTR(folder.as_ptr()), lpResourceName: PCWSTR(124 as _), ..Default::default()
            }).ok()?;
            let mut cookie = 0;
            let answer = ActivateActCtx(Some(context), &mut cookie).ok().and_then(|()| {
                let found = LoadLibraryW(w!("comctl32.dll")).ok().and_then(|lib| GetProcAddress(lib, s!("TaskDialogIndirect")));
                let show: Option<Dialog> = found.map(|f| std::mem::transmute(f));
                let texts = [TITLE, ASKS, WHY, RESTART, NOT_NOW, ALWAYS].map(HSTRING::from);
                let t = |i: usize| PCWSTR(texts[i].as_ptr());
                let buttons = [TASKDIALOG_BUTTON { nButtonID: PICKED, pszButtonText: t(3) }, TASKDIALOG_BUTTON { nButtonID: IDCANCEL.0, pszButtonText: t(4) }];
                let mut config = TASKDIALOGCONFIG {
                    cbSize: size_of::<TASKDIALOGCONFIG>() as u32, dwFlags: TDF_ALLOW_DIALOG_CANCELLATION | if always { TDF_VERIFICATION_FLAG_CHECKED } else { Default::default() },
                    pszWindowTitle: t(0), pszMainInstruction: t(1), pszContent: t(2), pszVerificationText: t(5),
                    cButtons: 2, pButtons: buttons.as_ptr(), nDefaultButton: PICKED, pfCallback: Some(in_front), ..Default::default()
                };
                config.Anonymous1.pszMainIcon = TD_WARNING_ICON;
                let (mut button, mut ticked) = (0, BOOL::from(always));
                let shown = show.is_some_and(|show| show(&config, &mut button, std::ptr::null_mut(), &mut ticked).is_ok());
                let _ = DeactivateActCtx(0, cookie);
                shown.then(|| Answer { restart: button == PICKED, always: ticked.as_bool() })
            });
            ReleaseActCtx(context);
            answer
        }
    }
    /// Shows the question and waits for it. Without the box to tick where
    /// Windows can't: the icon's menu has that switch too.
    pub fn ask(always: bool) -> Answer {
        // SAFETY: every text and struct outlives the call that reads it.
        unsafe {
            dialog(always).unwrap_or_else(|| {
                let words = HSTRING::from(format!("{ASKS}\n\n{WHY}\n\n{RESTART}?"));
                let answer = MessageBoxW(None, &words, &HSTRING::from(TITLE), MB_YESNO | MB_ICONWARNING | MB_SETFOREGROUND | MB_TOPMOST);
                Answer { restart: answer == IDYES, always }
            })
        }
    }
}
#[cfg(windows)]
pub use windows_side::{ask, can_reach, rights, start, tell};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn arguments_arrive_whole() {
        let line = |a: &[&str]| joined(&a.iter().map(|a| a.to_string()).collect::<Vec<_>>());
        assert_eq!(line(&["--after", "12"]), "--after 12");
        assert_eq!(line(&["two words", "", r"C:\a b\", r#"say "hi""#, r#"\""#]), r#""two words" "" "C:\a b\\" "say \"hi\"" "\\\"""#);
    }
}
