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
| `filter`, `card` | The loot filter's window, and its card (Alt + F) |
| `dock`, `notes` | The dock, and the notes over the game. In place of an item the dock takes `flat`, `welcome` and `names` (`dock poe2 flat+welcome`) |
| `map-mods`, `settings`, `market`, `boss-runs`, `net-worth` | That tool's window |

Prices are the saved ones the checks use and nothing is fetched. Settings and filters are the preview's own, never the real ones.

## How an edit gets to the window

- **Windows**: it watches `crates`, builds only what this view uses, and opens the new window over the old one: same place, same size, and what you clicked, typed and scrolled is done again in it. Until the new one is there the old one stays. Code that doesn't compile leaves the last good window open, with the error in it.
  - What you clicked is found again by its name, also when your edit moved it. If your edit took it out, that click is left out. `stop` and open it anew to start over.
  - It doesn't use dx: dx 0.7.10 links for Microsoft's compiler only, and this project builds with llvm-mingw.
- **Linux**: gpui's hot-reload with dx puts the new code in the running window, on a screen nobody sees (`look.sh`, which this command calls).
- On Windows `do` takes a name or a word in the window, or a place (`200,100`). On Linux it takes a place.

## Good to know

- `LOOK_SET="woke.textScale=150 woke.uiSize=160 woke.density=compact"` before the command draws it in another look (Settings › Look; the names are in `crates/ui/src/look.rs`).
- Item art comes from `testing/fixtures/icons`. An item without a picture there has none here either.
- Built with this crate only. The app never has `hot-reload`.
- On Linux it needs `Xvfb`, `xdotool`, `dx` 0.7.10, Mesa's Vulkan driver and Python with Pillow: installed, or in a folder `rust` with an `env.sh` somewhere above the repository, or where `LOOK_TOOLS` says. `SCALE=1` for pictures at the real size.
- On Windows it finds Rust and llvm-mingw in a folder `tools` above the repository, or on the PATH. Pictures there come at the screen's own scale, and no window shows on the screen for them.
- A new view: a line in `view` (`src/main.rs`), its part in `Cargo.toml`, and its name in `VIEWS` (`tools/preview.mjs`). A tool's window takes one function in `src/tools.rs`.
