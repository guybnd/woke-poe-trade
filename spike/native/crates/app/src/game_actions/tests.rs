use super::*;
use std::path::PathBuf;
use woke_core::Game;

/// A PC with a game that answers keys as PoE does: Ctrl+C writes the item
/// under the mouse, Ctrl+V reads the clipboard, both a little later.
struct Fake {
    t: Duration, front: Front, /** When the game gets the keyboard after it's asked. */ comes_in: Option<Duration>, /** Windows says no when it is asked. */ refused: bool, coming: Option<Duration>,
    clip: Kept, seq: u32, /** Held by another program. */ locked: bool, held: Vec<u16>,
    under_mouse: Option<String>, lag: Duration, later: Vec<(Duration, u16)>,
    sent: Vec<Key>, copies: Vec<(bool, bool)>, ends: Vec<(Option<Duration>, bool, bool)>, pasted: Vec<Kept>, no_keys: bool,
    /** Another window comes to the front as the line lands on the clipboard. */ lost_on_write: bool, /** What is on the clipboard is another program's. */ others: bool,
}
impl Fake {
    fn new() -> Fake {
        Fake { t: ms(60_000), front: Front::Game, comes_in: Some(ms(30)), refused: false, coming: None, clip: Kept::Text("mine".into()), seq: 1, locked: false, held: vec![],
            under_mouse: None, lag: ms(10), later: vec![], sent: vec![], copies: vec![], ends: vec![], pasted: vec![], no_keys: false, lost_on_write: false, others: false }
    }
    fn put(&mut self, k: Kept) { (self.clip, self.others) = (k, false); self.seq += 1 }
    /// From another program.
    fn put_other(&mut self, k: Kept) { self.put(k); self.others = true }
    fn step(&mut self, by: Duration) {
        self.t += by;
        if self.coming.is_some_and(|c| self.t >= c) { self.coming = None; self.front = Front::Game }
        let due: Vec<u16> = self.later.iter().filter(|l| l.0 <= self.t).map(|l| l.1).collect();
        self.later.retain(|l| l.0 > self.t);
        for what in due {
            if what == b'V' as u16 { self.pasted.push(self.clip.clone()) } else if let Some(i) = self.under_mouse.clone() { self.put(Kept::Text(i)) }
        }
    }
    fn typed(&self) -> String {
        let name = |vk: u16| match vk { vk::ENTER => "Enter".into(), vk::CTRL => "Ctrl".into(), vk::ESCAPE => "Esc".into(), vk::HOME => "Home".into(), vk::UP => "Up".into(), vk::DELETE => "Del".into(), v => (v as u8 as char).to_string() };
        self.sent.iter().map(|k| format!("{}{}", if k.down { "+" } else { "-" }, name(k.vk))).collect::<Vec<_>>().join(" ")
    }
}
impl Pc for Fake {
    fn now(&self) -> Duration { self.t }
    fn front(&self) -> Front { self.front }
    fn game_to_front(&mut self) -> bool {
        if self.refused { return false }
        self.front = Front::Coming;
        self.coming = self.comes_in.map(|d| self.t + d);
        true
    }
    fn held(&self) -> Vec<u16> { self.held.clone() }
    fn send(&mut self, keys: &[Key]) -> bool {
        assert_eq!(self.front, Front::Game, "typed into another window");
        if self.no_keys { return false }
        if keys.iter().any(|k| k.vk == b'V' as u16) { self.later.push((self.t + self.lag, b'V' as u16)) }
        self.sent.extend(keys);
        true
    }
    fn copy(&mut self, ctrl_held: bool, alt_held: bool) {
        assert_eq!(self.front, Front::Game, "copied in another window");
        self.copies.push((ctrl_held, alt_held));
        self.later.push((self.t + self.lag, b'C' as u16));
    }
    fn copied(&mut self, changed: Option<Duration>, item: bool, opens: bool) { self.ends.push((changed, item, opens)) }
    fn read(&mut self, whole: bool) -> Option<Kept> {
        if self.locked { return None }
        Some(match &self.clip { Kept::Data(..) if !whole => Kept::Nothing, k => k.clone() })
    }
    fn write(&mut self, what: &Kept) -> bool {
        if self.locked { return false }
        self.put(what.clone());
        if std::mem::take(&mut self.lost_on_write) { self.front = Front::Other }
        true
    }
    fn seq(&self) -> u32 { self.seq }
    fn from_game(&self) -> bool { !self.others }
}
/// As the platform's loop does it, 5 ms at a time.
fn run(a: &mut GameActions, pc: &mut Fake, time: u64) -> Vec<Out> {
    let mut out = vec![];
    for _ in 0..time / 5 {
        pc.step(ms(5));
        if a.wait().is_some() { out.extend(a.tick(pc)) }
    }
    out
}
fn with_restore() -> GameActions { GameActions { restore: true, ..Default::default() } }
fn ask(target: &str) -> Ask { Ask { target: target.into(), focus_overlay: true, at: (500, 400), pressed: Instant::now() } }
fn chat(text: &str) -> What { What::Chat { text: text.into(), send: true } }
fn mine() -> Kept { Kept::Text("mine".into()) }
fn text(t: &str) -> Kept { Kept::Text(t.into()) }
fn stash(text: &str) -> What { What::Stash(text.into()) }
fn lost(out: &[Out]) -> Vec<&Lost> { out.iter().filter_map(|o| if let Out::Lost(l) = o { Some(l) } else { None }).collect() }
fn drops(out: &[Out]) -> usize { lost(out).len() }
fn page(id: &str) -> Who { Who::Page(Some(id.into())) }
/// A page's click, at once.
fn click(a: &mut GameActions, what: What, pc: &mut Fake) -> Vec<Out> { a.asked(what, false, None, Who::Page(None), pc) }
fn texts(all: &[&str]) -> Vec<Kept> { all.iter().map(|t| text(t)).collect() }
/// Every key that went down came up, after it.
fn all_up(pc: &Fake) {
    let mut down = vec![];
    for k in &pc.sent { if k.down { down.push(k.vk) } else { down.retain(|d| *d != k.vk) } }
    assert!(down.is_empty(), "stuck: {down:?}");
}

