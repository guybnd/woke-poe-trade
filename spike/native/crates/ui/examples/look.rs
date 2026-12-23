//! Draws the kit off screen and saves a picture: `look <assets> <out.png> [poe2] [scale]`.
use gpui::*;
use woke_ui::art::{self, Set};
use woke_ui::text_input::{Field, well};
use woke_ui::theme::*;
use woke_ui::widgets::*;

struct Look { set: Set, min: Entity<Field>, max: Entity<Field> }

impl Render for Look {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let set = self.set;
        div().size_full().bg(c(0x203040)).p(px(30.)).child(
            div().relative().w(px(460.)).h_full().flex().flex_col().bg(PANEL_SOLID).border_1().border_color(c(0))
                .child(canvas(|_, _, _| (), move |b, _, w, _| {
                    if let Some(stone) = set.get("stone") {
                        let s = stone.size(0);
                        art::tile(w, &stone, b, (s.width.0 as f32, s.height.0 as f32), (-37., -23.));
                    }
                }).absolute().size_full())
                .child(div().h(px(40.)))
                .child(div().mx(px(27.)).mt(px(10.)).flex().flex_col().gap(px(8.))
                    .child(div().label(px(19.)).text_color(RARE).child("Body Armour"))
                    .child(div().flex().gap(px(6.)).child(chip("a", true).child("Not")).child(chip("b", false).child("Any")).child(button("c").child("Trade").child(icon('\u{f35d}', px(11.)))))
                    .child(div().flex().gap(px(2.))
                        .child(well(false).w(px(48.)).h(px(22.)).semibold().child(self.min.clone()))
                        .child(well(false).w(px(48.)).h(px(22.)).semibold().child(self.max.clone())))
                    .child(separator())
                    .child(div().label(LG).text_color(MAGIC).text_center().child("+120 to maximum Life"))
                    .child(div().num(MD).text_color(FG).child("1210  68  31 now")))
                .child(canvas(|_, _, _| (), move |b, _, w, _| {
                    if let Some(img) = set.get("frame") { art::frame(w, &img, b, 44., set.frame_width()) }
                    let bar = bounds(b.origin, size(b.size.width, px(40.)));
                    art::title_bar(w, set, bar);
                    art::crest(w, set, bounds(point(bar.center().x - px(32.), bar.origin.y + px(14.)), size(px(64.), px(10.))));
                }).absolute().size_full())
                .child(div().absolute().top(px(8.)).w_full().text_center().label(LG).text_color(c(0xf3e2bd)).child("Allflame"))
        )
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (assets, out) = (args[1].clone(), args[2].clone());
    let set = if args.iter().any(|a| a == "poe2") { Set::Poe2 } else { Set::Poe1 };
    gpui_platform::application().run(move |cx| {
        woke_ui::init(assets.as_ref(), cx);
        let opening = cx.open_window(WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds(point(px(0.), px(0.)), size(px(520.), px(420.))))),
            titlebar: None, focus: false, show: false, kind: WindowKind::PopUp, ..Default::default()
        }, move |w, cx| {
            let min = cx.new(|cx| Field::number("min", w, cx));
            min.update(cx, |f, cx| f.set("110", cx));
            let max = cx.new(|cx| Field::number("max", w, cx));
            cx.new(|_| Look { set, min, max })
        });
        cx.spawn(async move |cx| {
            let win: AnyWindowHandle = opening.await.unwrap().into();
            win.update(cx, |_, w, cx| { w.resize(size(px(520.), px(420.))); for f in cx.text_system().all_font_names().iter().filter(|f| f.contains("Awesome") || f.contains("Fontin") || *f == "Inter") { println!("{f}") } }).unwrap();
            cx.background_executor().timer(std::time::Duration::from_millis(100)).await;
            let img = win.update(cx, |_, w, cx| { w.draw(cx).clear(cx); w.render_to_image() }).unwrap().unwrap();
            img.save(&out).unwrap();
            println!("saved {out} {}x{}", img.width(), img.height());
            cx.update(|cx| cx.quit());
        }).detach();
    });
}
