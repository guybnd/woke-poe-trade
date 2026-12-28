//! The overlay's own key, however fast it is pressed: the rules are crates/desktop's, quick.rs.
use super::*;

/// The game was asked to the front that often, and this thread has yet to do it. Or it is at it: [`TakenIn`].
pub(super) static GOING: AtomicU32 = AtomicU32::new(0);
/// The key is still held since it last did something.
pub(super) static OWN_HELD: AtomicBool = AtomicBool::new(false);
/// The overlay is on its way out, and Windows has yet to give the game the front: nobody has it.
pub(super) static LEAVING: AtomicBool = AtomicBool::new(false);
/// The same on its way in.
pub(super) static COMES: AtomicBool = AtomicBool::new(false);
pub(super) fn nobody_yet_over() { LEAVING.store(false, Ordering::SeqCst); COMES.store(false, Ordering::SeqCst) }
/// How many presses of it counted, and how many of those were to open, for examples/acts.rs.
pub static OWN_COUNT: AtomicU32 = AtomicU32::new(0);
pub static OWN_OPENS: AtomicU32 = AtomicU32::new(0);
/// For the overlay's thread, which has just heard its key: this thread has to say what it means. It may
/// be held, or the overlay is on its way out, so that this press is to open it again.
/// `active`: as far as that thread knows the overlay is open. It may have shut it a moment ago, by an Escape just before.
pub fn own_key_waits(active: bool) -> bool {
    OWN_HELD.load(Ordering::SeqCst) || LEAVING.load(Ordering::SeqCst) || GOING.load(Ordering::SeqCst) > 0 || !(active && IS_OPEN.load(Ordering::SeqCst)) && !TYPING.load(Ordering::SeqCst)
}
/// For as long as this thread takes in who is in front: [`LEAVING`] is over by then, and [`IS_OPEN`] says so only at the
/// end. The overlay's key right after Escape was taken for one that shuts it there, and got lost.
pub(super) struct TakenIn;
impl TakenIn { pub(super) fn new() -> TakenIn { GOING.fetch_add(1, Ordering::SeqCst); TakenIn } }
impl Drop for TakenIn { fn drop(&mut self) { GOING.fetch_sub(1, Ordering::SeqCst); } }
/// For examples/acts.rs: that takes so many ms longer.
pub static SLOW_FRONT: AtomicU32 = AtomicU32::new(0);
/// The same: the overlay's thread is busy for so many ms as the overlay opens, and Windows is asked for the front a quarter
/// of that later.
pub static BUSY_OPENING: AtomicU32 = AtomicU32::new(0);
/// It does then. `repeats`: it came as one still held.
pub fn own_key(repeats: bool) { send(Cmd::OwnKey { repeats }) }
/// The overlay's thread does what it means by itself.
pub fn own_key_took() { send(Cmd::OwnKeyTook) }