#[test]
fn a_stash_search_types_todays_keys_and_puts_the_clipboard_back() {
    let (mut a, mut pc) = (with_restore(), Fake::new());
    a.pressed(What::Stash("\"!reflect\"".into()), &mut pc);
    assert_eq!(pc.typed(), "+Ctrl +F -F -Ctrl +Ctrl +V -V -Ctrl +Enter -Enter");
    assert_eq!(pc.clip, text("\"!reflect\""));
    run(&mut a, &mut pc, 245);
    assert_eq!((pc.pasted.clone(), pc.clip.clone()), (vec![text("\"!reflect\"")], text("\"!reflect\"")), "the game has its 250 ms");
    run(&mut a, &mut pc, 40);
    assert_eq!(pc.clip, mine());
    assert!(a.wait().is_none(), "nothing left to tick for");
    all_up(&pc);
}
#[test]
fn chat_lines_as_today_types_them() {
    let typed = |t: &str, send| { let mut pc = Fake::new(); GameActions::default().pressed(What::Chat { text: t.into(), send }, &mut pc); all_up(&pc); (pc.typed(), pc.clip) };
    const PASTE: &str = "+Ctrl +V -V -Ctrl";
    const SENT: &str = "+Enter -Enter +Enter -Enter +Up -Up +Up -Up +Esc -Esc";
    assert_eq!(typed("/hideout", true), (format!("+Enter -Enter {PASTE} {SENT}"), text("/hideout")));
    assert_eq!(typed("hello", false), (format!("+Enter -Enter +Ctrl +A -A -Ctrl {PASTE}"), text("hello")));
    assert_eq!(typed("@last ty", true), (format!("+Ctrl +Enter -Enter -Ctrl {PASTE} {SENT}"), text("ty")));
    assert_eq!(typed("/invite @last", true), (format!("+Ctrl +Enter -Enter -Ctrl +Home -Home +Home -Home +Del -Del {PASTE} {SENT}"), text("/invite ")));
}
#[test]
fn a_picture_comes_back_too() {
    for restore in [true, false] {
        let (mut a, mut pc) = (GameActions { restore, ..Default::default() }, Fake::new());
        let picture = Kept::Data(17, vec![1, 2, 3]);
        pc.clip = picture.clone();
        a.pressed(chat("/hideout"), &mut pc);
        run(&mut a, &mut pc, 300);
        assert_eq!(pc.clip == picture, restore);
    }
}
#[test]
fn asked_for_in_the_overlay_the_game_comes_first_and_settles() {
    let (mut a, mut pc) = (with_restore(), Fake::new());
    pc.front = Front::Overlay;
    click(&mut a, What::Stash("maps".into()), &mut pc);
    run(&mut a, &mut pc, 145);
    assert!(pc.sent.is_empty() && pc.clip == mine(), "30 ms to the front and 120 ms there");
    run(&mut a, &mut pc, 15);
    assert!(!pc.sent.is_empty());
    run(&mut a, &mut pc, 300);
    assert_eq!((pc.pasted, pc.clip), (vec![text("maps")], mine()));
}
#[test]
fn nothing_is_typed_unless_the_game_has_the_keyboard() {
    // Another program in front.
    let (mut a, mut pc) = (with_restore(), Fake::new());
    pc.front = Front::Other;
    assert_eq!(drops(&click(&mut a, chat("ty"), &mut pc)), 1);
    let out = click(&mut a, stash("x"), &mut pc);
    assert_eq!(lost(&out), [&Lost { what: stash("x"), asks: vec![Who::Page(None)], busy: false, held: false }]);
    // A hotkey that was still on its way as another window came, one of ours too: told as well.
    for front in [Front::Other, Front::Overlay] {
        pc.front = front;
        let out = a.pressed(chat("/hideout"), &mut pc);
        assert_eq!(lost(&out), [&Lost { what: chat("/hideout"), asks: vec![Who::Key], busy: false, held: false }]);
    }
    pc.front = Front::Other;
    assert!(!a.copy(ask("woke-map-mods"), false, false, &mut pc));
    // The game never comes to the front.
    (pc.front, pc.comes_in) = (Front::Overlay, None);
    click(&mut a, chat("ty"), &mut pc);
    assert_eq!(drops(&run(&mut a, &mut pc, 590)), 0);
    assert_eq!(drops(&run(&mut a, &mut pc, 20)), 1);
    // It comes, and loses it again before it settled.
    (pc.front, pc.comes_in) = (Front::Overlay, Some(ms(30)));
    click(&mut a, chat("ty"), &mut pc);
    run(&mut a, &mut pc, 60);
    pc.front = Front::Other;
    assert_eq!(drops(&run(&mut a, &mut pc, 600)), 1);
    assert!(pc.sent.is_empty() && pc.copies.is_empty() && pc.clip == mine() && pc.seq == 1);
    assert!(a.wait().is_none());
}
#[test]
fn with_nobody_in_front_the_game_comes_back_first_and_never_over_another_program() {
    for hotkey in [false, true] {
        let (mut a, mut pc) = (with_restore(), Fake::new());
        pc.front = Front::Nobody;
        let out = if hotkey { a.pressed(chat("/hideout"), &mut pc) } else { click(&mut a, chat("/invite Someone"), &mut pc) };
        assert!(out.is_empty() && pc.sent.is_empty(), "nothing before the game is there");
        run(&mut a, &mut pc, 1500);
        assert_eq!(pc.pasted.len(), 1);
        all_up(&pc);
    }
    // It doesn't come, or the player is somewhere else: nothing is typed, and the game isn't asked for.
    let (mut a, mut pc) = (with_restore(), Fake::new());
    (pc.front, pc.comes_in) = (Front::Nobody, None);
    let mut out = click(&mut a, chat("hello"), &mut pc);
    out.extend(run(&mut a, &mut pc, 3000));
    assert_eq!((drops(&out), pc.sent.len()), (1, 0));
    // Windows refuses, as with no key or click behind it: told at once, and nothing
    // is left to be typed when the player clicks into the game right after.
    let (mut a, mut pc) = (with_restore(), Fake::new());
    (pc.front, pc.refused) = (Front::Nobody, true);
    assert_eq!(drops(&click(&mut a, chat("hello"), &mut pc)), 1);
    pc.front = Front::Game;
    run(&mut a, &mut pc, 3000);
    assert!(pc.sent.is_empty() && pc.clip == mine() && a.wait().is_none());
    let (mut a, mut pc) = (with_restore(), Fake::new());
    pc.front = Front::Other;
    assert_eq!(drops(&click(&mut a, chat("hello"), &mut pc)), 1);
    assert_eq!((pc.front, pc.coming, pc.sent.len()), (Front::Other, None, 0));
}
// ---- today's own tests of the queue (game-lines.test.ts), the same in both games ----

