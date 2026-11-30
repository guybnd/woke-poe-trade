---
id: WOKEPOET-769
title: 'Loot item rows: column headers, bar, Look sample, step lines'
status: Require Input
priority: None
effort: None
assignee: unassigned
tags:
  - loot-filter
  - ui
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-11-30T02:59:03.471Z'
    comment: Created ticket.
    id: a-2026-11-30t02-59-03-471z
  - type: activity
    user: Agent
    date: '2026-11-30T03:08:47.564Z'
    comment: >-
      Guy's picks: A (icon headers, sticky), Y (bar pieces in label colours +
      step letter, but Hidden keeps the K hatched look), L1 (Look sample = item
      on Normal now), D1 (line + step chip + price). Waiting on "build".
    pin: true
    id: a-2026-11-30t03-08-47-564z
---
Loot tab item rows have no column headers (icon, on, name, price, stack bar + 1–N, pen). Guy also asked: sticky headers, Look sample that fits the section's Normal step (not Divine Orb), divider lines where the one-item step changes. All-red Orbs bar: correct when one item is already Tink (Mirror); unverified for cheap orbs, open.

Pick page: https://claude.ai/artifact/PontSTaGBUGN1qdDDQqvsZ (db picks/guy). Waiting on Guy's picks + "build".

Code: renderer/src/web/woke/loot-filter/CurrencyTab.vue (colHead line ~97, row grid .row, catLook sample uses catArt), stack-bar.ts.
