---
id: WOKEPOET-1005
title: >-
  PoE 2 loot filter: fold crafted-only items (Legacy runes,
  Runeforged/Runemastered uniques), keep them out of price moves
status: In Progress
priority: Medium
effort: M
assignee: unassigned
tags:
  - loot-filter
  - poe2
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-15T06:50:07.952Z'
    comment: Created ticket.
    id: a-2026-12-15t06-50-07-952z
  - type: activity
    user: Agent
    date: '2026-12-15T06:56:06.426Z'
    comment: >-
      PR https://github.com/guybnd/woke-poe-trade/pull/1580 is open, branch
      crafted-only-folds. Local tests pass: crafted-only 7/7, loot-filter-port
      36/36, price-review/step-hold/section-icons 53. CI is running the full
      suites and the fake-game specs (PoE is open).
    id: a-2026-12-15t06-56-06-426z
---
> **TL;DR:** PoE 2 lists 63 "Legacy of …" runes and 273 Runeforged/Runemastered unique bases as rows of their own, and none of them can drop. Fold each set into a crafted group that starts closed and keep them out of the Prices tab's price moves.

Guy 2026-12-15: the Augments list is spammy with Legacy runes (made at Expedition from a unique's fragment), and Runeforged uniques usually don't drop, so their prices don't matter much.

- Legacy runes: icon `Expedition2/GameWarpRuneUniqueFragment`, 63 names.
- Runeforged/Runemastered bases: you get them by Runeforging a unique you already own (uses Verisium). poe.ninja prices them on their own lines.
- PoE 1: no change.
