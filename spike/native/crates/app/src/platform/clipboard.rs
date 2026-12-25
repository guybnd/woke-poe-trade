//! What is copied, read and put back. Another program that holds the clipboard costs a few ms at most,
//! and one that hangs 50 (the game 250). One that answers but takes long to make what it had copied is waited for.
use crate::game_actions::Kept;
use std::time::Duration;
use windows::Win32::Foundation::*;
use windows::Win32::System::DataExchange::*;
use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock};

const CF_UNICODETEXT: u32 = 13;
/// A picture, then files. Windows makes the first from any other kind of picture.
const WHOLE: [u32; 2] = [17, 15];
fn open() -> bool {
    // Another program can hold it for a moment.
    for _ in 0..5 {
        if unsafe { OpenClipboard(None) }.is_ok() { return true }
        std::thread::sleep(Duration::from_millis(1));
    }
    false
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
/// Whether the program that copied last answers. Windows can wait for it: some only promise what they
/// copied and make it when it's `read`, and one whose text makes way is told so. The game and this app
/// never promise. The game draws slowly at times, so it gets longer.
fn owner_answers(read: bool) -> bool {
    let Ok(owner) = (unsafe { GetClipboardOwner() }) else { return true };
    let game = owner.0 as isize == super::with(|s| s.game);
    if read && (game || super::process_of(owner) == std::process::id()) { return true }
    super::overlay_window::answers(owner, if game { 250 } else { 50 })
}
/// None: another program holds it, or hangs with it. `whole`: a picture or files too, when there's no text.
pub fn read(whole: bool) -> Option<Kept> {
    if !owner_answers(true) || !open() { return None }
    let text = part(CF_UNICODETEXT).map(|b| {
        let w: Vec<u16> = b.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).take_while(|c| *c != 0).collect();
        String::from_utf16_lossy(&w)
    });
    let out = match text {
        Some(t) if !t.is_empty() => Kept::Text(t),
        _ if whole => WHOLE.into_iter().find_map(|f| part(f).map(|b| Kept::Data(f, b))).unwrap_or(Kept::Nothing),
        _ => Kept::Nothing,
    };
    unsafe { let _ = CloseClipboard(); }
    Some(out)
}
pub fn write(what: &Kept) -> bool {
    let (format, bytes) = match what {
        Kept::Nothing => (CF_UNICODETEXT, vec![0; 2]),
        Kept::Text(t) => (CF_UNICODETEXT, t.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect()),
        Kept::Data(f, b) => (*f, b.clone()),
    };
    if !owner_answers(false) || !open() { return false }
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
        let _ = CloseClipboard();
        done
    }
}
