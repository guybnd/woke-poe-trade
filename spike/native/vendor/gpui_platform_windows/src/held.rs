//! Keys a thread's own record has as down that nobody holds. (Ours: see `vendor/keys-let-go.patch`.)
//!
//! Every thread with windows has a record of the keys (`GetKeyState`), brought up to date by the
//! keys it hears. Shift + Space shuts the overlay at the press, so the game hears both let go.
//! Windows mostly tells the overlay's thread later. When it doesn't, Shift stays down in that
//! record: the next Escape comes as Shift + Escape, which shuts nothing, and the next press of
//! Space comes as one still held.
//!
//! No Windows call in here, so that `crates/ui/tests/held.rs` can prove it anywhere.

/// Which keys `record` (as `GetKeyboardState` gives it) has as down that `down`, the keyboard
/// itself, says are up. With any, the whole record is put right: writing it is the last word on
/// every key in it, also on one held now that the thread hasn't been told of yet. Caps Lock's
/// light and its like stay as they are.
/// `waits`: keys are still on their way to the thread, so the record is only behind, and right
/// for the key it is at. Asked last: a key let go while this looks is on its way by then. The
/// keyboard is looked at once, before that: one pressed after it isn't written as down, or its own
/// press would come as one still held, and do nothing.
pub fn let_go(record: &mut [u8; 256], waits: impl FnOnce() -> bool, down: impl Fn(u8) -> bool) -> Vec<u8> {
    const DOWN: u8 = 0x80;
    // The first six are the mouse's buttons, which come and go with its own messages.
    let keys = 7..=255u8;
    let now: Vec<bool> = (0..=255u8).map(|k| keys.contains(&k) && down(k)).collect();
    let stale: Vec<u8> = keys
        .clone()
        .filter(|k| record[*k as usize] & DOWN != 0 && !now[*k as usize])
        .collect();
    if stale.is_empty() || waits() {
        return vec![];
    }
    for k in keys {
        let of = &mut record[k as usize];
        *of = *of & !DOWN | if now[k as usize] { DOWN } else { 0 };
    }
    stale
}