impl State {
    /// Which of the hotkeys it is.
    pub(super) fn own_place(&self) -> Option<usize> { self.hotkeys.iter().position(|h| matches!(h.action, Action::ToggleOverlay)) }
}
/// The same for a hotkey, once what the keyboard told before it is taken in.
pub(super) fn own_hotkey_acts(repeats: bool, at: u32) -> bool {
    // Told by the keyboard as well, and done by that already: see `own_key_told`.
    let done = OWN_DONE.load(Ordering::SeqCst);
    if done != 0 && at.abs_diff(done) <= 16 { return false }
    with(|s| s.own_key.hotkey(at));
    own_acts(repeats, at)
}
pub(super) fn own_acts(repeats: bool, at: u32) -> bool {
    let (acts, held) = with(|s| (s.own_key.acts(repeats, at), s.own_key.held()));
    OWN_HELD.store(held, Ordering::SeqCst);
    if acts { OWN_COUNT.fetch_add(1, Ordering::SeqCst); }
    acts
}
/// A key of the player's went down or up.
pub(super) fn own_key_told(vk: u16, down: bool, at: u32, actions: &mut GameActions) {
    with(|s| s.beside.told(vk, down));
    if let Some((held, _)) = with(|s| s.own_place().and_then(|i| parse_keys(&s.hotkeys[i].shortcut))).filter(|k| k.1 == vk as u32) {
        OWN_HELD.store(with(|s| { s.own_key.told(down, at); s.own_key.held() }), Ordering::SeqCst);
        // No hotkey any more, and Windows gives it to nobody: the overlay has the front, and its thread is at a picture.
        if down && known().unaware(at) && own_beside(held) && own_acts(false, at) {
            log("the overlay's own key before the overlay's thread had the keyboard: it shuts");
            OWN_DONE_KEY.store(vk as u32, Ordering::SeqCst);
            OWN_DONE.store(at, Ordering::SeqCst);
            own_key_pressed(at);
        }
    }
    if vk != VK_ESCAPE.0 { return }
    if !down {
        if with(|s| s.escape.is_held()) { log("Escape is let go, by the keyboard's word: the next is the game's") }
        with(|s| s.escape.let_go());
        return escape_as_kept()
    }
    // The game got it too: nothing can be done about that.
    let since = with(|s| { s.escape_at = Some(at); quick::escape_after(s.check_at, at) });
    // 0 or less: by the two times it would have been the earlier one, and the check opened.
    if let Some(ms) = since {
        if actions.escaped() { log(format!("Escape after an item's key, during its copy: nothing opens for it, {ms} ms by Windows' clock")) }
        // So that a check that opens in spite of an Escape, with no line at all, means that Windows never told of that key.
        else if ms <= 3000 { log(format!("Escape {ms} ms after an item's key, with no copy under way")) }
    }
    use meaning::Escape;
    let means = meaning::escape(&known(), &mut lock(&OPENING), at);
    if matches!(means, Escape::CheckStaysShut | Escape::OwnStaysShut) { not_opened(false) }
    match means {
        Escape::NotOurs => return,
        Escape::CheckStaysShut => return log("Escape right after the check's key, before the overlay was in front: it stays shut"),
        Escape::CheckShuts => log("Escape right after the check's key, before the overlay was in front: it shuts"),
        Escape::OwnStaysShut | Escape::OwnShuts => log("Escape right after the overlay's key, before the overlay was in front: it shuts"),
        Escape::ShutsUnaware => {
            log("Escape before the overlay's thread had the keyboard: it shuts");
            ESCAPE_DONE.store(at, Ordering::SeqCst);
        }
    }
    focus_game_now();
}
/// What [`meaning`] goes by.
fn known() -> meaning::Known {
    let (leaving, knows) = (LEAVING.load(Ordering::SeqCst), KNOWS_AT.load(Ordering::SeqCst));
    with(|s| meaning::Known { open: s.open, kept: s.kept, leaving, own_opens: s.own_opens, check_at: s.check_at, check_front: s.check_front, own_front: s.own_front, knows })
}
/// With just what belongs beside the overlay's own key: Space alone is typed.
fn own_beside(m: HOT_KEY_MODIFIERS) -> bool {
    let down = |k: VIRTUAL_KEY| unsafe { GetAsyncKeyState(k.0 as i32) } < 0;
    let wants = quick::Beside { shift: m.contains(MOD_SHIFT), ctrl: m.contains(MOD_CONTROL), alt: m.contains(MOD_ALT) };
    let now = quick::Beside { shift: down(VK_SHIFT), ctrl: down(VK_CONTROL), alt: down(VK_MENU) };
    !down(VK_LWIN) && !down(VK_RWIN) && with(|s| s.beside).just(wants, now)
}
/// The overlay's key was pressed, and what comes after it says that the overlay is to stay shut. False: none is on its way.
pub(super) fn own_opening_ends() -> bool {
    if !with(|s| s.own_opens && !s.open) || !lock(&OPENING).end() { return false }
    not_opened(false);
    true
}
/// Said once or twice a hold: its repeats come closer than this, but for the first one.
pub(super) fn own_ignored(repeats: bool, at: u32) {
    static SAID: Mutex<Option<Instant>> = Mutex::new(None);
    if lock(&SAID).replace(Instant::now()).is_some_and(|t| t.elapsed() <= Duration::from_millis(300)) { return }
    log(format!("the overlay's own key came as one still held, so it does nothing: {}, {}", if repeats { "it came as a repeat" } else { "it came as a new one" }, with(|s| s.own_key.words(at))))
}
pub(super) fn own_key_pressed(at: u32) {
    with(|s| s.check_at = None);
    stop_track();
    let known = meaning::Known { leaving: LEAVING.swap(false, Ordering::SeqCst), ..known() };
    let means = meaning::own_key(&known, &mut lock(&OPENING));
    // Shut already, but for Windows' word on it.
    if known.leaving && with(|s| std::mem::take(&mut s.open)) {
        IS_OPEN.store(false, Ordering::SeqCst);
        emit(Event::Focus { game: true, overlay: false });
    }
    match means {
        meaning::Own::Shuts => focus_game_now(),
        meaning::Own::StaysShut => { not_opened(false); log("the overlay's own key again, before the overlay was there: it stays shut") }
        meaning::Own::Opens => own_key_opens(at),
    }
}
fn own_key_opens(at: u32) {
    if open_overlay(true).is_some() {
        OWN_OPENS.fetch_add(1, Ordering::SeqCst);
        with(|s| (s.own_opens, s.own_asked) = (true, Some(at)));
    }
    else if with(|s| s.overlay == 0) { log("the overlay's own key does nothing: the overlay isn't made yet") }
}
/// So that no press falls between the two: the key is ours before the game has the front.
pub(super) fn register_own() {
    if with(|s| s.registered > 0 || s.own_registered) { return }
    // The same key, while a site has the keyboard.
    unsafe { let _ = UnregisterHotKey(None, SITE_ID); }
    with(|s| s.site_key.refused());
    let Some((i, (m, vk))) = with(|s| s.own_place().map(|i| (i, s.hotkeys[i].shortcut.clone()))).and_then(|(i, k)| Some((i, parse_keys(&k)?))) else { return };
    let on = unsafe { RegisterHotKey(None, FIRST_ID + i as i32, m, vk) }.is_ok();
    with(|s| s.own_registered = on);
}
/// All the others go, and it stays till the overlay has the front.
pub(super) fn unregister_others() {
    watcher::keys_in(0);
    let (n, own) = with(|s| (std::mem::take(&mut s.registered), s.own_place()));
    for i in (0..n).filter(|i| Some(*i) != own) { unsafe { let _ = UnregisterHotKey(None, FIRST_ID + i as i32); } }
    with(|s| s.own_registered |= n > 0 && own.is_some());
}
