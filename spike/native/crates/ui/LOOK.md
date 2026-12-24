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
| Row density | `look::row_height()` |
| Dock colours | `look::frame(zoom, view)`: the dock's colours are changed for the player's as it's drawn |
| Darken the game | `look::backdrop` |

Loot filter labels are the game's: `as_in_game` keeps "Text size" off them.

## Still to change in crates/panel and crates/dock

Without these a line of text can be cut at a big "Text size", and "Row density"
does nothing in the menus. Line heights grow by themselves. `use woke_ui::look;`

- `panel/src/header.rs`: the three `.h(px(24.))` of the item's name row: `look::tall(24.)`. Search and Search bulk: `.h(px(26.))`: `look::tall(26.)`.
- `panel/src/row.rs`: the min and max boxes `.h(px(24.))`: `look::tall(24.)`, their `.w(px(48.))`: `look::tall(48.)`; "fractured" `.h(px(20.))`: `look::tall(20.)`.
- `panel/src/add.rs`: `.h(px(24.))` of the box, `.h(px(28.))` of the bar: `look::tall`.
- `panel/src/list.rs`: `.h(px(22.))`, `.h(px(24.))`: `look::tall`. `filter_chip.rs`: the pill's `.h(px(18.))`: `look::tall(18.)`.
- `dock/src/menus.rs:15`: `Popup::Layout => LAYOUT * gpui::text_scale().max(1.)`,
  or "Reset toolbar position and size" is cut.
- Menu rows, `.h(px(28.))`: `look::row_height()` in `panel/src/menu.rs`, `panel/src/filter_chip.rs` ("Go to rule") and `dock/src/menus.rs`.

The art of the other game (`woke.uiArt`, `woke.uiArt.poe2`) isn't carried over:
the price check has its own picker, kept in `<game>/look`, and the dock always
wears its game's.
