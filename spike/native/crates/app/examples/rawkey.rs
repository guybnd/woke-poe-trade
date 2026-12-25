//! What does Windows tell a window that listens to the raw keyboard (RIDEV_INPUTSINK, as the app does) about a key that
//! is a hotkey of ours? No app and no game needed: `rawkey.exe` runs for about 10 s and prints. It takes the front with
//! a small window of its own, and presses F23 and F24 only, keys that no keyboard has and nothing uses.
//!
//! Each case presses the key down five times, 40 ms apart, as one held does, and lets it go. Its line starts with
//! RESULT: how many raw downs and ups came, how many hotkeys, how many plain key downs the window in front got, whether
//! a raw down came before the hotkey, and whether GetAsyncKeyState had the key down while it was held.
#[cfg(windows)]
fn main() { unsafe { run() } }
#[cfg(not(windows))]
fn main() {}

#[cfg(windows)]
unsafe fn run() {
    use std::time::{Duration, Instant};
    use windows::Win32::Foundation::*;
    use windows::Win32::UI::Input::KeyboardAndMouse::*;
    use windows::Win32::UI::Input::*;
    use windows::Win32::UI::WindowsAndMessaging::*;
    use windows::core::w;
    const OURS: usize = 0x574F_4B46;
    let send = |vk: VIRTUAL_KEY, down: bool| {
        let i = INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: vk, wScan: unsafe { MapVirtualKeyW(vk.0 as u32, MAPVK_VK_TO_VSC) } as u16, dwFlags: if down { KEYBD_EVENT_FLAGS::default() } else { KEYEVENTF_KEYUP }, time: 0, dwExtraInfo: OURS } } };
        if unsafe { SendInput(&[i], size_of::<INPUT>() as i32) } != 1 { println!("Windows took no key") }
    };
    unsafe {
        let front = CreateWindowExW(WS_EX_TOPMOST, w!("STATIC"), w!("rawkey"), WS_POPUP | WS_VISIBLE, 200, 200, 160, 60, None, None, None, None).unwrap();
        let listener = CreateWindowExW(WINDOW_EX_STYLE(0), w!("STATIC"), None, WINDOW_STYLE(0), 0, 0, 0, 0, Some(HWND_MESSAGE), None, None, None).unwrap();
        let _ = SetForegroundWindow(front);
        RegisterRawInputDevices(&[RAWINPUTDEVICE { usUsagePage: 1, usUsage: 6, dwFlags: RIDEV_INPUTSINK, hwndTarget: listener }], size_of::<RAWINPUTDEVICE>() as u32).unwrap();
        // What came in `ms`, in order.
        let hear = |ms: u64, vk: VIRTUAL_KEY, all: &mut Vec<&'static str>| {
            let from = Instant::now();
            while from.elapsed() < Duration::from_millis(ms) {
                let mut m = MSG::default();
                while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                    match m.message {
                        WM_HOTKEY => all.push("hotkey"),
                        WM_KEYDOWN | WM_SYSKEYDOWN if m.wParam.0 as u16 == vk.0 => all.push("plain down"),
                        WM_KEYUP | WM_SYSKEYUP if m.wParam.0 as u16 == vk.0 => all.push("plain up"),
                        WM_INPUT => {
                            let mut r = RAWINPUT::default();
                            let mut size = size_of::<RAWINPUT>() as u32;
                            GetRawInputData(HRAWINPUT(m.lParam.0 as *mut _), RID_INPUT, Some(&mut r as *mut _ as *mut _), &mut size, size_of::<RAWINPUTHEADER>() as u32);
                            let k = r.data.keyboard;
                            if k.VKey == vk.0 { all.push(match (k.Flags as u32 & RI_KEY_BREAK == 0, k.ExtraInformation == OURS as u32) { (true, true) => "raw down", (false, true) => "raw up", (true, false) => "raw down, its mark lost", _ => "raw up, its mark lost" }) }
                        }
                        _ => {}
                    }
                    DispatchMessageW(&m);
                }
                std::thread::sleep(Duration::from_millis(1));
            }
        };
        hear(300, VK_F23, &mut vec![]);
        println!("the window is in front: {}", GetForegroundWindow() == front);
        let none = HOT_KEY_MODIFIERS(0);
        for (what, hotkey, beside, lets_go) in [
            ("no hotkey", None, None, None),
            ("a hotkey", Some(none), None, None),
            ("a hotkey, MOD_NOREPEAT", Some(MOD_NOREPEAT), None, None),
            ("a hotkey, MOD_NOREPEAT, let go by the program at once as the app does", Some(MOD_NOREPEAT), None, Some(None)),
            ("a hotkey with Shift, MOD_NOREPEAT", Some(MOD_SHIFT | MOD_NOREPEAT), Some(VK_SHIFT), None),
            ("a hotkey with Alt, MOD_NOREPEAT", Some(MOD_ALT | MOD_NOREPEAT), Some(VK_MENU), None),
            // What the front window gets of a key still held, with only what is beside it let go: today the app lets go of both.
            ("a hotkey with Alt, MOD_NOREPEAT, only Alt let go by the program", Some(MOD_ALT | MOD_NOREPEAT), Some(VK_MENU), Some(Some(VK_MENU))),
            ("a hotkey with Alt, MOD_NOREPEAT, both let go by the program", Some(MOD_ALT | MOD_NOREPEAT), Some(VK_MENU), Some(None)),
        ] {
            for vk in [VK_F23, VK_F24] {
                // With nobody of ours in front the plain keys would be another program's.
                if (hotkey.is_none() || lets_go.is_some()) && GetForegroundWindow() != front { println!("RESULT {what}: left out, another window is in front"); break }
                if let Some(m) = hotkey && let Err(e) = RegisterHotKey(None, 1, m, vk.0 as u32) { println!("RESULT {what}, {vk:?}: another program has that hotkey ({e})"); continue }
                let (mut all, mut held) = (vec![], vec![]);
                if let Some(b) = beside { send(b, true) }
                for n in 0..5 {
                    send(vk, true);
                    hear(20, vk, &mut all);
                    held.push(GetAsyncKeyState(vk.0 as i32) < 0);
                    if n == 0 && let Some(up) = lets_go { if let Some(b) = beside { send(b, false) } if up.is_none() { send(vk, false) } }
                    hear(20, vk, &mut all);
                }
                send(vk, false);
                if let Some(b) = beside { send(b, false) }
                hear(100, vk, &mut all);
                let n = |w: &str| all.iter().filter(|a| a.starts_with(w)).count();
                println!("RESULT {what}, {vk:?}: {} raw downs, {} raw ups, {} hotkeys, {} plain downs, down for Windows {held:?}, in order {all:?}", n("raw down"), n("raw up"), n("hotkey"), n("plain down"));
                let _ = UnregisterHotKey(None, 1);
            }
        }
        let _ = DestroyWindow(front);
    }
}
