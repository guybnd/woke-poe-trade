//! A rank's mark on Base ranks (RankGlyph.vue): exotic stars, numbered
//! hexagons, a dashed one for no rank, a cross for Never, a figure for Build.
use crate::base_ranks::Lane;
use crate::look::*;
use gpui::{AnyElement, PathBuilder, Rgba, canvas, div, point, prelude::*, px};

const STAR: &[(f32, f32)] = &[(8., 1.), (10., 6.), (15., 6.2), (11., 9.6), (12.4, 15.), (8., 11.8), (3.6, 15.), (5., 9.6), (1., 6.2), (6., 6.)];
const STAR2: &[(f32, f32)] = &[(8., 1.8), (9.8, 6.4), (14.4, 6.6), (10.8, 9.7), (12., 14.3), (8., 11.4), (4., 14.3), (5.2, 9.7), (1.6, 6.6), (6.2, 6.4)];
const HEX: &[(f32, f32)] = &[(8., 1.), (14.5, 4.7), (14.5, 11.3), (8., 15.), (1.5, 11.3), (1.5, 4.7)];
const DASH: &[(f32, f32)] = &[(8., 1.5), (14., 5.), (14., 11.), (8., 14.5), (2., 11.), (2., 5.)];

/// None is Build's figure.
pub fn rank_glyph(lane: Option<Lane>, ink: Rgba) -> AnyElement {
    let number = match lane { Some(Lane::R1) => Some("1"), Some(Lane::R2) => Some("2"), Some(Lane::R3) => Some("3"), _ => None };
    // Lines, how thick (0 fills), and whether each closes.
    let shapes: Vec<(Vec<(f32, f32)>, f32, bool)> = match lane {
        Some(Lane::Top) => vec![(STAR.to_vec(), 0., true)],
        Some(Lane::Exotic) => vec![(STAR2.to_vec(), 1.4, true)],
        Some(Lane::R1 | Lane::R2 | Lane::R3) => vec![(HEX.to_vec(), 0., true)],
        // Each side in two dashes.
        Some(Lane::None) => (0..DASH.len()).flat_map(|i| {
            let (a, b) = (DASH[i], DASH[(i + 1) % DASH.len()]);
            let at = move |t: f32| (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
            [(vec![at(0.), at(0.3)], 1.2, false), (vec![at(0.54), at(0.84)], 1.2, false)]
        }).collect(),
        Some(Lane::Never) => vec![(vec![(3.5, 3.5), (12.5, 12.5)], 2., false), (vec![(12.5, 3.5), (3.5, 12.5)], 2., false)],
        None => vec![((0..12).map(|i| { let a = i as f32 * std::f32::consts::TAU / 12.; (8. + 2.4 * a.cos(), 4. + 2.4 * a.sin()) }).collect(), 0., true), (vec![(3.5, 15.), (4.7, 8.5), (11.3, 8.5), (12.5, 15.)], 1.6, false), (vec![(8., 8.5), (8., 15.)], 1.6, false)],
    };
    div().relative().flex_none().size(px(14.)).child(canvas(|_, _, _| (), move |b, _, w, _| for (line, thick, close) in &shapes {
        let k = f32::from(b.size.width) / 16.;
        let mut p = if *thick > 0. { PathBuilder::stroke(px(thick * k)) } else { PathBuilder::fill() };
        for (i, (x, y)) in line.iter().enumerate() { let at = b.origin + point(px(x * k), px(y * k)); if i == 0 { p.move_to(at) } else { p.line_to(at) } }
        if *close { p.close() }
        if let Ok(p) = p.build() { w.paint_path(p, gpui::Hsla::from(ink)) }
    }).size_full())
        .children(number.map(|n| div().absolute().top_0().left_0().size_full().flex().items_center().justify_center().num(px(8.5)).line_height(px(14.)).bold().text_color(c(0x1a1208)).child(n))).into_any_element()
}
