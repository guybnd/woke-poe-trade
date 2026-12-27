//! The log words `measure` and a plain run: ms from the key to the first changed pixel, to readable, to the last.
use super::*;

/// How far two pictures are apart, summed over their pixels.
pub fn apart(a: &[u8], b: &[u8]) -> u64 { a.iter().zip(b).map(|(a, b)| a.abs_diff(*b) as u64).sum() }

/// How far `one` still is from `end`, and how far the start was: on the window's own
/// pixels alone. The game behind it is also shaded, a little and a little later.
pub fn left(before: &[u8], one: &[u8], end: &[u8]) -> (u64, u64) {
    let mut sum = (0, 0);
    for ((b, o), e) in before.chunks_exact(4).zip(one.chunks_exact(4)).zip(end.chunks_exact(4)) {
        let whole = apart(&b[..3], &e[..3]);
        if whole > 75 { sum.0 += apart(&o[..3], &e[..3]); sum.1 += whole }
    }
    sum
}
/// The first picture within a tenth of the finished one.
pub fn readable(before: &[u8], seen: &[(Duration, Vec<u8>)]) -> Option<Duration> {
    let end = &seen.last()?.1;
    seen.iter().find(|s| { let (far, whole) = left(before, &s.1, end); far * 10 <= whole }).map(|s| s.0)
}
pub fn band() -> Option<(i32, i32)> { std::env::var("PRESS_BAND").ok().and_then(|b| { let (x, w) = b.split_once(',')?; Some((x.parse().ok()?, w.parse().ok()?)) }) }

/// What of the watched column is the stand-in's, if a picture may be taken.
pub fn of_band() -> Option<(Rect, Rect)> {
    use woke_desktop::shot::thinned;
    let ours = tree(std::process::id());
    let at = shot::place(HWND(GAME.load(Ordering::SeqCst) as *mut _), &|p| ours.contains(&p)).ok()?;
    let (x, w) = band()?;
    let column = Rect { x, y: 0, w, h: unsafe { GetSystemMetrics(SM_CYSCREEN) } };
    Some((thinned(column, eye::ROWS as i32), thinned(column.both(at)?, eye::ROWS as i32)))
}
/// One picture a press, taken `at` ms after it: reading the screen takes 31 ms
/// here and holds up what is drawn meanwhile, so a second one would already
/// measure the first. Earlier after a readable one, later after one that isn't:
/// that settles where half of them are. `go` starts what is timed.
pub fn settle(name: &str, count: usize, eye: &mut Eye, mut ready: impl FnMut(usize) -> bool, mut go: impl FnMut(), mut end: impl FnMut()) -> bool {
    let tag = std::env::var("PRESS_TAG").unwrap_or_default();
    let (mut at, mut step, mut was, mut empty) = (100f64, 32f64, None, None::<Vec<u8>>);
    for n in 0..count {
        if !ready(n) { return false }
        let place = of_band();
        let before = eye.look();
        let clean = apart(empty.get_or_insert_with(|| before.clone()), &before) < before.len() as u64 / 50;
        std::thread::sleep(Duration::from_millis(150));
        let t = Instant::now();
        go();
        // Sleep is coarse: the last bit is spun.
        while t.elapsed().as_secs_f64() * 1000. < at { if at - t.elapsed().as_secs_f64() * 1000. > 20. { std::thread::sleep(Duration::from_millis(1)) } else { std::hint::spin_loop() } }
        let (from, one, to) = (t.elapsed(), eye.look(), t.elapsed());
        std::thread::sleep(Duration::from_millis(800).saturating_sub(t.elapsed()));
        let whole = eye.look();
        end();
        let all = apart(&before, &whole);
        let shown = all > before.len() as u64 / 2;
        let (far, own) = left(&before, &one, &whole);
        let there = shown && far * 10 <= own;
        // Neither the empty game nor the finished check: something else was seen.
        let odd = shown && !there && far * 50 < own * 49;
        if odd || !clean {
            let name = format!("{}-{n}.png", if odd { "odd" } else { "unclean" });
            // It was taken a moment ago: the stand-in has to have been free before it and still be.
            let saved = place.filter(|_| of_band() == place).and_then(|(all, own)| shot::write(&name, own.w, &woke_desktop::shot::crop(if odd { &one } else { &before }, all, own)?).ok());
            if saved.is_none() { println!("no picture {name}: the stand-in wasn't alone in front") }
        }
        println!("{{{tag}\"odd\":{odd},\"settle\":\"{name}\",\"n\":{},\"at\":{:.1},\"took\":{:.1},\"shown\":{shown},\"clean\":{clean},\"there\":{there},\"step\":{step}}}", n + 1, from.as_secs_f64() * 1000., (to - from).as_secs_f64() * 1000.);
        if !shown || !clean { continue }
        if was.is_some_and(|w| w != there) { step = (step / 2.).max(3.) }
        was = Some(there);
        at = (at + if there { -step } else { step }).clamp(1., 700.);
    }
    true
}
pub fn sweep(files: &[std::path::PathBuf], count: usize, (sw, sh): (i32, i32), h: isize, app: u32) -> bool {
    let (x, w) = band().unwrap();
    let mut eye = Eye::new(x, w, sh);
    settle("check", count, &mut eye, |n| {
        *ITEM.lock().unwrap() = std::fs::read_to_string(&files[n % files.len()]).unwrap();
        unsafe { let _ = SetCursorPos(sw * 3 / 4 + (n as i32 % 5) * 9, sh / 2); }
        std::thread::sleep(Duration::from_millis(300));
        if !in_front(h, app) { return false }
        press(&[(VK_CONTROL, true)]);
        std::thread::sleep(Duration::from_millis(30));
        true
    }, || press(&[(VIRTUAL_KEY(0x44), true), (VIRTUAL_KEY(0x44), false)]), || {
        press(&[(VK_CONTROL, false)]);
        for _ in 0..10 { nudge(16, 16); std::thread::sleep(Duration::from_millis(8)); }
        std::thread::sleep(Duration::from_millis(250));
    })
}

