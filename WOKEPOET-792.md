---
id: WOKEPOET-792
title: 'Alt+F ruler: drag from the faint needle made the bright needle jump'
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-11-30T13:12:35.622Z'
    comment: Created ticket.
    id: a-2026-11-30t13-12-35-622z
  - type: comment
    user: Agent
    comment: >-
      Merged as 31e5482: relative needle drag (solves bias for the grabbed
      needle's pile), distinct bright/faint needles, tags beside each needle.
    completionComment: true
    date: '2026-11-30T13:12:42.363Z'
    id: c-2026-11-30t13-12-42-363z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T13:12:43.732Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:05.133Z'
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1216'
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
Guy 2026-11-30 (Vaal Orb card). PR https://github.com/guybnd/woke-poe-trade/pull/1216
