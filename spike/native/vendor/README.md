# GPUI, with the fault guards

`gpui` and `gpui_platform_windows` are the published 0.3.0 crates (Apache-2.0),
without their examples, tests and docs, plus three changes. A panic costs the part
it happened in, not the app: `faults.patch` is that change; what it guards is
written at the top of `gpui/src/fault.rs`. `crates/ui/tests/faults.rs` proves it.

A newer GPUI: copy both crates from `~/.cargo/registry/src`, delete the same
folders and the `[[example]]`, `[[test]]` and `[[bench]]` parts of `gpui/Cargo.toml`,
then `git apply vendor/faults.patch`.

The second change is `zoom.patch`: a part of a window drawn bigger or smaller
(`zoomed`), all text bigger or smaller (`set_text_scale`), and a part's colours
changed for others (`recolored`). A view inside never knows: its sizes, the
mouse, `viewport_size` and its popups are all in its own pixels. Settings › Look
uses it (`crates/ui/src/look.rs`), so no window has to multiply its lengths.
How it works is written at the top of `gpui/src/zoom.rs`;
`crates/ui/tests/zoom.rs` proves it. Apply it after `faults.patch`.

The third is `kept-tooltip.patch`: while Alt is held a tooltip stays where it is
and no other takes its place, as with the game's own inspect, and a press on it
doesn't close it. `Window::hide_tooltip` closes the open one (it was dragged off,
`crates/ui/src/kept.rs`), and one that calls `Window::keep_tooltip_on_wheel` as it
is drawn gets the mouse wheel instead of closing (a PoE 2 gem's level). The tests
`alt_keeps_a_tooltip`, `a_tooltip_is_dragged_off_and_compared` and
`the_wheel_turns_a_gems_level` in `crates/panel/src/testing.rs` prove it. Apply it last.
