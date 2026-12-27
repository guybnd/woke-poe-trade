//! The log word `long`: a long session, and what the app holds after each part.
use super::*;

/// What the app holds: memory with everything it started, and what Windows counts for itself.
pub fn holds(what: &str, app: u32, from: Instant) {
    let (set, own) = memory(app);
    let (mut handles, mut drawing) = (0, 0);
    unsafe {
        if let Ok(h) = OpenProcess(PROCESS_QUERY_INFORMATION, false, app) {
            let _ = GetProcessHandleCount(h, &mut handles);
            drawing = GetGuiResources(h, GR_GDIOBJECTS) + GetGuiResources(h, GR_USEROBJECTS);
            let _ = CloseHandle(h);
        }
    }
    println!("LONG {what}: {own} MB of its own, {set} MB in use, {} processes, {handles} handles, {drawing} windows and drawing objects, {} s in", tree(app).len(), from.elapsed().as_secs());
}

pub fn long(files: &[std::path::PathBuf], shots: &str, (sw, sh): (i32, i32), h: isize, app: u32) -> bool {
    let wait = |ms| std::thread::sleep(Duration::from_millis(ms));
    let combo = |keys: &[VIRTUAL_KEY]| {
        press(&keys.iter().map(|k| (*k, true)).collect::<Vec<_>>());
        wait(40);
        press(&keys.iter().rev().map(|k| (*k, false)).collect::<Vec<_>>());
    };
    let click = |x: i32, y: i32| {
        unsafe { let _ = SetCursorPos(x, y); }
        nudge(1, 0);
        wait(100);
        for flag in [MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP] {
            let one = INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: MOUSEINPUT { dwFlags: flag, ..Default::default() } } };
            unsafe { SendInput(&[one], size_of::<INPUT>() as i32) };
            wait(40);
        }
        wait(400);
    };
    let front = || unsafe { GetForegroundWindow() }.0 as isize == h;
    let from = Instant::now();
    let count: usize = std::env::var("PRESS_CHECKS").ok().and_then(|n| n.parse().ok()).unwrap_or(300);
    holds("at rest", app, from);
    let mut opened = 0;
    for n in 0..count {
        if !in_front(h, app) { println!("LONG stopped: something else is in front"); return false }
        *ITEM.lock().unwrap() = std::fs::read_to_string(&files[n % files.len()]).unwrap();
        unsafe { let _ = SetCursorPos(sw * 3 / 4, sh / 2); }
        wait(60);
        let before = grab(0, 0, sw * 2 / 3, sh);
        press(&[(VK_CONTROL, true)]);
        wait(30);
        press(&[(VIRTUAL_KEY(0x44), true), (VIRTUAL_KEY(0x44), false)]);
        // Long enough for the listings, which take 0.2 s here.
        wait(700);
        if apart(&before, &grab(0, 0, sw * 2 / 3, sh)) > before.len() as u64 / 4 { opened += 1 }
        if n == 20 { save(&format!("{shots}/long-check.png")); }
        press(&[(VK_CONTROL, false)]);
        for _ in 0..10 { nudge(16, 16); wait(8) }
        wait(250);
        if (n + 1) % 50 == 0 { holds(&format!("{} price checks", n + 1), app, from) }
    }
    let mut fine = opened * 10 >= count * 9;
    println!("{} {opened} of {count} price checks came up", if fine { "PASS" } else { "FAIL" });
    for n in 1..=100 {
        combo(&[VK_SHIFT, VK_SPACE]);
        wait(250);
        combo(&[VK_SHIFT, VK_SPACE]);
        wait(250);
        if n % 50 == 0 { holds(&format!("dock opened and shut {n} times"), app, from) }
    }
    if !front() { combo(&[VK_ESCAPE]); wait(500) }
    // The loot filter's window: the first opening reads and builds the filter.
    let mut seen = 0;
    for n in 1..=50 {
        let before = grab(0, 0, sw, sh);
        combo(&[VK_SHIFT, VK_SPACE]);
        wait(400);
        click(27, (sh as f64 * 0.105) as i32 + 94);
        for c in "LOOT FILTER".bytes() { combo(&[VIRTUAL_KEY(c as u16)]); wait(20) }
        wait(200);
        combo(&[VK_RETURN]);
        wait(if n == 1 { 5000 } else { 700 });
        if apart(&before, &grab(0, 0, sw, sh)) > before.len() as u64 / 4 { seen += 1 }
        if n == 1 { save(&format!("{shots}/long-filter.png")); }
        if [1, 25, 50].contains(&n) { holds(&format!("loot filter open, time {n}"), app, from) }
        combo(&[VK_ESCAPE]);
        wait(500);
        if [1, 25, 50].contains(&n) { holds(&format!("loot filter shut, time {n}"), app, from) }
    }
    fine &= seen == 50;
    println!("{} the loot filter came up {seen} of 50 times", if seen == 50 { "PASS" } else { "FAIL" });
    if !front() { combo(&[VK_ESCAPE]); wait(500) }
    let (alone, mut left, mut up) = (tree(app).len(), 0, 0);
    for n in 1..=20 {
        combo(&[VK_SHIFT, VK_SPACE]);
        wait(500);
        click(27, (sh as f64 * 0.105) as i32 + 94);
        for c in "REGEX".bytes() { combo(&[VIRTUAL_KEY(c as u16)]); wait(30) }
        wait(250);
        click(743, 204);
        wait(2500);
        if tree(app).len() > alone { up += 1 }
        if [1, 10, 20].contains(&n) { holds(&format!("browser window open, time {n}"), app, from) }
        click(CROSS.0, CROSS.1);
        let shut = Instant::now();
        while tree(app).len() > alone && shut.elapsed() < Duration::from_secs(15) { wait(100) }
        if tree(app).len() > alone { left += 1 }
        combo(&[VK_ESCAPE]);
        wait(400);
        if [1, 10, 20].contains(&n) { holds(&format!("browser window shut, time {n}"), app, from) }
    }
    save(&format!("{shots}/long-end.png"));
    fine &= up == 20 && left == 0;
    println!("{} the browser window opened {up} of 20 times, and its browser stayed behind {left} times", if up == 20 && left == 0 { "PASS" } else { "FAIL" });
    wait(60_000);
    holds("a minute later", app, from);
    fine
}
