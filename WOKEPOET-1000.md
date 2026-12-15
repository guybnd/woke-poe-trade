---
id: WOKEPOET-1000
title: 'PoE 2 Rare gear: Extra socket row in Special'
status: In Progress
priority: None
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
    date: '2026-12-15T04:39:29.172Z'
    comment: Created ticket.
---
> **TL;DR:** PoE 2's Rare gear › Special card only had "Enchanted or anointed". Add an Extra socket row (exceptional base, one socket over its class), pinned and red-edged, scored by the weights.

Guy, 2026-12-15 (chat, screenshot of PoE 2 Rare gear tab): "surely it should have a few more special mods and stuff like exceptional bases with extra socket etc?" Picked: add Extra socket and Fractured.

- Extra socket: shipped in PR #1569.
- Fractured: blocked, see the follow-up ticket. `FracturedItem` isn't on PoE 2's condition list (game-conditions.ts), so its rules get turned off.
