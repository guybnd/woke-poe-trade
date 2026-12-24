# woke-pages

What today's pages have for a main process in the native app: their files,
settings, saved data, web requests and calls. `Pages` answers what it can by
itself and hands the rest to the parts the app joins to it (`Pages::join`):
settings, builds, game log, screen reader.

- `shim.js` runs before the page's own scripts and stands in for its
  connection to main.
- `sites.rs` hears where a page wants another site shown (Trade searches,
  Regex library's poe.re tab, Lab layout); `windows.rs` shows it in WebView2.
  Windows only. `signed.rs`: pathofexile.com, shown by the browser with the login.
- The windows that open are listed in `crates/app/src/tools.rs` (`READY`).

Different from today's app on purpose:

- Reports say "native" where they said which Electron it was.
- Trade searches closed as a whole with a search open in it: today the hidden
  page stays as it was. Here it ends, to give its memory back, and opens again
  at the same address, so what was typed there but not searched is lost. With
  the overlay away or another window in front it stays, asleep. A live search
  runs on with the window closed, as today.
- Signing out ends a running live search and says so: its page goes with the
  login.
- The Lab picture is refused from an address with a port or a password in it.
- Updates: the page gets a link to the release. Nothing installs itself here.

- The new Escape rule isn't different: today's app takes Escape, Ctrl+W and
the overlay key before the page, and so does `shim.js`.

Checked by `cargo test -p woke-pages --lib`, and against today's code in
`goldens/pages`. `windows.rs` only has a type check here.