pub fn measure(files: &[std::path::PathBuf], shots: &str, (sw, sh): (i32, i32), h: isize, app: u32) -> bool {
    let band = band();
    let passes: usize = std::env::var("PRESS_PASSES").ok().and_then(|p| p.parse().ok()).unwrap_or(1);
    let tag = std::env::var("PRESS_TAG").unwrap_or_default();
    let (mut n, mut empty) = (0, None::<Vec<u8>>);
    let mut eye = band.map(|(x, w)| Eye::new(x, w, sh));
    if let Some(e) = &eye { println!("exact frame times: {}", e.exact()) }
    for pass in 0..passes {
        for f in files {
            *ITEM.lock().unwrap() = std::fs::read_to_string(f).unwrap();
            unsafe { let _ = SetCursorPos(sw * 3 / 4 + (n % 5) * 9, sh / 2); }
            std::thread::sleep(Duration::from_millis(300));
            if !in_front(h, app) { return false }
            // The window stands left of the mouse.
            let look = |eye: &mut Option<Eye>| match eye { Some(e) => e.look(), None => grab(0, 0, sw * 2 / 3, sh) };
            // The last check's window is gone first.
            let mut before = look(&mut eye);
            for _ in 0..40 { if empty.as_ref().is_none_or(|e| *e == before) { break } std::thread::sleep(Duration::from_millis(50)); before = look(&mut eye); }
            let clean = *empty.get_or_insert_with(|| before.clone()) == before;
            press(&[(VK_CONTROL, true)]);
            std::thread::sleep(Duration::from_millis(30));
            let t = Instant::now();
            press(&[(VIRTUAL_KEY(0x44), true), (VIRTUAL_KEY(0x44), false)]);
            let (seen, looks) = match &mut eye { Some(e) => e.watch(t, &before, 400), None => { std::thread::sleep(Duration::from_millis(1500)); let now = look(&mut None); (if now == before { vec![] } else { vec![(t.elapsed(), now)] }, 1) } };
            let name = f.file_stem().unwrap().to_string_lossy().into_owned();
            if pass == 0 { save(&format!("{shots}/{name}.png")); }
            press(&[(VK_CONTROL, false)]);
            for _ in 0..10 { nudge(16, 16); std::thread::sleep(Duration::from_millis(8)); }
            std::thread::sleep(Duration::from_millis(300));
            n += 1;
            let ms = |d: Duration| (d.as_secs_f64() * 10000.).round() / 10.;
            let Some((last, end)) = seen.last() else { println!("{{{tag}\"item\":\"{name}\",\"pass\":{pass},\"n\":{n},\"clean\":{clean},\"shown\":false}}"); continue };
            if band.is_none() {
                let w = sw * 2 / 3;
                // Columns where half the window's height changed: its body, not its shadow.
                let cols: Vec<i32> = (0..w).filter(|x| (0..sh).filter(|y| { let i = ((y * w + x) * 4) as usize; apart(&before[i..i + 3], &end[i..i + 3]) > 24 }).count() as i32 > sh / 5).collect();
                if let (Some(a), Some(b)) = (cols.first(), cols.last()) { println!("band {a} {}", b - a + 1) }
                return true;
            }
            let readable = readable(&before, &seen).unwrap_or(*last);
            println!("{{{tag}\"item\":\"{name}\",\"pass\":{pass},\"n\":{n},\"clean\":{clean},\"shown\":true,\"first\":{},\"readable\":{},\"last\":{},\"steps\":{},\"looks\":{looks}}}", ms(seen[0].0), ms(readable), ms(*last), seen.len());
        }
    }
    true
}
