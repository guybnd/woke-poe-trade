---
id: WOKEPOET-742
title: 'Gear Weights test drops: rank chip opens a dropdown, not click/right-click'
status: In Progress
priority: None
effort: None
assignee: unassigned
tags:
  - ui
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-11-29T06:49:56.357Z'
    comment: Created ticket.
    id: a-2026-11-29t06-49-56-357z
  - type: status_change
    from: Require Input
    to: In Progress
    user: Agent
    date: '2026-11-29T06:51:10.553Z'
needsAction: null
---
Rank chips (R1, R–) on the Weights test-set drops change the base's rank on click (lower) / right-click (raise), easy to do by accident. Guy wants a dropdown. File: renderer/src/web/woke/loot-filter/WeightsTab.vue (rankBtn, shiftRank).

Pick page: https://claude.ai/artifact/WNfqAwkKYVEBP7pSUgnA8f (db doc picks/guy). A icon menu (recommended), B icon strip, C plain select. Build on Guy's go.
