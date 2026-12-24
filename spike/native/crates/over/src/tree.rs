//! The build on the game's passive tree and the atlas strategy on its atlas
//! tree. The page works out what is still to take and where the tree is; here
//! it is drawn, and moved along while the tree is dragged.
use gpui::{AnyElement, Bounds, FontWeight, Path, PathBuilder, PathStyle, Pixels, Rgba, Window, canvas, div, point, prelude::*, px, relative};
use gpui::{LineCap, StrokeOptions};
use crate::look::Places;
use serde_json::{Value, json};
use std::rc::Rc;
use woke_ui::theme::*;

/// Where the tree is on the game's picture, in its pixels.
#[derive(Clone, Copy)]
struct View { zoom: f32, ox: f32, oy: f32, width: f32 }
struct Stroke { colour: Rgba, lines: Vec<Line>, rings: Vec<[f32; 3]>, bold: bool, cross: bool }
enum Line { Straight([f32; 4]), /** Its centre, how far from it, and the angles. */ Arc([f32; 5]) }
struct Words { text: String, colour: Option<Rgba> }
struct Note { top: f32, line: Vec<Words>, under: Vec<Words>, bold: bool }
struct Marks { view: View, strokes: Rc<Vec<Stroke>>, note: Note, /** The game's tree is about to change. */ hidden: bool }

#[derive(Default)]
pub(crate) struct Trees { build: Option<Marks>, atlas: Option<Marks> }

/// A page's colour: `#rrggbb`, `rgb(…)` or `rgba(…)`.
fn colour(css: &str) -> Option<Rgba> {
    if let Some(hex) = css.strip_prefix('#') { return u32::from_str_radix(hex, 16).ok().filter(|_| hex.len() == 6).map(c) }
    let n: Vec<f32> = css.split_once('(')?.1.trim_end_matches(')').split(',').filter_map(|n| n.trim().parse().ok()).collect();
    let [r, g, b, ref a @ ..] = n[..] else { return None };
    Some(Rgba { r: r / 255., g: g / 255., b: b / 255., a: a.first().copied().unwrap_or(1.) })
}
fn numbers(v: &Value) -> Vec<f32> { v.as_array().into_iter().flatten().filter_map(|n| n.as_f64().map(|n| n as f32)).collect() }
fn each<'a>(v: &'a Value) -> impl Iterator<Item = &'a Value> { v.as_array().into_iter().flatten() }
fn words(v: &Value) -> Vec<Words> { each(v).map(|w| Words { text: w["text"].as_str().unwrap_or_default().into(), colour: w["colour"].as_str().and_then(colour) }).collect() }

fn marks(v: &Value) -> Option<Marks> {
    let n = |k: &str| v["view"][k].as_f64().map(|n| n as f32).filter(|n| n.is_finite());
    let view = View { zoom: n("zoom")?, ox: n("ox")?, oy: n("oy")?, width: n("width").filter(|w| *w > 0.)? };
    let strokes = each(&v["strokes"]).filter_map(|s| Some(Stroke {
        colour: colour(s["colour"].as_str()?)?,
        lines: each(&s["lines"]).filter_map(|l| { let l = numbers(l); l.clone().try_into().map(Line::Straight).or_else(|_| l.try_into().map(Line::Arc)).ok() }).collect(),
        rings: each(&s["rings"]).filter_map(|r| numbers(r).try_into().ok()).collect(),
        bold: s["bold"] == true, cross: s["cross"] == true,
    })).collect();
    let note = &v["note"];
    let note = Note { top: note["top"].as_f64().unwrap_or(0.2) as f32, line: words(&note["line"]), under: words(&note["under"]), bold: note["underBold"] == true };
    Some(Marks { view, strokes: Rc::new(strokes), note, hidden: false })
}

