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

## The overlay stays for screenshots (`snip`)

Win + Shift + S and Print Screen. `tests/snip.rs` plays 1,500 made-up runs of
presses, programs in front and hides against today's `snip-hold.ts`: hidden at
the same moments.

Connected in `app/src/platform.rs`: `snip_key` hears the keys, `on_foreground`
the program that comes to the front, `snip_tick` runs at the time the hold names.
Closing a quick check waits for the same answer. Between the keys and the tool,
today's app looks every 120 ms; here Windows says when another program comes to
the front, so nothing polls.
