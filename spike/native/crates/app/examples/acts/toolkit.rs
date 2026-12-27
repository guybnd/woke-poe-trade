//! Started with the game's files missing: the icon that says so, by its picture.
use super::*;

/// Where a new player's row of icons is: the middle of the screen's foot.
pub fn foot() -> (i32, i32, i32, i32) { let (sw, sh) = screen(); (sw * 3 / 10, sh * 4 / 5, sw * 4 / 10, sh / 5) }
/// Those pixels, as BGRA rows. Also a picture `out/<name>.png`, if the stand-in has nobody else's window over it.
pub fn grab(name: &str, game: HWND) -> Vec<u8> {
    use woke_desktop::shot::{Rect, crop};
    let (x, y, w, h) = foot();
    let foot = Rect { x, y, w, h };
    let out = shot::read(foot).unwrap();
    let _ = std::fs::create_dir_all("out");
    let ours = shot::tree(std::process::id());
    let saved = shot::take(game, |p| ours.contains(&p)).and_then(|p| shot::write(&format!("out/{name}.png"), w, &crop(&p.pixels, p.at, foot).ok_or("the stand-in isn't where the icons go")?));
    if let Err(why) = saved { println!("no picture {name}.png: {why}") }
    out
}
/// How many pixels are plainly another colour, and the box around them on the screen.
pub fn drawn(before: &[u8], after: &[u8]) -> (usize, Option<(i32, i32, i32, i32)>) {
    let (x, y, w, _) = foot();
    let (mut n, mut b) = (0, None);
    for (i, (p, q)) in before.chunks(4).zip(after.chunks(4)).enumerate() {
        if (0..3).all(|c| p[c].abs_diff(q[c]) < 16) { continue }
        let (px, py) = (x + i as i32 % w, y + i as i32 / w);
        n += 1;
        b = Some(b.map_or((px, py, px, py), |(l, t, r, u): (i32, i32, i32, i32)| (l.min(px), t.min(py), r.max(px), u.max(py))));
    }
    (n, b)
}
/// PoE 2 without its log and settings file: half a minute after the start the page
/// says so by the Toolkit icon. It keeps the window up, so it has to be there to see.
pub fn toolkit(t: &mut Try) {
    t.fresh();
    let from = Instant::now();
    while overlay_shows(t.pid) && from.elapsed() < Duration::from_secs(8) { wait(100) }
    let clear = !overlay_shows(t.pid);
    t.say("game files missing: nothing of ours is on screen at first", clear, holds());
    if !clear { return }
    let before = grab("toolkit-before", t.game);
    let named = || DOCK.lock().unwrap().contains("toolkit");
    while !named() && from.elapsed() < Duration::from_secs(60) { wait(100) }
    t.say("game files missing: the dock names the Toolkit icon", named(), format!("after {} s more, {}", from.elapsed().as_secs(), holds()));
    // At once, with its line, and later.
    for (name, ms) in [("toolkit-after", 2000), ("toolkit-later", 10_000)] {
        wait(ms);
        let (n, at) = drawn(&before, &grab(name, t.game));
        let up = overlay_shows(t.pid);
        // An icon is some 30 pixels wide and high at the least.
        t.say(&format!("game files missing: the window is up and something is drawn where the icons go ({name})"), up && n >= 300 && t.playing(), format!("window up: {up}, {n} pixels changed, within {at:?}, {}", holds()));
    }
}
