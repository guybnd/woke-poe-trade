---
id: WOKEPOET-829
title: 'PoE 2: Instilling helper (cheapest anoints) in Ctrl+Space'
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
    date: '2026-12-01T01:03:26.734Z'
    comment: Created ticket.
    id: a-2026-12-01t01-03-26-734z
  - type: comment
    user: Agent
    comment: 'PR 1300 merged: PoE 2 instilling helper.'
    date: '2026-12-01T02:35:01.316Z'
    completionComment: true
    id: c-2026-12-01t02-35-01-316z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-01T02:35:01.316Z'
  - type: comment
    user: Agent
    comment: >-
      Merged PR 1300: PoE 2 Ctrl+Space instilling (cheapest anoints by emotion
      price; "anoint life").
    completionComment: true
    date: '2026-12-01T02:35:02.413Z'
    id: c-2026-12-01t02-35-02-413z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T02:35:03.003Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.369Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1300'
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
Cheapest Distilled Emotion combos for amulet notables, priced from poe.ninja. Feature map idea-instilling-helper (Build). Branch poe2-instilling.
