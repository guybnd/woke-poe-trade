//! Other sites inside a tool, each a browser of its own over the page, in a
//! frame of ours: a child of the page's window, on the window's own thread. The
//! frame moves at once and can be cut; the browser's own window does neither.
//! WebView2 is only on Windows: only a PC with it can prove this file.
use crate::signed::{Home, News, Opener, Tab, Where};
use crate::sites::{self, Ask, Placed, Site, Spot, may_show};
use serde_json::json;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::{Rc, Weak};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Instant;
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use webview2_com::*;
use windows::Win32::Foundation::{COLORREF, E_POINTER, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{BLACK_BRUSH, ClientToScreen, CombineRgn, CreateRectRgn, CreateSolidBrush, DCX_CACHE, DeleteObject, FillRgn, GetDCEx, GetStockObject, HBRUSH, HRGN, RGN_DIFF, ReleaseDC, SetWindowRgn};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, SetFocus, VIRTUAL_KEY, VK_CONTROL, VK_MENU, VK_SHIFT};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, HSTRING, Interface, PWSTR, Result, w};

enum State {
    /// Asked for; what the page wants meanwhile waits.
    Making(Vec<Ask>),
    Shown(ICoreWebView2Controller, ICoreWebView2),
    /// In the browser with the login (`signed.rs`).
    Signed(Tab),
    /// That one, while it is asked something.
    Busy,
}
/// What a site hands back of the keyboard and its sound.
#[derive(Clone)]
pub struct Keys {
    /// The app's name for a key that is its own, or the page's: the site doesn't get it.
    pub ours: Arc<dyn Fn(Pressed) -> Option<String> + Send + Sync>,
    /// A site has the keyboard, or has it no longer. The keys that type
    /// something (Shift + Space) are never told by the browser.
    pub held: Arc<dyn Fn(bool) + Send + Sync>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pressed { pub ctrl: bool, pub shift: bool, pub alt: bool, /** Windows' number of it. */ pub key: u32 }
/// Starts a browser in this window; it is handed over later.
type Make = Box<dyn Fn(HWND, &ICoreWebView2CreateCoreWebView2ControllerCompletedHandler) -> Result<()>>;
pub struct Sites { make: Make, window: HWND, keys: Keys, say: Rc<dyn Fn(String)>, all: RefCell<HashMap<u64, Held>>, signed: Box<dyn Opener>, /** The tools are on screen. */ seen: Cell<bool>, /** Ticks while there is a `Signed` one. */ clock: Cell<usize>, beside: Option<Beside>, /** The page's window: something of it shows, and what lies in front of it. */ stands: RefCell<(bool, Vec<Spot>)> }
/// With this, the site with the login stands in a window of its own over its
/// place in the tool, which Windows keeps right above the page's; without, in
/// the page's own window.
pub struct Beside {
    /// A new one: it counts as the app's own when it has the keyboard.
    pub made: Rc<dyn Fn(isize)>,
    /// It has the keyboard, or lost it, in the page's window's stead.
    pub front: Rc<dyn Fn(bool)>,
}
// In this order: a page in another browser is let go of before the frame it stands in.
struct Held { state: State, frame: Frame, tool: Option<i64>, /** That tool is, as last heard; one that just asked is. */ open: bool }
/// Never back to a number that was used: the page around the sites may have loaded again.
static TURNS: AtomicU64 = AtomicU64::new(0);
thread_local! {
    /// Those of this thread's window, for what comes from another one.
    static HERE: RefCell<Weak<Sites>> = const { RefCell::new(Weak::new()) };
}
fn here(f: impl FnOnce(&Rc<Sites>)) { if let Some(s) = HERE.with(|h| h.borrow().upgrade()) { f(&s) } }
/// News of a page in the browser with the login, on the tools' thread.
pub fn heard(id: u64, turn: u64, news: News) { here(|s| s.news(id, turn, news)) }
/// Where it shows now, if it does.
struct Frame { window: HWND, now: Option<Placed>, beside: bool }
impl Drop for Frame {
    fn drop(&mut self) {
        unsafe {
            empty(self.window);
            let _ = DestroyWindow(self.window);
        }
    }
}
/// Another thread's window in it ends in its own time: its browser may still be starting.
unsafe fn empty(frame: HWND) {
    unsafe {
        let mut next = GetWindow(frame, GW_CHILD);
        while let Ok(w) = next {
            next = GetWindow(w, GW_HWNDNEXT);
            if GetWindowThreadProcessId(w, None) != GetCurrentThreadId() { let _ = SetParent(w, Some(HWND_MESSAGE)); }
        }
    }
}

fn text(get: impl FnOnce(*mut PWSTR) -> Result<()>) -> Result<String> {
    let mut p = PWSTR::null();
    get(&mut p)?;
    Ok(take_pwstr(p))
}

impl Sites {
    /// `env`, `window`: the page's own. `say` goes to the page, on this thread.
    /// `signed` opens what belongs in the browser with the login.
    pub fn new(env: ICoreWebView2Environment, window: HWND, keys: Keys, signed: Box<dyn Opener>, seen: bool, beside: Option<Beside>, say: impl Fn(String) + 'static) -> Rc<Sites> {
        Sites::with(Box::new(move |frame, done| unsafe { env.CreateCoreWebView2Controller(frame, done) }), window, keys, signed, seen, beside, say)
    }
    fn with(make: Make, window: HWND, keys: Keys, signed: Box<dyn Opener>, seen: bool, beside: Option<Beside>, say: impl Fn(String) + 'static) -> Rc<Sites> {
        let all = Rc::new(Sites { make, window, keys, say: Rc::new(say), all: RefCell::default(), signed, seen: Cell::new(seen), clock: Cell::new(0), beside, stands: RefCell::new((unsafe { IsWindowVisible(window) }.as_bool(), vec![])) });
        HERE.with(|h| *h.borrow_mut() = Rc::downgrade(&all));
        all
    }
    /// `Said::Site`, on the window's thread.
    pub fn hear(self: &Rc<Self>, site: Site) {
        let Site { id, ask, tool } = site;
        // In the middle of something for it, and Windows called back: after that.
        if self.is_busy(id) { return self.signed.later(Box::new(move || here(|s| s.hear(Site { id, ask, tool })))) }
        if let Ask::Open(url) = ask {
            let Ok(window) = frame(self.window, false) else { return self.lost(id) };
            self.all.borrow_mut().insert(id, Held { state: State::Making(vec![]), frame: Frame { window, now: None, beside: false }, tool, open: true });
            return self.put(id, url)
        }
        if ask == Ask::Shut {
            self.stand(id, None);
            let gone = self.all.borrow_mut().remove(&id);
            self.ticks();
            if let Some(Held { state: State::Making(later), .. }) = &gone { self.no_answer(id, later) }
            if let Some(Held { state: State::Shown(c, _), .. }) = &gone { let _ = unsafe { c.Close() }; }
            // One that goes with the keyboard on it says nothing of that.
            (self.keys.held)(false);
            return
        }
        // Between the two browsers, whichever way the page sends it.
        if let Ask::Go(url) = &ask && self.is_signed(id).is_some_and(|now| now != self.signed.home().has(url)) { return self.put(id, url.clone()) }
        if self.is_signed(id) == Some(true) {
            if let Ask::Place(p) = &ask { self.stand(id, p.clone()); }
            return self.tab(id, |t| t.ask(&*self.signed, ask, Instant::now()))
        }
        let shown = match self.all.borrow_mut().get_mut(&id).map(|h| &mut h.state) {
            None | Some(State::Signed(_) | State::Busy) => return self.no_answer(id, &[ask]),
            Some(State::Making(later)) => { later.push(ask); return }
            Some(State::Shown(c, v)) => (c.clone(), v.clone()),
        };
        let _ = self.act(id, &shown.0, &shown.1, ask);
    }
    /// The page loaded again or goes: its sites go too.
    pub fn clear(&self) {
        let all = self.all.take();
        self.ticks();
        for (_, h) in all { if let State::Shown(c, _) = &h.state { let _ = unsafe { c.Close() }; } }
        (self.keys.held)(false);
    }
    /// No tool is open: those out of sight sleep until the page wants something of them.
    pub fn rest(&self) {
        for s in self.all.borrow().values() {
            let State::Shown(c, v) = &s.state else { continue };
            let mut seen = BOOL(0);
            if unsafe { c.IsVisible(&mut seen) }.is_ok() && !seen.as_bool() { sleep(v, |_| ()) }
        }
    }
    /// The page's window moved: menus of the sites follow.
    pub fn moved(&self) {
        for h in self.all.borrow().values() { match &h.state { State::Shown(c, _) => { let _ = unsafe { c.NotifyParentWindowPositionChanged() }; } State::Signed(t) => t.moved(), _ => {} } }
    }

