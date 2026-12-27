//! A page of the app's own, shown over the game: its files and requests are
//! answered here, inside the browser window, so no port is opened on the PC.
//! Its line to the app (a WebSocket in today's app) goes over the browser's
//! own message channel.
use super::Event;
use super::window::{by, take_answers, tell, text, view_of, window_of, with_env};
use std::cell::RefCell;
use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use woke_base::wakes;
use webview2_com::{CapturePreviewCompletedHandler, AddScriptToExecuteOnDocumentCreatedCompletedHandler, WebMessageReceivedEventHandler, WebResourceRequestedEventHandler};
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::{CombineRgn, CreateRectRgn, DeleteObject, HRGN, RGN_DIFF, RGN_OR, SetWindowRgn};
use windows::Win32::System::Com::{ISequentialStream, IStream, STREAM_SEEK_SET};
use windows::Win32::UI::Shell::SHCreateMemStream;
use windows::core::{HSTRING, Interface, Result};

/// A name no real site can have.
pub const SITE: &str = "https://woke.invalid";

pub struct Ask { pub method: String, /** With its query, "/config". */ pub path: String, /** Those of `HEADERS` it has. */ pub headers: Vec<(String, String)>, pub body: Vec<u8> }
/// The ones the app reads; the rest are the browser's own.
const HEADERS: [&str; 4] = ["accept", "content-type", "x-requested-with", "x-woke-trade"];
pub struct Answer { pub status: u16, /** "name: value" lines. */ pub headers: Vec<String>, pub body: Vec<u8> }
impl Answer {
    pub fn new(status: u16, kind: &str, body: Vec<u8>) -> Answer { Answer { status, headers: vec![format!("Content-Type: {kind}")], body } }
}

/// What the page's requests are answered by, away from the window's thread.
/// It may take its time.
pub type Desk = Arc<dyn Fn(Ask) -> Answer + Send + Sync>;

type Waiting = (ICoreWebView2WebResourceRequestedEventArgs, ICoreWebView2Deferral);
thread_local! {
    static WAITING: RefCell<(u64, HashMap<u64, Waiting>)> = RefCell::default();
}

/// Its files are many and quick, its calls to other sites few and slow: each
/// kind has threads of its own.
fn clerks(desk: Desk, done: impl Fn(u64, Answer) + Clone + Send + 'static) -> impl Fn(u64, Ask) {
    let lane = |count: usize| -> Sender<(u64, Ask)> {
        let (tx, rx) = channel::<(u64, Ask)>();
        let rx = Arc::new(Mutex::new(rx));
        for _ in 0..count {
            let (rx, desk, done) = (rx.clone(), desk.clone(), done.clone());
            woke_base::spawn("page files", move || loop {
                let next = rx.lock().unwrap_or_else(|e| e.into_inner()).recv();
                let Ok((id, ask)) = next else { return };
                // One bad answer would hang its request for good, and cost the clerk.
                let got = catch_unwind(AssertUnwindSafe(|| desk(ask)));
                done(id, got.unwrap_or_else(|_| Answer { status: 500, headers: vec![], body: vec![] }));
            });
        }
        tx
    };
    let (files, calls) = (lane(4), lane(6));
    move |id, ask| { let _ = if ask.path.starts_with("/proxy/") { &calls } else { &files }.send((id, ask)); }
}

unsafe fn read_all(from: IStream) -> Vec<u8> {
    let (mut out, mut part) = (vec![], [0u8; 16 * 1024]);
    let from: ISequentialStream = from.into();
    loop {
        let mut got = 0;
        let ok = unsafe { from.Read(part.as_mut_ptr().cast(), part.len() as u32, Some(&mut got)) };
        if ok.is_err() || got == 0 { return out }
        out.extend_from_slice(&part[..got as usize]);
    }
}

