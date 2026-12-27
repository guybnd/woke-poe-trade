#![cfg(target_os = "windows")]

mod clipboard;
mod cursors;
mod destination_list;
mod dialog;
mod direct_manipulation;
mod direct_write;
mod dispatcher;
mod display;
mod events;
mod graphics;
mod held;
mod keyboard;
mod platform;
mod rest;
mod system_notifications;
mod system_settings;
mod util;
mod vsync;
mod window;
mod wrapper;

pub(crate) use clipboard::*;
pub(crate) use cursors::*;
pub(crate) use destination_list::*;
pub(crate) use direct_write::*;
pub(crate) use dispatcher::*;
pub(crate) use display::*;
pub(crate) use events::*;
pub(crate) use keyboard::*;
pub(crate) use platform::*;
pub(crate) use system_notifications::*;
pub(crate) use system_settings::*;
pub(crate) use util::*;
pub(crate) use vsync::*;
pub(crate) use window::*;
pub(crate) use wrapper::*;

pub use cursors::{CursorPicture, DrawCursor, WhichCursor, cursor_for, draw_cursors};
pub use events::{key_told, keys_let_go, with_keys_as_held};
pub use platform::WindowsPlatform;

pub(crate) use windows::Win32::Foundation::HWND;
