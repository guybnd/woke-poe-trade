//! The parts every screen is built from: look, art, fields, buttons.
pub mod art;
pub mod beside;
pub mod cursors;
pub mod kept;
pub mod look;
pub mod parts;
pub mod places;
pub mod text_input;
pub mod ready;
pub mod signs;
pub mod steps;
pub mod theme;
pub mod tips;
pub mod widgets;

use gpui::{App, MouseMoveEvent, PlatformInput, Window};
use std::borrow::Cow;
use std::path::Path;

/// In the player's own browser; a start on saved answers only writes it down.
pub fn open_link(url: &str, cx: &App) { if woke_base::links::may_open(url) { cx.open_url(url) } }

/// What is said when [`copy`] couldn't.
pub const NOT_COPIED: &str = "Couldn't copy to the clipboard";
/// Puts the text on the clipboard. False when it isn't there afterwards: another program can hold the clipboard,
/// and Windows then only writes that down. Whoever says "Copied", or shows a tick, asks this first.
#[must_use]
pub fn copy(text: impl Into<String>, cx: &App) -> bool {
    let text = text.into();
    cx.write_to_clipboard(gpui::ClipboardItem::new_string(text.clone()));
    is_there(&text, cx.read_from_clipboard().and_then(|c| c.text()))
}
/// Windows gives line ends back in its own way.
fn is_there(text: &str, now: Option<String>) -> bool { text.is_empty() || now.is_some_and(|n| n.replace("\r\n", "\n") == text.replace("\r\n", "\n")) }

/// Once what is asked for now is drawn, a mouse that rests meets it as if it had moved.
/// An event is in the window's own pixels, also when a part drawn bigger or smaller asks.
pub fn meet_again(w: &Window) {
    w.on_next_frame(|w, _| w.on_next_frame(|w, cx| w.at_zoom(1., |w| {
        let e = MouseMoveEvent { position: w.mouse_position(), pressed_button: None, modifiers: w.modifiers() };
        w.dispatch_event(PlatformInput::MouseMove(e), cx);
    })))
}

/// Loads the fonts and binds the field keys. `assets` is the packed folder (tools/assets).
pub fn init(assets: &Path, cx: &mut App) {
    art::set_root(assets.to_path_buf());
    let fonts: Vec<_> = std::fs::read_dir(assets.join("fonts")).into_iter().flatten().flatten()
        .filter_map(|f| std::fs::read(f.path()).ok()).map(Cow::Owned).collect();
    if let Err(e) = cx.text_system().add_fonts(fonts) {
        eprintln!("fonts: {e}");
    }
    text_input::bind_keys(cx);
    gpui::set_fault_view(widgets::fault);
    gpui::set_cut_off_tip(widgets::whole_tip);
    gpui::set_selection_colour(theme::ca(0xd4a64a, 0.35));
    // Today's: `outline: 1px solid color-mix(--w-gold 75%)`.
    gpui::outline_what_is_clicked(Some(gpui::Rgba { a: 0.75, ..theme::GOLD }.into()));
}

#[cfg(test)]
mod tests {
    #[test]
    fn copied_is_only_said_of_what_is_on_the_clipboard() {
        let there = |text, now: Option<&str>| super::is_there(text, now.map(Into::into));
        assert!(there("Mageblood", Some("Mageblood")) && there("a\r\nb\n", Some("a\nb\r\n")));
        assert!(!there("Mageblood", None), "another program holds it");
        assert!(!there("Mageblood", Some("what was there before")));
    }
}