    /// The tools are on screen, or away.
    pub fn seen(&self, on: bool) {
        if self.seen.replace(on) != on { self.tabs(|t, _| t.seen(&*self.signed, on, Instant::now())) }
    }
    /// The tools that are open. A site with the login ends with its own.
    pub fn open(&self, tools: &[i64]) {
        for h in self.all.borrow_mut().values_mut() { if let Some(t) = h.tool { h.open = tools.contains(&t) } }
        self.tabs(|t, open| t.tool(&*self.signed, open, Instant::now()))
    }
    fn tabs(&self, mut f: impl FnMut(&mut Tab, bool)) {
        let ids: Vec<(u64, bool)> = self.all.borrow().iter().map(|(id, h)| (*id, h.open)).collect();
        for (id, open) in ids { self.tab(id, |t| f(t, open)) }
    }
    /// Taken out while it runs: opening and closing windows may call back.
    fn tab(&self, id: u64, f: impl FnOnce(&mut Tab)) {
        let Some(mut t) = self.all.borrow_mut().get_mut(&id).and_then(|h| match std::mem::replace(&mut h.state, State::Busy) {
            State::Signed(t) => Some(t),
            other => { h.state = other; None }
        }) else { return };
        let page = t.page();
        f(&mut t);
        // A page that went with the keyboard on it says nothing of that.
        if page.is_some() && t.page() != page { (self.keys.held)(false) }
        let mut left = Some(t);
        if let Some(h) = self.all.borrow_mut().get_mut(&id) { h.state = State::Signed(left.take().expect("just put there")) }
    }
    fn is_busy(&self, id: u64) -> bool { self.all.borrow().get(&id).is_some_and(|h| matches!(h.state, State::Busy)) }
    /// Scripts for a site that is gone.
    fn no_answer(&self, id: u64, asks: &[Ask]) {
        for a in asks { if let Ask::Run { call, .. } = a { (self.say)(sites::failed(id, *call, "The page is closed")) } }
    }
    fn is_signed(&self, id: u64) -> Option<bool> { self.all.borrow().get(&id).map(|h| matches!(h.state, State::Signed(_) | State::Busy)) }
    fn news(self: &Rc<Self>, id: u64, turn: u64, news: News) {
        if self.is_busy(id) { return self.signed.later(Box::new(move || heard(id, turn, news))) }
        let mut away = None;
        self.tab(id, |t| away = t.heard(&*self.signed, turn, news, Instant::now()));
        if let Some(url) = away { self.put(id, url) }
    }
    /// Shows this address in the browser it belongs to, in the place it has.
    fn put(self: &Rc<Self>, id: u64, url: String) {
        let Some((window, at, open)) = self.all.borrow().get(&id).map(|h| {
            // A page still being made hasn't taken its place yet, and goes with it.
            let waits: &[Ask] = if let State::Making(asks) = &h.state { asks } else { &[] };
            (h.frame.window, sites::place_of(waits, h.frame.now.as_ref()), h.open)
        }) else { return };
        let signed = self.signed.home().has(&url);
        let is_beside = signed && self.beside.is_some();
        // The other kind of frame, in the same place.
        let changes = self.all.borrow().get(&id).is_some_and(|h| h.frame.beside != is_beside);
        if changes { self.stand(id, None); }
        let new = if changes { match frame(self.window, is_beside) { Ok(w) => Some(Frame { window: w, now: None, beside: is_beside }), Err(_) => return self.lost(id) } } else { None };
        let later = if signed { vec![] } else {
            // Placed anew: the new page hasn't its size yet.
            self.stand(id, None);
            [Some(Ask::Go(url.clone())), at.clone().map(|p| Ask::Place(Some(p)))].into_iter().flatten().collect()
        };
        let was = self.all.borrow_mut().get_mut(&id).map(|h| std::mem::replace(&mut h.state, State::Making(later)));
        if let Some(State::Shown(c, _)) = &was { let _ = unsafe { c.Close() }; }
        if let Some(State::Making(asks)) = &was { self.no_answer(id, asks) }
        if matches!(was, Some(State::Shown(..) | State::Signed(_))) { (self.keys.held)(false) }
        drop(was);
        unsafe { empty(window) }
        let window = match new {
            Some(new) => {
                let window = new.window;
                let old = self.all.borrow_mut().get_mut(&id).map(|h| std::mem::replace(&mut h.frame, new));
                drop(old);
                if let Some(b) = self.beside.as_ref().filter(|_| is_beside) { (b.made)(window.0 as isize) }
                window
            }
            None => window,
        };
        if signed {
            self.stand(id, at.clone());
            let at_it = Where { id, turns: TURNS.fetch_add(1 << 20, Relaxed), frame: window.0 as isize, seen: self.seen.get(), open };
            let mut t = Tab::new(&*self.signed, at_it, &url, self.say.clone(), Instant::now());
            if at.is_some() { t.ask(&*self.signed, Ask::Place(at), Instant::now()) }
            if let Some(h) = self.all.borrow_mut().get_mut(&id) { h.state = State::Signed(t) }
        } else if self.make(id, window).is_err() { self.lost(id) }
        self.ticks();
    }
    /// The clock runs only while something needs it.
    fn ticks(&self) {
        unsafe extern "system" fn tick(_: HWND, _: u32, _: usize, _: u32) { here(|s| s.tabs(|t, _| { t.seen(&*s.signed, s.seen.get(), Instant::now()); t.tick(&*s.signed, Instant::now()) })) }
        let any = self.all.borrow().values().any(|h| matches!(h.state, State::Signed(_)));
        match (any, self.clock.get()) {
            (true, 0) => self.clock.set(unsafe { SetTimer(None, 0, 1000, Some(tick)) }),
            (false, n) if n != 0 => { let _ = unsafe { KillTimer(None, self.clock.replace(0)) }; }
            _ => {}
        }
    }

