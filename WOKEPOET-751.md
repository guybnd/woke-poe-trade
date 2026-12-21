---
id: WOKEPOET-751
title: >-
  Loot filter: own hue per class, special gear white hexagon, rarity text
  everywhere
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
    date: '2026-11-29T11:39:01.958Z'
    comment: Created ticket.
    id: a-2026-11-29t11-39-01-958z
  - type: comment
    user: Agent
    comment: >-
      Merged: league steel, jewels rose, special gear white hexagon, rarity text
      via no SetTextColor on Classic (Tink keeps red).
    completionComment: true
    date: '2026-11-29T11:39:10.267Z'
    id: c-2026-11-29t11-39-10-267z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-29T11:39:11.032Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:05.701Z'
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1155'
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
Guy's ideas 1, 2, 3, 11 (https://claude.ai/artifact/XEMpbop6duxfTUhdnwRUwR). PR https://github.com/guybnd/woke-poe-trade/pull/1155 merged.
