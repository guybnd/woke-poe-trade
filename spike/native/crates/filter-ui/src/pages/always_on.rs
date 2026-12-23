//! Always on: what shows or hides whatever the prices (AlwaysOnPage.vue).
use super::{PageCx, soon};
use gpui::{AnyView, App, Window};

pub fn view(_: &PageCx, _: &mut Window, cx: &mut App) -> AnyView { soon("Always on", cx) }
