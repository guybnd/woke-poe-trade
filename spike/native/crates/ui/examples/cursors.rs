//! The mouse's cursors at every display scale, in one picture: `cargo run -p woke-ui --example cursors -- <out.png>`.
use gpui::CursorStyle::*;
use woke_ui::cursors::{CLOSER, draw};

fn main() {
    let out = std::env::args().nth(1).expect("where to save it");
    let (styles, scales) = ([Arrow, PointingHand, ResizeLeftRight, ResizeUpDown, OpenHand, ClosedHand, CLOSER], [1., 1.25, 1.5, 2., 3.]);
    const CELL: u32 = 112;
    let mut sheet = image::RgbaImage::from_pixel(CELL * styles.len() as u32, CELL * scales.len() as u32, image::Rgba([46, 42, 38, 255]));
    for (row, scale) in scales.into_iter().enumerate() {
        for (col, style) in styles.into_iter().enumerate() {
            let p = draw(style, scale).expect("a drawing");
            let picture = image::RgbaImage::from_raw(p.side, p.side, p.rgba).expect("its pixels");
            image::imageops::overlay(&mut sheet, &picture, (col as u32 * CELL + 8) as i64, (row as u32 * CELL + 8) as i64);
        }
    }
    sheet.save(out).expect("saved");
}
