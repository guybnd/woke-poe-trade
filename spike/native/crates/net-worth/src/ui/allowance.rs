//! The trade allowance in the window's foot, with who used it (AllowanceMeter.vue).
use super::NetWorthWindow;
use crate::feature::Do;
use gpui::{App, Context, Window};
use woke_allowance::{Meter, Metered, Undo};
use woke_ui::parts::on;
use woke_window::Say;

impl Metered for NetWorthWindow {
    fn meter(&mut self) -> &mut Meter { &mut self.meter }
    fn client(&self) -> Option<woke_net::Client> { self.state()?.site.as_ref()?.client() }
    fn poe2(&self) -> bool { self.at.poe2 }
    fn told(&mut self, words: &'static str, undo: Undo, cx: &mut Context<Self>) {
        cx.emit(Say::Note(words.into(), Some(on(move |(), _: &mut Window, cx: &mut App| undo(cx)))));
    }
    /// What the window says a sync leaves out comes from its feature.
    fn done(&mut self, _: &mut Context<Self>) { self.feature.act(Do::KindsAgain) }
}
