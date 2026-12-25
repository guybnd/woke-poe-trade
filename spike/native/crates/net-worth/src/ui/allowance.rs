//! The trade allowance at the window's foot, with who used it (AllowanceMeter.vue).
use super::NetWorthWindow;
use crate::feature::Do;
use gpui::{AnyElement, App, Context, Window};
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
/// PoE 1's under your stash, PoE 2's on every tab.
pub fn draw(v: &mut NetWorthWindow, w: &mut Window, cx: &mut Context<NetWorthWindow>) -> AnyElement { woke_allowance::meter(v, w, cx) }
