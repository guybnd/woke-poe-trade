---
id: WOKEPOET-828
title: 'PoE 2: Uncut gem pricing by level in Ctrl+Space'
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
    date: '2026-12-01T01:03:25.430Z'
    comment: Created ticket.
    id: a-2026-12-01t01-03-25-430z
  - type: comment
    user: Agent
    comment: 'PR 1299 merged: PoE 2 uncut gem pricing.'
    date: '2026-12-01T02:05:43.762Z'
    completionComment: true
    id: c-2026-12-01t02-05-43-762z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-01T02:05:43.762Z'
  - type: comment
    user: Agent
    comment: >-
      Merged PR 1299: PoE 2 uncut gems priced by level in Ctrl+Space, and a
      gem's Where to get card prices its uncut gem. Guy picked A (no
      best-gem-to-cut).
    completionComment: true
    date: '2026-12-01T02:05:48.143Z'
    id: c-2026-12-01t02-05-48-143z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T02:05:48.818Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.372Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1299'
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
Uncut gems priced by level with tiers they make; a gem's Where to get card prices its uncut gem. Feature map idea-uncut-gem-pricing (Build). Branch poe2-uncut-gems. Open: which gem is best to cut needs cut-gem prices poe.ninja doesn't have.
