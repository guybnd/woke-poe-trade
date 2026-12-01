---
id: WOKEPOET-843
title: 'Net worth: inflation measured against divines'
status: Done
priority: None
effort: None
assignee: unassigned
tags:
  - net-worth
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-01T04:09:26.056Z'
    comment: Created ticket.
    id: a-2026-12-01t04-09-26-056z
  - type: comment
    user: Agent
    comment: >-
      Inflation measured against divines; round trips add to 0; >2x divine jump
      falls back to chaos.
    completionComment: true
    date: '2026-12-01T04:09:30.020Z'
    id: c-2026-12-01t04-09-30-020z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T04:09:35.635Z'
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1323'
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
Guy 2026-12-01: inflation should be everything against divines. Follow-up to WOKEPOET-841. PR 1323.
