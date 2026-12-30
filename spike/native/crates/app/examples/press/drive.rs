//! The app driven line by line from outside: presses, windows beside it, snips, and what is in front.
use super::*;

/// The loudest the program and all it started were, 0 to 1. None: nothing here plays sound.
/// What a muted page would play doesn't count, as nobody hears it.
pub fn sound(app: u32, long: Duration) -> Option<f32> {
    use windows::Win32::Media::Audio::Endpoints::IAudioMeterInformation;
    use windows::Win32::Media::Audio::{IAudioSessionControl2, IAudioSessionManager2, IMMDeviceEnumerator, MMDeviceEnumerator, eConsole, eRender};
    use windows::Win32::System::Com::{CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx};
    use windows::core::Interface;
    let mut top = 0f32;
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let all: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
        let sessions: IAudioSessionManager2 = all.GetDefaultAudioEndpoint(eRender, eConsole).ok()?.Activate(CLSCTX_ALL, None).ok()?;
        let from = Instant::now();
        while from.elapsed() < long {
            // A session is new once something first plays; so may be the process.
            let ours = family(app);
            let list = sessions.GetSessionEnumerator().ok()?;
            for i in 0..list.GetCount().unwrap_or(0) {
                let Ok(one) = list.GetSession(i) else { continue };
                if !one.cast::<IAudioSessionControl2>().and_then(|c| c.GetProcessId()).is_ok_and(|p| ours.contains(&p)) { continue }
                if let Ok(peak) = one.cast::<IAudioMeterInformation>().and_then(|m| m.GetPeakValue()) { top = top.max(peak) }
            }
            std::thread::sleep(Duration::from_millis(15));
        }
    }
    Some(top)
}
/// A program, what it started, and what those started.
pub fn family(app: u32) -> Vec<u32> {
    use windows::Win32::System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS};
    let mut all = vec![];
    unsafe {
        let Ok(s) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return vec![app] };
        let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut more = Process32FirstW(s, &mut e).is_ok();
        while more { all.push((e.th32ProcessID, e.th32ParentProcessID)); more = Process32NextW(s, &mut e).is_ok() }
        let _ = CloseHandle(s);
    }
    let mut ours = vec![app];
    let mut i = 0;
    while i < ours.len() { let p = ours[i]; ours.extend(all.iter().filter(|a| a.1 == p && !ours.contains(&a.0)).map(|a| a.0).collect::<Vec<_>>()); i += 1 }
    ours
}

