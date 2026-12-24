//! What a test may take a picture of: the stand-in game's window with our own on
//! it, and nothing else of the screen. The looking and the taking are Windows'
//! part, crates/app/examples/shot. In real pixels, whatever the display's scale.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect { pub x: i32, pub y: i32, pub w: i32, pub h: i32 }
impl Rect {
    /// What both have. None: nothing.
    pub fn both(self, o: Rect) -> Option<Rect> {
        let (x, y) = (self.x.max(o.x), self.y.max(o.y));
        let (w, h) = ((self.x + self.w).min(o.x + o.w) - x, (self.y + self.h).min(o.y + o.h) - y);
        (w > 0 && h > 0).then_some(Rect { x, y, w, h })
    }
}

/// A window that is seen, and lies over the stand-in's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Over { pub at: Rect, pub ours: bool, /** Its program's file. */ pub who: String }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Look {
    /// The inside of the stand-in's window. None: Windows didn't say.
    pub game: Option<Rect>,
    /// All displays together.
    pub screen: Rect,
    /// Windows tells this program real pixels. Else a place and its picture differ on a scaled display.
    pub real: bool,
    /// The stand-in or a window of the test's own programs is in front.
    pub front: bool,
    pub above: Vec<Over>,
}

/// The part of the screen a picture may be of, or why there's none.
pub fn part(l: &Look) -> Result<Rect, String> {
    if !l.real { return Err("this program isn't told real pixels, so the stand-in's place can't be trusted".into()) }
    let game = l.game.ok_or("the stand-in's place can't be read")?;
    if !l.front { return Err("the stand-in isn't in front, nor a window of the test's".into()) }
    let part = game.both(l.screen).ok_or("the stand-in is off the screen")?;
    match l.above.iter().find(|w| !w.ours && w.at.both(part).is_some()) {
        Some(w) => Err(format!("a window of {} lies over the stand-in", w.who)),
        None => Ok(part),
    }
}

/// The same place in a picture of which only every so manyth row was kept, from the screen's first.
pub fn thinned(r: Rect, every: i32) -> Rect {
    let y = (r.y + every - 1).div_euclid(every);
    Rect { y, h: (r.y + r.h + every - 1).div_euclid(every) - y, ..r }
}
/// `part` of a picture taken `from` there, 4 bytes a pixel. None: it isn't all in it.
pub fn crop(pixels: &[u8], from: Rect, part: Rect) -> Option<Vec<u8>> {
    if part.both(from) != Some(part) || pixels.len() != from.w as usize * from.h as usize * 4 { return None }
    let (row, left, wide) = (from.w as usize * 4, (part.x - from.x) as usize * 4, part.w as usize * 4);
    Some((part.y - from.y..part.y - from.y + part.h).flat_map(|y| { let at = y as usize * row + left; &pixels[at..at + wide] }).copied().collect())
}

