//! The Style tab: every label's look at once, with samples of your filter,
//! and the presets about looks (LookPage.vue, LookStrip.vue, PresetsTab.vue).
use super::PageCx;
use crate::look::*;
use crate::parts::bits::{COLOURS, ghost, info, toggle};
use crate::parts::choose::number_box;
use crate::parts::label::label;
use crate::parts::on;
use crate::parts::slider::{Range, slider};
use gpui::{AnyElement, AnyView, App, Context, Div, SharedString, Task, Window, div, prelude::*, px};
use std::sync::Arc;
use std::time::Duration;
use woke_loot::act;
use woke_loot::doc::{Action, Visibility};
use woke_loot::js;
use woke_loot::label_look::{self, LabelLook};
use woke_loot::matcher::{Facts, Matcher};
use woke_loot::presets::{Presets, Volume};
use woke_loot::style::{self, Colour, Patch};
use woke_ui::widgets::tip;

pub fn view(p: &PageCx, _: &mut Window, cx: &mut App) -> AnyView { let p = p.clone(); cx.new(|cx| Style::new(p, cx)).into() }

/// Size, background, colour, volume: name, range and hint.
const SLIDERS: [(&str, f64, f64, &str); 4] = [
    ("Text size", 50., 150., "Every label's text size"), ("Background", 0., 100., "How see-through label backgrounds are"),
    ("Colour", 0., 150., "Muted to vivid, the same for every rule"), ("Volume", 5., 100., "Every drop sound (the Drop sound volume preset)"),
];
const SWAPS: [(&str, &str); 4] = [("Green", "Blue"), ("Brown", "Yellow"), ("Red", "Orange"), ("Pink", "Purple")];

fn set_to(p: &Presets) -> [f64; 4] {
    let l = &p.look;
    let on = |v: f64| if l.on { v } else { 100. };
    [on(l.size), on(l.background), on(l.colour), if p.volume.on { p.volume.percent } else { 100. }]
}
fn put(p: &mut Presets, d: [f64; 4]) {
    p.look = LabelLook { on: d[..3].iter().any(|n| *n != 100.), size: d[0], background: d[1], colour: d[2] };
    // 100% is the preset off; any other value keeps it on.
    if d[3] != set_to(p)[3] { p.volume = if d[3] < 100. { Volume { on: true, percent: d[3] } } else { Volume { on: false, percent: p.volume.percent } } }
}

