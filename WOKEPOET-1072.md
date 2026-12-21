---
id: WOKEPOET-1072
title: 'Price check: Movement Speed row searches the mod itself, not the pseudo total'
status: Released
priority: None
effort: XS
assignee: unassigned
tags:
  - bug
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-19T04:46:37.580Z'
    comment: Created ticket.
    id: a-2026-12-19t04-46-37-580z
  - type: activity
    user: Agent
    date: '2026-12-19T05:08:16.006Z'
    comment: Updated implementation link.
    id: a-2026-12-19t05-08-16-006z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1711: the Movement Speed row searches the item's own mod
      (explicit/fractured), not the pseudo total, in PoE 1 and PoE 2. Saved
      Always/Never choices on the old pseudo row carry over. Vaal Orb MS enchant
      stays its own ticked row (existing corruption rule). Tests:
      movement-speed-mod.test.ts (4), stat-columns.test.ts; full CI green.
    date: '2026-12-19T05:08:20.183Z'
    completionComment: true
    id: c-2026-12-19t05-08-20-183z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-19T05:08:20.184Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-19T05:08:21.650Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.661Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1711'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR:** A 35% Movement Speed filter listed 30% boots, because the row searched the trade site's pseudo total (mod + rune/enchant/implicit). It now searches the mod itself, PoE 1 and PoE 2.

Reported by Guy 2026-12-19 (PoE 2 boots, 35% MS, results with 30% MS). Picked: search the mod itself.

Fix: drop the Movement Speed pseudo rule in `renderer/src/web/price-check/filters/pseudo/index.ts`. Test: `renderer/test/woke/movement-speed-mod.test.ts`. Branch `fix/ms-mod-itself`.
