//! A key to press: click the box, press the new one (WHotkeyCell.vue). Escape leaves it as
//! it was, Backspace takes it off.
use super::bits::keys;
use super::look::*;
use super::reach::ByKey;
use super::On;
use crate::places::Placed as _;
use crate::widgets::tip;
use gpui::{App, Div, ElementId, FocusHandle, KeyDownEvent, Keystroke, SharedString, Stateful, Subscription, Window, div, prelude::*, px};
use std::cell;
use std::sync::OnceLock;

type Read = fn() -> Option<(String, bool)>;
static READ: OnceLock<Read> = OnceLock::new();
/// How the app itself names the key that is told now, modifiers aside: "Numpad4", or "" for one no
/// hotkey can have. A keystroke only has what it types, which is the 4 over the letters too. And
/// whether Shift is down: of a sign a keystroke doesn't say.
pub fn set_reader(read: Read) { let _ = READ.set(read); }

/// A key as the settings have it, without what is held beside it; true: Shift is part of what it types.
fn plain(key: &str) -> Option<(String, bool)> {
    const NAMED: [(&str, &str); 13] = [
        ("space", "Space"), ("enter", "Enter"), ("tab", "Tab"), ("pageup", "PageUp"), ("pagedown", "PageDown"), ("end", "End"), ("home", "Home"),
        ("left", "ArrowLeft"), ("up", "ArrowUp"), ("right", "ArrowRight"), ("down", "ArrowDown"), ("insert", "Insert"), ("delete", "Delete"),
    ];
    const SIGNS: [(char, char, &str); 11] = [
        (';', ':', "Semicolon"), ('=', '+', "Equal"), (',', '<', "Comma"), ('-', '_', "Minus"), ('.', '>', "Period"), ('/', '?', "Slash"),
        ('`', '~', "Backquote"), ('[', '{', "BracketLeft"), ('\\', '|', "Backslash"), (']', '}', "BracketRight"), ('\'', '"', "Quote"),
    ];
    if let Some(n) = NAMED.iter().find(|n| n.0 == key) { return Some((n.1.into(), false)) }
    if let Some(n) = key.strip_prefix('f').and_then(|n| n.parse::<u32>().ok()) { return (1..=24).contains(&n).then(|| (format!("F{n}"), false)) }
    let mut all = key.chars();
    let (Some(c), None) = (all.next(), all.next()) else { return None };
    if c.is_ascii_alphanumeric() { return Some((c.to_ascii_uppercase().into(), false)) }
    if let Some(n) = ")!@#$%^&*(".find(c) { return Some((n.to_string(), true)) }
    SIGNS.iter().find(|s| s.0 == c || s.1 == c).map(|s| (s.2.into(), s.1 == c))
}
/// "Ctrl + Shift + Alt + D". None: no key the app can take.
pub fn name(k: &Keystroke) -> Option<String> {
    named(k, READ.get().and_then(|read| read()))
}
/// `real`: the key itself. What it types is only a guess at it, right on an English keyboard alone.
fn named(k: &Keystroke, real: Option<(String, bool)>) -> Option<String> {
    // Ctrl let go with nothing pressed beside it comes as a key too. With the Windows key down it is Windows' own.
    if k.is_modifier_key() || k.modifiers.platform { return None }
    let (key, shifted) = real.or_else(|| plain(&k.key))?;
    // Windows keeps it for debuggers.
    if key == "F12" || key.is_empty() { return None }
    let m = k.modifiers;
    let held = [(m.control, "Ctrl + "), (m.shift || shifted, "Shift + "), (m.alt, "Alt + ")];
    Some(held.iter().filter(|h| h.0).map(|h| h.1).chain([key.as_str()]).collect())
}

/// Whether a keystroke is that hotkey of the settings: the same key with exactly the same held beside it.
pub fn is(k: &Keystroke, hotkey: &str) -> bool { same(name(k), hotkey) }
/// Whether it is the hotkey's own key, whatever is held beside either.
pub fn is_key_of(k: &Keystroke, hotkey: &str) -> bool {
    let key = |s: &str| parts(s).pop();
    name(k).and_then(|n| key(&n)).is_some_and(|n| key(hotkey) == Some(n))
}
fn same(name: Option<String>, hotkey: &str) -> bool { !hotkey.is_empty() && name.is_some_and(|n| parts(&n) == parts(hotkey)) }
/// What is held first, in one order: "Shift + Alt + F" is "Alt + Shift + F".
fn parts(hotkey: &str) -> Vec<String> {
    let mut all: Vec<String> = hotkey.split('+').map(|p| p.trim().to_lowercase()).filter(|p| !p.is_empty()).collect();
    all.sort_by_key(|p| ["ctrl", "shift", "alt"].iter().position(|m| m == p).unwrap_or(3));
    all
}

