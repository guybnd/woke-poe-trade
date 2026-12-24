//! Draws the chart, blocks, progress bar and zoomable picture off screen:
//! `controls <assets> <out folder> [a picture]`. `LOOK_SET` as in LOOK.md.
use gpui::*;
use std::path::PathBuf;
use std::sync::Arc;
use woke_ui::parts::blocks::{At, Bar, Block, PLAIN, QUIET, blocks};
use woke_ui::parts::chart::{Chart, Line, MINE, OTHER, chart, key};
use woke_ui::parts::progress::progress;
use woke_ui::parts::zoomable::{across, zoomable};
use woke_ui::parts::on;
use woke_ui::theme::*;

struct Stage { bars: Vec<Bar>, chart: Chart, picture: Arc<RenderImage>, lit: Option<At>, big: bool }
impl Render for Stage {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (me, me2) = (cx.entity(), cx.entity());
        let said = self.lit.map_or("Nothing pointed at".into(), |(r, i)| format!("bar {r}, block {i}"));
        let panel = |wide: f32| div().flex_none().w(px(wide)).bg(PANEL_SOLID).border_1().border_color(FRAME);
        div().size_full().bg(c(0x203040)).p(px(16.)).flex().gap(px(16.)).items_start()
            .child(panel(336.).flex().flex_col().gap(px(8.)).p(px(12.))
                .child(blocks("strips", &self.bars, self.lit, on(move |at, _, cx: &mut App| me.update(cx, |s, cx| { s.lit = at; cx.notify() }))))
                .child(div().num(XS).text_color(DIM).child(said))
                .child(chart(self.chart.clone(), 82.))
                .child(div().flex().gap(px(12.)).child(key(MINE, "Level")).child(key(OTHER, "Best run")))
                .children([0., 0.02, 0.4, 1.].map(progress)))
            .child(panel(420.).h(px(300.)).child(zoomable("layout", self.picture.clone(), self.big, on(move |b, _, cx: &mut App| me2.update(cx, |s, cx| { s.big = b; cx.notify() })), w, cx)))
            .child(panel(260.).child(across(self.picture.clone())))
    }
}
/// A run's worth of areas: the same each time.
fn bars() -> Vec<Bar> {
    let mut n = 7u32;
    let mut next = |most: u32| { n = n.wrapping_mul(1_103_515_245).wrapping_add(12_345); (n >> 16) % most };
    (0..10).map(|act| {
        let blocks: Vec<Block> = (0..12 + next(20)).map(|i| Block { share: f64::from(5 + next(400)), ink: if i % 6 == 0 { QUIET } else { PLAIN }, under: (next(14) == 0).then_some(DOWN) }).collect();
        let all = blocks.iter().map(|b| b.share as u32).sum::<u32>();
        Bar { label: if act == 9 { "10".into() } else { format!("A{}", act + 1).into() }, title: Some(format!("Act {}", act + 1).into()), blocks: blocks.into(), end: format!("{}:{:02}:{:02}", all / 3600, all / 60 % 60, all % 60).into() }
    }).collect()
}
fn levels(end: f64, top: i32) -> Vec<(f64, f64)> { (2..=top).map(|l| (end * (f64::from(l) / f64::from(top)).powf(1.7) * 0.98, f64::from(l))).collect() }
fn picture(path: Option<&String>) -> Arc<RenderImage> {
    let mut p = match path {
        Some(p) => image::open(p).unwrap().into_rgba8(),
        None => image::RgbaImage::from_fn(1100, 640, |x, y| if x % 100 < 3 || y % 100 < 3 { image::Rgba([212, 166, 74, 255]) } else { image::Rgba([(x / 6) as u8, (y / 4) as u8, 60, 255]) }),
    };
    for p in p.chunks_exact_mut(4) { p.swap(0, 2) }
    Arc::new(RenderImage::new(vec![image::Frame::new(p)]))
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (assets, out) = (args[1].clone(), PathBuf::from(&args[2]));
    let own = args.get(3).cloned();
    gpui_platform::application().run(move |cx| {
        woke_ui::init(assets.as_ref(), cx);
        woke_ui::look::set(woke_ui::look::Look::from_env(), cx);
        let room = size(px(1100.), px(460.));
        let opening = cx.open_window(WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds(point(px(0.), px(0.)), room))), titlebar: None, focus: false, show: false, kind: WindowKind::PopUp, ..Default::default() }, move |_, cx| cx.new(|_| Stage {
            bars: bars(), picture: picture(own.as_ref()), lit: None, big: false,
            chart: Chart { lines: vec![Line { steps: levels(15_400., 62), end: 15_400., ink: OTHER }, Line { steps: levels(12_700., 58), end: 12_700., ink: MINE }], marks: (1..10).map(|a| f64::from(a) * 1_320.).collect(), first: 1., round: 10., from: "0:00".into(), to: "4:16:40".into() },
        }));
        cx.spawn(async move |cx| {
            let win: AnyWindowHandle = opening.await.unwrap().into();
            win.update(cx, |_, w, _| w.resize(room)).unwrap();
            let click = |x: f32, y: f32| [
                PlatformInput::MouseDown(MouseDownEvent { button: MouseButton::Left, position: point(px(x), px(y)), click_count: 1, ..Default::default() }),
                PlatformInput::MouseUp(MouseUpEvent { button: MouseButton::Left, position: point(px(x), px(y)), click_count: 1, ..Default::default() }),
            ];
            let to = |x: f32, y: f32| PlatformInput::MouseMove(MouseMoveEvent { position: point(px(x), px(y)), ..Default::default() });
            let wheel = PlatformInput::Scroll(ScrollEvent { position: point(px(500.), px(150.)), delta: ScrollDelta::Pixels(point(px(-160.), px(-120.))), ..Default::default() });
            let shots: Vec<(&str, Vec<PlatformInput>)> = vec![
                ("start", vec![]),
                ("pointed", vec![to(200., 55.)]),
                ("big", [vec![to(500., 150.)], click(500., 150.).to_vec()].concat()),
                ("scrolled", vec![wheel]),
            ];
            let _ = std::fs::create_dir_all(&out);
            for (name, events) in shots {
                for e in events {
                    win.update(cx, |_, w, cx| { w.dispatch_event(e, cx); w.draw(cx).clear(cx) }).unwrap();
                }
                cx.background_executor().timer(std::time::Duration::from_millis(80)).await;
                let img = win.update(cx, |_, w, cx| { w.draw(cx).clear(cx); w.render_to_image() }).unwrap().unwrap();
                img.save(out.join(format!("{name}.png"))).unwrap();
            }
            cx.update(|cx| cx.quit());
        }).detach();
    });
}
