---
id: WOKEPOET-778
title: 'Loot: unique base panel layout A + boss uniques you can tick in'
status: Released
priority: Medium
effort: None
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-11-30T05:17:23.866Z'
    comment: Created ticket.
    id: a-2026-11-30t05-17-23-866z
  - type: comment
    user: Agent
    comment: >-
      Layout A shipped: icon settings strip, one Can be list for the row panel
      and the Alt+F card, boss uniques tickable per base. Review fixes included;
      CI green.
    completionComment: true
    date: '2026-11-30T05:17:28.458Z'
    id: c-2026-11-30t05-17-28-458z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T05:17:29.564Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:05.329Z'
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1192'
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
Guy's pick A (pick page https://claude.ai/artifact/VwJxYSNs2tVV39csdbS8qP): row panel settings as icon strip, shared Can be list with the Alt+F card (CanBeList + can-be.ts), boss-only uniques tickable per base (currency.bossIn). Shipped in PR 1192.
