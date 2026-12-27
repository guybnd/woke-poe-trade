//! The window's own thread: its message loop, the page in it, and seeing the
//! browser's processes off when it closes.
use super::{Browser, Cmd, Extra, Fill, Gate, Kept, Event, Line, Options, Place, WM_WAKE, is_account_page, is_closed, is_link_out, is_open_to_all, is_page, is_signed_in_page, loader, page};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::{Arc, Mutex, Once};
use std::time::{Duration, Instant};
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use webview2_com::{
    AddScriptToExecuteOnDocumentCreatedCompletedHandler, DownloadStartingEventHandler,
    CreateCoreWebView2ControllerCompletedHandler, CreateCoreWebView2EnvironmentCompletedHandler, GetCookiesCompletedHandler, NavigationCompletedEventHandler,
    NavigationStartingEventHandler, NewWindowRequestedEventHandler, CallDevToolsProtocolMethodCompletedHandler, PermissionRequestedEventHandler, ProcessFailedEventHandler, TrySuspendCompletedHandler, take_pwstr,
};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::{DWM_BB_BLURREGION, DWM_BB_ENABLE, DWM_BLURBEHIND, DwmEnableBlurBehindWindow};
use windows::Win32::Graphics::Gdi::{ClientToScreen, CreateRectRgn, CreateSolidBrush, DeleteObject};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE, TerminateProcess, WaitForSingleObject};
use windows::Win32::UI::HiDpi::{AdjustWindowRectExForDpi, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForSystem, SetThreadDpiAwarenessContext};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VK_CONTROL, VK_MENU, VK_SHIFT};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HRESULT, HSTRING, Interface, PCWSTR, PWSTR, Result, w};

/// The browser process of each open window: windows with one data folder share it.
static IN_USE: Mutex<Vec<u32>> = Mutex::new(vec![]);
fn in_use() -> std::sync::MutexGuard<'static, Vec<u32>> {
    IN_USE.lock().unwrap_or_else(|e| e.into_inner())
}

type Heard = Box<dyn FnMut(Event) + Send>;

struct State {
    window: HWND,
    options: Options,
    line: Arc<Mutex<Line>>,
    /// The engine was asked for. Not yet in one that has no page of its own (`Own::alone`).
    begun: bool,
    /// Alive while the engine or the page is still being made.
    making: bool,
    /// Its browser broke, or it was told that its page goes: once is enough.
    broke: bool,
    ending: bool,
    /// With no page of its own: an empty one, while no other page is there, that keeps the browser for the next. And how often there was one, or a page again.
    keeper: Option<ICoreWebView2Controller>,
    turns: u32,
    /// When the engine was asked for, and how long that took.
    since: (Instant, Duration),
    /// How often it waited for another run's browser to end.
    waits: u32,
    closing: bool,
    env: Option<ICoreWebView2Environment>,
    controller: Option<ICoreWebView2Controller>,
    view: Option<ICoreWebView2>,
    fill: Option<Fill>,
    gate: Option<Arc<dyn Gate>>,
    /// Its first address is still ahead.
    is_new: bool,
    /// For the page, from before there was one.
    later: Vec<OnOurPage>,
    /// Other pages in this window, from before there was an engine.
    wants: Vec<OnEngine>,
    browser: Option<(u32, HANDLE)>,
}
impl State {
    fn is_alone(&self) -> bool { self.options.own.as_ref().is_some_and(|o| o.alone) }
}

