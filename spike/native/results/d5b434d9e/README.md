# Laptop round on d5b434d9e (joined build d8673d187 plus the Windows fixes)

Windows 11 Home, 2560x1440 at 150 %. Stand-in game and test folders, by hand
through `press.exe`; no real game was open.

| Check | PoE 1 | PoE 2 |
| --- | --- | --- |
| F5 in the game sends /hideout | pass | pass |
| F5, Ctrl + R, Ctrl + F inside PoB builds do nothing | pass | pass |
| Copy, paste, undo in its filter box; right-click opens the tool's own menu | pass | pass |
| Ctrl + wheel over the tool does nothing | not tried | pass |
| Toolbar size changed natively, F5 in the tool, tool moved, overlay shut: both kept | pass | pass |
| The same with the page's process ended instead of F5 | pass | pass |
| Page's process ended: the same tool comes back (`../browser-ends/crash-*-b.txt`) | pass | pass |
| Browser ended: a new one starts, the next press opens the tool | pass | pass |
| Five page crashes in a row: three reloads, then a new browser | pass | pass |
| The left bar is saved as open | pass | pass |

Toolbar during play (PLAY-LATER.md), PoE 1 only; PoE 2 is not done:

- Pass: 1, 2 (Busy only, Invite not pressed), 4 (drag not repeated), 6, 10, 13.
- 5: Escape kept the typed price. Fixed in 23e64583a, then pass, with Enter too.
- 9: Show me passes for the loot filter line. For Net worth it opened nothing when
  the loot filter was open and Net worth had never been placed (3 of 3). Fixed in
  the commit that adds this file, then 3 of 3 pass. Dismiss all not tried.
- Not done: 3 on League mechanics and Boss runs, 7, 8, 11, 12, 14, 15, 16.