/// Answers the site's own address and nothing else, and lets the page talk.
pub unsafe fn serve(view: &ICoreWebView2, desk: Desk, script: &str, done: impl Fn(u64, Answer) + Clone + Send + 'static) -> Result<()> {
    let mut token = 0;
    unsafe {
        by("SetIsWebMessageEnabled", view.Settings()?.SetIsWebMessageEnabled(true))?;
        // Today's page takes itself for the overlay by this.
        let s: ICoreWebView2Settings2 = view.Settings()?.cast()?;
        let agent = by("UserAgent", text(|p| s.UserAgent(p)))?;
        by("SetUserAgent", s.SetUserAgent(&HSTRING::from(format!("{agent} Electron"))))?;
        let give = clerks(desk, done);
        by("AddWebResourceRequestedFilter", view.AddWebResourceRequestedFilter(&HSTRING::from(format!("{SITE}/*")), COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL))?;
        let asked = WebResourceRequestedEventHandler::create(Box::new(move |_, args| {
            let Some(args) = args else { return Ok(()) };
            let req = args.Request()?;
            let uri = text(|p| req.Uri(p))?;
            let Some(path) = uri.strip_prefix(SITE) else { return Ok(()) };
            if wakes::on() { wakes::count(&format!("the page asks for {}", path.split('?').next().unwrap_or("").replace([',', ' '], "_"))) }
            let given = req.Headers()?;
            let headers = HEADERS.iter().filter_map(|name| {
                let name_ = HSTRING::from(*name);
                let mut has = Default::default();
                given.Contains(&name_, &mut has).ok()?;
                has.as_bool().then(|| text(|p| given.GetHeader(&name_, p)).ok()).flatten().map(|v| (name.to_string(), v))
            }).collect();
            let ask = Ask { method: text(|p| req.Method(p))?, path: path.into(), headers, body: req.Content().map(|c| read_all(c)).unwrap_or_default() };
            let later = args.GetDeferral()?;
            let id = WAITING.with(|w| {
                let (last, all) = &mut *w.borrow_mut();
                *last += 1;
                all.insert(*last, (args, later));
                *last
            });
            give(id, ask);
            Ok(())
        }));
        by("add_WebResourceRequested", view.add_WebResourceRequested(&asked, &mut token))?;
        let said = WebMessageReceivedEventHandler::create(Box::new(|_, args| {
            let Some(args) = args else { return Ok(()) };
            // Another page could sit in a frame: only our own is heard.
            if !text(|p| args.Source(p))?.starts_with(&format!("{SITE}/")) { return Ok(()) }
            let words = text(|p| args.TryGetWebMessageAsString(p))?;
            count("from the page", &words);
            tell(Event::Said(words));
            Ok(())
        }));
        by("add_WebMessageReceived", view.add_WebMessageReceived(&said, &mut token))?;
        // Edge takes no empty one.
        if script.is_empty() { return Ok(()) }
        let added = AddScriptToExecuteOnDocumentCreatedCompletedHandler::create(Box::new(|_, _| Ok(())));
        by("AddScriptToExecuteOnDocumentCreated", view.AddScriptToExecuteOnDocumentCreated(&HSTRING::from(script), &added))
    }
}

