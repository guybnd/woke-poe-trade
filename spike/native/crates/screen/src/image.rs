//! Pictures and the few steps today's app takes OpenCV for, done to the same
//! last bit (4.x: cvtColor, inRange, resize).

/// A screenshot or part of one: 4 bytes a pixel, blue first.
pub struct Image { pub w: i32, pub h: i32, pub data: Pixels }

/// A picture's bytes, only ever read: its own, or someone else's memory.
pub struct Pixels { from: std::ptr::NonNull<u8>, len: usize, _own: Vec<u8> }
// Nothing writes to them.
unsafe impl Send for Pixels {}
unsafe impl Sync for Pixels {}
impl From<Vec<u8>> for Pixels {
    fn from(v: Vec<u8>) -> Pixels { Pixels { from: std::ptr::NonNull::from(v.as_slice()).cast(), len: v.len(), _own: v } }
}
impl Pixels {
    /// Memory held elsewhere, so a big screenshot isn't copied.
    /// # Safety
    /// It stays where it is, and nobody writes to it, until this is dropped.
    pub unsafe fn held(v: &[u8]) -> Pixels { Pixels { from: std::ptr::NonNull::from(v).cast(), len: v.len(), _own: vec![] } }
    fn own(self) -> Vec<u8> { if self._own.len() == self.len { self._own } else { self.to_vec() } }
}
impl std::ops::Deref for Pixels {
    type Target = [u8];
    #[inline(always)]
    fn deref(&self) -> &[u8] { unsafe { std::slice::from_raw_parts(self.from.as_ptr(), self.len) } }
}
/// One line of text, dark on white, a byte a pixel.
#[derive(Clone, Debug, PartialEq)]
pub struct Line { pub w: i32, pub h: i32, pub data: Vec<u8> }

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Rect { pub x: i32, pub y: i32, pub w: i32, pub h: i32 }
impl Rect {
    pub fn right(&self) -> i32 { self.x + self.w }
    pub fn bottom(&self) -> i32 { self.y + self.h }
    pub fn middle(&self) -> f64 { self.x as f64 + self.w as f64 / 2. }
}

impl Image {
    /// Blue, green, red.
    #[inline(always)]
    pub fn at(&self, x: i32, y: i32) -> [u8; 3] {
        let i = (y as usize * self.w as usize + x as usize) * 4;
        let p = &self.data[i..i + 4];
        [p[0], p[1], p[2]]
    }
    pub fn row(&self, y: i32) -> &[[u8; 4]] {
        let n = self.w as usize * 4;
        self.data[y as usize * n..][..n].as_chunks::<4>().0
    }
    /// Another picture's pixels over a part of this one, from (x, y) in it; black without one.
    pub fn fill(&mut self, r: Rect, from: Option<(&Image, i32, i32)>) {
        let mut data = std::mem::replace(&mut self.data, Vec::new().into()).own();
        let (w, wide) = (self.w as usize * 4, r.w as usize * 4);
        for i in 0..r.h {
            let to = &mut data[(r.y + i) as usize * w + r.x as usize * 4..][..wide];
            match from { Some((img, x, y)) => to.copy_from_slice(img.row(y + i)[x as usize..(x + r.w) as usize].as_flattened()), None => to.fill(0) }
        }
        self.data = data.into();
    }
    pub fn crop(&self, r: Rect) -> Image {
        let mut data = Vec::with_capacity((r.w * r.h * 4) as usize);
        for y in r.y..r.bottom() { data.extend_from_slice(self.row(y)[r.x as usize..r.right() as usize].as_flattened()) }
        Image { w: r.w, h: r.h, data: data.into() }
    }
}
#[inline(always)]
pub fn most(p: [u8; 3]) -> u8 { p[0].max(p[1]).max(p[2]) }
#[inline(always)]
pub fn least(p: [u8; 3]) -> u8 { p[0].min(p[1]).min(p[2]) }

/// JavaScript's Math.round: a half goes up.
pub fn round(v: f64) -> i32 { woke_base::num::half_up(v) as i32 }

/// Colours as OpenCV's COLOR_BGR2HSV_FULL gives them.
pub struct Hsv { s: [i32; 256], h: [i32; 256] }
impl Hsv {
    pub const fn new() -> Hsv {
        let mut t = Hsv { s: [0; 256], h: [0; 256] };
        let mut i = 1;
        // Rounded to the nearest, a half to the even one.
        const fn near(a: i32, b: i32) -> i32 { let (q, r) = (a / b, a % b); if r * 2 > b || r * 2 == b && q % 2 == 1 { q + 1 } else { q } }
        while i < 256 {
            t.s[i] = near(255 << 12, i as i32);
            t.h[i] = near(256 << 12, 6 * i as i32);
            i += 1;
        }
        t
    }
    #[inline(always)]
    pub fn of(&self, [b, g, r]: [u8; 3]) -> [u8; 3] {
        let (b, g, r) = (b as i32, g as i32, r as i32);
        let v = b.max(g).max(r);
        let d = v - b.min(g).min(r);
        let s = (d * self.s[v as usize] + (1 << 11)) >> 12;
        let h = if v == r { g - b } else if v == g { b - r + 2 * d } else { r - g + 4 * d };
        let h = (h * self.h[d as usize] + (1 << 11)) >> 12;
        [(if h < 0 { h + 256 } else { h }).clamp(0, 255) as u8, s as u8, v as u8]
    }
}
pub static HSV: Hsv = Hsv::new();

