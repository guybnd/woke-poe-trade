---
id: WOKEPOET-789
title: 'Loot rulers: drags snap back, hidden widths, hatching, boxed prices, hint text'
status: Done
priority: High
effort: None
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-11-30T12:10:59.134Z'
    comment: Created ticket.
    id: a-2026-11-30t12-10-59-134z
  - type: comment
    user: Agent
    comment: >-
      Merged as af30dc4: drags stick, hidden steps keep their price width,
      hatching back, dotted click-to-edit prices, hint text removed.
    completionComment: true
    date: '2026-11-30T12:11:04.241Z'
    id: c-2026-11-30t12-11-04-241z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T12:11:06.523Z'
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1212'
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
---
Guy 2026-11-30 after #1208. Fixed in PR https://github.com/guybnd/woke-poe-trade/pull/1212.
