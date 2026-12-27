//! The overlay stays on screen for a screen snip (snip-hold.ts). Win + Shift +
//! S, and Print Screen, bring up a tool that takes the keyboard from the game,
//! which hides the overlay before the picture is taken.
//!
//! After those keys a hide waits while a snipping tool is in front, and
//! happens as soon as something else is, unless the game or the overlay has
//! the keyboard again. Without the keys every hide happens at once.
//!
//! The clock is the caller's, in milliseconds. `next` says when to call `tick`.

/// How long after the keys a hide still waits: the tool can take many seconds to start.
pub const ARMED: u64 = 20_000;
/// A hide never waits longer than this.
pub const LONGEST: u64 = 60_000;
/// Nothing is known of what's in front.
pub const UNKNOWN: u64 = 8_000;
/// Another program is in front. The game's own focus may lag a little.
pub const OTHER: u64 = 300;
/// Windows' own shell is, before the tool has shown up: it may be on its way.
pub const SHELL: u64 = 3_000;

const TOOLS: [&str; 7] = ["SnippingTool", "ScreenClippingHost", "ScreenSketch", "ShareX", "Greenshot", "Lightshot", "Flameshot"];
const WINDOWS_OWN: [&str; 7] = ["explorer", "ShellExperienceHost", "ShellHost", "StartMenuExperienceHost", "SearchHost", "dwm", ""];

/// `name`: the program's, without ".exe".
pub fn is_tool(name: &str) -> bool { TOOLS.iter().any(|t| t.eq_ignore_ascii_case(name)) }
/// Windows' shell, or no window at all.
pub fn is_shell(name: &str) -> bool { WINDOWS_OWN.iter().any(|t| t.eq_ignore_ascii_case(name)) }

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Held { pub win: bool, pub shift: bool, pub ctrl: bool, pub alt: bool }
/// `key`: Windows' code for the key that went down. Print Screen counts alone
/// only: with Win or Alt it saves a picture with no tool.
pub fn is_key(key: u16, held: Held) -> bool {
    const S: u16 = 0x53;
    const PRINT_SCREEN: u16 = 0x2C;
    key == PRINT_SCREEN && held == Held::default() || key == S && held == Held { win: true, shift: true, ..Held::default() }
}

/// How long after Win and Shift were seen held an S that is let go still counts with them.
const TOGETHER: u64 = 1_000;
/// The player's keys as they are told. Windows may tell nothing of a press that is a hotkey of its own, as Win +
/// Shift + S is, but only that the key was let go: that counts then.
#[derive(Debug, Default)]
pub struct Keys {
    /// The key that went down last, until it's let go.
    down: u16,
    /// When Win and Shift alone were last seen held.
    ready: Option<u64>,
    /// The key that asked on its press, until it's let go: its release doesn't ask again, whatever went down since.
    asked: Option<u16>,
}
impl Keys {
    /// True: a snip is asked for. `held`: what is held with the key now.
    pub fn told(&mut self, key: u16, down: bool, held: Held, now: u64) -> bool {
        const S: u16 = 0x53;
        /// Shift and Win: either, left, right.
        const HOLDS: [u16; 5] = [0x10, 0xA0, 0xA1, 0x5B, 0x5C];
        let both = Held { win: true, shift: true, ..Held::default() };
        if down {
            if held == both { self.ready = Some(now) }
            let asks = std::mem::replace(&mut self.down, key) != key && is_key(key, held);
            // A new Win + Shift is a new snip, also when the last release was never told.
            if asks { self.asked = Some(key) } else if HOLDS.contains(&key) { self.asked = None }
            return asks
        }
        let asked = self.asked.take_if(|k| *k == key).is_some();
        if self.down == key { self.down = 0; return false }
        if asked { return false }
        is_key(key, held) || key == S && self.ready.take().is_some_and(|at| now.saturating_sub(at) <= TOGETHER)
    }
}

