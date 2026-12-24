//! How far along something is: a thin line that fills with gold.
use super::look::*;
use crate::places::spot;
use gpui::{Div, div, prelude::*, px, relative};

/// `part` from 0 to 1. As wide as its parent, 4 high.
pub fn progress(part: f32) -> Div {
    let part = if part.is_finite() { part.clamp(0., 1.) } else { 0. };
    div().relative().flex_none().w_full().h(px(4.)).bg(LINE).rounded(px(2.)).overflow_hidden()
        .children(spot(|| format!("progress {}", (part * 100.).round())))
        .child(div().h_full().w(relative(part)).bg(ACCENT))
}