// Callbacks and the window procedure run on this thread, some inside calls made
// from here: each borrow ends before the next call into Windows.
type OnEngine = Box<dyn FnOnce(&ICoreWebView2Environment)>;
type OnOurPage = Box<dyn FnOnce(&ICoreWebView2Controller, &ICoreWebView2)>;
thread_local! {
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
    /// The timer of a window that went while its browser was being made.
    static GIVE_UP: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    /// How often it still tries to stand in its frame.
    static AGAINS: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
    /// The innermost call that failed, until `why` says it.
    static FAILED: RefCell<Option<String>> = const { RefCell::new(None) };
    static LOADS: RefCell<super::Loads> = const { RefCell::new(super::Loads { now: None, owed: false }) };
    static HEARD: RefCell<Option<Heard>> = const { RefCell::new(None) };
}
fn with<R>(f: impl FnOnce(&mut State) -> R) -> Option<R> {
    STATE.with(|s| s.borrow_mut().as_mut().map(f))
}
pub fn window_of() -> Option<HWND> { with(|s| s.window) }
pub fn mouth_of() -> Option<super::Mouth> { with(|s| super::Mouth { line: s.line.clone() }) }
pub fn view_of() -> Option<ICoreWebView2> { with(|s| s.view.clone()).flatten() }
pub fn with_env<R>(f: impl FnOnce(&ICoreWebView2Environment) -> Result<R>) -> Result<R> {
    f(&with(|s| s.env.clone()).flatten().ok_or(E_ABORT)?)
}
/// For one more page in this window: the engine it runs in, which starts now if none did. Never
/// told if it can't: the window goes then.
pub fn on_engine(what: OnEngine) {
    let Some((env, starts)) = with(|s| {
        if s.closing { return (None, false) }
        // It ended all the same, with nothing in it to keep it: the next one gets an engine as the first did.
        if s.is_alone() && s.browser.as_ref().is_some_and(|(_, p)| unsafe { WaitForSingleObject(*p, 0) } == WAIT_OBJECT_0) {
            (s.begun, s.env) = (false, None);
            forget_browser(s.browser.take())
        }
        let starts = !std::mem::replace(&mut s.begun, true);
        s.making |= starts;
        (s.env.clone(), starts)
    }) else { return };
    match env {
        Some(env) => return what(&env),
        None => { with(|s| if !s.closing { s.wants.push(what) }); }
    }
    if starts && let Err(e) = start_engine() { fail(&e) }
}
/// Its process has ended.
fn forget_browser(it: Option<(u32, HANDLE)>) {
    let Some((pid, process)) = it else { return };
    let mut all = in_use();
    if let Some(i) = all.iter().position(|p| *p == pid) { all.swap_remove(i); }
    let _ = unsafe { CloseHandle(process) };
}
/// Another page was made in this window. If that has none of its own, its browser is known from there, and is this window's to see off.
/// `over`: it keeps ending by itself. Not from in there: what closes it waits until that returned.
pub fn joined(view: &ICoreWebView2, over: impl Fn() + 'static) -> Result<()> {
    let Some((window, keeper)) = with(|s| { s.turns += 1; (s.window, s.keeper.take()) }) else { return Ok(()) };
    if let Some(c) = keeper { let _ = unsafe { c.Close() }; }
    by("add_ProcessFailed", unsafe { watch_end(view, window, Some(Box::new(over))) })?;
    meet(view)
}
/// The last of those goes. With it the browser would end, and the next one wait for a new one: an empty page takes
/// its place first, for as long as this window is there. `close`: once it is there, or can't be.
pub fn keep(close: impl FnOnce() + 'static) {
    let to = with(|s| {
        if !s.is_alone() || s.closing || s.keeper.is_some() { return None }
        s.turns += 1;
        Some((s.window, s.env.clone()?, s.turns))
    }).flatten();
    let Some((window, env, turn)) = to else { return close() };
    let close = Rc::new(Cell::new(Some(close)));
    let then = close.clone();
    let done = CreateCoreWebView2ControllerCompletedHandler::create(Box::new(move |made, controller| {
        if let (Ok(()), Some(c)) = (made, controller) {
            let _ = unsafe { c.SetIsVisible(false) };
            // There is another page by now, or the window goes.
            if with(|s| { let stays = !s.closing && s.turns == turn; if stays { s.keeper = Some(c.clone()) } stays }) == Some(true) {
                if let Ok(v) = unsafe { c.CoreWebView2() } { lean(&v, true, false) }
            } else { let _ = unsafe { c.Close() }; }
        }
        if let Some(close) = then.take() { close() }
        Ok(())
    }));
    if unsafe { env.CreateCoreWebView2Controller(window, &done) }.is_err() && let Some(close) = close.take() { close() }
}
/// Its browser's process, from the first page in it.
fn meet(view: &ICoreWebView2) -> Result<()> {
    let mut pid = 0;
    by("BrowserProcessId", unsafe { view.BrowserProcessId(&mut pid) })?;
    if with(|s| s.browser.as_ref().map(|b| b.0)).flatten() == Some(pid) { return Ok(()) }
    let process = unsafe { OpenProcess(PROCESS_SYNCHRONIZE | PROCESS_TERMINATE, false, pid) }.ok();
    if process.is_some() { in_use().push(pid) }
    let Some((was, since)) = with(|s| (std::mem::replace(&mut s.browser, process.map(|p| (pid, p))), s.since)) else { return Ok(()) };
    forget_browser(was);
    tell(Event::Started { process: pid });
    tell(Event::Uneasy(format!("its browser is up after {} ms, {} of them for the engine", since.0.elapsed().as_millis(), since.1.as_millis())));
    Ok(())
}
/// Once this window's own page is there.
pub fn on_page(what: OnOurPage) {
    match with(|s| (s.controller.clone(), s.view.clone())) {
        Some((Some(c), Some(v))) => what(&c, &v),
        _ => { with(|s| if !s.closing { s.later.push(what) }); }
    }
}
pub fn take_answers() -> Vec<(u64, page::Answer)> {
    with(|s| std::mem::take(&mut s.line.lock().unwrap_or_else(|e| e.into_inner()).answers)).unwrap_or_default()
}
pub fn tell(e: Event) {
    // Taken out while it runs, so what it does can't meet it half way.
    let Some(mut heard) = HEARD.with(|h| h.borrow_mut().take()) else { return };
    heard(e);
    HEARD.with(|h| *h.borrow_mut() = Some(heard));
}

pub fn run(options: Options, extra: Extra, line: Arc<Mutex<Line>>, heard: Heard) {
    HEARD.with(|h| *h.borrow_mut() = Some(heard));
    let mut cleanly = true;
    unsafe {
        let com = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let hidden = matches!(options.place, Place::Over { .. });
        let alone = options.own.as_ref().is_some_and(|o| o.alone);
        let shows = if matches!(options.place, Place::Window { .. }) { SW_SHOWNORMAL } else { SW_SHOWNOACTIVATE };
        match make_window(&options) {
            // The window it goes in went first, and it was closed with it: no failure.
            Err(_) if is_closed(&line.lock().unwrap_or_else(|e| e.into_inner())) => {}
            Err(e) => tell(Event::Failed(why(&e))),
            Ok(window) => {
                STATE.with(|s| {
                    *s.borrow_mut() = Some(State {
                        window, options, line: line.clone(), begun: !alone, making: !alone, broke: false, ending: false, keeper: None, turns: 0, since: (Instant::now(), Duration::ZERO), waits: 0, closing: false, env: None, controller: None, view: None, fill: extra.fill, gate: extra.gate, is_new: true, later: vec![], wants: vec![], browser: None,
                    })
                });
                line.lock().unwrap_or_else(|e| e.into_inner()).window = window.0 as isize;
                if !hidden { let _ = ShowWindow(window, shows); }
                tell(Event::Opened { window: window.0 as isize });
                // What was asked for before there was a window.
                let _ = PostMessageW(Some(window), WM_WAKE, WPARAM(0), LPARAM(0));
                if !alone && let Err(e) = start_engine() { fail(&e) }
                let mut msg = MSG::default();
                while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
                    if msg.hwnd.is_invalid() && msg.message == WM_TIMER && GIVE_UP.get() != 0 && msg.wParam.0 == GIVE_UP.get() { break }
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
                cleanly = see_off();
            }
        }
        {
            let mut l = line.lock().unwrap_or_else(|e| e.into_inner());
            (l.window, l.over) = (0, true);
            l.waiting.clear();
            l.answers.clear();
        }
        if com { CoUninitialize() }
    }
    tell(Event::Closed { cleanly });
    HEARD.with(|h| *h.borrow_mut() = None);
}

