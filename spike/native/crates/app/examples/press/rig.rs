//! What all of it uses: the stand-in game, key presses and the mouse, pictures of the screen, and the programs of the app.
use super::*;

pub static ITEM: Mutex<String> = Mutex::new(String::new());
/// How often an app has asked for the item's text: its key works.
pub static ASKED: AtomicU32 = AtomicU32::new(0);
/// What the game shows: a picture's rows as BGRA, its width and height.
pub static SCREEN: Mutex<Option<(Vec<u8>, i32, i32)>> = Mutex::new(None);
/// Keys the game was sent, with what a paste put in.
pub static GOT: Mutex<Vec<String>> = Mutex::new(vec![]);
/// Who has the clipboard open: the program's file name alone, for its folder may hold the player's name.
pub fn clipboard_holder() -> String {
    unsafe {
        let Ok(h) = GetOpenClipboardWindow() else { return "a program that doesn't say".into() };
        let mut pid = 0;
        GetWindowThreadProcessId(h, Some(&mut pid));
        let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return "a program Windows won't name".into() };
        let (mut path, mut n) = ([0u16; 1024], 1024);
        let got = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, windows::core::PWSTR(path.as_mut_ptr()), &mut n);
        let _ = CloseHandle(p);
        if got.is_err() { return "a program Windows won't name".into() }
        String::from_utf16_lossy(&path[..n as usize]).rsplit(['\\', '/']).next().unwrap_or_default().to_string()
    }
}
pub fn clipboard() -> String {
    unsafe {
        // A game that tries only once would have pasted nothing: the wait is told, and the runner puts it in the results.
        let (from, mut by) = (Instant::now(), None);
        let mut open = OpenClipboard(None).is_ok();
        while !open && from.elapsed() < Duration::from_millis(100) {
            by.get_or_insert_with(clipboard_holder);
            std::thread::sleep(Duration::from_millis(1));
            open = OpenClipboard(None).is_ok();
        }
        if let Some(by) = by { println!("the clipboard was busy {} ms, held by {by}{}", from.elapsed().as_millis(), if open { "" } else { ", and never came free" }) }
        if !open { return "?".into() }
        let text = GetClipboardData(13).ok().map(|h| { let p = GlobalLock(HGLOBAL(h.0)) as *const u16; let t = PCWSTR(p).to_string().unwrap_or_default(); let _ = GlobalUnlock(HGLOBAL(h.0)); t });
        let _ = CloseClipboard();
        text.unwrap_or_default()
    }
}
/// Puts words on the clipboard, as the stand-in's.
pub fn copied(words: &str) -> bool {
    let Some(h) = the_game() else { return false };
    let from = Instant::now();
    unsafe {
        while OpenClipboard(Some(h)).is_err() { if from.elapsed() > Duration::from_millis(500) { return false } std::thread::sleep(Duration::from_millis(2)) }
        let text: Vec<u16> = words.encode_utf16().chain([0]).collect();
        let _ = EmptyClipboard();
        let done = GlobalAlloc(GMEM_MOVEABLE, text.len() * 2).is_ok_and(|g| {
            std::ptr::copy_nonoverlapping(text.as_ptr(), GlobalLock(g) as *mut u16, text.len());
            let _ = GlobalUnlock(g);
            SetClipboardData(13, Some(HANDLE(g.0))).is_ok()
        });
        let _ = CloseClipboard();
        done
    }
}
/// The lights that are on, as the window's own thread knows them.
pub static LIT: Mutex<Vec<u16>> = Mutex::new(vec![]);
/// The game takes about this long to copy.
pub const COPY_MS: u64 = 8;