/// The answers that are in, handed to the page on its own thread.
pub fn hand_over() {
    for (id, a) in take_answers() {
        let Some((args, later)) = WAITING.with(|w| w.borrow_mut().1.remove(&id)) else { continue };
        let given = with_env(|env| unsafe {
            let answer = env.CreateWebResourceResponse(&super::body::stream(a.body), a.status as i32, &HSTRING::from(if a.status < 400 { "OK" } else { "Failed" }), &HSTRING::from(a.headers.join("\r\n")))?;
            args.SetResponse(&answer)
        });
        let done = given.and_then(|()| unsafe { later.Complete() });
        if let Err(e) = done { tell(Event::Uneasy(format!("an answer didn't reach the page: {e}"))) }
    }
}
/// The window, for other sites shown in it. On its thread.
pub fn stage() -> Option<HWND> { window_of() }
/// Its browser, for one of those: at once, or when it is there. It starts for the first that asks.
pub fn browser(what: impl FnOnce(&ICoreWebView2Environment) + 'static) { super::window::on_engine(Box::new(what)) }
/// One of those is there. In a window with no page of its own the browser is known by them. `over`: it keeps ending by itself.
pub fn joined(view: &ICoreWebView2, over: impl Fn() + 'static) -> Result<()> { super::window::joined(view, over) }
/// The last of those goes, by `close`: the browser stays for the next.
pub fn keep(close: impl FnOnce() + 'static) { super::window::keep(close) }
/// For another thread's words to it.
pub fn mouth() -> Option<super::Mouth> { super::window::mouth_of() }
/// For `WOKE_WAKES`: what kind of message it was, never what it says.
fn count(way: &str, words: &str) {
    if !wakes::on() { return }
    let word = |s: &str| s.chars().take_while(|c| c.is_ascii_alphanumeric() || "-_:>".contains(*c)).take(60).collect::<String>();
    // Only a message's own name: a player's could stand further in.
    let name = words.strip_prefix("{\"name\":\"").map_or("something else".into(), word);
    let op = words.split_once("\"op\":\"").filter(|_| name.ends_with("woke-request")).map(|o| format!(" {}", word(o.1))).unwrap_or_default();
    wakes::count(&format!("{way}: {name}{op}"));
}
pub fn say(words: &str) {
    count("to the page", words);
    if let Some(v) = view_of() { unsafe { let _ = v.PostWebMessageAsString(&HSTRING::from(words)); } }
}
#[derive(Clone, Default)]
struct Region {
    spots: Option<Vec<[i32; 4]>>, under: Vec<[i32; 4]>, /** Lies in front with the keyboard here too. */ over: Vec<[i32; 4]>, active: bool, unseen: bool,
    /// The page's own tools aren't to be seen, only what stands in `own`.
    away: bool,
    /// Sites in windows drawn elsewhere, each less what lies over it.
    own: Vec<([i32; 4], Vec<[i32; 4]>)>,
    /// One of those has the keyboard: the page's tools stay under the windows as before.
    own_keys: bool,
}
thread_local! {
    static REGION: RefCell<Region> = RefCell::default();
    static FOLLOW: RefCell<Option<std::rc::Rc<dyn Fn()>>> = const { RefCell::new(None) };
}
/// Told each time the window has moved: a browser window in it hears that from
/// nobody else, and opens its menus where it was.
pub fn follow(f: Option<std::rc::Rc<dyn Fn()>>) { drop(FOLLOW.with(|w| w.replace(f))) }
pub fn moved() { if let Some(f) = FOLLOW.with(|f| f.borrow().clone()) { f() } }
/// Where the window is at all: the rest of it isn't drawn, and clicks there go
/// to what is behind. None is the whole of it.
pub fn spots(list: Option<&[[i32; 4]]>) {
    REGION.with(|r| r.borrow_mut().spots = list.map(Into::into));
    cut();
}
pub fn under(front: Vec<[i32; 4]>) {
    REGION.with(|r| r.borrow_mut().under = front);
    cut();
}
pub fn under_always(over: Vec<[i32; 4]>) {
    REGION.with(|r| r.borrow_mut().over = over);
    cut();
}
pub fn active(on: bool) {
    REGION.with(|r| r.borrow_mut().active = on);
    // Only with something to lie under does it change anything.
    if REGION.with(|r| !r.borrow().under.is_empty()) { cut() }
}
/// Sites in windows of the overlay's own: there this window shows too, whatever
/// the page says. `away`: and nowhere else.
pub fn own(list: Vec<([i32; 4], Vec<[i32; 4]>)>, away: bool) {
    REGION.with(|r| { let mut r = r.borrow_mut(); (r.own, r.away) = (list, away) });
    cut();
}
/// For the log, of the first of them: how it stands, over which window. Nothing if that is as it was last told.
pub fn told(overlay: isize) -> Option<String> {
    thread_local!(static LAST: RefCell<String> = RefCell::default());
    let window = window_of()?;
    let (at, cuts, unseen) = REGION.with(|r| { let r = r.borrow(); r.own.first().map(|(at, cuts)| (*at, cuts.len(), r.unseen)) })?;
    let line = format!("{} parts lie over it{}, {}", cuts, if unseen { ", the page's own tools rest" } else { "" }, super::above::told(window.0 as isize, overlay, at));
    (LAST.with(|l| l.replace(line.clone())) != line).then_some(line)
}
pub fn own_keys(on: bool) {
    if REGION.with(|r| std::mem::replace(&mut r.borrow_mut().own_keys, on)) != on { cut() }
}
/// Unseen, the page draws as ever and nothing of it is on screen.
pub fn unseen(on: bool, forget: bool) {
    REGION.with(|r| {
        let mut r = r.borrow_mut();
        r.unseen = on;
        if forget { r.spots = Some(vec![]) }
    });
    cut();
}
fn cut() {
    let Some(window) = window_of() else { return };
    let Region { spots, under, over: always, active, unseen, away, own, own_keys } = REGION.with(|r| r.borrow().clone());
    let spots = if unseen || away { Some(vec![]) } else { spots };
    unsafe {
        // Held: the whole of it, while something on it is dragged.
        let Some(list) = spots else { SetWindowRgn(window, None, false); return };
        let all = CreateRectRgn(0, 0, 0, 0);
        let onto = |to: HRGN, [x, y, w, h]: [i32; 4], how| {
            let one = CreateRectRgn(x, y, x + w, y + h);
            CombineRgn(Some(to), Some(to), Some(one), how);
            let _ = DeleteObject(one.into());
        };
        let mix = |spot, how| onto(all, spot, how);
        for spot in list { mix(spot, RGN_OR) }
        if !active || own_keys { for front in under { mix(front, RGN_DIFF) } }
        for front in always { mix(front, RGN_DIFF) }
        for (at, over) in own {
            let one = CreateRectRgn(0, 0, 0, 0);
            onto(one, at, RGN_OR);
            for o in over { onto(one, o, RGN_DIFF) }
            CombineRgn(Some(all), Some(all), Some(one), RGN_OR);
            let _ = DeleteObject(one.into());
        }
        // The window owns it from here.
        if SetWindowRgn(window, Some(all), false) == 0 { let _ = DeleteObject(all.into()); }
    }
}
pub fn picture(file: std::path::PathBuf) {
    let Some(v) = view_of() else { return };
    unsafe {
        let Some(into) = SHCreateMemStream(None) else { return };
        let from = into.clone();
        let done = CapturePreviewCompletedHandler::create(Box::new(move |_| {
            from.Seek(0, STREAM_SEEK_SET, None)?;
            let _ = std::fs::write(&file, read_all(from.clone()));
            Ok(())
        }));
        let _ = v.CapturePreview(COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG, &into, &done);
    }
}
/// Lets go of what the page still waited for.
pub fn drop_all() { drop(WAITING.with(|w| std::mem::take(&mut w.borrow_mut().1))) }
