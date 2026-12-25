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
use std::sync::atomic::{AtomicU64, Ordering::{Relaxed, SeqCst}};
use std::time::{Duration, Instant};
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use webview2_com::*;
use windows::Win32::Foundation::{E_POINTER, ERROR_INVALID_STATE, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{BLACK_BRUSH, CombineRgn, CreateRectRgn, DCX_CACHE, DeleteObject, FillRgn, GetDCEx, GetStockObject, HBRUSH, HRGN, RGN_DIFF, ReleaseDC, SetWindowRgn};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VIRTUAL_KEY, VK_CONTROL, VK_MENU, VK_SHIFT};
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
    /// Out of sight for long enough: its memory went back. It opens at this address when it is looked at.
    Away(String),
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
pub struct Sites { make: Make, window: HWND, keys: Keys, say: Rc<dyn Fn(String)>, all: RefCell<HashMap<u64, Held>>, signed: Box<dyn Opener>, /** The tools are on screen. */ seen: Cell<bool>, /** Ticks while there is a `Signed` one. */ clock: Cell<usize> }
// In this order: a page in another browser is let go of before the frame it stands in.
struct Held {
    state: State,
    frame: Frame,
    tool: Option<i64>,
    /// That tool is, as last heard; one that just asked is.
    open: bool,
    /// Out of sight, with nothing asked of it, since then.
    hid: Instant,
    /// The player clicked on it since the tool opened that address.
    touched: Rc<Cell<bool>>,
    /// Asked how far it is scrolled, to be let go of with the answer.
    going: Option<Instant>,
    /// Where it was scrolled when it was.
    back: Option<[i32; 2]>,
}
/// Never back to a number that was used: the page around the sites may have loaded again.
static TURNS: AtomicU64 = AtomicU64::new(0);
thread_local! {
    /// Those of this thread's window, for what comes from another one.
    static HERE: RefCell<Weak<Sites>> = const { RefCell::new(Weak::new()) };
    static ONCE: RefCell<Option<Once>> = const { RefCell::new(None) };
}
type Once = Box<dyn FnOnce(&ICoreWebView2)>;
/// Something for this window's browser and not for a page: the next page that is made in it is asked, or one that is there now.
pub fn once_there(what: impl FnOnce(&ICoreWebView2) + 'static) {
    let now = HERE.with(|h| h.borrow().upgrade()).and_then(|s| s.shown().into_iter().next());
    match now { Some((_, v)) => what(&v), None => ONCE.with(|o| *o.borrow_mut() = Some(Box::new(what))) }
}
/// How often a page is asked for again, and how long after: the browser of the app's last run had other flags (Settings'
/// graphics card switch), and still holds the folder for a moment.
const AGAIN: (u8, Duration) = (40, Duration::from_millis(250));
fn here(f: impl FnOnce(&Rc<Sites>)) { if let Some(s) = HERE.with(|h| h.borrow().upgrade()) { f(&s) } }
/// News of a page in the browser with the login, on the tools' thread.
pub fn heard(id: u64, turn: u64, news: News) { here(|s| s.news(id, turn, news)) }
/// Where it shows now, if it does.
struct Frame { window: HWND, now: Option<Placed> }
impl Drop for Frame {
    fn drop(&mut self) {
        unsafe {
            empty(self.window);
            let _ = DestroyWindow(self.window);
        }
    }
}
/// What is closed with a page: itself, or with it all that it had here.
trait Ends: 'static { fn end(self); }
impl Ends for ICoreWebView2Controller { fn end(self) { let _ = unsafe { self.Close() }; } }
impl Ends for Held { fn end(self) { if let State::Shown(c, _) = &self.state { let _ = unsafe { c.Close() }; } } }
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
    /// In this thread's window (`page::stage`), whose browser starts for the first that needs it. `say` goes to
    /// the page, on this thread. `signed` opens what belongs in the browser with the login.
    pub fn new(window: HWND, keys: Keys, signed: Box<dyn Opener>, seen: bool, say: impl Fn(String) + 'static) -> Rc<Sites> {
        let make = |frame: HWND, done: &ICoreWebView2CreateCoreWebView2ControllerCompletedHandler| {
            let done = done.clone();
            woke_web::page::browser(move |env| unsafe {
                if let Err(e) = env.CreateCoreWebView2Controller(frame, &done) { let _ = done.Invoke(e.code(), None); }
            });
            Ok(())
        };
        Sites::with(Box::new(make), window, keys, signed, seen, say)
    }
    fn with(make: Make, window: HWND, keys: Keys, signed: Box<dyn Opener>, seen: bool, say: impl Fn(String) + 'static) -> Rc<Sites> {
        let all = Rc::new(Sites { make, window, keys, say: Rc::new(say), all: RefCell::default(), signed, seen: Cell::new(seen), clock: Cell::new(0) });
        HERE.with(|h| *h.borrow_mut() = Rc::downgrade(&all));
        all
    }
    /// `Said::Site`, on the window's thread.
    pub fn hear(self: &Rc<Self>, site: Site) {
        let Site { id, ask, tool } = site;
        // In the middle of something for it, and Windows called back: after that.
        if self.is_busy(id) { return self.signed.later(Box::new(move || here(|s| s.hear(Site { id, ask, tool })))) }
        if let Ask::Open(url) = ask {
            let Ok(window) = frame(self.window) else { return self.lost(id) };
            let was = self.all.borrow_mut().insert(id, Held { state: State::Making(vec![]), frame: Frame { window, now: None }, tool, open: true, hid: Instant::now(), touched: Rc::default(), going: None, back: None });
            // One of that number that was still there takes its window down as it goes.
            drop(was);
            return self.put(id, url)
        }
        if ask == Ask::Shut {
            self.stand(id, None);
            let gone = self.all.borrow_mut().remove(&id);
            self.ticks();
            if let Some(Held { state: State::Making(later), .. }) = &gone { self.no_answer(id, later) }
            if gone.is_some() { self.no_keys(id) }
            // With the frame it stands in.
            if let Some(h) = gone && matches!(h.state, State::Shown(..)) { self.end(h) }
            return
        }
        // Between the two browsers, whichever way the page sends it.
        if let Ask::Go(url) = &ask && self.is_signed(id).is_some_and(|now| now != self.signed.home().has(url)) { return self.put(id, url.clone()) }
        if self.is_signed(id) == Some(true) {
            if let Ask::Place(p) = &ask { self.stand(id, p.clone()); }
            return self.tab(id, |t| t.ask(&*self.signed, ask, Instant::now()))
        }
        let shown = match self.all.borrow_mut().get_mut(&id).map(|h| &mut h.state) {
            Some(State::Away(url)) => Some(Err(url.clone())),
            None | Some(State::Signed(_) | State::Busy) => None,
            Some(State::Making(later)) => { later.push(ask); return }
            Some(State::Shown(c, v)) => Some(Ok((c.clone(), v.clone()))),
        };
        let Some(shown) = shown else { return self.no_answer(id, &[ask]) };
        match (shown, ask) {
            (Ok((c, v)), ask) => { let _ = self.act(id, &c, &v, ask); self.ticks() }
            (Err(url), Ask::Place(Some(p))) => {
                // `put` forgets where it was scrolled: this is the one address that belongs to it.
                let back = self.all.borrow().get(&id).and_then(|h| h.back);
                self.put(id, url);
                if let Some(h) = self.all.borrow_mut().get_mut(&id) { h.back = back }
                self.hear(Site { id, ask: Ask::Place(Some(p)), tool })
            }
            (Err(_), Ask::Go(url)) => self.put(id, url),
            // Where it was before that went with the page.
            (Err(url), Ask::Reload | Ask::Back | Ask::Forward) => self.put(id, url),
            // What a tool does to a page it does again when that is there anew.
            (Err(_), ask) => self.no_answer(id, &[ask]),
        }
    }
    /// The page loaded again or goes: its sites go too.
    pub fn clear(&self) {
        let all = self.all.take();
        self.ticks();
        for (id, h) in all {
            if let State::Shown(c, _) = &h.state { let _ = unsafe { c.Close() }; }
            if let Some(words) = sites::gone(id) { (self.say)(words) }
        }
        (self.keys.held)(false);
    }
    /// No tool is open: those out of sight sleep until the page wants something of them.
    pub fn rest(&self) {
        for (c, v) in self.shown() {
            let mut seen = BOOL(0);
            if unsafe { c.IsVisible(&mut seen) }.is_ok() && !seen.as_bool() { sleep(&v, |_| ()) }
        }
    }
    /// The page's window moved: menus of the sites follow.
    pub fn moved(&self) {
        for (c, _) in self.shown() { let _ = unsafe { c.NotifyParentWindowPositionChanged() }; }
        self.tabs(|t, _| t.moved());
    }
    /// Copies, so nothing is held while the browser is asked something: it may call back.
    fn shown(&self) -> Vec<(ICoreWebView2Controller, ICoreWebView2)> {
        self.all.borrow().values().filter_map(|h| if let State::Shown(c, v) = &h.state { Some((c.clone(), v.clone())) } else { None }).collect()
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
        if page.is_some() && t.page() != page { self.no_keys(id) }
        let mut left = Some(t);
        if let Some(h) = self.all.borrow_mut().get_mut(&id) { h.state = State::Signed(left.take().expect("just put there")) }
    }
    /// A page that goes with the keyboard on it says nothing of that.
    fn no_keys(&self, id: u64) {
        (self.keys.held)(false);
        if let Some(words) = sites::held(id, false) { (self.say)(words) }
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
        let later = if signed { vec![] } else {
            // Placed anew: the new page hasn't its size yet.
            self.stand(id, None);
            [Some(Ask::Go(url.clone())), at.clone().map(|p| Ask::Place(Some(p)))].into_iter().flatten().collect()
        };
        let was = self.all.borrow_mut().get_mut(&id).map(|h| {
            (h.hid, h.touched, h.going, h.back) = (Instant::now(), Rc::default(), None, None);
            std::mem::replace(&mut h.state, State::Making(later))
        });
        if let Some(State::Making(asks)) = &was { self.no_answer(id, asks) }
        if matches!(was, Some(State::Shown(..) | State::Signed(_))) { self.no_keys(id) }
        let was = if let Some(State::Shown(c, _)) = was { Some(c) } else { None };
        unsafe { empty(window) }
        if signed {
            self.stand(id, at.clone());
            let at_it = Where { id, turns: TURNS.fetch_add(1 << 20, Relaxed), frame: window.0 as isize, seen: self.seen.get(), open };
            let mut t = Tab::new(&*self.signed, at_it, &url, self.say.clone(), Instant::now());
            if at.is_some() { t.ask(&*self.signed, Ask::Place(at), Instant::now()) }
            if let Some(h) = self.all.borrow_mut().get_mut(&id) { h.state = State::Signed(t) }
        } else if self.make(id, window, 0).is_err() { self.lost(id) }
        if let Some(c) = was { self.end(c) }
        self.ticks();
    }
    /// Closes a page that nothing has any more. The last one leaves the browser for the next.
    fn end(&self, it: impl Ends) {
        let is_last = !self.all.borrow().values().any(|h| matches!(h.state, State::Making(_) | State::Shown(..)));
        if is_last { woke_web::page::keep(move || it.end()) } else { it.end() }
    }
    /// The clock runs only while something needs it.
    fn ticks(&self) {
        unsafe extern "system" fn tick(_: HWND, _: u32, _: usize, _: u32) { here(|s| { s.tabs(|t, _| { t.seen(&*s.signed, s.seen.get(), Instant::now()); t.tick(&*s.signed, Instant::now()) }); s.let_go() }) }
        let any = self.all.borrow().values().any(|h| matches!(h.state, State::Signed(_)) || matches!(h.state, State::Shown(..)) && h.frame.now.is_none());
        match (any, self.clock.get()) {
            (true, 0) => self.clock.set(unsafe { SetTimer(None, 0, 1000, Some(tick)) }),
            (false, n) if n != 0 => { let _ = unsafe { KillTimer(None, self.clock.replace(0)) }; }
            _ => {}
        }
    }

    /// Closes the pages that were out of sight for long enough. One with the login does so itself (`Tab`).
    fn let_go(&self) {
        let due: Vec<(u64, ICoreWebView2, bool)> = self.all.borrow_mut().iter_mut().filter_map(|(id, h)| {
            let State::Shown(_, v) = &h.state else { return None };
            if h.frame.now.is_some() || !sites::is_over(h.hid.elapsed(), h.open, h.touched.get()) { return None }
            // A page that hangs answers nothing.
            let late = h.going.is_some_and(|at| at.elapsed().as_secs() >= 5);
            (h.going.is_none() || late).then(|| { h.going.get_or_insert_with(Instant::now); (*id, v.clone(), late) })
        }).collect();
        for (id, v, late) in due {
            if late { self.away(id, None); continue }
            wake(&v);
            scrolled(&v, move |at| here(|s| s.away(id, at)));
        }
    }
    fn away(&self, id: u64, back: Option<[i32; 2]>) {
        let page = match self.all.borrow().get(&id) {
            // Looked at again meanwhile, or asked something: it stays.
            Some(Held { state: State::Shown(c, v), going: Some(_), .. }) => (c.clone(), v.clone()),
            _ => return,
        };
        let Ok(url) = text(|p| unsafe { page.1.Source(p) }) else { return };
        if let Some(h) = self.all.borrow_mut().get_mut(&id) { (h.state, h.back, h.going) = (State::Away(url), back, None) }
        self.end(page.0);
        self.ticks();
    }
    /// It ended by itself again and again: its place says that no page came, with a button to try once more.
    fn broke(&self, id: u64, page: usize) {
        let c = match self.all.borrow().get(&id) { Some(Held { state: State::Shown(c, v), .. }) if v.as_raw() as usize == page => c.clone(), _ => return };
        self.stand(id, None);
        self.no_keys(id);
        self.lost(id);
        self.end(c);
        self.ticks();
    }
    /// It can be read: back to where it was scrolled before it was let go of.
    fn ready(&self, id: u64) {
        let (v, to) = match self.all.borrow_mut().get_mut(&id) {
            Some(Held { state: State::Shown(_, v), back, .. }) => (v.clone(), back.take()),
            _ => return,
        };
        if let Some(to) = to.filter(|to| *to != [0, 0]) { scroll_to(&v, to) }
    }

    fn lost(&self, id: u64) {
        let gone = self.all.borrow_mut().remove(&id);
        if let Some(Held { state: State::Making(later), .. }) = &gone { self.no_answer(id, later) }
        drop(gone);
        (self.say)(sites::event(id, "did-fail-load", "", "", json!({ "errorCode": -2, "isMainFrame": true })));
        (self.say)(sites::event(id, "did-stop-loading", "", "", json!({})));
        if let Some(words) = sites::gone(id) { (self.say)(words) }
    }
    /// `turn`: so often the folder was still another run's.
    fn make(self: &Rc<Self>, id: u64, frame: HWND, turn: u8) -> Result<()> {
        crate::desk::changed();
        let this = Rc::downgrade(self);
        let done = CreateCoreWebView2ControllerCompletedHandler::create(Box::new(move |made, controller| {
            let Some(this) = this.upgrade() else { return Ok(()) };
            if turn < AGAIN.0 && made.as_ref().is_err_and(|e| e.code() == ERROR_INVALID_STATE.to_hresult()) && let Some(window) = woke_web::page::mouth() {
                woke_base::spawn("a site again", move || {
                    std::thread::sleep(AGAIN.1);
                    window.later(move || here(|s| s.make_again(id, turn + 1)))
                });
                return Ok(())
            }
            let filled = made.and_then(|()| controller.ok_or_else(|| E_POINTER.into())).and_then(|c| this.fill(id, c));
            // One that was sent to the other browser meanwhile isn't lost.
            let is_ours = this.all.borrow().get(&id).is_some_and(|h| !matches!(h.state, State::Signed(_) | State::Busy));
            if filled.is_err() && is_ours { this.lost(id) }
            Ok(())
        }));
        (self.make)(frame, &done)
    }
    fn make_again(self: &Rc<Self>, id: u64, turn: u8) {
        let frame = self.all.borrow().get(&id).filter(|h| matches!(h.state, State::Making(_))).map(|h| h.frame.window);
        if let Some(frame) = frame && self.make(id, frame, turn).is_err() { self.lost(id) }
    }
    fn fill(self: &Rc<Self>, id: u64, c: ICoreWebView2Controller) -> Result<()> {
        let v = unsafe { c.CoreWebView2()? };
        let page = v.as_raw() as usize;
        woke_web::page::joined(&v, move || here(|s| s.signed.later(Box::new(move || here(|s| s.broke(id, page))))))?;
        if let Some(once) = ONCE.with(|o| o.borrow_mut().take()) { once(&v) }
        let later = match self.all.borrow_mut().get_mut(&id).map(|h| &mut h.state) {
            Some(state @ State::Making(_)) => match std::mem::replace(state, State::Shown(c.clone(), v.clone())) { State::Making(later) => Some(later), _ => None },
            _ => None,
        };
        // Shut again before it was there, or sent to the other browser.
        let Some(later) = later else { self.end(c); return Ok(()) };
        unsafe {
            c.SetIsVisible(false)?;
            if woke_made_up::TEST { woke_web::no_files(&c, &v)? }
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
            let this = Rc::downgrade(self);
            let ready = move || if let Some(t) = this.upgrade() { t.ready(id) };
            dress(&c, &v, &self.keys, Ways { id, say: self.say.clone(), goes: Box::new(goes), arrived: Box::new(|_, _, _| ()), ready: Box::new(ready), told: Box::new(str::to_string) })?;
            // Any click gives it the keyboard.
            let touched = self.all.borrow().get(&id).map(|h| h.touched.clone());
            if let Some(touched) = touched {
                c.add_GotFocus(&FocusChangedEventHandler::create(Box::new(move |_, _| { touched.set(true); Ok(()) })), &mut 0)?;
            }
            if let Some(script) = sites::starts_with() {
                v.AddScriptToExecuteOnDocumentCreated(&HSTRING::from(script), &AddScriptToExecuteOnDocumentCreatedCompletedHandler::create(Box::new(|_, _| Ok(()))))?;
            }
        }
        for ask in later { self.act(id, &c, &v, ask)? }
        self.ticks();
        Ok(())
    }
    fn act(self: &Rc<Self>, id: u64, c: &ICoreWebView2Controller, v: &ICoreWebView2, ask: Ask) -> Result<()> {
        if ask != Ask::Place(None) { wake(v) }
        if let Some(h) = self.all.borrow_mut().get_mut(&id) {
            (h.hid, h.going) = (Instant::now(), None);
            if matches!(ask, Ask::Go(_)) { h.touched.set(false) }
        }
        unsafe {
            match ask {
                Ask::Go(url) => v.Navigate(&HSTRING::from(if url.is_empty() { "about:blank" } else { url.as_str() })),
                Ask::Reload => v.Reload(),
                Ask::Back => v.GoBack(),
                Ask::Forward => v.GoForward(),
                Ask::Place(None) => { self.stand(id, None); c.SetIsVisible(false) }
                Ask::Place(Some(p)) => {
                    let [_, _, w, h] = p.at;
                    let was = self.stand(id, Some(p));
                    if was.is_none_or(|[_, _, a, b]| (a, b) != (w, h)) { c.SetBounds(RECT { left: 0, top: 0, right: w, bottom: h })? }
                    c.NotifyParentWindowPositionChanged()?;
                    c.SetIsVisible(true)
                }
                Ask::Run { call, code } => run(id, call, v, &code, self.say.clone()).inspect_err(|_| self.no_answer(id, &[Ask::Run { call, code: String::new() }])),
                Ask::Open(_) | Ask::Shut | Ask::Keys(_) => Ok(()),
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
                    let place = || { let _ = SetWindowPos(window, None, x, y, w, h, SWP_NOZORDER | SWP_NOACTIVATE); };
                    // Not on screen: first its place, then its shape. Windows doesn't take a shape along then,
                    // and the page was cut off by as much as it moved. One that shows moves with its new
                    // holes, so that it never covers one.
                    if !IsWindowVisible(window).as_bool() { place() }
                    if p.cuts.is_empty() { SetWindowRgn(window, None, true); } else {
                        let shape = Area::of(Some(p), (x, y));
                        // The window owns it from here.
                        if SetWindowRgn(window, Some(shape.0), true) != 0 { std::mem::forget(shape) }
                    }
                    if was.is_none() { let _ = ShowWindow(window, SW_SHOWNA); } else { place() }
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
        // Seen until a page paints its own ground, and between two pages: white, it would flash in a dark window.
        let ground = COREWEBVIEW2_COLOR { A: 255, R: 0x0c, G: 0x0c, B: 0x10 };
        let _ = c.cast::<ICoreWebView2Controller2>().and_then(|c| c.SetDefaultBackgroundColor(ground));
        lock(v)?;
        let (id, say) = (ways.id, ways.say.clone());
        watch(v, ways)?;
        listen(id, c, v, keys, say)
    }
}
/// Escape, Ctrl + W, the overlay's key and the page's own work with the
/// keyboard on a site too, as today. And a site plays no sound before the
/// player clicked into it: the browser is told to let pages, for our own.
unsafe fn listen(id: u64, c: &ICoreWebView2Controller, v: &ICoreWebView2, keys: &Keys, say: Say) -> Result<()> {
    let mut token = 0;
    unsafe {
        let (ours, heard) = (keys.ours.clone(), say.clone());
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
            if !state.WasKeyDown.as_bool() { heard(sites::key(id, &name)) }
            Ok(())
        })), &mut token)?;
        let loud = v.cast::<ICoreWebView2_8>().ok();
        if let Some(l) = &loud { l.SetIsMuted(true)? }
        // The one that lost it may say so after the next has it.
        static HAS: AtomicU64 = AtomicU64::new(0);
        static COUNT: AtomicU64 = AtomicU64::new(0);
        let me = COUNT.fetch_add(1, SeqCst) + 1;
        let (held, tell) = (keys.held.clone(), say.clone());
        c.add_GotFocus(&FocusChangedEventHandler::create(Box::new(move |_, _| {
            if let Some(l) = &loud { l.SetIsMuted(false)? }
            HAS.store(me, SeqCst);
            held(true);
            if let Some(words) = sites::held(id, true) { tell(words) }
            Ok(())
        })), &mut token)?;
        let held = keys.held.clone();
        c.add_LostFocus(&FocusChangedEventHandler::create(Box::new(move |_, _| {
            if HAS.compare_exchange(me, 0, SeqCst, SeqCst).is_ok() { held(false) }
            if let Some(words) = sites::held(id, false) { say(words) }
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

/// Its frame, unseen, over the page: WebView2 puts a newer browser under the older ones.
fn frame(page: HWND) -> Result<HWND> {
    unsafe extern "system" fn plain(w: HWND, m: u32, a: WPARAM, b: LPARAM) -> LRESULT { unsafe { DefWindowProcW(w, m, a, b) } }
    static CLASS: std::sync::Once = std::sync::Once::new();
    unsafe {
        let module = GetModuleHandleW(None)?;
        let name = w!("woke-site");
        CLASS.call_once(|| {
            RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(plain), hInstance: module.into(), hbrBackground: clear(), lpszClassName: name, ..Default::default() });
        });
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

/// How far the page is scrolled; none when it doesn't say. With `scroll_to` the
/// only script of the app's own on a page with the login: two numbers.
pub fn scrolled(v: &ICoreWebView2, told: impl FnOnce(Option<[i32; 2]>) + 'static) {
    let told = Rc::new(Cell::new(Some(told)));
    let later = told.clone();
    let done = ExecuteScriptCompletedHandler::create(Box::new(move |ran, json| {
        if let Some(told) = later.take() { told(ran.ok().and_then(|()| sites::two(&json))) }
        Ok(())
    }));
    if unsafe { v.ExecuteScript(w!("[Math.round(scrollX), Math.round(scrollY)]"), &done) }.is_err() && let Some(told) = told.take() { told(None) }
}
/// Back there, as soon as the page is long enough; the player's own hand on it ends that.
pub fn scroll_to(v: &ICoreWebView2, [x, y]: [i32; 2]) {
    let code = format!("(() => {{ let n = 40; for (const e of ['wheel', 'pointerdown', 'keydown']) addEventListener(e, () => {{ n = 0 }}, {{ once: true, capture: true }}); const go = () => {{ if (n-- <= 0) return; scrollTo({x}, {y}); if (Math.abs(scrollY - {y}) > 2) setTimeout(go, 250) }}; go() }})()");
    let _ = unsafe { v.ExecuteScript(&HSTRING::from(code), &ExecuteScriptCompletedHandler::create(Box::new(|_, _| Ok(())))) };
}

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
        // Only then: taken in any case, the answer that comes later would reach nobody.
        if let Err(e) = asked && let Some(told) = told.take() { told(Err(e.message())) }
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
    let ways_say = tell.clone();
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
            // A page that came with "403" or "404" is there to be seen, as in Electron: a site's
            // check of the browser, its own word for what it hasn't. Only no answer is a failure.
            let mut status = 0;
            if let Ok(a) = a.cast::<ICoreWebView2NavigationCompletedEventArgs2>() { a.HttpStatusCode(&mut status)? }
            if ok.as_bool() || status >= 400 {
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
        if id >= sites::OURS {
            let tell = ways_say;
            v.add_HistoryChanged(&HistoryChangedEventHandler::create(Box::new(move |v, _| {
                let Some(v) = v else { return Ok(()) };
                let (mut back, mut forward) = (BOOL(0), BOOL(0));
                v.CanGoBack(&mut back)?;
                v.CanGoForward(&mut forward)?;
                if let Some(words) = sites::history(id, back.as_bool(), forward.as_bool()) { tell(words) }
                Ok(())
            })), &mut token)?;
        }
        v.add_DocumentTitleChanged(&DocumentTitleChangedEventHandler::create(Box::new(move |v, _| s_title(&say, v))), &mut token)
    }
}
fn s_title(say: &Rc<impl Fn(Option<ICoreWebView2>, &str, serde_json::Value) -> Result<()>>, v: Option<ICoreWebView2>) -> Result<()> { say(v, "page-title-updated", json!({})) }

#[cfg(test)]
mod tests {
    use super::*;

    /// What the site's page was told, by its frame.
    struct Made(Rc<RefCell<Vec<String>>>);
    struct Page(Rc<RefCell<Vec<String>>>);
    impl crate::signed::View for Page {
        fn go(&self, _: &str) {}
        fn reload(&self) {}
        fn place(&self, size: Option<(i32, i32)>) { self.0.borrow_mut().push(format!("{size:?}")) }
        fn run(&self, _: u64, _: &str) {}
        fn sleep(&self) {}
        fn scroll(&self, _: [i32; 2]) {}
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
                let all = Sites::with(Box::new(|_, _| Ok(())), page, keys, Box::new(Made(told.clone())), true, |_| ());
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
}
