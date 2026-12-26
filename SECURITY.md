# Security

## Reporting a problem

Please report security problems privately through [GitHub's private vulnerability reporting](https://github.com/guybnd/woke-poe-trade/security/advisories/new), not in a public issue. Say what you found, how to reproduce it and which version you used. You should hear back within a few days.

Supported: the latest release. Older versions update themselves to it.

## What the app does on your PC

Woke PoE Trade is an overlay for Path of Exile 1 and 2, built on [Awakened PoE Trade](https://github.com/SnosMe/awakened-poe-trade). What it can reach, and why (the code is in [`spike/native/crates/` of v2.0.0](https://github.com/guybnd/woke-poe-trade/tree/v2.0.0/spike/native/crates)):

| What | Why | Where in the code |
| --- | --- | --- |
| Hotkeys registered with Windows; raw keyboard and mouse input; keyboard and mouse hooks | Your hotkeys; knowing when you last typed, and Ctrl + wheel, while the game or the overlay is in front (in other programs too only while **Record all key presses** is on); the mouse hook only while the row of icons, a price check or a scan is on screen, for clicks on them; the keyboard hook only while an item is copied or a scan runs | `app/src/platform.rs`, `app/src/sight.rs` |
| Simulated key presses | Ctrl+C to copy an item for a price check; pasting a stash search or chat command after you press a key or click. Never the mouse, never more than one in-game action per press | `app/src/platform.rs` |
| Clipboard | Reading the copied item; it can put your clipboard back afterwards (a setting) | `app/src/platform/clipboard.rs` |
| Screenshots of the game window | Reading essences, runes, item names and the passive tree, processed locally (Tesseract) | `capture/`, `screen/` |
| `Client.txt` (read only) | Zones, trade whispers, deaths for the run timer, trades and farming | `background/src/log/` |
| Folders you choose | Reading PoB builds and loot filters; writing only a loot filter you edit or a build you import | `pob/`, `loot/src/files.rs` |
| Local server on 127.0.0.1:8585, only when you ask for it | Off until you pick **Open in Browser** at the icon by the clock, and gone a minute after the last tab closed. Only that tab is answered; other web pages and host names are refused. The start option `--listen` keeps it on and can let in other devices you give a link to | `tab/` |
| Your stash tabs, only once you sign in | The stash reader (Net worth; its switch is in Settings › Modules › Economy) sends nothing until you sign in to pathofexile.com, then reads your own stash tabs from pathofexile.com for the Net worth window. You sign in on the site's own page, in a window of the app; the login cookie is kept in `login.bin`, encrypted for your Windows user, is never shown, copied or put in a crash report, and is removed when you sign out or turn it off | `signin/`, `net-worth/` |

Nothing is sent to the developer: no telemetry, analytics or accounts. Crash reports are written to `%LOCALAPPDATA%\woke-poe-trade\crash-reports`; Report opens a pre-filled GitHub issue with your Windows user name removed, which you read and send yourself.

## Network

The app fetches from, or opens pages of, only the sites a tool you switched on needs: pathofexile.com, poe.ninja, poelab.com, wealthyexile.com, poewiki.net, poedb.tw, craftofexile.com, poe.how, pathofkalandra.com, pobb.in and pastebin.com (when you import a build), and GitHub (app updates, item data from this repository's `master`, NeverSink filters, GGG's atlas tree export).

Other sites' pages (signing in, the trade site, the lab) open in Edge's own engine, WebView2, which comes with Windows: the app puts no scripts in them, gives them no permissions and no popups, and lets them go to nothing but web pages (`web/src/window.rs`). The app's own requests go only to the sites listed in `net/src/http.rs`. Links leave the app only as http(s) addresses.

## Builds and updates

- Installers are built by [`.github/workflows/native-release.yml`](https://github.com/guybnd/woke-poe-trade/blob/v2.0.0/.github/workflows/native-release.yml) on GitHub's runners from the released commit, never on a developer's PC. Each release has a `SHA256SUMS.txt`, and a signed build provenance record you can check with `gh attestation verify <file> -R guybnd/woke-poe-trade`.
- Automatic updates come from this repository's GitHub releases. Which version is out is one file on the branch `native-feed`; every file is checked against its SHA-256 there before it is used. They can be turned off in Settings › Install & updates.
- The app is not code-signed yet, so Windows SmartScreen warns on first run.
- GitHub Actions are pinned to commit hashes and kept current by Dependabot.