thread_local! {
    /// How many boxes wait for a new key: those get every one.
    static WAITING: cell::Cell<usize> = const { cell::Cell::new(0) };
    /// The key told now is the one `ahead` waits for.
    static AHEAD: cell::Cell<bool> = const { cell::Cell::new(false) };
}
struct Waiting;
impl Waiting { fn new() -> Waiting { WAITING.set(WAITING.get() + 1); Waiting } }
impl Drop for Waiting { fn drop(&mut self) { WAITING.set(WAITING.get() - 1) } }

/// A key of this window that goes before everything: a box types nothing for it and moves no caret (Home, Ctrl + A),
/// a menu or a window that takes Space doesn't get Shift + Space. `ahead` on the window's outermost part acts on it.
pub fn goes_ahead(it: impl Fn(&Keystroke, &App) -> bool + 'static, window: &Window, cx: &mut App) -> Subscription {
    let mine = window.window_handle();
    // Listeners come after what the boxes bind.
    cx.intercept_keystrokes(move |e, w, cx| {
        AHEAD.set(WAITING.get() == 0 && w.window_handle() == mine && it(&e.keystroke, cx));
        if AHEAD.get() { cx.stop_propagation() }
    })
}
/// What such a key does. The outermost part's first listener: a key that was stopped is still told to that one.
pub fn ahead<D: InteractiveElement>(d: D, does: impl Fn(&KeyDownEvent, &mut Window, &mut App) + 'static) -> D {
    d.capture_key_down(move |e, w, cx| if AHEAD.take() { does(e, w, cx) })
}

#[derive(Clone, Copy, Default)]
pub struct Rules { /** It can't be taken off. */ pub required: bool, /** Nothing held beside it: that is picked apart. */ pub alone: bool, /** Something is wrong with it. */ pub bad: bool }
#[derive(PartialEq, Debug)]
enum Then { Wait, Leave, Set(Option<String>) }
fn press(k: &Keystroke, rules: Rules) -> Then {
    match k.key.as_str() {
        "escape" => Then::Leave,
        "backspace" => if rules.required { Then::Leave } else { Then::Set(None) },
        _ => match name(k) { Some(n) if !(rules.alone && n.contains('+')) => Then::Set(Some(n)), _ => Then::Wait },
    }
}

