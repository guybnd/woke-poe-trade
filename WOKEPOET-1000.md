---
id: WOKEPOET-1000
title: 'PoE 2 Rare gear: Extra socket row in Special'
status: Released
priority: None
effort: M
assignee: unassigned
tags:
  - loot-filter
  - poe2
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-15T04:39:29.172Z'
    comment: Created ticket.
    id: a-2026-12-15t04-39-29-172z
  - type: activity
    user: Agent
    date: '2026-12-15T04:55:18.895Z'
    comment: Updated implementation link.
    id: a-2026-12-15t04-55-18-895z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR #1569 (merged, cbbf827). PoE 2 Rare gear › Special has an
      Extra socket row (+50, pinned, red edge) scored by the weights. The fixed
      red rule keeps ilvl < 65, identified rares, Traps, and everything when the
      row is off. PoE 1 never shows or writes it. Tests:
      poe2-extra-socket.test.ts (6), the fake-game spec loot-filter-extra-socket
      (PoE 1 and PoE 2), CI green. Fractured is split out to WOKEPOET-1001 (it
      needs an in-game check that PoE 2 accepts FracturedItem).
    date: '2026-12-15T04:55:23.879Z'
    completionComment: true
    id: c-2026-12-15t04-55-23-879z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-15T04:55:23.879Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-15T04:55:25.419Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:44:25.705Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1569'
needsAction: null
reviewState: null
version: '000'
releasedAt: '2026-12-17T15:44:36.116Z'
releaseDocPath: release-notes/000
---
> **TL;DR:** PoE 2's Rare gear › Special card only had "Enchanted or anointed". Add an Extra socket row (exceptional base, one socket over its class), pinned and red-edged, scored by the weights.

Guy, 2026-12-15 (chat, screenshot of PoE 2 Rare gear tab): "surely it should have a few more special mods and stuff like exceptional bases with extra socket etc?" Picked: add Extra socket and Fractured.

- Extra socket: shipped in PR #1569.
- Fractured: blocked, see the follow-up ticket. `FracturedItem` isn't on PoE 2's condition list (game-conditions.ts), so its rules get turned off.
