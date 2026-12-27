//! The log word `reads`: saved screenshots shown as the game, and the keys of the on-screen reads.
use super::*;

/// A picture as the game, whose window is as big as it; or on a black game of a size, at a place.
pub fn scene(what: &str) -> Result<(i32, i32), String> {
    let two = |s: &str, cut| s.split_once(cut).and_then(|(a, b)| Some((a.parse::<u32>().ok()?, b.parse::<u32>().ok()?)));
    let mut words = what.splitn(3, ' ');
    let on = words.next().and_then(|s| two(s, 'x')).zip(words.next().and_then(|p| two(p, ',')));
    let file = if on.is_some() { words.next().unwrap_or_default() } else { what };
    let mut pic = image::open(file).map_err(|e| e.to_string())?.into_rgba8();
    if let Some(((w, h), (x, y))) = on {
        let mut all = image::RgbaImage::from_pixel(w, h, image::Rgba([0, 0, 0, 255]));
        image::imageops::replace(&mut all, &pic, x as i64, y as i64);
        pic = all;
    }
    for p in pic.pixels_mut() { p.0.swap(0, 2) }
    let (w, h) = (pic.width() as i32, pic.height() as i32);
    let (sw, sh) = unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) };
    if w > sw || h > sh { return Err(format!("{w}x{h} on a screen of {sw}x{sh}")) }
    *SCREEN.lock().unwrap() = Some((pic.into_raw(), w, h));
    let game = HWND(GAME.load(Ordering::SeqCst) as *mut _);
    // Drawn over what was there: wiped first, the app could look in between and see a game with nothing on it.
    unsafe { let _ = SetWindowPos(game, None, 0, 0, w, h, SWP_NOZORDER | SWP_NOACTIVATE); let _ = InvalidateRect(Some(game), None, false); }
    Ok((w, h))
}
/// "Ctrl + Alt + Q" pressed and let go, as a player does. The clock starts with the last key.
pub fn chord(keys: &str) -> Instant {
    let keys: Vec<VIRTUAL_KEY> = keys.split('+').map(|k| match k.trim() { "Ctrl" => VK_CONTROL, "Alt" => VK_MENU, "Shift" => VK_SHIFT, k => VIRTUAL_KEY(k.bytes().next().expect("a key") as u16) }).collect();
    let (last, held) = keys.split_last().unwrap();
    for k in held { press(&[(*k, true)]) }
    std::thread::sleep(Duration::from_millis(30));
    let t = Instant::now();
    press(&[(*last, true), (*last, false)]);
    std::thread::sleep(Duration::from_millis(30));
    for k in held.iter().rev() { press(&[(*k, false)]) }
    t
}
/// What the app says of where its things are over the game: the row's icons now, all their places
/// since a scene began, and the marks.
pub struct Places { icons: Vec<Rect>, seen: Vec<Rect>, marks: Vec<Rect> }
pub static PLACES: Mutex<Places> = Mutex::new(Places { icons: vec![], seen: vec![], marks: vec![] });
pub fn places(line: &str) {
    let rect = |v: &serde_json::Value| serde_json::from_value::<[i32; 4]>(v.clone()).ok().map(|[x, y, w, h]| Rect { x, y, w, h });
    let read = |l: &str| serde_json::from_str::<serde_json::Value>(l).ok();
    if let Some(v) = line.strip_prefix("dock where ").and_then(read) {
        let icons: Vec<Rect> = v["areas"].as_array().into_iter().flatten().filter(|a| a[0].as_str().is_some_and(|n| n.starts_with("icon "))).filter_map(|a| rect(&a[1])).collect();
        let mut p = PLACES.lock().unwrap();
        p.seen.extend(&icons);
        p.icons = icons;
    } else if let Some(v) = line.strip_prefix("marks where ").and_then(read) { PLACES.lock().unwrap().marks = v.as_array().into_iter().flatten().filter_map(rect).collect() }
}
/// Saved screenshots as the game. `READS` is a file with a scene a line, its parts
/// split by tabs: a name, the picture, the mouse as `x,y`, the key that reads, the
/// key that reads again with the marks up (or nothing), the key that ends it (or
/// nothing: they go by themselves). For each, `PRESS_PASSES` times, a line of JSON:
/// `marks`, ms from the key to the marks as they stay; `blink`, ms the marks were
/// off or other while read again; `moved`, pixels that differ after it: 0 when our own
/// marks don't spoil a read. Pictures of both go in the shots folder.
///
/// The app's row of icons isn't compared: Watch puts the solver's icon there, with its green
/// light, and leaves it there when it's turned off, as today's does. Where the row is, before
/// and after it moves for that, is as the app says (`dock where`). `dock`: pixels that differ
/// there, after the second key and at the end. `under`: marks that lie there, so aren't all compared.
pub fn reads(shots: &str, (sw, sh): (i32, i32), h: isize, app: u32) -> bool {
    let list = std::fs::read_to_string(std::env::var("READS").expect("READS")).unwrap();
    let passes: usize = std::env::var("PRESS_PASSES").ok().and_then(|p| p.parse().ok()).unwrap_or(1);
    let tag = std::env::var("PRESS_TAG").unwrap_or_default();
    let ms = |d: Duration| (d.as_secs_f64() * 10000.).round() / 10.;
    for pass in 0..passes {
        for line in list.lines().filter(|l| !l.trim().is_empty()) {
            let part: Vec<&str> = line.split('\t').collect();
            let [name, png, mouse, first, again, off] = part[..] else { panic!("six parts a line: {line}") };
            let mut pic = image::open(png).expect("the picture").into_rgba8();
            for p in pic.pixels_mut() { p.0.swap(0, 2) }
            let (w, high) = (pic.width() as i32, pic.height() as i32);
            if w > sw || high > sh { println!("{{{tag}\"read\":\"{name}\",\"skipped\":\"{w}x{high} on a screen of {sw}x{sh}\"}}"); continue }
            *SCREEN.lock().unwrap() = Some((pic.into_raw(), w, high));
            unsafe { let _ = SetWindowPos(HWND(h as *mut _), None, 0, 0, w, high, SWP_NOZORDER | SWP_NOACTIVATE); let _ = InvalidateRect(Some(HWND(h as *mut _)), None, true); }
            let (x, y) = mouse.split_once(',').unwrap();
            unsafe { let _ = SetCursorPos(x.parse().unwrap(), y.parse().unwrap()); }
            nudge(1, 0);
            std::thread::sleep(Duration::from_millis(900));
            if !in_front(h, app) { return false }
            // Beside the corner that keeps drawing.
            let mut eye = Eye::new(4, w - 4, high);
            { let mut p = PLACES.lock().unwrap(); p.seen = p.icons.clone() }
            let before = eye.look();
            let (seen, _) = eye.watch(chord(first), &before, 700);
            let marks = readable(&before, &seen);
            if pass == 0 { save(&format!("{shots}/{name}.png")); }
            let Some((_, up)) = seen.last() else { println!("{{{tag}\"read\":\"{name}\",\"pass\":{pass},\"marks\":null}}"); if !off.is_empty() { chord(off); } continue };
            // An icon's light, number and glow reach a little out of its place.
            let edge = (8 * unsafe { windows::Win32::UI::HiDpi::GetDpiForWindow(HWND(h as *mut _)) } as i32 + 95) / 96;
            let row = || PLACES.lock().unwrap().seen.iter().map(|r| Rect { x: r.x - edge, y: r.y - edge, w: r.w + 2 * edge, h: r.h + 2 * edge }).collect::<Vec<_>>();
            let both = |a: &[u8], b: &[u8]| woke_desktop::shot::differ(a, b, Rect { x: 4, y: 0, w: w - 4, h: high }, eye::ROWS as i32, &row());
            let differ = |a: &[u8], b: &[u8]| both(a, b).0;
            let under = || { let row = row(); PLACES.lock().unwrap().marks.iter().filter(|m| row.iter().any(|r| r.both(**m).is_some())).count() };
            let (mut dock, mut hid) = ("null".to_string(), under());
            let (mut blink, mut moved) = ("null".to_string(), "null".to_string());
            if !again.is_empty() {
                let (seen, _) = eye.watch(chord(again), up, 1200);
                let end = seen.last().map_or(&up[..], |s| &s.1);
                // From the first picture without them to the first that has them all again.
                let gone = seen.iter().find(|s| differ(&s.1, end) > 40).map(|s| s.0);
                let back = seen.iter().rev().take_while(|s| differ(&s.1, end) <= 40).last().map(|s| s.0);
                blink = ms(gone.zip(back).map_or(Duration::ZERO, |(g, b)| b.saturating_sub(g))).to_string();
                moved = differ(up, end).to_string();
                dock = both(up, end).1.to_string();
                hid = hid.max(under());
                if pass == 0 { save(&format!("{shots}/{name}-again.png")); }
            }
            if !off.is_empty() { chord(off); }
            // The next one starts on a clean game.
            let from = Instant::now();
            while differ(&eye.look(), &before) > 40 && from.elapsed() < Duration::from_secs(13) { std::thread::sleep(Duration::from_millis(100)) }
            let end = eye.look();
            println!("{{{tag}\"read\":\"{name}\",\"pass\":{pass},\"marks\":{},\"changed\":{},\"blink\":{blink},\"moved\":{moved},\"dock\":[{dock},{}],\"under\":{hid},\"cleared\":{}}}", marks.map_or("null".into(), |m| ms(m).to_string()), differ(&before, up), both(&end, &before).1, differ(&end, &before) <= 40);
        }
    }
    true
}
