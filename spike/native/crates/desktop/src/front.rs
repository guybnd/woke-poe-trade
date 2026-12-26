//! Whether the app still has right who is in front. Windows tells it with an
//! event for each change, but one can come before the window it names is really
//! in front, with none after it: the hotkeys then stay off with the game there.

/// Who Windows says is in front.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Front { Game, /** The overlay, or a window that belongs to it. */ Ours, Other, Nobody }

/// What the app goes by.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Seen {
    /// The game is in front, so the hotkeys are on.
    pub game: bool,
    pub open: bool,
    /// The overlay is open, but Windows left the game in front.
    pub kept: bool,
    /// The overlay has the keyboard for a box on the dock.
    pub typing: bool,
}

/// Whether a change was missed. Nobody in front is no change: the last one has it still.
pub fn missed(front: Front, seen: Seen) -> bool {
    match front {
        Front::Game => !seen.game && !seen.kept,
        Front::Ours => !seen.open && !seen.typing,
        Front::Other => seen.game || seen.open || seen.typing,
        Front::Nobody => false,
    }
}

/// The same after the keys of a screen snip. `waits`: the overlay stays for its picture, and who comes to the front says for
/// how long. Nobody in front is no news here either: the tool may be on its way.
pub fn counts_in_a_snip(front: Front, seen: Seen, waits: bool) -> bool { front != Front::Nobody && (waits || missed(front, seen)) }

/// A hotkey another program has, tried in vain `tries` times: after how many looks (4 or 5 a second) to try once more. Soon
/// at first, as most give it back in a moment, then twice a minute, as some never do.
pub fn next_try(tries: usize) -> u32 { [1, 2, 4, 9, 18].get(tries.saturating_sub(1)).copied().unwrap_or(136) }

/// An event names the game as in front. True: that's nothing new, the overlay stays open
/// over it. `kept`: Windows refused the overlay the front, so the game never lost it, and
/// says so with one more event. `asked`: the game was asked to the front since the overlay
/// opened, by its key, Escape or a line on its way there: that shuts it.
pub fn told_again(kept: bool, asked: bool) -> bool { kept && !asked }

/// Escape while the overlay lies over the game without the keyboard: the app's own hotkey then, as the game would open
/// its menu. Of no use to anybody else, so it is given back the moment that's over.
#[derive(Debug, Default)]
pub struct Escape { kept: bool, held: bool }
impl Escape {
    /// The overlay is open and Windows refused it the front, or no longer.
    pub fn kept(&mut self, on: bool) { self.kept = on }
    /// It came. True: the overlay shuts.
    pub fn pressed(&mut self) -> bool { self.held |= self.kept; self.kept }
    /// The press that shut the overlay is still under way.
    pub fn is_held(&self) -> bool { self.held }
    /// The player let go of it, or has left the game.
    pub fn let_go(&mut self) { self.held = false }
    /// The app is to have it. Also while the press that shut the overlay is held: Windows repeats it, for the game else.
    pub fn wants(&self) -> bool { self.kept || self.held }
}

/// The check's key pressed once more, with Ctrl held all along. As the check opens the app lets go of that Ctrl, for
/// plain clicks there, and its hotkeys are off: the D would be a plain one, a skill of the game's.
#[derive(Debug, Default)]
pub struct Again { lifted: bool, opens: bool, kept: bool, game: bool, leaves: bool }
impl Again {
    /// The app let go of a Ctrl the player holds.
    pub fn lifted(&mut self) { self.lifted = true }
    /// The player let go of it, or pressed it anew.
    pub fn ctrl(&mut self) { self.lifted = false }
    pub fn is_lifted(&self) -> bool { self.lifted }
    /// The overlay is on its way to the front, for this key or another.
    pub fn opens(&mut self, on: bool) { self.opens = on }
    /// It lies over the game without the keyboard: the key checks once more there.
    pub fn kept(&mut self, on: bool) { self.kept = on }
    /// The game is in front, the check shut and that Ctrl held still: the key is for the next item.
    pub fn game(&mut self, on: bool) { self.game = on }
    /// The overlay is on its way out, and the game about to have the keyboard.
    pub fn leaves(&mut self, on: bool) { self.leaves = on }
    /// Where Ctrl may be let go unheard. Not for the moment without a front that every opening has.
    pub fn unheard(&mut self) { if !self.opens && !self.leaves { self.lifted = false } }
    /// The key alone is the app's, and the key with what is held beside it, where the hotkeys are off.
    /// `taken`: the player has that key alone for something else of the app's, whose hotkey it is once those are on.
    pub fn wants(&self, taken: bool) -> (bool, bool) {
        (self.lifted && (self.opens || !taken && (self.kept || self.game || self.leaves)), self.opens)
    }
}

