//! The strip, the tiles and the small bars off screen, on Linux, as one picture:
//! `charts <assets> <out.png>`; LOOK_SET as in LOOK.md. The numbers are made up.
#[cfg(not(target_os = "linux"))]
fn main() {}
#[cfg(target_os = "linux")]
fn main() { linux::main() }
#[cfg(target_os = "linux")]
mod linux {
use gpui::*;
use woke_ui::parts::{bars, look::*, on, spark::{self, Level, Moment, Spark}, strip::{self, Fill, Mark, Part}, tiles::{self, Tile}};

struct Page;
impl Page {
    fn night(maps: usize, picked: Option<usize>, id: &'static str) -> AnyElement {
        let mut parts = vec![];
        for i in 0..maps {
            parts.push(Part { long: 120. + (i * 97 % 240) as f64, fill: Fill::Full(ACCENT), tip: format!("Map {i}").into(), opens: true });
            let fill = match i % 7 { 3 => Fill::Faint, 5 => Fill::Nothing, _ => Fill::Ticks };
            parts.push(Part { long: 30. + (i * 53 % 90) as f64, fill, tip: "Out of maps".into(), opens: false });
        }
        let all: f64 = parts.iter().map(|p| p.long).sum();
        strip::strip(id, parts, vec![Mark { at: all * 0.31, ink: DOWN }, Mark { at: all * 0.8, ink: DOWN }], picked, Some(on(|_, _, _| ())))
    }
}
impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let name = |t: &'static str| div().mt(px(8.)).num(XS).text_color(DIM).child(t);
        let week = [40., 42., 41., 47., 52., 50., 55.];
        let row = |v: Option<f64>, r| div().flex().gap(px(8.)).child(div().w(px(110.)).child(bars::whisker(v, r, bars::scale([-20., 96.])))).child(div().num(XS).text_color(FG).child(v.map_or("\u{2014}".into(), |v| format!("{v}"))));
        div().size_full().bg(PANEL_SOLID).text_color(FG).p(px(16.)).flex().flex_col().gap(px(8.))
            .child(name("strip: a night, one map picked")).child(Page::night(14, Some(6), "night"))
            .child(name("strip: 300 maps")).child(Page::night(300, None, "long"))
            .child(name("tiles")).child(tiles::tiles("tiles", 5, vec![
                Tile::new("Profit", "+4.2 div").ink(UP).tip("From stash reads"), Tile::new("Per hour", "1.6 div"), Tile::new("Per map", "+31c").ink(UP), Tile::new("Avg map", "3:41"), Tile::new("Maps/h", "11.4"),
                Tile::new("Hideout", "31m"), Tile::none("Other"), Tile::none("AFK"), Tile::new("Break", "12:08"), Tile::new("Deaths", "2").ink(DOWN)]))
            .child(name("cells")).child(tiles::cells("cells", vec![Tile::new("Profit per kill", "82c").big().ink(UP), Tile::new("Entry", "55c"), Tile::new("Kills", "14"), Tile::none("Vaults")]))
            .child(name("share")).child(div().w(px(200.)).flex().flex_col().gap(px(8.)).child(bars::share(0.27, UP, Some(0.4))).child(bars::share(0.72, WARN, Some(0.4))).child(bars::share(0.5, ACCENT, None)))
            .child(name("pace: quicker, slower, as usual")).child(div().flex().gap(px(20.)).children([(-0.7, UP), (0.4, WARN), (0., DIM)].map(|(by, ink)| div().w(px(40.)).child(bars::pace(by, ink)))))
            .child(name("whisker")).child(row(Some(62.), Some((38., 96.)))).child(row(Some(-12.), Some((-20., 5.)))).child(row(Some(30.), None)).child(row(None, None))
            .child(name("spark, marked")).child(div().flex().gap(px(24.)).h(px(18.))
                .child(div().w(px(62.)).child(spark::spark(&week, UP)))
                .child(div().w(px(62.)).child(spark::marked("s1", Spark { values: week.iter().rev().copied().collect(), ..Default::default() })))
                .child(div().w(px(120.)).child(spark::marked("s2", Spark { values: week.to_vec(), times: vec![0., 1., 2., 3., 7., 8., 9.], moments: vec![Moment { at: 5., tip: "Patch".into(), seen: false }], levels: vec![Level { at: 48., tip: "Alert".into() }] }))))
    }
}

pub fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (assets, out) = (args[1].clone(), args[2].clone());
    let text = std::sync::Arc::new(gpui_renderer_wgpu::CosmicTextSystem::new("IBM Plex Sans"));
    let mut cx = HeadlessAppContext::with_platform(text, std::sync::Arc::new(()), gpui_platform::current_headless_renderer);
    cx.update(|cx| { woke_ui::init(assets.as_ref(), cx); woke_ui::look::set(woke_ui::look::Look::from_env(), cx) });
    let all = size(px(520.), px(if text_scale() > 1.2 { 900. } else { 760. }));
    let w = cx.open_window(all, |_, cx| cx.new(|_| Page)).unwrap();
    cx.run_until_parked();
    cx.capture_screenshot(w.into()).unwrap().save(out).unwrap();
}
}
