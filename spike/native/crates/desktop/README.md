# What the app asks of Windows around the game

Nothing here has run on Windows yet: the rules are tested on Linux, and the
calls to Windows only compile for it. Both games.

Start with Windows is in `crates/install` (`win::place::start_with_windows`).

## Restart as admin (`admin`)

For a game that runs as administrator. `tests/admin.rs` plays 1,500 made-up
players against today's `run-as-admin.ts`: the same questions, notes, saves,
starts and ends. Two things differ on purpose: the rights come from Windows
itself, not from `whoami`, and the elevated copy starts without PowerShell.

Connected in `app/src/admin.rs`: asked on a thread of its own as the game comes
up, and at the start (`at_start`, before anything else of the app runs). The
icon's menu has "Restart as admin" while the game is out of reach, and "Always
start as admin" while that or the switch is on (`app/src/tray.rs`).

The new copy waits 5 s for this one (`again::wait_for_last`); today's waits 20.
Quitting may take 2.5 s for the pages' last changes, so 5 is enough but tight.
An installed copy goes through the installer's starter instead, with `--woke-after`,
which waits 20 s for the old one.

## The overlay stays for screenshots (`snip`)

Win + Shift + S and Print Screen. `tests/snip.rs` plays 1,500 made-up runs of
presses, programs in front and hides against today's `snip-hold.ts`: hidden at
the same moments.

Connected in `app/src/platform.rs`: `snip_key` hears the keys, `on_foreground`
the program that comes to the front, `snip_tick` runs at the time the hold names.
Closing a quick check waits for the same answer. Between the keys and the tool,
today's app looks every 120 ms; here Windows says when another program comes to
the front, so nothing polls.

## What "Log keys" may name (`typing`)

What a player types is never readable in the log, on the screen or in a file: a
key that types is "a key down" and "a key up". It's named with Ctrl or Alt held,
and as one of the player's own hotkeys, exactly. AltGr (Ctrl + Alt, or the right
Alt) is typing too, and so are Alt and the number pad. If a modifier was missed,
nothing that types is named. Connected in `app/src/platform.rs` (`key_for_log`),
where the line is made. Notes the app shows may quote a chat line, so the log
only says that there was one.

## A window that hangs (`answers`)

The overlay's thread may be stuck, and so may another program. The player's keys and clicks go to the game
all the same. The rules are here, with a made-up PC in the tests; `app/platform` does what they say.

- **The front.** A key that opens something asks the overlay's thread first. Only its answer brings the
  overlay to the front, lets it take the mouse and switches the game's hotkeys off. After 0.7 s it is too
  late: the key is dropped with a line in the log, and a note once the overlay is back. What the overlay's
  thread asks for itself carries how often it had heard of the game getting everything back (`times`): what
  it began before the last time comes to nothing.
- **Stuck while it is open.** It is asked every 220 ms while it has the keyboard or the mouse, and at no
  other time. No answer for 1 s, and four looks long: the game gets everything back, as by the rescue key.
  The longest step that was measured, a tool's first showing, is 0.5 s.
- **The clicks.** A window that hangs keeps them, whatever another thread asks of it. So it is taken off the
  screen by Windows' own drawing (cloaked) until it answers, and its places on the dock are the game's.
- **What was copied.** Windows waits for a program that only promised its text. It is asked for 50 ms at most
  before the clipboard is opened to read. One that answers then and hangs in the very moment of the reading
  still holds the clipboard open here: Windows has no way to ask with a time limit. One that is silent for 0.25 s is given up: what it had can't be put
  back, and a chat key types.

## To try on Windows: Settings as a whole

Set `WOKE_TEST_HOME` too, to a made-up user's folder with `Documents` and
`AppData/Roaming` in it (`crates/home/README.md`): `WOKE_NATIVE_KEPT` moves only
what this app keeps, and an empty one takes over today's app's settings by itself.
With the variable that is `AppData/Roaming/woke-poe-trade` of the made-up home.

With a settings folder of its own (`WOKE_NATIVE_KEPT`), in both games. On Linux
all of it was compared with today's app or played with today's page; these need
Windows.

1. Empty folder: the setup window opens by itself. Go through it; the app then
   uses that game, league and tools. With the other game running it starts again.
2. A copy of a today's-app folder beside it: setup offers it, and the copy is
   unchanged after (compare dates and sizes).
3. Game as administrator, app not: it asks, the Windows question comes once, the
   app comes back elevated. Say no: it doesn't ask again and again. Icon menu:
   "Restart as admin", then "Always start as admin" and start by hand. Both as a
   loose exe and installed.
4. A price check pinned open, then Win + Shift + S and Print Screen: it stays in
   the picture. Then switch to another program: it hides.
5. Settings, Performance: times are listed after a few price checks.
6. Settings, Game & league: refresh the list, pick another league, type a private
   one. The next price check says that league.
7. Settings, Price check: a line on Always tick and one on Never tick show in the
   next check.
8. "Prices in": pick Divines in Settings, the open check follows; pick it back in
   the check, Settings follows.
9. Settings, Look: opacity, Compact, text and UI size change an open check at once.
10. Start again: all of it is kept, and the other game kept its own league and unit.