/// Pixels that plainly differ in two pictures of `at`, of which only every so manyth row was
/// kept: outside of `but`, and inside it. `at` and `but` in the screen's pixels.
pub fn differ(a: &[u8], b: &[u8], at: Rect, every: i32, but: &[Rect]) -> (usize, usize) {
    let mut n = (0, 0);
    for (i, (p, q)) in a.chunks_exact(4).zip(b.chunks_exact(4)).enumerate() {
        if (0..3).map(|c| p[c].abs_diff(q[c]) as u32).sum::<u32>() <= 24 { continue }
        let (x, y) = (at.x + i as i32 % at.w, at.y + i as i32 / at.w * every);
        if but.iter().any(|r| (r.x..r.x + r.w).contains(&x) && (r.y..r.y + r.h).contains(&y)) { n.1 += 1 } else { n.0 += 1 }
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;
    const fn r(x: i32, y: i32, w: i32, h: i32) -> Rect { Rect { x, y, w, h } }
    const SCREEN: Rect = r(0, 0, 2560, 1440);
    fn look(game: Rect) -> Look { Look { game: Some(game), screen: SCREEN, real: true, front: true, above: vec![] } }
    fn over(at: Rect, ours: bool) -> Over { Over { at, ours, who: "chat.exe".into() } }
    /// A screen whose pixels say where they are.
    fn screen(at: Rect) -> Vec<u8> { (0..at.h).flat_map(|y| (0..at.w).flat_map(move |x| { let [a, b] = ((x + at.x) as i16).to_le_bytes(); let [c, d] = ((y + at.y) as i16).to_le_bytes(); [a, b, c, d] })).collect() }
    fn corner(p: &[u8], n: usize) -> (i32, i32) { let p = &p[n * 4..]; (i16::from_le_bytes([p[0], p[1]]) as i32, i16::from_le_bytes([p[2], p[3]]) as i32) }

    #[test]
    fn a_smaller_stand_in_is_all_there_is_in_the_picture() {
        // The 1080p samples on a bigger screen.
        let at = part(&look(r(0, 0, 1920, 1080))).unwrap();
        assert_eq!(at, r(0, 0, 1920, 1080));
        let p = crop(&screen(SCREEN), SCREEN, at).unwrap();
        assert_eq!((p.len(), corner(&p, 0), corner(&p, 1920 * 1080 - 1)), (1920 * 1080 * 4, (0, 0), (1919, 1079)));
        for (n, _) in p.chunks_exact(4).enumerate() { let (x, y) = corner(&p, n); assert!(x < 1920 && y < 1080) }
    }
    #[test]
    fn partly_off_the_screen_only_what_shows() {
        for (game, seen) in [(r(-300, -100, 1920, 1080), r(0, 0, 1620, 980)), (r(2000, 1000, 1920, 1080), r(2000, 1000, 560, 440))] {
            let at = part(&look(game)).unwrap();
            assert_eq!(at, seen);
            let p = crop(&screen(SCREEN), SCREEN, at).unwrap();
            assert_eq!((corner(&p, 0), corner(&p, p.len() / 4 - 1)), ((seen.x, seen.y), (seen.x + seen.w - 1, seen.y + seen.h - 1)));
        }
        assert!(part(&look(r(3000, 0, 1920, 1080))).is_err());
        // On a second display, left of the first.
        let two = Look { screen: r(-1920, 0, 4480, 1440), ..look(r(-1920, 100, 800, 600)) };
        assert_eq!(part(&two), Ok(r(-1920, 100, 800, 600)));
    }
    #[test]
    fn on_a_scaled_display_it_is_real_pixels_or_nothing() {
        // 2880x1800 at 150 %: a program that isn't told would hear 1280x720 for this one, and leave a third out.
        let l = Look { screen: r(0, 0, 2880, 1800), ..look(r(480, 360, 1920, 1080)) };
        assert_eq!(part(&l), Ok(r(480, 360, 1920, 1080)));
        assert!(part(&Look { real: false, ..l }).is_err());
    }
    #[test]
    fn none_when_the_stand_in_is_not_in_front_or_nowhere() {
        let l = look(r(0, 0, 1920, 1080));
        assert!(part(&Look { front: false, ..l.clone() }).is_err() && part(&Look { game: None, ..l }).is_err());
    }
    #[test]
    fn ours_belong_in_it_and_nobody_elses_do() {
        let game = r(0, 0, 1920, 1080);
        let with = |above: Vec<Over>| part(&Look { above, ..look(game) });
        assert_eq!(with(vec![over(r(0, 0, 2560, 1440), true)]), Ok(game));
        // Beside it, to the pixel.
        assert_eq!(with(vec![over(r(1920, 0, 640, 1440), false), over(r(0, 1080, 2560, 360), false)]), Ok(game));
        assert_eq!(with(vec![over(r(0, 0, 2560, 1440), true), over(r(1919, 0, 640, 1440), false)]), Err("a window of chat.exe lies over the stand-in".into()));
    }
    #[test]
    fn of_every_third_row_the_ones_inside() {
        for at in [r(5, 0, 9, 1080), r(5, 1, 9, 6), r(5, 2, 9, 5), r(5, 3, 9, 1)] {
            let t = thinned(at, 3);
            assert_eq!((t.x, t.w), (5, 9));
            assert_eq!((t.y..t.y + t.h).collect::<Vec<_>>(), (0..400).filter(|n| (at.y..at.y + at.h).contains(&(n * 3))).collect::<Vec<_>>());
        }
    }
    #[test]
    fn what_changed_in_the_dock_is_counted_apart_to_the_pixel() {
        let at = r(4, 0, 20, 30);
        let a = vec![0u8; 20 * 10 * 4];
        let mut b = a.clone();
        // The screen's (10, 6), (11, 6) and (10, 9).
        for (x, row) in [(10, 2), (11, 2), (10, 3)] { b[(row * 20 + x - 4) * 4] = 200 }
        assert_eq!(differ(&a, &b, at, 3, &[]), (3, 0));
        assert_eq!(differ(&a, &b, at, 3, &[r(10, 6, 1, 1)]), (2, 1));
        assert_eq!(differ(&a, &b, at, 3, &[r(10, 6, 2, 4), r(0, 0, 11, 7)]), (0, 3));
        assert_eq!(differ(&a, &b, at, 3, &[r(12, 0, 9, 30), r(0, 0, 10, 30), r(10, 0, 2, 6), r(10, 10, 9, 9)]), (3, 0));
    }
    #[test]
    fn a_crop_is_never_wider_than_its_picture() {
        let from = r(10, 10, 20, 20);
        assert!(crop(&screen(from), from, r(5, 10, 20, 20)).is_none() && crop(&screen(from), from, r(10, 10, 20, 21)).is_none());
        assert!(crop(&screen(from)[4..], from, from).is_none());
        assert_eq!(crop(&screen(from), from, from), Some(screen(from)));
    }
}
