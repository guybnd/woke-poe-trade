//! Your rules (OwnRulesPage.vue).
use super::{PageCx, soon};
use gpui::{AnyView, App, Window};

pub fn view(_: &PageCx, _: &mut Window, cx: &mut App) -> AnyView { soon("Your rules", cx) }
