---
id: WOKEPOET-837
title: 'PoE 2: Map mods Planner tab for waystones'
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-01T01:59:06.259Z'
    comment: Created ticket.
    id: a-2026-12-01t01-59-06-259z
  - type: activity
    user: Agent
    date: '2026-12-01T02:03:13.401Z'
    comment: Updated implementation link.
    id: a-2026-12-01t02-03-13-401z
  - type: comment
    user: Agent
    comment: 'PR 1308 merged (review fixes, CI green).'
    date: '2026-12-01T02:15:44.374Z'
    completionComment: true
    id: c-2026-12-01t02-15-44-374z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-01T02:15:44.374Z'
  - type: comment
    user: Agent
    comment: >-
      PoE 2 Map mods Planner tab merged: reward pick, k-of-n with prefix/suffix
      minimums, trade2 count search, stash search, Ctrl+Space card.
    completionComment: true
    date: '2026-12-01T02:15:50.311Z'
    id: c-2026-12-01t02-15-50-311z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T02:15:54.503Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.370Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1308'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
swimlane: null
diffSummary:
  - file: release-next-notes.md
    additions: 1
    deletions: 0
  - file: renderer/src/web/woke/loot-filter/CurrencyCard.vue
    additions: 3
    deletions: 2
  - file: renderer/src/web/woke/loot-filter/currency-weights.ts
    additions: 83
    deletions: 17
  - file: renderer/src/web/woke/loot-filter/unique-classes.ts
    additions: 8
    deletions: 2
  - file: renderer/test/woke/filter-loot-special-rolls.test.ts
    additions: 45
    deletions: 6
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Feature map row mapping-map-mods-planner (Guy picked Build 2026-12-01). Branch poe2-map-planner.