/// The last one in front that isn't the overlay.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Last { Game, /** Its window. The desktop is one too. */ Program(isize), #[default] Nobody }
/// Where the player goes back to as the overlay shuts: opened over the game that's the game, and opened from the menu by
/// the clock it's the program used before.
#[derive(Debug, Default)]
pub struct Before { last: Last, back: Last }
impl Before {
    /// This one came to the front, and is neither the overlay nor beside it nor one that [`passes_by`].
    pub fn front(&mut self, who: Last) { self.last = who }
    /// `played`: the game was in front till now, or the overlay lay over it already.
    pub fn opens(&mut self, played: bool) { self.back = if played { Last::Game } else { self.last } }
    pub fn back(&self) -> Last { self.back }
}
/// Windows' own that are in front for a moment only: the taskbar, on the way to an icon by the clock, the box of hidden
/// icons, the start menu, the switcher of Alt + Tab. And the window of our own icon there. By the window's class.
pub fn passes_by(class: &str) -> bool {
    ["Shell_TrayWnd", "Shell_SecondaryTrayWnd", "NotifyIconOverflowWindow", "TopLevelWindowForOverflowXamlIsland", "Windows.UI.Core.CoreWindow",
        "XamlExplorerHostIslandWindow", "Xaml_WindowedPopupClass", "MultitaskingViewFrame", "TaskSwitcherWnd", "ForegroundStaging", "#32768", "woke-tray"].contains(&class)
}

/// A window with a title the app looks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Named { pub title: String, /** One of the game's own programs has it. */ pub real: bool }

/// The player went to `new`: whether that's the game from now on. A program of the
/// game's comes before any other window of its name (a folder called "Path of Exile").
/// Else the newest one with the same title. With both games open the app stays with
/// the one it has, as today's does.
pub fn follows(old: Option<&Named>, new: &Named) -> bool {
    old.is_none_or(|old| if new.real == old.real { new.title == old.title } else { new.real })
}
/// Found by its title alone. One not in front has to be the game itself, unless the
/// title is the player's own (a game streamed from elsewhere).
pub fn is_one(w: &Named, in_front: bool) -> bool { w.real || in_front || !["Path of Exile", "Path of Exile 2"].contains(&w.title.as_str()) }

/// The mouse on a pinned price check: once it has rested there its clicks and its wheel are
/// the check's. The game keeps the keyboard, so a flask still works with the mouse there.
#[derive(Default)]
pub struct Rest { n: u64, on: bool, over: bool }
impl Rest {
    /// The mouse came or went. Some: say so once the moment is over.
    pub fn mouse(&mut self, on: bool) -> Option<u64> { (self.n, self.on, self.over) = (self.n + 1, on, false); on.then_some(self.n) }
    /// The moment is over: whether the mouse rests there now.
    pub fn rested(&mut self, asked: u64) -> bool { self.over |= self.on && self.n == asked; self.over }
    pub fn takes(&self) -> bool { self.over }
}

