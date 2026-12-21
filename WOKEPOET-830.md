---
id: WOKEPOET-830
title: 'PoE 2: Currency Exchange helper (flips) in Ctrl+Space'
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
    date: '2026-12-01T01:03:27.319Z'
    comment: Created ticket.
    id: a-2026-12-01t01-03-27-319z
  - type: comment
    user: Agent
    comment: 'PR 1301 merged: PoE 2 Currency Exchange helper.'
    date: '2026-12-01T02:40:18.215Z'
    completionComment: true
    id: c-2026-12-01t02-40-18-215z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-01T02:40:18.215Z'
  - type: comment
    user: Agent
    comment: >-
      Merged PR 1301: PoE 2 Ctrl+Space Currency Exchange flips and pairs. Guy's
      B (pairs on the price card) is a follow-up PR.
    completionComment: true
    date: '2026-12-01T02:40:18.512Z'
    id: c-2026-12-01t02-40-18-512z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T02:40:19.793Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.369Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1301'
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
poe.ninja's per-currency exchange pairs (div/ex/chaos): flips worth a look and a currency's ratio in each pair. Feature map idea-currency-exchange-helper (Build). Branch poe2-currency-exchange. Open: price check on currency showing both.
