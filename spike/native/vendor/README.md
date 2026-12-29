# GPUI, with the fault guards

`gpui`, `gpui_platform_windows` and `gpui_renderer_d3d11` are the published 0.3.0
crates (Apache-2.0), without their examples, tests and docs, plus twenty-five changes. A panic costs the part
it happened in, not the app: `faults.patch` is that change; what it guards is
written at the top of `gpui/src/fault.rs`. `crates/ui/tests/faults.rs` proves it.

A newer GPUI: copy them from `~/.cargo/registry/src`, delete the same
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
doesn't close it. A right-click stops one that was about to come: it would cover
the menu. `Window::hide_tooltip` closes the open one (it was dragged off,
`crates/ui/src/kept.rs`), and one that calls `Window::keep_tooltip_on_wheel` as it
is drawn gets the mouse wheel instead of closing (a PoE 2 gem's level). The tests
`alt_keeps_a_tooltip`, `a_tooltip_is_dragged_off_and_compared` and
`the_wheel_turns_a_gems_level` in `crates/panel/src/testing.rs` prove it. Apply it last.

The fourth is `trim.patch`, in the renderer only: `trim()` asks the graphics
driver to give back the memory it keeps to draw faster, for when no window is open
(`crates/app/src/memory.rs`), and the driver starts without its own
threads, which took 18 MB (`WOKE_ONE_DRIVER_THREAD=0` gives them back, to measure).

The fifth is `idle.patch`: the screen refresh thread rests while no window needs a
frame. The published crate asks every window to paint at every refresh of the screen,
14,400 times a minute at 240 Hz, with nothing to draw. Now a window says that it wants a
frame, by GPUI's own frame waker, which the Windows side never used, and the thread
sleeps when none does: with no window on the screen till one is there, and with one that stands
still it looks after 2, 4, 8, 16 and then every 32 seconds. A lost graphics device is told by Windows
(`gpui_renderer_d3d11/src/lost.rs`). How it works, and what the look is for, is written at the top of `gpui_platform_windows/src/rest.rs`; `crates/ui/tests/rest.rs`
proves it. What wants a frame:

- a window that became dirty (`notify`, `refresh`), also from a timer or another thread;
- `on_next_frame` and `request_animation_frame`, so everything that moves;
- a frame put off by a frame limit, or asked for in the middle of another draw;
- the frames GPUI keeps presenting for a second after fast input;
- a touchpad's gesture, which is only read while drawing;
- a window that comes on the screen, and one whose graphics device was lost.

It also gives names to the threads GPUI and Windows' thread pool run its work on.
`gpui/src/wakes.rs` counts what woke the app (`WOKE_WAKES`, `crates/app/src/wakes.rs`).
A frame that nobody asked for is found by the slow look and written to the log as a
fault. Apply it after `trim.patch`.

`idle.patch` also holds a fix of the mouse on Windows (`handle_mouse_move_msg`): GPUI takes a
move to where it last saw the mouse for one that Windows made up, and drops it. The overlay hears
nothing of the mouse while the game is played, so a mouse that came back to the very same pixel
was lost, and with it the hover. The first move after the mouse was away is heard now, wherever it is.

And `with_keys_as_held` (`events.rs`): while a mouse message is handed on from another window, Shift and
its like are read off the keyboard itself, so nobody has to write the thread's record of the keys.

The sixth is `spare.patch`: `gpui::spare::let_go` gives back the room a big window left in the
lists a frame is built in, which otherwise keep the size of the biggest frame so far (8 MB
after the loot filter's window). `give_back` in `crates/app/src/overlay.rs` calls it once nothing
is open; `crates/ui/tests/spare.rs` proves it. Apply it after `trim.patch` and `idle.patch`.

The seventh is `tooltip-at.patch`: `Window::tooltip_at` says where the tooltip on screen was last
drawn. A site in a tool's own window is another program's window over ours, and gets a hole there
(`crates/app/src/overlay/sites.rs`). Apply it after `kept-tooltip.patch`.

The eighth is `clipboard.patch`: a paste asks the program that copied last whether it answers, for 50 ms at
most, before it opens the clipboard. A program may only promise what it copied, and Windows waits for it: a
hung one held the window with it, and kept every other program from copying.
A paste tries again for 25 ms while another program has the clipboard open, a copy for some 275: a program that
keeps what was copied opens it often, and the copy was lost without a word. `crates/app/tests/copy.rs` proves the
copy's; it writes to the clipboard, so it runs only when asked: `cargo test -p woke-app --test copy -- --ignored`.

The ninth is `keys-let-go.patch`: every thread has its own record of which keys are down, and Windows now and
then leaves a key down in ours that was let go in the game (Shift + Space, which shuts the overlay at the press).
The next Escape was then Shift + Escape and shut nothing. The record is put right when a window comes to the front and at each key
pressed (`gpui_platform_windows/src/held.rs`); `crates/ui/tests/held.rs` proves the rule. Apply it after `idle.patch`.

The tenth is `key-told.patch`: `gpui_platform_windows::key_told` says which key a key event is about, by
Windows' number. A keystroke has only what it types: ";" for "Semicolon", "!" for "Shift + 1", "4" for both keys
with a 4. `key_now` in `crates/app/src/platform/hotkeys.rs` names it as the settings do. Apply it after `keys-let-go.patch`.

The eleventh is `bars.patch`: inside `with_scroll_bars` everything that scrolls down gets a bar, drawn as
the caller says, and its children have that much less room, as with the web's `overflow: auto`
(`gpui/src/bars.rs`). A tool's window draws the game's bar with it (`look::panel` in `crates/ui/src/look.rs`).
A child that only covers its box no longer counts as something to scroll: with padding it left the box
scrollable by the padding. A `list` keeps what it knew of its rows' heights when its width changes.
`crates/ui/tests/table.rs` and `bars.rs` prove it. Apply it after `faults.patch` and `zoom.patch`.

The twelfth is `letters.patch`: `FontFeatures::with_letter_spacing(em)`, the web's `letter-spacing`, for
which GPUI has no word (`space_letters` in `gpui/src/text_system/line_layout.rs`). Ligatures are off with it.
Apply it after `zoom.patch`.

The thirteenth is `sheer.patch`: a box one can see through (its own ground, or "Panel opacity") doesn't show its
own shadow: that stays outside the box, as with the web (`grounds_are_as_todays` in `crates/dock` proves it), and what is painted can be made fainter (`Window::faded`).
Apply it after `bars.patch`, whose `floats` it holds as well.

The fourteenth is `keep-scrolled.patch`: `Window::keep_scrolled` names views whose lists stay scrolled while they
aren't drawn. GPUI forgets a list's offset after one frame without it, unless the view keeps a handle. The tools' windows
go out of sight under a price check and with the overlay, and come back as they were left; `crates/window/tests/scrolled.rs`
proves it. Apply it after the ones before.

The fifteenth is `cursors.patch`, for the mouse. `gpui_platform_windows::draw_cursors` takes the app's own
drawings of the cursors, made at the scale of the display the window under the mouse is on
(`gpui_platform_windows/src/cursors.rs`; the drawings are `crates/ui/src/cursors.rs`). What isn't drawn is
Windows' own, with its move and help cursors under two words GPUI had for nothing. A new cursor shows at
once: Windows asks for one before it tells of a move, so what the mouse came to rest on kept the last thing's.
And `outline_what_is_clicked` (`gpui/src/outline.rs`): a line round what has the pointing hand, while the mouse
is on it. Apply it after `keep-scrolled.patch`.

The sixteenth is `tooltip-colors.patch`: `Palette::not_in_tooltips` keeps a part's colours out of its tooltips. The
price check has stronger words and lines than the rest of the app, and its tooltips are the app's. Apply it after `cursors.patch`.

The seventeenth is `tips.patch`: when a tooltip shows, when it doesn't and where it stands, as in today's app
(`title-tip.ts`, `item-tip.ts`, `help-tip.ts` and `GameTooltip.vue` there). `gpui/src/tips.rs` has the rules and
the four kinds: words, an item's, a help mark's card and one that hangs under its thing. Who makes one says its kind with `tooltip_is`
(`kept::wrap` and `widgets::help_tip` do), and may say `tooltip_waits` and `tooltip_while_quiet`; what is held on
the mouse calls `Window::quiet_tooltips`. The wheel over an item's tooltip is no longer held for it
(`keep_tooltip_on_wheel` of `kept-tooltip.patch` is gone): a list scrolls unless the tooltip takes the wheel
itself. `crates/ui/tests/tips.rs` has a test for each rule, `crates/filter-ui/tests/tips.rs` one for the price
handles. GPUI's own tests in `div.rs` say the new rules too, but don't run here. Apply it after `tooltip-colors.patch`. Once a scroll has settled,
the window looks again at what is under a mouse at rest, so that has its tooltip without a move.

The eighteenth is `page.patch`: what a web page does by itself and today's app counts on. Page Up, Page Down,
Home and End scroll the part that is meant (`scroll_keys.rs`), a text that ends in "…" is shown whole under the
mouse unless something round it has a tooltip (`cut_off.rs`), and inside `gpui::selectable` words can be
selected and copied (`select.rs`). A key does the first and the last only when nothing else took it.
`crates/ui/tests/keys.rs` proves all three. Apply it after `tips.patch`.

The nineteenth is `front.patch`: what is deferred with `OVER_ITEM_TOOLTIPS` is drawn over an item's tooltip and has
the mouse before it, while hints in words stay over both. A word's card that was pinned in a tooltip lay behind that
tooltip, since GPUI draws the tooltip after everything. `crates/ui/tests/front.rs` proves the order. Apply it after
`page.patch`.

The twentieth is `moves.patch`: what moves in today's app moves here, without anything drawn anew for it. A part is
painted once, in its place; on the way there the shapes of the finished picture are shifted and made fainter before each
frame is shown, 60 a second at most (`moves.rs`, `scene.rs`). So a click finds all of it at once, and when it's over the window rests.
`folds.rs` finds what a head opened or shut and lets that glide. `wheel.rs` is the wheel, Page Up and Page Down as in
Chromium, with its curve and its times, and the middle button that pans: a list is drawn where it ends, with the strip
it comes from (`Window::in_reach`, `ScrollHandle::in_reach` for what draws only what can be seen), and a press stops it where it's
seen. With `App::reduce_motion` nothing of it moves. `crates/ui/tests/moves.rs` and `wheel.rs` prove it. Apply it after `front.patch`.

The twenty-first is `rows.patch`: Up and Down go over whatever is a row, as in today's `WPanel.vue`. An element says
it is one with `arrow_row()` (ours do with `reach_row()`); `Window::arrow_row` gives the next one the keyboard and
scrolls to it, `Window::reveal_row` scrolls to where Tab landed (`scroll_keys.rs`). `crates/window/src/frame.rs`
calls it for every tool window. `crates/window/tests/arrows.rs` proves it. Apply it after
`moves.patch`.

The twenty-second is `ctrl-cursor.patch`: `Window::set_cursor_style_with_ctrl` gives a place another cursor while Ctrl
is held, changed the moment the key goes down or up with the mouse still, and without drawing the window anew. A text
box and a number box keep their own. `draw_cursors` also asks which picture is held, so that the currency in hand in
Craft is the mouse itself (`hold` in `crates/ui/src/cursors.rs`). `crates/ui/tests/cursors.rs` and the price check's
`ctrl_shows_a_lens_on_a_mod_line` prove it. Apply it after `rows.patch`.

And `slow.patch`: `gpui::slow` tells the app's log what held the windows' thread for 60 ms or more: a task (by the place
it was started), putting a picture on screen, giving memory back. Apply it after `ctrl-cursor.patch`.

And `grows.patch`: `Moving::grow` lets what comes grow out of a point, all of it small there at first (its corners,
borders, shadows, words and pictures as well), without drawing it anew. The mouse goes by where it will be. The price
check comes out of the item so, and out of its icon. `crates/ui/tests/all/moves.rs` proves it. Apply it after `slow.patch`.

And `by-click.patch`: an item's tooltip may say with `tooltip_keeps` that Alt keeps it only once its thing was clicked, or never
(`TipKeeps` in `gpui/src/tips.rs`). The price check's tooltip look shows more with Alt, so there a tooltip under the mouse
would stay in the way. `crates/ui/tests/all/tips.rs` proves it. Apply it after `grows.patch`.
