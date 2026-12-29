use super::*;
const ICON: HitArea = HitArea { id: 7, rect: Rect { x: 100, y: 0, w: 40, h: 40 }, takes: true };
const NOTE: HitArea = HitArea { id: 8, rect: Rect { x: 120, y: 20, w: 200, h: 40 }, takes: false };
const ON: (i32, i32) = (110, 10);
const OFF: (i32, i32) = (900, 700);
fn rig() -> Touch {
    let mut t = Touch::default();
    assert_eq!(t.areas(&[ICON, NOTE], OFF, &[], 0.), []);
    assert!(!t.live());
    assert_eq!(t.state(Front::Game, true, OFF, &[], 0.), []);
    assert!(t.live());
    t
}
fn to(t: &mut Touch, at: (i32, i32), now: f64) -> Vec<Act> { t.moved(at, || true, now) }

#[test]
fn over_an_icon_the_mouse_is_ours_and_off_it_the_games() {
    let mut t = rig();
    assert_eq!(to(&mut t, ON, 1.), [Act::Take, Act::Over(vec![7])]);
    assert_eq!(to(&mut t, (139, 39), 2.), [Act::Over(vec![7, 8])]);
    assert_eq!(to(&mut t, (140, 39), 3.), [Act::Give, Act::Over(vec![8])], "the far edge isn't in it");
    assert_eq!(to(&mut t, OFF, 4.), [Act::Over(vec![])]);
    assert!(!t.taken());
}
#[test]
fn clicks_are_caught_on_the_place_under_the_mouse_and_nowhere_else() {
    const NEXT: HitArea = HitArea { id: 9, rect: Rect { x: 140, y: 0, w: 40, h: 40 }, takes: true };
    let mut t = rig();
    assert_eq!(t.catch(None, false), None);
    t.areas(&[NOTE, ICON, NEXT], OFF, &[], 1.);
    to(&mut t, (130, 30), 2.);
    assert_eq!(t.catch(None, false), Some(ICON.rect), "not the note's, which is only told of");
    to(&mut t, (150, 30), 3.);
    assert_eq!(t.catch(Some(ICON.rect), false), Some(NEXT.rect), "it goes along");
    let mut t = typing();
    assert_eq!(t.catch(None, false), Some(ICON.rect), "a box's own clicks come the same way");
    t.rescue(20.);
    assert_eq!(t.catch(Some(ICON.rect), false), None);
    // Held since the game had the mouse: the game's.
    let mut t = rig();
    t.pressed(Button::Right, OFF, 1.);
    to(&mut t, ON, 2.);
    assert_eq!(t.catch(None, false), None);
}
#[test]
fn a_place_dragged_along_is_caught_where_it_was_until_let_go() {
    let at = |x, y| HitArea { rect: Rect { x, y, ..ICON.rect }, ..ICON };
    let mut t = rig();
    to(&mut t, ON, 1.);
    t.pressed(Button::Left, ON, 2.);
    // The mouse is ahead of it each time.
    for (n, x) in [300, 600, 890].into_iter().enumerate() {
        let now = 10. * n as f64;
        to(&mut t, (x + 200, 700), 10. + now);
        t.areas(&[at(x, 690)], (x + 200, 700), &[Button::Left], 12. + now);
        assert_eq!(t.catch(Some(ICON.rect), true), Some(ICON.rect));
    }
    t.areas(&[at(890, 690)], OFF, &[Button::Left], 50.);
    t.released(Button::Left, OFF, 60.);
    assert_eq!(t.catch(Some(ICON.rect), false), Some(at(890, 690).rect), "let go on it: it's caught there now");
    // Held still for longer than anyone drags.
    let mut t = rig();
    to(&mut t, ON, 1.);
    t.pressed(Button::Left, ON, 2.);
    to(&mut t, OFF, 3.);
    assert_eq!(t.check(OFF, 29_000.), []);
    assert_eq!(t.catch(Some(ICON.rect), true), Some(ICON.rect));
    t.check(OFF, 30_100.);
    t.check(OFF, 31_700.);
    assert_eq!(t.catch(Some(ICON.rect), true), None);
    t.released(Button::Left, OFF, 32_000.);
    to(&mut t, ON, 32_001.);
    t.pressed(Button::Left, ON, 32_002.);
    assert_eq!(t.catch(Some(ICON.rect), true), Some(ICON.rect), "the next one counts again");
}
#[test]
fn nothing_is_caught_once_the_overlay_opens_hides_or_the_game_is_left() {
    for pressed in [false, true] {
        for (front, shown) in [(Front::Open, true), (Front::Away, true), (Front::Game, false)] {
            let mut t = rig();
            to(&mut t, ON, 1.);
            if pressed { t.pressed(Button::Left, ON, 2.); }
            t.state(front, shown, ON, &[], 3.);
            assert_eq!(t.catch(Some(ICON.rect), pressed), None, "{front:?} {shown} {pressed}");
        }
        let mut t = rig();
        to(&mut t, ON, 1.);
        if pressed { t.pressed(Button::Left, ON, 2.); }
        t.areas(&[], ON, &[], 3.);
        assert_eq!(t.catch(Some(ICON.rect), pressed), None);
    }
}
#[test]
fn a_press_the_game_got_is_told_and_one_of_ours_is_not() {
    let mut t = rig();
    to(&mut t, (200, 30), 1.);
    assert_eq!(t.pressed(Button::Right, (200, 30), 2.), [Act::Pressed { id: 8, right: true }]);
    assert_eq!(t.released(Button::Right, (200, 30), 3.), []);
    to(&mut t, ON, 4.);
    assert_eq!(t.pressed(Button::Left, ON, 5.), []);
    assert_eq!(t.released(Button::Left, ON, 6.), []);
    assert!(t.taken(), "still ours after a click: the next one is too");
    assert_eq!(to(&mut t, OFF, 7.), [Act::Give, Act::Over(vec![])]);
}
#[test]
fn a_held_button_never_loses_the_game_its_mouse() {
    let mut t = rig();
    t.pressed(Button::Right, OFF, 1.);
    assert_eq!(to(&mut t, ON, 2.), [Act::Over(vec![7])]);
    assert_eq!(t.pressed(Button::Left, ON, 3.), [Act::Pressed { id: 7, right: false }]);
    t.released(Button::Left, ON, 4.);
    assert_eq!(t.released(Button::Right, ON, 5.), [Act::Take]);
    // Held since before anyone watched.
    let mut t = Touch::default();
    t.areas(&[ICON], ON, &[], 0.);
    assert_eq!(t.state(Front::Game, true, ON, &[Button::Left], 0.), [Act::Over(vec![7])]);
    assert_eq!(to(&mut t, (111, 10), 1.), []);
    // Its release went unseen.
    assert_eq!(t.moved((112, 10), || false, 2.), [Act::Take]);
}
#[test]
fn a_drag_keeps_the_mouse_until_let_go_also_when_its_area_goes() {
    let mut t = rig();
    to(&mut t, ON, 1.);
    t.pressed(Button::Left, ON, 2.);
    assert_eq!(to(&mut t, OFF, 3.), [Act::Over(vec![])]);
    assert_eq!(t.areas(&[NOTE], OFF, &[Button::Left], 4.), []);
    assert_eq!(t.check(OFF, 20_000.), []);
    assert!(t.taken());
    assert_eq!(t.released(Button::Left, OFF, 20_001.), [Act::Give]);
    // The release never comes: 30 s, and then the off-area wait.
    to(&mut t, OFF, 21_000.);
    t.areas(&[ICON], OFF, &[], 21_001.);
    to(&mut t, ON, 21_002.);
    t.pressed(Button::Left, ON, 21_003.);
    assert_eq!(t.check(OFF, 51_000.), []);
    assert_eq!(t.check(OFF, 51_100.), []);
    assert_eq!(t.check(OFF, 52_700.), [Act::Give, Act::Over(vec![])]);
}
#[test]
fn an_area_that_comes_or_goes_under_a_still_mouse() {
    let mut t = rig();
    to(&mut t, ON, 1.);
    assert_eq!(t.areas(&[NOTE], ON, &[], 2.), [Act::Give, Act::Over(vec![])]);
    assert_eq!(t.areas(&[ICON], ON, &[], 3.), [Act::Take, Act::Over(vec![7])]);
    // The same place, only told of from now on.
    assert_eq!(t.areas(&[HitArea { takes: false, ..ICON }], ON, &[], 4.), [Act::Give]);
}
#[test]
fn another_program_in_front_or_a_hidden_window_gives_it_back() {
    for (front, shown) in [(Front::Away, true), (Front::Game, false)] {
        for click in [false, true] {
            let mut t = rig();
            to(&mut t, ON, 1.);
            if click { t.pressed(Button::Left, ON, 2.); t.released(Button::Left, ON, 3.); }
            assert_eq!(t.state(front, shown, ON, &[], 4.), [Act::Give, Act::Over(vec![])]);
            assert!(!t.live());
            assert_eq!(t.state(Front::Game, true, ON, &[], 5.), [Act::Take, Act::Over(vec![7])], "and back");
        }
    }
}
#[test]
fn a_hook_windows_dropped_does_not_keep_the_mouse() {
    let mut t = rig();
    to(&mut t, ON, 1.);
    assert_eq!(t.check(ON, 500.), []);
    assert_eq!(t.check(OFF, 1000.), []);
    assert_eq!(t.check(OFF, 2000.), []);
    assert_eq!(t.check(OFF, 2500.), [Act::Give, Act::Over(vec![])]);
    assert_eq!(to(&mut t, ON, 3000.), [Act::Take, Act::Over(vec![7])]);
}
#[test]
fn after_the_rescue_key_the_area_under_the_mouse_waits_for_it_to_leave() {
    let mut t = rig();
    to(&mut t, ON, 1.);
    assert_eq!(t.rescue(2.), [Act::Give]);
    assert_eq!(to(&mut t, (111, 10), 3.), []);
    assert!(!t.taken());
    to(&mut t, OFF, 4.);
    assert_eq!(to(&mut t, ON, 5.), [Act::Take, Act::Over(vec![7])]);
}

