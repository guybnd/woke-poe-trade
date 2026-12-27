# Settings › Look on the native windows

The app keeps the settings, in `looks.json` (`woke_setup::looks`), and calls
`look::set`; every open window is drawn anew. Settings › Look changes them
here. Today's page still draws some windows: it's told each change, and can
make some itself (`Said::Look`), of which only what it changed counts.

| Setting | Native |
|---|---|
| UI size, Panel size, Price check window size | `look::window(zoom, view)`: the view is drawn that many times as big and never knows |
| Text size | every text, by the drawing library. Boxes with a height of their own use `look::tall(24.)` |
| Panel opacity, solid under the mouse | the grounds named in `SURFACES`, and the stone under a window (`art::floor`). What opens over a window stays solid: `widgets::on_sheet` with the game's frame, or `theme::POPUP` as its ground |
| Window art, for each game | `look::art(poe2)`; a pick in the price check or the dock shows at once and is told to the page |
| Row density | `look::row_height()` |
| Dock colours | `look::frame(zoom, view)`: the dock's colours are changed for the player's as it's drawn |
| Darken the game | `look::backdrop` |

Loot filter labels are the game's: `as_in_game` keeps "Text size" off them.

## In new code

- A box with a height of its own and text in it: `look::tall(24.)` in place of `px(24.)`, or big text is cut. The same for the width of a number box. Line heights grow by themselves.
- A menu's row: `look::row_height()`.
- The game's stone and frames: `look::art(poe2)`, never the game's own by hand.
- To see it: `LOOK_SET="woke.textScale=150 woke.uiSize=160 woke.density=compact" ./look.sh pic out.png price poe2`.
- The mouse: `crate::cursors` names today's cursors. What is clicked has `cursor_pointer()` and gets the gold line by itself, so what can't be clicked now has `cursor_default()`.
- A tooltip: `tip(..)` is a hint in words, `help_tip(..)` (with `tooltip_show_delay(Duration::ZERO)`) a help mark's card. One of a thing in the game goes through `kept::wrap`, or says `beside_the_mouse(ms)` as it is made. When it shows and where is never the window's own to say: `vendor/gpui/src/tips.rs`.
- **Scroll bars.** Nothing draws its own. `look::panel` and `look::check` put the game's carved bar on all that scrolls in them; other windows wrap what they draw in `look::barred`, a menu in `look::dented` (`widgets::on_sheet` does it).
- A slider is `parts::slider`, a dropdown `parts::choose`, a window's close coin `bits::close_coin`: today's look is in them. What marks a place on a slider keeps `slider::HANDLE / 2.` from both ends, as the handle's middle does.
- **Letters** (`theme.rs`, `Type`). Words in a window are `body(size)` at every size. What today's page marks `w-num` is `num(size)`, or `digits()` where the size is its parent's: numbers, times, prices, a window's foot and the line that sums a list up, key caps, what is typed. Codes are `mono(size)`. Small capitals are `label(size)`. The price check stays in `num` throughout, as today's does.
