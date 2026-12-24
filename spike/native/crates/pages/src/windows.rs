//! Other sites inside a tool, each a browser of its own over the page, in a
//! frame of ours: a child of the page's window, on the window's own thread. The
//! frame moves at once and can be cut; the browser's own window does neither.
//! WebView2 is only on Windows: only a PC with it can prove this file.
use crate::sites::{self, Ask, Placed, Site, Spot, may_show};
use serde_json::json;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::{Rc, Weak};
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use webview2_com::*;
use windows::Win32::Foundation::{E_POINTER, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{BLACK_BRUSH, CombineRgn, CreateRectRgn, DCX_CACHE, DeleteObject, FillRgn, GetDCEx, GetStockObject, HBRUSH, HRGN, RGN_DIFF, ReleaseDC, SetWindowRgn};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VIRTUAL_KEY, VK_CONTROL, VK_MENU, VK_SHIFT};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, HSTRING, Interface, PWSTR, Result, w};

enum State {
    /// Asked for; what the page wants meanwhile waits.
    Making(Vec<Ask>),
    Shown(ICoreWebView2Controller, ICoreWebView2),
}
/// What a site hands back of the keyboard and its sound.
pub struct Keys {
    /// The app's name for a key that is its own, or the page's: the site doesn't get it.
    pub ours: Box<dyn Fn(Pressed) -> Option<String>>,
    /// A site has the keyboard, or has it no longer. The keys that type
    /// something (Shift + Space) are never told by the browser.
    pub held: Box<dyn Fn(bool)>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pressed { pub ctrl: bool, pub shift: bool, pub alt: bool, /** Windows' number of it. */ pub key: u32 }
pub struct Sites { env: ICoreWebView2Environment, window: HWND, keys: Keys, say: Box<dyn Fn(String)>, all: RefCell<HashMap<u64, Held>> }
struct Held { frame: Frame, state: State }
/// Where it shows now, if it does.
struct Frame { window: HWND, now: Option<Placed> }
impl Drop for Frame { fn drop(&mut self) { let _ = unsafe { DestroyWindow(self.window) }; } }

fn text(get: impl FnOnce(*mut PWSTR) -> Result<()>) -> Result<String> {
    let mut p = PWSTR::null();
    get(&mut p)?;
    Ok(take_pwstr(p))
}

impl Sites {
    /// `env`, `window`: the page's own. `say` goes to the page, on this thread.
    pub fn new(env: ICoreWebView2Environment, window: HWND, keys: Keys, say: impl Fn(String) + 'static) -> Rc<Sites> {
        Rc::new(Sites { env, window, keys, say: Box::new(say), all: RefCell::default() })
    }
    /// `Said::Site`, on the window's thread.
    pub fn hear(self: &Rc<Self>, site: Site) {
        let Site { id, ask } = site;
        if let Ask::Open(url) = ask {
            let Ok(window) = frame(self.window) else { return self.lost(id) };
            self.all.borrow_mut().insert(id, Held { frame: Frame { window, now: None }, state: State::Making(vec![Ask::Go(url)]) });
            if self.make(id, window).is_err() { self.lost(id) }
            return
        }
        if ask == Ask::Shut {
            self.stand(id, None);
            let gone = self.all.borrow_mut().remove(&id);
            if let Some(Held { state: State::Shown(c, _), .. }) = &gone { let _ = unsafe { c.Close() }; }
            // One that goes with the keyboard on it says nothing of that.
            (self.keys.held)(false);
            return
        }
        let shown = match self.all.borrow_mut().get_mut(&id).map(|h| &mut h.state) {
            None => return,
            Some(State::Making(later)) => { later.push(ask); return }
            Some(State::Shown(c, v)) => (c.clone(), v.clone()),
        };
        let _ = self.act(id, &shown.0, &shown.1, ask);
    }
    /// The page loaded again or goes: its sites go too.
    pub fn clear(&self) {
        for (_, h) in self.all.take() { if let State::Shown(c, _) = &h.state { let _ = unsafe { c.Close() }; } }
        (self.keys.held)(false);
    }
    /// No tool is open: those out of sight sleep until the page wants something of them.
    pub fn rest(&self) {
        for s in self.all.borrow().values() {
            let State::Shown(c, v) = &s.state else { continue };
            let mut seen = BOOL(0);
            if unsafe { c.IsVisible(&mut seen) }.is_ok() && !seen.as_bool() { sleep(v) }
        }
    }
    /// The page's window moved: menus of the sites follow.
    pub fn moved(&self) {
        for h in self.all.borrow().values() { if let State::Shown(c, _) = &h.state { let _ = unsafe { c.NotifyParentWindowPositionChanged() }; } }
    }

