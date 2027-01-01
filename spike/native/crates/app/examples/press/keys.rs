//! The log word `keys`: a player's hotkeys, and whether the game got what it should.
use super::*;

/// The × of the Regex library on a 1024x768 screen, where it opens first.
pub const CROSS: (i32, i32) = (336, 107);

/// Every hotkey a player has at a first start, and those the test sets.
pub fn play(shots: &str, item: &str, (sw, sh): (i32, i32), h: isize, app: u32) -> bool {
    let k = |c: u16| VIRTUAL_KEY(c);
    let wait = |ms| std::thread::sleep(Duration::from_millis(ms));
    let combo = |keys: &[VIRTUAL_KEY]| {
        press(&keys.iter().map(|k| (*k, true)).collect::<Vec<_>>());
        wait(40);
        press(&keys.iter().rev().map(|k| (*k, false)).collect::<Vec<_>>());
    };
    let front = || unsafe { GetForegroundWindow() }.0 as isize == h;
    let got = || std::mem::take(&mut *GOT.lock().unwrap()).join(" ");
    let mut fine = true;
    let mut say = |what: &str, ok: bool, saw: String| { fine &= ok; println!("{} {what}{}", if ok { "PASS" } else { "FAIL" }, if saw.is_empty() { saw } else { format!(": {saw}") }) };
    let shot = |name: &str| { save(&format!("{shots}/{name}.png")); };
    let click = |x: i32, y: i32| {
        unsafe { let _ = SetCursorPos(x, y); }
        nudge(1, 0);
        wait(120);
        for flag in [MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP] {
            let one = INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: MOUSEINPUT { dwFlags: flag, ..Default::default() } } };
            unsafe { SendInput(&[one], size_of::<INPUT>() as i32) };
            wait(40);
        }
        wait(500);
    };
    // The dock is on the left, a tenth down; its look at the first start's size.
    let row = || grab(0, sh / 10, 50, sh / 2);
    unsafe { let _ = SetCursorPos(sw / 2, sh / 2); }
    let bare = row();
    got();
    combo(&[VK_SHIFT, VK_SPACE]);
    wait(700);
    shot("dock");
    say("Shift + Space opens the overlay with the dock", !front() && row() != bare, String::new());
    // All tools: the second sign down.
    let tools = (sh as f64 * 0.105) as i32 + 94;
    let before = grab(sw / 2, sh / 10, 200, sh / 2);
    click(27, tools);
    shot("all-tools");
    say("All tools opens on a click", grab(sw / 2, sh / 10, 200, sh / 2) != before, String::new());
    for c in "MAP".bytes() { combo(&[k(c as u16)]); wait(40) }
    wait(300);
    shot("all-tools-map");
    combo(&[VK_ESCAPE]);
    wait(400);
    say("Escape shuts All tools, not the overlay", !front() && grab(sw / 2, sh / 10, 200, sh / 2) == before, String::new());
    combo(&[VK_ESCAPE]);
    wait(600);
    say("Escape again goes back to the game", front() && row() == bare, String::new());
    combo(&[VK_SHIFT, VK_SPACE]);
    wait(600);
    let up = !front();
    combo(&[VK_SHIFT, VK_SPACE]);
    wait(600);
    say("Shift + Space opens it and shuts it", up && front() && row() == bare, String::new());
    combo(&[VK_SHIFT, VK_SPACE]);
    wait(600);
    click(sw / 2, sh * 3 / 4);
    say("A click beside everything goes back to the game", front() && row() == bare, String::new());
    // A tool that isn't native: a browser window, there only while it's open.
    let spot = || grab(150, 200, 200, 300);
    let bare_spot = spot();
    let alone = tree(app).len();
    combo(&[VK_SHIFT, VK_SPACE]);
    wait(600);
    let shaded = spot();
    click(27, tools);
    for c in "REGEX".bytes() { combo(&[k(c as u16)]); wait(40) }
    wait(300);
    click(743, 204);
    let asked = Instant::now();
    let mut shown = None;
    // Its window lies over All tools, or takes its place: the picture settles on something new.
    while asked.elapsed() < Duration::from_secs(15) && shown.is_none() {
        wait(20);
        if tree(app).len() > alone && spot() != shaded { shown = Some(asked.elapsed()) }
    }
    wait(3000);
    shot("tool");
    let tool = spot();
    say("The Regex Library opens from All tools", shown.is_some() && tool != shaded && !front(), format!("{} browser processes", tree(app).len() - alone));
    click(sw * 3 / 4, sh * 3 / 4);
    wait(500);
    shot("tool-away");
    say("A click beside it goes back to the game, and it's out of sight", front() && spot() == bare_spot, String::new());
    combo(&[VK_SHIFT, VK_SPACE]);
    wait(900);
    shot("tool-back");
    say("Shift + Space brings it back", !front() && spot() != shaded, String::new());
    click(300, 157);
    for c in "FLEC".bytes() { combo(&[k(c as u16)]); wait(40) }
    wait(500);
    shot("tool-typed");
    say("It takes typing", spot() != tool, String::new());
    combo(&[VK_ESCAPE]);
    wait(700);
    say("Escape in it goes back to the game", front() && spot() == bare_spot, String::new());
    combo(&[VK_SHIFT, VK_SPACE]);
    wait(900);
    click(CROSS.0, CROSS.1);
    let shut = Instant::now();
    while tree(app).len() > alone && shut.elapsed() < Duration::from_secs(15) { wait(100) }
    shot("tool-shut");
    say("Its × closes it, and the browser with it", tree(app).len() == alone && spot() == shaded && !front(), format!("{} processes left over after {} ms", tree(app).len() - alone, shut.elapsed().as_millis()));
    combo(&[VK_SHIFT, VK_SPACE]);
    wait(600);
    let typed = got();
    say("The game got none of those keys", typed.is_empty(), typed);

    combo(&[VK_F5]);
    wait(700);
    let saw = got();
    say("F5 types /hideout in the chat", saw == "Enter paste[/hideout] Enter Enter Up Up Esc", saw);
    wait(300);
    let wheel = |by: i32| {
        press(&[(VK_CONTROL, true)]);
        wait(120);
        let one = INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: MOUSEINPUT { dwFlags: MOUSEEVENTF_WHEEL, mouseData: by as u32, ..Default::default() } } };
        unsafe { SendInput(&[one], size_of::<INPUT>() as i32) };
        wait(200);
        press(&[(VK_CONTROL, false)]);
        wait(150);
    };
    unsafe { let _ = SetCursorPos(sw * 3 / 4, sh / 2); }
    wheel(-120);
    wheel(120);
    let saw = got();
    say("Ctrl + wheel turns the stash's tabs", saw == "Ctrl+Right Ctrl+Left", saw);
    unsafe { let _ = SetCursorPos(sh / 4, sh / 2); }
    wheel(-120);
    let saw = got();
    say("Over the stash the wheel is left to the game", saw.is_empty(), saw);

    // The stay-open check: Ctrl held, a second D must not reach the game as a plain D.
    *ITEM.lock().unwrap() = item.into();
    unsafe { let _ = SetCursorPos(sw * 3 / 4, sh / 2); }
    wait(100);
    let asked = ASKED.load(Ordering::Relaxed);
    press(&[(VK_CONTROL, true)]);
    wait(40);
    // Twice, as an impatient hand does: at most one copy for each.
    for _ in 0..2 { combo(&[k(0x44)]); wait(120) }
    press(&[(VK_CONTROL, false)]);
    wait(1200);
    shot("check");
    say("The stay-open check opens with the keyboard", !front() && ASKED.load(Ordering::Relaxed) > asked, String::new());
    combo(&[VK_ESCAPE]);
    wait(600);
    let saw = got();
    say("Escape shuts it, and the game got no stray key", front() && matches!(saw.as_str(), "Ctrl+C" | "Ctrl+C Ctrl+C"), saw);

    // The loot filter: opened by name, then its stricter and looser keys, which only say a word at the foot of the screen.
    let before = grab(0, 0, sw, sh);
    combo(&[VK_SHIFT, VK_SPACE]);
    wait(500);
    click(27, (sh as f64 * 0.105) as i32 + 94);
    for c in "LOOT FILTER".bytes() { combo(&[k(c as u16)]); wait(20) }
    wait(300);
    combo(&[VK_RETURN]);
    wait(6000);
    shot("filter");
    say("Enter in All tools opens the loot filter", apart(&before, &grab(0, 0, sw, sh)) > before.len() as u64 / 4, String::new());
    combo(&[VK_ESCAPE]);
    wait(800);
    got();
    let foot = || grab(sw / 2 - 100, sh - 130, 200, 40);
    for (what, key) in [("stricter", 0xDD), ("looser", 0xDB)] {
        wait(5000);
        let bare = foot();
        combo(&[VK_MENU, k(key)]);
        wait(2500);
        shot(what);
        let saw = got();
        say(&format!("Alt + bracket makes the filter {what}, and the game keeps the keyboard"), front() && saw.is_empty() && apart(&bare, &foot()) > 0, saw);
    }
    fine
}

