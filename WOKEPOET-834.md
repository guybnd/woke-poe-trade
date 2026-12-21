---
id: WOKEPOET-834
title: 'PoE 2: Tablet and waystone juice advisor'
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
    date: '2026-12-01T01:03:35.415Z'
    comment: Created ticket.
    id: a-2026-12-01t01-03-35-415z
  - type: comment
    user: Agent
    comment: 'PR 1303 merged: PoE 2 juice advisor.'
    date: '2026-12-01T02:56:06.168Z'
    completionComment: true
    id: c-2026-12-01t02-56-06-168z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-01T02:56:06.168Z'
  - type: comment
    user: Agent
    comment: >-
      Merged PR 1303: PoE 2 Ctrl+Space juice advisor. Guy's B (Juice tab in Map
      mods) is a follow-up PR.
    completionComment: true
    date: '2026-12-01T02:56:06.501Z'
    id: c-2026-12-01t02-56-06-501z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T02:56:07.747Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.350Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1303'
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
Which precursor tablets to slot for a waystone, totals for quantity/rarity/pack size, tablet uses left; stacks on Map mods. Feature map idea-tablet-and-waystone-juice-advisor (Build).
