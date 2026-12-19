---
id: WOKEPOET-1082
title: 'Craft (PoE 2): show alloys and their mods'
status: In Progress
priority: Medium
effort: S
assignee: unassigned
tags:
  - craft
  - poe2
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-19T09:09:22.717Z'
    comment: Created ticket.
    id: a-2026-12-19t09-09-22-717z
  - type: activity
    user: Agent
    date: '2026-12-19T09:17:05.337Z'
    comment: Updated implementation link.
    id: a-2026-12-19t09-17-05-337z
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1718'
---
> **TL;DR:** Craft left PoE 2's 13 alloys out (the mod table build kept only "Essence" rows from the game's essence table). Add them: a row under the essence grid, "Alloy" mod rows, held alloys swap a random mod on a Rare item.

Guy asked 2026-12-19 ("do we not show alloy mods?"), screenshot of Cyclonic Alloy's boots mod missing.

- Build: `alloy` list per kind beside `essence` (build-poe2-mod-tiers.mjs).
- Craft: pool reads it, grid row, Alloy chip, engine swap on Rare.
- Ctrl+Space: "<slot> alloy mods" chip.