struct Cell { focus: FocusHandle, /** Every key is its own while this is there. */ hears: Option<(Subscription, Waiting)>, _blur: Subscription }
/// `now`: "Alt + M", or none.
pub fn hotkey(id: impl Into<ElementId>, now: Option<&str>, rules: Rules, set: On<Option<String>>, window: &mut Window, cx: &mut App) -> Stateful<Div> {
    let id = id.into();
    let state = window.use_keyed_state(id.clone(), cx, |w, cx| {
        let focus = cx.focus_handle().tab_index(0).tab_stop(true);
        let blur = cx.on_blur(&focus, w, |s: &mut Cell, _, cx| { s.hears = None; cx.notify() });
        Cell { focus, hears: None, _blur: blur }
    });
    let listens = state.read(cx).hears.is_some();
    let focus = state.read(cx).focus.clone();
    let track = focus.clone();
    let start = move |_: &gpui::ClickEvent, w: &mut Window, cx: &mut App| {
        w.focus(&focus, cx);
        let (me, set, mine) = (state.downgrade(), set.clone(), w.window_handle());
        // Ahead of what the windows do with a key: Escape would close one.
        let hears = cx.intercept_keystrokes(move |e, w, cx| {
            if w.window_handle() != mine { return }
            cx.stop_propagation();
            let then = press(&e.keystroke, rules);
            if then == Then::Wait { return }
            let _ = me.update(cx, |s, cx| { s.hears = None; cx.notify() });
            if let Then::Set(k) = then { set(k, w, cx) }
        });
        state.update(cx, |s, cx| { s.hears = Some((hears, Waiting::new())); cx.notify() });
    };
    let edge = if rules.bad { DOWN } else { LINE };
    div().placed(id).flex().flex_none().items_center().justify_center().gap(px(4.)).min_w(px(110.)).h(crate::look::tall(24.)).px(px(8.)).bg(PANEL_2).border_1().rounded(px(2.)).num(SM).cursor_pointer()
        .border_color(if listens { ACCENT } else { edge }).hover(|s| s.border_color(LINE_STRONG)).reach().track_focus(&track).on_click(start)
        .tooltip(tip(if !listens { "Click, then press a key" } else if rules.required { "Press the new key. Esc cancels." } else { "Press the new key. Esc cancels, Backspace clears." }))
        .map(|d| match now.filter(|k| !k.is_empty()) {
            _ if listens => d.relative().text_color(ACCENT).children(crate::places::word(|| "Press a key…")).child("Press a key…"),
            Some(k) => d.child(keys(k)),
            None => d.text_color(FAINT).child(SharedString::from(if rules.required { "Required" } else { "No key" })),
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn key(k: &'static str) -> Keystroke { Keystroke::parse(k).unwrap() }
    #[test]
    fn keys_are_named_as_the_settings_have_them() {
        for (typed, name_) in [("alt-m", "Alt + M"), ("ctrl-shift-alt-space", "Ctrl + Shift + Alt + Space"), ("f5", "F5"), ("shift-1", "Shift + 1"), ("!", "Shift + 1"), ("{", "Shift + BracketLeft"), ("ctrl-[", "Ctrl + BracketLeft"), ("up", "ArrowUp"), ("alt-`", "Alt + Backquote")] {
            assert_eq!(name(&key(typed)).as_deref(), Some(name_), "{typed}");
        }
        for (typed, key_, shift, name_) in [("+", "NumpadAdd", false, "NumpadAdd"), ("ctrl-*", "NumpadMultiply", false, "Ctrl + NumpadMultiply"), ("ö", "Semicolon", false, "Semicolon"), ("!", "1", true, "Shift + 1")] {
            assert_eq!(named(&key(typed), Some((key_.into(), shift))).as_deref(), Some(name_), "{typed}");
        }
        assert_eq!((name(&key("f12")), name(&key("alt-f12")), name(&key("ctrl-é"))), (None, None, None));
    }
    #[test]
    fn a_hotkey_is_the_same_key_with_the_same_held() {
        // What was typed, the key it was by the app's name with Shift or not, and the setting.
        for (typed, key_, shift, set) in [("`", "Backquote", false, "Backquote"), ("alt-`", "Backquote", false, "Alt + Backquote"), ("!", "1", true, "Shift + 1"), ("{", "BracketLeft", true, "Shift + BracketLeft"), ("up", "ArrowUp", false, "ArrowUp"),
            ("pageup", "PageUp", false, "PageUp"), ("4", "Numpad4", false, "Numpad4"), ("+", "NumpadAdd", false, "NumpadAdd"), ("ctrl-space", "Space", false, "Ctrl + Space"), ("f6", "F6", false, "F6"), ("shift-space", "Space", true, "Shift + Space"),
            ("alt-shift-f", "F", true, "Shift + Alt + F"), ("ö", "Semicolon", false, "Semicolon")] {
            assert!(same(named(&key(typed), Some((key_.into(), shift))), set), "{set}");
            // Without the reader what is typed says it, but for the number pad and other keyboards.
            assert_eq!(same(named(&key(typed), None), set), !set.contains("Numpad") && typed != "ö", "{set}, by what it types");
        }
        for (typed, key_, shift, set) in [("4", "4", false, "Numpad4"), ("4", "Numpad4", false, "4"), ("+", "Equal", true, "NumpadAdd"), ("space", "Space", false, "Shift + Space"), ("ctrl-shift-space", "Space", true, "Shift + Space"), ("ctrl-shift-space", "Space", true, "Ctrl + Space"),
            ("1", "1", false, "Shift + 1"), ("a", "A", false, ""), ("\\", "", false, "Backslash")] {
            assert!(!same(named(&key(typed), Some((key_.into(), shift))), set), "{typed} for {set}");
        }
        for (typed, name_) in [("control", "Ctrl"), ("shift", "Shift"), ("alt", "Alt"), ("cmd-home", "Home")] { assert_eq!(named(&key(typed), Some((name_.into(), false))), None, "{typed}") }
        assert!(is_key_of(&key("space"), "Ctrl + Space") && !is_key_of(&key("space"), "Ctrl + A") && !is_key_of(&key("space"), ""));
    }
    #[test]
    fn some_keys_do_something_else_here() {
        let (any, kept, alone) = (Rules::default(), Rules { required: true, ..Rules::default() }, Rules { alone: true, ..Rules::default() });
        assert_eq!([press(&key("escape"), any), press(&key("backspace"), any), press(&key("backspace"), kept)], [Then::Leave, Then::Set(None), Then::Leave]);
        assert_eq!([press(&key("ctrl-d"), alone), press(&key("d"), alone)], [Then::Wait, Then::Set(Some("D".into()))]);
    }
}