pub(crate) unsafe fn make_window(o: &Options) -> Result<HWND> {
    static CLASS: Once = Once::new();
    unsafe {
        let module = GetModuleHandleW(None)?;
        CLASS.call_once(|| {
            let class = WNDCLASSW {
                lpfnWndProc: Some(proc),
                hInstance: module.into(),
                hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                // The site's own dark, so it doesn't flash white first.
                hbrBackground: CreateSolidBrush(COLORREF(0x0010_0c0c)),
                lpszClassName: w!("woke-web"),
                ..Default::default()
            };
            RegisterClassW(&class);
            // Black is see-through on a window Windows blends by its alpha.
            RegisterClassW(&WNDCLASSW { hbrBackground: CreateSolidBrush(COLORREF(0)), lpszClassName: w!("woke-tools"), ..class });
        });
        if let Place::Inside { parent } = o.place {
            return CreateWindowExW(WS_EX_NOPARENTNOTIFY, w!("woke-web"), None, WS_CHILD | WS_CLIPCHILDREN, 0, 0, 0, 0, Some(HWND(parent as _)), None, Some(module.into()), None)
        }
        let (style, x, y, w, h) = match o.place {
            Place::Inside { .. } => unreachable!(),
            Place::At { x, y, w, h } | Place::Over { x, y, w, h } => (WS_POPUP | WS_CLIPCHILDREN, x, y, w, h),
            Place::Middle { w, h } | Place::Window { w, h } => {
                let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_THICKFRAME | WS_MINIMIZEBOX | WS_CLIPCHILDREN;
                let dpi = GetDpiForSystem();
                let real = |v: i32| v * dpi as i32 / 96;
                let mut r = RECT { left: 0, top: 0, right: real(w), bottom: real(h) };
                AdjustWindowRectExForDpi(&mut r, style, false, WS_EX_TOPMOST, dpi)?;
                let mut area = RECT::default();
                SystemParametersInfoW(SPI_GETWORKAREA, 0, Some((&raw mut area).cast()), Default::default())?;
                let (w, h) = ((r.right - r.left).min(area.right - area.left), (r.bottom - r.top).min(area.bottom - area.top));
                (style, (area.left + area.right - w) / 2, (area.top + area.bottom - h) / 2, w, h)
            }
        };
        let ex = match o.place { Place::Middle { .. } => WS_EX_TOPMOST, Place::Window { .. } => WS_EX_APPWINDOW, _ => WS_EX_TOPMOST | WS_EX_TOOLWINDOW };
        let over = matches!(o.place, Place::Over { .. });
        let window = CreateWindowExW(ex, if over { w!("woke-tools") } else { w!("woke-web") }, &HSTRING::from(&o.title), style, x, y, w, h, None, None, Some(module.into()), None);
        let window = by("CreateWindowEx", window)?;
        if over {
            // Blended by its alpha, with nothing blurred: the region is empty.
            let none = CreateRectRgn(0, 0, -1, -1);
            let _ = DwmEnableBlurBehindWindow(window, &DWM_BLURBEHIND { dwFlags: DWM_BB_ENABLE | DWM_BB_BLURREGION, fEnable: true.into(), hRgnBlur: none, fTransitionOnMaximized: false.into() });
            let _ = DeleteObject(none.into());
        }
        Ok(window)
    }
}

fn is_place() -> bool { with(|s| s.is_alone()) == Some(true) }

/// Ctrl is down and neither Shift nor Alt is.
fn ctrl_alone() -> bool { [(VK_CONTROL, true), (VK_SHIFT, false), (VK_MENU, false)].into_iter().all(|(k, down)| (unsafe { GetKeyState(k.0.into()) } < 0) == down) }

extern "system" fn proc(window: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_WAKE => {
            let cmds = with(|s| std::mem::take(&mut s.line.lock().unwrap_or_else(|e| e.into_inner()).waiting)).unwrap_or_default();
            cmds.into_iter().for_each(obey);
            page::hand_over();
        }
        WM_SIZE => {
            if let Some(Some(c)) = with(|s| s.controller.clone()) { let _ = fit(window, &c); }
        }
        WM_MOVE => {
            if let Some(Some(c)) = with(|s| s.controller.clone()) { unsafe { let _ = c.NotifyParentWindowPositionChanged(); } }
            page::moved();
        }
        WM_SETFOCUS => {
            // One for other pages keeps it: a page of its own would hear nothing, and take it from the one just clicked.
            if is_place() { return LRESULT(0) }
            if let Some(Some(c)) = with(|s| s.controller.clone()) { unsafe { let _ = c.MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC); } }
        }
        WM_KEYDOWN if lp.0 >> 30 & 1 == 0 && (wp.0 == 0x1B || wp.0 == 0x57 && ctrl_alone()) && is_place() => tell(Event::Escape),
        WM_DPICHANGED => unsafe {
            let r = *(lp.0 as *const RECT);
            let _ = SetWindowPos(window, None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE);
        },
        WM_ACTIVATE => {
            page::active(wp.0 as u16 != WA_INACTIVE as u16);
            return unsafe { DefWindowProcW(window, msg, wp, lp) }
        }
        WM_TIMER if wp.0 == AGAIN => fill_frame_again(window),
        WM_CLOSE => shut(),
        WM_DESTROY => {
            // With the window it is in, and nobody asked: its page is let go of here.
            let left = with(|s| { s.closing = true; s.view = None; (s.making, s.controller.take(), s.keeper.take()) });
            ending();
            if let Some((_, own, keeper)) = &left { for c in own.iter().chain(keeper) { unsafe { let _ = c.Close(); } } }
            // While its browser still starts, this waits to know and end it: `shut` quits then.
            if matches!(left, Some((true, ..))) { GIVE_UP.set(unsafe { SetTimer(None, 0, 10_000, None) }); } else { unsafe { PostQuitMessage(0) } }
        }
        _ => return unsafe { DefWindowProcW(window, msg, wp, lp) },
    }
    LRESULT(0)
}

