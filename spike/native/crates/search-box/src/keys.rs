//! Keys as the settings write them ("Ctrl + Space"), and the opening key
//! while the box is up: windows' own hotkeys rest then, so it's heard here.
use gpui::Keystroke;

const MODS: [&str; 3] = ["Alt", "Ctrl", "Shift"];
/// A key by the settings' name for it.
fn name(key: &str) -> String {
    match key {
        "[" => "BracketLeft", "]" => "BracketRight", "`" => "Backquote", "-" => "Minus", "=" => "Equal", "\\" => "Backslash", ";" => "Semicolon", "'" => "Quote", "," => "Comma", "." => "Period", "/" => "Slash",
        "up" => "ArrowUp", "down" => "ArrowDown", "left" => "ArrowLeft", "right" => "ArrowRight", "pageup" => "PageUp", "pagedown" => "PageDown",
        k => { let mut c = k.chars(); return c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect()) }
    }.into()
}
fn sorted(mut keys: Vec<&str>) -> Vec<&str> { keys.sort_unstable(); keys }
/// Whether that was pressed. In any order: "Shift + Alt + F" is "Alt + Shift + F".
pub fn is(k: &Keystroke, hotkey: &str) -> bool {
    let key = name(&k.key);
    let m = k.modifiers;
    let held = MODS.into_iter().zip([m.alt, m.control, m.shift]).filter_map(|(n, on)| on.then_some(n));
    !hotkey.is_empty() && sorted(held.chain([&*key]).collect()) == sorted(hotkey.split('+').map(str::trim).collect())
}
/// The hotkey's own key alone. Windows let go of its Ctrl as it fired, so with
/// Ctrl still held the next tap comes as "Space". Never a letter or a number:
/// those are what a search starts with.
fn is_tail(k: &Keystroke, hotkey: &str) -> bool {
    let keys: Vec<&str> = hotkey.split('+').map(str::trim).collect();
    let main = keys.iter().find(|k| !MODS.contains(k)).filter(|k| keys.len() > 1 && k.len() > 1);
    !k.modifiers.modified() && main.is_some_and(|m| *m == name(&k.key))
}

/// Opened by its key, whose Ctrl may still be down.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Tail { /** Something else was done since. */ #[default] Gone, Fresh, Tap, /** The opening press itself, still held. */ Held }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Heard { /** Shuts the box. */ Shut, /** The opening key's: goes no further. */ Taken, Other }
impl Tail {
    pub fn down(&mut self, k: &Keystroke, repeats: bool, hotkey: &str, empty: bool) -> Heard {
        if is(k, hotkey) { return if repeats { Heard::Taken } else { Heard::Shut } }
        if *self != Tail::Gone && empty && is_tail(k, hotkey) {
            *self = if *self == Tail::Fresh && !repeats { Tail::Tap } else { Tail::Held };
            return Heard::Taken
        }
        *self = Tail::Gone;
        Heard::Other
    }
    /// True: that was a tap of it, which shuts the box.
    pub fn up(&mut self, k: &Keystroke, hotkey: &str) -> bool {
        if !matches!(self, Tail::Tap | Tail::Held) || !is_tail(k, hotkey) { return false }
        std::mem::replace(self, Tail::Fresh) == Tail::Tap
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn k(s: &'static str) -> Keystroke { Keystroke::parse(s).unwrap() }
    #[test]
    fn a_hotkey_is_read_as_written() {
        assert!(is(&k("ctrl-space"), "Ctrl + Space") && is(&k("alt-shift-f"), "Shift + Alt + F") && is(&k("f5"), "F5") && is(&k("alt-["), "Alt + BracketLeft"));
        assert!(!is(&k("space"), "Ctrl + Space") && !is(&k("ctrl-shift-space"), "Ctrl + Space") && !is(&k("a"), ""));
    }
    #[test]
    fn a_tap_shuts_what_a_hold_opened() {
        let key = "Ctrl + Space";
        let mut t = Tail::Fresh;
        // Held since it opened: it repeats, then is let go.
        assert_eq!((t.down(&k("space"), true, key, true), t.up(&k("space"), key)), (Heard::Taken, false));
        assert_eq!((t.down(&k("space"), false, key, true), t.up(&k("space"), key)), (Heard::Taken, true));
        // Typing goes first.
        let mut t = Tail::Fresh;
        assert_eq!(t.down(&k("h"), false, key, true), Heard::Other);
        assert_eq!(t.down(&k("space"), false, key, true), Heard::Other);
        assert_eq!(t.down(&k("ctrl-space"), false, key, false), Heard::Shut);
        assert_eq!(Tail::Fresh.down(&k("p"), false, "Alt + P", true), Heard::Other);
    }
}