/// Ends it all when another program came to the front: somebody wants their PC.
pub fn still_ours(app: u32) {
    let front = unsafe { GetForegroundWindow() };
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(front, Some(&mut pid)) };
    if front.is_invalid() || pid == std::process::id() || tree(app).contains(&pid) { return }
    let mut title = [0u16; 80];
    let t = unsafe { GetWindowTextW(front, &mut title) };
    println!("in front: \"{}\", process {pid}", String::from_utf16_lossy(&title[..t.max(0) as usize]));
    // Not `taskkill /T`: it goes by numbers alone, and could end somebody else's program.
    for pid in tree(app) { unsafe { if let Ok(p) = OpenProcess(PROCESS_TERMINATE, false, pid) { let _ = TerminateProcess(p, 1); let _ = CloseHandle(p); } } }
    std::process::exit(IN_USE)
}
/// Where to click on this screen: `PRESS_AT` is "x,y" of the tool's ×, the
/// filter's "Got it", the filter's × and the dock's All tools, with ; between.
pub fn spots(sh: i32) -> [(i32, i32); 4] {
    let given: Vec<(i32, i32)> = std::env::var("PRESS_AT").unwrap_or_default().split(';').filter_map(|p| { let (x, y) = p.split_once(',')?; Some((x.parse().ok()?, y.parse().ok()?)) }).collect();
    given.try_into().unwrap_or([CROSS, (240, 393), (994, 77), (27, (sh as f64 * 0.105) as i32 + 94)])
}

