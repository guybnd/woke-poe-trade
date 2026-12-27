//! Draws the chart, blocks, progress bar and zoomable picture off screen:
//! `controls <assets> <out folder> [a picture]`. `LOOK_SET` as in LOOK.md. The numbers are made up.
#[cfg(not(target_os = "linux"))]
fn main() {}
#[cfg(target_os = "linux")]
fn main() { linux::main() }
#[cfg(target_os = "linux")]
mod linux {
use gpui::*;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use woke_ui::parts::blocks::{At, Bar, Block, PLAIN, QUIET, blocks};
use woke_ui::parts::chart::{Chart, Hover, Line, Mark, Says, Scale, Side, chart, key};
use woke_ui::parts::bars::progress;
use woke_ui::parts::zoomable::{across, zoomable};
use woke_ui::parts::on;
use woke_ui::theme::*;

struct Stage { bars: Vec<Bar>, chart: Chart, price: Chart, part: Option<f32>, picture: Arc<RenderImage>, lit: Option<At>, big: bool }
impl Render for Stage {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (me, me2, me3) = (cx.entity(), cx.entity(), cx.entity());
        let points = self.price.lines[0].points.clone();
        let said = self.lit.map_or("Nothing pointed at".into(), |(r, i)| format!("bar {r}, block {i}"));
        let panel = |wide: f32| div().flex_none().w(px(wide)).bg(PANEL_SOLID).border_1().border_color(FRAME);
        div().size_full().bg(c(0x203040)).p(px(16.)).flex().gap(px(16.)).items_start()
            .child(panel(336.).flex().flex_col().gap(px(8.)).p(px(12.))
                .child(blocks("strips", &self.bars, self.lit, on(move |at, _, cx: &mut App| me.update(cx, |s, cx| { s.lit = at; cx.notify() }))))
                .child(div().num(XS).text_color(DIM).child(said))
                .child(chart("levels", self.chart.clone(), None))
                .child(div().flex().gap(px(12.)).child(key(&self.chart.lines[1], "Level")).child(key(&self.chart.lines[0], "Best run")))
                .child(chart("price", self.price.clone(), Some(Hover::points(self.part, on(move |p, _, cx: &mut App| me3.update(cx, |s, cx| { s.part = p; cx.notify() })), points, |p| Says::Price { when: format!("Dec {}", p.0).into(), prices: vec![format!("{:.0} c", p.1)], poe2: false }))))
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
fn levels(end: f64, top: i32) -> Vec<(f64, f64)> { std::iter::once((0., 1.)).chain((2..=top).map(|l| (end * (f64::from(l) / f64::from(top)).powf(1.7) * 0.98, f64::from(l)))).collect() }
fn picture(path: Option<&String>) -> Arc<RenderImage> {
    let mut p = match path {
        Some(p) => image::open(p).unwrap().into_rgba8(),
        None => image::RgbaImage::from_fn(1100, 640, |x, y| if x % 100 < 3 || y % 100 < 3 { image::Rgba([212, 166, 74, 255]) } else { image::Rgba([(x / 6) as u8, (y / 4) as u8, 60, 255]) }),
    };
    for p in p.chunks_exact_mut(4) { p.swap(0, 2) }
    Arc::new(RenderImage::new(vec![image::Frame::new(p)]))
}

pub fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (out, own) = (PathBuf::from(&args[2]), args.get(3).cloned());
    std::fs::create_dir_all(&out).unwrap();
    let text = Arc::new(gpui_renderer_wgpu::CosmicTextSystem::new("IBM Plex Sans"));
    let mut cx = HeadlessAppContext::with_platform(text, Arc::new(()), gpui_platform::current_headless_renderer);
    cx.update(|cx| { woke_ui::init(args[1].as_ref(), cx); woke_ui::look::set(woke_ui::look::Look::from_env(), cx) });
    let win = cx.open_window(size(px(1100.), px(560.)), |_, cx| cx.new(|_| Stage {
        bars: bars(), picture: picture(own.as_ref()), lit: None, big: false,
        part: None,
        chart: Chart {
            lines: vec![Line::other_steps(levels(15_400., 62), 15_400.), Line::steps(levels(12_700., 58), 12_700.)], scale: Scale::Whole(10.),
            marks: (1..10).map(|a| Mark { at: f64::from(a) * 1_320., label: "".into(), title: "".into(), ink: LINE_STRONG }).collect(),
            under: vec![(0., Side::Right, "0:00".into()), (15_400., Side::Left, "4:16:40".into())], ..Default::default()
        },
        price: Chart {
            lines: vec![Line::price((1..=24).map(|d| (f64::from(d), 100. + 30. * (f64::from(d) * 0.5).sin() + f64::from(d))).collect())],
            marks: vec![Mark { at: 6.4, label: "3.30.0c".into(), title: "3.30.0c Patch Notes".into(), ink: INFO }, Mark { at: 19., label: "3.30.0d".into(), title: "".into(), ink: INFO }],
            under: [1., 24., 12.].map(|d| (d, if d == 1. { Side::Right } else if d == 24. { Side::Left } else { Side::Middle }, format!("Dec {d}").into())).to_vec(),
            number: Rc::new(|v| format!("{v:.0}c").into()), ..Default::default()
        },
    })).unwrap();
    let at = |x: f32, y: f32| point(px(x), px(y));
    let to = |x: f32, y: f32| PlatformInput::MouseMove(MouseMoveEvent { position: at(x, y), ..Default::default() });
    let click = |x: f32, y: f32| vec![
        to(x, y),
        PlatformInput::MouseDown(MouseDownEvent { button: MouseButton::Left, position: at(x, y), click_count: 1, ..Default::default() }),
        PlatformInput::MouseUp(MouseUpEvent { button: MouseButton::Left, position: at(x, y), click_count: 1, ..Default::default() }),
    ];
    let wheel = PlatformInput::Scroll(ScrollEvent { position: at(500., 150.), delta: ScrollDelta::Pixels(point(px(-160.), px(-120.))), ..Default::default() });
    for (name, events) in [("start", vec![]), ("pointed", vec![to(200., 55.)]), ("price", vec![to(150., 420.)]), ("big", click(500., 150.)), ("scrolled", vec![wheel])] {
        for e in events {
            cx.update_window(win.into(), |_, w, cx| { w.dispatch_event(e, cx); }).unwrap();
            cx.run_until_parked();
        }
        cx.capture_screenshot(win.into()).unwrap().save(out.join(format!("{name}.png"))).unwrap();
    }
}
}
