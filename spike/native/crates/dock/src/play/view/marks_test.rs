//! Real pictures of two icons side by side, without a display: what stands out
//! of the first must lie whole over the second. WOKE_MARKS=<folder> keeps them.
use super::*;
use std::prelude::v1::test;
use serde_json::json;
use std::sync::Arc;
use woke_settings::{Book, Settings};

/// The interface with its art. Its folder is one for the whole process, so every test here says the same one.
pub(super) fn dressed(cx: &mut App) { woke_ui::init(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../out/assets"), cx) }

struct Stage(Entity<Play>, f32);
impl Render for Stage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { div().size_full().bg(rgb(0x5a82b4)).child(woke_ui::look::window(self.1, self.0.clone())) }
}
/// The picture, and where the first icon and its neighbour are in it.
fn picture(cx: &mut HeadlessAppContext, name: &str, (game, active, zoom): (Game, bool, f32), first: Value) -> (image::RgbaImage, [Bounds<f32>; 2]) {
    let settings = Rc::new(RefCell::new(Settings::new(game, Book::of(game).default.clone())));
    // Not among what the app itself puts in the row.
    let mut first = first;
    for (k, v) in [("id", json!("trade")), ("title", json!("Trades")), ("show", json!(true)), ("icon", json!("fas fa-exchange-alt"))] { first[k] = v }
    let opened = first["card"].is_object();
    let page = json!({ "icons": [first, { "id": "campaign", "title": "Campaign", "show": true, "icon": "fas fa-route" }] });
    let mut play = None;
    let w = cx.open_window(size(px(900.), px(700.)), |_, cx| {
        let p = cx.new(|cx| { let mut p = Play::new(settings, 0., cx); p.state(true, active, false, cx); p.from_page(page, cx); if opened { p.with(cx, |c| c.show_card("trade")) } p });
        play = Some(p.clone());
        cx.new(|_| Stage(p, zoom))
    }).unwrap();
    let play = play.unwrap();
    for _ in 0..4 { cx.update_window(w.into(), |_, w, _| w.refresh()).unwrap(); cx.run_until_parked() }
    let shot = cx.capture_screenshot(w.into()).unwrap();
    if let Some(to) = std::env::var_os("WOKE_MARKS") { shot.save(std::path::Path::new(&to).join(format!("{name}-{game:?}-{active}-{zoom}.png"))).unwrap() }
    let scale = shot.width() as f32 / 900. * zoom;
    let at = cx.update(|cx| { let p = play.read(cx); let icons = p.icons.borrow(); ["trade", "campaign"].map(|id| icons[id].map(|v| f32::from(v) * scale)) });
    assert!(at[1].origin.x > at[0].origin.x && at[1].origin.x - at[0].origin.x < 50. * scale && at[0].origin.y == at[1].origin.y, "{at:?}: not side by side");
    (shot, at)
}
fn near(p: &image::Rgba<u8>, c: Rgba, by: i32) -> bool { [c.r, c.g, c.b].iter().zip(p.0).all(|(c, p)| ((c * 255.) as i32 - p as i32).abs() <= by) }

#[test]
fn marks_lie_over_the_next_icon() {
    let text = Arc::new(gpui_renderer_wgpu::CosmicTextSystem::new("IBM Plex Sans"));
    let mut cx = HeadlessAppContext::with_platform(text, Arc::new(()), gpui_platform::current_headless_renderer);
    cx.update(dressed);
    for game in [Game::Poe1, Game::Poe2] { for active in [false, true] { for zoom in [0.9, 1., 1.5] {
        let how = (game, active, zoom);
        // The bubble's lit rim, all the way round its right side.
        let (shot, [a, _]) = picture(&mut cx, "count", how, json!({ "badge": "5" }));
        let z = a.size.height / SLOT;
        let (x, y) = (a.right() + (5. - 8.) * z, a.top() + (8. - 5.) * z);
        let rim = (-6..=6).filter(|i| { let t = *i as f32 * 0.13; near(shot.get_pixel((x + 8.5 * z * t.cos()) as u32, (y + 8.5 * z * t.sin()) as u32), FRAME_HI, 60) }).count();
        assert!(rim >= 11, "{how:?}: {rim} of 13 places of the rim are there");
        // A long number under the icon, where it lies on the next one.
        let white = |stack: Value, cx: &mut HeadlessAppContext| {
            let (shot, [_, b]) = picture(cx, "number", how, stack);
            let z = b.size.height / SLOT;
            let (l, t) = ((b.left() + 1.5 * z) as u32, (b.bottom() - 8. * z) as u32);
            (l..l + (4. * z) as u32).flat_map(|x| (t..t + (10. * z) as u32).map(move |y| (x, y))).filter(|(x, y)| near(shot.get_pixel(*x, *y), c(0xffffff), 60)).count()
        };
        assert_eq!(white(json!({}), &mut cx), 0, "{how:?}");
        assert!(white(json!({ "stack": { "text": "888888888" } }), &mut cx) > 3, "{how:?}: the number is cut off by the next icon");
    } } }
}

/// The game shows through an icon's slot as in today's app, and a card has the game's stone, not one flat colour.
#[test]
fn grounds_are_as_todays() {
    let text = Arc::new(gpui_renderer_wgpu::CosmicTextSystem::new("IBM Plex Sans"));
    let mut cx = HeadlessAppContext::with_platform(text, Arc::new(()), gpui_platform::current_headless_renderer);
    cx.update(dressed);
    for game in [Game::Poe1, Game::Poe2] {
        let (shot, [a, b]) = picture(&mut cx, "ground", (game, false, 1.), json!({ "card": { "h": 200, "parts": [] } }));
        let at = |x: f32, y: f32| shot.get_pixel(x as u32, y as u32).0;
        let slot = at(b.left() + 10., b.bottom() - 10.);
        assert!((40..70).contains(&slot[2]), "{game:?}: the slot is {slot:?}");
        let card: std::collections::HashSet<_> = (0..60).flat_map(|x| (0..60).map(move |y| (x, y))).map(|(x, y)| at(a.left() + 100. + x as f32, a.top() - 200. + y as f32)).collect();
        assert!(card.len() > 8 && card.iter().all(|p| p[0] < 90), "{game:?}: {} colours in the card's ground", card.len());
    }
}
