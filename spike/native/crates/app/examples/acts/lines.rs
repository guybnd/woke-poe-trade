//! Chat lines and stash searches the app types into the game.
use super::*;

/// Two different lines both go out, in order; a double click is one; and what can't go out in time is told, and never typed later.
pub fn lines_close_together(t: &mut Try, other: HWND) {
    let g0 = t.game;
    let pasted = |g: &[String]| g.iter().filter(|k| k.starts_with("paste[")).cloned().collect::<Vec<_>>();
    t.tell("restore on");
    let lost = |s: &[String]| s.iter().filter(|l| l.starts_with("rig dropped ")).cloned().collect::<Vec<_>>();
    t.fresh();
    put_text(g0, "MINE");
    // 150 ms after each.
    t.tell("chat @Ann hi");
    t.tell("stash life");
    combo(&[VK_F5]);
    wait(1500);
    let (g, s, now) = (got(), said(), text(g0));
    t.say("a whisper, a stash search and F5 close together all go out, in order", pasted(&g) == ["paste[@Ann hi]", "paste[life]", "paste[/hideout]"] && lost(&s).is_empty() && now == "MINE", format!("{:?}, app {s:?}, clipboard {now}", pasted(&g)));
    t.stuck("three lines close together");
    wait(600);
    for ask in ["chat @Ann hi", "stash life"] {
        t.fresh();
        for _ in 0..2 { t.tell(ask) }
        wait(1200);
        let g = got();
        t.say(&format!("a double click sends once ({ask})"), pastes(&g) == 1, format!("{:?}", pasted(&g)));
    }
    t.fresh();
    for q in ["a", "b", "c", "d", "e"] { t.tell_now(&format!("stash {q}")) }
    wait(1500);
    let (g, s, up) = (pasted(&got()), said(), holds());
    wait(2000);
    let (late, gone) = (pasted(&got()), lost(&s));
    let all: Vec<String> = g.iter().map(|p| p[6..p.len() - 1].to_string()).chain(gone.iter().map(|l| l["rig dropped ".len()..].to_string())).collect();
    let note: Vec<&String> = s.iter().filter(|l| l.starts_with("note: Not sent: ")).collect();
    // By what stands on the screen at one moment: a line for each note comes again whenever the list changes.
    let most = s.iter().filter_map(|l| serde_json::from_str::<serde_json::Value>(l.strip_prefix("overlay where ")?).ok())
        .map(|w| w["words"].as_array().map_or(0, |w| w.iter().filter(|w| w[0].as_str().is_some_and(|t| t.starts_with("Not sent"))).count())).max().unwrap_or(0);
    t.say("five searches at once: the first ones in order, the rest told with one note over the game and never typed", most == 1 && all == ["a", "b", "c", "d", "e"] && !g.is_empty() && !gone.is_empty() && late.is_empty() && has(&s, "rig why busy") && !note.is_empty() && note.iter().all(|n| n.contains("the stash search. Too many at once")) && up.contains("a note"), format!("typed {g:?}, dropped {gone:?}, later {late:?}, notes {note:?}, at one time {most}, on screen: {up}"));
    t.stuck("five searches at once");
    // As fast as the game takes them: one each 250 ms.
    t.fresh();
    let all: Vec<String> = (1..=10).map(|n| format!("@Buyer_{n} line {n} of ten, whole to its end")).collect();
    for l in &all { t.tell_now(&format!("chat {l}")); wait(250) }
    wait(1500);
    let (g, s) = (got(), said());
    t.say("ten chat lines close together all go out, whole, in order and once", pasted(&g) == all.iter().map(|l| format!("paste[{l}]")).collect::<Vec<_>>() && lost(&s).is_empty() && t.playing(), format!("{:?}, app {s:?}", pasted(&g)));
    t.stuck("ten chat lines");
    t.fresh();
    to_front(other);
    wait(400);
    got();
    OTHER.lock().unwrap().clear();
    t.tell("chat @Buyer_1 thanks");
    wait(1000);
    // It hears what is typed: a key of its own shows that.
    combo(&[letter('A')]);
    wait(100);
    let (g, o, s) = (got(), std::mem::take(&mut *OTHER.lock().unwrap()), said());
    t.say("one asked for with another program in front isn't typed, and is told", front() == other && g.is_empty() && o == ["+A", "-A"] && lost(&s) == ["rig dropped @Buyer_1 thanks"], format!("game {g:?}, other {o:?}, app {s:?}"));
}
pub fn typing(t: &mut Try, other: HWND) {
    let g0 = t.game;
    let f5 = |t: &mut Try, ms: u64| { combo(&[VK_F5]); wait(ms); let g = got(); (pastes(&g), line(&g), t.playing()) };
    t.tell("restore on");
    t.fresh();
    put_text(g0, "MINE");
    let (n, keys_, _) = f5(t, 900);
    t.say("F5 types /hideout once", n == 1 && keys_.contains("paste[/hideout]"), &keys_);
    let now = text(g0);
    t.say("the clipboard is put back", now == "MINE", &now);
    t.stuck("F5");
    // One pixel, as a 32-bit picture.
    let picture: Vec<u8> = [40u32, 1, 1, 0x0020_0001, 0, 4, 0, 0, 0, 0, 0x00AA_BBCC].iter().flat_map(|v| v.to_le_bytes()).collect();
    put(g0, PICTURE, &picture);
    f5(t, 900);
    let back = read(g0, PICTURE).is_some_and(|p| p.windows(3).any(|b| b == [0xCC, 0xBB, 0xAA]));
    t.say("a picture is put back too", back, "");
    t.fresh();
    for _ in 0..30 { keys(&[(VK_F5, true)]); wait(33) }
    keys(&[(VK_F5, false)]);
    wait(500);
    let n = pastes(&got());
    t.say("F5 held for a second types one line", n == 1, n);
    wait(1200);
    got();
    combo(&[VK_F5]);
    wait(60);
    combo(&[VK_F5]);
    wait(600);
    let n = pastes(&got());
    t.say("F5 twice within a quarter of a second types one line", n == 1, n);

    for (what, open) in [("the game in front", false), ("the overlay open", true)] {
        t.fresh();
        if open { combo(&[VK_SHIFT, VK_SPACE]); wait(700); got(); }
        keys(&[(VK_SHIFT, true)]);
        t.tell("stash life");
        wait(900);
        let g = got();
        keys(&[(VK_SHIFT, false)]);
        wait(200);
        let (shift, find) = (g.iter().position(|k| k == "-Shift"), g.iter().position(|k| k == "+F"));
        t.say(&format!("a page's stash search with {what} and Shift held"), t.playing() && pastes(&g) == 1 && line(&g).ends_with("Ctrl F Ctrl V paste[life] Enter") && find.is_some() && (open || shift < find && shift.is_some()), format!("{g:?}"));
        t.stuck("a stash search");
    }
    t.fresh();
    to_front(other);
    wait(400);
    got();
    OTHER.lock().unwrap().clear();
    combo(&[VK_F5]);
    t.tell("stash life");
    t.tell("chat hello");
    wait(1000);
    let (g, o, s) = (got(), std::mem::take(&mut *OTHER.lock().unwrap()), said());
    // Its own F5, which also shows that this window hears what is typed. Nothing else.
    let only_f5 = o == ["+F5", "-F5"];
    t.say("another program in front: nothing is typed anywhere, and the page is told", g.is_empty() && only_f5 && front() == other && has(&s, "rig dropped hello") && has(&s, "rig dropped life"), format!("game {g:?}, other {o:?}, app {s:?}"));
}