    fn lost(&self, id: u64) {
        let gone = self.all.borrow_mut().remove(&id);
        drop(gone);
        (self.say)(sites::event(id, "did-fail-load", "", "", json!({ "errorCode": -2, "isMainFrame": true })));
        (self.say)(sites::event(id, "did-stop-loading", "", "", json!({})));
    }
    fn make(self: &Rc<Self>, id: u64, frame: HWND) -> Result<()> {
        let this = Rc::downgrade(self);
        let done = CreateCoreWebView2ControllerCompletedHandler::create(Box::new(move |made, controller| {
            let Some(this) = this.upgrade() else { return Ok(()) };
            let filled = made.and_then(|()| controller.ok_or_else(|| E_POINTER.into())).and_then(|c| this.fill(id, c));
            if filled.is_err() { this.lost(id) }
            Ok(())
        }));
        unsafe { self.env.CreateCoreWebView2Controller(frame, &done) }
    }
    fn fill(self: &Rc<Self>, id: u64, c: ICoreWebView2Controller) -> Result<()> {
        let v = unsafe { c.CoreWebView2()? };
        let later = match self.all.borrow_mut().get_mut(&id).map(|h| std::mem::replace(&mut h.state, State::Shown(c.clone(), v.clone()))) {
            Some(State::Making(later)) => later,
            // Shut again before it was there.
            _ => return unsafe { c.Close() },
        };
        unsafe {
            c.SetIsVisible(false)?;
            lock(&v)?;
            watch(&v, id, Rc::downgrade(self))?;
            self.listen(&c, &v)?;
        }
        for ask in later { self.act(id, &c, &v, ask)? }
        Ok(())
    }
    /// Escape, Ctrl + W, the overlay's key and the page's own work with the
    /// keyboard on a site too, as today. And a site plays no sound before the
    /// player clicked into it: the browser is told to let pages, for our own.
    unsafe fn listen(self: &Rc<Self>, c: &ICoreWebView2Controller, v: &ICoreWebView2) -> Result<()> {
        let mut token = 0;
        unsafe {
            let this = Rc::downgrade(self);
            c.add_AcceleratorKeyPressed(&AcceleratorKeyPressedEventHandler::create(Box::new(move |_, a| {
                let (Some(this), Some(a)) = (this.upgrade(), a) else { return Ok(()) };
                let mut kind = COREWEBVIEW2_KEY_EVENT_KIND::default();
                a.KeyEventKind(&mut kind)?;
                if kind != COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN && kind != COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN { return Ok(()) }
                let mut key = 0;
                a.VirtualKey(&mut key)?;
                let down = |k: VIRTUAL_KEY| GetKeyState(i32::from(k.0)) < 0;
                let Some(name) = (this.keys.ours)(Pressed { ctrl: down(VK_CONTROL), shift: down(VK_SHIFT), alt: down(VK_MENU), key }) else { return Ok(()) };
                a.SetHandled(true)?;
                let mut state = COREWEBVIEW2_PHYSICAL_KEY_STATUS::default();
                a.PhysicalKeyStatus(&mut state)?;
                if !state.WasKeyDown.as_bool() { (this.say)(sites::key(&name)) }
                Ok(())
            })), &mut token)?;
            let loud = v.cast::<ICoreWebView2_8>().ok();
            if let Some(l) = &loud { l.SetIsMuted(true)? }
            let this = Rc::downgrade(self);
            c.add_GotFocus(&FocusChangedEventHandler::create(Box::new(move |_, _| {
                if let Some(l) = &loud { l.SetIsMuted(false)? }
                if let Some(t) = this.upgrade() { (t.keys.held)(true) }
                Ok(())
            })), &mut token)?;
            let this = Rc::downgrade(self);
            c.add_LostFocus(&FocusChangedEventHandler::create(Box::new(move |_, _| {
                if let Some(t) = this.upgrade() { (t.keys.held)(false) }
                Ok(())
            })), &mut token)
        }
    }