/// What stands on it goes first.
fn ending() { if with(|s| !std::mem::replace(&mut s.ending, true)) == Some(true) { tell(Event::Ending) } }

fn fit(window: HWND, c: &ICoreWebView2Controller) -> Result<()> {
    let mut r = RECT::default();
    unsafe {
        GetClientRect(window, &mut r)?;
        c.SetBounds(r)
    }
}

/// One `Inside` another window: at its corner, and that large. The frame is another thread's and may move at the
/// same time. Windows reckons first where on the screen a child goes and puts it there later, so it ends where the
/// frame was before; made in such a moment, it stands wrong from the start. True: it is where it belongs.
pub(crate) fn fill_frame(window: HWND, w: i32, h: i32) -> bool {
    for _ in 0..20 {
        unsafe { let _ = SetWindowPos(window, None, 0, 0, w, h, SWP_NOZORDER | SWP_NOACTIVATE); }
        if is_at_corner(window) { return true }
    }
    false
}
pub(crate) fn is_at_corner(window: HWND) -> bool {
    let (mut own, mut corner) = (RECT::default(), POINT::default());
    unsafe {
        let Ok(frame) = GetParent(window) else { return true };
        let _ = GetWindowRect(window, &mut own);
        let _ = ClientToScreen(frame, &mut corner);
    }
    (own.left, own.top) == (corner.x, corner.y)
}

/// A timer of a window whose frame moved on through all of that: it goes there once that is over.
const AGAIN: usize = 1;
fn fill_frame_again(window: HWND) {
    let mut r = RECT::default();
    let _ = unsafe { GetClientRect(window, &mut r) };
    let left = AGAINS.get();
    AGAINS.set(left.saturating_sub(1));
    let there = fill_frame(window, r.right, r.bottom);
    if there || left == 0 { let _ = unsafe { KillTimer(Some(window), AGAIN) }; }
    if !there && left == 0 { tell(Event::Uneasy("its window doesn't stand where its frame does".into())) }
}

fn obey(cmd: Cmd) {
    let Some((window, controller, view)) = with(|s| (s.window, s.controller.clone(), s.view.clone())) else { return };
    unsafe {
        match cmd {
            Cmd::Under(front) => page::under(front),
            Cmd::UnderAlways(over) => page::under_always(over),
            Cmd::Unseen(on, forget) => page::unseen(on, forget),
            Cmd::Rest(asleep) => {
                page::spots(Some(&[]));
                if let Some(c) = controller { let _ = c.SetIsVisible(false); }
                let _ = ShowWindow(window, SW_HIDE);
                    if let Some(v) = view.filter(|_| asleep) { let _ = sleep(&v); }
            }
            Cmd::Tidy => if let Some(v) = &view { ask_engine(v, COLLECT) },
            Cmd::Lean(clear) => {
                if let Some(v) = &view { lean(v, true, clear) }
                if view.is_some() || with(|s| s.is_alone()) == Some(true) { tell(Event::Lean) }
            }
            Cmd::Show(on) => {
                if on && let Some(v) = &view { wake(v); lean(v, false, false) }
                if let Some(c) = controller { let _ = c.SetIsVisible(on); }
                let _ = ShowWindow(window, if on { SW_SHOWNOACTIVATE } else { SW_HIDE });
                }
            Cmd::Go(url) if is_page(&url) => match view {
                Some(v) if with(|s| s.is_new) != Some(true) => { loads(|l| l.sent()); let _ = v.Navigate(&HSTRING::from(url)); }
                _ => { with(|s| s.options.url = url); }
            },
            Cmd::Go(_) => {}
            Cmd::Focus => {
                if IsIconic(window).as_bool() { let _ = ShowWindow(window, SW_RESTORE); }
                let _ = SetForegroundWindow(window);
                if let Some(c) = controller { let _ = c.MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC); }
            }
            Cmd::Close => shut(),
            Cmd::Say(words) => {
                if let Some(v) = &view { wake(v) }
                page::say(&words)
            }
            Cmd::Picture(file) => page::picture(file),
            Cmd::Do(what) => what(),
            Cmd::Page(what) => on_page(what),
            Cmd::Size(w, h) => if !fill_frame(window, w, h) { AGAINS.set(20); SetTimer(Some(window), AGAIN, 100, None); },
            Cmd::Move([x, y, w, h]) => { let _ = SetWindowPos(window, None, x, y, w, h, SWP_NOZORDER | SWP_NOACTIVATE); }
        }
    }
}

/// Only a hidden page can sleep. Edge too old for it stays awake.
fn sleep(view: &ICoreWebView2) -> Result<()> {
    lean(view, true, true);
    unsafe {
        view.cast::<ICoreWebView2_3>()?.TrySuspend(&TrySuspendCompletedHandler::create(Box::new(|_, _| Ok(()))))
    }
}
fn wake(view: &ICoreWebView2) {
    unsafe {
        let Ok(v) = view.cast::<ICoreWebView2_3>() else { return };
        let mut asleep = Default::default();
        if v.IsSuspended(&mut asleep).is_ok() && asleep.as_bool() { let _ = v.Resume(); }
    }
}
/// Edge too old for it goes on as it was.
fn lean(view: &ICoreWebView2, on: bool, clear: bool) {
    let level = if on { COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW } else { COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL };
    if let Ok(v) = view.cast::<ICoreWebView2_19>() { unsafe { let _ = v.SetMemoryUsageTargetLevel(level); } }
    if !clear { return }
    // That level alone leaves the pictures and the page's garbage where they are.
    // Nothing shows, so the next opening pays: pictures come from the disk again.
    // `WOKE_WEB_LEAN` picks which, to measure: "", "pressure", "collect".
    let which = std::env::var("WOKE_WEB_LEAN").unwrap_or_else(|_| "pressure,collect".into());
    for (name, what) in [("pressure", PRESSURE), ("collect", COLLECT)] {
        if which.split(',').any(|n| n == name) { ask_engine(view, what) }
    }
}
const PRESSURE: [PCWSTR; 2] = [w!("Memory.simulatePressureNotification"), w!("{\"level\":\"critical\"}")];
const COLLECT: [PCWSTR; 2] = [w!("HeapProfiler.collectGarbage"), w!("{}")];
fn ask_engine(view: &ICoreWebView2, [call, with]: [PCWSTR; 2]) {
    let done = CallDevToolsProtocolMethodCompletedHandler::create(Box::new(move |made, answer| {
        // SAFETY: one of the two texts above.
        if let Err(e) = made { tell(Event::Uneasy(format!("{}: {e} {answer}", unsafe { call.display() }))) }
        Ok(())
    }));
    unsafe { let _ = view.CallDevToolsProtocolMethod(call, with, &done); }
}

