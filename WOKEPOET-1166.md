---
id: WOKEPOET-1166
title: Temple planner for the native app (PoE 2)
status: Backlog
priority: None
effort: XL
assignee: unassigned
tags: []
createdBy: Claude (connector)
updatedBy: Claude (connector)
type: feature
history:
  - type: activity
    user: Claude (connector)
    date: '2026-12-24T07:03:50.397Z'
    comment: Created ticket.
---
> Filed by Claude through the connector. The user did not write this text.

**Native app only.** Guy, 24 Dec 2026: "should only be done in the native port. file all this into ticket with plans and info." Don't build it in today's app. Belongs with WOKEPOET-1150 (native) and WOKEPOET-661 (PoE 2); needs screen reading from WOKEPOET-1159. It waits on the go or stop call for native.

**PoE 2 only.** PoE 1's Temple of Atzoatl is a different system, so PoE 1 shows nothing (WOKEPOET-193 is the PoE 1 one).

## What it does
Open the Temple Console, press the read key (Alt + Q today). The app shows which card goes on which tile, in what order, and which medallion to use where.

## Guy's picks
Pick page with mockups: https://claude.ai/artifact/G8oUvNm3ic3Xr7kbWPq293
1. **Solver: write our own** (not reuse the site's code).
2. **Where: both.** Numbered marks on the game, plus a window with the full list and a way to fix misreads.
3. **First version: Full Temple, Smithies and Atziri Rush**, including the Architect's reward cards. Not in it: reroll tracking, run history, farming profit.

## Rule for writing our own
The site Guy linked is https://honorcodes.github.io/a-temple-solver/ (code: https://github.com/HonorCodes/a-temple-solver, commit 02f56f1a looked at, licence MPL 2.0). Don't copy or translate its code: a translation still falls under its licence. Build from the game facts below. Comparing answers against the public site is fine.

## Plan
1. **Rules and data**: rooms, tiers, links, bonuses. Check the open rules below in game first.
2. **Solver**: board + hand + medallions in, ordered steps out. Score by strategy. Target under 50 ms for a normal turn (the site takes 5 to 50 ms).
3. **Screen reading**: find the board, read 81 tiles, tiers, Path exits, cards, medallions. Then the Architect's console with reward cards.
4. **Marks on the game**: same number on card and tile, "Leave" on cards not worth placing, "?" on tiles it can't read. Gone when the console closes.
5. **Window**: board with A to I and 1 to 9, step list, bonus changes, strategy switch, click a tile to correct it.
6. **Last board memory**: see "Former rooms" below.
7. Feed it into Ctrl+Space, add tooltips and a What's new line.

## Game facts
**Board:** 9 by 9, columns A to I, rows 1 to 9. Entrance E9. Atziri's door is reached from E1. Up to 6 medallion slots. A run costs 6 Energised Crystals.

**Bonuses by tier I / II / III / IV** (match our PoE 2 data and https://poe2db.tw/us/Atziris_Temple):
| Room | Bonus % |
|---|---|
| Garrison | monster packs 8/12/16/20; normal monster effect -/10/15/18 |
| Commander | rare monster effect 10/25/35/40 |
| Armoury | humanoid effect 10/25/35/40 |
| Smithy | chest rarity 15/30/45/50 |
| Spymaster | boosts other rooms 8/15/22/25 |
| Legion Barracks | rare monsters -/25/35/40 |
| Synthflesh Lab | experience 10/20/30/35 |
| Transcendent Barracks | magic monsters -/25/35/40 |
| Flesh Surgeon | unique monster effect 10/20/30/35 |
| Golem Works | boosts other rooms 8/15/22/25 |
| Alchemy Lab | item rarity 10/25/35/40; gold -/-/50/60 (gold not checked) |
| Thaumaturge | boosts other rooms 8/15/22/25 |
| Corruption Chamber | extra rare modifier chance 10/25/35/40 |
| Sacrificial Chamber | rare chests 15/30/45/50 |
| Generator | construct effect 10/25/35/40 |
| Treasure Vault | item rarity 25, one tier (not checked) |

**Tiers:** adjacency reaches tier III. Tier IV needs the Temple Atlas passive and an upgrade medallion.
**Conversions:** Garrison beside Spymaster becomes Legion Barracks; beside Synthflesh Lab becomes Transcendent Barracks. Both start at tier II.
**Upgraded by a neighbour:** Garrison by Commander, Armoury. Commander by Garrisons, Transcendent Barracks. Armoury by Smithy, Alchemy Lab. Smithy by Golem Works. Legion by Armoury. Synthflesh Lab by Flesh Surgeon. Alchemy Lab by Thaumaturge. Corruption Chamber and Generator by Thaumaturge, Sacrificial Chamber. Flesh Surgeon matches the Synthflesh Lab's tier, Thaumaturge the Sacrificial Chamber's.
**Power:** Generators power Smithies, Golem Works, Synthflesh Labs and Transcendent Barracks through connected Paths.
**Losing rooms:** each run removes some. Boss kills remove more. Reward rooms go once reachable.
**Former rooms:** a lost room can leave a Path that looks like any other but can't take new Path cards. One screenshot can't show this, so the app must remember the last board.
**Royal Access and E1:** the site advises connecting both before running, or the chamber can be lost.

## Check in game before relying on it
Only the site says these:
- Which rooms may sit next to each other, and the limit on alternating chains (the 4th room in a Garrison/Armoury or Smithy/Golem Works chain).
- Boost targets: Golem Works (Garrison, Commander, Armoury, Smithy, Legion), Spymaster (Generator, Synthflesh Lab, Surgeon, Transcendent, Alchemy), Thaumaturge (Corruption, Vault, Sacrificial).
- Three highest of a room type count in full, further copies less.
- 15% chance to keep a restricted room with Royal Prerogative.
- Generator reach of 3/4/5 tiles by tier (a trade guide agrees).

Nobody knows: how many rooms a run removes and the odds, where the Architect moves, which cards come next. The planner must not pretend to know.

## Screen reading: unproven
No real console screenshot exists yet. The site's reader, tried on a board drawn from game icons, found the board at 1080p, 1440p and 4K, both medallions and most cards, but was sure of only 11 of 81 tiles and got some wrong. It took 0.9 s at 1080p and 2.3 s at 4K, too slow for us. The drawing may be to blame.

Screenshots needed from Guy (full screen, uncropped):
1. Console open with rooms, cards and medallions, mouse off the board. **Enough to start.**
2. Same after placing the cards.
3. Next visit, after a run removed rooms.
4. Mouse on a room, tooltip covering part of the board.
5. The Architect's console with reward cards (needed for Atziri Rush).

## Test turn
Hand: Garrison, straight Path, Armoury, Alchemy Lab, Spymaster, corner Path. Medallions: protect, upgrade. Board is the site's "Try example". Its Full Temple answer: Spymaster C6, Garrison B6, Armoury B5, Alchemy Lab B4, upgrade B4, protect B6, leave both Paths. Item rarity 25% to 52%, monster packs 33% to 25%.

## Done when
- Real screenshots at 1080p, 1440p and 4K read correctly, and unsure tiles show "?" instead of a guess.
- All three strategies give legal placements in the real game.
- Marks line up with the console and leave with it; the window can fix any tile.
- PoE 1 is unchanged, and speed and memory stay inside the native limits.
- Guy has seen the Delivered page.