pub unsafe extern "system" fn game(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match m {
            WM_KEYDOWN if wp.0 == 0x43 && GetKeyState(VK_CONTROL.0 as i32) < 0 => {
                ASKED.fetch_add(1, Ordering::Relaxed);
                // Told each time it's asked, in order with its other keys: a copy asked twice is two.
                GOT.lock().unwrap().push("Ctrl+C".into());
                // Not SetTimer: that one only ticks every 16 ms.
                std::thread::sleep(Duration::from_millis(COPY_MS));
                let text: Vec<u16> = ITEM.lock().unwrap().encode_utf16().chain([0]).collect();
                // Another program may hold it for a moment.
                let from = Instant::now();
                let mut open = OpenClipboard(Some(h)).is_ok();
                while !open && from.elapsed() < Duration::from_millis(100) { std::thread::sleep(Duration::from_millis(1)); open = OpenClipboard(Some(h)).is_ok() }
                if from.elapsed() > Duration::from_millis(1) { println!("the clipboard was busy for {} ms, open: {open}", from.elapsed().as_millis()) }
                if open {
                    let _ = EmptyClipboard();
                    let g = GlobalAlloc(GMEM_MOVEABLE, text.len() * 2).unwrap();
                    std::ptr::copy_nonoverlapping(text.as_ptr(), GlobalLock(g) as *mut u16, text.len());
                    let _ = GlobalUnlock(g);
                    let _ = SetClipboardData(13, Some(HANDLE(g.0)));
                    let _ = CloseClipboard();
                }
            }
            WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MOUSEWHEEL if std::env::var_os("WOKE_CLICKS").is_some() => GOT.lock().unwrap().push(match m { WM_LBUTTONDOWN => "click", WM_RBUTTONDOWN => "right", _ => "wheel" }.into()),
            // The mouse's Back button alone.
            WM_XBUTTONDOWN if wp.0 >> 16 & 0xFFFF == 1 => GOT.lock().unwrap().push("back".into()),
            WM_KEYDOWN | WM_SYSKEYDOWN => {
                let vk = VIRTUAL_KEY(wp.0 as u16);
                let held = |k: VIRTUAL_KEY| GetKeyState(k.0 as i32) < 0;
                let name = match vk {
                    VK_CONTROL | VK_MENU | VK_SHIFT => return LRESULT(0),
                    VK_RETURN => "Enter".into(), VK_UP => "Up".into(), VK_ESCAPE => "Esc".into(), VK_LEFT => "Left".into(), VK_RIGHT => "Right".into(), VK_HOME => "Home".into(), VK_END => "End".into(),
                    _ => char::from_u32(vk.0 as u32).map_or("?".into(), |c| c.to_string()),
                };
                let mut line = format!("{}{name}", if held(VK_CONTROL) { "Ctrl+" } else { "" });
                if line == "Ctrl+V" { line = format!("paste[{}]", clipboard()) }
                GOT.lock().unwrap().push(line);
            }
            // Alt alone opens no menu here, as in the game.
            WM_SYSCOMMAND if wp.0 & 0xFFF0 == SC_KEYMENU as usize => {}
            WM_PAINT if SCREEN.lock().unwrap().is_some() => {
                let mut ps = PAINTSTRUCT::default();
                let dc = BeginPaint(h, &mut ps);
                if let Some((p, w, high)) = &*SCREEN.lock().unwrap() {
                    let info = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: *w, biHeight: -high, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
                    SetDIBitsToDevice(dc, 0, 0, *w as u32, *high as u32, 0, 0, 0, *high as u32, p.as_ptr() as *const _, &info, DIB_RGB_COLORS);
                }
                let _ = EndPaint(h, &ps);
            }
            _ => return DefWindowProcW(h, m, wp, lp),
        }
        LRESULT(0)
    }
}

/// The arrows and the block above them, not the number pad's: with Shift held Windows would let go of it for those.
pub fn side(k: VIRTUAL_KEY) -> KEYBD_EVENT_FLAGS { if matches!(k, VK_LEFT | VK_RIGHT | VK_UP | VK_DOWN | VK_HOME | VK_END | VK_PRIOR | VK_NEXT | VK_INSERT | VK_DELETE | VK_LWIN | VK_SNAPSHOT | VK_NUMLOCK) { KEYEVENTF_EXTENDEDKEY } else { Default::default() } }
/// The number pad's signs go in as the keys of a keyboard, not by what they mean: with Num Lock off Windows makes another key of one.
pub fn sign(k: VIRTUAL_KEY) -> KEYBD_EVENT_FLAGS { match k { VK_ADD | VK_SUBTRACT | VK_MULTIPLY | VK_DECIMAL => KEYEVENTF_SCANCODE, VK_DIVIDE => KEYEVENTF_SCANCODE | KEYEVENTF_EXTENDEDKEY, _ => Default::default() } }
pub fn press(keys: &[(VIRTUAL_KEY, bool)]) {
    let list: Vec<INPUT> = keys.iter().map(|(k, down)| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT {
        wVk: *k, wScan: unsafe { MapVirtualKeyW(k.0 as u32, MAPVK_VK_TO_VSC) } as u16, dwFlags: side(*k) | sign(*k) | if *down { Default::default() } else { KEYEVENTF_KEYUP }, time: 0, dwExtraInfo: 0,
    } } }).collect();
    unsafe { SendInput(&list, size_of::<INPUT>() as i32) };
}

