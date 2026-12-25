//! What is copied, read and put back. Another program that holds the clipboard costs a few ms at most,
//! and one that doesn't hand over what it copied `LIMIT`.
use crate::game_actions::Kept;
use std::cell::RefCell;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, TryRecvError, channel};
use std::time::Duration;
use woke_base::sync::lock;
use woke_desktop::answers::Deaf;
use windows::Win32::Foundation::*;
use windows::Win32::System::DataExchange::*;
use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock};

const CF_UNICODETEXT: u32 = 13;
/// A picture, then files. Windows makes the first from any other kind of picture.
const WHOLE: [u32; 2] = [17, 15];
fn open() -> bool {
    // Another program can hold it for a moment.
    for _ in 0..5 {
        if unsafe { OpenClipboard(None) }.is_ok() { OURS.store(true, SeqCst); return true }
        std::thread::sleep(Duration::from_millis(1));
    }
    false
}
fn shut() {
    OURS.store(false, SeqCst);
    unsafe { let _ = CloseClipboard(); }
}
/// For the log, when the game copied nothing or a line couldn't go out: another program has the clipboard open, and then
/// nobody else can write to it, the game neither. Its file name alone: a folder can have the player's name.
/// True: so it is.
pub fn say_holder() -> bool {
    // For longer than `LIMIT`: this app waits for the program that copied last.
    if OURS.load(SeqCst) { super::log("the clipboard is open in this app"); return true }
    // A moment's look at what was copied, as many programs take, is no hold.
    if open() { shut(); return false }
    let who = unsafe { GetOpenClipboardWindow() }.ok().map_or("a program that doesn't say".into(), |w| super::program_of(w).unwrap_or("a program Windows won't name".into()));
    super::log(format!("the clipboard is held open by {who}"));
    true
}
/// Its bytes, from an open clipboard.
fn part(format: u32) -> Option<Vec<u8>> {
    unsafe {
        if IsClipboardFormatAvailable(format).is_err() { return None }
        let g = HGLOBAL(GetClipboardData(format).ok()?.0);
        let p = GlobalLock(g) as *const u8;
        if p.is_null() { return None }
        let bytes = std::slice::from_raw_parts(p, GlobalSize(g)).to_vec();
        let _ = GlobalUnlock(g);
        Some(bytes)
    }
}
/// Done on a thread of its own. Windows can wait for the program that copied last: some only promise what
/// they copied, and make it when it's read. The keys wait no longer than this for one.
const LIMIT: Duration = Duration::from_millis(250);
/// The program that copied last has so many ms to answer before the clipboard is opened to read.
const ANSWERS: u32 = 50;
/// One that doesn't.
static DEAF: Mutex<Deaf> = Mutex::new(Deaf::new());
/// This app has the clipboard open.
static OURS: AtomicBool = AtomicBool::new(false);
/// `game`: its window.
enum Ask { Read { whole: bool, game: isize }, Write(Kept) }
enum Did { Read(Option<Kept>), Wrote(bool) }
/// `late`: it is still at one that nobody waits for any more.
struct Helper { ask: Sender<Ask>, did: Receiver<Did>, late: bool }
thread_local! { static HELPER: RefCell<Option<Helper>> = const { RefCell::new(None) }; }
fn helper() -> Option<Helper> {
    let ((ask, asked), (tell, did)) = (channel(), channel());
    let work = move || for a in asked {
        let done = match a { Ask::Read { whole, game } => Did::Read(read_now(whole, game)), Ask::Write(what) => Did::Wrote(write_now(&what)) };
        if tell.send(done).is_err() { break }
    };
    std::thread::Builder::new().name("clipboard".into()).stack_size(256 << 10).spawn(work).ok()?;
    Some(Helper { ask, did, late: false })
}
/// None: it takes too long, or the last one still does. What was asked then may still be done later.
fn within_limit(ask: Ask) -> Option<Did> {
    HELPER.with(|h| {
        let mut h = h.borrow_mut();
        if h.is_none() { *h = helper() }
        let it = h.as_mut()?;
        if it.late {
            match it.did.try_recv() { Ok(_) => it.late = false, Err(TryRecvError::Empty) => return None, Err(TryRecvError::Disconnected) => { *h = None; return None } }
        }
        if it.ask.send(ask).is_err() { *h = None; return None }
        match it.did.recv_timeout(LIMIT) {
            Ok(d) => return Some(d),
            Err(RecvTimeoutError::Timeout) => { it.late = true; super::log("the clipboard takes long: the program that copied last doesn't answer") }
            Err(RecvTimeoutError::Disconnected) => *h = None,
        }
        None
    })
}
/// None: another program holds it, or doesn't hand over what it copied. `whole`: a picture or files too,
/// when there's no text.
pub fn read(whole: bool) -> Option<Kept> { if let Some(Did::Read(k)) = within_limit(Ask::Read { whole, game: super::with(|s| s.game) }) { k } else { None } }
pub fn write(what: &Kept) -> bool { matches!(within_limit(Ask::Write(what.clone())), Some(Did::Wrote(true))) }

/// Whether what the program that copied last may only have promised can be asked for. With the clipboard
/// open and that program hung, nobody could copy, the game neither. The game and this app never promise.
fn owner_answers(owner: HWND, game: isize) -> bool {
    owner.0 as isize == game || super::process_of(owner) == std::process::id() || super::overlay_window::answers(owner, ANSWERS)
}
fn read_now(whole: bool, game: isize) -> Option<Kept> {
    if let Ok(owner) = unsafe { GetClipboardOwner() } && !owner_answers(owner, game) {
        super::log("what was copied last can't be kept: its program doesn't answer");
        // Given up after a few tries, so that a chat key works beside it.
        return lock(&DEAF).silent(owner.0 as isize, super::since_start()).then_some(Kept::Nothing)
    }
    lock(&DEAF).answered();
    if !open() { return None }
    let text = part(CF_UNICODETEXT).map(|b| {
        let w: Vec<u16> = b.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).take_while(|c| *c != 0).collect();
        String::from_utf16_lossy(&w)
    });
    let out = match text {
        Some(t) if !t.is_empty() => Kept::Text(t),
        _ if whole => WHOLE.into_iter().find_map(|f| part(f).map(|b| Kept::Data(f, b))).unwrap_or(Kept::Nothing),
        _ => Kept::Nothing,
    };
    shut();
    Some(out)
}
fn write_now(what: &Kept) -> bool {
    let (format, bytes) = match what {
        Kept::Nothing => (CF_UNICODETEXT, vec![0; 2]),
        Kept::Text(t) => (CF_UNICODETEXT, t.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect()),
        Kept::Data(f, b) => (*f, b.clone()),
    };
    if !open() { return false }
    unsafe {
        let mut done = false;
        if EmptyClipboard().is_ok() && let Ok(g) = GlobalAlloc(GMEM_MOVEABLE, bytes.len().max(1)) {
            let p = GlobalLock(g) as *mut u8;
            if !p.is_null() {
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), p, bytes.len());
                let _ = GlobalUnlock(g);
                // Windows owns it from here, but only if it took it.
                done = SetClipboardData(format, Some(HANDLE(g.0))).is_ok();
            }
            if !done { let _ = GlobalFree(Some(g)); }
        }
        shut();
        done
    }
}
