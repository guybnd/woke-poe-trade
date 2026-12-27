# The built-in trade window, as measured in December 2026

`crates/web` opens pages in WebView2, the browser engine Windows already has, only when asked. Measured on GitHub's Windows machine, with `crates/web/examples/open.rs`:

| | llvm-mingw build | MSVC build |
|---|---|---|
| First window open | 1281 ms | 5361 ms (it ran first, on a fresh machine: 5045 ms was the engine's start) |
| Second window open | 417 ms | 410 ms |
| While open | 6 processes, 86–87 MB private (253–256 MB with shared pages counted in each) | the same |
| Left in our own process | 1.5 MB, once | the same |
| All of it gone after closing | 274–376 ms, nothing killed by force | the same |

- A program not built with MSVC carries `WebView2Loader.dll` in itself (`crates/web/build.rs`): nothing to copy beside it.
- Settings are in `apt-data/config.json` in the app's own folder, copied from today's app at the first start. `app/src/host.rs` is their one owner; `builtinBrowser` and `stashReader` come from there.
- What breaks leaves a report in `crash-reports` there. A panic costs the part it was in (`vendor/README.md`); after a crash a second process starts the app again (`app/src/faults.rs`), unless it was started with a flag.

Only written, never run:

- Every trade and poe.ninja call now goes through our own cookies and redirects over WinHTTP: try one normal search first.
- A real sign-in, the account check after it, and a real travel to a hideout.
- `app/src/web.rs` and `Cmd::Friend` over a game: focus, what is on top, hiding and coming back, the listings asked for again after a sign-in.