#[test]
fn a_whisper_a_search_a_reload_and_two_hotkeys_nothing_is_swallowed() {
    let (mut a, mut pc) = (with_restore(), Fake::new());
    let asks = [(chat("@Ann hi"), Who::Page(None)), (stash("jewel"), Who::Page(None)), (chat("/itemfilter woke"), Who::App(None)), (chat("/hideout"), Who::Key), (stash("maps"), Who::Key)];
    let mut out = vec![];
    for (what, who) in asks {
        out.extend(a.asked(what, false, None, who, &mut pc));
        out.extend(run(&mut a, &mut pc, 130));
    }
    out.extend(run(&mut a, &mut pc, 2000));
    assert_eq!((pc.pasted.clone(), drops(&out), pc.clip.clone()), (texts(&["@Ann hi", "jewel", "/itemfilter woke", "/hideout", "maps"]), 0, mine()));
    all_up(&pc);
}
#[test]
fn a_double_click_sends_once() {
    for (what, who) in [(chat("@Ann hi"), Who::Page(None)), (stash("jewel"), Who::App(None)), (chat("/hideout"), Who::Key), (stash("maps"), Who::Key)] {
        let (mut a, mut pc, mut out) = (with_restore(), Fake::new(), vec![]);
        for gap in [100, 400] {
            for wait in [gap, 2000] {
                out.extend(a.asked(what.clone(), false, None, who.clone(), &mut pc));
                out.extend(run(&mut a, &mut pc, wait));
            }
        }
        assert_eq!((pc.pasted.len(), drops(&out)), (2, 0), "{what:?}");
    }
    // Finished by hand in the chat box, it isn't the line that was sent.
    let (mut a, mut pc) = (with_restore(), Fake::new());
    for send in [true, false] { a.pressed(What::Chat { text: "hi".into(), send }, &mut pc); }
    run(&mut a, &mut pc, 1000);
    assert_eq!(pc.pasted.len(), 2);
}
#[test]
fn a_filter_saved_again_is_reloaded_again_but_not_by_a_double_click() {
    let (mut a, mut pc, mut out) = (with_restore(), Fake::new(), vec![]);
    for (version, wait) in [("strict", 350), ("stricter", 0), ("stricter", 1000)] {
        out.extend(a.asked(chat("/itemfilter woke"), false, Some(version), page("filter-reload"), &mut pc));
        out.extend(run(&mut a, &mut pc, wait));
    }
    assert_eq!((pc.pasted.len(), drops(&out)), (2, 0));
}
#[test]
fn what_is_left_after_the_wait_for_the_game_is_dropped_told_and_never_typed() {
    // Named lines have the same limit.
    for named in [false, true] {
        let (mut a, mut pc, mut out) = (with_restore(), Fake::new(), vec![]);
        let all = ["a", "b", "c", "d", "e"];
        for t in all { out.extend(a.asked(stash(t), false, None, if named { page(t) } else { Who::Page(None) }, &mut pc)) }
        out.extend(run(&mut a, &mut pc, 765));
        let in_time = pc.sent.len();
        out.extend(run(&mut a, &mut pc, 60_000));
        assert_eq!(pc.sent.len(), in_time);
        let gone = lost(&out);
        let mut seen = pc.pasted.clone();
        seen.extend(gone.iter().map(|l| text(l.what.text())));
        assert_eq!(seen, texts(&all));
        assert!(pc.pasted.len() >= 3 && !gone.is_empty() && gone.iter().all(|l| l.busy && l.what.name() == "stash search"));
        assert_eq!((pc.clip.clone(), a.wait()), (mine(), None));
    }
}
#[test]
fn whoever_asked_with_a_number_hears_once_what_became_of_the_line() {
    let lines = |out: &[Out]| out.iter().filter_map(|o| if let Out::Line(n, r) = o { Some((*n, *r)) } else { None }).collect::<Vec<_>>();
    let ask = |a: &mut GameActions, t: &str, n, pc: &mut Fake| a.asked(chat(t), false, None, Who::App(Some(n)), pc);
    let (mut a, mut pc) = (with_restore(), Fake::new());
    let mut out = ask(&mut a, "/invite Someone", 1, &mut pc);
    out.extend(ask(&mut a, "/invite Another", 2, &mut pc));
    out.extend(ask(&mut a, "/invite Another", 3, &mut pc));
    out.extend(run(&mut a, &mut pc, 300));
    out.extend(ask(&mut a, "/invite Another", 4, &mut pc));
    out.extend(run(&mut a, &mut pc, 1500));
    assert_eq!(lines(&out), [1, 2, 3, 4].map(|n| (n, Ok(()))));
    assert_eq!(pc.pasted, texts(&["/invite Someone", "/invite Another"]));
    pc.front = Front::Other;
    assert_eq!(lines(&ask(&mut a, "hello", 5, &mut pc)), [(5, Err("the game doesn't have the keyboard"))]);
    (pc.front, pc.locked) = (Front::Game, true);
    let mut out = ask(&mut a, "hello", 6, &mut pc);
    out.extend(run(&mut a, &mut pc, 3000));
    assert_eq!(lines(&out), [(6, Err("another program holds the clipboard"))]);
    pc.locked = false;
    assert!(lines(&click(&mut a, chat("hello"), &mut pc)).is_empty(), "nobody asked");
}
#[test]
fn a_window_that_comes_at_the_last_moment_gets_no_keys_and_the_clipboard_goes_back() {
    for restore in [true, false] {
        let (mut a, mut pc) = (GameActions { restore, ..Default::default() }, Fake::new());
        pc.lost_on_write = true;
        let out = click(&mut a, chat("ty"), &mut pc);
        assert_eq!((drops(&out), pc.sent.len(), pc.clip.clone()), (1, 0, mine()));
        // The keys themselves refused: the same.
        (pc.front, pc.no_keys) = (Front::Game, true);
        assert_eq!((drops(&click(&mut a, chat("ty"), &mut pc)), pc.clip.clone()), (1, mine()));
        // It counts as no line: the next one isn't too soon.
        pc.no_keys = false;
        assert_eq!(drops(&click(&mut a, chat("ty"), &mut pc)), 0);
        assert!(!pc.sent.is_empty());
    }
}
#[test]
fn a_clipboard_held_elsewhere_never_pastes_what_the_player_copied() {
    let (mut a, mut pc) = (with_restore(), Fake::new());
    pc.locked = true;
    click(&mut a, chat("ty"), &mut pc);
    run(&mut a, &mut pc, 100);
    assert!(pc.sent.is_empty());
    pc.locked = false;
    run(&mut a, &mut pc, 50);
    assert!(!pc.sent.is_empty(), "it was free again in time");
    // Held as it should go back: tried until it's free.
    pc.locked = true;
    run(&mut a, &mut pc, 500);
    assert_eq!(pc.clip, text("ty"));
    pc.locked = false;
    run(&mut a, &mut pc, 30);
    assert_eq!((pc.clip.clone(), a.wait()), (mine(), None));
    // Held for good: given up, and said.
    pc.locked = true;
    pc.sent.clear();
    click(&mut a, chat("ty"), &mut pc);
    let out = run(&mut a, &mut pc, 800);
    assert_eq!(lost(&out).iter().map(|l| l.why()).collect::<Vec<_>>(), [Why::Held]);
    assert!(pc.sent.is_empty() && a.wait().is_none());
    // Two of them: the second waited for the same.
    click(&mut a, chat("one"), &mut pc);
    let mut out = click(&mut a, chat("two"), &mut pc);
    out.extend(run(&mut a, &mut pc, 1600));
    assert_eq!(lost(&out).iter().map(|l| l.why()).collect::<Vec<_>>(), [Why::Held; 2]);
}
#[test]
fn what_the_player_copies_meanwhile_stays() {
    let (mut a, mut pc) = (with_restore(), Fake::new());
    a.pressed(chat("ty"), &mut pc);
    run(&mut a, &mut pc, 100);
    pc.put(text("new"));
    run(&mut a, &mut pc, 500);
    assert_eq!(pc.clip, text("new"));
}
#[test]
fn a_line_that_can_wait_lets_the_player_finish_typing() {
    let (mut a, mut pc) = (GameActions::default(), Fake::new());
    a.key(b'H' as u16, true, false, pc.t);
    a.asked(chat("/itemfilter Woke"), true, None, Who::Page(None), &mut pc);
    run(&mut a, &mut pc, 1000);
    a.key(b'I' as u16, true, false, pc.t);
    run(&mut a, &mut pc, 1400);
    assert!(pc.sent.is_empty());
    run(&mut a, &mut pc, 200);
    assert_eq!(pc.pasted.len(), 1);
    run(&mut a, &mut pc, 500);
    // Never stops: 30 s at most.
    a.key(b'W' as u16, true, false, pc.t);
    a.asked(chat("/itemfilter Woke"), true, None, Who::Page(None), &mut pc);
    for _ in 0..29 { a.key(b'W' as u16, true, false, pc.t); run(&mut a, &mut pc, 1000); }
    assert_eq!(pc.pasted.len(), 1);
    for _ in 0..2 { a.key(b'W' as u16, true, false, pc.t); run(&mut a, &mut pc, 1000); }
    assert_eq!(pc.pasted.len(), 2);
}
#[test]
fn held_modifiers_go_up_before_a_line_and_are_never_pressed_for_the_player() {
    let (mut a, mut pc) = (GameActions::default(), Fake::new());
    (pc.front, pc.held) = (Front::Overlay, vec![0xA4, 0xA1]);
    click(&mut a, chat("ty"), &mut pc);
    run(&mut a, &mut pc, 300);
    assert_eq!(pc.sent[..2], [Key { vk: 0xA4, down: false }, Key { vk: 0xA1, down: false }]);
    assert!(!pc.sent.iter().any(|k| k.down && [0xA4, 0xA1].contains(&k.vk)));
    all_up(&pc);
}