impl Trees {
    pub fn any(&self) -> bool { self.shown().next().is_some() }
    fn shown(&self) -> impl Iterator<Item = &Marks> { [&self.build, &self.atlas].into_iter().flatten().filter(|m| !m.hidden) }
    pub fn clear(&mut self) { *self = Trees::default() }
    /// What the page draws now, or that nothing is left. True: something changed.
    pub fn told(&mut self, what: &Value) -> bool {
        let place = match what["of"].as_str() { Some("build") => &mut self.build, Some("atlas") => &mut self.atlas, _ => return false };
        let had = place.is_some();
        *place = marks(&what["marks"]);
        had || place.is_some()
    }
    /// The drag and the wheel, straight from the screen reader: the page would be a step behind.
    pub fn heard(&mut self, event: &Value) -> bool {
        let place = match event["topic"].as_str() { Some("tree-overlay") => &mut self.build, Some("atlas-overlay") => &mut self.atlas, _ => return false };
        let Some(m) = place.as_mut().filter(|m| !m.hidden) else { return false };
        let d = &event["data"];
        match d["kind"].as_str() {
            Some("move") => { m.view.ox += d["dx"].as_f64().unwrap_or(0.) as f32; m.view.oy += d["dy"].as_f64().unwrap_or(0.) as f32 }
            Some("hide") => m.hidden = true,
            _ => return false,
        }
        true
    }
    /// For a test.
    pub fn says(&self) -> Value {
        let one = |m: &Option<Marks>| m.as_ref().filter(|m| !m.hidden).map(|m| {
            let (v, line) = (m.view, |w: &[Words]| w.iter().map(|w| w.text.as_str()).collect::<String>());
            json!({ "zoom": v.zoom, "ox": v.ox, "oy": v.oy, "width": v.width, "lines": m.strokes.iter().map(|s| s.lines.len()).sum::<usize>(), "rings": m.strokes.iter().map(|s| s.rings.len()).sum::<usize>(), "note": line(&m.note.line), "under": line(&m.note.under) })
        });
        json!({ "build": one(&self.build), "atlas": one(&self.atlas) })
    }
    pub fn draw(&self, places: &Places, wide: Pixels) -> Vec<AnyElement> { self.shown().flat_map(|m| [m.lines(), m.note(places, wide)]).collect() }
}

impl Marks {
    fn lines(&self) -> AnyElement {
        let (view, strokes) = (self.view, self.strokes.clone());
        canvas(|_, _, _| (), move |b, _, w, _| paint(b, view, &strokes, w)).absolute().inset_0().into_any_element()
    }
    /// The one mark of it that says its place: the lines come and go with it.
    fn note(&self, places: &Places, wide: Pixels) -> AnyElement {
        let n = &self.note;
        let say = |w: &Words| div().whitespace_nowrap().when_some(w.colour, |d, c| d.text_color(c)).child(w.text.clone());
        div().absolute().left_0().right_0().top(relative(n.top)).flex().justify_center().child(
            div().flex().flex_col().map(|d| if n.bold { d.items_start() } else { d.items_center() }).px(px(8.)).py(px(1.)).rounded(px(3.)).bg(ca(0x0a0a08, 0.85)).num(MD).line_height(MD * 1.4).bold().text_color(c(0x46d7ff))
                .child(div().flex().whitespace_nowrap().children(n.line.iter().map(say)))
                .children((!n.under.is_empty()).then(|| div().flex().flex_wrap().justify_center().gap_x(px(8.)).max_w(wide * 0.6)
                    .font_weight(if n.bold { FontWeight::SEMIBOLD } else { FontWeight::NORMAL }).children(n.under.iter().map(say))))
                .child(places.note_with(0., 0.)),
        ).into_any_element()
    }
}

/// How much wider than its line each layer of the dark edge is, and how dark:
/// together the soft shadow today's page has around it.
const EDGE: [(f32, f32); 4] = [(8., 0.05), (5.5, 0.1), (3., 0.18), (1., 0.25)];