fn fail(e: &windows::core::Error) {
    let closing = with(|s| {
        s.making = false;
        s.closing || is_closed(&s.line.lock().unwrap_or_else(|e| e.into_inner()))
    });
    if closing == Some(false) { tell(Event::Failed(why(e))) }
    shut();
}

/// Hidden at once. While the engine is still being made the window has to stay:
/// it's destroyed when that ends, so its processes are known and can be ended.
fn shut() {
    let Some((window, wait, controller, keeper)) = with(|s| {
        s.closing = true;
        s.view = None;
        s.later.clear();
        (s.window, s.making, if s.making { None } else { s.controller.take() }, if s.making { None } else { s.keeper.take() })
    }) else { return };
    unsafe {
        let _ = ShowWindow(window, SW_HIDE);
        if wait { return }
        ending();
        for c in controller.into_iter().chain(keeper) { let _ = c.Close(); }
        // Gone already, with the window it was in.
        if DestroyWindow(window).is_err() { PostQuitMessage(0) }
    }
}

/// Waits for the browser to end. It does by itself once its last page closed;
/// one that hangs is ended. True when it went by itself.
fn see_off() -> bool {
    // The engine holds on until these are let go.
    let Some(state) = STATE.with(|s| s.borrow_mut().take()) else { return true };
    page::drop_all();
    let State { browser, env, controller, view, keeper, .. } = state;
    drop((view, controller, keeper, env));
    let Some((pid, process)) = browser else { return true };
    {
        let mut all = in_use();
        if let Some(i) = all.iter().position(|p| *p == pid) { all.swap_remove(i); }
    }
    let is_shared = || in_use().contains(&pid);
    let until = Instant::now() + Duration::from_secs(10);
    unsafe {
        let mut gone = false;
        // Messages still flow: the engine says its goodbyes through them.
        while !gone && !is_shared() && Instant::now() < until {
            gone = MsgWaitForMultipleObjectsEx(Some(&[process]), 200, QS_ALLINPUT, MWMO_INPUTAVAILABLE) == WAIT_OBJECT_0;
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        // Another window lives on it: the last one sees it off.
        gone |= is_shared();
        if !gone {
            let _ = TerminateProcess(process, 1);
            WaitForSingleObject(process, 5000);
        }
        let _ = CloseHandle(process);
        gone
    }
}

fn start_engine() -> Result<()> {
    let (folder, own) = with(|s| { s.since.0 = Instant::now(); (s.options.data.clone(), s.options.own.is_some()) }).unwrap_or_default();
    let _ = std::fs::create_dir_all(&folder);
    let done = CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(|made, env| {
        if let Err(e) = by("the environment", made.and_then(|()| env.ok_or_else(|| E_FAIL.into()))).and_then(start_page) { fail(&e) }
        Ok(())
    }));
    loader::start(&HSTRING::from(folder.as_os_str()), own, &done)
}

fn start_page(env: ICoreWebView2Environment) -> Result<()> {
    let Some((window, closing, wants)) = with(|s| {
        if s.env.replace(env.clone()).is_none() { s.since.1 = s.since.0.elapsed() }
        (s.window, s.closing, std::mem::take(&mut s.wants))
    }) else { return Ok(()) };
    // No browser process yet: nothing to see off.
    if closing { return Err(E_ABORT.into()) }
    // Someone looks at those: first, and all of them side by side.
    for what in wants { what(&env) }
    if with(|s| { if s.is_alone() { s.making = false } s.is_alone() }) == Some(true) { return Ok(()) }
    let again = env.clone();
    let done = CreateCoreWebView2ControllerCompletedHandler::create(Box::new(move |made, controller| {
        let made = match made {
            // The app started again with other flags (Settings' graphics card switch),
            // and the browser of its last run still holds the folder for a moment.
            Err(e) if e.code() == HRESULT::from_win32(ERROR_INVALID_STATE.0) && with(|s| { s.waits += 1; s.waits <= 40 }) == Some(true) => {
                std::thread::sleep(Duration::from_millis(250));
                start_page(again)
            }
            made => by("the controller", made.and_then(|()| controller.ok_or_else(|| E_FAIL.into()))).and_then(fill),
        };
        if let Err(e) = made { fail(&e) }
        Ok(())
    }));
    by("CreateCoreWebView2Controller", unsafe { env.CreateCoreWebView2Controller(window, &done) })
}