    fn lost(&self, id: u64) {
        let gone = self.all.borrow_mut().remove(&id);
        if let Some(Held { state: State::Making(later), .. }) = &gone { self.no_answer(id, later) }
        drop(gone);
        (self.say)(sites::event(id, "did-fail-load", "", "", json!({ "errorCode": -2, "isMainFrame": true })));
        (self.say)(sites::event(id, "did-stop-loading", "", "", json!({})));
    }
    fn make(self: &Rc<Self>, id: u64, frame: HWND) -> Result<()> {
        let this = Rc::downgrade(self);
        let done = CreateCoreWebView2ControllerCompletedHandler::create(Box::new(move |made, controller| {
            let Some(this) = this.upgrade() else { return Ok(()) };
            let filled = made.and_then(|()| controller.ok_or_else(|| E_POINTER.into())).and_then(|c| this.fill(id, c));
            // One that was sent to the other browser meanwhile isn't lost.
            let is_ours = this.all.borrow().get(&id).is_some_and(|h| !matches!(h.state, State::Signed(_) | State::Busy));
            if filled.is_err() && is_ours { this.lost(id) }
            Ok(())
        }));
        (self.make)(frame, &done)
    }
    fn fill(self: &Rc<Self>, id: u64, c: ICoreWebView2Controller) -> Result<()> {
        let v = unsafe { c.CoreWebView2()? };
        let later = match self.all.borrow_mut().get_mut(&id).map(|h| &mut h.state) {
            Some(state @ State::Making(_)) => match std::mem::replace(state, State::Shown(c.clone(), v.clone())) { State::Making(later) => later, _ => vec![] },
            // Shut again before it was there, or sent to the other browser.
            _ => return unsafe { c.Close() },
        };
        unsafe {
            c.SetIsVisible(false)?;
            // The site with the login goes to the other browser, by a link too.
            let (home, page) = (self.signed.home(), self.window.0 as isize);
            let this = Rc::downgrade(self);
            let goes = move |_, url: &str| {
                let stays = !home.has(url);
                if !stays && let Some(t) = this.upgrade() {
                    let url = url.to_string();
                    t.signed.later(Box::new(move || here(|s| if s.window.0 as isize == page && s.is_signed(id) == Some(false) { s.put(id, url) })));
                }
                stays
            };
            dress(&c, &v, &self.keys, Ways { id, say: self.say.clone(), goes: Box::new(goes), arrived: Box::new(|_, _, _| ()), ready: Box::new(|| ()), told: Box::new(str::to_string) })?;
            if let Some(script) = sites::starts_with() {
                v.AddScriptToExecuteOnDocumentCreated(&HSTRING::from(script), &AddScriptToExecuteOnDocumentCreatedCompletedHandler::create(Box::new(|_, _| Ok(()))))?;
            }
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
                Ask::Place(None) => { self.stand(id, None); c.SetIsVisible(false) }
                Ask::Place(Some(p)) => {
                    let [_, _, w, h] = p.at;
                    let was = self.stand(id, Some(p));
                    if was.is_none_or(|[_, _, a, b]| (a, b) != (w, h)) { c.SetBounds(RECT { left: 0, top: 0, right: w, bottom: h })? }
                    c.NotifyParentWindowPositionChanged()?;
                    c.SetIsVisible(true)
                }
                Ask::Run { call, code } => run(id, call, v, &code, self.say.clone()).inspect_err(|_| self.no_answer(id, &[Ask::Run { call, code: String::new() }])),
                Ask::Open(_) | Ask::Shut => Ok(()),
            }
        }
    }
    /// The page's window moved, shows, goes, or something lies in front of it:
    /// what stands beside it does as it.
    pub fn stands(&self, seen: bool, over: Vec<Spot>) {
        *self.stands.borrow_mut() = (seen, over);
        let all: Vec<_> = self.all.borrow().values().filter(|h| h.frame.beside).filter_map(|h| Some((h.frame.window, h.frame.now.clone()?))).collect();
        for (window, p) in all { unsafe { self.lay(window, &p) } }
    }
    unsafe fn lay(&self, window: HWND, p: &Placed) {
        let (seen, over) = self.stands.borrow().clone();
        unsafe { lay(self.window, window, seen, &over, p) }
    }
    /// Puts its frame there, or away; where it was before.
    fn stand(&self, id: u64, to: Option<Placed>) -> Option<Spot> {
        // Let go of before Windows is asked anything: it may call back.
        let (window, beside, was, stay) = {
            let mut all = self.all.borrow_mut();
            let f = &mut all.get_mut(&id)?.frame;
            if f.now == to { return to.map(|p| p.at) }
            let (window, was) = (f.window, std::mem::replace(&mut f.now, to.clone()));
            (window, f.beside, was, all.values().filter_map(|h| h.frame.now.clone()).collect::<Vec<_>>())
        };
        unsafe {
            match &to {
                None => { let _ = ShowWindow(window, SW_HIDE); }
                Some(p) if beside => self.lay(window, p),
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
            // Beside it, nothing of the page's window was drawn on.
            if beside { return was.map(|p| p.at) }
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
}

/// Words for the page around a site, in `sites`' form.
pub type Say = Rc<dyn Fn(String)>;
/// What a page of another site does as it goes along, in either browser.
pub struct Ways {
    pub id: u64,
    pub say: Say,
    /// It is about to go there, with the browser's number of that: false stops it.
    pub goes: Box<dyn Fn(u64, &str) -> bool>,
    /// It is there; and whether that is a new page, not the same one under another address.
    pub arrived: Box<dyn Fn(&ICoreWebView2, &str, bool)>,
    /// It can be read.
    pub ready: Box<dyn Fn()>,
    /// Its address as the page around it may know it.
    pub told: Box<dyn Fn(&str) -> String>,
}
/// Makes a new browser what a site in a tool gets. On its window's thread.
pub fn dress(c: &ICoreWebView2Controller, v: &ICoreWebView2, keys: &Keys, ways: Ways) -> Result<()> {
    unsafe {
        lock(v)?;
        let say = ways.say.clone();
        watch(v, ways)?;
        listen(c, v, keys, say)
    }
}
/// Escape, Ctrl + W, the overlay's key and the page's own work with the
/// keyboard on a site too, as today. And a site plays no sound before the
/// player clicked into it: the browser is told to let pages, for our own.
unsafe fn listen(c: &ICoreWebView2Controller, v: &ICoreWebView2, keys: &Keys, say: Say) -> Result<()> {
    let mut token = 0;
    unsafe {
        let ours = keys.ours.clone();
        c.add_AcceleratorKeyPressed(&AcceleratorKeyPressedEventHandler::create(Box::new(move |_, a| {
            let Some(a) = a else { return Ok(()) };
            let mut kind = COREWEBVIEW2_KEY_EVENT_KIND::default();
            a.KeyEventKind(&mut kind)?;
            if kind != COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN && kind != COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN { return Ok(()) }
            let mut key = 0;
            a.VirtualKey(&mut key)?;
            let down = |k: VIRTUAL_KEY| GetKeyState(i32::from(k.0)) < 0;
            let Some(name) = ours(Pressed { ctrl: down(VK_CONTROL), shift: down(VK_SHIFT), alt: down(VK_MENU), key }) else { return Ok(()) };
            a.SetHandled(true)?;
            let mut state = COREWEBVIEW2_PHYSICAL_KEY_STATUS::default();
            a.PhysicalKeyStatus(&mut state)?;
            if !state.WasKeyDown.as_bool() { say(sites::key(&name)) }
            Ok(())
        })), &mut token)?;
        let loud = v.cast::<ICoreWebView2_8>().ok();
        if let Some(l) = &loud { l.SetIsMuted(true)? }
        let held = keys.held.clone();
        c.add_GotFocus(&FocusChangedEventHandler::create(Box::new(move |_, _| {
            if let Some(l) = &loud { l.SetIsMuted(false)? }
            held(true);
            Ok(())
        })), &mut token)?;
        let held = keys.held.clone();
        c.add_LostFocus(&FocusChangedEventHandler::create(Box::new(move |_, _| {
            held(false);
            Ok(())
        })), &mut token)
    }
}
/// Runs a script; its answer goes to the page.
pub unsafe fn run(id: u64, call: u64, v: &ICoreWebView2, code: &str, say: Say) -> Result<()> {
    let code = HSTRING::from(code);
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

/// Drops the site's cookies and storage from this page's browser, and nothing of
/// any other site: an earlier build let the player sign in there. `told`: how
/// many cookies there were. None of them is read.
pub fn forget(v: &ICoreWebView2, home: Home, told: impl FnOnce(usize) + 'static) -> Result<()> {
    unsafe {
        let (all, page) = (v.cast::<ICoreWebView2_2>()?.CookieManager()?, v.clone());
        let from = all.clone();
        let got = GetCookiesCompletedHandler::create(Box::new(move |done, list| {
            // The storage after the cookies: clearing it takes the cookies of the
            // very address along, and they wouldn't be counted.
            let cookies = done.and_then(|()| {
                let list = list.ok_or(E_POINTER)?;
                let (mut count, mut dropped) = (0, 0);
                list.Count(&mut count)?;
                for i in 0..count {
                    let cookie = list.GetValueAtIndex(i)?;
                    if home.owns_cookie(&text(|p| cookie.Domain(p))?) { from.DeleteCookie(&cookie)?; dropped += 1 }
                }
                Ok(dropped)
            });
            for what in home.storage() {
                let done = CallDevToolsProtocolMethodCompletedHandler::create(Box::new(|_, _| Ok(())));
                page.CallDevToolsProtocolMethod(w!("Storage.clearDataForOrigin"), &HSTRING::from(what), &done)?;
            }
            told(cookies?);
            Ok(())
        }));
        // No address: those of every site and path.
        all.GetCookies(w!(""), &got)
    }
}

/// A window beside the page's own: its place on the screen, without what lies in front of either.
unsafe fn lay(page: HWND, window: HWND, seen: bool, over: &[Spot], p: &Placed) {
    let [x, y, w, h] = p.at;
    unsafe {
        if !seen { let _ = ShowWindow(window, SW_HIDE); return }
        let mut corner = POINT { x, y };
        let _ = ClientToScreen(page, &mut corner);
        let _ = SetWindowPos(window, None, corner.x, corner.y, w, h, SWP_NOZORDER | SWP_NOACTIVATE);
        if p.cuts.is_empty() && over.is_empty() { SetWindowRgn(window, None, true); } else {
            let shape = Area::of(Some(&Placed { at: p.at, cuts: p.cuts.iter().chain(over).copied().collect() }), (x, y));
            // The window owns it from here.
            if SetWindowRgn(window, Some(shape.0), true) != 0 { std::mem::forget(shape) }
        }
        let _ = ShowWindow(window, SW_SHOWNOACTIVATE);
    }
}
/// Its frame, unseen, over the page: WebView2 puts a newer browser under the older ones.
/// `beside`: a window of its own that the page's one owns, so Windows keeps it right above.
fn frame(page: HWND, beside: bool) -> Result<HWND> {
    unsafe extern "system" fn plain(w: HWND, m: u32, a: WPARAM, b: LPARAM) -> LRESULT { unsafe { DefWindowProcW(w, m, a, b) } }
    unsafe extern "system" fn own(w: HWND, m: u32, a: WPARAM, b: LPARAM) -> LRESULT {
        unsafe {
            match m {
                WM_ACTIVATE => here(|s| if let Some(b) = &s.beside { (b.front)(a.0 as u16 != WA_INACTIVE as u16) }),
                // The site gets the keyboard, not the empty window around it.
                WM_SETFOCUS => if let Ok(site) = GetWindow(w, GW_CHILD) { let _ = SetFocus(Some(site)); return LRESULT(0) },
                // It goes with its tool, not by itself (Alt + F4).
                WM_CLOSE => return LRESULT(0),
                _ => {}
            }
            DefWindowProcW(w, m, a, b)
        }
    }
    static CLASS: std::sync::Once = std::sync::Once::new();
    unsafe {
        let module = GetModuleHandleW(None)?;
        let name = w!("woke-site");
        CLASS.call_once(|| {
            RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(plain), hInstance: module.into(), hbrBackground: clear(), lpszClassName: name, ..Default::default() });
            // The site's own dark until it is there.
            RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(own), hInstance: module.into(), hbrBackground: CreateSolidBrush(COLORREF(0x0010_0c0c)), lpszClassName: w!("woke-site-beside"), ..Default::default() });
        });
        if beside { return CreateWindowExW(WS_EX_TOPMOST | WS_EX_TOOLWINDOW, w!("woke-site-beside"), None, WS_POPUP | WS_CLIPCHILDREN, 0, 0, 0, 0, Some(page), None, Some(module.into()), None) }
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
/// `told`: whether it does, or why it can't.
pub fn sleep(v: &ICoreWebView2, told: impl FnOnce(std::result::Result<bool, String>) + 'static) {
    unsafe {
        if let Ok(v) = v.cast::<ICoreWebView2_19>() { let _ = v.SetMemoryUsageTargetLevel(COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW); }
        let told = Rc::new(Cell::new(Some(told)));
        let later = told.clone();
        let done = TrySuspendCompletedHandler::create(Box::new(move |ran, asleep| {
            if let Some(told) = later.take() { told(ran.map(|()| asleep).map_err(|e| e.message())) }
            Ok(())
        }));
        let asked = v.cast::<ICoreWebView2_3>().and_then(|v| v.TrySuspend(&done));
        if let (Err(e), Some(told)) = (asked, told.take()) { told(Err(e.message())) }
    }
}
pub fn wake(v: &ICoreWebView2) {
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
unsafe fn watch(v: &ICoreWebView2, ways: Ways) -> Result<()> {
    let mut token = 0;
    let Ways { id, say: tell, goes, arrived, ready, told } = ways;
    let say = move |v: Option<ICoreWebView2>, name: &str, detail: serde_json::Value| {
        let Some(v) = v else { return Ok(()) };
        let (url, title) = unsafe { (text(|p| v.Source(p))?, text(|p| v.DocumentTitle(p))?) };
        // An address that isn't for the tool can be in the title too: it is one until the page has its own.
        let known = told(&url);
        tell(sites::event(id, name, &known, if known == url { &title } else { "" }, detail));
        Ok(())
    };
    let say = Rc::new(say);
    unsafe {
        let s = say.clone();
        v.add_NavigationStarting(&NavigationStartingEventHandler::create(Box::new(move |v, a| {
            let Some(a) = a else { return Ok(()) };
            let (url, mut chain) = (text(|p| a.Uri(p))?, 0);
            a.NavigationId(&mut chain)?;
            if !may_show(&url) || !goes(chain, &url) { return a.SetCancel(true) }
            s(v, "did-start-loading", json!({}))
        })), &mut token)?;
        let s = say.clone();
        v.add_SourceChanged(&SourceChangedEventHandler::create(Box::new(move |v, a| {
            let mut new = BOOL(0);
            if let Some(a) = a { a.IsNewDocument(&mut new)? }
            if let Some(v) = &v { arrived(v, &text(|p| v.Source(p))?, new.as_bool()) }
            s(v, if new.as_bool() { "did-navigate" } else { "did-navigate-in-page" }, json!({ "isMainFrame": true }))
        })), &mut token)?;
        let s = say.clone();
        v.cast::<ICoreWebView2_2>()?.add_DOMContentLoaded(&DOMContentLoadedEventHandler::create(Box::new(move |v, _| {
            ready();
            s(v, "dom-ready", json!({}))
        })), &mut token)?;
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

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Graphics::Gdi::{GetWindowRgn, PtInRegion};
    use windows::Win32::UI::Input::KeyboardAndMouse::GetFocus;

    /// What the site's page was told, by its frame.
    struct Made(Rc<RefCell<Vec<String>>>);
    struct Page(Rc<RefCell<Vec<String>>>);
    impl crate::signed::View for Page {
        fn go(&self, _: &str) {}
        fn reload(&self) {}
        fn place(&self, size: Option<(i32, i32)>) { self.0.borrow_mut().push(format!("{size:?}")) }
        fn run(&self, _: u64, _: &str) {}
        fn sleep(&self) {}
        fn moved(&self) { self.0.borrow_mut().push("moved".into()) }
    }
    impl Opener for Made {
        fn home(&self) -> Home { Home::poe() }
        fn open(&self, _: u64, _: u64, _: isize, url: &str) -> Option<Box<dyn crate::signed::View>> { self.0.borrow_mut().push(url.into()); Some(Box::new(Page(self.0.clone()))) }
        fn later(&self, _: Box<dyn FnOnce() + Send>) {}
    }
    /// A tool opens a blank page, gives it its place and then its address, all
    /// before that page is made: the site stands there from the start.
    #[test]
    fn a_place_given_before_the_page_is_made() {
        unsafe {
            for url in ["https://www.pathofexile.com/trade/search/L/abc", "https://www.pathofexile.com/trade2/search/poe2/L/abc"] {
                let page = CreateWindowExW(WS_EX_TOPMOST | WS_EX_TOOLWINDOW, w!("STATIC"), None, WS_POPUP | WS_VISIBLE, 100, 80, 800, 600, None, None, None, None).unwrap();
                let told = Rc::new(RefCell::new(vec![]));
                let keys = Keys { ours: Arc::new(|_| None), held: Arc::new(|_| ()) };
                let all = Sites::with(Box::new(|_, _| Ok(())), page, keys, Box::new(Made(told.clone())), true, None, |_| ());
                let ask = |ask| all.hear(Site { id: 1, ask, tool: Some(3) });
                let at = |spot| Ask::Place(Some(Placed { at: spot, cuts: vec![] }));
                ask(Ask::Open("about:blank".into()));
                ask(at([1, 2, 30, 40]));
                ask(at([50, 60, 300, 200]));
                ask(Ask::Go(url.into()));
                let frame = GetWindow(page, GW_CHILD).unwrap();
                let stands = || { let mut r = RECT::default(); GetWindowRect(frame, &mut r).unwrap(); ([r.left, r.top, r.right - r.left, r.bottom - r.top], IsWindowVisible(frame).as_bool()) };
                assert_eq!(stands(), ([150, 140, 300, 200], true));
                assert_eq!(told.borrow_mut().split_off(0), [url, "Some((300, 200))"]);
                // The same place again changes nothing; another one does.
                ask(at([50, 60, 300, 200]));
                assert!(told.borrow().is_empty());
                ask(at([10, 20, 100, 100]));
                assert_eq!((stands(), told.borrow_mut().split_off(0)), (([110, 100, 100, 100], true), vec!["Some((100, 100))".to_string()]));
                all.moved();
                assert_eq!(told.borrow_mut().split_off(0), ["moved"]);
                // Away with the tools and back: there again.
                all.seen(false);
                all.seen(true);
                assert_eq!(told.borrow_mut().split_off(0), ["None", "Some((100, 100))"]);
                drop(all);
                DestroyWindow(page).unwrap();
            }
        }
    }
    /// Windows' side of a site that stands beside the page's window; no browser needed.
    #[test]
    fn a_window_beside_the_page() {
        unsafe {
            let page = CreateWindowExW(WS_EX_TOPMOST | WS_EX_TOOLWINDOW, w!("STATIC"), None, WS_POPUP | WS_VISIBLE, 100, 80, 500, 400, None, None, None, None).unwrap();
            let site = frame(page, true).unwrap();
            assert_eq!(GetWindow(site, GW_OWNER).unwrap(), page);
            let inner = CreateWindowExW(Default::default(), w!("STATIC"), None, WS_CHILD | WS_VISIBLE, 0, 0, 300, 200, Some(site), None, None, None).unwrap();
            let at = || { let mut r = RECT::default(); GetWindowRect(site, &mut r).unwrap(); [r.left, r.top, r.right - r.left, r.bottom - r.top] };
            let shows = |x, y| { let all = CreateRectRgn(0, 0, 0, 0); let whole = GetWindowRgn(site, all).0 == 0; let is = whole || PtInRegion(all, x, y).as_bool(); let _ = DeleteObject(all.into()); is };
            let placed = |cuts: Vec<Spot>| Placed { at: [20, 30, 300, 200], cuts };
            lay(page, site, true, &[], &placed(vec![]));
            assert!(at() == [120, 110, 300, 200] && IsWindowVisible(site).as_bool() && shows(0, 0));
            // Right above the page's window, though that one is put in front again.
            SetWindowPos(page, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE).unwrap();
            let (mut next, mut order) = (GetTopWindow(None), vec![]);
            while let Ok(w) = next { if w == page || w == site { order.push(w) } next = GetWindow(w, GW_HWNDNEXT); }
            assert_eq!(order, [site, page]);
            // Another tool, and a window of the app: in the page's own places.
            lay(page, site, true, &[[220, 130, 50, 50]], &placed(vec![[30, 40, 50, 50]]));
            assert!(!shows(15, 15) && !shows(205, 105) && shows(100, 50) && shows(290, 190));
            lay(page, site, true, &[], &placed(vec![]));
            assert!(shows(15, 15) && shows(205, 105));
            // The page's window moved, went and came back.
            SetWindowPos(page, None, 10, 20, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE).unwrap();
            lay(page, site, true, &[], &placed(vec![]));
            assert_eq!(at(), [30, 50, 300, 200]);
            lay(page, site, false, &[], &placed(vec![]));
            assert!(!IsWindowVisible(site).as_bool());
            lay(page, site, true, &[], &placed(vec![]));
            assert!(IsWindowVisible(site).as_bool());
            // The keyboard goes on to the site; Alt + F4 on it closes nothing.
            let _ = SetFocus(Some(site));
            assert_eq!(GetFocus(), inner);
            SendMessageW(site, WM_CLOSE, None, None);
            assert!(IsWindow(Some(site)).as_bool());
            // It never outlives the page's window.
            DestroyWindow(page).unwrap();
            assert!(!IsWindow(Some(site)).as_bool());
        }
    }
}
