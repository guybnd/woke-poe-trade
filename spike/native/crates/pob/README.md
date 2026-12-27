# woke-pob

Path of Building's builds for both games: what today's main process does for
the pages, ported from `main/src/woke/pob-*.ts`.

    let pob = Pob::new(poe2, Arc::new(launch::Windows), Some(http));
    pob.answer(op, &args)   // None: not one of its ops

- Call it from any thread; it may block (files, a download of up to 15 s).
- It sends no events. Nothing runs between calls, so there is nothing to stop.
  A download that is cut short leaves its thread to end by itself.
- Changing the game: drop it and make a new one.
- `http` must take the sites in `woke_pob::HOSTS`. `woke_net`'s `WinHttp` only
  takes its own list today, so those need adding there or build links fail.

| Window | Ops |
| --- | --- |
| Builds | `pob-list` `pob-read` `pob-open` `pob-show` `pob-import` `pob-rename` `pob-move` `pob-move-folder` `pob-duplicate` `pob-delete` `pob-restore` |
| Builds, passive tree, my character (one shared module) | `pob-live-save`, `pob-read`, `pob-list` |
| A build's tree (PoE 1's timeless jewels) | `pob-timeless` |

Two answers differ from today's on purpose: `pob-open` says so when PoB
couldn't be started, and `pob-timeless` takes a PoB path in quotes.

Tests: `goldens/pob/README.md`.