    fn act(self: &Rc<Self>, id: u64, c: &ICoreWebView2Controller, v: &ICoreWebView2, ask: Ask) -> Result<()> {
        if ask != Ask::Place(None) { wake(v) }
        unsafe {
            match ask {
                Ask::Go(url) => v.Navigate(&HSTRING::from(if url.is_empty() { "about:blank" } else { url.as_str() })),
                Ask::Reload => v.Reload(),
                Ask::Place(None) => { self.stand(id, None); c.SetIsVisible(false) }
                Ask::Place(Some(p)) => {
                    let [_, _, w, h] = p.at;
                    let was = self.stand(id, Some(p));
                    if was.is_none_or(|[_, _, a, b]| (a, b) != (w, h)) { c.SetBounds(RECT { left: 0, top: 0, right: w, bottom: h })? }
                    c.NotifyParentWindowPositionChanged()?;
                    c.SetIsVisible(true)
                }
                Ask::Run { call, code } => self.run(id, call, v, &code),
                Ask::Open(_) | Ask::Shut => Ok(()),
            }
        }
    }
    /// Puts its frame there, or away; where it was before.
    fn stand(&self, id: u64, to: Option<Placed>) -> Option<Spot> {
        // Let go of before Windows is asked anything: it may call back.
        let (window, was, stay) = {
            let mut all = self.all.borrow_mut();
            let f = &mut all.get_mut(&id)?.frame;
            if f.now == to { return to.map(|p| p.at) }
            let (window, was) = (f.window, std::mem::replace(&mut f.now, to.clone()));
            (window, was, all.values().filter_map(|h| h.frame.now.clone()).collect::<Vec<_>>())
        };
        unsafe {
            match &to {
                None => { let _ = ShowWindow(window, SW_HIDE); }
                Some(p) => {
                    let [x, y, w, h] = p.at;
                    if p.cuts.is_empty() { SetWindowRgn(window, None, true); } else {
                        let shape = Area::of(Some(p), (x, y));
                        // The window owns it from here.
                        if SetWindowRgn(window, Some(shape.0), true) != 0 { std::mem::forget(shape) }
                    }
                    let _ = SetWindowPos(window, None, x, y, w, h, SWP_NOZORDER | SWP_NOACTIVATE | SWP_SHOWWINDOW);
                }
            }
            // A browser paints its ground (white) into the page's window, which
            // never clears it: the page lies over it and draws elsewhere.
            let left = Area::of(was.as_ref(), (0, 0));
            for p in &stay { left.less(&Area::of(Some(p), (0, 0))) }
            // Not cut around the page's own browser, as a repaint would be.
            let dc = GetDCEx(Some(self.window), None, DCX_CACHE);
            if !dc.is_invalid() { let _ = FillRgn(dc, left.0, clear()); ReleaseDC(Some(self.window), dc); }
        }
        was.map(|p| p.at)
    }
    unsafe fn run(self: &Rc<Self>, id: u64, call: u64, v: &ICoreWebView2, code: &str) -> Result<()> {
        let (this, code) = (Rc::downgrade(self), HSTRING::from(code));
        let say = move |words: String| if let Some(t) = this.upgrade() { (t.say)(words) };
        unsafe {
            // Only the newer way tells a script that threw from one with no answer.
            if let Ok(v) = v.cast::<ICoreWebView2_21>() {
                let done = ExecuteScriptWithResultCompletedHandler::create(Box::new(move |ran, result| {
                    let read = || -> Result<std::result::Result<String, String>> {
                        ran?;
                        let r = result.ok_or(E_POINTER)?;
                        let mut ok = BOOL(0);
                        r.Succeeded(&mut ok)?;
                        if ok.as_bool() { Ok(Ok(text(|p| r.ResultAsJson(p))?)) } else { Ok(Err(text(|p| r.Exception()?.Message(p))?)) }
                    };
                    say(match read() { Ok(Ok(json)) => sites::value(id, call, &json), Ok(Err(why)) => sites::failed(id, call, &why), Err(e) => sites::failed(id, call, &e.message()) });
                    Ok(())
                }));
                return v.ExecuteScriptWithResult(&code, &done);
            }
            let done = ExecuteScriptCompletedHandler::create(Box::new(move |ran, json| {
                say(match ran { Ok(()) => sites::value(id, call, &json), Err(e) => sites::failed(id, call, &e.message()) });
                Ok(())
            }));
            v.ExecuteScript(&code, &done)
        }
    }
}

/// Its frame, unseen, over the page: WebView2 puts a newer browser under the older ones.
fn frame(page: HWND) -> Result<HWND> {
    unsafe extern "system" fn plain(w: HWND, m: u32, a: WPARAM, b: LPARAM) -> LRESULT { unsafe { DefWindowProcW(w, m, a, b) } }
    static CLASS: std::sync::Once = std::sync::Once::new();
    unsafe {
        let module = GetModuleHandleW(None)?;
        let name = w!("woke-site");
        CLASS.call_once(|| { RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(plain), hInstance: module.into(), hbrBackground: clear(), lpszClassName: name, ..Default::default() }); });
        let window = CreateWindowExW(WS_EX_NOPARENTNOTIFY, name, None, WS_CHILD | WS_CLIPSIBLINGS | WS_CLIPCHILDREN, 0, 0, 0, 0, Some(page), None, Some(module.into()), None)?;
        let _ = SetWindowPos(window, Some(HWND_TOP), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
        Ok(window)
    }
}
/// Black without alpha: see-through on the page's window.
fn clear() -> HBRUSH { HBRUSH(unsafe { GetStockObject(BLACK_BRUSH) }.0) }
struct Area(HRGN);
impl Area {
    /// What shows of it, from the corner `at`.
    fn of(p: Option<&Placed>, at: (i32, i32)) -> Area {
        let whole = |[x, y, w, h]: Spot| Area(unsafe { CreateRectRgn(x - at.0, y - at.1, x - at.0 + w, y - at.1 + h) });
        let Some(p) = p else { return whole([at.0, at.1, 0, 0]) };
        let all = whole(p.at);
        for cut in &p.cuts { all.less(&whole(*cut)) }
        all
    }
    fn less(&self, other: &Area) { unsafe { CombineRgn(Some(self.0), Some(self.0), Some(other.0), RGN_DIFF); } }
}
impl Drop for Area { fn drop(&mut self) { let _ = unsafe { DeleteObject(self.0.into()) }; } }

