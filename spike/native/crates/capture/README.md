# woke-capture: a picture of part of the game's window

```rust
let mut grab = Grab::new(hwnd);               // holds nothing yet
let p = grab.shot(Rect { x, y, w, h })?;      // counted from the window's inside
grab.rest();                                  // gives everything back
```

For `woke-screen`: `Game::shot` calls `shot` on a `Grab` behind a mutex,
`Game::rest` calls its `rest`. The scans call `rest` when the last one stops and
after a one-off read, so nothing is open while nothing is read. The program must
be per-monitor DPI aware (v2), as today's app is, or Windows gives other sizes.

It only uses Windows' documented capture functions and never touches the game's
process. It tries these in order, the next when one fails or gives a picture of
one colour. A way that failed is left alone until `rest`.

| | `Window` | `Desktop` | `Gdi` (today's app's) |
|---|---|---|---|
| What | Windows Graphics Capture of the window | Desktop duplication (DXGI) | BitBlt from the screen |
| Our overlay | Never in it: only the game's window is captured | In it | In it |
| Border | Windows draws a yellow one unless told not to. That needs Windows 11 (build 20348) and Windows' leave; without either this way isn't used | None | None |
| HDR screen | Asked for in plain 8 bit colours | Windows turns it into them | Whatever Windows gives |
| Scaling | Real pixels | Real pixels | Real pixels |
| Several screens | Follows the window | One screen: opened again when the window moves to another. A window across two fails | All |
| Turned screen | Works | Not used | Works |
| Exclusive fullscreen | Unknown | Unknown | Often black: today's app can't either |
| Lost graphics device, changed mode, resized window | Opened again, once, then the next way | The same | Nothing to lose |

"Overlay in it": reads stay right as today, by not drawing over what is read.
Windows can hide our overlay from every capture (`WDA_EXCLUDEFROMCAPTURE`), but
that hides it from players' own streams and screenshots too, so it isn't used.

## Checking it

`cargo test --release -p woke-capture --test ways -- --ignored --nocapture`

Opens its own window with a picture it knows, a pink one over it, on every
screen, borderless and in a frame. It fails on one wrong pixel, on pink in
`Window`'s picture, and on a border. It also prints times, memory and load.
`WOKE_TITLE=<exact title>` times a real window instead and saves no picture. With
`WOKE_ONLY=Gdi` (or `Window`, `Desktop`) too, it only looks that one way every
400 ms for 30 s, as a scan does, so a player can feel it.

## In the real game: the fast ways stay off

Tried in PoE 2 on Guy's PC on 31 December 2026 (Windows 11, 2560x1440,
borderless, DirectX 12, HDR off). The app uses `Gdi` alone. Don't switch the
others on without solving what is below.

| Whole window | `Window` | `Desktop` | `Gdi` |
|---|---|---|---|
| Set up and grab | 355 ms | 246 ms | 34 ms |
| Kept open | 12 ms | 5 ms | 33 ms |
| Average colour (blue, green, red) | 44, 50, 53 | 77, 86, 89 | 49, 54, 56 |
| CPU, a look every 400 ms | 1.9% of a core | 2.7% | 3.9% |

- `Window`: the game stuttered. The spikes on its frame graph fit the times the
  check set this way up again and again, with calm while it stayed open. That is
  matched by time, not measured. The app sets it up anew for every single read.
- `Desktop`: its picture is much brighter than the game, which could break the
  reads. Why isn't known. Setting it up is slow too.
- `Gdi`: smooth, by itself for 30 s at a scan's pace. No picture failed.

Not tried: PoE 1, the app's own reads by the fast ways, exclusive fullscreen, HDR.
