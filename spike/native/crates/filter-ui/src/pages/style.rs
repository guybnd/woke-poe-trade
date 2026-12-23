//! The Style tab: the whole filter's look and sound (LookPage.vue).
use super::{PageCx, soon};
use gpui::{AnyView, App, Window};

pub fn view(_: &PageCx, _: &mut Window, cx: &mut App) -> AnyView { soon("Style", cx) }
