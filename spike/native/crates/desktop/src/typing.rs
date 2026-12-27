//! Which keys "Log keys" may name. What a player types must not be readable in
//! the log, wherever they type it: a letter, digit, sign or space is only "a key".
//! It's named with Ctrl or Alt held, since that types nothing, and as one of the
//! player's own hotkeys.
use std::collections::HashMap;

const SHIFT: u16 = 0x10;
const CTRL: u16 = 0x11;
const ALT: u16 = 0x12;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mods { pub ctrl: bool, pub shift: bool, pub alt: bool }

/// Keys that never type. All others may, those not known here too.
fn types(vk: u16) -> bool {
    // Mouse buttons; Backspace, Tab, Clear, Enter; Shift to Caps Lock; Esc; Page Up to Delete but Space;
    // the Windows keys and Sleep; F keys; Num and Scroll Lock; left and right modifiers; browser and media keys;
    // and what stands for no key at all.
    !matches!(vk, 0x01..=0x09 | 0x0C | 0x0D | SHIFT..=0x14 | 0x1B | 0x21..=0x2E | 0x5B..=0x5D | 0x5F | 0x70..=0x87 | 0x90 | 0x91 | 0xA0..=0xB7 | 0xFF)
}
/// The number pad's digits, or what they are with Num Lock off. Alt and these type a sign by its number.
fn pad(vk: u16, extended: bool) -> bool { matches!(vk, 0x60..=0x69) || !extended && matches!(vk, 0x0C | 0x21..=0x28 | 0x2D | 0x2E) }

/// `right_alt`: AltGr, which types signs on many keyboards. Windows says Ctrl + Alt for it, and takes those two for it.
fn hidden(vk: u16, extended: bool, held: Mods, right_alt: bool, hotkeys: &[(Mods, u16)]) -> bool {
    let typing = if held.alt && pad(vk, extended) { true } else { types(vk) && (right_alt || held.ctrl == held.alt) };
    typing && !hotkeys.contains(&(held, vk))
}

