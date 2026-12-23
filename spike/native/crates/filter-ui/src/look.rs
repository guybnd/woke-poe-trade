//! The app's look, as it is on a window of its own: quieter text is a shade
//! lighter there than in the price check (ui/poe-content.css).
pub use woke_ui::theme::*;
use gpui::Rgba;

pub const DIM: Rgba = c(0xbcae95);
pub const FAINT: Rgba = c(0x8d7e67);
pub const PANEL: Rgba = ca(0x0a0806, 0.96);
pub const PANEL_2: Rgba = c(0x1d1a16);