fn paint(b: Bounds<Pixels>, view: View, strokes: &[Stroke], w: &mut Window) {
    // Sizes are in the screen's own pixels, as today's canvas has them.
    let scale = w.scale_factor();
    let k = b.size.width.as_f32() * scale / view.width;
    let z = view.zoom * k;
    let (wide, high) = (b.size.width.as_f32() * scale, b.size.height.as_f32() * scale);
    let at = |x: f32, y: f32| (x * z + view.ox * k, y * z + view.oy * k);
    let to = |(x, y): (f32, f32)| point(b.origin.x + px(x / scale), b.origin.y + px(y / scale));
    let off = |x: f32, y: f32, r: f32| x + r < 0. || y + r < 0. || x - r > wide || y - r > high;
    let mut draw = |width: f32, colour: Rgba, trace: &dyn Fn(&mut PathBuilder)| {
        let mut stroke = |width: f32, colour: Rgba| {
            let style = StrokeOptions { line_width: width / scale, line_cap: LineCap::Round, ..Default::default() };
            let mut p = PathBuilder::stroke(px(1.)).with_style(PathStyle::Stroke(style));
            trace(&mut p);
            if let Ok(p) = p.build() { w.paint_path(p as Path, colour) }
        };
        for (more, dark) in EDGE { stroke(width + more, ca(0, dark)) }
        stroke(width, colour);
    };
    for s in strokes {
        let lines: Vec<&Line> = s.lines.iter().filter(|l| match **l {
            Line::Straight([ax, ay, bx, by]) => { let (a, b) = (at(ax, ay), at(bx, by)); !off((a.0 + b.0) / 2., (a.1 + b.1) / 2., (a.0 - b.0).abs().max((a.1 - b.1).abs())) }
            Line::Arc([x, y, r, ..]) => { let p = at(x, y); !off(p.0, p.1, r * z) }
        }).collect();
        if !lines.is_empty() {
            draw((11. * z).max(2.5), s.colour, &|p| for l in &lines {
                match **l {
                    Line::Straight([ax, ay, bx, by]) => { p.move_to(to(at(ax, ay))); p.line_to(to(at(bx, by))) }
                    Line::Arc([x, y, r, from, end]) => { let mid = at(x, y); arc(p, mid, r * z, from, end, &to) }
                }
            });
        }
        let rings: Vec<(f32, f32, f32)> = s.rings.iter().map(|r| { let p = at(r[0], r[1]); (p.0, p.1, r[2] * 1.2 * z + 3.) }).filter(|r| !off(r.0, r.1, r.2)).collect();
        if !rings.is_empty() {
            draw((8. * z).max(2.) * if s.bold { 1.5 } else { 1. }, s.colour, &|p| for &(x, y, r) in &rings {
                arc(p, (x, y), r, 0., std::f32::consts::TAU, &to);
                if s.cross {
                    let d = r * 0.5;
                    p.move_to(to((x - d, y - d))); p.line_to(to((x + d, y + d)));
                    p.move_to(to((x + d, y - d))); p.line_to(to((x - d, y + d)));
                }
            });
        }
    }
}

/// Along a circle, a quarter turn at most per piece.
fn arc(p: &mut PathBuilder, (x, y): (f32, f32), r: f32, from: f32, end: f32, to: &dyn Fn((f32, f32)) -> gpui::Point<Pixels>) {
    let on = |a: f32| (x + r * a.cos(), y + r * a.sin());
    let n = ((end - from).abs() / std::f32::consts::FRAC_PI_2).ceil().max(1.);
    let step = (end - from) / n;
    let k = 4. / 3. * (step / 4.).tan() * r;
    p.move_to(to(on(from)));
    for i in 0..n as usize {
        let (a, b) = (from + step * i as f32, from + step * (i + 1) as f32);
        let (s, e) = (on(a), on(b));
        p.cubic_bezier_to(to(e), to((s.0 - k * a.sin(), s.1 + k * a.cos())), to((e.0 + k * b.sin(), e.1 - k * b.cos())));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_pages_colours() {
        assert_eq!(colour("#f0a040"), Some(c(0xf0a040)));
        let red = colour("rgba(235, 64, 52, 0.95)").unwrap();
        assert_eq!((red.r, red.a), (235. / 255., 0.95));
        assert_eq!(colour("rgb(70, 215, 255)").map(|c| c.a), Some(1.));
        assert_eq!(colour("#zzz"), None);
    }
}