/// The keys as they come, so that each is judged by what was held when it went down.
#[derive(Default)]
pub struct Typing { ctrl: [bool; 2], alt: [bool; 2], shift: bool, /** Those that are down, and whether they were named. */ down: HashMap<u16, bool> }
impl Typing {
    /// Whether the log may name this key. `windows`: what Windows says is held now. When that isn't
    /// what was heard, a modifier was missed and nothing that types is named.
    pub fn named(&mut self, vk: u16, down: bool, extended: bool, windows: Mods, hotkeys: &[(Mods, u16)]) -> bool {
        match vk {
            CTRL => self.ctrl[extended as usize] = down,
            ALT => self.alt[extended as usize] = down,
            SHIFT => self.shift = down,
            _ => {}
        }
        // One typed stays unnamed until it's up, also when Ctrl goes down meanwhile.
        if !down { return self.down.remove(&vk).unwrap_or(!types(vk)) }
        let held = Mods { ctrl: self.ctrl.contains(&true), shift: self.shift, alt: self.alt.contains(&true) };
        let sure = held == windows || !types(vk) && !(held.alt || windows.alt);
        let named = if sure { !hidden(vk, extended, held, self.alt[1], hotkeys) } else { !types(vk) && !pad(vk, extended) };
        let before = self.down.get(&vk).copied().unwrap_or(true);
        self.down.insert(vk, named && before);
        named && before
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const NONE: Mods = Mods { ctrl: false, shift: false, alt: false };
    const D: u16 = b'D' as u16;
    /// Presses all in turn, then lets go in reverse; whether each was named, going down and up. (vk, extended)
    fn press(t: &mut Typing, keys: &[(u16, bool)], hot: &[(Mods, u16)]) -> Vec<(bool, bool)> {
        let mut m = NONE;
        let mut say = |t: &mut Typing, (vk, e): (u16, bool), down| {
            match vk { CTRL => m.ctrl = down, SHIFT => m.shift = down, ALT => m.alt = down, _ => {} }
            t.named(vk, down, e, m, hot)
        };
        let went: Vec<bool> = keys.iter().map(|k| say(t, *k, true)).collect();
        let mut came: Vec<bool> = keys.iter().rev().map(|k| say(t, *k, false)).collect();
        came.reverse();
        went.into_iter().zip(came).collect()
    }
    /// Whether the last of them is named, both ways alike.
    fn last(keys: &[(u16, bool)], hot: &[(Mods, u16)]) -> bool {
        let (down, up) = *press(&mut Typing::default(), keys, hot).last().unwrap();
        assert_eq!(down, up, "{keys:?}");
        down
    }
    #[test]
    fn what_types_is_never_named() {
        // Letters, digits, space, signs, the number pad, an input method, one nobody knows.
        for vk in (0x30..=0x39).chain(0x41..=0x5A).chain(0x60..=0x6F).chain(0xBA..=0xC0).chain(0xDB..=0xDF).chain([0x20, 0xE2, 0xE5, 0xE7, 0xC1]) {
            assert!(!last(&[(vk, false)], &[]), "{vk:#x}");
            assert!(!last(&[(SHIFT, false), (vk, false)], &[]), "Shift + {vk:#x}");
            // AltGr, as Windows says it, and by the right Alt alone.
            assert!(!last(&[(CTRL, false), (ALT, true), (vk, false)], &[]), "AltGr + {vk:#x}");
            assert!(!last(&[(ALT, true), (vk, false)], &[]), "right Alt + {vk:#x}");
        }
        // A sign by its number, with Num Lock on and off.
        for vk in [0x61, 0x23, 0x2D] { assert!(!last(&[(ALT, false), (vk, false)], &[])) }
    }
    #[test]
    fn all_else_is() {
        // F5, arrows, Esc, Enter, Tab, Page Up, Ctrl, Shift, Alt, a side button.
        for vk in [0x74, 0x25, 0x27, 0x1B, 0x0D, 0x09, 0x21, CTRL, SHIFT, ALT, 0x05] { assert!(last(&[(vk, vk < 0x70)], &[]), "{vk:#x}") }
        assert!(last(&[(CTRL, false), (D, false)], &[]) && last(&[(CTRL, true), (SHIFT, false), (D, false)], &[]) && last(&[(ALT, false), (D, false)], &[]));
        assert!(last(&[(ALT, false), (0x25, true)], &[]) && last(&[(CTRL, false), (0x61, false)], &[]));
    }
    #[test]
    fn a_hotkey_is_named_as_itself_only() {
        let bare = [(NONE, D)];
        assert!(last(&[(D, false)], &bare) && !last(&[(D + 1, false)], &bare) && !last(&[(SHIFT, false), (D, false)], &bare));
        let ctrl = [(Mods { ctrl: true, ..NONE }, D)];
        assert!(!last(&[(D, false)], &ctrl) && last(&[(CTRL, false), (D, false)], &ctrl));
        let both = [(Mods { ctrl: true, alt: true, ..NONE }, D)];
        assert!(last(&[(CTRL, false), (ALT, false), (D, false)], &both) && !last(&[(ALT, true), (D, false)], &both));
        let space = [(Mods { shift: true, ..NONE }, 0x20)];
        assert!(last(&[(SHIFT, false), (0x20, false)], &space) && !last(&[(0x20, false)], &space));
    }
    #[test]
    fn a_word_cant_be_read() {
        let mut t = Typing::default();
        for c in "HUNTER2 PASS".bytes() { assert_eq!(press(&mut t, &[(c as u16, false)], &[(Mods { ctrl: true, ..NONE }, D)]), [(false, false)]) }
    }
    #[test]
    fn what_was_typed_stays_unnamed_when_ctrl_follows() {
        let (mut t, ctrl) = (Typing::default(), Mods { ctrl: true, ..NONE });
        assert!(!t.named(D, true, false, NONE, &[]));
        assert!(t.named(CTRL, true, false, ctrl, &[]));
        // Held down it comes again, now with Ctrl.
        assert!(!t.named(D, true, false, ctrl, &[]) && !t.named(D, false, false, ctrl, &[]));
        assert!(t.named(D, true, false, ctrl, &[]) && t.named(CTRL, false, false, NONE, &[]));
        assert!(!t.named(D, true, false, NONE, &[]) && !t.named(D, false, false, NONE, &[]));
    }
    #[test]
    fn a_missed_modifier_names_nothing() {
        let (mut t, ctrl) = (Typing::default(), Mods { ctrl: true, ..NONE });
        // Ctrl went down, and up again where nobody heard it.
        t.named(CTRL, true, false, ctrl, &[]);
        assert!(!t.named(D, true, false, NONE, &[]) && t.named(0x74, true, false, NONE, &[]));
        // Slow: D was pressed before the Ctrl that Windows knows of by now.
        assert!(!Typing::default().named(D, true, false, ctrl, &[]));
        // Heard for the first time as it comes up.
        assert!(!Typing::default().named(D, false, false, ctrl, &[]));
    }
}