#[derive(Debug, Default)]
pub struct Hold {
    /// Until when a hide waits; none while nothing was pressed.
    armed: Option<u64>,
    /// A hide waits, and until when at most.
    held: Option<u64>,
    /// What's in front, once known.
    front: Option<String>,
    seen_tool: bool,
    check: Option<u64>,
}
impl Hold {
    /// The keys were pressed, with the game or the overlay in front.
    pub fn arm(&mut self, now: u64) {
        if self.armed.is_none() { (self.front, self.seen_tool) = (None, false) }
        self.armed = Some(now + ARMED);
    }
    /// While true, `front` wants to hear what's in front: now, and at each change.
    pub fn watches(&self) -> bool { self.armed.is_some() }
    /// The overlay is about to hide. True: it stays for now, and `tick` says when to hide.
    pub fn stays(&mut self, now: u64) -> bool {
        if self.held.is_some() { return true }
        if self.armed.is_none_or(|until| now >= until) { return false }
        self.held = Some(now + LONGEST);
        self.judge(now);
        true
    }
    /// A hide waits now.
    pub fn waits(&self) -> bool { self.held.is_some() }
    /// The game or the overlay has the keyboard again.
    pub fn back(&mut self) { *self = Hold::default() }
    pub fn front(&mut self, now: u64, name: &str) {
        if !self.watches() || self.front.as_deref() == Some(name) { return }
        self.seen_tool |= is_tool(name);
        self.front = Some(name.into());
        if self.held.is_some() { self.judge(now) }
    }
    fn judge(&mut self, now: u64) {
        self.check = match self.front.as_deref() {
            None => Some(now + UNKNOWN),
            Some(name) if is_tool(name) => None,
            Some(name) => Some(now + if !self.seen_tool && is_shell(name) { SHELL } else { OTHER }),
        };
    }
    pub fn next(&self) -> Option<u64> {
        match self.held { Some(most) => Some(self.check.map_or(most, |c| c.min(most))), None => self.armed }
    }
    /// True: hide the overlay now, unless the game or the overlay has the keyboard.
    pub fn tick(&mut self, now: u64) -> bool {
        if self.next().is_none_or(|at| now < at) { return false }
        let held = self.held.is_some();
        self.back();
        held
    }
}

/// The program in front, by its file's name. Empty: none, or Windows won't say.
#[cfg(windows)]
pub fn in_front() -> String {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW};
    use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
    use windows::core::PWSTR;
    let mut path = [0u16; 1024];
    let mut len = path.len() as u32;
    // SAFETY: plain calls; the handle is closed, and `len` is the room in `path`.
    unsafe {
        let mut id = 0;
        GetWindowThreadProcessId(GetForegroundWindow(), Some(&mut id));
        if id == 0 { return String::new() }
        let Ok(process) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id) else { return String::new() };
        let got = QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, PWSTR(path.as_mut_ptr()), &mut len);
        let _ = CloseHandle(process);
        if got.is_err() { return String::new() }
    }
    let path = String::from_utf16_lossy(&path[..len as usize]);
    std::path::Path::new(&path).file_stem().map_or(String::new(), |n| n.to_string_lossy().into_owned())
}
/// Whether Win + Shift + S is held now, whatever was told of it.
#[cfg(windows)]
pub fn is_held() -> bool {
    use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
    // SAFETY: only asks.
    unsafe { GetAsyncKeyState(0x53) < 0 && is_key(0x53, held()) }
}
/// What is held with the key that just went down.
#[cfg(windows)]
pub fn held() -> Held {
    use windows::Win32::UI::Input::KeyboardAndMouse::*;
    // SAFETY: only asks.
    let down = |k: VIRTUAL_KEY| unsafe { GetAsyncKeyState(k.0 as i32) } < 0;
    Held { win: down(VK_LWIN) || down(VK_RWIN), shift: down(VK_SHIFT), ctrl: down(VK_CONTROL), alt: down(VK_MENU) }
}
