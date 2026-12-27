//! Draws the ready note off screen, for both games: `ready <out folder>`. On Linux, with no display.
#[cfg(not(target_os = "linux"))]
fn main() {}
#[cfg(target_os = "linux")]
fn main() { linux::main() }
#[cfg(target_os = "linux")]
mod linux {
use gpui::*;
use std::sync::Arc;

struct Note(bool);
impl Render for Note {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().bg(rgb(0x2b3138)).flex().items_center().justify_center().child(woke_ui::ready::strip("Shift + Space", "eternal-orb", "2.0.2", self.0))
    }
}
pub fn main() {
    let out = std::path::PathBuf::from(std::env::args().nth(1).expect("ready <out folder>"));
    let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../out/assets");
    let text = Arc::new(gpui_renderer_wgpu::CosmicTextSystem::new("IBM Plex Sans"));
    let mut cx = HeadlessAppContext::with_platform(text, Arc::new(()), gpui_platform::current_headless_renderer);
    cx.update(|cx| woke_ui::init(&assets, cx));
    for poe2 in [false, true] {
        let w = cx.open_window(size(px(420.), px(140.)), |_, cx| cx.new(|_| Note(poe2))).unwrap();
        cx.run_until_parked();
        cx.capture_screenshot(w.into()).unwrap().save(out.join(if poe2 { "ready-poe2.png" } else { "ready-poe1.png" })).unwrap();
    }
}
}