/// Its scripts stop and the engine takes back what memory it can. Edge too old for it goes on as it was.
fn sleep(v: &ICoreWebView2) {
    unsafe {
        if let Ok(v) = v.cast::<ICoreWebView2_19>() { let _ = v.SetMemoryUsageTargetLevel(COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW); }
        if let Ok(v) = v.cast::<ICoreWebView2_3>() { let _ = v.TrySuspend(&TrySuspendCompletedHandler::create(Box::new(|_, _| Ok(())))); }
    }
}
fn wake(v: &ICoreWebView2) {
    unsafe {
        let mut asleep = BOOL(0);
        let Ok(old) = v.cast::<ICoreWebView2_3>() else { return };
        if old.IsSuspended(&mut asleep).is_err() || !asleep.as_bool() { return }
        let _ = old.Resume();
        if let Ok(v) = v.cast::<ICoreWebView2_19>() { let _ = v.SetMemoryUsageTargetLevel(COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL); }
    }
}

/// A plain browser tab and nothing more: it is someone else's page.
unsafe fn lock(v: &ICoreWebView2) -> Result<()> {
    let mut token = 0;
    unsafe {
        let s = v.Settings()?;
        s.SetAreDevToolsEnabled(false)?;
        s.SetIsWebMessageEnabled(false)?;
        s.SetAreHostObjectsAllowed(false)?;
        s.SetIsStatusBarEnabled(false)?;
        let s: ICoreWebView2Settings4 = s.cast()?;
        s.SetIsPasswordAutosaveEnabled(false)?;
        s.SetIsGeneralAutofillEnabled(false)?;
        // As the page around it (`no_browser_keys` in crates/web), and as today: no
        // reload, find, print, zoom or browser menu. Copy, paste and undo stay.
        s.SetAreDefaultContextMenusEnabled(false)?;
        s.SetIsZoomControlEnabled(false)?;
        s.SetAreBrowserAcceleratorKeysEnabled(false)?;
        if let Ok(s) = s.cast::<ICoreWebView2Settings5>() { s.SetIsPinchZoomEnabled(false)? }
        // No windows of its own, no downloads, nothing beyond what any page may have.
        v.add_NewWindowRequested(&NewWindowRequestedEventHandler::create(Box::new(|_, a| a.map_or(Ok(()), |a| a.SetHandled(true)))), &mut token)?;
        v.add_PermissionRequested(&PermissionRequestedEventHandler::create(Box::new(|_, a| a.map_or(Ok(()), |a| a.SetState(COREWEBVIEW2_PERMISSION_STATE_DENY)))), &mut token)?;
        v.cast::<ICoreWebView2_4>()?.add_DownloadStarting(&DownloadStartingEventHandler::create(Box::new(|_, a| a.map_or(Ok(()), |a| a.SetCancel(true)))), &mut token)?;
        v.cast::<ICoreWebView2_18>().and_then(|v| v.add_LaunchingExternalUriScheme(&LaunchingExternalUriSchemeEventHandler::create(Box::new(|_, a| a.map_or(Ok(()), |a| a.SetCancel(true)))), &mut token)).or(Ok(()))
    }
}

