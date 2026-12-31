//! The game as the screen reader needs it: where it is, a picture of part of
//! it, the mouse, and clicks and keys while a scan listens for them.
use crate::{paths, platform};
use serde_json::Value;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, Weak};
use windows::Win32::Foundation::{LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use woke_capture::{Grab, Way};
use woke_net::http::{Request, Transport};
use woke_pages::Part;
use woke_screen::image::{Image, Rect};
use woke_screen::marks::Marks;
use woke_screen::ocr::Ocr;
use woke_screen::{Emit, Fetch, Game, Input, Key, Screen};

/// The game's window as the scans see it. `grab`: for the window it was made for.
#[derive(Default)]
struct Playing { grab: Mutex<Option<(isize, Grab)>> }
/// The faster two stay off: in PoE 2 one stuttered and one was too bright (capture/README.md). To try them: `WOKE_GRAB=fast`.
fn ways() -> &'static [Way] { if std::env::var("WOKE_GRAB").as_deref() == Ok("fast") { &[Way::Window, Way::Desktop, Way::Gdi] } else { &[Way::Gdi] } }
impl Game for Playing {
    fn bounds(&self) -> Option<Rect> { platform::now().game.filter(|r| r.w > 0 && r.h > 0).map(|r| Rect { x: r.x, y: r.y, w: r.w, h: r.h }) }
    fn active(&self) -> bool { let n = platform::now(); n.focused || n.open }
    fn focused(&self) -> bool { platform::now().focused }
    fn shot(&self, part: Rect) -> Result<Image, String> {
        self.bounds().ok_or("Game window not found.")?;
        let window = platform::now().window;
        let mut grab = self.grab.lock().unwrap_or_else(|e| e.into_inner());
        if grab.as_ref().is_none_or(|g| g.0 != window) { *grab = Some((window, Grab::by(window, ways()))) }
        let Some((_, g)) = &mut *grab else { return Err("Game window not found.".into()) };
        let p = g.shot(woke_capture::Rect { x: part.x, y: part.y, w: part.w, h: part.h })?;
        Ok(Image { w: p.w, h: p.h, data: p.data.into() })
    }
    /// The mouse hook comes here: it never waits for a grab. The scan under way rests it when it ends.
    fn rest(&self) { if let Ok(mut grab) = self.grab.try_lock() && let Some((_, g)) = &mut *grab { g.rest() } }
    fn cursor(&self) -> (i32, i32) { cursor() }
}
pub(crate) fn cursor() -> (i32, i32) {
    let mut p = POINT::default();
    unsafe { let _ = GetCursorPos(&mut p); }
    (p.x, p.y)
}

pub struct Sight(Arc<Screen>);
impl Sight {
    /// It does nothing until it's asked something. `web`: for icons, never with the login.
    /// `marks`: where the app draws over the game, so that is never read.
    pub fn new(emit: Emit, web: Option<Arc<dyn Transport>>, marks: Arc<Marks>) -> Arc<Sight> {
        let ocr = Ocr::from(paths::data().join("data").join("ocr").join("poe.traineddata"));
        // In a process of its own: it's C++, and a fault in it is only one read lost.
        let ocr = match std::env::current_exe() { Ok(program) => ocr.apart(woke_screen::apart::Helper { program, args: vec![] }), Err(_) => ocr };
        let icons: Arc<Fetch> = Arc::new(move |url: &str| icon(url, web.as_deref()));
        Arc::new(Sight(Arc::new(Screen::under(marks, Arc::<Playing>::default(), emit, ocr, Some(icons)))))
    }
    /// At a copy, before anything is drawn over the item.
    pub fn copied(&self, text: &str, mouse: (i32, i32)) { self.0.keep_unid_art(text, mouse) }
    /// The box of the item under the mouse, on the screen.
    pub fn item_at(&self, mouse: (i32, i32)) -> Option<platform::Rect> { self.0.item_at(mouse).map(|r| platform::Rect { x: r.x, y: r.y, w: r.w, h: r.h }) }
    pub fn copy_failed(&self) { self.0.forget_unid_art() }
}
impl Part for Sight {
    fn answer(&self, op: &str, args: &Value) -> Option<Result<Value, String>> {
        let said = self.0.answer(op, args)?;
        if self.0.listening() { listen(&self.0) }
        Some(said)
    }
}

/// The reader asks for two kinds only: the game site's art, and the app's own.
fn icon(url: &str, web: Option<&dyn Transport>) -> Result<Vec<u8>, String> {
    if let Some(path) = url.strip_prefix("https://web.poecdn.com") {
        let got = web.ok_or("No connection")?.send(&Request::get("web.poecdn.com", path)).map_err(|e| e.to_string())?;
        return if got.status == 200 { Ok(got.body) } else { Err(format!("icon {}", got.status)) }
    }
    let (_, path) = url.split_once("/images/poe2-art/").ok_or("Not a picture of ours")?;
    if path.contains("..") || path.contains(['\\', ':']) { return Err("Not a picture of ours".into()) }
    std::fs::read(paths::data().join("images").join("poe2-art").join(path)).map_err(|e| e.to_string())
}

// ---- clicks and keys, only while a scan listens ----

static HOOKED: AtomicBool = AtomicBool::new(false);
static LISTENER: Mutex<Option<Weak<Screen>>> = Mutex::new(None);

/// The hooks are on a thread of their own, and end with the scan.
fn listen(screen: &Arc<Screen>) {
    *LISTENER.lock().unwrap_or_else(|e| e.into_inner()) = Some(Arc::downgrade(screen));
    if HOOKED.swap(true, Ordering::SeqCst) { return }
    let started = std::thread::Builder::new().name("scan input".into()).stack_size(256 << 10).spawn(|| unsafe {
        let mouse = SetWindowsHookExW(WH_MOUSE_LL, Some(on_mouse), None, 0);
        let keys = SetWindowsHookExW(WH_KEYBOARD_LL, Some(on_key), None, 0);
        let look = SetTimer(None, 0, 500, None);
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
            if msg.message == WM_TIMER && listener().is_none_or(|s| !s.listening()) { break }
        }
        let _ = KillTimer(None, look);
        for h in [mouse, keys].into_iter().flatten() { let _ = UnhookWindowsHookEx(h); }
        HOOKED.store(false, Ordering::SeqCst);
        // One that began as this ended.
        if let Some(s) = listener().filter(|s| s.listening()) { listen(&s) }
    });
    if started.is_err() { HOOKED.store(false, Ordering::SeqCst) }
}
fn listener() -> Option<Arc<Screen>> { LISTENER.lock().unwrap_or_else(|e| e.into_inner()).as_ref()?.upgrade() }
fn tell(what: Input) { if let Some(s) = listener() { s.input(what) } }