/// The program in front, by its file's name.
pub fn front_name() -> String { woke_desktop::snip::in_front() }
/// "true" once `now` holds, or why it doesn't.
pub fn came(what: &str, now: impl Fn() -> bool) -> String {
    let from = Instant::now();
    while !now() && from.elapsed() < Duration::from_millis(600) { std::thread::sleep(Duration::from_millis(5)) }
    if now() { "true".into() } else { format!("false: {what}, in front is {}", Some(front_name()).filter(|n| !n.is_empty()).unwrap_or("nothing".into())) }
}
pub fn has_front(h: &std::sync::atomic::AtomicIsize) -> bool { let h = h.load(Ordering::SeqCst); h != 0 && unsafe { GetForegroundWindow() }.0 as isize == h }
/// The stand-in's window. None: it was shut.
pub fn the_game() -> Option<HWND> { Some(GAME.load(Ordering::SeqCst)).filter(|h| *h != 0).map(|h| HWND(h as *mut _)) }
pub fn kind(h: HWND) -> String { let mut class = [0u16; 80]; let n = unsafe { GetClassNameW(h, &mut class) }; String::from_utf16_lossy(&class[..n.max(0) as usize]) }
/// The kind of window that gets a click where the mouse is, and whose child it is of. No title: a player's own could be there.
pub fn under() -> String {
    let mut at = POINT::default();
    let h = unsafe { let _ = GetCursorPos(&mut at); WindowFromPoint(at) };
    if h.is_invalid() { return "nothing".into() }
    let top = unsafe { GetAncestor(h, GA_ROOT) };
    if top == h || top.is_invalid() { kind(h) } else { format!("{} in {}", kind(h), kind(top)) }
}
/// The app's windows on the screen by Windows' own word, its browser's with them: "none", or each one's kind,
/// where it is and whether a click goes through it. Visible to Windows is one nobody sees too.
pub fn ours() -> String {
    struct Look { ours: Vec<u32>, found: Vec<String> }
    unsafe extern "system" fn one(h: HWND, l: LPARAM) -> windows::core::BOOL {
        let look = unsafe { &mut *(l.0 as *mut Look) };
        let (mut r, mut pid, mut cloaked) = (RECT::default(), 0, 0u32);
        unsafe {
            GetWindowThreadProcessId(h, Some(&mut pid));
            if !look.ours.contains(&pid) || !IsWindowVisible(h).as_bool() || GetWindowRect(h, &mut r).is_err() { return true.into() }
            let _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut cloaked as *mut _ as *mut _, 4);
            let [x, y, w, high] = [SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN].map(|m| GetSystemMetrics(m));
            if cloaked != 0 || r.right.min(x + w) <= r.left.max(x) || r.bottom.min(y + high) <= r.top.max(y) { return true.into() }
            let through = GetWindowLongPtrW(h, GWL_EXSTYLE) as u32 & WS_EX_TRANSPARENT.0 != 0;
            look.found.push(format!("{} at {} {} {} {}{}", kind(h), r.left, r.top, r.right - r.left, r.bottom - r.top, if through { ", clicks go through" } else { "" }));
        }
        true.into()
    }
    let mut look = Look { ours: of_app(), found: vec![] };
    unsafe { let _ = EnumWindows(Some(one), LPARAM(&mut look as *mut _ as isize)); }
    if look.found.is_empty() { "none".into() } else { look.found.join("; ") }
}
/// The app and what it started.
pub fn of_app() -> Vec<u32> { apps().into_iter().flat_map(tree).collect() }
/// Who would get a click there, with the mouse left where it is. Of another program no more than that it's another.
pub fn hits(x: i32, y: i32) -> String {
    let h = unsafe { WindowFromPoint(POINT { x, y }) };
    let top = unsafe { GetAncestor(h, GA_ROOT) };
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(top, Some(&mut pid)) };
    if h.is_invalid() { "nothing".into() }
    else if top.0 as isize == GAME.load(Ordering::SeqCst) { "the game".into() }
    else if of_app().contains(&pid) { format!("ours: {}", kind(top)) }
    else { "another program".into() }
}
/// Another program's window comes to the front. Windows lets it only while the game or it is there: else it's clicked, as a player would.
pub fn other() -> String {
    let Some(game) = the_game() else { return "false: the game's window is shut".into() };
    if unsafe { IsIconic(game) }.as_bool() { return "false: the game is minimised, and it opens over nothing else".into() }
    if !has_front(&BESIDE) { BESIDE_GOT.lock().unwrap().clear() }
    ask_window(OTHER);
    let mut r = RECT::default();
    let h = HWND(BESIDE.load(Ordering::SeqCst) as *mut _);
    if h.is_invalid() || unsafe { GetWindowRect(h, &mut r) }.is_err() { return "false: its window didn't open".into() }
    if !has_front(&BESIDE) {
        let at = POINT { x: (r.left + r.right) / 2, y: (r.top + r.bottom) / 2 };
        // Never on what isn't ours.
        if unsafe { SetCursorPos(at.x, at.y).is_err() || WindowFromPoint(at) != h } { return "false: something lies over its window".into() }
        for flags in [MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP] {
            let one = INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: MOUSEINPUT { dwFlags: flags, ..Default::default() } } };
            unsafe { SendInput(&[one], size_of::<INPUT>() as i32) };
        }
    }
    came("Windows didn't give it the front", || has_front(&BESIDE))
}
pub fn game_again() -> String {
    if the_game().is_none() { return "false: the game's window is shut".into() }
    ask_window(BACK_TO_GAME);
    came("Windows didn't give the game the front", || has_front(&GAME))
}
pub fn place(x: i32, y: i32, w: i32, h: i32) -> String {
    let Some(game) = the_game() else { return "false: the game's window is shut".into() };
    let done = unsafe { SetWindowPos(game, None, x, y, w, h, SWP_NOZORDER | SWP_NOACTIVATE) };
    let mut r = RECT::default();
    let _ = unsafe { GetWindowRect(game, &mut r) };
    let now = (r.left, r.top, r.right - r.left, r.bottom - r.top);
    if now == (x, y, w, h) { "true".into() } else { format!("false: it is at {now:?}{}", done.err().map(|e| format!(", {}", e.message())).unwrap_or_default()) }
}
pub fn shrink(on: bool) -> String {
    let Some(game) = the_game() else { return "false: the game's window is shut".into() };
    let _ = unsafe { ShowWindow(game, if on { SW_MINIMIZE } else { SW_RESTORE }) };
    came(if on { "it isn't minimised" } else { "it is still minimised" }, || unsafe { IsIconic(game) }.as_bool() == on)
}
/// Windows' own snipping bar, no other program's.
pub fn snipping_bar() -> bool { ["SnippingTool", "ScreenClippingHost", "ScreenSketch"].iter().any(|t| t.eq_ignore_ascii_case(&front_name())) }
/// Whether a window of the app's as wide as the game is on the screen.
pub fn overlay_shows() -> bool {
    struct Look { ours: Vec<u32>, found: bool }
    unsafe extern "system" fn one(h: HWND, l: LPARAM) -> windows::core::BOOL {
        let look = unsafe { &mut *(l.0 as *mut Look) };
        let (mut r, mut pid) = (RECT::default(), 0);
        unsafe {
            GetWindowThreadProcessId(h, Some(&mut pid));
            if look.ours.contains(&pid) && IsWindowVisible(h).as_bool() && GetWindowRect(h, &mut r).is_ok() && r.right - r.left >= GetSystemMetrics(SM_CXSCREEN) { look.found = true }
        }
        true.into()
    }
    let mut look = Look { ours: apps(), found: false };
    unsafe { let _ = EnumWindows(Some(one), LPARAM(&mut look as *mut _ as isize)); }
    look.found
}
/// How many files are in the folders Windows and OneDrive save screenshots to. Only counted, and no folder is made.
pub fn screenshots() -> usize {
    use windows::Win32::System::Com::CoTaskMemFree;
    use windows::Win32::UI::Shell::{FOLDERID_Pictures, FOLDERID_Screenshots, KF_FLAG_DONT_VERIFY, SHGetKnownFolderPath};
    let known = |id| unsafe { SHGetKnownFolderPath(id, KF_FLAG_DONT_VERIFY, None).ok().map(|p| { let s = p.to_string().unwrap_or_default(); CoTaskMemFree(Some(p.0 as *const _)); std::path::PathBuf::from(s) }) };
    let mut all: Vec<_> = known(&FOLDERID_Screenshots).into_iter().chain(known(&FOLDERID_Pictures).map(|p| p.join("Screenshots")))
        .chain(["OneDrive", "OneDriveConsumer", "OneDriveCommercial"].iter().filter_map(std::env::var_os).map(|d| std::path::Path::new(&d).join("Pictures").join("Screenshots"))).collect();
    all.sort();
    all.dedup();
    all.iter().filter_map(|d| std::fs::read_dir(d).ok()).map(|d| d.count()).sum()
}
/// Print Screen opens Windows' snipping bar and does nothing else. Read only. With the setting off or not there
/// the key may put the whole desktop on the clipboard or in a file; so may another program that has the key.
pub fn print_screen_is_safe() -> Result<(), String> {
    use windows::Win32::System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS};
    use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
    let (mut on, mut size) = (0u32, 4u32);
    let read = unsafe { RegGetValueW(HKEY_CURRENT_USER, w!("Control Panel\\Keyboard"), w!("PrintScreenKeyForSnippingEnabled"), RRF_RT_REG_DWORD, None, Some(&mut on as *mut u32 as *mut _), Some(&mut size)) };
    if read.is_err() || on != 1 { return Err("Windows isn't set to open the snipping bar with it".into()) }
    const OTHERS: [&str; 7] = ["ShareX", "Greenshot", "Lightshot", "Flameshot", "Snagit32", "SnagitCapture", "Dropbox"];
    unsafe {
        let s = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).map_err(|e| e.message())?;
        let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let (mut more, mut found) = (Process32FirstW(s, &mut e).is_ok(), None);
        while more {
            let name = String::from_utf16_lossy(&e.szExeFile[..e.szExeFile.iter().position(|c| *c == 0).unwrap_or(0)]);
            found = found.or(OTHERS.iter().find(|o| name.eq_ignore_ascii_case(&format!("{o}.exe"))));
            more = Process32NextW(s, &mut e).is_ok();
        }
        let _ = CloseHandle(s);
        found.map_or(Ok(()), |o| Err(format!("{o} runs and may take the picture itself")))
    }
}
/// Opens Windows' snipping bar, looks whether the overlay stays, and shuts the bar with Escape. Nothing is ever
/// picked in it, and the mouse stays still, so no picture is taken. What it can't shut stays open and is told.
pub fn snip(with: &str) -> serde_json::Value {
    use serde_json::json;
    let wait = |ms| std::thread::sleep(Duration::from_millis(ms));
    let until = |ms, f: &dyn Fn() -> bool| { let from = Instant::now(); while !f() && from.elapsed() < Duration::from_millis(ms) { wait(30) } f() };
    if snipping_bar() { return json!({ "no": "the snipping bar is open already" }) }
    if with == "print" { if let Err(why) = print_screen_is_safe() { return json!({ "no": why }) } }
    let (clip, files, shown) = (unsafe { GetClipboardSequenceNumber() }, screenshots(), overlay_shows());
    let keys: &[VIRTUAL_KEY] = if with == "print" { &[VK_SNAPSHOT] } else { &[VK_LWIN, VK_SHIFT, VIRTUAL_KEY(0x53)] };
    // One by one: Win alone would open Start.
    for k in keys { press(&[(*k, true)]); wait(30) }
    for k in keys.iter().rev() { press(&[(*k, false)]); wait(30) }
    let came = until(8000, &snipping_bar);
    let (mut stayed, mut shut) = (shown, true);
    if came {
        // Longer than a hide waits for another program.
        for _ in 0..15 { wait(100); stayed &= overlay_shows() }
        if snipping_bar() { press(&[(VK_ESCAPE, true)]); wait(40); press(&[(VK_ESCAPE, false)]) }
        shut = until(5000, &|| !snipping_bar());
        wait(800);
    }
    json!({ "came": came, "front": front_name(), "before": shown, "during": stayed, "shut": shut, "after": overlay_shows(),
        "clipboard": unsafe { GetClipboardSequenceNumber() } == clip, "files": screenshots() as i64 - files as i64 })
}