/// The page is there: settings, guards, then the address.
fn fill(controller: ICoreWebView2Controller) -> Result<()> {
    unsafe {
        let view = by("CoreWebView2", controller.CoreWebView2())?;
        meet(&view)?;
        let Some((window, closing, options)) = with(|s| {
            s.making = false;
            s.controller = Some(controller.clone());
            s.view = Some(view.clone());
            (s.window, s.closing, s.options.clone())
        }) else { return Ok(()) };
        if closing {
            shut();
            return Ok(());
        }
        by("the settings", lock_down(&view))?;
        by("the guards", guard(&view, &options))?;
        if woke_made_up::TEST { by("no files", no_files(&controller, &view))? }
        if let Some(own) = options.own {
            let clear = COREWEBVIEW2_COLOR { A: 0, R: 0, G: 0, B: 0 };
            by("the settings for keys", no_browser_keys(&view))?;
            by("SetDefaultBackgroundColor", controller.cast::<ICoreWebView2Controller2>().and_then(|c| c.SetDefaultBackgroundColor(clear)))?;
            let Some(line) = with(|s| s.line.clone()) else { return Ok(()) };
            page::serve(&view, own.desk, &own.script, move |id, answer| {
                let mut l = line.lock().unwrap_or_else(|e| e.into_inner());
                if l.over { return }
                l.answers.push((id, answer));
                if l.window != 0 { let _ = PostMessageW(Some(HWND(l.window as _)), WM_WAKE, WPARAM(0), LPARAM(0)); }
            })?;
        }
        by("add_ProcessFailed", watch_end(&view, window, None))?;
        if let Some(login) = options.login { watch_login(&view, login)? }
        if let Some(fill) = with(|s| s.fill.take()).flatten() { by("what its owner adds", fill(&controller, &view))? }
        by("SetBounds", fit(window, &controller))?;
        by("SetIsVisible", controller.SetIsVisible(IsWindowVisible(window).as_bool()))?;
        // With the login in place first, where one belongs.
        match with(|s| s.gate.clone()).flatten().and_then(|g| g.kept().map(|k| (g, k))) {
            Some((gate, kept)) => if let Err(e) = put_back(&view, gate, kept) { tell(Event::Uneasy(format!("the login in the browser: {}", why(&e)))); first_page(&view)? },
            None => first_page(&view)?,
        }
        for what in with(|s| std::mem::take(&mut s.later)).unwrap_or_default() { what(&controller, &view) }
        Ok(())
    }
}

/// To its first address, once.
unsafe fn first_page(view: &ICoreWebView2) -> Result<()> {
    let Some(Some(url)) = with(|s| std::mem::take(&mut s.is_new).then(|| s.options.url.clone())) else { return Ok(()) };
    loads(|l| l.sent());
    by("Navigate", unsafe { view.Navigate(&HSTRING::from(if is_page(&url) && !url.is_empty() { url.as_str() } else { "about:blank" })) })
}
/// Gives the browser the app's login if it has none, then opens the first page.
/// Another one is left alone until the site has said that it is a visitor's.
unsafe fn put_back(view: &ICoreWebView2, gate: Arc<dyn Gate>, kept: Kept) -> Result<()> {
    unsafe { follow_loads(view, &kept.site)? }
    let (of, name, page) = (kept.site.clone(), kept.name.clone(), view.clone());
    unsafe {
        cookies(view, &of, &name, move |there| {
            if with(|s| s.closing) != Some(false) { return }
            match there {
                Ok(all) if all.is_empty() => if let Err(e) = give(&page, &kept) { tell(Event::Uneasy(format!("the login in the browser: {}", why(&e)))) },
                Ok(all) if !all.contains(&kept.value) => ask_about(all, gate, kept.site),
                Ok(_) => {}
                Err(e) => tell(Event::Uneasy(format!("the login in the browser: {}", why(&e)))),
            }
            let _ = first_page(&page);
        })
    }
}
fn loads<R>(f: impl FnOnce(&mut super::Loads) -> R) -> R { LOADS.with(|l| f(&mut l.borrow_mut())) }
/// Loads a page again whose call was under way with the other cookie, once it is there.
unsafe fn follow_loads(view: &ICoreWebView2, site: &str) -> Result<()> {
    let (mut token, site) = (0, site.to_string());
    unsafe {
        view.add_NavigationStarting(&NavigationStartingEventHandler::create(Box::new(|_, args| {
            let mut id = 0;
            if let Some(a) = args { a.NavigationId(&mut id)?; loads(|l| l.starts(id)) }
            Ok(())
        })), &mut token)?;
        view.add_NavigationCompleted(&NavigationCompletedEventHandler::create(Box::new(move |view, args| {
            let mut id = 0;
            if let Some(a) = args { a.NavigationId(&mut id)? }
            if loads(|l| l.ends(id)) && let Some(v) = view { again(&v, &site) }
            Ok(())
        })), &mut token)
    }
}
/// Someone signing in there right now isn't disturbed.
fn again(view: &ICoreWebView2, site: &str) { if address(view).is_ok_and(|url| is_signed_in_page(&url, site)) { let _ = unsafe { view.Reload() }; } }
fn ask_about(all: Vec<String>, gate: Arc<dyn Gate>, site: String) {
    let Some(line) = with(|s| s.line.clone()) else { return };
    woke_base::spawn("site accounts", move || {
        if !all.into_iter().all(|v| gate.is_nobodys(v)) { return }
        super::send(&line, Cmd::Page(Box::new(move |_, v| {
            // Signed out meanwhile: there is none to give.
            let Some(kept) = gate.kept() else { return };
            let done = unsafe { drop_login(v, &kept) }.and_then(|()| give(v, &kept));
            if let Err(e) = done { return tell(Event::Uneasy(format!("the login in the browser: {}", why(&e)))) }
            if loads(|l| l.owes()) { again(v, &site) }
        })));
    });
}
unsafe fn drop_login(view: &ICoreWebView2, kept: &Kept) -> Result<()> {
    unsafe { view.cast::<ICoreWebView2_2>()?.CookieManager()?.DeleteCookies(&HSTRING::from(&kept.name), &HSTRING::from(&kept.site)) }
}
/// For as long as this browser runs: the next one is given it anew.
fn give(view: &ICoreWebView2, kept: &Kept) -> Result<()> {
    unsafe {
        let all = view.cast::<ICoreWebView2_2>()?.CookieManager()?;
        let cookie = all.CreateCookie(&HSTRING::from(&kept.name), &HSTRING::from(&kept.value), &HSTRING::from(&kept.domain), w!("/"))?;
        cookie.SetIsHttpOnly(true)?;
        cookie.SetIsSecure(kept.site.starts_with("https:"))?;
        all.AddOrUpdateCookie(&cookie)
    }
}
/// All of this browser's cookies: for a sign-out, before it closes.
pub fn drop_cookies(view: &ICoreWebView2) {
    let _ = view.cast::<ICoreWebView2_2>().and_then(|v| unsafe { v.CookieManager()?.DeleteAllCookies() });
}
/// Whether it counts as shown: only a hidden page can sleep.
pub fn is_visible(c: &ICoreWebView2Controller) -> bool {
    let mut on = Default::default();
    unsafe { c.IsVisible(&mut on) }.is_ok() && on.as_bool()
}
/// The page stopped, and what memory it can spare is back with Windows.
pub fn is_asleep(view: &ICoreWebView2) -> bool {
    let mut asleep = Default::default();
    view.cast::<ICoreWebView2_3>().and_then(|v| unsafe { v.IsSuspended(&mut asleep) }).is_ok() && asleep.as_bool()
}

