---
id: WOKEPOET-742
title: 'Gear Weights test drops: rank chip opens a dropdown, not click/right-click'
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - ui
createdBy: Agent
updatedBy: You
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
  - type: comment
    user: Agent
    comment: Built pick A; review finds fixed; CI green; PR 1141 merged.
    date: '2026-11-29T07:06:47.121Z'
    completionComment: true
    id: c-2026-11-29t07-06-47-121z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-29T07:06:47.121Z'
  - type: comment
    user: Agent
    comment: >-
      Rank chip on Weights test drops opens an icon menu (pick A);
      click/right-click no longer change ranks. Merged PR 1141.
    completionComment: true
    date: '2026-11-29T07:06:49.993Z'
    id: c-2026-11-29t07-06-49-993z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-29T07:06:50.558Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:05.918Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1141'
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
Rank chips (R1, R–) on the Weights test-set drops change the base's rank on click (lower) / right-click (raise), easy to do by accident. Guy wants a dropdown. File: renderer/src/web/woke/loot-filter/WeightsTab.vue (rankBtn, shiftRank).

Pick page: https://claude.ai/artifact/WNfqAwkKYVEBP7pSUgnA8f (db doc picks/guy). A icon menu (recommended), B icon strip, C plain select. Build on Guy's go.
