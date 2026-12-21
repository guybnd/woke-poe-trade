---
id: WOKEPOET-785
title: 'Net worth: leave price moves out of today and per hour'
status: Released
priority: Medium
effort: None
assignee: unassigned
tags:
  - net-worth
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-11-30T11:21:17.170Z'
    comment: Created ticket.
    id: a-2026-11-30t11-21-17-170z
  - type: activity
    user: Agent
    date: '2026-11-30T11:42:52.141Z'
    comment: >-
      Picks A + A built; review fixes in; PR
      https://github.com/guybnd/woke-poe-trade/pull/1210
    id: a-2026-11-30t11-42-52-141z
  - type: comment
    user: Agent
    comment: >-
      Merged in PR 1210: per hour and today count loot only, Loot / + Inflation
      switch, dock follows.
    date: '2026-11-30T12:00:09.642Z'
    completionComment: true
    id: c-2026-11-30t12-00-09-642z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-30T12:00:09.642Z'
  - type: comment
    user: Agent
    comment: >-
      Shipped: Net worth per hour and today leave inflation out by default; Loot
      / + Inflation switch under Per hour; dock and Ctrl+Space today follow it.
    completionComment: true
    date: '2026-11-30T12:00:27.041Z'
    id: c-2026-11-30t12-00-27-041z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T12:00:50.148Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:05.174Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1210'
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
Guy wants profit figures without gains from items going up in price.

Finding: per hour, session and runs already count only items that came or went (diffStash, priced at the read). Price moves reach only the Today/since number, the dock and Ctrl+Space today, and the chart. Guy's Nov 30 today: +283 div = loot +27 + prices +256.

Pick page: https://claude.ai/artifact/2VPwyKxSWoFKhteAhmEa1c (switch A / split today B / today-only switch C; dock follows or not).
