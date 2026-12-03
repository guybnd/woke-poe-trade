---
id: WOKEPOET-929
title: >-
  Looks off batch: PoE 2 row labels, per-game patch marks, thousands separators,
  Holdings icons
status: In Progress
priority: None
effort: None
assignee: unassigned
tags:
  - bug
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-03T12:19:54.932Z'
    comment: Created ticket.
    id: a-2026-12-03t12-19-54-932z
  - type: activity
    user: Agent
    date: '2026-12-03T12:42:39.380Z'
    comment: Updated implementation link.
    id: a-2026-12-03t12-42-39-380z
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1433'
---
Four "Looks off" picks from the PC summary page (all Fix):
1. PoE 2 price check showed raw ITEM.RUNE_SOCKETS: rows with no app string now read their own text.
2. PoE 1 patch "seen 3.30.9" on a PoE 2 chart: seen versions now must fit the game (3.x+ PoE 1, under 3 PoE 2), old saved ones filtered.
3. Market "90000" for a Mirror: WPrice groups thousands ("90,000"), both games.
4. Net worth Holdings broken icons: fixture-only (fake poecdn URLs), but the row now uses WIcon so failed art leaves an empty box.
Branch looks-off-batch.