/// The overlay's key while a website has the keyboard. One that types something (Shift + Space) is told by no
/// browser, so Windows is asked for it. The window of the sites is what counts: which of two sites has the
/// keyboard is told by each on its own, the one that lost it maybe last, and a press between the two would be nobody's.
#[derive(Default)]
pub struct SiteKey {
    /// The window for sites, and the overlay's key.
    sites: (isize, String),
    /// Another window's site has the keyboard, by its own word: with this key.
    held: Option<String>,
    on: Option<String>,
}
impl SiteKey {
    pub fn sites(&mut self, window: isize, key: String) { self.sites = (window, key) }
    pub fn held(&mut self, key: Option<String>) { self.held = key }
    /// What Windows is asked for from here on, if that is new. `front`: the window in front, 0 for none. `ours`:
    /// it lies beside the overlay, which is open. With the game or the overlay in front it's off: those have their own.
    pub fn turn(&mut self, front: isize, ours: bool) -> Option<Option<String>> {
        let to = if !ours { None } else if front == self.sites.0 { Some(&self.sites.1) } else { self.held.as_ref() }.filter(|k| !k.is_empty()).cloned();
        if to == self.on { return None }
        self.on = to.clone();
        Some(to)
    }
    /// Windows didn't give it: it's asked for again the next time.
    pub fn refused(&mut self) { self.on = None }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_overlay_goes_back_to_where_it_was_opened() {
        let mut b = Before::default();
        b.opens(false);
        assert_eq!(b.back(), Last::Nobody, "started just now, nothing seen yet");
        b.front(Last::Program(7));
        b.opens(false);
        assert_eq!(b.back(), Last::Program(7));
        // From the game to the menu by the clock.
        b.front(Last::Game);
        assert_eq!(b.back(), Last::Program(7), "that opening is as it was");
        b.opens(false);
        assert_eq!(b.back(), Last::Game);
        // Opened again while the game is slow to take the front: however long that is.
        b.opens(false);
        assert_eq!(b.back(), Last::Game);
        // A change nobody told of: what the app knows of the game counts.
        b.front(Last::Program(7));
        b.opens(true);
        assert_eq!(b.back(), Last::Game);
    }
    #[test]
    fn the_way_to_the_menu_by_the_clock_is_no_program() {
        assert!(passes_by("Shell_TrayWnd") && passes_by("TopLevelWindowForOverflowXamlIsland") && passes_by("Windows.UI.Core.CoreWindow"));
        assert!(!passes_by("Chrome_WidgetWin_1") && !passes_by("CabinetWClass") && !passes_by("ApplicationFrameWindow"));
        assert!(!passes_by("Progman") && !passes_by("WorkerW"), "back to the desktop, not to what was used before it");
    }
    #[test]
    fn a_pinned_check_has_the_mouse_only_while_it_rests_there() {
        let mut r = Rest::default();
        let came = r.mouse(true).unwrap();
        assert!(!r.takes(), "one passing by clicks in the game");
        assert_eq!(r.mouse(false), None);
        let again = r.mouse(true).unwrap();
        assert!(!r.rested(came), "coming back counts anew");
        assert!(r.rested(again) && r.takes());
        r.mouse(false);
        assert!(!r.takes() && !r.rested(again), "gone, clicks are the game's at once");
    }
    #[test]
    fn a_second_d_with_ctrl_held_is_never_the_games() {
        let mut a = Again::default();
        assert_eq!(a.wants(false), (false, false), "played: D is the game's");
        a.lifted();
        assert_eq!(a.wants(false), (false, false));
        a.opens(true);
        assert_eq!(a.wants(false), (true, true));
        // Refused the front: the hotkeys are on, and Ctrl is up for Windows.
        a.opens(false);
        a.kept(true);
        assert_eq!(a.wants(false), (true, false));
        assert!(a.is_lifted(), "nor a letter for the overlay");
        a.ctrl();
        assert_eq!((a.wants(false), a.is_lifted()), ((false, false), false), "let go: D is the game's again");
        // A quick tap: nothing was lifted.
        a.kept(false);
        a.opens(true);
        assert_eq!(a.wants(false), (false, true));
    }
    #[test]
    fn with_ctrl_held_all_along_d_checks_the_next_item_and_let_go_it_is_the_games() {
        let mut a = Again::default();
        a.game(true);
        assert_eq!(a.wants(false), (false, false), "played: D is the game's");
        a.lifted();
        assert_eq!(a.wants(false), (true, false));
        assert_eq!(a.wants(true), (false, false), "a hotkey of its own");
        a.game(false);
        assert_eq!(a.wants(false), (false, false), "another program's, or the overlay's to type");
        a.leaves(true);
        a.unheard();
        assert_eq!(a.wants(false), (true, false), "between the overlay and the game");
        a.leaves(false);
        a.game(true);
        a.unheard();
        assert_eq!(a.wants(false), (false, false), "let go where nobody hears it");
        a.lifted();
        a.opens(true);
        a.unheard();
        assert_eq!(a.wants(true), (true, true), "on its way to the front nobody has it for a moment");
    }
    #[test]
    fn escape_is_the_apps_only_over_the_game_without_the_keyboard() {
        let mut e = Escape::default();
        assert!(!e.wants() && !e.pressed(), "the game's");
        e.kept(true);
        assert!(e.wants() && e.pressed());
        // Shut now, and the key still down.
        e.kept(false);
        assert!(e.wants() && !e.pressed(), "a repeat isn't the game's, and does nothing");
        e.let_go();
        assert!(!e.wants());
        // It went another way: clicked, shut by its key, or the player left.
        e.kept(true);
        e.let_go();
        assert!(e.wants(), "the end of an Escape from before");
        e.kept(false);
        assert!(!e.wants());
    }
    #[test]
    fn an_overlay_windows_refused_stays_until_the_player_goes_back() {
        assert!(told_again(true, false), "the refusal's own event shuts the overlay it just left open");
        assert!(!told_again(true, true), "its key shuts it");
        assert!(!told_again(false, false), "a click on the game shuts an overlay that had the front");
    }
    const SHUT: Seen = Seen { game: false, open: false, kept: false, typing: false };
    const PLAYING: Seen = Seen { game: true, ..SHUT };
    const OPEN: Seen = Seen { open: true, ..SHUT };

