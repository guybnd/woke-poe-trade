//! Keys that a thread's own record has as down with nobody holding them (vendor/gpui_platform_windows/src/held.rs).
#[path = "../../../vendor/gpui_platform_windows/src/held.rs"]
mod held;
use held::let_go;

const SHIFT: u8 = 0x10;
const CTRL: u8 = 0x11;
const CAPS: u8 = 0x14;
const ESCAPE: u8 = 0x1B;
const SPACE: u8 = 0x20;
const L_SHIFT: u8 = 0xA0;
const BUTTON: u8 = 0x01;

fn record(down: &[u8]) -> [u8; 256] {
    let mut r = [0; 256];
    for k in down { r[*k as usize] = 0x80 }
    r
}
fn down(r: &[u8; 256]) -> Vec<u8> { (0..=255).filter(|k| r[*k as usize] & 0x80 != 0).collect() }

#[test]
fn shift_and_space_let_go_in_the_game_are_up_at_the_next_escape() {
    let mut r = record(&[SHIFT, ESCAPE, SPACE, L_SHIFT]);
    assert_eq!(let_go(&mut r, || false, |k| k == ESCAPE), [SHIFT, SPACE, L_SHIFT]);
    assert_eq!(down(&r), [ESCAPE]);
    assert!(let_go(&mut r, || false, |k| k == ESCAPE).is_empty(), "once");
}
#[test]
fn what_is_held_stays_down_and_one_not_told_of_comes_in() {
    let mut r = record(&[SHIFT, SPACE]);
    assert!(let_go(&mut r, || false, |k| [SHIFT, SPACE, CTRL].contains(&k)).is_empty());
    assert_eq!(down(&r), [SHIFT, SPACE], "nothing wrong, nothing written");
    assert_eq!(let_go(&mut r, || false, |k| [SHIFT, CTRL].contains(&k)), [SPACE]);
    assert_eq!(down(&r), [SHIFT, CTRL]);
}
/// A slow frame: Shift + Space was pressed and let go, and Space is only heard now.
#[test]
fn with_keys_on_their_way_nothing_changes() {
    let mut r = record(&[SHIFT, SPACE]);
    assert!(let_go(&mut r, || true, |_| false).is_empty());
    assert_eq!(down(&r), [SHIFT, SPACE]);
}
#[test]
fn the_light_of_caps_lock_and_the_mouse_stay() {
    let mut r = record(&[SHIFT, BUTTON]);
    r[CAPS as usize] = 0x81;
    assert_eq!(let_go(&mut r, || false, |_| false), [SHIFT, CAPS]);
    assert_eq!((down(&r), r[CAPS as usize]), (vec![BUTTON], 1));
}
