//! The History tab: your changes, and earlier saves (FilterEditor.vue, HistoryList.vue).
use super::{PageCx, soon};
use gpui::{AnyView, App, Window};

pub fn view(_: &PageCx, _: &mut Window, cx: &mut App) -> AnyView { soon("History", cx) }
