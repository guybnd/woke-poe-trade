---
id: WOKEPOET-732
title: 'PoE2 3: price check, trade2 search, ninja PoE2 prices, Ctrl+Space'
status: Released
priority: High
effort: L
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: You
parentId: WOKEPOET-729
history:
  - type: activity
    user: Agent
    date: '2026-11-29T01:11:02.666Z'
    comment: Created ticket.
    id: a-2026-11-29t01-11-02-666z
  - type: activity
    user: Agent
    date: '2026-11-29T01:11:02.666Z'
    comment: Created as subtask of WOKEPOET-729.
    id: a-2026-11-29t01-11-02-666z
  - type: comment
    user: Agent
    comment: >-
      **Merged**: trade2 price check (PR 1178), poe.ninja PoE2 exchange prices
      (PR 1180), Ctrl+Space in PoE2 (PR 1181). Gaps: gems and uniques unpriced
      on ninja; not yet run against the live trade2 site (needs dev build in
      PoE2 mode).
    date: '2026-11-29T16:48:13.819Z'
    completionComment: true
    id: c-2026-11-29t16-48-13-819z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-11-29T16:48:13.819Z'
  - type: comment
    user: Agent
    comment: >-
      PoE2 price check: trade2 (PR 1178), ninja PoE2 prices (PR 1180),
      Ctrl+Space (PR 1181). Release notes updated. Gaps: ninja gems/uniques,
      live trade2 test pending.
    completionComment: true
    date: '2026-11-29T16:48:20.171Z'
    id: c-2026-11-29t16-48-20-171z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-29T16:48:21.533Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:05.440Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1181'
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

