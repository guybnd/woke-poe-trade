---
id: WOKEPOET-784
title: >-
  Loot rulers: gaps, overlapping squeezed steps and stacked price boxes at high
  Strictness
status: Released
priority: High
effort: None
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-11-30T11:21:05.222Z'
    comment: Created ticket.
    id: a-2026-11-30t11-21-05-222z
  - type: comment
    user: Agent
    comment: Merged in PR 1208.
    date: '2026-11-30T11:25:20.029Z'
    completionComment: true
    id: c-2026-11-30t11-25-20-029z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-30T11:25:20.029Z'
  - type: comment
    user: Agent
    comment: >-
      Rulers laid out as tiles, one per step, no gaps or overlaps (StepRuler +
      Alt+F card). Merged as b88117d.
    completionComment: true
    date: '2026-11-30T11:25:21.237Z'
    id: c-2026-11-30t11-25-21-237z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T11:25:22.793Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:05.187Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1208'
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
Guy 2026-11-30: empty section between Normal and Decent; at Uber plus Small/Normal drawn on top of each other, Normal twice, clipped names, stacked price boxes. Fix: rulers as tiles (one per step). PR https://github.com/guybnd/woke-poe-trade/pull/1208
