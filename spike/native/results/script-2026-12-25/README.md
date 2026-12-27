# Two full runs of the test script on Windows, 25 December 2026

Text only. Made-up settings and folders, made-up games, no login.

- `first`: 00:34 to 00:47, on e0076c16f with the test guard (b470778ac). 30 pass, 12 fail, 4 unproven.
- `second`: 01:09 to 01:21, on c33845f13 with 33738880a, aad765c95 and a6547f2ea. 44 pass, 2 fail, 4 unproven.

Of the two failures in `second`, `runes-marks` (PoE 2) is the script's own: the dock's icon and light
change, the marks don't. `tool-sounds` (PoE 1) passed 3 times out of 3 when it was run again.
The player's real folders were the same before and after both runs.
