# Settings › Look on the native windows

Today's page keeps the settings and stays the only place to change them. Its
shim tells the app every value at its start and on each change (`Said::Look`);
the app keeps the last ones in `looks.json` and calls `look::set`. Every open
window is drawn anew.

| Setting | Native |
|---|---|
| UI size, Panel size, Price check window size | `look::window(zoom, view)`: the view is drawn that many times as big and never knows |
| Text size | every text, by the drawing library. Boxes with a height of their own use `look::tall(24.)` |
| Panel opacity, solid under the mouse | the grounds named in `SURFACES`. The stone art stays, as today |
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
