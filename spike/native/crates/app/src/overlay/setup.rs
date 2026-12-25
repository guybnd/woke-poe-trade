//! First setup's window: one like any program's, on the desktop.
use crate::host::{Host, Word};
use gpui::{AnyWindowHandle, App, AppContext as _, Context, Entity, Global, IntoElement, ParentElement as _, Render, Styled as _, Window, div, TitlebarOptions, WindowBounds, WindowKind, WindowOptions, px, size};
use std::sync::Arc;
use woke_settings_window::feature::Options;
use woke_settings_window::ui::setup::{LEAST, SIZE, SetupWindow, TITLE};

/// Its inside, and in a test the places in it.
struct Shell(Entity<SetupWindow>);
impl Render for Shell {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { div().size_full().child(self.0.clone()).children(woke_ui::places::told_as("setup", crate::platform::corner_of)) }
}
#[derive(Clone, Copy)]
enum Up { Opening, Is(AnyWindowHandle), No }
impl Global for Up {}

/// Opened, or in front if it's there.
pub(super) fn open(host: &Arc<Host>, cx: &mut Context<super::Overlay>) {
    match cx.try_global::<Up>().copied() {
        Some(Up::Opening) => return,
        Some(Up::Is(w)) if w.update(cx, |_, w, _| w.activate_window()).is_ok() => return,
        _ => {}
    }
    let Some(feature) = host.features.get::<Options>() else { return host.setup_shut() };
    let full = size(px(SIZE.0), px(SIZE.1));
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::centered(None, full, cx)), window_min_size: Some(size(px(LEAST.0), px(LEAST.1))),
        titlebar: Some(TitlebarOptions { title: Some(TITLE.into()), ..Default::default() }), focus: true, show: true, kind: WindowKind::Normal, ..Default::default()
    };
    let gone = Arc::downgrade(host);
    cx.set_global(Up::Opening);
    let opening = cx.open_window(options, move |w, cx| {
        let body = cx.new(|cx| SetupWindow::new(feature, w, cx));
        // However it goes: its X, Finish, or Windows.
        cx.observe_release(&body, move |_, cx| { cx.set_global(Up::No); if let Some(h) = gone.upgrade() { std::thread::spawn(move || h.setup_shut()); } }).detach();
        cx.new(|_| Shell(body))
    });
    let host = host.clone();
    cx.spawn(async move |_, cx| match opening.await {
        Ok(w) => cx.update(|cx| { cx.set_global(Up::Is(w.into())); cx.activate(true) }),
        Err(e) => { cx.update(|cx| cx.set_global(Up::No)); host.tell(Word::Log(format!("setup: {e}"))); host.setup_shut() }
    }).detach();
}
pub(super) fn shut(cx: &mut App) { if let Some(Up::Is(w)) = cx.try_global::<Up>().copied() { let _ = w.update(cx, |_, w, _| w.remove_window()); } }