/// A rig with a box open on the icon after a click there, and the keyboard with it.
fn typing() -> Touch {
    let mut t = rig();
    to(&mut t, ON, 1.);
    t.pressed(Button::Left, ON, 2.);
    t.released(Button::Left, ON, 3.);
    assert_eq!(t.ask(7, 10.), []);
    assert_eq!(t.keys(false, false, 11.), [Act::TakeKeys]);
    assert_eq!(t.state(Front::Typing, true, ON, &[], 12.), []);
    assert!(t.typing() && t.taken());
    t
}
#[test]
fn a_box_gets_the_keyboard_and_gives_it_back() {
    let mut t = typing();
    assert_eq!(to(&mut t, (111, 11), 5000.), [], "it keeps it while the mouse is there");
    t.done(6000.);
    assert_eq!(t.keys(true, false, 6001.), [], "Enter is still down");
    assert_eq!(t.keys(false, false, 6100.), [Act::GiveKeys]);
    assert!(t.typing(), "until the game is in front, our window isn't the open overlay");
    assert_eq!(t.state(Front::Game, true, ON, &[], 6110.), []);
    assert!(!t.typing() && t.taken(), "the mouse is still on the icon");
}
#[test]
fn only_a_click_there_a_moment_ago_opens_one() {
    let mut t = rig();
    assert_eq!(t.ask(7, 1.), [Act::KeysLost], "never clicked");
    to(&mut t, ON, 2.);
    assert_eq!(t.ask(7, 3.), [Act::KeysLost], "only hovered");
    t.pressed(Button::Left, ON, 4.);
    t.released(Button::Left, ON, 5.);
    assert_eq!(t.ask(8, 6.), [Act::KeysLost], "another one");
    assert_eq!(t.ask(99, 6.), [Act::KeysLost], "not in the list");
    assert_eq!(t.ask(7, 2000.), [Act::KeysLost], "too long ago");
    t.pressed(Button::Left, ON, 2100.);
    t.released(Button::Left, ON, 2101.);
    to(&mut t, OFF, 2102.);
    assert_eq!(t.ask(7, 2103.), [Act::KeysLost], "the mouse went on");
    assert!(!t.typing());
    // A click the game got isn't one of ours.
    let mut t = rig();
    t.areas(&[NOTE], (200, 30), &[], 1.);
    t.pressed(Button::Left, (200, 30), 2.);
    assert_eq!(t.ask(8, 3.), [Act::KeysLost]);
    assert!(!t.typing());
}
#[test]
fn a_key_held_in_the_game_does_not_come_along() {
    let mut t = rig();
    to(&mut t, ON, 1.);
    t.pressed(Button::Left, ON, 2.);
    t.released(Button::Left, ON, 3.);
    t.ask(7, 10.);
    assert_eq!(t.keys(true, false, 500.), []);
    assert_eq!(t.keys(false, false, 530.), [Act::TakeKeys]);
    let mut t = rig();
    to(&mut t, ON, 1.);
    t.pressed(Button::Left, ON, 2.);
    t.released(Button::Left, ON, 3.);
    t.ask(7, 10.);
    assert_eq!(t.keys(true, false, 1600.), [Act::KeysLost], "still walking");
    assert!(!t.typing());
    assert_eq!(t.keys(false, false, 1700.), []);
}
#[test]
fn the_mouse_leaving_or_the_area_going_ends_it() {
    let mut t = typing();
    assert_eq!(to(&mut t, OFF, 100.), [Act::Give, Act::Over(vec![]), Act::KeysLost]);
    assert_eq!(t.keys(false, false, 130.), [Act::GiveKeys]);
    t.done(131.);
    assert_eq!(t.keys(false, false, 200.), [], "asked once");
    assert_eq!(t.keys(false, false, 800.), [Act::GiveKeys], "and again if Windows didn't");
    for list in [vec![], vec![NOTE], vec![HitArea { takes: false, ..ICON }]] {
        let mut t = typing();
        assert!(t.areas(&list, ON, &[], 100.).contains(&Act::KeysLost));
        assert_eq!(t.keys(false, false, 130.), [Act::GiveKeys]);
    }
    let mut t = typing();
    assert!(t.state(Front::Typing, false, ON, &[], 100.).contains(&Act::KeysLost), "hidden");
    assert_eq!(t.keys(false, false, 130.), [Act::GiveKeys]);
}
/// Let go with the mouse on an icon, off the screen as it hangs, and back with the mouse at `at`.
fn hung(at: (i32, i32)) -> Touch {
    let mut t = rig();
    to(&mut t, ON, 1.);
    t.rescue(1000.);
    t.state(Front::Game, false, ON, &[], 1001.);
    assert_eq!(to(&mut t, OFF, 2000.), [], "nobody watches it leave");
    t.state(Front::Game, true, at, &[], 5000.);
    t
}
#[test]
fn after_a_hang_the_icon_works_at_once_if_the_mouse_had_left_it() {
    assert_eq!(to(&mut hung(OFF), ON, 5001.), [Act::Take, Act::Over(vec![7])], "the first move goes straight onto it");
    // Nothing changed but where the mouse is seen.
    let mut t = rig();
    to(&mut t, ON, 1.);
    t.rescue(2.);
    t.state(Front::Open, true, OFF, &[], 3.);
    t.state(Front::Game, true, OFF, &[], 4.);
    assert_eq!(to(&mut t, ON, 5.), [Act::Take, Act::Over(vec![7])]);
}
#[test]
fn the_rescue_key_takes_the_keyboard_back_too() {
    let mut t = typing();
    assert_eq!(t.rescue(100.), [Act::Give, Act::KeysLost, Act::GiveKeys]);
    assert!(!t.typing());
}
#[test]
fn alt_is_told_only_with_areas_and_the_game_in_front() {
    assert_eq!(Touch::default().alt(true), []);
    let mut t = rig();
    assert_eq!(t.alt(true), [Act::Alt(true)]);
    assert_eq!(t.alt(true), [], "a repeat");
    assert_eq!(t.watch(), Some(250));
    assert_eq!(t.keys(true, true, 1.), []);
    assert_eq!(t.alt(false), [Act::Alt(false)]);
    t.alt(true);
    assert_eq!(t.keys(false, false, 2.), [Act::Alt(false)], "its release went unseen");
    t.alt(true);
    assert_eq!(t.state(Front::Open, true, OFF, &[], 3.), [Act::Alt(false)]);
    assert_eq!(t.alt(true), []);
    assert_eq!(t.watch(), None);
    let mut t = rig();
    t.alt(true);
    assert_eq!(t.areas(&[], OFF, &[], 3.), [Act::Alt(false)]);
}
#[test]
fn alt_held_to_see_the_game_leaves_the_kept_tooltip_to_be_dragged() {
    let tip = |takes| HitArea { id: KEPT + 1, rect: Rect { x: 1000, y: 1000, w: 200, h: 100 }, takes };
    let (on, mut t) = ((1050, 1050), rig());
    assert!(!t.stays());
    t.areas(&[ICON, NOTE, tip(false)], on, &[], 1.);
    assert!(t.stays());
    // Lying on it already, as after a click that went through to the game.
    t.pressed(Button::Left, on, 2.);
    t.released(Button::Left, on, 3.);
    assert!(!t.taken());
    t.alt(true);
    assert_eq!(t.areas(&[ICON, NOTE, tip(true)], on, &[], 4.), [Act::Take]);
    assert_eq!(t.peek(true, on, &[], 279.), []);
    assert!(t.taken() && t.catch(None, false) == Some(tip(true).rect), "Alt held on");
    to(&mut t, ON, 300.);
    assert!(!t.taken() && t.over.is_empty(), "the icon isn't drawn, so its place is the game's");
    t.peek(false, ON, &[], 400.);
    assert!(t.taken(), "and it is back with the icon");
}
