//! PoE 2's Charms and its Life & mana flasks (FlasksTab.vue).
use super::{PageCx, soon};
use gpui::{AnyView, App, Window};

pub fn view(_: &PageCx, _charms: bool, _: &mut Window, cx: &mut App) -> AnyView { soon("Charms and flasks", cx) }
