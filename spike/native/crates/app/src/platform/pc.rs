//! The calls the game's own actions need.
use super::*;

pub(super) fn tap(vk: u16) -> [INPUT; 2] { [key(vk, true), key(vk, false)] }

/// The calls the game's own actions need. On this thread only.
pub(super) struct Windows { pub(super) start: Instant }
impl Pc for Windows {
    fn now(&self) -> Duration { self.start.elapsed() }
    fn front(&self) -> Front {
        let fg = unsafe { GetForegroundWindow() }.0 as isize;
        let (game, overlay, open, friend, asked) = with(|s| (s.game, s.overlay, s.open, s.friends.contains(&fg), s.asked_front));
        let down = |vk: VIRTUAL_KEY| unsafe { GetAsyncKeyState(vk.0 as i32) } < 0;
        // With the Windows key held, keys are Windows' own shortcuts.
        if down(VK_LWIN) || down(VK_RWIN) { return Front::Other }
        // Still open: on_foreground has yet to hear of it, or the overlay is about to come.
        if game != 0 && fg == game { return if open && !with(|s| s.kept) { Front::Coming } else { Front::Game } }
        if fg != 0 && (fg == overlay || friend) { return Front::Overlay }
        if fg == 0 && game != 0 && with(|s| s.game_active || s.kept) && asked.is_none_or(|t| t.elapsed() >= COMING) { return Front::Nobody }
        if game != 0 && (fg == 0 || asked.is_some_and(|t| t.elapsed() < COMING)) { Front::Coming } else { Front::Other }
    }
    fn game_to_front(&mut self) -> bool { if with(|s| s.open) { focus_game(); true } else { game_from_nobody() } }
    fn held(&self) -> Vec<u16> {
        [VK_LCONTROL, VK_RCONTROL, VK_LSHIFT, VK_RSHIFT, VK_LMENU, VK_RMENU].into_iter().filter(|k| unsafe { GetAsyncKeyState(k.0 as i32) } < 0).map(|k| k.0).collect()
    }
    fn send(&mut self, keys: &[Key]) -> bool {
        // Then all is looked at once more: who is in front, and that no Shift or Ctrl went down since.
        if escape_is_the_games() && (self.front() != Front::Game || self.held().iter().any(|vk| !keys.iter().any(|k| k.vk == *vk && !k.down))) { return false }
        // Its own Ctrl + F would be a hotkey of ours while those with Alt are taken without it.
        if !with(|s| s.alt_on.is_empty()) { with(|s| s.lifted.forget(End::Taken)); check_again() }
        woke_background::log::soon(); send_keys(&keys.iter().map(|k| key(k.vk, k.down)).collect::<Vec<_>>())
    }
    fn copy(&mut self, ctrl_held: bool, alt_held: bool) { copy_keys(ctrl_held, alt_held) }
    fn copied(&mut self, changed: Option<Duration>, item: bool, opens: bool) { copy_ends(changed, item, opens) }
    fn read(&mut self, whole: bool) -> Option<Kept> { timed("reading the clipboard", || clipboard::read(whole)) }
    fn write(&mut self, what: &Kept) -> bool { timed("writing the clipboard", || clipboard::write(what)) }
    fn seq(&self) -> u32 { unsafe { GetClipboardSequenceNumber() } }
    fn from_game(&self) -> bool {
        let Ok(owner) = (unsafe { GetClipboardOwner() }) else { return true };
        let game = with(|s| s.game);
        let of = process_of(owner);
        of == 0 || game != 0 && of == process_of(hwnd(game))
    }
}
