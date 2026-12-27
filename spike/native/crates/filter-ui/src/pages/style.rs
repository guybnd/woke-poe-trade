//! Look & sound: settings for the whole filter, not one class (LookPage.vue,
//! PresetsTab.vue).
use woke_ui::places::Placed as _;
use super::PageCx;
use crate::look::*;
use crate::parts::bits::{COLOURS, info, toggle};
use crate::parts::choose::number_box;
use crate::parts::label::label;
use crate::parts::on;
use gpui::{AnyView, App, Context, Div, Window, div, prelude::*, px};
use woke_loot::js;
use woke_loot::label_look::LabelLook;
use woke_loot::presets::Presets;
use woke_loot::style::Patch;
use woke_ui::widgets::{button, tip};

pub fn view(p: &PageCx, _: &mut Window, cx: &mut App) -> AnyView {
    let p = p.clone();
    cx.new(|cx| { cx.observe(&p.filter, |_, _, cx| cx.notify()).detach(); Style { p } }).into()
}

const SWAPS: [(&str, &str); 4] = [("Green", "Blue"), ("Brown", "Yellow"), ("Red", "Orange"), ("Pink", "Purple")];

/// Sliders over the whole filter were set here once. They keep their values,
/// so nobody's labels change by themselves, until you put them back.
fn old_look(l: &LabelLook) -> Option<String> {
    let set = [("text size", l.size), ("background", l.background), ("colour", l.colour)];
    l.changes().then(|| set.iter().filter(|x| x.1 != 100.).map(|(k, v)| format!("{k} {}%", js::num(*v))).collect::<Vec<_>>().join(", "))
}

struct Style { p: PageCx }
impl Style {
    fn edit(&self, cx: &mut Context<Self>, f: impl FnOnce(&mut Presets)) { self.p.filter.update(cx, |x, cx| x.edit(cx, |c| f(&mut c.presets))) }
}
fn card() -> Div { div().flex().flex_none().flex_col().gap(px(6.)).px(px(10.)).py(px(8.)).bg(PANEL_2).rounded(px(2.)) }
impl Render for Style {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = &self.p.filter.read(cx).cfg.presets;
        let (bigger, size, blind, volume, percent) = (p.bigger.on, p.bigger.size, p.colour_blind.on, p.volume.on, p.volume.percent);
        let me = cx.entity();
        let edit = |f: fn(&mut Presets, bool)| { let me = me.clone(); on(move |v: bool, _: &mut Window, cx: &mut App| me.update(cx, |t, cx| t.edit(cx, |p| f(p, v)))) };
        // A number out of range is left as it was.
        let num = |ok: fn(f64) -> Option<f64>, f: fn(&mut Presets, f64)| { let me = me.clone(); on(move |v: f64, _: &mut Window, cx: &mut App| me.update(cx, |t, cx| match ok(v) { Some(v) => t.edit(cx, |p| f(p, v)), None => cx.notify() })) };
        let old = old_look(&p.look).map(|says| div().flex().flex_none().flex_wrap().items_center().gap(px(8.)).px(px(10.)).py(px(8.)).bg(PANEL_2).rounded(px(2.)).body(SM)
            .child(format!("Every label still follows sliders you set earlier: {says}."))
            .child(button("look-reset").child(icon('\u{f0e2}', XS)).child(div().pl(px(5.)).child("Back to 100%")).tooltip(tip("Drop these: every label as its own step, section and rule say")).on_click(cx.listener(|this, _, _, cx| this.edit(cx, |p| p.look = LabelLook { on: false, size: 100., background: 100., colour: 100. })))));
        let size_box = number_box("bigger-size", woke_ui::steps::Steps::within(25., 45.).at(size), 64., num(|v| (v.fract() == 0. && (25. ..=45.).contains(&v)).then_some(v), |p, v| p.bigger.size = v), window, cx);
        let volume_box = number_box("volume-percent", woke_ui::steps::Steps::within(5., 100.).at(percent), 56., num(|v| (5. ..=100.).contains(&v).then(|| js::round(v)), |p, v| p.volume.percent = v), window, cx);
        let ink = |n: &str| COLOURS.iter().find(|c| c.0 == n).map_or(FG, |c| c.1);
        let dot = |n: &'static str| div().flex().items_center().gap(px(4.)).child(div().size(px(8.)).rounded_full().bg(ink(n))).child(n);
        div().placed("style").size_full().overflow_y_scroll().flex().flex_col().gap(px(8.)).px(px(10.)).pt(px(8.)).pb(px(12.)).children(old)
            .child(card().child(div().flex().items_center().gap(px(8.)).child(toggle("bigger", bigger, "Bigger labels: never smaller than", edit(|p, v| p.bigger.on = v))).child(size_box)
                .child(label("Orb of Augmentation", &Patch { font_size: Some(size), ..Patch::default() }, 1., false))))
            .child(card().child(div().flex().child(toggle("blind", blind, "Colour-blind safe beams and map icons", edit(|p, v| p.colour_blind.on = v))))
                .child(div().flex().items_center().gap(px(8.)).body(XS).text_color(DIM).children(SWAPS.map(|(from, to)| div().flex().items_center().gap(px(4.)).child(dot(from)).child(icon('\u{f061}', XS).text_color(FAINT)).child(dot(to))))))
            .child(card().child(div().flex().items_center().gap(px(8.)).child(toggle("volume", volume, "Drop sound volume", edit(|p, v| p.volume.on = v))).child(volume_box).child(div().body(SM).text_color(DIM).child("%"))
                .child(info("volume-info", "Every alert sound at this share of its volume."))))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sliders_from_before_in_words() {
        let look = |on, size, colour| LabelLook { on, size, background: 100., colour };
        assert_eq!(old_look(&look(true, 120., 80.)).as_deref(), Some("text size 120%, colour 80%"));
        assert_eq!((old_look(&look(false, 120., 80.)), old_look(&look(true, 100., 100.))), (None, None));
    }
}