unsafe extern "system" fn on_mouse(code: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if code >= 0 {
        // SAFETY: Windows gives this hook such a struct.
        let POINT { x, y } = unsafe { &*(lp.0 as *const MSLLHOOKSTRUCT) }.pt;
        match wp.0 as u32 {
            WM_MOUSEMOVE => tell(Input::Move { x, y }),
            WM_LBUTTONDOWN => tell(Input::Down { button: 1, x, y }),
            WM_RBUTTONDOWN => tell(Input::Down { button: 2, x, y }),
            WM_LBUTTONUP => tell(Input::Up { button: 1, x, y }),
            WM_RBUTTONUP => tell(Input::Up { button: 2, x, y }),
            // Any button puts a single read away.
            WM_MBUTTONDOWN | WM_XBUTTONDOWN => tell(Input::Down { button: 3, x, y }),
            WM_MBUTTONUP | WM_XBUTTONUP => tell(Input::Up { button: 3, x, y }),
            WM_MOUSEWHEEL => tell(Input::Wheel),
            _ => {}
        }
    }
    unsafe { CallNextHookEx(None, code, wp, lp) }
}
unsafe extern "system" fn on_key(code: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if code >= 0 && matches!(wp.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN) {
        // SAFETY: as above.
        let vk = VIRTUAL_KEY(unsafe { &*(lp.0 as *const KBDLLHOOKSTRUCT) }.vkCode as u16);
        let down = |k: VIRTUAL_KEY| unsafe { GetAsyncKeyState(k.0 as i32) } < 0;
        let key = match vk {
            VK_ESCAPE => Key::Esc,
            VK_P => Key::P,
            VK_LCONTROL | VK_RCONTROL | VK_LMENU | VK_RMENU | VK_LSHIFT | VK_RSHIFT | VK_LWIN | VK_RWIN => Key::Modifier,
            _ => Key::Other,
        };
        tell(Input::Key { key, held: [VK_CONTROL, VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN].into_iter().any(down) });
    }
    unsafe { CallNextHookEx(None, code, wp, lp) }
}