// ---- items ----

fn root() -> PathBuf { PathBuf::from(std::env::var("WOKE_ROOT").unwrap_or(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../..").into())) }
/// Every item text of a game among today's app's own test items.
fn items(game: Game) -> Vec<(String, String)> {
    let dir = root().join(if game == Game::Poe2 { "testing/fixtures/poe2" } else { "testing/fixtures/items" });
    let mut all: Vec<_> = std::fs::read_dir(dir).unwrap().flatten().filter(|f| f.path().extension().is_some_and(|e| e == "txt"))
        .map(|f| (f.file_name().to_string_lossy().into_owned(), std::fs::read_to_string(f.path()).unwrap())).filter(|(_, t)| is_item(t)).collect();
    all.sort();
    all
}
#[test]
fn every_test_item_of_both_games_reaches_the_tool_whole() {
    for game in [Game::Poe1, Game::Poe2] {
        let all = items(game);
        // The shortest, the longest, and one with more than plain letters.
        let long = |i: &&(String, String)| i.1.len();
        let some = [all.iter().min_by_key(long), all.iter().max_by_key(long), all.iter().find(|i| !i.1.is_ascii())];
        for (name, item) in some.map(|i| i.expect("an item")) {
            let (mut a, mut pc) = (with_restore(), Fake::new());
            pc.under_mouse = Some(item.clone());
            assert!(a.copy(ask("woke-craft-item"), false, false, &mut pc));
            let out = run(&mut a, &mut pc, 30);
            let [Out::Item(who, text)] = &out[..] else { panic!("{name}: {out:?}") };
            assert_eq!((who.target.as_str(), text, &pc.clip), ("woke-craft-item", item, &mine()), "{name}");
            let h = super::item(&who.target, text, who.at, (100, 50), true, who.pressed);
            let v: serde_json::Value = serde_json::from_str(&h.words).unwrap();
            assert_eq!((v["payload"]["clipboard"].as_str(), v["payload"]["px"]["x"].as_f64(), h.wake), (Some(item.as_str()), Some(400.), true));
        }
    }
}
#[test]
fn the_last_item_never_passes_for_the_new_one() {
    for game in [Game::Poe1, Game::Poe2] {
        let all = items(game);
        let (mut a, mut pc) = (with_restore(), Fake::new());
        pc.clip = text(&all[0].1);
        a.copy(ask("woke-map-mods"), false, false, &mut pc);
        let out = run(&mut a, &mut pc, 495);
        assert!(out.is_empty());
        let out = run(&mut a, &mut pc, 10);
        assert!(matches!(&out[..], [Out::NoItem(a)] if a.target == "woke-map-mods"));
        // The same item again under the mouse is one, though.
        pc.clip = text(&all[0].1);
        pc.under_mouse = Some(all[0].1.clone());
        a.copy(ask("woke-map-mods"), false, false, &mut pc);
        assert!(matches!(&run(&mut a, &mut pc, 30)[..], [Out::Item(_, t)] if *t == all[0].1));
    }
}
#[test]
fn a_second_press_starts_the_wait_again_and_both_tools_hear() {
    let (mut a, mut pc) = (with_restore(), Fake::new());
    a.copy(ask("woke-map-mods"), false, false, &mut pc);
    run(&mut a, &mut pc, 400);
    pc.under_mouse = Some(items(Game::Poe2)[0].1.clone());
    pc.lag = ms(200);
    a.copy(ask("woke-craft-item"), true, false, &mut pc);
    a.copy(ask("woke-craft-item"), true, false, &mut pc);
    let out = run(&mut a, &mut pc, 300);
    let who: Vec<&str> = out.iter().map(|o| if let Out::Item(a, _) = o { a.target.as_str() } else { "?" }).collect();
    assert_eq!((who, pc.clip.clone()), (vec!["woke-map-mods", "woke-craft-item"], mine()));
    assert_eq!((pc.copies.len(), &pc.ends[..]), (2, &[(Some(ms(600)), true, true)][..]), "the last press was at the same item, and the keys are put right once");
    // Nothing under the mouse: they are too.
    (pc.under_mouse, pc.ends) = (None, vec![]);
    a.copy(ask("woke-craft-item"), false, true, &mut pc);
    run(&mut a, &mut pc, 510);
    assert_eq!(pc.ends, [(None, false, false)]);
}
#[test]
fn an_item_that_comes_after_the_wait_is_still_used_and_the_clipboard_put_back() {
    let item = items(Game::Poe1)[0].1.clone();
    let late = |then: &dyn Fn(&mut GameActions, &mut Fake)| {
        let (mut a, mut pc) = (with_restore(), Fake::new());
        (pc.lag, pc.under_mouse) = (ms(800), Some(item.clone()));
        a.copy(ask("woke-loot-filter"), false, false, &mut pc);
        assert!(matches!(&run(&mut a, &mut pc, 600)[..], [Out::NoItem(_)]));
        then(&mut a, &mut pc);
        let out = run(&mut a, &mut pc, 1100);
        assert_eq!((pc.copies.len(), a.wait()), (1, None));
        (out.iter().filter(|o| matches!(o, Out::Item(..))).count(), pc.clip)
    };
    assert_eq!(late(&|_, _| ()), (1, mine()));
    assert_eq!(late(&|a, pc| a.key(0x12, true, false, pc.t)), (1, mine()), "Alt by itself");
    assert_eq!(late(&|a, pc| a.key(0x57, true, false, pc.t)), (0, mine()), "the player went on");
    assert_eq!(late(&|_, pc| pc.front = Front::Other), (0, mine()));
    // The player's own Ctrl + C: what is there is theirs.
    assert_eq!(late(&|a, pc| { a.key(0xA2, true, false, pc.t); a.key(b'C' as u16, true, false, pc.t) }), (0, text(&item)));
    assert_eq!(late(&|a, pc| a.key(b'C' as u16, true, false, pc.t)), (0, mine()), "C by itself opens the character");
    // Something else came, from another program.
    assert_eq!(late(&|_, pc| { pc.later.clear(); pc.put_other(text("theirs")) }), (0, text("theirs")));
    assert_eq!(late(&|_, pc| pc.put_other(text("theirs"))), (1, text("theirs")), "and stays when the item comes after it");
    // An item copied in another program, a trade site say, is none of ours.
    assert_eq!(late(&|_, pc| { pc.later.clear(); pc.front = Front::Other; pc.put_other(text(&item)) }), (0, text(&item)));
    // Escape: nobody wants it any more.
    assert_eq!(late(&|a, _| assert!(a.escaped())), (0, mine()));
    // Much later it's nobody's, and all this holds nothing.
    let (mut a, mut pc) = (with_restore(), Fake::new());
    a.copy(ask("woke-loot-filter"), false, false, &mut pc);
    run(&mut a, &mut pc, 1700);
    assert_eq!(a.wait(), None);
    pc.put(text(&item));
    assert!(a.tick(&mut pc).is_empty() && pc.clip == text(&item));
}
#[test]
fn of_two_copies_the_newest_answer_counts_and_none_stays_on_the_clipboard() {
    let (one, two) = (items(Game::Poe1)[0].1.clone(), items(Game::Poe1)[1].1.clone());
    let got = |out: Vec<Out>| out.into_iter().filter_map(|o| if let Out::Item(_, t) = o { Some(t) } else { None }).collect::<Vec<_>>();
    // Pressed again while the first is on its way, and on another item after it was given up.
    for (lag, again, two_items) in [(300, 200, false), (700, 650, true)] {
        let (mut a, mut pc) = (with_restore(), Fake::new());
        (pc.lag, pc.under_mouse) = (ms(lag), Some(one.clone()));
        a.copy(ask("woke-price-check"), false, false, &mut pc);
        let mut out = run(&mut a, &mut pc, again);
        a.copy(ask("woke-price-check"), false, false, &mut pc);
        out.extend(run(&mut a, &mut pc, lag - again + 20));
        if two_items { pc.under_mouse = Some(two.clone()) }
        out.extend(run(&mut a, &mut pc, 1500));
        assert_eq!((got(out), pc.clip.clone(), a.wait()), (if two_items { vec![one.clone(), two.clone()] } else { vec![one.clone()] }, mine(), None));
    }
}
#[test]
fn what_the_player_or_another_program_copies_meanwhile_stays() {
    let item = items(Game::Poe2)[0].1.clone();
    let (mut a, mut pc) = (with_restore(), Fake::new());
    a.copy(ask("woke-price-check"), false, false, &mut pc);
    run(&mut a, &mut pc, 200);
    pc.put_other(text("theirs"));
    assert!(matches!(&run(&mut a, &mut pc, 400)[..], [Out::NoItem(_)]));
    assert_eq!(pc.clip, text("theirs"));
    // The player's own Ctrl + C during ours.
    let (mut a, mut pc) = (with_restore(), Fake::new());
    a.copy(ask("woke-price-check"), false, false, &mut pc);
    run(&mut a, &mut pc, 300);
    a.key(0x11, true, false, pc.t);
    a.key(b'C' as u16, true, false, pc.t);
    run(&mut a, &mut pc, 10);
    pc.put(text(&item));
    assert!(run(&mut a, &mut pc, 1500).iter().all(|o| !matches!(o, Out::Item(..))) && pc.clip == text(&item));
    // One held by another program right as it came.
    let (mut a, mut pc) = (with_restore(), Fake::new());
    (pc.lag, pc.under_mouse) = (ms(480), Some(item.clone()));
    a.copy(ask("woke-price-check"), false, false, &mut pc);
    run(&mut a, &mut pc, 475);
    pc.locked = true;
    assert!(run(&mut a, &mut pc, 100).is_empty());
    pc.locked = false;
    assert!(matches!(&run(&mut a, &mut pc, 100)[..], [Out::Item(..)]) && pc.clip == mine());
}
#[test]
fn a_hotkey_with_c_or_x_in_it_is_no_copy_of_the_players() {
    for vk in *b"CX" {
        let (mut a, mut pc) = (with_restore(), Fake::new());
        pc.under_mouse = Some(items(Game::Poe1)[0].1.clone());
        assert!(!a.repeats("Ctrl + Shift + C", vk as u16, 1000, 1000));
        a.copy(ask("woke-price-check"), true, false, &mut pc);
        // The keyboard's word on that same press comes after the hotkey.
        a.key(0x11, true, false, pc.t);
        for down in [true, true, false] { a.key(vk as u16, down, false, pc.t) }
        assert!(matches!(&run(&mut a, &mut pc, 100)[..], [Out::Item(..)]) && pc.clip == mine());
    }
}
#[test]
fn an_item_and_a_line_at_once_never_swap_texts() {
    let item = items(Game::Poe1)[0].1.clone();
    // The line right after the item's key: it waits, and pastes itself.
    let (mut a, mut pc) = (with_restore(), Fake::new());
    (pc.under_mouse, pc.lag) = (Some(item.clone()), ms(60));
    a.copy(ask("search-similar"), false, false, &mut pc);
    a.pressed(What::Stash("maps".into()), &mut pc);
    assert!(pc.sent.is_empty());
    let out = run(&mut a, &mut pc, 500);
    assert!(matches!(&out[..], [Out::Item(..)]));
    assert_eq!((pc.pasted.clone(), pc.clip.clone()), (vec![text("maps")], mine()));
    // The item's key right after the line: the player's own text still comes back.
    pc.pasted.clear();
    a.pressed(chat("ty"), &mut pc);
    run(&mut a, &mut pc, 20);
    a.copy(ask("woke-craft-item"), false, false, &mut pc);
    let out = run(&mut a, &mut pc, 200);
    assert!(matches!(&out[..], [Out::Item(_, t)] if *t == item));
    assert_eq!((pc.pasted.clone(), pc.clip.clone(), a.wait()), (vec![text("ty")], mine(), None));
    // And with nothing under the mouse.
    pc.under_mouse = None;
    run(&mut a, &mut pc, 300);
    a.pressed(chat("ty"), &mut pc);
    a.copy(ask("woke-craft-item"), false, false, &mut pc);
    assert!(matches!(&run(&mut a, &mut pc, 600)[..], [Out::NoItem(_)]));
    assert_eq!((pc.clip, pc.pasted.len()), (mine(), 2));
}

// ---- held keys ----

#[test]
fn a_held_key_acts_once() {
    let mut a = GameActions::default();
    let press = |a: &mut GameActions, at: u32| !a.repeats("F5", 0x74, at, at);
    // No key was heard going up yet: today's 80 ms, which lets the first repeat through.
    assert!(press(&mut a, 1000) && press(&mut a, 1500) && !press(&mut a, 1533));
    a.let_go(0x57, 1600);
    assert!(press(&mut a, 5000));
    // Our own let-go of it is no release.
    a.key(0x74, false, true, ms(5001));
    assert!(!press(&mut a, 5500) && !press(&mut a, 5533) && !press(&mut a, 5566));
    // Let go and pressed again, as quick as a hand can.
    a.let_go(0x74, 5600);
    assert!(press(&mut a, 5700));
    // Another key's release isn't this one's.
    a.let_go(0x57, 5800);
    assert!(!press(&mut a, 6200));
    // Unseen while the game was away; and never deaf for longer than a second.
    a.keys_unseen();
    assert!(press(&mut a, 6400));
    a.let_go(0x57, 6500);
    assert!(press(&mut a, 7600));
}

// ---- which keys, in each game ----

#[test]
fn each_games_keys_go_where_the_table_says() {
    use woke_settings::{Action, Book, Settings};
    let targets = |game| {
        let mut s = Settings::new(game, Book::of(game).default.clone());
        // Every tool there, with every key set.
        for (i, t) in Book::of(game).tools.iter().enumerate() {
            if s.widget(&t.kind).is_null() { s.value["widgets"].as_array_mut().unwrap().push(serde_json::json!({ "wmId": 900 + i, "wmType": t.kind })) }
            let w = s.widget_mut(&t.kind).unwrap();
            for k in &t.keys { w[&k.prop] = "Alt + F9".into() }
        }
        s.reader = true;
        s.value["woke"]["off"] = serde_json::json!([]);
        let mut out: Vec<String> = s.shortcuts().into_iter().filter_map(|k| match k.action {
            Action::CopyItem { target, .. } => Some(format!("item {target}")),
            Action::TriggerEvent { target, .. } => { let h = action(&target, false); assert!(h.words.contains(&target)); Some(format!("action {}", target.split(':').next().unwrap())) }
            _ => None,
        }).collect();
        out.sort();
        out.dedup();
        out
    };
    let (one, two) = (targets(woke_settings::Game::Poe1), targets(woke_settings::Game::Poe2));
    println!("PoE 1: {one:?}\nPoE 2: {two:?}");
    for t in ["item price-check", "item woke-map-mods", "item woke-craft-item"] { assert!(one.iter().any(|x| x == t) && two.iter().any(|x| x == t), "{t}") }
    // Both of its keys go to the page by name: the Listed one isn't the window's own.
    assert!(one.contains(&"action woke-net-worth".into()) && two.contains(&"action woke-net-worth".into()));
    assert!(two.iter().any(|t| t.contains("runeshape")) && !one.iter().any(|t| t.contains("runeshape")));
}
#[test]
fn the_apps_own_checks_never_come_back_to_it_through_the_page() {
    for t in ["price-check", "woke-loot-filter"] {
        let h = item(t, "Item Class: Maps\n", (1, 1), (0, 0), true, Instant::now());
        assert!(!h.wake && !h.words.contains(t) && h.words.contains("\"focusOverlay\":false"));
    }
    assert!(!action(woke_settings::keys::HIDE_ALL, false).wake && action("woke-trade:3:step", false).wake);
}

#[test]
fn a_page_at_rest_wakes_for_an_item_or_a_key_and_for_nothing_else() {
    let wakes = [item("woke-craft-item", "x", (0, 0), (0, 0), true, Instant::now()), action("woke-trade:3:step", false)];
    let not = [item("price-check", "x", (0, 0), (0, 0), true, Instant::now()), action(woke_settings::keys::HIDE_ALL, false), chat_dropped(&Lost { what: chat("hi"), asks: vec![], busy: false, held: false }, "a:1")];
    let all = |h: &Hand| [Page::None, Page::Starting, Page::Resting, Page::Up].map(|p| give(h.wake, p));
    for h in &wakes { assert_eq!(all(h), [Give::KeepAndStart, Give::Keep, Give::WakeAndSay, Give::Say]) }
    for h in &not { assert_eq!(all(h), [Give::Drop, Give::Drop, Give::Say, Give::Say]) }
}
#[test]
fn what_waits_for_the_page_comes_in_order_once() {
    let (mut w, t) = (Waiting::default(), Instant::now());
    for k in ["a", "b", "a"] { w.keep(k.into(), t) }
    assert!(w.any(t));
    assert_eq!(w.take(t), ["a", "b", "a"]);
    assert!(!w.any(t) && w.take(t).is_empty());
}
