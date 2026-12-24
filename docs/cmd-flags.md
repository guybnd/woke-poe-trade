---
title: Command-line options
---

# Command-line options


- `--no-overlay`
Disables the creation of the Overlay Window completely.
Can be useful for Linux users using APT in the browser. The page opens in the
browser by itself; the tray icon's **Open in Browser** opens it again.

- `--listen=[host][:port]`
Changes the listening address for the built-in server.
Can be useful for people with buggy VPN clients that won't let connect to a local address.
Use `--listen=0.0.0.0` in that case.
By default, the server uses port 8585; you can change that as well.
Only this PC's own addresses are accepted. To let another device in, right-click
the app's icon by the clock, pick **Copy a browser link for another device**, and
open the link there within 10 minutes. It keeps working after a restart. The page
then shows your settings and can search, trade and chat as you, but can't start
programs or read files on this PC. To shut such devices out, quit the app and
delete `browser-tab.key` in `%APPDATA%\woke-poe-trade`.

- `--no-updates` Disables automatic downloading of updates and, consequently,
their installation.

Since this tool is built on top of Electron/Chromium,
it also inherits all [their command-line options](https://www.electronjs.org/docs/latest/api/command-line-switches).