/// The program in front if it isn't the test's: a key pressed now would be typed into it. The game minimised
/// gives the front to whatever lies under it.
pub fn foreign() -> Option<String> {
    static OURS: Mutex<Vec<u32>> = Mutex::new(vec![]);
    let h = unsafe { GetForegroundWindow() };
    if h.is_invalid() || [&GAME, &BESIDE].iter().any(|w| w.load(Ordering::SeqCst) == h.0 as isize) { return None }
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(h, Some(&mut pid)) };
    let mut ours = OURS.lock().unwrap();
    if !ours.contains(&pid) { *ours = of_test() }
    (!ours.contains(&pid)).then(front_name)
}

/// Moves the mouse as a hand would: a jump by SetCursorPos never reaches a mouse hook.
pub fn nudge(dx: i32, dy: i32) {
    let one = INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: MOUSEINPUT { dx, dy, dwFlags: MOUSEEVENTF_MOVE, ..Default::default() } } };
    unsafe { SendInput(&[one], size_of::<INPUT>() as i32) };
}

/// The screen's pixels, as BGRA rows.
pub fn grab(x: i32, y: i32, w: i32, h: i32) -> Vec<u8> { grab_as(x, y, w, h, SRCCOPY | CAPTUREBLT) }
pub fn grab_as(x: i32, y: i32, w: i32, h: i32, op: ROP_CODE) -> Vec<u8> {
    unsafe {
        let screen = GetDC(None);
        let dc = CreateCompatibleDC(Some(screen));
        let bmp = CreateCompatibleBitmap(screen, w, h);
        let old = SelectObject(dc, bmp.into());
        let _ = BitBlt(dc, 0, 0, w, h, Some(screen), x, y, op);
        let mut info = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        let mut out = vec![0u8; (w * h * 4) as usize];
        GetDIBits(dc, bmp, 0, h as u32, Some(out.as_mut_ptr() as *mut _), &mut info, DIB_RGB_COLORS);
        SelectObject(dc, old);
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(dc);
        ReleaseDC(None, screen);
        out
    }
}
/// Only of the stand-in's window. Says why when there's none.
pub fn save(path: &str) -> Option<Rect> {
    let ours = of_test();
    let done = shot::take(HWND(GAME.load(Ordering::SeqCst) as *mut _), |p| ours.contains(&p)).and_then(|p| shot::write(path, p.at.w, &p.pixels).map(|_| p.at));
    done.map_err(|why| println!("no picture {}: {why}", path.rsplit(['/', '\\']).next().unwrap_or_default())).ok()
}

/// All that runs for this test, also what a process that has ended started: those in one job with
/// this one (guard.exe's), or, without a guard, what came of this process.
pub fn of_test() -> Vec<u32> {
    use windows::Win32::System::JobObjects::*;
    let mut all = tree(std::process::id());
    #[repr(C)]
    struct List { all: u32, here: u32, ids: [usize; 512] }
    let mut l = List { all: 0, here: 0, ids: [0; 512] };
    if unsafe { QueryInformationJobObject(None, JobObjectBasicProcessIdList, &mut l as *mut _ as *mut _, size_of::<List>() as u32, None) }.is_ok() {
        all.extend(l.ids[..(l.here as usize).min(512)].iter().map(|p| *p as u32));
    }
    all
}
/// Those of them that are the app itself, not its browser.
pub fn apps() -> Vec<u32> {
    let name = |pid| unsafe {
        // Without the second right the wait below fails for a program that runs, and none is found.
        let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE, false, pid).ok()?;
        let (mut path, mut n) = ([0u16; 1024], 1024);
        let ok = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, windows::core::PWSTR(path.as_mut_ptr()), &mut n).is_ok() && WaitForSingleObject(p, 0) == WAIT_TIMEOUT;
        let _ = CloseHandle(p);
        ok.then(|| String::from_utf16_lossy(&path[..n as usize]).to_lowercase())
    };
    of_test().into_iter().filter(|p| name(*p).is_some_and(|n| n.ends_with("\\woke-app.exe"))).collect()
}