/// When the page ends by itself it loads again, unless it keeps doing that.
/// When the browser does, nothing here comes back: the window goes too and the
/// app hears of it. Lesser helpers Edge starts again.
/// `other`: not the window's own page but one it can do without. That is told when one keeps ending.
unsafe fn watch_end(view: &ICoreWebView2, window: HWND, other: Option<Box<dyn Fn()>>) -> Result<()> {
    let (mut token, window) = (0, window.0 as isize);
    let mut ends: Vec<Instant> = vec![];
    let ended = ProcessFailedEventHandler::create(Box::new(move |view, args| {
        let mut kind = COREWEBVIEW2_PROCESS_FAILED_KIND::default();
        if let Some(a) = args { unsafe { a.ProcessFailedKind(&mut kind)? } }
        let page = kind == COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED;
        if !page && kind != COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED || with(|s| s.closing) != Some(false) { return Ok(()) }
        if page {
            ends.retain(|e| e.elapsed() < Duration::from_secs(300));
            ends.push(Instant::now());
        }
        // Another's page: it isn't asked for over and over.
        let again = page && ends.len() <= if other.is_some() { 2 } else { 3 } && view.is_some_and(|v| unsafe { v.Reload() }.is_ok());
        if page && let Some(over) = &other {
            tell(Event::Uneasy(format!("a site's page ended by itself, {}", if again { "and loads again" } else { "again and again: it is closed" })));
            if !again { over() }
            return Ok(())
        }
        // Each page in it says so.
        if !page && with(|s| std::mem::replace(&mut s.broke, true)) == Some(true) { return Ok(()) }
        tell(Event::Failed(if again { super::PAGE_ENDED } else if page { super::PAGE_KEEPS_ENDING } else { "the browser ended by itself" }.into()));
        if again { return Ok(()) }
        // Not from in here: closing lets go of what is calling.
        unsafe { PostMessageW(Some(HWND(window as _)), WM_CLOSE, WPARAM(0), LPARAM(0)) }
    }));
    unsafe { view.add_ProcessFailed(&ended, &mut token) }
}

/// Nothing in the page can reach the app, and nothing typed is kept.
unsafe fn lock_down(view: &ICoreWebView2) -> Result<()> {
    unsafe {
        let s = view.Settings()?;
        s.SetAreDevToolsEnabled(false)?;
        s.SetIsWebMessageEnabled(false)?;
        s.SetAreHostObjectsAllowed(false)?;
        s.SetIsStatusBarEnabled(false)?;
        let s: ICoreWebView2Settings4 = s.cast()?;
        s.SetIsPasswordAutosaveEnabled(false)?;
        s.SetIsGeneralAutofillEnabled(false)
    }
}

/// A tool is a window of the app, not a page in a browser: no reload (F5, Ctrl +
/// R), find, print, zoom, or the browser's own menu, as in today's app. Keys that
/// edit text stay: copy, cut, paste, select all, undo. The page still hears a
/// right-click. The sites inside a tool have the same (crates/pages/src/windows.rs).
unsafe fn no_browser_keys(view: &ICoreWebView2) -> Result<()> {
    unsafe {
        let s = view.Settings()?;
        s.SetAreDefaultContextMenusEnabled(false)?;
        s.SetIsZoomControlEnabled(false)?;
        s.cast::<ICoreWebView2Settings3>()?.SetAreBrowserAcceleratorKeysEnabled(false)?;
        // An Edge too old for it goes on as it was.
        if let Ok(s) = s.cast::<ICoreWebView2Settings5>() { s.SetIsPinchZoomEnabled(false)? }
        Ok(())
    }
}

/// The call that failed, and Windows' number for it: "The parameter is incorrect" alone could be any.
pub fn by<T>(call: &str, r: Result<T>) -> Result<T> {
    if r.is_err() { FAILED.with(|f| { f.borrow_mut().get_or_insert_with(|| call.into()); }) }
    r
}
/// An error in words, with its number and the call it came from where that is known.
fn why(e: &windows::core::Error) -> String {
    let call = FAILED.with(|f| f.borrow_mut().take()).map(|c| format!("{c}: ")).unwrap_or_default();
    format!("{call}{} (0x{:08X})", e.message(), e.code().0)
}
pub fn text(get: impl FnOnce(*mut PWSTR) -> Result<()>) -> Result<String> {
    let mut p = PWSTR::null();
    get(&mut p)?;
    Ok(take_pwstr(p))
}

/// A test build's pages: no download, no right-click menu with "Save as", no
/// file dropped on a page or picked in one. An Edge too old for it gets no page.
pub unsafe fn no_files(controller: &ICoreWebView2Controller, view: &ICoreWebView2) -> Result<()> {
    let mut token = 0;
    unsafe {
        view.Settings()?.SetAreDefaultContextMenusEnabled(false)?;
        view.Settings()?.cast::<ICoreWebView2Settings3>()?.SetAreBrowserAcceleratorKeysEnabled(false)?;
        controller.cast::<ICoreWebView2Controller4>()?.SetAllowExternalDrop(false)?;
        view.cast::<ICoreWebView2_4>()?.add_DownloadStarting(&DownloadStartingEventHandler::create(Box::new(|_, a| a.map_or(Ok(()), |a| a.SetCancel(true)))), &mut token)?;
        let no = "(() => { const file = (e) => e && e.tagName === 'INPUT' && e.type === 'file'; addEventListener('click', (e) => { if (e.composedPath().some(file)) { e.preventDefault(); e.stopImmediatePropagation() } }, true); const click = HTMLElement.prototype.click; HTMLElement.prototype.click = function () { if (!file(this)) click.call(this) }; if (HTMLInputElement.prototype.showPicker) { const show = HTMLInputElement.prototype.showPicker; HTMLInputElement.prototype.showPicker = function () { if (!file(this)) show.call(this) } } for (const n of ['showOpenFilePicker', 'showSaveFilePicker', 'showDirectoryPicker']) { try { delete window[n]; window[n] = undefined } catch {} } })()";
        view.AddScriptToExecuteOnDocumentCreated(&HSTRING::from(no), &AddScriptToExecuteOnDocumentCreatedCompletedHandler::create(Box::new(|_, _| Ok(()))))
    }
}

