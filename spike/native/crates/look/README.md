# See one window of the native app while you work on it

One command, the same on Windows and Linux, from `spike/native`:

```
node tools/preview.mjs map poe1                          opens it and stays: save a file, and the change shows
node tools/preview.mjs price poe1 unique-kaoms-heart     another item: a file of testing/fixtures/items (poe2 for PoE 2)
node tools/preview.mjs do click save key escape          works the open window
node tools/preview.mjs shot out.png                      its picture now
node tools/preview.mjs stop

node tools/preview.mjs pictures out map map-mods         a picture of each, in both games, then it ends
node tools/preview.mjs pictures out settings -- click 300,200     the same, after pressing something
```

It says in one line what is missing and how to get it. Start it in the background and go on working.

| View | What it is |
|---|---|
| `price` | The price check of an item |
| `map` | The same of a map or waystone: the map box |
| `last-searches` | The toolbar's icon of your last searches, and the price check that grows out of it: click a line. `WOKE_SLOW_MOVES=20` before the command shows it on its way |
| `filter`, `card` | The loot filter's window, and its card (Alt + F) |
| `dock`, `notes` | The dock, and the notes over the game. In place of an item the dock takes `flat`, `welcome` and `names` (`dock poe2 flat+welcome`) |
| `outline` | The gold outline a price check draws on the item: a click draws it again. `WOKE_SLOW_MOVES=20` shows it on its way |
| `map-mods`, `settings`, `market`, `boss-runs`, `net-worth`, `trades` | That tool's window |

Prices are the saved ones the checks use and nothing is fetched. Settings and filters are the preview's own, never the real ones.

## How an edit gets to the window

It watches `crates`, builds only what this view uses, and opens the new window over the old one: same place, same size, and what you clicked, typed and scrolled is done again in it. Until the new one is there the old one stays. Code that doesn't compile leaves the last good window open, with the error in it.

- What you clicked is found again by its name, also when your edit moved it. If your edit took it out, that click is left out. `stop` and open it anew to start over.
- On Windows the window is on your screen. On Linux it's on a screen nobody sees: look at it with `shot`, or from your own PC with `see`.
- It doesn't use dx's hot patching. dx 0.7.10 links for Microsoft's compiler only on Windows, where this project uses llvm-mingw, and on Linux it stops at the loops between our crates.

## The window on another machine, in your own browser

On the PC you look from, with the preview open over there:

```
node tools/preview.mjs see
```

It takes the preview opened last in the devbox's workspaces; name a folder there for another one (`see ~/work/native-lane-1`). It prints an address. The page shows a new picture after every change; clicks and scrolls go back to the window. All of it runs over ssh: nothing is opened on the other machine, and only this PC can open the address. It uses `cache/dbx.sh` in a folder above the repository, or the script that `WOKE_DEVBOX` names: one that runs its argument there. For a phone, send the picture of `shot` into the chat.

## Good to know

- `LOOK_SET="woke.textScale=150 woke.uiSize=160 woke.density=compact"` before the command draws it in another look (Settings › Look; the names are in `crates/ui/src/look.rs`).
- Item art comes from `testing/fixtures/icons`. An item without a picture there has none here either.
- On Linux it needs `Xvfb`, `xdotool`, Mesa's Vulkan driver and Python with Pillow: installed, or in a folder `rust` with an `env.sh` somewhere above the repository, or where `LOOK_TOOLS` says. `SCALE=1` for pictures at the real size.
- On Windows it finds Rust and llvm-mingw in a folder `tools` above the repository, or on the PATH. Pictures there come at the screen's own scale, and no window shows on the screen for them.
- A new view: a line in `view` (`src/main.rs`), its part in `Cargo.toml`, and its name in `VIEWS` (`tools/preview.mjs`). A tool's window takes one function in `src/tools.rs`.