    /// What `on_foreground` makes of an event, in short.
    fn told(front: Front, seen: Seen) -> Seen {
        match front { Front::Game => PLAYING, Front::Ours => OPEN, Front::Other => SHUT, Front::Nobody => seen }
    }

    #[test]
    fn the_same_game_again_is_seen_whatever_the_order() {
        // It closed with a tool open. The new window's only event came with nobody in front yet.
        let seen = told(Front::Nobody, SHUT);
        assert_eq!(seen, SHUT);
        assert!(missed(Front::Game, seen), "the hotkeys stay dead");
        let seen = told(Front::Game, seen);
        assert!(seen.game && !missed(Front::Game, seen));
        // Its event came while the last program was still in front.
        assert!(missed(Front::Game, told(Front::Other, SHUT)));
    }

    #[test]
    fn the_games_own_window_is_the_one_in_both_games() {
        for title in ["Path of Exile", "Path of Exile 2"] {
            let (game, folder) = (Named { title: title.into(), real: true }, Named { title: title.into(), real: false });
            assert!(is_one(&game, false) && !is_one(&folder, false) && is_one(&folder, true));
            assert!(follows(None, &folder) && follows(Some(&folder), &game) && !follows(Some(&game), &folder));
            // Started twice.
            assert!(follows(Some(&game), &game.clone()));
        }
        let of = |title: &str, real| Named { title: title.into(), real };
        assert!(!follows(Some(&of("Path of Exile", true)), &of("Path of Exile 2", true)) && !follows(Some(&of("Path of Exile 2", true)), &of("Path of Exile", true)));
        assert!(is_one(&of("Path of Exile on GeForce NOW", false), false));
    }