/// Everything else a player waits for, in either app: the dock, the loot filter,
/// and tools that are today's own page. The same clicks work in both. A line a
/// time, and the memory and the processor time while nothing is open.
pub fn actions(shots: &str, (sw, sh): (i32, i32), h: isize, app: u32) -> bool {
    let tag = std::env::var("PRESS_TAG").unwrap_or_default();
    let [cross, got_it, filter_cross, tools] = spots(sh);
    let wait = |ms| std::thread::sleep(Duration::from_millis(ms));
    let combo = |keys: &[VIRTUAL_KEY]| {
        press(&keys.iter().map(|k| (*k, true)).collect::<Vec<_>>());
        wait(40);
        press(&keys.iter().rev().map(|k| (*k, false)).collect::<Vec<_>>());
    };
    let click = |x: i32, y: i32| {
        unsafe { let _ = SetCursorPos(x, y); }
        nudge(1, 0);
        wait(120);
        for flag in [MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP] {
            let one = INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: MOUSEINPUT { dwFlags: flag, ..Default::default() } } };
            unsafe { SendInput(&[one], size_of::<INPUT>() as i32) };
            wait(40);
        }
    };
    // Only where the window comes: a picture of the whole screen takes long, and holds the app up.
    let u = |v: i32| v * sh / 768;
    let rail = (0, sh * 11 / 100, u(50), sh * 28 / 100);
    let (tool, middle) = ((cross.0 - u(200), cross.1 + u(20), u(190), u(200)), (sw / 2 - u(150), sh / 2 - u(60), u(300), u(120)));
    let look = |(x, y, w, h): (i32, i32, i32, i32)| grab(x, y, w, h);
    let away = |a: &[u8], b: &[u8], i: usize| apart(&a[i * 4..i * 4 + 3], &b[i * 4..i * 4 + 3]);
    // From `go` to a picture within a tenth of the final one, looked at only where
    // the final one differs from `bare`: what else goes or comes doesn't count.
    let time = |what: &str, area: (i32, i32, i32, i32), go: &dyn Fn()| -> bool {
        still_ours(app);
        let bare = look(area);
        let t = Instant::now();
        go();
        let mut seen: Vec<(Duration, Vec<u8>)> = vec![];
        loop {
            let p = look(area);
            let now = t.elapsed();
            if seen.last().is_none_or(|s| s.1 != p) { seen.push((now, p)) }
            if seen.len() > 300 { seen.drain(..100); }
            if now > Duration::from_secs(20) || now > Duration::from_millis(2500) && now - seen.last().unwrap().0 > Duration::from_millis(1200) { break }
            wait(1);
        }
        let end = seen.last().unwrap().1.clone();
        let there: Vec<usize> = (0..end.len() / 4).filter(|i| away(&bare, &end, *i) > 24).collect();
        let off = |p: &[u8]| there.iter().map(|i| away(p, &end, *i)).sum::<u64>();
        let whole = off(&bare);
        let up = there.len() * 10 > end.len() / 4;
        let at = seen.iter().find(|s| off(&s.1) * 10 <= whole).filter(|_| up).map(|s| s.0.as_secs_f64() * 1000.);
        println!("{{{tag}\"action\":\"{what}\",\"ms\":{}}}", at.map_or("null".into(), |ms| format!("{ms:.0}")));
        up
    };
    let held = |when: &str| {
        still_ours(app);
        let busy = || tree(app).iter().map(|p| cpu(*p)).sum::<u64>();
        let from = busy();
        wait(10_000);
        let used = busy().saturating_sub(from) as f64 / 10_000. / 100.;
        let (set, own) = memory(app);
        println!("{{{tag}\"idle\":\"{when}\",\"working\":{set},\"private\":{own},\"processes\":{},\"cpu\":{used:.2}}}", tree(app).len());
    };
    let find = |name: &str| {
        click(tools.0, tools.1);
        wait(700);
        for c in name.bytes() { combo(&[VIRTUAL_KEY(c as u16)]); wait(30) }
        wait(500);
    };
    let enter = || press(&[(VK_RETURN, true), (VK_RETURN, false)]);
    let open = |what: &str, name: &str, shot: &str, area| -> bool {
        find(name);
        let up = time(what, area, &enter);
        save(&format!("{shots}/{shot}.png"));
        up
    };
    held("nothing opened yet");
    if !in_front(h, app) { return false }
    let mut fine = true;
    for n in 0..6 {
        unsafe { let _ = SetCursorPos(sw / 2, sh / 2); }
        wait(300);
        fine &= time(if n == 0 { "dock, first time" } else { "dock, again" }, rail, &|| combo(&[VK_SHIFT, VK_SPACE]));
        if n == 0 { save(&format!("{shots}/act-dock.png")); }
        if n < 5 { combo(&[VK_ESCAPE]); wait(900) }
    }
    let alone = tree(app).len();
    for n in 0..4 {
        fine &= open(if n == 0 { "browser window, first time" } else { "browser window, again after closing" }, "REGEX", &format!("act-tool-{n}"), tool);
        if n == 0 { held("a browser window open") }
        let shut = Instant::now();
        click(cross.0, cross.1);
        while tree(app).len() > alone && shut.elapsed() < Duration::from_secs(4) { wait(20) }
        println!("{{{tag}\"left\":{},\"ms\":{:.0}}}", tree(app).len() as i64 - alone as i64, shut.elapsed().as_secs_f64() * 1000.);
        wait(2000);
    }
    save(&format!("{shots}/act-tool-shut.png"));
    combo(&[VK_ESCAPE]);
    wait(3000);
    held("the browser window shut");
    combo(&[VK_SHIFT, VK_SPACE]);
    wait(1500);
    fine &= open("browser window, again after closing", "REGEX", "act-tool-5", tool);
    fine &= open("browser window, beside another", "TRADE SEARCHES", "act-tool-second", (cross.0 + u(55), cross.1 + u(60), u(100), u(300)));
    combo(&[VK_ESCAPE]);
    wait(1500);
    // The filter last: what is left open doesn't lie over it.
    combo(&[VK_SHIFT, VK_SPACE]);
    wait(1500);
    for n in 0..4 {
        let clear = look(middle);
        fine &= open(if n == 0 { "loot filter, first time" } else { "loot filter, again" }, "LOOT FILTER", &format!("act-filter-{n}"), middle);
        if n == 3 { break }
        // The first-run tour lies over it: "Got it", then its own ×.
        click(got_it.0, got_it.1);
        wait(600);
        click(filter_cross.0, filter_cross.1);
        wait(700);
        combo(&[VK_ESCAPE]);
        wait(1200);
        let now = look(middle);
        save(&format!("{shots}/act-filter-shut.png"));
        if (0..now.len() / 4).filter(|i| away(&clear, &now, *i) > 90).count() * 20 > now.len() / 4 { println!("the filter didn't shut"); break }
        combo(&[VK_SHIFT, VK_SPACE]);
        wait(1500);
    }
    held("after all of it");
    fine
}
