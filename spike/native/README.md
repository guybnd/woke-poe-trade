# Native spike

Throwaway: the price check and the loot filter as a native Windows app in Rust, to compare with today's app. Never merges to master, never ships.

**Start with [STATUS.md](STATUS.md).** What the other tools need: [WINDOWS.md](WINDOWS.md).

- `source env.sh` in Git Bash first. The toolchain sits in `C:\GitHub\woke\tools`; no admin, no Windows SDK.
- `crates/core`: game data, item reader, price check filters, trade requests. No drawing, no Windows calls.
- `crates/loot`: loot filter logic: prices, weights, steps, the filter file text. No drawing.
- `crates/app`: the program: windows, hotkeys, screens (gpui).
- `goldens/`: scripts that run today's TypeScript and save its answers, which the Rust tests compare with.
- `FEATURES-*.md`: what each feature does today; ticked when the native one does it.
- All builds share one target folder, so only one runs at a time.
- The app keeps its own data folder and never touches today's app's settings or PoE's filter folder.

## The built-in trade window

`crates/web` opens pages in WebView2, the browser engine Windows already has, only when asked. Measured on GitHub's Windows machine, with `crates/web/examples/open.rs`:

| | llvm-mingw build | MSVC build |
|---|---|---|
| First window open | 1281 ms | 5361 ms (it ran first, on a fresh machine: 5045 ms was the engine's start) |
| Second window open | 417 ms | 410 ms |
| While open | 6 processes, 86–87 MB private (253–256 MB with shared pages counted in each) | the same |
| Left in our own process | 1.5 MB, once | the same |
| All of it gone after closing | 274–376 ms, nothing killed by force | the same |

- A program not built with MSVC needs `WebView2Loader.dll` beside it: `tools/webview2-loader.sh <program folder>` puts it there. Packaging must call it.
- `settings.json` in the app's own folder has `builtinBrowser` and `stashReader`, both off until set. `app/src/web.rs` is its only reader.

Only written, never run:

- Every trade and poe.ninja call now goes through our own cookies and redirects over WinHTTP: try one normal search first.
- A real sign-in, the account check after it, and a real travel to a hideout.
- `app/src/web.rs` and `Cmd::Friend` over a game: focus, what is on top, hiding and coming back, the listings asked for again after a sign-in.
