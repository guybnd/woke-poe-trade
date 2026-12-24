//! The window's own thread: its message loop, the page in it, and seeing the
//! browser's processes off when it closes.
use super::{Browser, Cmd, Event, Line, Options, Place, WM_WAKE, is_account_page, is_link_out, is_page, is_signed_in_page, loader, page};
use std::cell::RefCell;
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
use windows::Win32::Graphics::Gdi::{CreateRectRgn, CreateSolidBrush, DeleteObject};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE, TerminateProcess, WaitForSingleObject};
use windows::Win32::UI::HiDpi::{AdjustWindowRectExForDpi, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForSystem, SetThreadDpiAwarenessContext};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HRESULT, HSTRING, Interface, PWSTR, Result, w};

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
    /// Alive while the engine or the page is still being made.
    making: bool,
    /// How often it waited for another run's browser to end.
    waits: u32,
    closing: bool,
    env: Option<ICoreWebView2Environment>,
    controller: Option<ICoreWebView2Controller>,
    view: Option<ICoreWebView2>,
    browser: Option<(u32, HANDLE)>,
}

// Callbacks and the window procedure run on this thread, some inside calls made
// from here: each borrow ends before the next call into Windows.
thread_local! {
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
    static HEARD: RefCell<Option<Heard>> = const { RefCell::new(None) };
}
fn with<R>(f: impl FnOnce(&mut State) -> R) -> Option<R> {
    STATE.with(|s| s.borrow_mut().as_mut().map(f))
}
pub fn window_of() -> Option<HWND> { with(|s| s.window) }
pub fn view_of() -> Option<ICoreWebView2> { with(|s| s.view.clone()).flatten() }
pub fn with_env<R>(f: impl FnOnce(&ICoreWebView2Environment) -> Result<R>) -> Result<R> {
    f(&with(|s| s.env.clone()).flatten().ok_or(E_ABORT)?)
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

pub fn run(options: Options, line: Arc<Mutex<Line>>, heard: Heard) {
    HEARD.with(|h| *h.borrow_mut() = Some(heard));
    let mut cleanly = true;
    unsafe {
        let com = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let hidden = matches!(options.place, Place::Over { .. });
        let shows = if matches!(options.place, Place::Window { .. }) { SW_SHOWNORMAL } else { SW_SHOWNOACTIVATE };
        match make_window(&options) {
            Err(e) => tell(Event::Failed(e.message())),
            Ok(window) => {
                STATE.with(|s| {
                    *s.borrow_mut() = Some(State {
                        window, options, line: line.clone(), making: true, waits: 0, closing: false, env: None, controller: None, view: None, browser: None,
                    })
                });
                line.lock().unwrap_or_else(|e| e.into_inner()).window = window.0 as isize;
                if !hidden { let _ = ShowWindow(window, shows); }
                tell(Event::Opened { window: window.0 as isize });
                // What was asked for before there was a window.
                let _ = PostMessageW(Some(window), WM_WAKE, WPARAM(0), LPARAM(0));
                if let Err(e) = start_engine() { fail(&e) }
                let mut msg = MSG::default();
                while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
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

unsafe fn make_window(o: &Options) -> Result<HWND> {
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
        let (style, x, y, w, h) = match o.place {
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
        let window = CreateWindowExW(ex, if over { w!("woke-tools") } else { w!("woke-web") }, &HSTRING::from(&o.title), style, x, y, w, h, None, None, Some(module.into()), None)?;
        if over {
            // Blended by its alpha, with nothing blurred: the region is empty.
            let none = CreateRectRgn(0, 0, -1, -1);
            let _ = DwmEnableBlurBehindWindow(window, &DWM_BLURBEHIND { dwFlags: DWM_BB_ENABLE | DWM_BB_BLURREGION, fEnable: true.into(), hRgnBlur: none, fTransitionOnMaximized: false.into() });
            let _ = DeleteObject(none.into());
        }
        Ok(window)
    }
}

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
        }
        WM_SETFOCUS => {
            if let Some(Some(c)) = with(|s| s.controller.clone()) { unsafe { let _ = c.MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC); } }
        }
        WM_DPICHANGED => unsafe {
            let r = *(lp.0 as *const RECT);
            let _ = SetWindowPos(window, None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE);
        },
        WM_ACTIVATE => {
            page::active(wp.0 as u16 != WA_INACTIVE as u16);
            return unsafe { DefWindowProcW(window, msg, wp, lp) }
        }
        WM_CLOSE => shut(),
        WM_DESTROY => unsafe { PostQuitMessage(0) },
        _ => return unsafe { DefWindowProcW(window, msg, wp, lp) },
    }
    LRESULT(0)
}

fn fit(window: HWND, c: &ICoreWebView2Controller) -> Result<()> {
    let mut r = RECT::default();
    unsafe {
        GetClientRect(window, &mut r)?;
        c.SetBounds(r)
    }
}

fn obey(cmd: Cmd) {
    let Some((window, controller, view)) = with(|s| (s.window, s.controller.clone(), s.view.clone())) else { return };
    unsafe {
        match cmd {
            Cmd::Under(front) => page::under(front),
            Cmd::Unseen(on, forget) => page::unseen(on, forget),
            Cmd::Rest(asleep) => {
                page::spots(Some(&[]));
                if let Some(c) = controller { let _ = c.SetIsVisible(false); }
                let _ = ShowWindow(window, SW_HIDE);
                if let Some(v) = view.filter(|_| asleep) { let _ = sleep(&v); }
            }
            Cmd::Lean => if let Some(v) = &view { lean(v, true); tell(Event::Lean) },
            Cmd::Show(on) => {
                if on && let Some(v) = &view { wake(v); lean(v, false) }
                if let Some(c) = controller { let _ = c.SetIsVisible(on); }
                let _ = ShowWindow(window, if on { SW_SHOWNOACTIVATE } else { SW_HIDE });
            }
            Cmd::Go(url) if is_page(&url) => match view {
                Some(v) => { let _ = v.Navigate(&HSTRING::from(url)); }
                None => { with(|s| s.options.url = url); }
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
            Cmd::Move([x, y, w, h]) => { let _ = SetWindowPos(window, None, x, y, w, h, SWP_NOZORDER | SWP_NOACTIVATE); }
        }
    }
}

/// Only a hidden page can sleep. Edge too old for it stays awake.
fn sleep(view: &ICoreWebView2) -> Result<()> {
    lean(view, true);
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
fn lean(view: &ICoreWebView2, on: bool) {
    let level = if on { COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW } else { COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL };
    if let Ok(v) = view.cast::<ICoreWebView2_19>() { unsafe { let _ = v.SetMemoryUsageTargetLevel(level); } }
    if !on { return }
    // That level alone leaves the pictures and the page's garbage where they are.
    // Nothing shows, so the next opening pays: pictures come from the disk again.
    // `WOKE_WEB_LEAN` picks which, to measure: "", "pressure", "collect".
    let which = std::env::var("WOKE_WEB_LEAN").unwrap_or_else(|_| "pressure,collect".into());
    for (name, call, with) in [("pressure", w!("Memory.simulatePressureNotification"), w!("{\"level\":\"critical\"}")), ("collect", w!("HeapProfiler.collectGarbage"), w!("{}"))] {
        if !which.split(',').any(|n| n == name) { continue }
        let done = CallDevToolsProtocolMethodCompletedHandler::create(Box::new(|_, _| Ok(())));
        unsafe { let _ = view.CallDevToolsProtocolMethod(call, with, &done); }
    }
}

fn fail(e: &windows::core::Error) {
    let closing = with(|s| {
        s.making = false;
        s.closing
    });
    if closing == Some(false) { tell(Event::Failed(e.message())) }
    shut();
}

/// Hidden at once. While the engine is still being made the window has to stay:
/// it's destroyed when that ends, so its processes are known and can be ended.
fn shut() {
    let Some((window, wait, controller)) = with(|s| {
        s.closing = true;
        s.view = None;
        (s.window, s.making, if s.making { None } else { s.controller.take() })
    }) else { return };
    unsafe {
        let _ = ShowWindow(window, SW_HIDE);
        if wait { return }
        tell(Event::Ending);
        if let Some(c) = controller { let _ = c.Close(); }
        let _ = DestroyWindow(window);
    }
}

/// Waits for the browser to end. It does by itself once its last page closed;
/// one that hangs is ended. True when it went by itself.
fn see_off() -> bool {
    // The engine holds on until these are let go.
    let Some(state) = STATE.with(|s| s.borrow_mut().take()) else { return true };
    page::drop_all();
    let State { browser, env, controller, view, .. } = state;
    drop((view, controller, env));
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
    let (folder, own) = with(|s| (s.options.data.clone(), s.options.own.is_some())).unwrap_or_default();
    let _ = std::fs::create_dir_all(&folder);
    let done = CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(|made, env| {
        if let Err(e) = made.and_then(|()| env.ok_or_else(|| E_FAIL.into())).and_then(start_page) { fail(&e) }
        Ok(())
    }));
    loader::start(&HSTRING::from(folder.as_os_str()), own, &done)
}

fn start_page(env: ICoreWebView2Environment) -> Result<()> {
    let Some((window, closing)) = with(|s| {
        s.env = Some(env.clone());
        (s.window, s.closing)
    }) else { return Ok(()) };
    // No browser process yet: nothing to see off.
    if closing { return Err(E_ABORT.into()) }
    let again = env.clone();
    let done = CreateCoreWebView2ControllerCompletedHandler::create(Box::new(move |made, controller| {
        let made = match made {
            // The app started again with other flags (Settings' graphics card switch),
            // and the browser of its last run still holds the folder for a moment.
            Err(e) if e.code() == HRESULT::from_win32(ERROR_INVALID_STATE.0) && with(|s| { s.waits += 1; s.waits <= 40 }) == Some(true) => {
                std::thread::sleep(Duration::from_millis(250));
                start_page(again)
            }
            made => made.and_then(|()| controller.ok_or_else(|| E_FAIL.into())).and_then(fill),
        };
        if let Err(e) = made { fail(&e) }
        Ok(())
    }));
    unsafe { env.CreateCoreWebView2Controller(window, &done) }
}

/// The page is there: settings, guards, then the address.
fn fill(controller: ICoreWebView2Controller) -> Result<()> {
    unsafe {
        let view = controller.CoreWebView2()?;
        let mut pid = 0;
        view.BrowserProcessId(&mut pid)?;
        let process = OpenProcess(PROCESS_SYNCHRONIZE | PROCESS_TERMINATE, false, pid).ok();
        if process.is_some() { in_use().push(pid) }
        let Some((window, closing, options)) = with(|s| {
            s.making = false;
            s.browser = process.map(|p| (pid, p));
            s.controller = Some(controller.clone());
            s.view = Some(view.clone());
            (s.window, s.closing, s.options.clone())
        }) else { return Ok(()) };
        tell(Event::Started { process: pid });
        if closing {
            shut();
            return Ok(());
        }
        lock_down(&view)?;
        guard(&view, &options)?;
        if woke_made_up::TEST { no_files(&controller, &view)? }
        if let Some(own) = options.own {
            let clear = COREWEBVIEW2_COLOR { A: 0, R: 0, G: 0, B: 0 };
            no_browser_keys(&view)?;
            controller.cast::<ICoreWebView2Controller2>()?.SetDefaultBackgroundColor(clear)?;
            let Some(line) = with(|s| s.line.clone()) else { return Ok(()) };
            page::serve(&view, own.desk, &own.script, move |id, answer| {
                let mut l = line.lock().unwrap_or_else(|e| e.into_inner());
                if l.over { return }
                l.answers.push((id, answer));
                if l.window != 0 { let _ = PostMessageW(Some(HWND(l.window as _)), WM_WAKE, WPARAM(0), LPARAM(0)); }
            })?;
        }
        watch_end(&view, window)?;
        if let Some(login) = options.login { watch_login(&view, login)? }
        fit(window, &controller)?;
        controller.SetIsVisible(IsWindowVisible(window).as_bool())?;
        view.Navigate(&HSTRING::from(if is_page(&options.url) { options.url.as_str() } else { "about:blank" }))
    }
}

/// When the page ends by itself it loads again, unless it keeps doing that.
/// When the browser does, nothing here comes back: the window goes too and the
/// app hears of it. Lesser helpers Edge starts again.
unsafe fn watch_end(view: &ICoreWebView2, window: HWND) -> Result<()> {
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
        tell(Event::Failed(if page { "the page ended by itself" } else { "the browser ended by itself" }.into()));
        if page && ends.len() <= 3 && view.is_some_and(|v| unsafe { v.Reload() }.is_ok()) { return Ok(()) }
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

pub fn text(get: impl FnOnce(*mut PWSTR) -> Result<()>) -> Result<String> {
    let mut p = PWSTR::null();
    get(&mut p)?;
    Ok(take_pwstr(p))
}

/// A test build's pages: no download, no right-click menu with "Save as", no
/// file dropped on a page or picked in one. An Edge too old for it gets no page.
unsafe fn no_files(controller: &ICoreWebView2Controller, view: &ICoreWebView2) -> Result<()> {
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
    let (here, own) = (o.new_windows_here, o.own.is_some());
    let ours = |url: &str| url.starts_with(&format!("{}/", page::SITE));
    unsafe {
        let starting = NavigationStartingEventHandler::create(Box::new(move |_, args| {
            let Some(args) = args else { return Ok(()) };
            let url = text(|p| args.Uri(p))?;
            if !is_page(&url) || own && !ours(&url) { args.SetCancel(true)?; }
            // A plain link would have replaced the app's page.
            if own && is_link_out(&url) { tell(Event::Link(url)) }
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
            let name = name.clone();
            let got = GetCookiesCompletedHandler::create(Box::new(move |done, list| {
                done?;
                let Some(list) = list else { return Ok(()) };
                let mut count = 0;
                list.Count(&mut count)?;
                for i in 0..count {
                    let cookie = list.GetValueAtIndex(i)?;
                    if text(|p| cookie.Name(p))? != name { continue }
                    let value = text(|p| cookie.Value(p))?;
                    if !value.is_empty() { tell(Event::Login(value)) }
                }
                Ok(())
            }));
            view.cast::<ICoreWebView2_2>()?.CookieManager()?.GetCookies(&HSTRING::from(&site), &got)
        }));
        view.add_NavigationCompleted(&loaded, &mut token)
    }
}

// The handle goes between threads.
const _: () = { const fn sends<T: Send + Sync>() {} sends::<Browser>() };
