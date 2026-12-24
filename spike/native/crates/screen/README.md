# woke-screen

What the app reads off the game's screen, for both games: what today's vision
worker, `map-scan.ts`, `tree-overlay.ts`, `atlas-shot.ts` and `unid-art.ts` do.

    let screen = Screen::new(game, emit, "…/data/ocr/poe.traineddata", Some(icons));
    screen.answer(op, &args)   // None: not one of its ops

- `game`: the `Game` trait: the window's place, whether it's in front, a
  picture of part of it, the mouse. Blue first, 4 bytes a pixel.
- `emit`: gets `MAIN->CLIENT::woke-event` with `{topic, data}`, as the page does today.
- `icons`: fetches an icon by its address. It must take `web.poecdn.com` and
  the app's own local pictures; leave it out and unidentified items get no ranking.
- While `screen.listening()`, pass clicks, moves and keys to `screen.input(…)`.
- `keep_unid_art` when an item is copied, `forget_unid_art` when it's gone.
- Call it from any thread; it may block. Made, it does nothing: a scan is a
  thread from its start to its stop, the reader loads at the first line (about
  10 ms) and goes ten minutes after the last. Dropped, everything has stopped.
- Changing the game: drop it and make a new one.

| Window | Ops |
| --- | --- |
| Essence scan (PoE 1) | `ocr-check` `essence-scan-start` `-stop` `-reread` `-status` `-auto-start` `-auto-stop` `-once` |
| Expedition Solver (PoE 2) | `ocr-check` `runeshape-scan-start` `-stop` `-reread` `-status` `-auto-start` `-auto-stop` `-cursor` `-tooltip` `-area` |
| Sessions, death recap (PoE 1) | `area-mods-read` |
| Unidentified uniques (both) | `unid-art-guess`: puts the likeliest first, always gives them all back |
| Tree and atlas overlays (both) | `tree-overlay-points` `-fit` `-stop` `-tip`, `atlas-overlay-points` `-fit` `-stop` |
| Atlas from a picture | `atlas-shot-points` `atlas-shot-read` |

Tests: `goldens/screen/README.md`. `vendor/README.md` says where the text
reader comes from. It's C++, so a build needs a C++ compiler; a type check
for another system goes without one: `WOKE_NO_READER=1 cargo check`.

On Windows, in Git Bash, from `spike/native`, with PoE closed:

    source env.sh
    cargo test --release -p woke-screen
    cargo test --release -p woke-screen --test today how_fast -- --ignored --nocapture
    cargo test --release -p woke-screen --test capture -- --ignored --nocapture

The last one times grabbing the screen, as today's app grabs it. It saves nothing.