/// The app and every process it started: (working set, private) in MB.
pub fn memory(root: u32) -> (u64, u64) {
    let tree = tree(root);
    unsafe {
        let mut sum = (0, 0);
        for pid in &tree {
            let Ok(h) = OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_VM_READ, false, *pid) else { continue };
            let mut c = PROCESS_MEMORY_COUNTERS_EX::default();
            if GetProcessMemoryInfo(h, &mut c as *mut _ as *mut _, size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32).is_ok() {
                sum.0 += c.WorkingSetSize as u64 >> 20;
                sum.1 += c.PrivateUsage as u64 >> 20;
            }
            let _ = CloseHandle(h);
        }
        println!("memory: {} processes, working set {} MB, private {} MB", tree.len(), sum.0, sum.1);
        sum
    }
}

#[link(name = "kernel32")]
unsafe extern "system" { pub fn SetThreadExecutionState(flags: u32) -> u32; }

/// Whether the keys would reach the stand-in. Focus left in the app's own window
/// goes back to it; anything else in front is somebody using the PC.
pub fn in_front(h: isize, app: u32) -> bool {
    let front = unsafe { GetForegroundWindow() };
    if front.0 as isize == h { return true }
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(front, Some(&mut pid)) };
    if !front.is_invalid() && !tree(app).contains(&pid) {
        let (mut title, mut class) = ([0u16; 80], [0u16; 80]);
        let (t, c) = unsafe { (GetWindowTextW(front, &mut title), GetClassNameW(front, &mut class)) };
        println!("in front: \"{}\" ({}), process {pid}", String::from_utf16_lossy(&title[..t.max(0) as usize]), String::from_utf16_lossy(&class[..c.max(0) as usize]));
        return false
    }
    unsafe { let _ = SetForegroundWindow(HWND(h as *mut _)); }
    std::thread::sleep(Duration::from_millis(200));
    unsafe { GetForegroundWindow() }.0 as isize == h
}
/// The run stops for good when the PC is in use.
pub const IN_USE: i32 = 5;

/// Somebody touched the PC since the last start's own keys, `PRESS_QUIET` ms ago.
pub fn touched() -> bool {
    let Some(quiet) = std::env::var("PRESS_QUIET").ok().and_then(|q| q.parse::<u32>().ok()) else { return false };
    let mut l = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
    unsafe { let _ = GetLastInputInfo(&mut l); }
    unsafe { windows::Win32::System::SystemInformation::GetTickCount() }.wrapping_sub(l.dwTime) + 60 < quiet
}

pub struct Kill(pub Child);
impl Drop for Kill { fn drop(&mut self) { let _ = self.0.kill(); } }
/// Processor time a program has used, in tenths of a microsecond.
pub fn cpu(pid: u32) -> u64 {
    use windows::Win32::Foundation::FILETIME;
    use windows::Win32::System::Threading::GetProcessTimes;
    unsafe {
        let Ok(h) = OpenProcess(PROCESS_QUERY_INFORMATION, false, pid) else { return 0 };
        let mut t = [FILETIME::default(); 4];
        let [a, b, k, u] = &mut t;
        let _ = GetProcessTimes(h, a, b, k, u);
        let _ = CloseHandle(h);
        [t[2], t[3]].iter().map(|t| (t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64).sum()
    }
}

/// The stand-in's window, its thread, and what that is asked for: a window belongs to its thread.
pub static GAME: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);
pub static THREAD: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
pub static DONE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
pub static TITLE: Mutex<String> = Mutex::new(String::new());
pub const LEAVE: u32 = WM_APP + 1;
pub const ENTER: u32 = WM_APP + 2;
pub const OTHER: u32 = WM_APP + 3;
pub const BACK_TO_GAME: u32 = WM_APP + 4;
pub const LIGHTS: u32 = WM_APP + 5;
/// Another program's window beside the game's, and the keys it was sent.
pub static BESIDE: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);
pub static BESIDE_GOT: Mutex<Vec<String>> = Mutex::new(vec![]);
pub unsafe extern "system" fn beside(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if matches!(m, WM_KEYDOWN | WM_SYSKEYDOWN) && !matches!(VIRTUAL_KEY(wp.0 as u16), VK_CONTROL | VK_MENU | VK_SHIFT) { BESIDE_GOT.lock().unwrap().push(format!("{:#x}", wp.0)) }
    unsafe { DefWindowProcW(h, m, wp, lp) }
}
pub fn ask_window(what: u32) {
    let was = DONE.load(Ordering::SeqCst);
    let _ = unsafe { PostThreadMessageW(THREAD.load(Ordering::SeqCst), what, WPARAM(0), LPARAM(0)) };
    let from = Instant::now();
    while DONE.load(Ordering::SeqCst) == was && from.elapsed() < Duration::from_secs(3) { std::thread::sleep(Duration::from_millis(10)) }
}