/// WebView2's events under Electron's names.
unsafe fn watch(v: &ICoreWebView2, id: u64, this: Weak<Sites>) -> Result<()> {
    let mut token = 0;
    let say = move |v: Option<ICoreWebView2>, name: &str, detail: serde_json::Value| {
        let (Some(t), Some(v)) = (this.upgrade(), v) else { return Ok(()) };
        let (url, title) = unsafe { (text(|p| v.Source(p))?, text(|p| v.DocumentTitle(p))?) };
        (t.say)(sites::event(id, name, &url, &title, detail));
        Ok(())
    };
    let say = Rc::new(say);
    unsafe {
        let s = say.clone();
        v.add_NavigationStarting(&NavigationStartingEventHandler::create(Box::new(move |v, a| {
            let Some(a) = a else { return Ok(()) };
            if !may_show(&text(|p| a.Uri(p))?) { return a.SetCancel(true) }
            s(v, "did-start-loading", json!({}))
        })), &mut token)?;
        let s = say.clone();
        v.add_SourceChanged(&SourceChangedEventHandler::create(Box::new(move |v, a| {
            let mut new = BOOL(0);
            if let Some(a) = a { a.IsNewDocument(&mut new)? }
            s(v, if new.as_bool() { "did-navigate" } else { "did-navigate-in-page" }, json!({ "isMainFrame": true }))
        })), &mut token)?;
        let s = say.clone();
        v.cast::<ICoreWebView2_2>()?.add_DOMContentLoaded(&DOMContentLoadedEventHandler::create(Box::new(move |v, _| s(v, "dom-ready", json!({})))), &mut token)?;
        let s = say.clone();
        v.add_NavigationCompleted(&NavigationCompletedEventHandler::create(Box::new(move |v, a| {
            let Some(a) = a else { return Ok(()) };
            let mut ok = BOOL(0);
            a.IsSuccess(&mut ok)?;
            if ok.as_bool() {
                s(v.clone(), "did-finish-load", json!({}))?;
            } else {
                let mut why = COREWEBVIEW2_WEB_ERROR_STATUS::default();
                a.WebErrorStatus(&mut why)?;
                // One that another address replaced didn't fail (Chromium's ERR_ABORTED).
                let code = if why == COREWEBVIEW2_WEB_ERROR_STATUS_OPERATION_CANCELED || why == COREWEBVIEW2_WEB_ERROR_STATUS_CONNECTION_ABORTED { -3 } else { -2 };
                s(v.clone(), "did-fail-load", json!({ "errorCode": code, "isMainFrame": true }))?;
            }
            s(v, "did-stop-loading", json!({}))
        })), &mut token)?;
        v.add_DocumentTitleChanged(&DocumentTitleChangedEventHandler::create(Box::new(move |v, _| s_title(&say, v))), &mut token)
    }
}
fn s_title(say: &Rc<impl Fn(Option<ICoreWebView2>, &str, serde_json::Value) -> Result<()>>, v: Option<ICoreWebView2>) -> Result<()> { say(v, "page-title-updated", json!({})) }