/// A sample drop as your rules have it, before the strip.
#[derive(Clone)]
struct Sample { name: &'static str, visibility: Visibility, own: Vec<Action>, theirs: bool, plain: [f64; 3] }
impl Sample {
    fn all(doc: &woke_loot::doc::Doc, game: woke_loot::tuning::Game) -> Vec<Sample> {
        let m = Matcher::new(game, doc);
        let coin = [170., 158., 130.];
        [("Divine Orb", "Stackable Currency", "Divine Orb", "Normal", coin), ("Chaos Orb", "Stackable Currency", "Chaos Orb", "Normal", coin), ("Orb of Alteration", "Stackable Currency", "Orb of Alteration", "Normal", coin),
            ("Headhunter", "Belts", "Leather Belt", "Unique", [175., 96., 37.]), ("Sapphire Ring", "Rings", "Sapphire Ring", "Rare", [255., 255., 119.])].into_iter().map(|(name, class, base, rarity, plain)| {
            let coin = class == "Stackable Currency";
            let some = |b: bool| Some(b);
            let facts = Facts {
                name: name.into(), item_class: Some(class.into()), base_type: Some(base.into()), rarity: Some(rarity.into()), item_level: Some(if rarity == "Rare" { 84. } else { 83. }), area_level: Some(83.), quality: Some(0.),
                stack_size: coin.then_some(1.), width: (!coin).then_some(if rarity == "Unique" { 2. } else { 1. }), height: (!coin).then_some(1.), socket_groups: Some(vec![]), identified: some(coin), corrupted: some(false), mirrored: some(false),
                ..Facts::default()
            };
            let hit = m.find(&facts);
            Sample { name, visibility: hit.visibility, own: hit.own_actions().into_iter().cloned().collect(), theirs: !hit.rule.is_some_and(|b| b.kind.starts_with("woke->")), plain }
        }).collect()
    }
    fn look(&self, d: [f64; 4], bigger: Option<f64>) -> Patch {
        let mut acts = self.own.clone();
        let hidden = self.visibility == Visibility::Hide;
        // What the save adds for a label with no size or ground of its own.
        if !acts.iter().any(|a| a.key == "SetFontSize") { acts.insert(0, act!("SetFontSize", 32.0)) }
        if !hidden && !acts.iter().any(|a| a.key == "SetBackgroundColor") { acts.push(act!("SetBackgroundColor", "0", "0", "0", 240.0)) }
        let look = LabelLook { on: true, size: d[0], background: d[1], colour: d[2] };
        let mut out = style::read(&label_look::drawn(&acts, &look, bigger.filter(|_| self.theirs && !hidden)));
        out.text = out.text.or(Some(Colour::new(self.plain, 255.)));
        out
    }
}

struct Style { p: PageCx, draft: [f64; 4], beat: usize, waits: bool, samples: Vec<Sample>, of: usize, job: Option<Task<()>> }
impl Style {
    fn new(p: PageCx, cx: &mut Context<Self>) -> Style {
        cx.observe(&p.filter, |this, _, cx| this.read(cx)).detach();
        let mut out = Style { p, draft: [100.; 4], beat: 0, waits: false, samples: vec![], of: 0, job: None };
        out.read(cx);
        out
    }
    fn read(&mut self, cx: &mut Context<Self>) {
        cx.notify();
        let f = self.p.filter.read(cx);
        if !self.waits { self.draft = set_to(&f.cfg.presets) }
        let Some(b) = f.built.clone() else { return };
        let (at, game) = (Arc::as_ptr(&b) as usize, f.game);
        if self.of == at { return }
        self.of = at;
        let work = cx.background_spawn(async move { Sample::all(&b.doc, game) });
        self.job = Some(cx.spawn(async move |this, cx| { let s = work.await; let _ = this.update(cx, |this, cx| { this.samples = s; cx.notify() }); }));
    }
    fn edit(&self, cx: &mut Context<Self>, f: impl FnOnce(&mut Presets)) { self.p.filter.update(cx, |x, cx| x.edit(cx, |c| f(&mut c.presets))) }
    fn moved(&mut self, i: usize, v: f64, cx: &mut Context<Self>) {
        self.draft[i] = v;
        self.beat += 1;
        self.waits = true;
        // Holds on to the page, so leaving mid-wait still saves.
        let (mine, me) = (self.beat, cx.entity());
        cx.spawn(async move |_, cx| {
            cx.background_executor().timer(Duration::from_millis(250)).await;
            let _ = me.update(cx, |this, cx| if this.beat == mine { this.save(cx) });
        }).detach();
        cx.notify();
    }
    fn save(&mut self, cx: &mut Context<Self>) {
        self.waits = false;
        let d = self.draft;
        if set_to(&self.p.filter.read(cx).cfg.presets) != d { self.edit(cx, |p| put(p, d)) }
    }
    fn strip(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let me = cx.entity();
        let mut d = self.draft;
        let sliders: Vec<AnyElement> = SLIDERS.iter().enumerate().map(|(i, (name, min, max, says))| {
            let me = me.clone();
            let (now, track) = slider(SharedString::from(format!("look-{i}")), self.draft[i], Range { min: *min, max: *max, step: 5. }, false, on(move |n, _, cx: &mut App| me.update(cx, |t, cx| t.moved(i, n, cx))), window, cx);
            d[i] = now;
            div().id(*name).flex().items_center().gap(px(6.)).text_color(DIM).child(*name).child(div().w(px(104.)).flex().child(track))
                .child(div().min_w(px(38.)).flex().justify_end().text_color(if now == 100. { FAINT } else { FG }).child(format!("{}%", js::num(now)))).tooltip(tip(*says)).into_any_element()
        }).collect();
        let b = &self.p.filter.read(cx).cfg.presets.bigger;
        let floor = b.on.then_some(b.size);
        let any = d.iter().any(|n| *n != 100.);
        div().flex().flex_none().flex_col().gap(px(6.)).px(px(10.)).pt(px(6.)).pb(px(8.)).border_b_1().border_color(LINE).bg(PANEL_2)
            .child(div().flex().flex_wrap().items_center().gap_x(px(14.)).gap_y(px(4.)).num(SM).child(div().semibold().child("Look")).children(sliders)
                .child(info("look-info", "Applies to every rule when the filter is written: NeverSink's, your own, presets and the safety net.\n- **Size** stays between 18 and 45.\n- **Colour** makes every label more muted or more vivid by the same amount, so tiers still read apart.\n\nRule editors show each rule's own style, before this strip."))
                .child(div().flex_1()).when(any, |x| x.child(ghost("look-reset").child(icon('\u{f0e2}', XS)).child("Reset").tooltip(tip("Every slider back to 100%")).on_click(cx.listener(|this, _, _, cx| { this.beat += 1; this.draft = [100.; 4]; this.save(cx); cx.notify() })))))
            .child(div().flex().flex_wrap().items_center().gap_x(px(12.)).gap_y(px(6.)).min_h(px(36.)).px(px(8.)).py(px(6.)).rounded(px(2.)).bg(WELL).overflow_hidden()
                .children(self.samples.iter().map(|s| label(s.name, &s.look(d, floor), 1.15, s.visibility == Visibility::Hide))))
            .into_any_element()
    }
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
        let strip = self.strip(window, cx);
        let size_box = number_box("bigger-size", size, 64., num(|v| (v.fract() == 0. && (25. ..=45.).contains(&v)).then_some(v), |p, v| p.bigger.size = v), window, cx);
        let volume_box = number_box("volume-percent", percent, 56., num(|v| (5. ..=100.).contains(&v).then(|| js::round(v)), |p, v| p.volume.percent = v), window, cx);
        let ink = |n: &str| COLOURS.iter().find(|c| c.0 == n).map_or(FG, |c| c.1);
        let dot = |n: &'static str| div().flex().items_center().gap(px(4.)).child(div().size(px(8.)).rounded_full().bg(ink(n))).child(n);
        div().id("style").size_full().overflow_y_scroll().flex().flex_col().gap(px(8.)).px(px(10.)).pt(px(8.)).pb(px(12.)).child(strip)
            .child(card().child(div().flex().items_center().gap(px(8.)).child(toggle("bigger", bigger, "Bigger labels: never smaller than", edit(|p, v| p.bigger.on = v))).child(size_box)
                .child(label("Orb of Alteration", &Patch { font_size: Some(size), ..Patch::default() }, 1., false))))
            .child(card().child(div().flex().child(toggle("blind", blind, "Colour-blind safe beams and map icons", edit(|p, v| p.colour_blind.on = v))))
                .child(div().flex().items_center().gap(px(8.)).num(XS).text_color(DIM).children(SWAPS.map(|(from, to)| div().flex().items_center().gap(px(4.)).child(dot(from)).child(icon('\u{f061}', XS).text_color(FAINT)).child(dot(to))))))
            .child(card().child(div().flex().items_center().gap(px(8.)).child(toggle("volume", volume, "Drop sound volume", edit(|p, v| p.volume.on = v))).child(volume_box).child(div().num(SM).text_color(DIM).child("%"))
                .child(info("volume-info", "Every alert sound at this share of its volume. Works with quiet mode."))))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sliders_and_the_presets_behind_them() {
        let mut p = woke_loot::compose::Config::fresh(woke_loot::tuning::Game::Poe1).presets;
        assert_eq!(set_to(&p), [100.; 4]);
        put(&mut p, [120., 100., 80., 55.]);
        assert!(p.look.on && p.volume.on);
        assert_eq!(set_to(&p), [120., 100., 80., 55.]);
        put(&mut p, [100.; 4]);
        // Off, with the volume you had kept for next time.
        assert!(!p.look.on && !p.volume.on && p.volume.percent == 55.);
    }
    #[test]
    fn a_sample_gets_what_the_save_adds() {
        let s = Sample { name: "Chaos Orb", visibility: Visibility::Show, own: vec![], theirs: true, plain: [170., 158., 130.] };
        let l = s.look([50., 50., 100., 100.], None);
        assert_eq!((l.font_size, l.background), (Some(18.), Some(Colour::new([0.; 3], 120.))));
        assert_eq!(s.look([50., 50., 100., 100.], Some(36.)).font_size, Some(36.));
        assert_eq!(s.look([150., 100., 100., 100.], None).font_size, Some(45.));
    }
}