/// Between two places, as OpenCV weighs them: which two, and by how much.
fn between(from: i32, to: i32) -> Vec<(i32, i32, i32)> {
    let scale = 1. / (to as f64 / from as f64);
    (0..to).map(|d| {
        let f = ((d as f64 + 0.5) * scale - 0.5) as f32;
        let s = f.floor();
        let f = f - s;
        (s as i32, ((1. - f) * 2048.).round_ties_even() as i32, (f * 2048.).round_ties_even() as i32)
    }).collect()
}

/// cv::resize with INTER_LINEAR, one byte a pixel.
pub fn resize(src: &[u8], (w, h): (i32, i32), (to_w, to_h): (i32, i32)) -> Vec<u8> {
    if (w, h) == (to_w, to_h) { return src.to_vec() }
    let cols: Vec<(usize, usize, i32, i32)> = between(w, to_w).into_iter().map(|(s, a, b)| {
        if s < 0 { (0, 0, 2048, 0) } else if s >= w - 1 { (w as usize - 1, w as usize - 1, 2048, 0) } else { (s as usize, s as usize + 1, a, b) }
    }).collect();
    let wide: Vec<i32> = src.chunks_exact(w as usize).flat_map(|row| cols.iter().map(|&(s, n, a, b)| row[s] as i32 * a + row[n] as i32 * b)).collect();
    let line = |y: i32| &wide[y.clamp(0, h - 1) as usize * to_w as usize..][..to_w as usize];
    between(h, to_h).into_iter().flat_map(|(s, a, b)| line(s).iter().zip(line(s + 1)).map(move |(&p, &q)| ((((a * (p >> 4)) >> 16) + ((b * (q >> 4)) >> 16) + 2) >> 2) as u8)).collect()
}

/// cv::resize with INTER_AREA, one byte a pixel.
pub fn shrink(src: impl Fn(i32, i32) -> u8, (w, h): (i32, i32), (to_w, to_h): (i32, i32)) -> Vec<u8> {
    let (sx, sy) = (1. / (to_w as f64 / w as f64), 1. / (to_h as f64 / h as f64));
    if sx < 1. || sy < 1. {
        // Made larger one way: between two pixels, though as sharp as can be.
        let near = |from: i32, to: i32| -> Vec<(i32, i32, i32, i32)> {
            let back = to as f64 / from as f64;
            let scale = 1. / back;
            (0..to).map(|d| {
                let s = (d as f64 * scale).floor() as i32;
                let f = ((d + 1) as f64 - (s + 1) as f64 * back) as f32;
                let f = if f <= 0. { 0. } else { f - f.floor() };
                (s.min(from - 1), (s + 1).min(from - 1), ((1. - f) * 2048.).round_ties_even() as i32, (f * 2048.).round_ties_even() as i32)
            }).collect()
        };
        let cols = near(w, to_w);
        return near(h, to_h).into_iter().flat_map(|(y0, y1, a, b)| {
            let src = &src;
            cols.iter().map(move |&(x0, x1, p, q)| {
                let one = |y| if x0 == x1 { src(x0, y) as i32 * 2048 } else { src(x0, y) as i32 * p + src(x1, y) as i32 * q };
                ((((a * (one(y0) >> 4)) >> 16) + ((b * (one(y1) >> 4)) >> 16) + 2) >> 2) as u8
            }).collect::<Vec<_>>()
        }).collect();
    }
    let (ix, iy) = (sx.round_ties_even(), sy.round_ties_even());
    if (sx - ix).abs() < f64::EPSILON && (sy - iy).abs() < f64::EPSILON {
        let (ix, iy) = (ix as i32, iy as i32);
        let part = 1. / (ix * iy) as f32;
        return (0..to_h).flat_map(|y| (0..to_w).map(move |x| (x, y))).map(|(x, y)| {
            let sum: i32 = (0..iy).flat_map(|b| (0..ix).map(move |a| (a, b))).map(|(a, b)| src(x * ix + a, y * iy + b) as i32).sum();
            if (ix, iy) == (2, 2) { ((sum + 2) >> 2) as u8 } else { (sum as f32 * part).round_ties_even() as u8 }
        }).collect();
    }
    let share = |from: i32, to: i32, scale: f64| -> Vec<Vec<(i32, f32)>> {
        (0..to).map(|d| {
            let a = d as f64 * scale;
            let b = a + scale;
            let cell = scale.min(from as f64 - a);
            let s2 = (b.floor() as i32).min(from - 1);
            let s1 = (a.ceil() as i32).min(s2);
            let mut out = vec![];
            if s1 as f64 - a > 1e-3 { out.push((s1 - 1, ((s1 as f64 - a) / cell) as f32)) }
            out.extend((s1..s2).map(|s| (s, (1. / cell) as f32)));
            if b - s2 as f64 > 1e-3 { out.push((s2, ((b - s2 as f64).min(1.).min(cell) / cell) as f32)) }
            out
        }).collect()
    };
    let (cols, rows) = (share(w, to_w, sx), share(h, to_h, sy));
    rows.iter().flat_map(|parts| {
        let mut sum = vec![0f32; to_w as usize];
        for &(y, beta) in parts {
            for (o, c) in sum.iter_mut().zip(&cols) { *o += beta * c.iter().fold(0f32, |t, &(x, alpha)| t + src(x, y) as f32 * alpha) }
        }
        sum.into_iter().map(|v| v.round_ties_even().clamp(0., 255.) as u8).collect::<Vec<_>>()
    }).collect()
}
