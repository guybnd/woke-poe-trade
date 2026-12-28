//! What becomes of the keys the player holds as a hotkey is pressed, and which keys the app presses itself to copy an item.
//!
//! Only the answers are here, with no Windows, so a fault is a list of keys in a test below. The keys themselves are sent
//! by `pressed`, `copy_keys` and `alt_keys` in `crates/app/src/platform/` (hotkeys.rs, copying.rs, kept_keys.rs). What happens to them during the copy is
//! `lifted.rs`. The same in both games.

/// Which keys of a hotkey the app lets go of as it is pressed, the last one first, so that the game and what is typed next
/// don't see them held. `keeps`: the hotkey is one whose Ctrl, Shift and Alt stay down. `copies`: it copies an item, whose
/// Alt goes up for the copy itself and is watched from then on. `copy_has_ctrl`: the Ctrl that is down is that of a copy
/// under way.
pub fn lets_go<'a>(keys: &[&'a str], keeps: bool, copies: bool, copy_has_ctrl: bool) -> Vec<&'a str> {
    let stays = |k: &str| match k {
        "Ctrl" => keeps || copies && copy_has_ctrl,
        "Alt" => keeps || copies,
        "Shift" => keeps,
        _ => false,
    };
    keys.iter().rev().copied().filter(|k| !stays(k)).collect()
}

/// What is held as an item is to be copied. A quick player has let go by then, so the hotkey's text isn't enough.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Before {
    /// The hotkey has a Ctrl that stays down, and the player still holds it.
    pub ctrl: bool,
    /// The hotkey has an Alt.
    pub alt: bool,
    pub left_alt: bool,
    pub right_alt: bool,
    /// The Alt is up already, for the copy before.
    pub alt_is_up: bool,
    /// The Ctrl that is down is that of the copy before.
    pub copy_has_ctrl: bool,
}
/// What the app does for its Ctrl + C.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Copying {
    /// The player's Alt goes up first.
    pub lift: bool,
    /// Ctrl isn't down yet, and is pressed.
    pub press: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key { LeftAlt, Ctrl, C }

