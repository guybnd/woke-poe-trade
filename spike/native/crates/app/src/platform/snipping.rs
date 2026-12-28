//! The overlay stays for a picture of the screen: the rules are crates/desktop's, snip.rs.
use super::*;

/// A key of the player's, with the game or the overlay in front.
pub(super) fn snip_key(vk: u16, down: bool) {
    let (held, now) = (snip::held(), ticks());
    if with(|s| s.snip_keys.told(vk, down, held, now) && (s.game_active || s.open)) { snip_coming() }
}
fn snip_coming() {
    let (now, front) = (ticks(), snip::in_front());
    with(|s| { s.snip.arm(now); s.snip.front(now, &front) });
    snip_later();
}
/// Another window is in front. True: nothing changes for now, as a snipping
/// tool took the keyboard and the overlay is to be in its picture.
pub(super) fn snipping(game: bool, overlay: bool, was_game: bool, was_overlay: bool) -> bool {
    // The tool can be there before the S is let go, and its press may not have been told.
    if !game && !overlay && (was_game || was_overlay) && with(|s| !s.snip.watches()) && snip::is_held() { snip_coming() }
    let (watches, waits) = with(|s| (s.snip.watches(), s.snip.waits()));
    if !watches { return false }
    if game || overlay {
        if waits || game && !was_game {
            with(|s| s.snip.back());
            snip_later();
            // Else it's done with the change that follows.
            if waits && game && (was_game || with(|s| s.kept)) { register() }
        }
        return false
    }
    let (now, front) = (ticks(), snip::in_front());
    let stays = with(|s| { s.snip.front(now, &front); (was_game || was_overlay) && s.snip.stays(now) });
    if stays && !waits { unregister(); log(format!("a screen snip: the overlay stays, {front:?} is in front")) }
    snip_later();
    stays
}
fn snip_later() {
    let (old, next) = with(|s| (std::mem::take(&mut s.snip_timer), s.snip.next()));
    if old != 0 { let _ = unsafe { KillTimer(None, old) }; }
    if let Some(at) = next {
        let t = unsafe { SetTimer(None, TIMER_SNIP, at.saturating_sub(ticks()).max(10) as u32, None) };
        with(|s| s.snip_timer = t);
    }
}
pub(super) fn snip_tick() {
    // Over: what changed meanwhile happens now.
    if with(|s| s.snip.tick(ticks())) {
        log("the screen snip is over");
        on_foreground();
        // Back in the game with no word of it: that is no change, and the hold had let go of the hotkeys.
        let fg = unsafe { GetForegroundWindow() }.0 as isize;
        if with(|s| (s.game_active || s.kept) && s.registered == 0 && (fg == 0 || fg == s.game)) { register() }
    }
    snip_later();
}
