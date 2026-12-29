//! Where the item under the mouse is, to outline it. The game paints the slot of the item under
//! the mouse dark green, and no other: its box is as far as that green goes. An item's art may
//! cut the green in pieces, so they are put together again, and the box has to be one an item
//! can have. Without such a box (a chat link, a trade window) there is no answer.
use crate::Game;
use crate::art::{BIGGEST, Square};
use crate::image::{Image, Rect};

/// A piece smaller than this part of a cell is noise.
const LEAST: f64 = 0.002;
/// So far off whole cells a box may be, per cell.
const OFF: f64 = 0.05;
/// The game's cells, as parts of the backpack's: a quad tab has the smallest, and the tabs for one kind of item
/// each their own (essences 0.78, the middle of the currency tab 0.81, maps 0.91).
const CELLS: std::ops::RangeInclusive<f64> = 0.42..=1.12;

fn green([b, g, r]: [u8; 3]) -> bool { (12..90).contains(&g) && g >= r.max(b).saturating_add(8) }

struct Piece { many: usize, x0: i32, y0: i32, x1: i32, y1: i32 }
/// The green pieces of the picture, those nearest to the mouse first.
fn pieces(on: &[bool], w: i32, h: i32, least: usize, (mx, my): (i32, i32)) -> Vec<Piece> {
    let (mut seen, mut todo, mut all) = (vec![false; on.len()], vec![], vec![]);
    for start in 0..on.len() {
        if !on[start] || seen[start] { continue }
        seen[start] = true;
        todo.push(start);
        let mut p = Piece { many: 0, x0: w, y0: h, x1: 0, y1: 0 };
        while let Some(i) = todo.pop() {
            let (x, y) = (i as i32 % w, i as i32 / w);
            p = Piece { many: p.many + 1, x0: p.x0.min(x), y0: p.y0.min(y), x1: p.x1.max(x), y1: p.y1.max(y) };
            for (x, y) in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
                if x < 0 || y < 0 || x >= w || y >= h { continue }
                let n = (y * w + x) as usize;
                if on[n] && !seen[n] { seen[n] = true; todo.push(n) }
            }
        }
        if p.many >= least { all.push(p) }
    }
    let far = |p: &Piece| { let (x, y) = ((p.x0 - mx).max(mx - p.x1).max(0), (p.y0 - my).max(my - p.y1).max(0)); x * x + y * y };
    all.sort_by_key(far);
    all
}
/// Whole cells wide and high, in a size the game draws cells at.
fn cells(r: Rect, cell: f64) -> Option<f64> {
    (1..=BIGGEST.0).map(|n| r.w as f64 / n as f64).filter(|c| CELLS.contains(&(c / cell)))
        .find(|c| (1..=BIGGEST.1).any(|n| (r.h as f64 / c - n as f64).abs() <= OFF * n as f64))
}
/// The item's box on the picture.
pub fn find(img: &Image, mouse: (i32, i32), cell: f64) -> Option<Rect> {
    let on: Vec<bool> = (0..img.h).flat_map(|y| img.row(y).iter().map(|p| green([p[0], p[1], p[2]]))).collect();
    let corner = |x0: i32, y0: i32, side: i32| {
        let many = (y0..y0 + side).flat_map(|y| (x0..x0 + side).map(move |x| (x, y))).filter(|(x, y)| on[(y * img.w + x) as usize]).count() as i32;
        many * 6 >= side * side
    };
    let (mut all, mut found) = (None::<Rect>, None);
    for p in pieces(&on, img.w, img.h, (LEAST * cell * cell).max(4.) as usize, mouse) {
        let (x0, y0, x1, y1) = all.map_or((p.x0, p.y0, p.x1 + 1, p.y1 + 1), |a| (a.x.min(p.x0), a.y.min(p.y0), a.right().max(p.x1 + 1), a.bottom().max(p.y1 + 1)));
        let r = Rect { x: x0, y: y0, w: x1 - x0, h: y1 - y0 };
        all = Some(r);
        let on_it = (x0 - 3..=x1 + 3).contains(&mouse.0) && (y0 - 3..=y1 + 3).contains(&mouse.1);
        let Some(c) = cells(r, cell).filter(|_| on_it) else { continue };
        // One corner may lie under a number or the art.
        let side = ((c * 0.14) as i32).clamp(3, r.w.min(r.h));
        let corners = [(x0, y0), (x1 - side, y0), (x0, y1 - side), (x1 - side, y1 - side)].into_iter().filter(|(x, y)| corner(*x, *y, side)).count();
        if corners >= 3 { found = Some(r) }
    }
    found
}
/// The same on the screen. `mouse`: in screen pixels, as is the answer.
pub fn item_at(game: &dyn Game, mouse: (i32, i32)) -> Option<Rect> {
    let Square { img, mouse: on, cell } = Square::around(game, mouse)?;
    find(&img, on, cell).map(|r| Rect { x: r.x + mouse.0 - on.0, y: r.y + mouse.1 - on.1, ..r })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A dark blue picture with a green box, and art over most of it that leaves its corners.
    fn slot(r: Rect, green: bool) -> Image {
        let (w, h) = (320, 600);
        let mut data = vec![];
        for y in 0..h { for x in 0..w {
            let inside = x >= r.x && y >= r.y && x < r.right() && y < r.bottom();
            let art = ((x - r.x) as f64 / r.w as f64 - 0.5).abs() + ((y - r.y) as f64 / r.h as f64 - 0.5).abs() < 0.7;
            data.extend(match (inside, art) { (false, _) => [30, 6, 6, 255], (true, true) => [90, 120, 160, 255], (true, false) => if green { [5, 24, 5, 255] } else { [30, 6, 6, 255] } });
        } }
        Image { w, h, data: data.into() }
    }

    /// The boots of the real game (PoE 2, 1440 high), with the white circle of before still on them.
    #[test]
    fn it_is_found_on_the_real_game() {
        let img = crate::picture::decode(include_bytes!("../../../../../testing/fixtures/screens/item-under-mouse-poe2.png"), 1 << 20).ok().unwrap();
        assert_eq!(find(&img, (102, 167), 1440. * crate::art::CELL), Some(Rect { x: 30, y: 28, w: 141, h: 140 }));
    }
    /// PoE 1, 1440 high, with the item's tooltip open: the backpack, and tabs whose cells have a size of their own.
    #[test]
    fn it_is_found_in_every_kind_of_tab() {
        for (tab, bytes, mouse, slot) in [
            ("backpack", &include_bytes!("../../../../../testing/fixtures/screens/item-under-mouse-inventory.png")[..], (158, 299), [123, 264, 70, 71]),
            ("maps", &include_bytes!("../../../../../testing/fixtures/screens/item-under-mouse-map-tab.png")[..], (158, 299), [126, 267, 64, 64]),
            ("currency", &include_bytes!("../../../../../testing/fixtures/screens/item-under-mouse-currency-tab.png")[..], (158, 299), [102, 186, 113, 227]),
            ("essences", &include_bytes!("../../../../../testing/fixtures/screens/item-under-mouse-essence-tab.png")[..], (158, 288), [131, 261, 55, 55]),
        ] {
            let img = crate::picture::decode(bytes, 1 << 20).ok().unwrap();
            let r = find(&img, mouse, 1440. * crate::art::CELL).unwrap_or_else(|| panic!("{tab}: not found"));
            assert!([r.x, r.y, r.w, r.h].iter().zip(slot).all(|(a, b)| (a - b).abs() <= 2), "{tab}: {r:?}, not {slot:?}");
        }
    }
    #[test]
    fn small_big_and_quad_tab_items_are_found_under_their_art_and_nothing_else_is() {
        let cell = 70.;
        for r in [Rect { x: 100, y: 200, w: 70, h: 70 }, Rect { x: 90, y: 150, w: 140, h: 280 }, Rect { x: 100, y: 200, w: 35, h: 35 }] {
            assert_eq!(find(&slot(r, true), (r.x + r.w / 2, r.y + r.h / 2), cell), Some(r));
            assert_eq!(find(&slot(r, false), (r.x + r.w / 2, r.y + r.h / 2), cell), None);
        }
        // Green that no item has the shape of, and an item the mouse isn't on.
        assert_eq!(find(&slot(Rect { x: 40, y: 200, w: 240, h: 40 }, true), (160, 220), cell), None);
        assert_eq!(find(&slot(Rect { x: 100, y: 200, w: 70, h: 70 }, true), (30, 500), cell), None);
    }
}