/// A key by its name: a letter or number, or one of these. None for any other name.
pub fn named(name: &str) -> Option<VIRTUAL_KEY> {
    Some(match name {
        "Tab" => VK_TAB, "Delete" => VK_DELETE, "Insert" => VK_INSERT, "Home" => VK_HOME, "End" => VK_END, "PageUp" => VK_PRIOR, "PageDown" => VK_NEXT,
        "Up" => VK_UP, "Down" => VK_DOWN, "Left" => VK_LEFT, "Right" => VK_RIGHT, "Plus" => VK_OEM_PLUS, "Minus" => VK_OEM_MINUS,
        "Shift" => VK_SHIFT, "Ctrl" => VK_CONTROL, "Alt" => VK_MENU, "Space" => VK_SPACE, "Escape" => VK_ESCAPE, "Enter" => VK_RETURN, "Back" => VK_BACK, "CapsLock" => VK_CAPITAL, "NumLock" => VK_NUMLOCK,
        "NumpadAdd" => VK_ADD, "NumpadSubtract" => VK_SUBTRACT, "NumpadMultiply" => VK_MULTIPLY, "NumpadDivide" => VK_DIVIDE, "NumpadDecimal" => VK_DECIMAL, "[" => VIRTUAL_KEY(0xDB), "]" => VIRTUAL_KEY(0xDD),
        k if k.len() == 1 && k.as_bytes()[0].is_ascii_alphanumeric() => VIRTUAL_KEY(k.as_bytes()[0].to_ascii_uppercase() as u16),
        k => VIRTUAL_KEY(VK_F1.0 - 1 + k.strip_prefix('F')?.parse::<u16>().ok().filter(|n| (1..=12).contains(n))?),
    })
}
/// The keys that make a letter or sign on this PC's keyboard, in the order they go down.
pub fn typed(c: char) -> Option<Vec<VIRTUAL_KEY>> {
    let mut two = [0; 2];
    let [one] = c.encode_utf16(&mut two) else { return None };
    let n = unsafe { VkKeyScanW(*one) } as u16;
    let (key, with) = (n & 255, n >> 8);
    (n != u16::MAX && with < 8).then(|| [(1, VK_SHIFT), (2, VK_CONTROL), (4, VK_MENU)].into_iter().filter(|(bit, _)| with & bit != 0).map(|(_, k)| k).chain([VIRTUAL_KEY(key)]).collect())
}
/// Hotkeys another program has: this one, for the app to find them taken.
pub fn take(chord: &str, n: i32) -> Result<(), String> {
    let (mut with, mut last) = (MOD_NOREPEAT, None);
    for k in chord.split('+') { match k { "Ctrl" => with |= MOD_CONTROL, "Alt" => with |= MOD_ALT, "Shift" => with |= MOD_SHIFT, k => last = named(k) } }
    let last = last.ok_or_else(|| format!("no key {chord}"))?;
    unsafe { RegisterHotKey(None, n, with, last.0 as u32) }.map_err(|e| e.message())
}
/// Whether a folder lies beside or in the app's own of this start, where it really is: the run's data folder has them all.
pub fn of_this_run(folder: &str) -> bool {
    let run = || std::fs::canonicalize(std::env::var_os("WOKE_NATIVE_KEPT")?).ok()?.parent().map(|p| p.to_path_buf());
    let at = std::path::Path::new(folder);
    // One that is there already may be a link.
    let real = if at.exists() { std::fs::canonicalize(at).ok() } else { at.parent().and_then(|p| std::fs::canonicalize(p).ok()) };
    at.is_absolute() && !folder.contains("..") && run().zip(real).is_some_and(|(run, real)| real != run && real.starts_with(&run))
}