    #[test]
    fn nothing_is_done_twice() {
        for (front, seen) in [(Front::Game, PLAYING), (Front::Ours, OPEN), (Front::Ours, Seen { typing: true, ..SHUT }), (Front::Other, SHUT),
            // Windows refused the overlay the front: it stays open over the game.
            (Front::Game, Seen { kept: true, ..OPEN }),
            // The hotkeys stay on, the way back from there.
            (Front::Nobody, PLAYING), (Front::Nobody, OPEN), (Front::Nobody, SHUT)] { assert!(!missed(front, seen), "{front:?} {seen:?}") }
    }

    #[test]
    fn any_other_missed_change_is_seen() {
        for (front, seen) in [(Front::Other, PLAYING), (Front::Other, OPEN), (Front::Other, Seen { typing: true, ..SHUT }), (Front::Ours, PLAYING), (Front::Game, OPEN)] { assert!(missed(front, seen), "{front:?} {seen:?}") }
    }

    const GAME: isize = 1;
    const OVERLAY: isize = 2;
    const SITES: isize = 3;
    const PAGE: isize = 4;
    fn turn(k: &mut SiteKey, front: isize) -> Option<Option<String>> { k.turn(front, front == SITES || front == PAGE) }
    fn on(k: &str) -> Option<Option<String>> { Some(Some(k.into())) }

    #[test]
    fn the_overlays_key_stays_on_between_two_sites() {
        let mut k = SiteKey::default();
        k.sites(SITES, "Shift + Space".into());
        assert_eq!(turn(&mut k, OVERLAY), None);
        assert_eq!(turn(&mut k, SITES), on("Shift + Space"), "from the click on, before a site says a word");
        for held in [Some("Shift + Space"), Some("Shift + Space"), None] {
            // The second site has the keyboard, and only then the first says that it lost it.
            k.held(held.map(Into::into));
            assert_eq!(turn(&mut k, SITES), None, "{held:?}");
        }
        assert_eq!(turn(&mut k, OVERLAY), Some(None), "back to ours, which hears it itself");
        assert_eq!(turn(&mut k, SITES), on("Shift + Space"));
        assert_eq!(turn(&mut k, GAME), Some(None), "let go before the game's own hotkeys take it");
        assert_eq!(turn(&mut k, 9), None, "another program keeps its keys");
        assert_eq!(turn(&mut k, SITES), on("Shift + Space"));
        k.refused();
        assert_eq!(turn(&mut k, SITES), on("Shift + Space"), "asked for once more");
    }
    #[test]
    fn another_window_has_it_by_its_sites_word() {
        let mut k = SiteKey::default();
        k.sites(SITES, "F5".into());
        assert_eq!(turn(&mut k, PAGE), None, "a page of ours hears its keys itself");
        k.held(Some("F5".into()));
        assert_eq!(turn(&mut k, PAGE), on("F5"));
        assert_eq!(turn(&mut k, SITES), None, "the same key: not let go for a moment");
        k.sites(SITES, "Alt + Q".into());
        assert_eq!(turn(&mut k, SITES), on("Alt + Q"), "another was picked");
        k.sites(SITES, String::new());
        assert_eq!(turn(&mut k, SITES), Some(None));
        k.held(None);
        assert_eq!(turn(&mut k, PAGE), None);
    }

    #[test]
    fn a_snip_hears_of_everybody_but_nobody() {
        let game = Seen { game: true, ..Seen::default() };
        for waits in [false, true] { assert!(!counts_in_a_snip(Front::Nobody, game, waits)) }
        assert!(counts_in_a_snip(Front::Other, game, false));
        assert!(!counts_in_a_snip(Front::Game, game, false));
        // The game was in front all along for the app, whose hotkeys the wait had let go of.
        assert!(counts_in_a_snip(Front::Game, game, true));
    }
    #[test]
    fn a_taken_hotkey_is_tried_soon_and_then_rarely() {
        let of: Vec<u32> = (1..9).map(next_try).collect();
        assert_eq!(of, [1, 2, 4, 9, 18, 136, 136, 136]);
        // None at all would never come: 0 stands for that.
        assert!((0..1000).all(|n| next_try(n) > 0));
    }
}
