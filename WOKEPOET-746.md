---
id: WOKEPOET-746
title: 'Alt+F card: Undo offers older steps after switching Show it back'
status: Released
priority: High
effort: None
assignee: unassigned
tags:
  - bug
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-11-29T09:17:00.479Z'
    comment: Created ticket.
    id: a-2026-11-29t09-17-00-479z
  - type: comment
    user: Agent
    comment: 'PR 1153 merged: Alt+F card Undo only covers the card''s own changes.'
    date: '2026-11-29T09:43:13.002Z'
    completionComment: true
    id: c-2026-11-29t09-43-13-002z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-29T09:43:13.002Z'
  - type: comment
    user: Agent
    comment: >-
      Alt+F cards (SampleCard, ScoreCard) have their own Undo/Redo of changes
      made on the card (card-undo.ts); switching away and back leaves no Undo;
      footer names the item's change. Merged.
    completionComment: true
    date: '2026-11-29T09:43:22.715Z'
    id: c-2026-11-29t09-43-22-715z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-29T09:43:24.940Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:05.848Z'
needsAction: null
reviewState: approved
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1153'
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
Guy switched an omen's Show it away and back on the Alt+F card: Undo stayed, named "Changed rare weights", and each press undid one of the previous day's steps. Fix on branch woke/altf-undo: the card's Undo/Ctrl+Z/Ctrl+Y only cover steps made on the card, footer names the item's change.
