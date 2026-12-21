---
id: WOKEPOET-831
title: 'PoE 2: Exalt-first prices everywhere'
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
    date: '2026-12-01T01:03:28.489Z'
    comment: Created ticket.
    id: a-2026-12-01t01-03-28-489z
  - type: comment
    user: Agent
    comment: >-
      PR 1305 merged: PoE 2 exalt-first prices. Guy picked B (one global switch)
      as follow-up.
    date: '2026-12-01T01:54:58.783Z'
    completionComment: true
    id: c-2026-12-01t01-54-58-783z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-01T01:54:58.783Z'
  - type: comment
    user: Agent
    comment: >-
      Merged PR 1305: PoE 2 prices in exalts and divines across Sales, Session
      analytics, Ctrl+Space, price check and Boss runs. Follow-up: one global
      switch (Guy's pick B).
    completionComment: true
    date: '2026-12-01T01:55:30.964Z'
    id: c-2026-12-01t01-55-30-964z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T01:55:31.935Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.416Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1305'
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
Every PoE 2 price reads in exalts and divines, never chaos. Feature map idea-exalt-first-prices (Build). Branch poe2-exalt-first.