impl Copying {
    pub fn of(b: Before) -> Copying {
        // Right Alt isn't lifted: that copy just fails, as in today's app.
        Copying { lift: b.alt && !b.alt_is_up && b.left_alt && !b.right_alt, press: !b.copy_has_ctrl && !b.ctrl }
    }
    /// The keys in their order, true for down. `stays`: our Ctrl stays down until the item is here, as the game may look at
    /// the keys only a while after they were sent.
    pub fn keys(self, stays: bool) -> Vec<(Key, bool)> {
        let all = [(self.lift, Key::LeftAlt, false), (self.press, Key::Ctrl, true), (true, Key::C, true), (true, Key::C, false), (self.press && !stays, Key::Ctrl, false)];
        all.into_iter().filter(|k| k.0).map(|k| (k.1, k.2)).collect()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mods { pub ctrl: bool, pub shift: bool, pub alt: bool }
/// A hotkey as [`without_alt`] needs it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Hotkey {
    pub mods: Mods,
    /// Its key is the C.
    pub c: bool,
    /// The one just pressed.
    pub last: bool,
    /// Its Ctrl, Shift and Alt stay down.
    pub keeps: bool,
}
/// A hotkey to take without its Alt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Taken {
    /// Its place in the list.
    pub i: usize,
    pub mods: Mods,
    /// Its Ctrl is the copy's, not the player's.
    pub our_ctrl: bool,
}
/// The hotkeys with an Alt, for as long as the player holds one that is up for a copy: Windows hears them without it. The
/// one just pressed comes first, as Windows gives a key to the first that asks. `copy_has_ctrl`: the copy's Ctrl is down.
pub fn without_alt(keys: &[Hotkey], copy_has_ctrl: bool) -> Vec<Taken> {
    let (last, others): (Vec<_>, Vec<_>) = keys.iter().enumerate().filter(|k| k.1.mods.alt).partition(|k| k.1.last);
    last.into_iter().chain(others).flat_map(|(i, k)| {
        // Of one that doesn't keep them its Shift and Ctrl are up too.
        let mods = if k.last && !k.keeps { Mods::default() } else { Mods { alt: false, ..k.mods } };
        // With ours down the player holds none, so one with a Ctrl of its own can't be meant.
        let plain = (!(copy_has_ctrl && mods.ctrl)).then_some(Taken { i, mods, our_ctrl: false });
        let ours = (copy_has_ctrl && !mods.ctrl).then_some(Taken { i, mods: Mods { ctrl: true, ..mods }, our_ctrl: true });
        // Our own Ctrl + C would set that one off.
        [plain, ours].into_iter().flatten().filter(|t| !(k.c && t.mods.ctrl))
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hotkey_lets_go_of_its_keys_but_those_a_copy_needs() {
        assert_eq!(lets_go(&["Ctrl", "Shift", "F5"], false, false, false), ["F5", "Shift", "Ctrl"]);
        assert_eq!(lets_go(&["Ctrl", "D"], true, true, false), ["D"], "the check's Ctrl stays down");
        assert_eq!(lets_go(&["Alt", "I"], false, true, false), ["I"], "the copy itself lifts the Alt");
        assert_eq!(lets_go(&["Ctrl", "Alt", "I"], false, true, false), ["I", "Ctrl"]);
        assert_eq!(lets_go(&["Ctrl", "Alt", "I"], false, true, true), ["I"], "a copy under way still needs its Ctrl");
        assert_eq!(lets_go(&["Ctrl", "Alt", "I"], false, false, true), ["I", "Alt", "Ctrl"]);
    }

    fn sent(b: Before, stays: bool) -> String {
        let name = |k| match k { Key::LeftAlt => "Alt", Key::Ctrl => "Ctrl", Key::C => "C" };
        Copying::of(b).keys(stays).iter().map(|k| format!("{}{}", if k.1 { "+" } else { "-" }, name(k.0))).collect::<Vec<_>>().join(" ")
    }
    #[test]
    fn a_copy_presses_only_what_isnt_down_and_lifts_only_a_left_alt() {
        let none = Before::default();
        assert_eq!(sent(none, true), "+Ctrl +C -C", "our Ctrl waits for the item");
        assert_eq!(sent(none, false), "+Ctrl +C -C -Ctrl", "nobody would let go of it later");
        assert_eq!(sent(Before { ctrl: true, ..none }, true), "+C -C", "the player holds the check's Ctrl");
        let alt = Before { alt: true, left_alt: true, ..none };
        assert_eq!(sent(alt, true), "-Alt +Ctrl +C -C");
        assert_eq!(sent(Before { left_alt: false, ..alt }, true), "+Ctrl +C -C", "a quick player has let go of it");
        assert_eq!(sent(Before { right_alt: true, ..alt }, true), "+Ctrl +C -C");
        assert_eq!(sent(Before { alt_is_up: true, copy_has_ctrl: true, ..alt }, true), "+C -C", "during the copy before");
        assert_eq!(sent(Before { left_alt: true, ..none }, true), "+Ctrl +C -C", "an Alt that isn't the hotkey's");
    }

    #[test]
    fn hotkeys_with_an_alt_work_while_it_is_up() {
        let of = |s: &str, last, keeps| { let has = |k| s.contains(k); Hotkey { mods: Mods { ctrl: has("Ctrl"), shift: has("Shift"), alt: has("Alt") }, c: s.ends_with("+ C"), last, keeps } };
        let said = |keys: &[Hotkey], ctrl| without_alt(keys, ctrl).iter().map(|t| format!("{}{}{}{}", t.i, if t.mods.ctrl { " Ctrl" } else { "" }, if t.mods.shift { " Shift" } else { "" }, if t.our_ctrl { " ours" } else { "" })).collect::<Vec<_>>().join(", ");
        let keys = [of("Ctrl + D", false, true), of("Alt + F", false, true), of("Shift + Alt + Q", true, true)];
        assert_eq!(said(&keys, false), "2 Shift, 1", "the one just pressed first, and none without an Alt");
        assert_eq!(said(&keys, true), "2 Shift, 2 Ctrl Shift ours, 1, 1 Ctrl ours", "with the copy's Ctrl down too");
        assert_eq!(said(&[of("Ctrl + Alt + W", true, false)], false), "0", "its Ctrl went up with the press");
        assert_eq!(said(&[of("Ctrl + Alt + W", false, true)], false), "0 Ctrl");
        assert_eq!(said(&[of("Ctrl + Alt + W", false, true)], true), "", "the player holds no Ctrl of their own");
        assert_eq!(said(&[of("Alt + C", false, true)], true), "0", "our own Ctrl + C would set it off");
        assert_eq!(said(&[of("Ctrl + Alt + C", false, true)], false), "");
    }
}
