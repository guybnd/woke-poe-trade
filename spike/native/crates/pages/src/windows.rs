//! Other sites inside a tool, each a browser of its own over the page: a child
//! of the page's window, on the window's own thread. Not run yet: it compiles,
//! and WebView2 is only on Windows. Only a PC with it can prove this file.
use crate::sites::{self, Ask, Site, may_show};
use serde_json::json;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::{Rc, Weak};
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use webview2_com::*;
use windows::Win32::Foundation::{E_POINTER, HWND, RECT};
use windows::Win32::UI::WindowsAndMessaging::{GW_CHILD, GW_HWNDLAST, GetWindow, HWND_TOP, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SetWindowPos};
use windows::core::{BOOL, HSTRING, Interface, PWSTR, Result};

enum State {
    /// Asked for; what the page wants meanwhile waits.
    Making(Vec<Ask>),
    Shown(ICoreWebView2Controller, ICoreWebView2),
}
pub struct Sites { env: ICoreWebView2Environment, window: HWND, say: Box<dyn Fn(String)>, all: RefCell<HashMap<u64, State>> }

fn text(get: impl FnOnce(*mut PWSTR) -> Result<()>) -> Result<String> {
    let mut p = PWSTR::null();
    get(&mut p)?;
    Ok(take_pwstr(p))
}

impl Sites {
    /// `env`, `window`: the page's own. `say` goes to the page, on this thread.
    pub fn new(env: ICoreWebView2Environment, window: HWND, say: impl Fn(String) + 'static) -> Rc<Sites> {
        Rc::new(Sites { env, window, say: Box::new(say), all: RefCell::default() })
    }
    /// `Said::Site`, on the window's thread.
    pub fn hear(self: &Rc<Self>, site: Site) {
        let Site { id, ask } = site;
        if let Ask::Open(url) = ask {
            self.all.borrow_mut().insert(id, State::Making(vec![Ask::Go(url)]));
            if self.make(id).is_err() { self.lost(id) }
            return
        }
        if ask == Ask::Shut {
            let gone = self.all.borrow_mut().remove(&id);
            if let Some(State::Shown(c, _)) = gone { let _ = unsafe { c.Close() }; }
            return
        }
        let shown = match self.all.borrow_mut().get_mut(&id) {
            None => return,
            Some(State::Making(later)) => { later.push(ask); return }
            Some(State::Shown(c, v)) => (c.clone(), v.clone()),
        };
        let _ = self.act(id, &shown.0, &shown.1, ask);
    }
    /// The page loaded again or goes: its sites go too.
    pub fn clear(&self) {
        for (_, s) in self.all.take() { if let State::Shown(c, _) = s { let _ = unsafe { c.Close() }; } }
    }
    /// No tool is open: those out of sight sleep until the page wants something of them.
    pub fn rest(&self) {
        for s in self.all.borrow().values() {
            let State::Shown(c, v) = s else { continue };
            let mut seen = BOOL(0);
            if unsafe { c.IsVisible(&mut seen) }.is_ok() && !seen.as_bool() { sleep(v) }
        }
    }
    /// The page's window moved: menus of the sites follow.
    pub fn moved(&self) {
        for s in self.all.borrow().values() { if let State::Shown(c, _) = s { let _ = unsafe { c.NotifyParentWindowPositionChanged() }; } }
    }

    fn lost(&self, id: u64) {
        self.all.borrow_mut().remove(&id);
        (self.say)(sites::event(id, "did-fail-load", "", "", json!({ "errorCode": -2, "isMainFrame": true })));
        (self.say)(sites::event(id, "did-stop-loading", "", "", json!({})));
    }
    fn make(self: &Rc<Self>, id: u64) -> Result<()> {
        let this = Rc::downgrade(self);
        let done = CreateCoreWebView2ControllerCompletedHandler::create(Box::new(move |made, controller| {
            let Some(this) = this.upgrade() else { return Ok(()) };
            let filled = made.and_then(|()| controller.ok_or_else(|| E_POINTER.into())).and_then(|c| this.fill(id, c));
            if filled.is_err() { this.lost(id) }
            Ok(())
        }));
        unsafe { self.env.CreateCoreWebView2Controller(self.window, &done) }
    }
    fn fill(self: &Rc<Self>, id: u64, c: ICoreWebView2Controller) -> Result<()> {
        let v = unsafe { c.CoreWebView2()? };
        // Shut again before it was there.
        let Some(State::Making(later)) = self.all.borrow_mut().insert(id, State::Shown(c.clone(), v.clone())) else {
            self.all.borrow_mut().remove(&id);
            return unsafe { c.Close() };
        };
        unsafe {
            c.SetIsVisible(false)?;
            raise(self.window);
            lock(&v)?;
            watch(&v, id, Rc::downgrade(self))?;
        }
        for ask in later { self.act(id, &c, &v, ask)? }
        Ok(())
    }

    fn act(self: &Rc<Self>, id: u64, c: &ICoreWebView2Controller, v: &ICoreWebView2, ask: Ask) -> Result<()> {
        if ask != Ask::Place(None) { wake(v) }
        unsafe {
            match ask {
                Ask::Go(url) => v.Navigate(&HSTRING::from(if url.is_empty() { "about:blank" } else { url.as_str() })),
                Ask::Reload => v.Reload(),
                Ask::Place(None) => c.SetIsVisible(false),
                Ask::Place(Some([x, y, w, h])) => {
                    c.SetBounds(RECT { left: x, top: y, right: x + w, bottom: y + h })?;
                    c.SetIsVisible(true)
                }
                Ask::Run { call, code } => self.run(id, call, v, &code),
                Ask::Open(_) | Ask::Shut => Ok(()),
            }
        }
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

/// The newest browser of the window goes over the others. WebView2 puts it under them: the page itself hid every site.
fn raise(window: HWND) {
    unsafe {
        let Ok(newest) = GetWindow(window, GW_CHILD).and_then(|c| GetWindow(c, GW_HWNDLAST)) else { return };
        let _ = SetWindowPos(newest, Some(HWND_TOP), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
    }
}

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