/// Keys are pressed only while the game or a window of this test is in front, or none: else "false: <who> is in front".
/// "key Shift+Space", "type map", "click 10 20", "move 10 20", "wheel -120", "drag 1 2 3 4",
/// "shot name", "front", "got", "memory", "item <file>", "quit". "leave" shuts the game's
/// window, "enter <title>" opens one, "sound 1500" is the loudest the app and its browsers were
/// for that long, 0 to 1000, or "none" with nothing to play on. "take Ctrl+Alt+J" is another program that
/// has that hotkey, "give" lets go of them all. "end" has the app quit as its menu does and says whether it
/// did. A key by a name it doesn't know: "?? <name>", and nothing is pressed.
/// "browser 9333 <folder>" is Edge without a window, asked by that port, all it keeps in that folder, and
/// only this PC to reach; "browser" alone ends it. "none" where Edge isn't, "refused" for a folder that isn't
/// this run's: a player's own profile is never opened. It ends with this program too.
/// "scene [1920x1080 900,500] <png>"
/// shows a picture as the game, or that part of a black one, and says how big the game is now;
/// "watch 700 Alt+Q" presses keys and says, as `reads` does, the ms until what they bring stands
/// and how many pixels are other. Both want `READS` set, which has the game draw in its corner only.
/// "other" is another program's window in front, over a corner of the game, which stays; "other-got" the keys that
/// one was sent; "game" closes it and has the game in front again. "place x y w h" puts the game there, "minimise"
/// and "restore" do that to it. Each of these says "true", or "false: why" if it didn't happen. "over" is whether
/// the overlay is on the screen, in a game that fills it. "ours" is every window of the app's that is on the
/// screen, whatever its size, and "hits x y" who would get a click there: see `ours` and `hits`.
/// "snip win" opens Windows' snipping bar by Win + Shift + S and shuts it with Escape, "snip print" by Print
/// Screen: see `snip`. It answers in JSON; with `no`, nothing was pressed.
/// "clip" is what is on the clipboard, "clip <words>" puts some there; "held" is the keys that are down, by number;
/// "light CapsLock" and "light NumLock" are whether that light is on. "type" types the letters asked for, light or not.
/// "second" starts the app once more, "crash" has it die as of a memory fault.
pub fn drive(shots: &str, child: &mut Kill, start: &[String], mut tell: std::process::ChildStdin, mut taken: i32) {
    let app = child.0.id();
    let mut web: Option<Kill> = None;
    let wait = |ms| std::thread::sleep(Duration::from_millis(ms));
    let mouse = |flags, data: i32| { let one = INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: MOUSEINPUT { dwFlags: flags, mouseData: data as u32, ..Default::default() } } }; unsafe { SendInput(&[one], size_of::<INPUT>() as i32) }; };
    let go = |x: i32, y: i32| { unsafe { let _ = SetCursorPos(x, y); } nudge(1, 0); wait(60) };
    for line in std::io::stdin().lines().map_while(Result::ok) {
        let (what, rest) = line.split_once(' ').unwrap_or((&line, ""));
        let n: Vec<i32> = rest.split(' ').filter_map(|v| v.parse().ok()).collect();
        let mut told = String::new();
        if matches!(what, "key" | "type" | "down") && let Some(who) = foreign() {
            println!("NOTE {what} wasn't pressed: {who} is in front, which isn't the test's");
            println!("did {what} false: {who} is in front");
            continue
        }
        match what {
            "key" => {
                let Some(keys) = rest.split('+').map(named).collect::<Option<Vec<_>>>() else { println!("did key ?? {rest}"); continue };
                press(&keys.iter().map(|k| (*k, true)).collect::<Vec<_>>());
                wait(40);
                press(&keys.iter().rev().map(|k| (*k, false)).collect::<Vec<_>>());
            }
            "type" => {
                // With Caps Lock's light left on, Shift is the other way round for letters: typed is what was asked.
                ask_window(LIGHTS);
                let caps = LIT.lock().unwrap().contains(&VK_CAPITAL.0);
                let Some(all) = rest.chars().map(|c| typed(if caps && c.is_ascii_alphabetic() { (c as u8 ^ 0x20) as char } else { c })).collect::<Option<Vec<_>>>() else { println!("did type ?? {rest}"); continue };
                for keys in all { press(&keys.iter().map(|k| (*k, true)).chain(keys.iter().rev().map(|k| (*k, false))).collect::<Vec<_>>()); wait(30) }
            }
            "click" => { go(n[0], n[1]); mouse(MOUSEEVENTF_LEFTDOWN, 0); wait(40); mouse(MOUSEEVENTF_LEFTUP, 0) }
            "move" => go(n[0], n[1]),
            "right" => { go(n[0], n[1]); mouse(MOUSEEVENTF_RIGHTDOWN, 0); wait(40); mouse(MOUSEEVENTF_RIGHTUP, 0) }
            "back" => { mouse(MOUSEEVENTF_XDOWN, 1); wait(40); mouse(MOUSEEVENTF_XUP, 1) }
            "down" | "up" => match named(rest) { Some(k) => press(&[(k, what == "down")]), None => told = format!("?? {rest}") },
            "take" => { taken += 1; told = take(rest, taken).err().unwrap_or("true".into()) }
            "give" => for n in 1..=std::mem::take(&mut taken) { let _ = unsafe { UnregisterHotKey(None, n) }; },
            "end" => {
                use std::io::Write;
                let _ = writeln!(tell, "quit").and_then(|_| tell.flush());
                let from = Instant::now();
                // One it was started again by counts too.
                let runs = |child: &mut Kill| matches!(child.0.try_wait(), Ok(None)) || !apps().is_empty();
                while runs(child) && from.elapsed() < Duration::from_secs(12) { wait(50) }
                told = (!runs(child)).to_string()
            }
            // The player starts it once more, the same way.
            "second" => {
                let mut two = Kill(Command::new(&start[0]).args(&start[1..]).stdin(Stdio::null()).stdout(Stdio::null()).spawn().expect("the app"));
                let from = Instant::now();
                while matches!(two.0.try_wait(), Ok(None)) && from.elapsed() < Duration::from_secs(5) { wait(20) }
                told = if matches!(two.0.try_wait(), Ok(Some(_))) { format!("ended after {} ms", from.elapsed().as_millis()) } else { "still runs".into() }
            }
            // The app dies as of a memory fault. Started as a player does it's the second process: the first starts it again.
            "crash" => {
                let one = if start.iter().any(|a| a == "--title") { None } else { let all = apps(); tree(app).into_iter().skip(1).find(|p| all.contains(p)) }.unwrap_or(app);
                told = unsafe { OpenProcess(PROCESS_TERMINATE, false, one).is_ok_and(|p| { let ok = TerminateProcess(p, 0xC000_0005).is_ok(); let _ = CloseHandle(p); ok }) }.to_string()
            }
            "wheel" => mouse(MOUSEEVENTF_WHEEL, n[0]),
            "under" => told = under(),
            "pointer" => told = pointer::now(),
            "drag" => {
                go(n[0], n[1]);
                mouse(MOUSEEVENTF_LEFTDOWN, 0);
                for i in 1..=10 { go(n[0] + (n[2] - n[0]) * i / 10, n[1] + (n[3] - n[1]) * i / 10) }
                mouse(MOUSEEVENTF_LEFTUP, 0);
            }
            "shot" => told = save(&format!("{shots}/{rest}.png")).map_or("none".into(), |at| format!("{} {}", at.x, at.y)),
            "front" => told = match unsafe { GetForegroundWindow() }.0 as isize { 0 => "false: nobody".into(), h => (h == GAME.load(Ordering::SeqCst)).to_string() },
            "leave" => { ask_window(LEAVE); told = (GAME.load(Ordering::SeqCst) == 0).to_string() }
            "enter" => { *TITLE.lock().unwrap() = rest.into(); ask_window(ENTER); told = (GAME.load(Ordering::SeqCst) != 0).to_string() }
            "other" => told = other(),
            "other-got" => told = BESIDE_GOT.lock().unwrap().join(" "),
            "game" => told = game_again(),
            "place" => told = if n.len() == 4 { place(n[0], n[1], n[2], n[3]) } else { "false: x y w h".into() },
            "minimise" => told = shrink(true),
            "restore" => told = shrink(false),
            "ours" => told = ours(),
            "hits" => told = if n.len() == 2 { hits(n[0], n[1]) } else { "?? x y".into() },
            "over" => told = overlay_shows().to_string(),
            "snip" => told = if matches!(rest, "win" | "print") { snip(rest).to_string() } else { "?".into() },
            "sound" => told = sound(app, Duration::from_millis(n[0] as u64)).map_or("none".into(), |p| ((p * 1000.).round() as i32).to_string()),
            // What was copied last, as a player would paste it. With words: those are copied now.
            "clip" => told = if rest.is_empty() { clipboard().replace(['\r', '\n'], " ") } else { copied(rest).to_string() },
            // The keys Windows says are down.
            "held" => told = (0x08u16..0xFF).filter(|k| unsafe { GetAsyncKeyState(*k as i32) } < 0).map(|k| format!("{k:#x}")).collect::<Vec<_>>().join(" "),
            "light" => match named(rest) { Some(k) => { ask_window(LIGHTS); told = LIT.lock().unwrap().contains(&k.0).to_string() } None => told = format!("?? {rest}") },
            "got" => told = std::mem::take(&mut *GOT.lock().unwrap()).join(" "),
            "item" => *ITEM.lock().unwrap() = std::fs::read_to_string(rest).unwrap_or_default(),
            "browser" => {
                web = None;
                if let Some((port, folder)) = rest.split_once(' ') {
                    if !of_this_run(folder) { println!("NOTE {folder} isn't in this run's folder: no browser is started"); told = "refused".into() } else {
                    let edge = ["ProgramFiles(x86)", "ProgramFiles", "LOCALAPPDATA"].iter().filter_map(std::env::var_os).map(|d| std::path::Path::new(&d).join("Microsoft/Edge/Application/msedge.exe")).find(|f| f.exists());
                    web = edge.and_then(|e| Command::new(e).args(["--headless=new", "--disable-gpu", "--no-first-run", "--no-default-browser-check", "--disable-extensions", "--disable-sync", "--window-size=1600,1000", "--host-resolver-rules=MAP * ~NOTFOUND , EXCLUDE 127.0.0.1"])
                        .arg(format!("--remote-debugging-port={port}")).arg(format!("--user-data-dir={folder}")).arg("about:blank").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().ok()).map(Kill);
                    told = if web.is_some() { "up" } else { "none" }.into();
                    }
                }
            }
            "scene" => told = scene(rest).map_or_else(|why| format!("none: {why}"), |(w, h)| format!("{w} {h}")),
            "watch" => {
                let (long, keys) = rest.split_once(' ').unwrap_or((rest, ""));
                let (w, h) = SCREEN.lock().unwrap().as_ref().map_or((0, 0), |s| (s.1, s.2));
                told = if keys.is_empty() || w < 8 { "none".into() } else {
                    let mut eye = Eye::new(4, w - 4, h);
                    let before = eye.look();
                    let (seen, _) = eye.watch(chord(keys), &before, long.parse().unwrap_or(700));
                    let ms = readable(&before, &seen).map_or("none".into(), |d| format!("{:.1}", d.as_secs_f64() * 1000.));
                    let other = seen.last().map_or(0, |s| s.1.chunks_exact(4).zip(before.chunks_exact(4)).filter(|(a, b)| apart(&a[..3], &b[..3]) > 24).count());
                    format!("{ms} {other}")
                };
            }
            "memory" => { let (set, own) = memory(app); told = format!("{set} {own}") }
            "quit" => return,
            _ => told = "?".into(),
        }
        println!("did {what} {told}");
    }
}
