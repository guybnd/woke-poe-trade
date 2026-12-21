---
id: WOKEPOET-818
title: 'PoE 2 Run timer: act and interlude splits, own PB store (brief 13)'
status: Released
priority: None
effort: M
assignee: unassigned
tags:
  - poe2
  - campaign
createdBy: Agent
updatedBy: You
parentId: WOKEPOET-729
history:
  - type: activity
    user: Agent
    date: '2026-11-30T17:49:13.002Z'
    comment: Created ticket.
    id: a-2026-11-30t17-49-13-002z
  - type: activity
    user: Agent
    date: '2026-11-30T17:49:13.002Z'
    comment: Created as subtask of WOKEPOET-729.
    id: a-2026-11-30t17-49-13-002z
  - type: comment
    user: Agent
    comment: Merged as PR 1261 after review and green CI.
    date: '2026-11-30T22:46:45.860Z'
    completionComment: true
    id: c-2026-11-30t22-46-45-860z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-30T22:46:45.861Z'
  - type: comment
    user: Agent
    comment: >-
      PoE 2 Run timer merged (PR 1261): acts 1-4 + interludes 1-3 (in play
      order), starts on The Riverbank, ends at The Ziggurat Refuge, own PoE 2
      runs/PB/sum of best, last-boss sub-splits, Ctrl+Space card. Picks pending:
      https://claude.ai/artifact/DN5QXWu2dUCTq2VJVuATsm (A built). Follow-up:
      Timeline tab in PoE 2.
    completionComment: true
    date: '2026-11-30T22:46:51.369Z'
    id: c-2026-11-30t22-46-51-369z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T22:46:55.513Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.584Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1261'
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
PoE 2 parity brief 13. PR https://github.com/guybnd/woke-poe-trade/pull/1261 (built on #1238, merge held until it lands). Pick page (A built): https://claude.ai/artifact/DN5QXWu2dUCTq2VJVuATsm

Follow-up: Timeline tab in PoE 2 (pick page question 4).
