---
id: WOKEPOET-791
title: 'Ruler redesign A: track and tags, one shared ruler (Loot tab + Alt+F)'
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
    date: '2026-11-30T12:33:32.836Z'
    comment: Created ticket.
    id: a-2026-11-30t12-33-32-836z
  - type: comment
    user: Agent
    comment: >-
      Merged as 2fb60b4: LootRuler is the one ruler (track + floating tags, gold
      handles, dotted prices, own-colour hatching, struck faded hidden tags);
      Alt+F needles with item icon/count and chaos icon/price.
    completionComment: true
    date: '2026-11-30T12:33:54.886Z'
    id: c-2026-11-30t12-33-54-886z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T12:34:31.120Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:05.152Z'
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1214'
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
Guy's pick A. PR https://github.com/guybnd/woke-poe-trade/pull/1214