/// Web pages only, no camera or location, and no windows beside this one.
unsafe fn guard(view: &ICoreWebView2, o: &Options) -> Result<()> {
    let mut token = 0;
    let (here, own, safe) = (o.new_windows_here, o.own.is_some(), o.url.to_ascii_lowercase().starts_with("https://"));
    let ours = |url: &str| url.starts_with(&format!("{}/", page::SITE));
    unsafe {
        let starting = NavigationStartingEventHandler::create(Box::new(move |_, args| {
            let Some(args) = args else { return Ok(()) };
            let url = text(|p| args.Uri(p))?;
            if !is_page(&url) || own && !ours(&url) { args.SetCancel(true)?; }
            // A plain link would have replaced the app's page.
            if own && is_link_out(&url) { tell(Event::Link(url)); return Ok(()) }
            // Where a login is, only encrypted: not even the site's own address without.
            if safe && is_open_to_all(&url) { args.SetCancel(true)?; tell(Event::Link(url)) }
            Ok(())
        }));
        view.add_NavigationStarting(&starting, &mut token)?;
        let window = NewWindowRequestedEventHandler::create(Box::new(move |view, args| {
            let Some(args) = args else { return Ok(()) };
            args.SetHandled(true)?;
            let url = text(|p| args.Uri(p))?;
            if own { if is_link_out(&url) { tell(Event::Link(url)) } return Ok(()) }
            if let Some(v) = view.filter(|_| here && is_page(&url)) { v.Navigate(&HSTRING::from(url))?; }
            Ok(())
        }));
        view.add_NewWindowRequested(&window, &mut token)?;
        // Our own page may read the clipboard, as today (poe.re's Save to library falls back to it).
        let asks = PermissionRequestedEventHandler::create(Box::new(move |_, args| {
            let Some(a) = args else { return Ok(()) };
            let mut kind = Default::default();
            a.PermissionKind(&mut kind)?;
            let may = own && kind == COREWEBVIEW2_PERMISSION_KIND_CLIPBOARD_READ && ours(&text(|p| a.Uri(p))?);
            a.SetState(if may { COREWEBVIEW2_PERMISSION_STATE_ALLOW } else { COREWEBVIEW2_PERMISSION_STATE_DENY })
        }));
        view.add_PermissionRequested(&asks, &mut token)
    }
}

/// The page itself came, and not an error in its place.
unsafe fn is_whole(args: &ICoreWebView2NavigationCompletedEventArgs) -> bool {
    let (mut ok, mut status) = (Default::default(), 0);
    unsafe {
        if args.IsSuccess(&mut ok).is_err() || !ok.as_bool() { return false }
        // Edge too old to say has only the first.
        args.cast::<ICoreWebView2NavigationCompletedEventArgs2>().and_then(|a| a.HttpStatusCode(&mut status)).is_err() || status == 200
    }
}

/// After each of the site's own pages, past the sign-in one: its login cookie.
/// Again each time, as signing in may keep a visitor's cookie and change whose it is.
unsafe fn watch_login(view: &ICoreWebView2, (site, name): (String, String)) -> Result<()> {
    let mut token = 0;
    unsafe {
        let loaded = NavigationCompletedEventHandler::create(Box::new(move |view, args| {
            let Some(view) = view else { return Ok(()) };
            let url = text(|p| view.Source(p))?;
            if !is_signed_in_page(&url, &site) { return Ok(()) }
            if is_account_page(&url, &site) && args.is_some_and(|a| is_whole(&a)) { tell(Event::Account) }
            read_login(&view, &site, &name, |value| tell(Event::Login(value)))
        }));
        view.add_NavigationCompleted(&loaded, &mut token)
    }
}
/// Where the page is now.
pub fn address(view: &ICoreWebView2) -> Result<String> { text(|p| unsafe { view.Source(p) }) }
/// The site's login cookie, if it has one. For `told` alone: not for a log.
pub fn read_login(view: &ICoreWebView2, site: &str, name: &str, mut told: impl FnMut(String) + 'static) -> Result<()> {
    unsafe { cookies(view, site, name, move |all| all.into_iter().flatten().for_each(&mut told)) }
}
/// The values of this name that the site is sent, the empty ones left out.
unsafe fn cookies(view: &ICoreWebView2, site: &str, name: &str, told: impl FnOnce(Result<Vec<String>>) + 'static) -> Result<()> {
    let name = name.to_string();
    unsafe {
        let got = GetCookiesCompletedHandler::create(Box::new(move |done, list| {
            let read = || -> Result<Vec<String>> {
                done?;
                let (list, mut count, mut all) = (list.ok_or(E_FAIL)?, 0, vec![]);
                list.Count(&mut count)?;
                for i in 0..count {
                    let cookie = list.GetValueAtIndex(i)?;
                    if text(|p| cookie.Name(p))? != name { continue }
                    let value = text(|p| cookie.Value(p))?;
                    if !value.is_empty() { all.push(value) }
                }
                Ok(all)
            };
            told(read());
            Ok(())
        }));
        view.cast::<ICoreWebView2_2>()?.CookieManager()?.GetCookies(&HSTRING::from(site), &got)
    }
}

// The handle goes between threads.
const _: () = { const fn sends<T: Send + Sync>() {} sends::<Browser>() };
